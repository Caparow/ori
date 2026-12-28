use super::*;
use crate::{error::ErrorCode, records::digest};
use std::sync::{Arc, Mutex, Weak};

// One project, current task titles, descriptions and notes, one exact match per source.
pub(crate) struct Memory {
    source: Weak<dyn SearchSource>,
    project: String,
    index: Mutex<Option<Index>>,
}

#[derive(Default)]
struct Index {
    checkpoint: Checkpoint,
    rows: BTreeMap<i64, Source>,
    entries: BTreeMap<i64, Entry>,
}

fn pin(project: &str, row: &Source) -> String {
    format!(
        "{}:{}",
        row.owner,
        digest(&format!(
            "{project}:{}:{}:{}",
            row.part, row.revision, row.text
        ))
    )
}

impl Memory {
    pub(crate) fn new(source: Weak<dyn SearchSource>, project: String) -> Self {
        Self {
            source,
            project,
            index: Mutex::new(None),
        }
    }

    fn source(&self, project: &str) -> Result<Arc<dyn SearchSource>, OriError> {
        assert_eq!(project, self.project);
        self.source
            .upgrade()
            .ok_or_else(|| OriError::new(ErrorCode::Internal, "source stopped"))
    }

    pub(crate) fn advance(&self) -> Result<(), OriError> {
        const MAX_ROWS: usize = 32;
        const MAX_BYTES: usize = 4096;
        let source = self.source(&self.project)?;
        let mut guard = self.index.lock().unwrap();
        let index = guard.as_mut().unwrap();
        let batch = source
            .collect(&self.project, std::mem::take(&mut index.checkpoint))
            .map_err(OriError::classify)?;
        assert!(batch.done, "fixture exceeded one batch");
        if batch.reset {
            index.rows.clear();
            index.entries.clear();
        }
        for change in batch.changes.into_iter().filter(|c| c.family == "entry") {
            let owner = change.key.parse::<i64>().unwrap();
            index.rows.retain(|_, row| row.owner != owner);
            index.entries.remove(&owner);
            if let Some(entry) = change.entry {
                index.entries.insert(owner, entry);
            }
            for (offset, row) in change
                .sources
                .into_iter()
                .filter(|r| !r.history && matches!(r.field, "description" | "title" | "note"))
                .enumerate()
            {
                assert!(row.text.len() <= MAX_BYTES);
                assert!(offset < MAX_ROWS);
                let id = owner * MAX_ROWS as i64 + offset as i64;
                index.rows.insert(id, row);
                assert!(index.rows.len() <= MAX_ROWS);
            }
        }
        index.checkpoint = batch.next;
        Ok(())
    }
}

impl SearchEngine for Memory {
    fn start(&self) -> Result<(), OriError> {
        assert!(
            self.index
                .lock()
                .unwrap()
                .replace(Index::default())
                .is_none()
        );
        self.advance()
    }

    fn query(&self, mut q: SearchQuery) -> Result<Page, OriError> {
        assert_eq!(q.mode, SearchMode::Exact);
        let project = q.project.as_deref().unwrap();
        let source = self.source(project)?;
        let guard = self.index.lock().unwrap();
        let index = guard.as_ref().unwrap();
        let position = &index.checkpoint.position;
        let live = source.live(project, position).map_err(OriError::classify)?;
        let partial = !live.same_history
            || live.position.seq != position.seq
            || live.position.generation != position.generation;
        let cursor = q.cursor.take();
        let fingerprint =
            digest(&serde_json::to_vec(&(&q, &position.stamp, &live.position.stamp)).unwrap());
        let start = match cursor {
            None => 0,
            Some(token) => token
                .strip_prefix(&fingerprint)
                .and_then(|v| v.parse().ok())
                .ok_or_else(|| OriError::new(ErrorCode::CursorStale, "query changed"))?,
        };
        let limit = q.limit.unwrap();
        let mut matches = index
            .rows
            .values()
            .filter(|row| {
                live.same_history
                    && row.text.contains(&q.text)
                    && q.field
                        .as_ref()
                        .is_none_or(|fields| fields.iter().any(|f| f == row.field))
            })
            .skip(start);
        let items = matches
            .by_ref()
            .take(limit)
            .map(|row| Hit {
                source: None,
                flow_state: index.entries[&row.owner].flow_state.clone(),
                wait_key: index.entries[&row.owner].wait_key.clone(),
                r#type: "task".into(),
                field: row.field.into(),
                text: row.text.clone(),
                hit: pin(project, row),
                line: 1,
                project: None,
                task: Some(row.location.clone()),
                artifact: None,
                truncated: false,
                semantic_only: false,
                page: None,
                details: None,
            })
            .collect();
        Ok(Page {
            partial,
            unavailable_count: 0,
            lexical_matches: None,
            items,
            coverage: partial.then(|| {
                vec![Coverage {
                    project: project.into(),
                    state: "indexing".into(),
                    partial,
                    unavailable_count: 0,
                    pending_files: 0,
                    error: None,
                    semantic: None,
                    details: None,
                }]
            }),
            next_cursor: matches
                .next()
                .map(|_| format!("{fingerprint}{}", start + limit)),
        })
    }

    fn read(&self, request: SourceRequest) -> Result<SourcePage, OriError> {
        let project = request.project;
        let source = self.source(&project)?;
        let guard = self.index.lock().unwrap();
        let index = guard.as_ref().unwrap();
        let (id, row) = index
            .rows
            .iter()
            .find(|(_, r)| pin(&project, r) == request.hit)
            .ok_or_else(|| OriError::new(ErrorCode::NotFound, "unknown pin"))?;
        let identity = Identity {
            family: "entry".into(),
            key: row.owner.to_string(),
            part: row.part.clone(),
            owner: row.owner,
            revision: row.revision.clone(),
            digest: digest(&row.text),
            file: String::new(),
            expected_hash: String::new(),
        };
        let record = source
            .record(
                &project,
                &index.checkpoint.position,
                &identity.family,
                &identity.key,
            )
            .map_err(OriError::classify)?;
        record.resolve(&identity).map_err(OriError::classify)?;
        let task_id = record.task.map(|task| task.id);
        let offset = request.offset.unwrap() as usize;
        let end = offset
            .saturating_add(request.limit.unwrap())
            .min(row.text.len());
        let text = row
            .text
            .get(offset..row.text.floor_char_boundary(end))
            .filter(|s| !s.is_empty() || offset == row.text.len())
            .ok_or_else(|| OriError::new(ErrorCode::InvalidArgument, "invalid byte range"))?;
        Ok(SourcePage {
            project,
            source_id: *id,
            source_family: identity.family,
            source_kind: row.kind.into(),
            task_id,
            label: row.label.clone(),
            location: row.location.clone(),
            revision: identity.revision,
            digest: identity.digest,
            offset,
            next_offset: (end < row.text.len()).then_some(offset + text.len()),
            total_bytes: row.text.len(),
            text: text.into(),
        })
    }
}
