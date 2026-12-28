pub(super) mod collect;
use super::{Ledger, database, owners, work};
use crate::search::{
    Batch, Change, Checkpoint, Live, Position, Record, SearchSource, SourceReader, StaleSource,
    TaskSummary,
};
use anyhow::{Context, Result, ensure};
use collect::{FAMILIES, INDEPENDENT_EVENTS};
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    collections::HashSet,
    fs::{self, File},
    os::unix::fs::MetadataExt,
    path::Path,
};
const BATCH: i64 = 48;
const BYTE_BATCH: usize = 2 * 1024 * 1024;
pub(super) fn origin(db: &Connection, project: &str) -> Result<String> {
    let md = fs::metadata(super::project_data(std::path::Path::new(project)).join(database::NAME))?;
    let epoch: String = db.query_row("SELECT epoch FROM corpus_origin", [], |r| r.get(0))?;
    Ok(format!("search-parts-v3:{epoch}:{}:{}", md.dev(), md.ino()))
}

fn regular(project: &str, path: &str, hash: &str) -> Result<File> {
    let path = Path::new(path);
    if hash.is_empty() {
        crate::filesystem::physical_file(path)
    } else {
        let base = super::project_data(Path::new(project));
        let key = path
            .strip_prefix(&base)?
            .to_str()
            .context("invalid stored name")?;
        super::artifacts::open_object(&base, key, hash)
    }
}

pub(super) fn sequence(db: &Connection) -> Result<i64> {
    Ok(
        db.query_row("SELECT coalesce(max(seq),0) FROM corpus_changes", [], |r| {
            r.get(0)
        })?,
    )
}

fn live(db: &Connection, project: &str, indexed: &Position) -> Result<Live> {
    let position = Position {
        epoch: origin(db, project)?,
        generation: database::project_generation(db)?,
        stamp: database::commit_stamp(db)?,
        seq: sequence(db)?,
    };
    let same_history = indexed.epoch == position.epoch
        && indexed.seq <= position.seq
        && (indexed.generation == position.generation && indexed.stamp == position.stamp
            || indexed.generation < position.generation
                && database::has_commit(db, indexed.generation, &indexed.stamp)?);
    Ok(Live {
        position,
        same_history,
    })
}

fn collect_batch(db: &Connection, project: &str, cp: Checkpoint) -> Result<Batch> {
    let Live {
        mut position,
        same_history: same,
    } = live(db, project, &cp.position)?;
    let target = position.seq;
    let (mut family, mut row, mut seq) = if same {
        (cp.family, cp.row, cp.position.seq)
    } else {
        (0, 0, target)
    };
    let mut changes = Vec::new();
    let mut bytes = 0;
    while family < FAMILIES.len() && changes.len() < BATCH as usize && bytes < BYTE_BATCH {
        let f = &FAMILIES[family];
        let limit = BATCH - changes.len() as i64;
        let keys = f.keys(db, row, limit)?;
        if keys.is_empty() {
            family += 1;
            row = 0;
            continue;
        }
        for (pos, key) in keys {
            let change = collect::read(db, project, f.name, &key)?;
            bytes += change.sources.iter().map(|s| s.text.len()).sum::<usize>();
            changes.push(change);
            row = pos;
            if bytes >= BYTE_BATCH {
                break;
            }
        }
    }
    if family == FAMILIES.len()
        && changes.len() < BATCH as usize
        && bytes < BYTE_BATCH
        && seq < target
    {
        let mut stmt=db.prepare(&format!("SELECT c.seq,c.family,c.source_key,e.owner,
                json_extract(e.event,'$.type') IN {INDEPENDENT_EVENTS},h.entry_id
                FROM corpus_changes c LEFT JOIN work_events e ON c.family='event' AND e.id=c.source_key
                LEFT JOIN entry_status_history h ON c.family='status' AND h.id=c.source_key
                WHERE c.seq>? AND c.seq<=? ORDER BY c.seq LIMIT ?"))?;
        let mut rows = stmt.query(params![seq, target, BATCH - changes.len() as i64])?;
        let mut owners = HashSet::new();
        while let Some(r) = rows.next()? {
            seq = r.get(0)?;
            let family = r.get_ref(1)?.as_str()?;
            let key = r.get_ref(2)?.as_str()?;
            let independent = r.get::<_, Option<bool>>(4)?;
            let owner = match family {
                "decision" | "entry" => Some(key.parse::<i64>()?),
                "event" if independent == Some(false) => r.get(3)?,
                "status" => r.get(5)?,
                _ => None,
            };
            if let Some(id) = owner
                && owners.insert(id)
            {
                let change = collect::read(db, project, "entry", &id.to_string())?;
                bytes += change.sources.iter().map(|s| s.text.len()).sum::<usize>();
                changes.push(change);
            }
            if family == "event" && independent == Some(false) {
                // SQLite may reuse an indexed log's rowid before its deletion is collected.
                changes.push(Change {
                    family: family.into(),
                    key: key.into(),
                    entry: None,
                    sources: vec![],
                });
            } else if family == "artifact" || family == "event" {
                let change = collect::read(db, project, family, key)?;
                bytes += change.sources.iter().map(|s| s.text.len()).sum::<usize>();
                changes.push(change);
            }
            if bytes >= BYTE_BATCH {
                break;
            }
        }
    }
    let done = family == FAMILIES.len() && seq == target;

    position.seq = seq;
    Ok(Batch {
        next: Checkpoint {
            position,
            family,
            row,
        },
        target,
        reset: !same,
        changes,
        done,
    })
}

impl SearchSource for Ledger {
    fn listen(&self, listener: std::sync::Weak<dyn crate::search::ChangeListener>) {
        *self.search_listener.lock().unwrap() = Some(listener);
    }
    fn projects(&self) -> Result<Vec<String>> {
        self.projects()
    }
    fn known(&self, project: &str) -> Result<()> {
        self.known(project).map(|_| ())
    }
    fn resolve(&self, project: &str, task: &str) -> Result<i64> {
        self.read_native(project, |db| owners::resolve(db, task))
    }
    fn live(&self, project: &str, indexed: &Position) -> Result<Live> {
        self.read_native(project, |db| live(db, project, indexed))
    }
    fn collect(&self, project: &str, cp: Checkpoint) -> Result<Batch> {
        self.read_native(project, |db| collect_batch(db, project, cp))
    }
}

impl SourceReader for Ledger {
    fn log_window(
        &self,
        project: &str,
        indexed: &Position,
        identity: &crate::search::Identity,
        length: usize,
        range: std::ops::Range<usize>,
    ) -> Result<Option<crate::search::LogWindow>> {
        use std::io::{Read, Seek, SeekFrom};
        self.read_native(project, |db| {
            ensure!(
                origin(db, project)? == indexed.epoch && identity.key == identity.revision,
                StaleSource("conflict: log revision changed")
            );
            let event = identity.key.parse::<i64>()?;
            let mut lookup = db.prepare_cached(
                "SELECT t.public_id FROM work_events e JOIN task_ids t ON t.owner=e.owner
                 JOIN task_log_messages m ON m.event=e.id
                 WHERE e.id=? AND e.owner=? AND json_extract(e.event,'$.type')='log'",
            )?;
            let Some(task_id) = lookup
                .query_row(params![event, identity.owner], |r| r.get(0))
                .optional()?
            else {
                return Ok(None);
            };
            let mut blob =
                db.blob_open(rusqlite::MAIN_DB, "task_log_messages", "text", event, true)?;
            ensure!(
                blob.len() == length && range.end <= length,
                StaleSource("conflict: log length changed")
            );
            blob.seek(SeekFrom::Start(range.start as u64))?;
            let mut bytes = vec![0; range.len()];
            blob.read_exact(&mut bytes)?;
            Ok(Some(crate::search::LogWindow {
                task_id,
                part: collect::log(identity.owner, &identity.key),
                bytes,
            }))
        })
    }

    fn open(&self, project: &str, path: &str, hash: &str) -> Result<File> {
        regular(project, path, hash)
    }

    fn record(&self, project: &str, indexed: &Position, family: &str, key: &str) -> Result<Record> {
        self.read_native(project, |db| {
            ensure!(
                origin(db, project)? == indexed.epoch,
                StaleSource("conflict: search source epoch changed")
            );
            let change = collect::read(db, project, family, key)?;
            let source = change.sources.first();
            let owner = source.map_or(0, |s| s.owner);
            let (ancestors, ancestors_omitted) = if source.is_some_and(|s| s.is_task_source()) {
                work::ancestors(db, owner)?
            } else {
                (Vec::new(), 0)
            };
            let task = if let Some(entry) = change.entry {
                Some(TaskSummary {
                    ancestors,
                    ancestors_omitted,
                    id: entry.label,
                    disposition: entry.disposition,
                    flow_state: entry.flow_state,
                    wait_key: entry.wait_key,
                    title: entry.title,
                    revision: change.sources[0].revision.clone(),
                })
            } else if owner == 0 {
                None
            } else {
                let [state, key] = work::FLOW_COLUMNS;
                let flow_join = work::CURRENT_FLOW_JOIN;
                let mut lookup = db.prepare_cached(&format!(
                    "SELECT t.public_id,json_extract(n.data,'$.title'),n.revision,{state},{key},json_extract(n.data,'$.disposition')
                     FROM work_nodes n JOIN task_ids t ON t.owner=n.id {flow_join} WHERE n.id=?"
                ))?;
                Some(
                    lookup
                        .query_row([owner], |r| {
                            Ok(TaskSummary {
                                ancestors,
                                ancestors_omitted,
                                flow_state: r.get(3)?,
                                wait_key: r.get(4)?,
                                disposition: r.get(5)?,
                                id: r.get(0)?,
                                title: r.get(1)?,
                                revision: r.get::<_, i64>(2)?.to_string(),
                            })
                        })
                        .optional()?
                        .context(StaleSource("not_found: source owner removed"))?,
                )
            };
            Ok(Record {
                task,
                parts: change
                    .sources
                    .into_iter()
                    .map(|source| (source.part.clone(), source))
                    .collect(),
            })
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reused_event_id_removes_indexed_log() -> Result<()> {
        let (temp, ledger, project) = crate::ledger::tests::registered_project("project")?;
        let dir = temp.path().join("destination");
        fs::create_dir(&dir)?;
        let destination = ledger.register(dir.to_str().unwrap())?;
        let call = |op, mut args: serde_json::Value| {
            args["author"] = json!({"kind":"owner"});
            ledger.native_call(&project, op, &args)
        };
        let first = call("task_add", json!({"type":"task","title":"Moved"}))?;
        call("task_log", json!({"task":first["id"],"text":"Private log"}))?;
        let initial = ledger.collect(&project, Checkpoint::default())?;
        assert!(initial.done);
        let log = initial
            .changes
            .iter()
            .find(|c| c.family == "event")
            .unwrap();
        assert!(log.sources.iter().any(|s| s.text == "Private log"));

        call(
            "task_move",
            json!({"task":first["id"],"to_project":destination}),
        )?;
        let next = call("task_add", json!({"type":"task","title":"Replacement"}))?;
        call("task_note", json!({"task":next["id"],"text":"New note"}))?;
        ledger.read_native(&project, |db| {
            let event: String = db.query_row(
                "SELECT json_extract(event,'$.type') FROM work_events WHERE id=?",
                [&log.key],
                |r| r.get(0),
            )?;
            assert_eq!(event, "note");
            Ok(())
        })?;
        let update = ledger.collect(&project, initial.next)?;
        assert!(update.done && !update.reset);
        assert!(
            update
                .changes
                .iter()
                .any(|c| c.family == "event" && c.key == log.key && c.sources.is_empty()),
            "missing deletion for indexed log {}",
            log.key
        );
        Ok(())
    }

    #[test]
    fn local_linked_artifacts_require_physical_files_and_directories() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let data = root.join("inputs");
        fs::create_dir(&data)?;
        fs::write(data.join("note.txt"), b"notes")?;
        std::os::unix::fs::symlink(&data, root.join("alias"))?;
        std::os::unix::fs::symlink(data.join("note.txt"), root.join("alias.txt"))?;
        for path in [root.join("alias/note.txt"), root.join("alias.txt")] {
            assert!(
                regular(root.to_str().unwrap(), path.to_str().unwrap(), "").is_err(),
                "followed {}",
                path.display()
            );
        }
        Ok(())
    }
}
