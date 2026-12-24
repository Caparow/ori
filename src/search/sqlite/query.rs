mod rank;
mod scope;
#[cfg(test)]
mod tests;
use super::{
    reader::{Indexed, Reader},
    source_read::Pin,
};
use crate::search::{
    Coverage, CoverageDetails, Highlight, Hit, HitDetails, Page, Position, SearchMode, SearchQuery,
    SemanticCoverage, Unavailable,
};
use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rank::ranked;
use regex::Regex;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};
use std::ops::Range;

/// Source states that still await indexing; every other state except `ready` is unavailable.
const PENDING_STATES: [&str; 2] = ["pending", "indexing_text"];

/// The files of one project (bound as `?`) that can no longer be read, regardless of result filters.
fn unavailable_file_filter() -> String {
    format!(
        "f.project=? AND f.disk_path<>'' AND f.state NOT IN ('ready','{}')",
        PENDING_STATES.join("','")
    )
}

#[derive(Clone, Serialize, Deserialize)]
struct Cursor {
    fingerprint: String,
    source: i64,
    byte: usize,
    offset: usize,
    prefix: String,
}
impl Cursor {
    fn fingerprint(&self, q: &SearchQuery, clocks: &[Value]) -> String {
        crate::records::digest(
            &json!([q, clocks, self.source, self.byte, self.offset, self.prefix]).to_string(),
        )
    }
}
fn encode(c: &Cursor) -> Result<String> {
    Ok(URL_SAFE_NO_PAD.encode(serde_json::to_vec(c)?))
}
fn decode(cursor: &str) -> Result<Cursor> {
    (|| -> Result<Cursor> { Ok(serde_json::from_slice(&URL_SAFE_NO_PAD.decode(cursor)?)?) })()
        .context("invalid_argument: invalid search cursor")
}

struct Source {
    flow_state: Option<String>,
    wait_key: Option<String>,
    id: i64,
    project: String,
    task_id: Option<String>,
    task_title: Option<String>,
    task_status: Option<String>,
    task_archived: Option<bool>,
    task_type: Option<String>,
    key: String,
    family: String,
    kind: String,
    label: String,
    location: String,
    revision: String,
    digest: String,
    fingerprint: String,

    pages: Vec<usize>,
    field: String,
    artifact: Option<String>,
    epoch: String,
    part: String,
}
impl Source {
    fn load(db: &Connection, reader: &mut Reader<'_>, row: &Indexed) -> Result<Self> {
        let resolved = reader.resolve(row)?;
        let part = resolved.part;
        let identity = &row.identity;
        let (status,kind,pages,revision,history,archived) = db.prepare_cached(
            "SELECT d.status,e.kind,s.pages,o.revision,m.history,a.archived FROM sources s LEFT JOIN entries e USING(project,owner)
             LEFT JOIN search_owners a ON a.project=s.project AND a.owner=s.owner
             JOIN search_parts m ON m.source_id=s.id
             LEFT JOIN sources o ON o.project=s.project AND o.family='entry' AND o.source_key=CAST(s.owner AS TEXT) AND o.part='id'
             LEFT JOIN entry_details d ON d.project=s.project AND d.owner=s.owner WHERE s.id=?")?
            .query_row([row.id],|r|Ok((r.get(0)?,r.get(1)?,r.get::<_,String>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,bool>(4)?,r.get::<_,Option<bool>>(5)?)))?;
        ensure!(
            resolved.task.map(|task| &task.revision) == revision.as_ref()
                && history == part.history,
            crate::search::StaleSource("conflict: task or source history changed")
        );
        Ok(Self {
            id: row.id,
            flow_state: resolved.task.and_then(|t| t.flow_state.clone()),
            wait_key: resolved.task.and_then(|t| t.wait_key.clone()),
            project: row.project.clone(),
            task_id: resolved.task.map(|task| task.id.clone()),
            task_title: resolved.task.map(|task| task.title.clone()),
            task_status: status,
            task_archived: archived,
            task_type: kind,
            field: part.field.into(),
            artifact: part.artifact.clone(),
            epoch: row.position.epoch.clone(),
            part: identity.part.clone(),
            key: serde_json::to_string(&[&identity.family, &identity.key, &identity.part])?,
            family: identity.family.clone(),
            kind: part.kind.into(),
            label: part.label.clone(),
            location: part.location.clone(),
            revision: identity.revision.clone(),
            digest: identity.digest.clone(),
            fingerprint: row.fingerprint.clone(),
            pages: serde_json::from_str(&pages)?,
        })
    }
    fn read<'a>(
        db: &Connection,
        reader: &'a mut Reader<'_>,
        row: &Indexed,
    ) -> Result<(Self, std::borrow::Cow<'a, str>)> {
        Ok((Self::load(db, reader, row)?, reader.text(row)?))
    }
    fn hit(
        &self,
        q: &SearchQuery,
        t: &str,
        span: Range<usize>,
        line: usize,
        score: f32,
        via: &[&str],
    ) -> Hit {
        const MAX_MATCH: usize = 256;
        let Range { start, end } = span;
        let context = q.context.unwrap();
        let left = t[..start]
            .char_indices()
            .rev()
            .nth(context.saturating_sub(1))
            .map_or(0, |(i, _)| i);
        let left = if context == 0 { start } else { left };
        let stop = t[start..end]
            .char_indices()
            .nth(MAX_MATCH)
            .map_or(end, |(i, _)| start + i);
        let right = if stop < end {
            stop
        } else {
            t[end..]
                .char_indices()
                .nth(context)
                .map_or(t.len(), |(i, _)| end + i)
        };
        let snippet = &t[left..right];
        let hit = Pin {
            source: self.id,
            span,
        }
        .encode(
            &self.project,
            &self.epoch,
            &self.part,
            &self.revision,
            &self.digest,
            &self.fingerprint,
        );
        let page = (!self.pages.is_empty()).then(|| self.pages.partition_point(|p| *p <= start));
        let semantic_only = via == ["semantic"];
        let details = q.verbose.then(|| {
            let mut label = self.field.replace('_', " ");
            label[..1].make_ascii_uppercase();
            let highlights = if start < end && !semantic_only {
                vec![Highlight {
                    start_byte: start - left,
                    end_byte: stop - left,
                }]
            } else {
                Vec::new()
            };
            HitDetails {
                task_id: self.task_id.clone(),
                task_title: self.task_title.clone(),
                task_status: self.task_status.clone(),
                task_archived: self.task_archived,
                task_type: self.task_type.clone(),
                source_id: self.id,
                source_key: self.key.clone(),
                source_family: self.family.clone(),
                source_kind: self.kind.clone(),
                source_label: label,
                snippet_truncated_start: left > 0,
                snippet_truncated_end: right < t.len(),
                label: self.label.clone(),
                location: self.location.clone(),
                revision: self.revision.clone(),
                digest: self.digest.clone(),
                snippet: snippet.to_owned(),
                snippet_start_byte: left,
                start_byte: start,
                end_byte: end,
                score,
                matched_by: via.iter().map(|s| s.to_string()).collect(),
                highlights,
            }
        });
        Hit {
            flow_state: self.flow_state.clone(),
            wait_key: self.wait_key.clone(),
            r#type: self.task_type.as_deref().unwrap_or("artifact").into(),
            field: self.field.clone(),
            text: snippet.to_owned(),
            hit,
            line,
            project: (q.all || q.verbose).then(|| self.project.clone()),
            task: self.task_id.clone(),
            artifact: self.artifact.clone(),
            truncated: left > 0 || right < t.len(),
            semantic_only,
            page: (page.is_some() || q.verbose).then_some(page),
            details,
        }
    }
}

impl super::Engine {
    pub(super) fn search(&self, mut q: SearchQuery) -> Result<Page> {
        let limit = q.validate_and_take_limit()?;
        let running = self.running()?;
        let semantic = q.mode == SearchMode::Semantic;
        let engine = if semantic {
            Some(running.semantic.as_deref().ok_or_else(|| {
                crate::error::OriError::invalid_input(
                    "Semantic search is disabled.",
                    crate::search::SearchOptions::SEMANTIC_FIX,
                )
            })?)
        } else {
            None
        };
        let source = self.source()?;
        let task = if let Some(id) = &q.task {
            let project = q
                .project
                .as_deref()
                .context("invalid_argument: task_id requires a project")?;
            Some(source.resolve(project, id)?)
        } else {
            None
        };
        let projects = match &q.project {
            Some(p) => {
                source.known(p)?;
                vec![p.clone()]
            }
            None => source.projects()?,
        };
        let directory = &self.directory;
        let mut db = Connection::open_with_flags(
            directory.join("corpus.db"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
        super::cache::configure(&db)?;
        q.scope(&db)?;
        let db = db.transaction()?;
        let mut unavailable_count = 0;
        let semantic_error = engine.and_then(|e| e.error());
        let semantic_ready = engine.is_some_and(|e| e.ready());
        let folder = directory.join("text");
        let mut reader = Reader::new(source.as_ref(), &folder).with_updates(&running.updates);
        let mut coverage = Vec::new();
        let mut clocks = vec![json!(running.generation)];
        let mut partial = false;
        for project in projects {
            let (indexed, mut state, seq, target, error, stamp, epoch) = db
                .query_row(
                    "SELECT generation,state,seq,target,error,stamp,epoch FROM projects WHERE project=?",
                    [&project],
                    |r| {
                        Ok((
                            r.get::<_, i64>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, i64>(2)?,
                            r.get::<_, i64>(3)?,
                            r.get::<_, Option<String>>(4)?,
                            r.get::<_, String>(5)?,r.get::<_,String>(6)?,
                        ))
                    },
                )
                .optional()?
                .unwrap_or((0, "pending".into(), 0, 0, None, String::new(),String::new()));
            let live = source.live(
                &project,
                &Position {
                    epoch: epoch.clone(),
                    generation: indexed,
                    stamp: stamp.clone(),
                    seq,
                },
            );
            let (expected, live_stamp, same_history, live_error) = match live {
                Ok(live) => (
                    live.position.generation,
                    live.position.stamp,
                    live.same_history,
                    None,
                ),
                Err(error) => (
                    0,
                    String::new(),
                    false,
                    Some(crate::error::OriError::project_read(error)),
                ),
            };
            if live_error.is_some() {
                state = "unavailable".into();
            } else if !same_history && state != "unavailable" {
                state = "indexing".into();
            }
            if same_history && state != "unavailable" {
                q.select(&db, &project, task)?;
            }
            let states=db.prepare("SELECT s.state,count(*) FROM sources f INDEXED BY source_file_check CROSS JOIN eligible s ON s.id=f.id WHERE f.project=? AND f.disk_path<>'' GROUP BY s.state")?
                .query_map([&project],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?)))?.collect::<rusqlite::Result<BTreeMap<_,_>>>()?;
            let pending_files = PENDING_STATES
                .iter()
                .map(|state| states.get(*state).copied().unwrap_or(0))
                .sum::<i64>();
            let unavailable_files = db.query_row(
                &format!(
                    "SELECT count(*) FROM sources f INDEXED BY source_file_check WHERE {}",
                    unavailable_file_filter()
                ),
                [&project],
                |r| r.get::<_, i64>(0),
            )? + i64::from(live_error.is_some());
            unavailable_count += unavailable_files;
            let semantic_pending = if semantic {
                db.query_row("SELECT count(*) FROM semantic_jobs j JOIN eligible s ON s.id=j.source_id WHERE project=?",[&project],|r|r.get::<_,i64>(0))?
            } else {
                0
            };
            let pending_text:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM sources f INDEXED BY source_segments_pending CROSS JOIN eligible s ON s.id=f.id WHERE f.state='indexing_text' AND f.project=?)",[&project],|r|r.get(0))?;
            let missing = pending_text
                || state != "ready"
                || indexed != expected
                || live_stamp != stamp
                || pending_files > 0
                || (semantic
                    && (semantic_pending > 0 || !semantic_ready || semantic_error.is_some()));
            partial |= missing;
            let version = db
                .query_row(
                    "SELECT exact,vectors FROM query_versions WHERE project=?",
                    [&project],
                    |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
                )
                .optional()?
                .unwrap_or_default();
            clocks.push(json!([
                project,
                state,
                same_history,
                version.0,
                epoch,
                if semantic { version.1 } else { 0 }
            ]));
            let error = live_error.or_else(|| {
                error.map(|message| {
                    crate::error::OriError::new(
                        crate::error::ErrorCode::ProjectUnavailable,
                        message,
                    )
                })
            });
            let details = if q.verbose {
                let mut unavailable = Vec::new();
                if unavailable_files > 0 {
                    let mut stmt = db.prepare(&format!("SELECT f.id,f.state FROM sources f INDEXED BY source_file_check WHERE {} ORDER BY f.id LIMIT 32", unavailable_file_filter()))?;
                    let mut rows = stmt.query([&project])?;
                    while let Some(r) = rows.next()? {
                        let row = Indexed::load(&db, r.get(0)?)?;
                        match reader.resolve(&row) {
                            Ok(resolved) => unavailable.push(Unavailable {
                                source_id: row.id,
                                state: r.get(1)?,
                                label: resolved.part.label.clone(),
                                location: resolved.part.location.clone(),
                            }),
                            Err(error) if error.is::<crate::search::StaleSource>() => {
                                reader.stale.insert(project.clone());
                            }
                            Err(error) => return Err(error),
                        }
                    }
                }
                Some(CoverageDetails {
                    generation: expected,
                    indexed_generation: indexed,
                    seq,
                    target,
                    states,
                    unavailable_sources: unavailable,
                })
            } else {
                None
            };
            coverage.push(Coverage {
                project,
                state,
                partial: missing,
                unavailable_count: unavailable_files,
                pending_files,
                error,
                semantic: semantic.then(|| SemanticCoverage {
                    semantic_pending,
                    semantic_ready,
                    semantic_error: semantic_error.clone(),
                }),
                details,
            });
        }
        let old = q.cursor.take().as_deref().map(decode).transpose()?;
        if let Some(c) = &old {
            ensure!(
                c.fingerprint == c.fingerprint(&q, &clocks),
                "cursor_stale: search cursor no longer matches this query, position or index revision"
            );
        }
        let c = old.unwrap_or(Cursor {
            fingerprint: String::new(),
            source: 0,
            byte: 0,
            offset: 0,
            prefix: String::new(),
        });
        let result = match q.mode {
            SearchMode::Exact | SearchMode::Regex => {
                exact(&db, &mut reader, &q, &c, limit).map(|(hits, next)| (hits, next, None))
            }
            _ => ranked(&db, &mut reader, &q, &c, limit, engine)
                .map(|(hits, next, count)| (hits, next, q.verbose.then_some(count))),
        };
        let (mut items, next, lexical_matches) = result?;
        if !reader.stale.is_empty() {
            partial = true;
            for item in &mut coverage {
                item.partial |= reader.stale.contains(&item.project);
            }
        }
        let coverage = (q.verbose || partial || unavailable_count > 0).then_some(coverage);
        for item in &mut items {
            item.hit = format!("{}.{}", running.generation, item.hit);
        }
        let next_cursor = next
            .map(|mut c| {
                c.fingerprint = c.fingerprint(&q, &clocks);
                encode(&c)
            })
            .transpose()?;
        Ok(Page {
            partial,
            unavailable_count,
            coverage,
            items,
            lexical_matches,
            next_cursor,
        })
    }
}

fn exact(
    db: &Connection,
    reader: &mut Reader<'_>,
    q: &SearchQuery,
    c: &Cursor,
    limit: usize,
) -> Result<(Vec<Hit>, Option<Cursor>)> {
    let expression = Regex::new(&if q.mode == SearchMode::Exact {
        regex::escape(&q.text)
    } else {
        q.text.clone()
    })
    .context("invalid_argument: invalid search expression")?;
    let mut result = Vec::new();
    let prefix = q
        .text
        .chars()
        .take(super::substrings::PREFIX_CHARS)
        .collect::<String>();
    let indexed =
        q.mode == SearchMode::Exact && prefix.chars().count() >= 3 && !prefix.contains('\0');
    let filter = if indexed {
        "AND s.id IN (SELECT g.source_id FROM substrings JOIN substring_chunks g ON g.id=substrings.rowid WHERE substrings MATCH ?2 UNION SELECT source_id FROM substring_jobs)"
    } else {
        ""
    };
    let mut s=db.prepare(&format!("SELECT s.id FROM eligible s WHERE s.state IN ('ready','indexing_text') {filter} AND (?1=0 OR (s.project,s.family,s.source_key,s.part)>=(SELECT project,family,source_key,part FROM sources WHERE id=?1)) ORDER BY s.project,s.family,s.source_key,s.part"))?;
    let mut rows = if indexed {
        s.query(params![
            c.source,
            format!("\"{}\"", prefix.replace('"', "\"\""))
        ])?
    } else {
        s.query([c.source])?
    };
    let via = if q.mode == SearchMode::Regex {
        "regex"
    } else {
        "literal"
    };
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let indexed = Indexed::load(db, id)?;
        let (source, bytes) = match Source::read(db, reader, &indexed) {
            Ok(pair) => pair,
            Err(e) if e.is::<crate::search::StaleSource>() => {
                reader.stale.insert(indexed.project);
                continue;
            }
            Err(e) => return Err(e),
        };
        let text = bytes.as_ref();
        let next = (|| -> Result<Option<Cursor>> {
            // Use the full text, retaining anchors and context when resuming mid-source.
            let from = if id == c.source { c.byte } else { 0 };
            ensure!(
                from <= text.len() && text.is_char_boundary(from),
                "invalid_argument: invalid search continuation offset"
            );
            let Some(first) = expression.find_at(text, from) else {
                return Ok(None);
            };
            let mut current = Some(first);
            let mut counted_to = 0;
            let mut line = 1;
            let mut previous_end = None;
            while let Some(m) = current {
                let empty = m.start() == m.end();
                if !(empty && previous_end == Some(m.start())) {
                    if result.len() == limit {
                        return Ok(Some(Cursor {
                            source: source.id,
                            byte: m.start(),
                            offset: 0,
                            ..c.clone()
                        }));
                    }
                    line += text.as_bytes()[counted_to..m.start()]
                        .iter()
                        .filter(|&&b| b == b'\n')
                        .count();
                    counted_to = m.start();
                    result.push(source.hit(q, text, m.range(), line, 1.0, &[via]));
                }
                previous_end = Some(m.end());
                let pos = if empty {
                    let Some(ch) = text[m.end()..].chars().next() else {
                        break;
                    };
                    m.end() + ch.len_utf8()
                } else {
                    m.end()
                };
                current = expression.find_at(text, pos);
            }
            Ok(None)
        })()?;
        if next.is_some() {
            return Ok((result, next));
        }
    }
    Ok((result, None))
}
