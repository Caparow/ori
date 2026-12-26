mod cache;
#[cfg(test)]
mod checkpoint_tests;
mod files;
#[cfg(test)]
#[path = "projection_tests.rs"]
mod projection_tests;
mod query;
mod reader;
mod schedule;
mod semantic;
mod source_read;
mod substrings;
mod tokenizer;
use super::factory::{SearchOptions, Vectors};
use super::{
    Change, Checkpoint, Page, Position, SearchEngine, SearchQuery, SearchSource, SourcePage,
    SourceRequest,
};
use crate::error::OriError;
use anyhow::{Context, Result};
use std::{path::PathBuf, sync::OnceLock};

use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    sync::{Arc, Weak, mpsc},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const BATCH: usize = 48;

const RETRY: Duration = Duration::from_millis(250);
const RECONCILE: Duration = Duration::from_secs(10);
const FILE_WORKERS: usize = 2;

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[derive(Clone)]
struct WorkerSource {
    owner: Weak<()>,
    source: Weak<dyn SearchSource>,
}

impl WorkerSource {
    fn upgrade(&self) -> Option<Arc<dyn SearchSource>> {
        if self.owner.strong_count() == 0 {
            return None;
        }
        self.source.upgrade()
    }
}

pub(super) struct Engine {
    source: Weak<dyn SearchSource>,
    directory: PathBuf,
    options: SearchOptions,
    running: OnceLock<Running>,
}

struct Running {
    owner: Option<Arc<()>>,
    semantic: Option<Arc<semantic::Engine>>,
    updates: Arc<schedule::Updates>,
    #[cfg(test)]
    finished: mpsc::SyncSender<files::Output>,
    writers: Vec<thread::JoinHandle<()>>,
    generation: String,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.owner.take();
        self.semantic.take();
        self.updates.stop();
        for writer in self.writers.drain(..) {
            if writer.join().is_err() {
                eprintln!("Ori search writer panicked");
            }
        }
    }
}

pub(super) fn create(
    source: Weak<dyn SearchSource>,
    cache: PathBuf,
    options: SearchOptions,
) -> Arc<Engine> {
    Arc::new(Engine {
        source,
        directory: cache.join("search"),
        options,
        running: OnceLock::new(),
    })
}
impl SearchEngine for Engine {
    fn start(&self) -> Result<(), OriError> {
        self.start_workers().map_err(OriError::classify)
    }
    fn query(&self, q: SearchQuery) -> Result<Page, OriError> {
        self.search(q).map_err(OriError::classify)
    }
    fn read(&self, q: SourceRequest) -> Result<SourcePage, OriError> {
        self.source_read(q).map_err(OriError::classify)
    }
}
impl Engine {
    fn source(&self) -> Result<Arc<dyn SearchSource>> {
        self.source.upgrade().context("search source stopped")
    }
    fn running(&self) -> Result<&Running> {
        self.running.get().context("search has not started")
    }

    fn start_workers(&self) -> Result<()> {
        anyhow::ensure!(self.running.get().is_none(), "search already started");
        let (db, generation) = cache::prepare(&self.directory, self.options)?;
        let text = self.directory.join("text");
        let owner = Arc::new(());
        let weak = WorkerSource {
            owner: Arc::downgrade(&owner),
            source: self.source.clone(),
        };
        let (updates, wake) = schedule::Updates::new();
        let (finished, results) = mpsc::sync_channel(FILE_WORKERS);
        let mut running = Running {
            owner: Some(owner),
            semantic: None,
            updates: Arc::new(updates),
            #[cfg(test)]
            finished: finished.clone(),
            writers: Vec::new(),
            generation,
        };
        if self.options.vectors == Vectors::Usearch {
            let engine = Arc::new(semantic::Engine::new()?);
            let (signal, receiver) = mpsc::sync_channel(1);
            Arc::get_mut(&mut running.updates).unwrap().vectors = Some(signal);
            running.writers.push(semantic::start(
                &engine,
                self.directory.clone(),
                weak.clone(),
                receiver,
            )?);
            running.semantic = Some(engine);
        }
        let updates = running.updates.clone();
        let listener: Arc<dyn super::ChangeListener> = updates.clone();
        self.source()?.listen(Arc::downgrade(&listener));
        running.writers.push(
            thread::Builder::new()
                .name("ori-search-index".into())
                .spawn(move || schedule::run(weak, db, text, updates, wake, finished, results))?,
        );
        self.running
            .set(running)
            .map_err(|_| anyhow::anyhow!("search already started"))
    }
}
#[derive(Debug, PartialEq)]
enum Progress {
    More,
    Current,
    Busy,
}

fn batch(source: &dyn SearchSource, index: &mut Connection, project: &str) -> Result<Progress> {
    let (cp, ready) = index.query_row(
        "SELECT epoch,generation,stamp,family,scan_row,seq,state='ready' FROM projects WHERE project=?",
        [project],
        |r| {
            Ok((Checkpoint {
                position: Position {
                    epoch: r.get(0)?,
                    generation: r.get(1)?,
                    stamp: r.get(2)?,
                    seq: r.get(5)?,
                },
                family: r.get(3)?,
                row: r.get(4)?,
            },r.get::<_,bool>(6)?))
        },
    )?;
    let previous = cp.position.clone();
    let b = source.collect(project, cp)?;
    if ready && b.done && !b.reset && b.changes.is_empty() && b.next.position == previous {
        return Ok(Progress::Current);
    }
    let cp = b.next;
    let changes = b.changes.into_iter().map(Prepared::new).collect::<Vec<_>>();
    // Acquire the writer before reading existing parts. A concurrent vector commit
    // would otherwise prevent upgrading the read snapshot to a write transaction.
    let tx = match index.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate) {
        Ok(tx) => tx,
        Err(error)
            if matches!(
                error.sqlite_error_code(),
                Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked)
            ) =>
        {
            return Ok(Progress::Busy);
        }
        Err(error) => return Err(error.into()),
    };
    if b.reset {
        tx.execute("DELETE FROM sources WHERE project=?", [project])?;
        tx.execute("DELETE FROM entries WHERE project=?", [project])?;
    }
    let vectors = !changes.is_empty() && tx.table_exists(None, "semantic_jobs")?;
    for change in changes {
        apply(&tx, project, change, vectors)?;
    }
    let state = if b.done { "ready" } else { "indexing" };
    tx.execute("UPDATE projects SET epoch=?2,generation=?3,stamp=?4,family=?5,scan_row=?6,seq=?7,target=?8,state=?9,error=NULL WHERE project=?1 AND
      (epoch<>?2 OR generation<>?3 OR stamp<>?4 OR family<>?5 OR scan_row<>?6 OR seq<>?7 OR target<>?8 OR state<>?9)",params![project,cp.position.epoch,cp.position.generation,cp.position.stamp,cp.family,cp.row,cp.position.seq,b.target,state])?;
    tx.commit()?;
    Ok(if b.done {
        Progress::Current
    } else {
        Progress::More
    })
}

struct Prepared {
    family: String,
    key: String,
    entry: Option<super::Entry>,
    sources: Vec<(super::Source, String, Vec<String>)>,
}

impl Prepared {
    fn new(change: Change) -> Self {
        let sources = change
            .sources
            .into_iter()
            .map(|source| {
                let digest = if source.disk.is_empty() {
                    crate::records::digest(&source.text)
                } else {
                    String::new()
                };
                let blocks = if change.family == "event"
                    && source.part == "log"
                    && source.text.len() > reader::LOG_BLOCK
                {
                    source
                        .text
                        .as_bytes()
                        .chunks(reader::LOG_BLOCK)
                        .map(crate::records::digest)
                        .collect()
                } else {
                    Vec::new()
                };
                (source, digest, blocks)
            })
            .collect();
        Self {
            family: change.family,
            key: change.key,
            entry: change.entry,
            sources,
        }
    }
}

fn apply(db: &Connection, project: &str, c: Prepared, vectors: bool) -> Result<()> {
    if c.family == "entry" {
        if let Some(e) = c.entry {
            db.prepare_cached("INSERT INTO entries VALUES(?1,?2,?3,?4,?5) ON CONFLICT(project,owner) DO UPDATE SET parent=excluded.parent,kind=excluded.kind,closed=excluded.closed")?.execute(params![project,c.key,e.parent,e.kind,e.archived || e.status=="closed"])?;
            db.prepare_cached("INSERT INTO entry_details VALUES(?,?,?) ON CONFLICT(project,owner) DO UPDATE SET status=excluded.status")?.execute(params![project,c.key,e.status])?;
            db.prepare_cached("INSERT INTO search_owners VALUES(?,?,?,?,?,?,?,?,?)
                ON CONFLICT(project,owner) DO UPDATE SET archived=?3,assignee=?4,blocking=?5,severity=?6,finding_status=?7,decision_state=?8,flow_state=?9
                WHERE (archived,assignee,blocking,severity,finding_status,decision_state,flow_state) IS NOT (?3,?4,?5,?6,?7,?8,?9)")?
                .execute(params![project,c.key,e.archived,e.assignee,e.blocking,e.severity,e.finding_status,e.decision_state,e.flow_state.as_deref().unwrap_or("absent")])?;
            let tags = serde_json::to_string(&e.tags)?;
            db.prepare_cached("DELETE FROM search_owner_tags WHERE project=? AND owner=? AND tag NOT IN (SELECT value FROM json_each(?))")?.execute(params![project,c.key,tags])?;
            db.prepare_cached(
                "INSERT OR IGNORE INTO search_owner_tags SELECT ?,?,value FROM json_each(?)",
            )?
            .execute(params![project, c.key, tags])?;
        } else {
            db.execute(
                "DELETE FROM entries WHERE project=? AND owner=?",
                params![project, c.key],
            )?;
        }
    }
    let mut existing = db
        .prepare_cached(
            "SELECT part,id FROM sources WHERE project=? AND family=? AND source_key=?",
        )?
        .query_map(params![project, c.family, c.key], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })?
        .collect::<rusqlite::Result<HashMap<_, _>>>()?;
    for (s, sha, blocks) in c.sources {
        let state = if s.text.len() > files::INLINE {
            "indexing_text"
        } else {
            s.state
        };
        let changed=db.prepare_cached("INSERT INTO sources(project,family,source_key,part,owner,kind,revision,byte_len,digest,state,disk_path,expected_hash)
            VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)
            ON CONFLICT(project,family,source_key,part) DO UPDATE SET owner=excluded.owner,kind=excluded.kind,
            revision=excluded.revision,byte_len=excluded.byte_len,digest=excluded.digest,state=excluded.state,disk_path=excluded.disk_path,expected_hash=excluded.expected_hash,
            pages='[]',spool='',snapshot_stamp='',indexed_bytes=0,fingerprint='',next_check=0 WHERE sources.owner<>excluded.owner OR sources.kind<>excluded.kind OR
            sources.revision<>excluded.revision OR sources.disk_path<>excluded.disk_path OR sources.expected_hash<>excluded.expected_hash OR
            (excluded.disk_path='' AND sources.digest<>excluded.digest)")?.execute(params![project,c.family,c.key,s.part,s.owner,s.kind,s.revision,s.text.len(),sha,state,s.disk,s.expected_hash])?;
        let id = existing
            .remove(&s.part)
            .unwrap_or_else(|| db.last_insert_rowid());
        db.prepare_cached("INSERT INTO search_parts VALUES(?,?,?,?,?,?,?,?)
            ON CONFLICT(source_id) DO UPDATE SET field=?2,agent=?3,session=?4,history=?5,artifact=?6,storage=?7,recorded_at=?8
            WHERE (field,agent,session,history,artifact,storage,recorded_at) IS NOT (?2,?3,?4,?5,?6,?7,?8)")?
            .execute(params![id,s.field,s.agent,s.session,s.history,s.artifact,s.storage,s.recorded_at])?;
        if changed != 0 {
            if c.family == "event" && s.part == "log" {
                db.prepare_cached("DELETE FROM log_blocks WHERE source_id=?")?
                    .execute([id])?;
                if !blocks.is_empty() {
                    let mut add = db.prepare_cached("INSERT INTO log_blocks VALUES(?,?,?)")?;
                    for (i, digest) in blocks.iter().enumerate() {
                        add.execute(params![id, i * reader::LOG_BLOCK, digest])?;
                    }
                }
            }
            publish(db, id, vectors, state, &s.text)?;
        }
    }
    for id in existing.into_values() {
        db.prepare_cached("DELETE FROM sources WHERE id=?")?
            .execute([id])?;
    }
    Ok(())
}

fn retire(db: &Connection, folder: &std::path::Path) -> Result<bool> {
    let names = db
        .prepare("SELECT name FROM retired_spools LIMIT ?")?
        .query_map([BATCH], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if names.is_empty() {
        return Ok(false);
    }
    // Readers retain their SQLite snapshot until the immutable file descriptor is open.
    // A full passive checkpoint establishes that no reader still sees a retired revision.
    let (busy, log, flushed) = db.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })?;
    if busy != 0 || log < 0 || log != flushed {
        return Ok(false);
    }
    let full_batch = names.len() == BATCH;
    for name in names {
        anyhow::ensure!(cache::spool(&name), "invalid retired spool name");
        let used: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sources WHERE spool=? AND spool<>'')",
            [&name],
            |r| r.get(0),
        )?;
        if !used {
            match fs::remove_file(folder.join(&name)) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e.into()),
            }
        }
        db.execute("DELETE FROM retired_spools WHERE name=?", [name])?;
    }
    Ok(full_batch)
}

fn publish(db: &Connection, id: i64, vectors: bool, state: &str, text: &str) -> Result<()> {
    db.prepare_cached("DELETE FROM passages WHERE source_id=?")?
        .execute([id])?;
    db.prepare_cached("DELETE FROM substring_chunks WHERE source_id=?")?
        .execute([id])?;
    db.prepare_cached("DELETE FROM substring_jobs WHERE source_id=?")?
        .execute([id])?;
    if vectors {
        semantic::publish(db, id)?;
    }
    if state == "indexing_text" {
        db.prepare_cached("INSERT INTO substring_jobs(source_id) VALUES(?)")?
            .execute([id])?;
    } else if state == "ready" && !text.is_empty() {
        files::passage(db, id, 0, text)?;
        db.prepare_cached("INSERT INTO substring_chunks(source_id,start_byte) VALUES(?,0)")?
            .execute([id])?;
        db.prepare_cached("INSERT INTO substrings(rowid,text) VALUES(last_insert_rowid(),?)")?
            .execute([text])?;
    }
    Ok(())
}

fn invalidate(db: &mut Connection, row: &reader::Indexed) -> Result<bool> {
    if row.identity.file.is_empty() {
        return Ok(false);
    }
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if !row.current(&tx)? {
        return Ok(false);
    }
    tx.execute("UPDATE sources SET state='pending',spool='',fingerprint='',snapshot_stamp='',byte_len=0,indexed_bytes=0,next_check=0 WHERE id=?",[row.id])?;
    publish(
        &tx,
        row.id,
        tx.table_exists(None, "semantic_jobs")?,
        "pending",
        "",
    )?;
    tx.commit()?;
    Ok(true)
}

fn write_file(
    source: &dyn SearchSource,
    db: &Connection,
    folder: &std::path::Path,
    o: files::Output,
) -> Result<()> {
    let j = o.job;
    if o.state == "unchanged" {
        return Ok(());
    }
    let retry = now() + RETRY.as_millis() as i64;
    let next = if o.state == "pending" { retry } else { 0 };
    if !o.fingerprint.is_empty() {
        let check = source
            .record(&j.project, &j.position, &j.identity.family, &j.identity.key)
            .and_then(|record| {
                let part = record.resolve(&j.identity)?;
                files::verify_snapshot(
                    source,
                    &j.project,
                    &part.disk,
                    &part.expected_hash,
                    &o.fingerprint,
                )
            });
        if let Err(error) = check {
            if error.is::<super::StaleSource>() {
                db.execute("UPDATE sources SET next_check=? WHERE id=? AND state='pending' AND revision=? AND disk_path=?",params![retry,j.id,j.identity.revision,j.identity.file])?;
                return Ok(());
            }
            return Err(error);
        }
    }
    let snapshot = match o.staged {
        Some(staged) => {
            // A failed or obsolete publication must leave a durable cleanup request.
            db.execute("INSERT OR IGNORE INTO retired_spools VALUES(?)", [&o.spool])?;
            files::save(staged, folder, &o.spool)?
        }
        None => String::new(),
    };
    let state = if o.state == "ready" && o.length > 0 {
        "indexing_text"
    } else {
        o.state
    };
    let tx = db.unchecked_transaction()?;
    if tx.execute("UPDATE sources SET byte_len=?1,digest=?2,state=?3,pages=?4,fingerprint=?5,next_check=?6,spool=?7,indexed_bytes=0,snapshot_stamp=?8
        WHERE id=?9 AND disk_path=?10 AND revision=?11 AND fingerprint=?12
        AND project IN (SELECT project FROM projects WHERE epoch=?13 AND generation=?14 AND stamp=?15 AND seq=?16)",
        params![o.length,o.digest,state,serde_json::to_string(&o.pages)?,o.fingerprint,next,o.spool,snapshot,
        j.id,j.identity.file,j.identity.revision,j.fingerprint,j.position.epoch,j.position.generation,j.position.stamp,j.position.seq])? != 0 {
        publish(&tx,j.id,tx.table_exists(None,"semantic_jobs")?,state,"")?;
        if !o.spool.is_empty() {
            tx.execute("DELETE FROM retired_spools WHERE name=?",[&o.spool])?;
        }
    }
    if !o.spool.is_empty() {
        // Several sources may reference one immutable extracted snapshot.
        tx.execute("UPDATE sources SET snapshot_stamp=? WHERE spool=? AND spool<>'' AND snapshot_stamp<>?1",params![snapshot,o.spool])?;
    }
    tx.commit()?;
    Ok(())
}
