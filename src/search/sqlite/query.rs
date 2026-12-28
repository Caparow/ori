mod rank;
mod result;
use result::{Cursor, Source, decode, encode, record_stale};
mod scope;
#[cfg(test)]
mod tests;
use super::reader::{Indexed, Reader};
use crate::search::{
    Coverage, CoverageDetails, Hit, Page, Position, SearchMode, SearchQuery, SemanticCoverage,
    Unavailable,
};
use anyhow::{Context, Result, ensure};
use rank::ranked;
use regex::Regex;
use rusqlite::{Connection, OptionalExtension, params};

#[cfg(test)]
use serde_json::Value;
use serde_json::json;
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

impl super::engine::Engine {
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
        let mut db = super::connection::reader(directory)?;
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
            )? + i64::from(state == "unavailable");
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
                if unavailable_files > 0 && state != "unavailable" {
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
                            Err(error) => record_stale(&mut reader, project.clone(), error)?,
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
            Err(e) => {
                record_stale(reader, indexed.project, e)?;
                continue;
            }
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
