use anyhow::{Context, Result, ensure};
use model2vec_rs::model::StaticModel;
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock, RwLock, Weak},
    thread,
    time::{Duration, Instant},
};
use usearch::{Index, IndexOptions, MetricKind, ScalarKind};

pub(super) const EXACT_LIMIT: usize = 4096;
const WIDTH: usize = 256;
const SEGMENT: usize = 1536;
const BATCH: usize = 32;
const SAVE_INTERVAL: Duration = Duration::from_secs(45);
const IDLE_DELAY: Duration = Duration::from_secs(3);

#[derive(Clone)]
struct Checkpoint {
    path: PathBuf,
    digest: String,
}

enum Backing {
    Empty,
    Dirty,
    Saved(Checkpoint),
    Mapped(Checkpoint),
}

struct Graph {
    index: Index,
    backing: Backing,
}

impl Graph {
    fn empty() -> Result<Self> {
        Ok(Self {
            index: new_index()?,
            backing: Backing::Empty,
        })
    }
}

fn new_index() -> Result<Index> {
    Ok(Index::new(&IndexOptions {
        dimensions: WIDTH,
        metric: MetricKind::Cos,
        quantization: ScalarKind::F32,
        ..Default::default()
    })?)
}

pub(crate) struct Engine {
    #[cfg(test)]
    pub(super) pause: Mutex<Option<super::checkpoint_tests::Pause>>,
    model: OnceLock<StaticModel>,
    graph: RwLock<Graph>,
    error: Mutex<Option<String>>,
}
impl Engine {
    pub fn new() -> Result<Self> {
        Ok(Self {
            #[cfg(test)]
            pause: Mutex::default(),
            model: OnceLock::new(),
            error: Mutex::default(),
            graph: RwLock::new(Graph::empty()?),
        })
    }
    pub fn ready(&self) -> bool {
        self.model.get().is_some()
    }
    pub fn error(&self) -> Option<String> {
        self.error.lock().unwrap().clone()
    }
    pub fn matches(
        &self,
        query: &str,
        allowed: &[u64],
        limit: usize,
        scope: impl Fn(u64) -> bool,
    ) -> Result<Vec<(i64, f32)>> {
        let Some(model) = self.model.get() else {
            return Ok(Vec::new());
        };
        if allowed.is_empty() {
            return Ok(Vec::new());
        }
        let v = model.encode_single(query);
        let graph = self.graph.read().unwrap();
        if !v.iter().all(|n| n.is_finite()) || v.iter().all(|n| *n == 0.) {
            return Ok(Vec::new());
        }
        // A sparse filter can disconnect an HNSW traversal from every eligible neighbor.
        // For small scopes score all eligible vectors from the same graph exactly.
        if allowed.len() <= EXACT_LIMIT {
            let mut scores = Vec::with_capacity(allowed.len());
            let mut stored = vec![0.0f32; WIDTH];
            for &id in allowed {
                if graph.index.get(id, &mut stored)? == 1 {
                    let score = v.iter().zip(&stored).map(|(a, b)| a * b).sum::<f32>();
                    if score.is_finite() {
                        scores.push((id as i64, score));
                    }
                }
            }
            scores.sort_unstable_by(|(a, x), (b, y)| y.total_cmp(x).then(a.cmp(b)));
            scores.truncate(limit);
            return Ok(scores);
        }
        let r = graph.index.filtered_search(&v, limit, scope)?;
        Ok(r.keys
            .into_iter()
            .zip(r.distances)
            .map(|(id, d)| (id as i64, 1.0 - d))
            .collect())
    }
    // The semantic worker is the only graph writer. Readers can keep using the
    // mapped graph while its replacement loads outside a SQLite transaction.
    fn promote(&self, db: &Connection) -> Result<()> {
        let graph = self.graph.read().unwrap();
        let Backing::Mapped(checkpoint) = &graph.backing else {
            return Ok(());
        };
        let index = new_index()?;
        if checkpoint.valid()? {
            index.load(checkpoint.filename()?)?;
            ensure!(
                index.size() == graph.index.size(),
                "checkpoint size changed"
            );
        } else {
            replay(db, &index, 0, || true)?;
        }
        drop(graph);
        *self.graph.write().unwrap() = Graph {
            index,
            backing: Backing::Dirty,
        };
        Ok(())
    }
    fn add(graph: &Index, rows: &[(i64, Vec<f32>)]) -> Result<()> {
        let want = graph.size() + rows.len();
        if graph.capacity() < want {
            graph.reserve(want.next_power_of_two())?;
        }
        for (id, v) in rows {
            if !graph.contains(*id as u64) {
                graph.add(*id as u64, v)?;
            }
        }
        Ok(())
    }
}
pub(super) fn install(db: &Connection) -> Result<()> {
    db.execute_batch(include_str!("semantic.sql"))?;
    Ok(())
}

pub(super) fn start(
    engine: &Arc<Engine>,
    path: PathBuf,
    source: super::worker::WorkerSource,
    wake: std::sync::mpsc::Receiver<()>,
) -> Result<thread::JoinHandle<()>> {
    let weak = Arc::downgrade(engine);
    Ok(thread::Builder::new()
        .name("ori-semantic-index".into())
        .spawn(move || {
            while weak.strong_count() > 0 {
                match run(&weak, &path, &source, &wake) {
                    Ok(()) => break,
                    Err(e) => {
                        let transient = e
                            .downcast_ref::<rusqlite::Error>()
                            .and_then(|e| e.sqlite_error_code())
                            .is_some_and(|code| {
                                matches!(
                                    code,
                                    rusqlite::ErrorCode::DatabaseBusy
                                        | rusqlite::ErrorCode::DatabaseLocked
                                )
                            });
                        if let Some(engine) = weak.upgrade() {
                            *engine.error.lock().unwrap() = Some(format!("{e:#}"));
                        }
                        if !transient {
                            break;
                        }
                        thread::sleep(Duration::from_millis(200));
                    }
                }
            }
        })?)
}
fn restore_graph(weak: &Weak<Engine>, folder: &Path, db: &Connection) -> Result<i64> {
    let (saved, mut graph) = match load_checkpoint(folder, db)? {
        Some(pair) => pair,
        None => (0, Graph::empty()?),
    };
    if !matches!(graph.backing, Backing::Mapped(_)) {
        replay(db, &graph.index, saved, || weak.strong_count() > 0)?;
        if graph.index.size() > 0 {
            graph.backing = Backing::Dirty;
        }
    }
    if let Some(engine) = weak.upgrade() {
        *engine.graph.write().unwrap() = graph;
    }
    Ok(saved)
}

fn replay(
    db: &Connection,
    index: &Index,
    mut after: i64,
    running: impl Fn() -> bool,
) -> Result<()> {
    while running() {
        let rows = db
            .prepare("SELECT id,vector FROM embeddings WHERE id>? ORDER BY id LIMIT 256")?
            .query_map([after], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if rows.is_empty() {
            break;
        }
        let decoded = rows
            .into_iter()
            .map(|(id, b)| {
                ensure!(b.len() == WIDTH * 4, "invalid persisted embedding width");
                Ok((
                    id,
                    b.as_chunks::<4>()
                        .0
                        .iter()
                        .copied()
                        .map(f32::from_le_bytes)
                        .collect(),
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        after = decoded.last().unwrap().0;
        Engine::add(index, &decoded)?;
    }
    Ok(())
}

fn load_model() -> Result<(StaticModel, String)> {
    let model_dir = std::env::var_os("ORI_MODEL_DIR")
        .map(PathBuf::from)
        .or_else(|| option_env!("ORI_MODEL_DIR").map(PathBuf::from))
        .context("offline embedding model is unavailable")?;
    let tokenizer =
        std::fs::read(model_dir.join("tokenizer.json")).context("failed to read tokenizer.json")?;
    let weights = std::fs::read(model_dir.join("model.safetensors"))
        .context("failed to read model.safetensors")?;
    let config =
        std::fs::read(model_dir.join("config.json")).context("failed to read config.json")?;
    let identity = format!(
        "{}:{}:{}:{SEGMENT}-v2",
        crate::records::digest(&tokenizer),
        crate::records::digest(&weights),
        crate::records::digest(&config)
    );
    Ok((
        StaticModel::from_bytes(tokenizer, weights, config, None)?,
        identity,
    ))
}
fn run(
    weak: &Weak<Engine>,
    folder: &Path,
    source: &super::worker::WorkerSource,
    wake: &std::sync::mpsc::Receiver<()>,
) -> Result<()> {
    let (model, identity) = load_model()?;
    let mut db = super::connection::writer(folder)?;
    db.busy_timeout(Duration::from_secs(3))?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let installed = tx
        .query_row("SELECT id FROM embedding_model", [], |r| {
            r.get::<_, String>(0)
        })
        .optional()?;
    if installed.as_ref() != Some(&identity) {
        tx.execute(
            "UPDATE query_versions SET vectors=vectors+1 WHERE project IN
            (SELECT s.project FROM embeddings e JOIN sources s ON s.id=e.source_id)",
            [],
        )?;
        tx.execute("DELETE FROM embeddings", [])?;
        tx.execute("DELETE FROM semantic_jobs", [])?;
        tx.execute("DELETE FROM embedding_model", [])?;
        tx.execute("DELETE FROM graph_checkpoint", [])?;
        tx.execute("INSERT INTO embedding_model VALUES(?)", [identity])?;
        tx.execute(
            "INSERT INTO semantic_jobs(source_id) SELECT id FROM semantic_sources",
            [],
        )?;
    }
    tx.commit()?;
    restore_graph(weak, folder, &db)?;
    let Some(engine) = weak.upgrade() else {
        return Ok(());
    };
    let _ = engine.model.set(model);
    drop(engine);
    let mut schedule = CheckpointSchedule::new(Instant::now());
    let mut projection = None;
    loop {
        let Some(engine) = weak.upgrade() else {
            return Ok(());
        };
        let mut delay = super::worker::RECONCILE;
        let outcome = (|| -> Result<bool> {
            let work = {
                let Some(source) = source.upgrade() else {
                    return Ok(false);
                };
                super::reader::Reader::process(
                    source.as_ref(),
                    &folder.join("text"),
                    &mut projection,
                    |reader| batch(&mut db, reader, &engine),
                )?
            };
            delay = schedule.after_batch(&engine, folder, &db, work, Instant::now)?;
            Ok(work)
        })();
        *engine.error.lock().unwrap() = outcome.as_ref().err().map(|e| format!("{e:#}"));
        let pause = !matches!(outcome, Ok(true));
        drop(engine);
        if pause {
            projection = None;
            let _ = wake.recv_timeout(if outcome.is_err() {
                super::worker::RETRY
            } else {
                delay
            });
        }
    }
}

struct CheckpointSchedule {
    last_save: Instant,
    last_work: Instant,
}

impl CheckpointSchedule {
    fn new(now: Instant) -> Self {
        Self {
            last_save: now,
            last_work: now,
        }
    }

    fn after_batch(
        &mut self,
        engine: &Engine,
        folder: &Path,
        db: &Connection,
        work: bool,
        clock: impl Fn() -> Instant,
    ) -> Result<Duration> {
        let now = clock();
        if work {
            self.last_work = now;
        }
        let remaining = IDLE_DELAY.saturating_sub(now.duration_since(self.last_work));
        if remaining.is_zero() || now.duration_since(self.last_save) >= SAVE_INTERVAL {
            checkpoint(engine, folder, db, remaining.is_zero())?;
            self.last_save = clock();
        }
        if !work
            && matches!(
                engine.graph.read().unwrap().backing,
                Backing::Dirty | Backing::Saved(_)
            )
        {
            return Ok(IDLE_DELAY.saturating_sub(clock().duration_since(self.last_work)));
        }
        Ok(super::worker::RECONCILE)
    }
}

fn graph_digest(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut f = File::open(path)?;
    let mut sha = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let n = f.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        sha.update(&buffer[..n]);
    }
    // Existing checkpoints store SHA-256 of the raw file digest.
    Ok(crate::records::digest(&sha.finalize()))
}

impl Checkpoint {
    fn filename(&self) -> Result<&str> {
        self.path.to_str().context("invalid graph path")
    }

    fn valid(&self) -> Result<bool> {
        match graph_digest(&self.path) {
            Ok(digest) => Ok(digest == self.digest),
            Err(e)
                if e.downcast_ref::<std::io::Error>()
                    .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
            {
                Ok(false)
            }
            Err(e) => Err(e),
        }
    }
}

fn load_checkpoint(folder: &Path, db: &Connection) -> Result<Option<(i64, Graph)>> {
    let Some((id, digest)) = db
        .query_row(
            "SELECT last_id,digest FROM graph_checkpoint WHERE singleton=1",
            [],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?
    else {
        return Ok(None);
    };
    let checkpoint = Checkpoint {
        path: folder.join("semantic.usearch"),
        digest,
    };
    match checkpoint.valid() {
        Ok(true) => {}
        Ok(false) => return Ok(None),
        Err(error) => {
            eprintln!("Ori cannot read the graph checkpoint, rebuilding from SQLite: {error:#}");
            return Ok(None);
        }
    }
    // AUTOINCREMENT prevents new rows in the checkpoint prefix, but deletions can outlive their queue entries.
    let (committed, tail) = db.query_row(
        "SELECT count(*), EXISTS(SELECT 1 FROM embeddings WHERE id>?1) FROM embeddings WHERE id<=?1",
        [id], |r| Ok((r.get::<_, usize>(0)?, r.get::<_, bool>(1)?)),
    )?;
    let index = new_index()?;
    let path = checkpoint.filename()?;
    let result = if tail {
        index.load(path)
    } else {
        index.view(path)
    };
    if result.is_err() || index.size() != committed {
        return Ok(None);
    }
    let backing = if tail {
        Backing::Dirty
    } else {
        Backing::Mapped(checkpoint)
    };
    Ok(Some((id, Graph { index, backing })))
}

fn checkpoint(engine: &Engine, folder: &Path, db: &Connection, idle: bool) -> Result<()> {
    let graph = engine.graph.read().unwrap();
    match graph.backing {
        Backing::Mapped(_) | Backing::Empty => return Ok(()),
        Backing::Dirty if graph.index.size() == 0 => {
            db.execute("DELETE FROM graph_checkpoint", [])?;
            drop(graph);
            *engine.graph.write().unwrap() = Graph::empty()?;
            return Ok(());
        }
        Backing::Dirty => {
            drop(graph);
            let tip = db.query_row("SELECT coalesce(max(id),0) FROM embeddings", [], |r| {
                r.get::<_, i64>(0)
            })?;
            save_checkpoint(engine, folder, db, tip)?;
        }
        Backing::Saved(_) => drop(graph),
    }
    if !idle {
        return Ok(());
    }
    let graph = engine.graph.read().unwrap();
    let Backing::Saved(saved) = &graph.backing else {
        unreachable!()
    };
    if !saved.valid()? {
        drop(graph);
        engine.graph.write().unwrap().backing = Backing::Dirty;
        anyhow::bail!("checkpoint changed before mapping");
    }
    let index = new_index()?;
    index.view(saved.filename()?)?;
    ensure!(
        index.size() == graph.index.size(),
        "mapped checkpoint size changed"
    );
    let backing = Backing::Mapped(saved.clone());
    drop(graph);
    *engine.graph.write().unwrap() = Graph { index, backing };
    Ok(())
}

fn save_checkpoint(engine: &Engine, folder: &Path, db: &Connection, tip: i64) -> Result<()> {
    let tmp = tempfile::Builder::new()
        .prefix(".graph-")
        .tempfile_in(folder)?;
    engine
        .graph
        .read()
        .unwrap()
        .index
        .save(tmp.path().to_str().context("invalid graph path")?)?;
    tmp.as_file().sync_all()?;
    let digest = graph_digest(tmp.path())?;
    #[cfg(test)]
    super::checkpoint_tests::wait(engine, super::checkpoint_tests::Step::Rename);
    tmp.persist(folder.join("semantic.usearch"))?;
    File::open(folder)?.sync_all()?;
    #[cfg(test)]
    super::checkpoint_tests::wait(engine, super::checkpoint_tests::Step::Commit);
    db.execute(
        "INSERT OR REPLACE INTO graph_checkpoint VALUES(1,?,?)",
        params![tip, digest],
    )?;
    engine.graph.write().unwrap().backing = Backing::Saved(Checkpoint {
        path: folder.join("semantic.usearch"),
        digest,
    });
    Ok(())
}

fn batch(
    db: &mut Connection,
    reader: &mut super::reader::Reader<'_>,
    engine: &Engine,
) -> Result<bool> {
    let removed = db
        .prepare("SELECT id FROM removed_embeddings LIMIT 128")?
        .query_map([], |r| r.get::<_, i64>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if !removed.is_empty() {
        let present = {
            let graph = engine.graph.read().unwrap();
            removed.iter().any(|id| graph.index.contains(*id as u64))
        };
        if present {
            engine.promote(db)?;
        }
        let mut graph = engine.graph.write().unwrap();
        let tx = db.transaction()?;
        for id in &removed {
            if graph.index.contains(*id as u64) {
                graph.index.remove(*id as u64)?;
                graph.backing = Backing::Dirty;
            }
            tx.execute("DELETE FROM removed_embeddings WHERE id=?", [id])?;
        }
        tx.commit()?;
    }
    let jobs = db
        .prepare_cached("SELECT j.source_id,j.next_byte FROM semantic_jobs j JOIN sources s ON s.id=j.source_id JOIN projects p USING(project) WHERE p.state<>'unavailable' ORDER BY j.source_id LIMIT ?")?
        .query_map([BATCH], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, usize>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut chunks = Vec::new();
    for (id, start) in jobs {
        let row = match super::reader::Indexed::load(db, id) {
            Ok(row) => row,
            Err(e) if e.is::<crate::search::StaleSource>() => continue,
            Err(e) => return Err(e),
        };
        if !matches!(row.state.as_str(), "ready" | "indexing_text") || start >= row.length {
            continue;
        }
        let data = match reader.range(db, &row, start, SEGMENT + 4) {
            Ok(bytes) => bytes,
            Err(error) if error.is::<crate::search::StaleSource>() => {
                super::publication::invalidate(db, &row)?;
                continue;
            }
            Err(error) => return Err(error),
        };
        let final_chunk = data.len() <= SEGMENT;
        let n = usize::min(SEGMENT, data.len());
        let text = match std::str::from_utf8(&data[..n]) {
            Ok(s) => s,
            Err(e) => std::str::from_utf8(&data[..e.valid_up_to()])?,
        };
        let end = if final_chunk {
            text.len()
        } else {
            text.char_indices()
                .rev()
                .take(64)
                .find(|(_, c)| c.is_whitespace())
                .map_or(text.len(), |(i, c)| i + c.len_utf8())
        };
        let resume = !final_chunk
            && row.length > super::reader::LOG_BLOCK
            && row.identity.file.is_empty()
            && row.identity.part != "log";
        chunks.push((row, start, start + end, final_chunk, text[..end].to_owned()));
        if resume {
            break;
        }
    }
    if chunks.is_empty() {
        return Ok(!removed.is_empty());
    }
    let input = chunks.iter().map(|c| c.4.clone()).collect::<Vec<_>>();
    let encoded = engine.model.get().unwrap().encode(&input);
    engine.promote(db)?;
    let mut added = Vec::new();
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    for ((row, start, end, done, _), v) in chunks.into_iter().zip(encoded) {
        let id = row.id;
        let current = row.current(&tx)?
            && tx
                .prepare_cached(
                    "SELECT EXISTS(SELECT 1 FROM semantic_jobs WHERE source_id=? AND next_byte=?)",
                )?
                .query_row(params![id, start], |r| r.get::<_, bool>(0))?;
        if !current {
            continue;
        }
        if end > start
            && v.iter().all(|value| value.is_finite())
            && v.iter().any(|value| *value != 0.)
        {
            let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
            tx.execute(
                "INSERT INTO embeddings(source_id,start_byte,end_byte,vector) VALUES(?,?,?,?)",
                params![id, start, end, bytes],
            )?;
            added.push((tx.last_insert_rowid(), v));
        }
        if done {
            tx.execute("DELETE FROM semantic_jobs WHERE source_id=?", [id])?;
        } else {
            tx.execute(
                "UPDATE semantic_jobs SET next_byte=? WHERE source_id=?",
                params![end, id],
            )?;
        }
    }
    // Publish to the graph before the matching SQLite rows become visible to readers.
    let mut graph = engine.graph.write().unwrap();
    if !added.is_empty() {
        graph.backing = Backing::Dirty;
    }
    if let Err(error) = Engine::add(&graph.index, &added).and_then(|()| Ok(tx.commit()?)) {
        // SQLite may reuse these IDs after rollback.
        for (id, _) in added {
            graph.index.remove(id as u64)?;
        }
        return Err(error);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::super::publication::publish_vectors as publish;
    use super::*;

    #[test]
    fn graph_digest_matches_existing_checkpoints() -> Result<()> {
        let file = tempfile::NamedTempFile::new()?;
        std::fs::write(file.path(), b"graph")?;
        assert_eq!(
            graph_digest(file.path())?,
            "99ed33b4a31896bce020da0e631a9ed8d3ff2efaf192be1d80cf405b5ba722c2"
        );
        Ok(())
    }

    struct Fixture;
    impl crate::search::SourceReader for Fixture {
        fn record(
            &self,
            _: &str,
            _: &crate::search::Position,
            _: &str,
            key: &str,
        ) -> Result<crate::search::Record> {
            let text = if key == "1" {
                "piano music"
            } else {
                "volcanic eruption"
            };
            Ok(crate::search::Record {
                task: None,
                parts: [(
                    "file".into(),
                    crate::search::Source {
                        revision: "1".into(),
                        text: text.into(),
                        part: "file".into(),
                        ..Default::default()
                    },
                )]
                .into(),
            })
        }
        fn open(&self, _: &str, _: &str, _: &str) -> Result<File> {
            unreachable!()
        }
    }
    fn process(db: &mut Connection, folder: &Path, engine: &Engine) -> Result<bool> {
        batch(
            db,
            &mut super::super::reader::Reader::new(&Fixture, folder),
            engine,
        )
    }
    fn insert(db: &Connection, key: &str, text: &str) -> Result<()> {
        db.execute("INSERT INTO sources(project,family,source_key,part,owner,kind,revision,byte_len,digest,state)
        VALUES('test','artifact',?,'file',0,'file','1',?,?,'ready')",params![key,text.len(),crate::records::digest(text)])?;
        publish(db, db.last_insert_rowid())
    }
    fn replace(db: &Connection) -> Result<()> {
        let text = "volcanic eruption";
        db.execute(
            "UPDATE sources SET source_key='3',byte_len=?,digest=?",
            params![text.len(), crate::records::digest(text)],
        )?;
        publish(db, 1)
    }
    fn fixture(folder: &Path) -> Result<(Connection, Engine)> {
        let db = Connection::open(folder.join("corpus.db"))?;
        db.execute_batch(include_str!("schema.sql"))?;
        install(&db)?;
        db.execute("INSERT INTO projects(project) VALUES('test')", [])?;
        insert(&db, "1", "piano music")?;
        let engine = Engine::new()?;
        assert!(engine.model.set(load_model()?.0).is_ok());
        Ok((db, engine))
    }

    #[test]
    fn consecutive_segments_reuse_each_large_note_projection() -> Result<()> {
        use super::super::reader::Reader;
        use crate::search::{Position, Record, Source, SourceReader};
        struct Notes {
            projections: std::cell::Cell<usize>,
            body: String,
            path: PathBuf,
        }
        impl SourceReader for Notes {
            fn record(&self, _: &str, _: &Position, family: &str, key: &str) -> Result<Record> {
                if family == "artifact" {
                    return Ok(Record {
                        task: None,
                        parts: [(
                            "file".into(),
                            Source {
                                part: "file".into(),
                                revision: "1".into(),
                                disk: self.path.to_str().unwrap().into(),
                                expected_hash: crate::records::digest(&self.body),
                                ..Default::default()
                            },
                        )]
                        .into(),
                    });
                }
                self.projections.set(self.projections.get() + 1);
                Ok(Record {
                    task: None,
                    parts: [(
                        "note:0:note".into(),
                        Source {
                            revision: "1".into(),
                            part: "note:0:note".into(),
                            owner: key.parse()?,
                            text: self.body.clone(),
                            ..Default::default()
                        },
                    )]
                    .into(),
                })
            }
            fn open(&self, _: &str, _: &str, _: &str) -> Result<File> {
                Ok(File::open(&self.path)?)
            }
        }
        let dir = tempfile::tempdir()?;
        let (mut db, engine) = fixture(dir.path())?;
        db.execute("DELETE FROM sources", [])?;
        let notes = Notes {
            projections: std::cell::Cell::new(0),
            body: "music ".repeat(360_000),
            path: dir.path().join("managed.txt"),
        };
        let hash = crate::records::digest(&notes.body);
        for owner in [1, 2] {
            db.execute("INSERT INTO sources(project,family,source_key,part,owner,kind,revision,byte_len,digest,state)
                VALUES('test','entry',?1,'note:0:note',?1,'entry','1',?2,?3,'ready')",params![owner,notes.body.len(),hash])?;
            publish(&db, db.last_insert_rowid())?;
        }
        db.execute(
            "UPDATE semantic_jobs SET next_byte=?",
            [notes.body.len() - 4 * SEGMENT],
        )?;
        let mut projection = None;
        let mut batches = 0;

        while Reader::process(&notes, dir.path(), &mut projection, |reader| {
            batch(&mut db, reader, &engine)
        })? {
            batches += 1;
            assert!(batches <= 2 * 4, "note indexing after {batches} batches");
        }
        assert_eq!(notes.projections.get(), 2);
        assert!(projection.is_none());
        assert_eq!(
            db.query_row("SELECT count(*) FROM embeddings", [], |r| r
                .get::<_, usize>(0))?,
            8
        );
        std::fs::write(&notes.path, &notes.body)?;
        let stamp = super::super::reader::stamp(&notes.path.metadata()?);
        db.execute("INSERT INTO sources(id,project,family,source_key,part,owner,kind,revision,byte_len,digest,state,disk_path,expected_hash,fingerprint)
            VALUES(1,'test','artifact','1','file',0,'file','1',?1,?2,'ready',?3,?2,?4)",params![notes.body.len(),hash,notes.path.to_str(),stamp])?;
        for id in 1..=3 {
            publish(&db, id)?;
        }
        db.execute(
            "UPDATE semantic_jobs SET next_byte=?1-CASE source_id WHEN 1 THEN 8 ELSE 4 END*?2",
            params![notes.body.len(), SEGMENT],
        )?;
        notes.projections.set(0);
        let mut batches = 0;

        while Reader::process(&notes, dir.path(), &mut projection, |reader| {
            batch(&mut db, reader, &engine)
        })? {
            batches += 1;
            assert!(
                batches <= 8 + 2 * 4,
                "mixed indexing after {batches} batches"
            );
        }
        let semantic = notes.projections.replace(0);
        db.execute("UPDATE sources SET state='indexing_text'", [])?;
        let mut batches = 0;

        while Reader::process(&notes, dir.path(), &mut projection, |reader| {
            super::super::files::index_passage(&mut db, reader)
        })? {
            batches += 1;
            assert!(
                batches <= 3 * notes.body.len().div_ceil(super::super::files::INLINE),
                "passage indexing after {batches} batches"
            );
        }
        let passages = notes.projections.replace(0);
        assert_eq!((semantic, passages), (2, 2));
        Ok(())
    }

    fn published(folder: &Path) -> Result<(Connection, Engine)> {
        let (mut db, engine) = fixture(folder)?;
        assert!(process(&mut db, folder, &engine)?);
        save_checkpoint(&engine, folder, &db, 1)?;
        assert!(folder.join("semantic.usearch").is_file());
        assert_eq!(
            db.query_row("SELECT last_id FROM graph_checkpoint", [], |r| r
                .get::<_, i64>(0))?,
            1
        );
        Ok((db, engine))
    }

    #[test]
    fn unreadable_checkpoint_at_startup_restores_committed_vectors() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let folder = dir.path();
        let (db, _engine) = published(folder)?;
        let path = folder.join("semantic.usearch");
        std::fs::rename(&path, folder.join("original"))?;
        std::fs::create_dir(&path)?;
        let restarted = Arc::new(Engine::new()?);
        assert_eq!(restore_graph(&Arc::downgrade(&restarted), folder, &db)?, 0);
        assert_committed_vector(&db, &restarted, 1)?;
        std::fs::remove_dir(&path)?;
        checkpoint(&restarted, folder, &db, true)?;
        assert!(matches!(
            restarted.graph.read().unwrap().backing,
            Backing::Mapped(_)
        ));
        Ok(())
    }

    #[test]
    fn periodic_save_on_first_idle_poll_preserves_remap_deadline() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let folder = dir.path();
        let (mut db, engine) = fixture(folder)?;
        let start = Instant::now();
        let mut schedule = CheckpointSchedule::new(start);
        let boundary = start + SAVE_INTERVAL;
        let tick = Duration::from_millis(1);
        let last_work = boundary - tick;
        assert!(process(&mut db, folder, &engine)?);
        schedule.after_batch(&engine, folder, &db, true, || last_work)?;
        assert!(!process(&mut db, folder, &engine)?);
        let delay = schedule.after_batch(&engine, folder, &db, false, || boundary + tick)?;
        assert!(matches!(
            engine.graph.read().unwrap().backing,
            Backing::Saved(_)
        ));
        assert_eq!(boundary + tick + delay, last_work + IDLE_DELAY);
        let writes = db.total_changes();
        schedule.after_batch(&engine, folder, &db, false, || boundary + tick + delay)?;
        assert!(matches!(
            engine.graph.read().unwrap().backing,
            Backing::Mapped(_)
        ));
        assert_eq!(db.total_changes(), writes);
        Ok(())
    }

    #[test]
    fn periodic_checkpoint_maps_when_idle_and_retires_decreasing_tips() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let folder = dir.path();
        let (mut db, engine) = fixture(folder)?;
        assert!(process(&mut db, folder, &engine)?);
        checkpoint(&engine, folder, &db, false)?;
        assert!(matches!(
            engine.graph.read().unwrap().backing,
            Backing::Saved(_)
        ));
        let writes = db.total_changes();
        checkpoint(&engine, folder, &db, true)?;
        db.execute("INSERT INTO removed_embeddings VALUES(999)", [])?;
        assert!(process(&mut db, folder, &engine)?);
        assert!(!process(&mut db, folder, &engine)?);
        checkpoint(&engine, folder, &db, true)?;
        assert_eq!(db.total_changes(), writes + 2);
        assert!(matches!(
            engine.graph.read().unwrap().backing,
            Backing::Mapped(_)
        ));
        for key in ["2", "3"] {
            insert(&db, key, "volcanic eruption")?;
            assert!(process(&mut db, folder, &engine)?);
            assert!(matches!(
                engine.graph.read().unwrap().backing,
                Backing::Dirty
            ));
        }
        checkpoint(&engine, folder, &db, true)?;
        for id in (1..=3).rev() {
            db.execute("DELETE FROM embeddings WHERE id=?", [id])?;
            assert!(process(&mut db, folder, &engine)?);
            checkpoint(&engine, folder, &db, true)?;
            assert!(!engine.graph.read().unwrap().index.contains(id as u64));
            if id > 1 {
                assert!(matches!(
                    engine.graph.read().unwrap().backing,
                    Backing::Mapped(_)
                ));
                let (tip, graph) = load_checkpoint(folder, &db)?.unwrap();
                assert_eq!(tip, id - 1);
                assert_eq!(graph.index.size(), tip as usize);
            }
        }
        assert!(load_checkpoint(folder, &db)?.is_none());
        assert_eq!(
            engine.graph.read().unwrap().index.capacity(),
            new_index()?.capacity()
        );
        Ok(())
    }

    #[test]
    fn failed_publication_and_promotion_keep_committed_vectors_readable() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let folder = dir.path();
        let (mut db, engine) = fixture(folder)?;
        assert!(process(&mut db, folder, &engine)?);
        db.execute_batch("CREATE TRIGGER fail_save BEFORE INSERT ON graph_checkpoint BEGIN SELECT RAISE(ABORT,'failed save'); END")?;
        assert_eq!(
            checkpoint(&engine, folder, &db, true)
                .unwrap_err()
                .to_string(),
            "failed save"
        );
        assert_committed_vector(&db, &engine, 1)?;
        db.execute_batch("DROP TRIGGER fail_save")?;
        checkpoint(&engine, folder, &db, false)?;
        let path = folder.join("semantic.usearch");
        let backup = folder.join("backup");
        std::fs::rename(&path, &backup)?;
        assert!(checkpoint(&engine, folder, &db, true).is_err());
        assert_committed_vector(&db, &engine, 1)?;
        checkpoint(&engine, folder, &db, true)?;
        std::fs::rename(&path, &backup)?;
        std::fs::create_dir(&path)?;
        insert(&db, "2", "volcanic eruption")?;
        assert!(process(&mut db, folder, &engine).is_err());
        assert_committed_vector(&db, &engine, 1)?;
        std::fs::remove_dir(&path)?;
        assert!(process(&mut db, folder, &engine)?);
        checkpoint(&engine, folder, &db, true)?;
        assert_committed_vector(&db, &engine, 1)?;
        assert_committed_vector(&db, &engine, 2)?;
        Ok(())
    }

    #[test]
    fn complete_checkpoint_maps_without_changing_exact_or_filtered_results() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let folder = dir.path();
        let (mut db, engine) = fixture(folder)?;
        let ids = (1..=4097_u64).collect::<Vec<_>>();
        let tx = db.transaction()?;
        for &id in &ids {
            let vector = (0..WIDTH)
                .map(|i| ((i as u64 + 1) * id) as f32)
                .map(f32::sin)
                .collect::<Vec<_>>();
            let bytes = vector
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>();
            tx.execute(
                "INSERT INTO embeddings(source_id,start_byte,end_byte,vector) VALUES(1,?1,?1+1,?2)",
                params![id, bytes],
            )?;
        }
        tx.commit()?;
        let engine = Arc::new(engine);
        let weak = Arc::downgrade(&engine);
        restore_graph(&weak, folder, &db)?;
        save_checkpoint(&engine, folder, &db, 4097)?;
        let search = |n| engine.matches("music", &ids[..n], 20, |id| id % 3 == 0);
        let below = search(4095)?;
        let exact = search(4096)?;
        let filtered = search(4097)?;
        assert!(!exact.is_empty() && !filtered.is_empty());
        assert_eq!(restore_graph(&weak, folder, &db)?, 4097);
        assert_eq!(search(4095)?, below);
        assert_eq!(search(4096)?, exact);
        assert_eq!(search(4097)?, filtered);
        let heap = engine.graph.read().unwrap().index.memory_usage();
        assert!(
            heap < ids.len() * WIDTH * 4,
            "restored index allocated {heap} bytes"
        );
        Ok(())
    }

    #[test]
    fn restart_after_commit_before_checkpoint_replays_committed_vectors() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let folder = dir.path();
        {
            let (mut db, engine) = published(folder)?;
            insert(&db, "2", "volcanic eruption")?;
            assert!(process(&mut db, folder, &engine)?);
        }
        let db = Connection::open(folder.join("corpus.db"))?;
        let engine = Arc::new(Engine::new()?);
        for _ in 0..2 {
            assert_eq!(restore_graph(&Arc::downgrade(&engine), folder, &db)?, 1);
            assert_eq!(engine.graph.read().unwrap().index.size(), 2);
            assert_committed_vector(&db, &engine, 1)?;
            assert_committed_vector(&db, &engine, 2)?;
        }
        Ok(())
    }

    #[test]
    fn restart_after_commit_before_checkpoint_excludes_retired_embeddings() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let folder = dir.path();
        {
            let (mut db, engine) = published(folder)?;
            replace(&db)?;
            assert!(process(&mut db, folder, &engine)?);
            assert!(!process(&mut db, folder, &engine)?);
        }
        let db = Connection::open(folder.join("corpus.db"))?;
        let engine = Arc::new(Engine::new()?);
        for _ in 0..2 {
            restore_graph(&Arc::downgrade(&engine), folder, &db)?;
            assert!(
                !engine.graph.read().unwrap().index.contains(1),
                "checkpoint revived retired embedding"
            );
            assert_committed_vector(&db, &engine, 2)?;
        }
        Ok(())
    }

    #[test]
    fn failed_commit_does_not_shadow_reused_embedding_id() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let (mut db, engine) = fixture(dir.path())?;
        db.execute_batch("CREATE TABLE fail_commit(id INTEGER REFERENCES sources(id) DEFERRABLE INITIALLY DEFERRED);
        CREATE TRIGGER fail_batch AFTER INSERT ON embeddings BEGIN
          INSERT INTO fail_commit VALUES(-1);
        END;")?;
        let error = process(&mut db, dir.path(), &engine).unwrap_err();
        assert_eq!(error.to_string(), "FOREIGN KEY constraint failed");
        assert_eq!(
            db.query_row("SELECT count(*) FROM embeddings", [], |r| r
                .get::<_, i64>(0))?,
            0
        );
        let after_rollback = engine.graph.read().unwrap().index.size();
        db.execute_batch("DROP TRIGGER fail_batch;")?;
        replace(&db)?;
        assert!(process(&mut db, dir.path(), &engine)?);
        assert_committed_vector(&db, &engine, 1)?;
        assert_eq!(after_rollback, 0);
        Ok(())
    }

    fn assert_committed_vector(db: &Connection, engine: &Engine, id: u64) -> Result<()> {
        let bytes = db.query_row("SELECT vector FROM embeddings WHERE id=?", [id], |r| {
            r.get::<_, Vec<u8>>(0)
        })?;
        let mut vector = vec![0f32; WIDTH];
        let graph = engine.graph.read().unwrap();
        assert_eq!(graph.index.get(id, &mut vector)?, 1);
        assert!(
            vector.iter().flat_map(|v| v.to_le_bytes()).eq(bytes),
            "graph differs from committed vector"
        );
        Ok(())
    }

    #[test]
    fn queued_offsets_survive_restart_and_blocked_files_retire() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let path = tmp.path().join("corpus.db");
        let db = Connection::open(&path)?;
        db.execute_batch(include_str!("schema.sql"))?;
        install(&db)?;
        db.execute_batch("INSERT INTO projects(project) VALUES('test');
        INSERT INTO sources(project,family,source_key,part,owner,kind,revision,byte_len,state)
          VALUES('test','artifact','1','file',0,'file','1',6,'ready'),
                ('test','artifact','2','file',0,'file','2',1,'no_text');
        INSERT INTO embeddings(source_id,start_byte,end_byte,vector) VALUES(1,0,6,X'01'),(2,0,1,X'02');
        INSERT INTO graph_checkpoint VALUES(1,2,'persisted');
        DELETE FROM semantic_jobs;
        INSERT INTO semantic_jobs(source_id) VALUES(2);")?;
        publish(&db, 2)?;
        let count = |db: &Connection, t: &str| -> Result<i64> {
            Ok(db.query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get(0))?)
        };
        assert_eq!(count(&db, "semantic_jobs")?, 0);
        assert_eq!(count(&db, "embeddings")?, 1);
        assert_eq!(count(&db, "graph_checkpoint")?, 1);
        assert_eq!(
            db.query_row("SELECT id FROM removed_embeddings", [], |r| r
                .get::<_, i64>(0))?,
            2
        );
        for state in ["missing", "pending", "unsupported", "no_text"] {
            db.execute("UPDATE sources SET state=? WHERE id=2", [state])?;
            publish(&db, 2)?;
            assert_eq!(count(&db, "semantic_jobs")?, 0);
        }
        db.execute("UPDATE sources SET state='indexing_text' WHERE id=2", [])?;
        publish(&db, 2)?;
        db.execute("UPDATE semantic_jobs SET next_byte=1 WHERE source_id=2", [])?;
        db.execute("UPDATE sources SET state='ready' WHERE id=2", [])?;
        drop(db);
        let db = Connection::open(path)?;
        assert_eq!(
            db.query_row(
                "SELECT next_byte FROM semantic_jobs WHERE source_id=2",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            1
        );
        db.execute("UPDATE sources SET state='missing' WHERE id=2", [])?;
        publish(&db, 2)?;
        assert_eq!(count(&db, "semantic_jobs")?, 0);
        db.execute(
            "UPDATE sources SET state='ready',byte_len=12 WHERE id=2",
            [],
        )?;
        publish(&db, 2)?;
        assert_eq!(
            db.query_row(
                "SELECT next_byte FROM semantic_jobs WHERE source_id=2",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        Ok(())
    }
}
