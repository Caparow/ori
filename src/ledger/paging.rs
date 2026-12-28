use super::{Ledger, connections::Observation, database};
use crate::error::{ErrorCode, OriError};
use crate::limits::LIST_LIMIT_MAX;
use crate::records::{digest, project_labels};
use anyhow::{Context, Result, ensure};
use rusqlite::Connection;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

pub(super) const WORKSPACE_ATTEMPTS: usize = 3;
pub(super) const MAX_CURSOR_BYTES: usize = 128 * 1024;

type ProjectVersion = (i64, String);

fn version(db: &Connection) -> Result<ProjectVersion> {
    Ok((
        database::project_generation(db)?,
        database::commit_stamp(db)?,
    ))
}

pub(super) struct ProjectRead<'a> {
    ledger: &'a Ledger,
    pub(super) project: &'a str,
    version: Option<ProjectVersion>,
    admitting: bool,
}

impl<'a> ProjectRead<'a> {
    pub(super) fn run<T>(
        ledger: &'a Ledger,
        project: &'a str,
        rows: impl FnOnce(&mut Self) -> Result<T>,
    ) -> (Self, Result<T>) {
        let mut read = Self {
            ledger,
            project,
            version: None,
            admitting: false,
        };
        let result = rows(&mut read);
        (read, result)
    }

    pub(super) fn read<T>(
        &mut self,
        rows: impl FnOnce(&Connection, &mut Observation) -> Result<T>,
    ) -> Result<T> {
        // A prefix reread replaces the observation, even if opening the ledger fails.
        self.version = None;
        self.admitting = true;
        self.ledger.project_reader(self.project, |db, reader| {
            self.admitting = false;
            self.version = Some(version(db)?);
            rows(db, reader)
        })
    }
}

pub(super) struct WorkspaceReads<'a> {
    ledger: &'a Ledger,
    pub(super) versions: Vec<Option<ProjectVersion>>,
    pub(super) unavailable: Vec<Value>,
}

pub(super) enum ProjectRows<T> {
    Available(i64, T),
    Unavailable(Value),
}

impl<'a> WorkspaceReads<'a> {
    pub(super) fn new(ledger: &'a Ledger, projects: &[String]) -> Self {
        Self {
            ledger,
            versions: Vec::with_capacity(projects.len()),
            unavailable: Vec::new(),
        }
    }

    pub(super) fn run<T>(
        ledger: &'a Ledger,
        scope: Option<&str>,
        gather: impl Fn(&mut Self, &mut Vec<String>) -> Result<T>,
    ) -> Result<T> {
        // A transfer can commit through a different home between project reads.
        // Verify versions after the last read to establish overlapping snapshots.
        for _ in 0..WORKSPACE_ATTEMPTS {
            let mut projects = match scope {
                Some(project) => vec![project.to_owned()],
                None => ledger.projects()?,
            };
            let mut reads = Self::new(ledger, &projects);
            let result = gather(&mut reads, &mut projects)?;
            if scope.is_some() {
                return Ok(result);
            }
            ensure!(
                projects.len() == reads.versions.len(),
                "missing workspace observation"
            );
            if projects.iter().zip(reads.versions).any(|(project, first)| {
                match ledger.read_native(project, version) {
                    Ok(second) => first != Some(second),
                    Err(e) => first.is_some() || e.is::<database::schema::PendingMove>(),
                }
            }) {
                continue;
            }
            projects.sort_unstable();
            if ledger.projects()? == projects {
                return Ok(result);
            }
        }
        anyhow::bail!("conflict: workspace is changing, retry this page")
    }

    pub(super) fn version_only(&mut self, project: &str) {
        self.versions
            .push(self.ledger.read_native(project, version).ok());
    }

    pub(super) fn read<T>(
        &mut self,
        project: &str,
        rows: impl FnOnce(&mut ProjectRead<'_>) -> Result<T>,
    ) -> Result<Option<T>> {
        let (read, result) = ProjectRead::run(self.ledger, project, rows);
        match self.record(read, result)? {
            ProjectRows::Available(_, rows) => Ok(Some(rows)),
            ProjectRows::Unavailable(error) => {
                self.unavailable.push(error);
                Ok(None)
            }
        }
    }

    pub(super) fn record<T>(
        &mut self,
        read: ProjectRead<'_>,
        result: Result<T>,
    ) -> Result<ProjectRows<T>> {
        let generation = read.version.as_ref().map(|v| v.0);
        self.versions.push(read.version);
        match result {
            Ok(rows) => Ok(ProjectRows::Available(
                generation.expect("missing project version"),
                rows,
            )),
            Err(error) => {
                let error = OriError::project_read(error);
                if (error.code == ErrorCode::InvalidArgument && !read.admitting)
                    || matches!(
                        error.code,
                        ErrorCode::CursorInvalid | ErrorCode::CursorStale
                    )
                {
                    return Err(error.into());
                }
                Ok(ProjectRows::Unavailable(
                    json!({"project":read.project,"error":error}),
                ))
            }
        }
    }

    pub(super) fn named_versions(&self, projects: &[String]) -> impl Iterator<Item = Value> {
        projects
            .iter()
            .zip(&self.versions)
            .map(|(project, version)| match version {
                Some((generation, stamp)) => json!([project, generation, stamp]),
                None => json!([project, null]),
            })
    }
}

pub(super) fn snapshot(versions: &[Value], skipped: &[usize]) -> Result<String> {
    let bytes = if skipped.is_empty() {
        serde_json::to_vec(versions)?
    } else {
        serde_json::to_vec(&(versions, skipped))?
    };
    Ok(digest(&bytes))
}

#[derive(Default)]
pub(super) struct WorkspaceWords {
    words: Vec<String>,
    labels: HashMap<String, String>,
}

impl WorkspaceWords {
    pub(super) fn new(projects: &[String], args: &Map<String, Value>) -> Result<Self> {
        let Some(words) = args.get("words") else {
            return Ok(Self::default());
        };
        Ok(Self {
            words: serde_json::from_value(words.clone())?,
            labels: project_labels(projects),
        })
    }

    pub(super) fn remaining(&self, project: &str) -> Option<Vec<&str>> {
        if self.words.is_empty() {
            return None;
        }
        let label = crate::records::fold(&self.labels[project]);
        Some(
            self.words
                .iter()
                .map(String::as_str)
                .filter(|word| !label.contains(word))
                .collect(),
        )
    }
}

pub(super) fn token(value: impl Serialize) -> String {
    crate::records::opaque_encode(&value).expect("serialize ledger continuation")
}

pub(super) fn page_scope(
    db: &Connection,
    project: &str,
    tool: &str,
    args: &Value,
) -> Result<String> {
    let mut filters = args.clone();
    if let Some(fields) = filters.as_object_mut() {
        for key in ["cursor", "limit", "project"] {
            fields.remove(key);
        }
    }
    Ok(digest(
        json!([project, tool, filters, database::commit_stamp(db)?])
            .to_string()
            .as_bytes(),
    ))
}
pub(super) struct Page {
    pub limit: u64,
    pub offset: u64,
    pub generation: i64,
}
pub(super) fn page(db: &Connection, project: &str, tool: &str, a: &Value) -> Result<Page> {
    let generation = database::project_generation(db)?;
    let limit = a["limit"].as_u64().unwrap_or(50);
    ensure!(
        (1..=LIST_LIMIT_MAX).contains(&limit),
        "invalid_argument: limit must be 1..{LIST_LIMIT_MAX}"
    );
    let c = &a["cursor"];
    let offset = if c.is_null() {
        0
    } else {
        ensure!(
            c["generation"].as_i64() == Some(generation)
                && c["query"] == page_scope(db, project, tool, a)?,
            "cursor_stale: project or query changed"
        );
        c["offset"]
            .as_u64()
            .context("cursor_invalid: invalid cursor offset")?
    };
    Ok(Page {
        limit,
        offset,
        generation,
    })
}
pub(super) fn next_cursor(
    db: &Connection,
    project: &str,
    tool: &str,
    args: &Value,
    generation: i64,
    offset: u64,
) -> Result<Value> {
    Ok(json!({"generation":generation,"query":page_scope(db,project,tool,args)?,"offset":offset}))
}
/// Encoded row bytes after which a page with a byte stop ends.
pub(super) const PAGE_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy)]
pub(super) struct PageBudget {
    limit: usize,
    remaining: usize,
}

impl PageBudget {
    pub(super) fn new(limit: usize, remaining: usize) -> Self {
        Self { limit, remaining }
    }

    pub(super) fn admit(&mut self, used: usize, cost: usize) -> bool {
        if used >= self.limit || (used != 0 && cost > self.remaining) {
            return false;
        }
        self.remaining = self.remaining.saturating_sub(cost);
        true
    }

    pub(super) fn prefix<'a>(
        &mut self,
        used: usize,
        rows: impl Iterator<Item = &'a Value>,
    ) -> Result<usize> {
        let mut count = 0;
        for row in rows.take(self.limit.saturating_sub(used)) {
            if !self.admit(used + count, serde_json::to_vec(row)?.len()) {
                break;
            }
            count += 1;
        }
        Ok(count)
    }
}

/// Pages `items` (read with `limit + 1` rows). With `byte_stop` the page also ends before the
/// row that would exceed it; a page always keeps its first row so paging advances.
pub(super) fn paged(
    db: &Connection,
    project: &str,
    tool: &str,
    a: &Value,
    Page {
        generation: g,
        offset,
        limit,
    }: Page,
    mut items: Vec<Value>,
    byte_stop: Option<usize>,
) -> Result<Value> {
    let kept = match byte_stop {
        Some(stop) => PageBudget::new(limit as usize, stop).prefix(0, items.iter())?,
        None => items.len().min(limit as usize),
    };
    let more = items.len() > kept;
    items.truncate(kept);
    let next = if more {
        next_cursor(db, project, tool, a, g, offset + kept as u64)?
    } else {
        Value::Null
    };
    Ok(project_page(project, g, items, next))
}
pub(super) fn project_page(
    project: &str,
    generation: i64,
    items: Vec<Value>,
    next: Value,
) -> Value {
    let mut page = json!({"project":project,"generation":generation,"items":[],"next_cursor":null});
    page["items"] = Value::Array(items);
    page["next_cursor"] = next;
    page
}
