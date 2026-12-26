use super::{
    Ledger, database, moves,
    operation::{MAX_CURSOR_BYTES, token},
    work,
};
use crate::{error::OriError, records::digest};
use anyhow::{Context, Result, bail, ensure};
use chrono::{DateTime, SecondsFormat};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

mod detail;
#[cfg(test)]
mod tests;

const ATTEMPTS: usize = 3;
const PAGE_SIZE: usize = 25;

pub(crate) const RECAP_AGENT_EVENTS: &[&str] = &[
    "created",
    "status",
    "task_answer",
    "task_reopen",
    "archive",
    "reopen",
    "move",
    "flow_close",
    "flow_await",
];

#[derive(Clone, Copy)]
enum Selection {
    Timeline,
    Recap,
}

impl Selection {
    fn name(self) -> &'static str {
        match self {
            Self::Timeline => "timeline",
            Self::Recap => "recap",
        }
    }

    fn predicate(self) -> String {
        match self {
            Self::Timeline => "CASE WHEN ?6 IS NULL THEN action<>'log' ELSE action IN (SELECT value FROM json_each(?6)) END".into(),
            Self::Recap => format!("action<>'import'
                AND (author='owner' OR verdict_changed OR action IN (SELECT value FROM json_each('{}')))
                AND (?6 IS NULL OR action IN (SELECT value FROM json_each(?6)))", json!(RECAP_AGENT_EVENTS)),
        }
    }
}

#[derive(Default, Deserialize)]
struct Query {
    project: Option<String>,
    #[serde(default)]
    all: bool,
    task: Option<String>,
    #[serde(default)]
    descendants: bool,
    #[serde(default)]
    event: Vec<String>,
    since: Option<String>,
    until: Option<String>,
    limit: Option<usize>,
}

fn bound(value: &str) -> Result<String> {
    let time = DateTime::parse_from_rfc3339(value)
        .context("invalid_argument: expected an RFC3339 timestamp")?
        .to_utc();
    Ok(time.to_rfc3339_opts(SecondsFormat::Nanos, true))
}

#[derive(Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Clone)]
pub(super) struct Position {
    time: String,
    project: usize,
    source: Source,
    id: i64,
}

#[derive(Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq, Clone, Copy)]
enum Source {
    Event,
    Project,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Clone)]
struct Snapshot {
    origin: String,
    generation: i64,
    stamp: String,
    sequence: i64,
    event: i64,
    status: i64,
    project_event: i64,
}

impl Snapshot {
    fn observe(db: &Connection) -> Result<Self> {
        let (origin, sequence, event, status, project_event) = db.query_row(
            "SELECT epoch, (SELECT coalesce(max(seq),0) FROM corpus_changes),
                (SELECT coalesce(max(id),0) FROM work_events),
                (SELECT coalesce(max(id),0) FROM entry_status_history),
                (SELECT coalesce(max(id),0) FROM project_events) FROM corpus_origin",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;
        Ok(Self {
            origin,
            sequence,
            event,
            status,
            project_event,
            generation: database::project_generation(db)?,
            stamp: database::commit_stamp(db)?,
        })
    }

    fn validate(&self, db: &Connection, current: &Self, selection: Selection) -> Result<()> {
        let name = selection.name();
        ensure!(
            self.origin == current.origin
                && database::has_commit(db, self.generation, &self.stamp)?,
            "cursor_stale: {name} snapshot expired or restored, restart the {name}"
        );
        let changed: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM corpus_changes WHERE seq>?1 AND
             ((family='event' AND CAST(source_key AS INTEGER)<=?2)
             OR (family='status' AND CAST(source_key AS INTEGER)<=?3)))",
            params![self.sequence, self.event, self.status],
            |r| r.get(0),
        )?;
        ensure!(
            !changed,
            "cursor_stale: {name} history moved or changed, restart the {name}"
        );
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
struct Cursor {
    scope: String,
    snapshots: Vec<Option<Snapshot>>,
    after: Position,
    subtree: Option<String>,
}

impl Cursor {
    fn encode(self, selection: Selection) -> Result<Value> {
        let name = selection.name();
        let value = serde_json::to_value(self)?;
        ensure!(
            token((name, &value)).len() <= MAX_CURSOR_BYTES,
            "invalid_argument: {name} cursor exceeds limit, choose one project"
        );
        Ok(value)
    }
}

struct Page {
    rows: Vec<(Position, Value)>,
    snapshots: Vec<Option<Snapshot>>,
    unavailable: Vec<Value>,
    subtree: Option<String>,
}

pub(super) const OVERVIEW: usize = 12;
/// Descendants of the task bound to ?2, excluding the task itself.
const DESCENDANTS: &str = "WITH RECURSIVE branch(id) AS (SELECT id FROM work_nodes WHERE parent=?2
    UNION ALL SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id) SELECT id FROM branch";

pub(super) fn recent(db: &Connection, project: &str) -> Result<Vec<(Position, Value)>> {
    local(
        db,
        (0, project),
        Selection::Timeline,
        &Query::default(),
        &Snapshot::observe(db)?,
        None,
        OVERVIEW,
    )
}

pub(super) fn merge(
    recent: &mut Vec<(Position, Value)>,
    mut rows: Vec<(Position, Value)>,
    index: usize,
) {
    for (position, _) in &mut rows {
        position.project = index;
    }
    recent.extend(rows);
    recent.sort_unstable_by(|a, b| b.0.cmp(&a.0));
    recent.truncate(OVERVIEW);
}

fn local(
    db: &Connection,
    (index, project): (usize, &str),
    selection: Selection,
    query: &Query,
    snapshot: &Snapshot,
    after: Option<&Position>,
    limit: usize,
) -> Result<Vec<(Position, Value)>> {
    let owner = query
        .task
        .as_deref()
        .map(|id| work::tasks::resolve(db, id))
        .transpose()?;
    let project_events = if snapshot.project_event != 0 && owner.is_none() {
        "UNION ALL SELECT json_extract(event,'$.recorded_at'),1,id,json_extract(event,'$.type'),NULL,NULL,json_extract(event,'$.author.kind'),0
            FROM project_events WHERE id<=?3"
    } else {
        ""
    };
    let predicate = selection.predicate();
    let sql = format!("WITH facts(at,src,id,kind,old,new,author,verdict_changed) AS (
        SELECT coalesce(json_extract(e.event,'$.recorded_at'),h.recorded_at,json_extract(e.event,'$.recorded_date'),''),
            0,e.id,json_extract(e.event,'$.type'),coalesce(json_extract(e.event,'$.previous_status'),h.previous_status),
            coalesce(json_extract(e.event,'$.new_status'),h.new_status),
            json_extract(e.event,'$.author.kind'),
            json_extract(e.event,'$.previous_verdict') IS NOT json_extract(e.event,'$.new_verdict')
        FROM work_events e LEFT JOIN entry_status_history h ON h.source_event=e.id
        WHERE e.id<=?1 AND (?2 IS NULL OR e.owner=?2 OR (?13 AND e.owner IN ({DESCENDANTS})))
            AND (json_array_length(e.event,'$.timeline_fields') IS NOT 0
                OR json_extract(e.event,'$.tags_added') IS NOT NULL OR json_extract(e.event,'$.tags_removed') IS NOT NULL)
        {project_events}),
        actions AS (
        SELECT CASE WHEN length(at)=10 THEN at||'T00:00:00.000000000Z'
                    WHEN length(at)=24 THEN substr(at,1,23)||'000000Z' ELSE at END instant, src,id,author,verdict_changed,
            CASE WHEN kind='updated' AND old IS NOT new THEN 'status'
                ELSE kind END action FROM facts)
        SELECT instant,src,id,action FROM actions
        WHERE (?4 IS NULL OR instant>=?4) AND (?5 IS NULL OR (instant<>'' AND instant<?5))
            AND {predicate}
            AND (instant,?7,src,id)<(?8,?9,?10,?11)
        ORDER BY instant DESC,src DESC,id DESC LIMIT ?12");
    let mut statement = db.prepare_cached(&sql)?;
    let filters = (!query.event.is_empty()).then(|| json!(query.event).to_string());
    let mut rows = statement.query(params![
        snapshot.event,
        owner,
        snapshot.project_event,
        query.since,
        query.until,
        filters,
        index,
        after.map_or("~", |p| &p.time),
        after.map(|p| p.project),
        after.map(|p| p.source as u8),
        after.map(|p| p.id),
        limit,
        query.descendants
    ])?;
    let mut results = Vec::new();
    while let Some(row) = rows.next()? {
        let source = match row.get::<_, u8>(1)? {
            0 => Source::Event,
            1 => Source::Project,
            _ => unreachable!(),
        };
        let position = Position {
            time: row.get(0)?,
            project: index,
            source,
            id: row.get(2)?,
        };
        let action: String = row.get(3)?;
        let item = detail::preview(db, project, &position, &action)?;
        results.push((position, item));
    }
    Ok(results)
}

fn subtree_digest(db: &Connection, query: &Query) -> Result<String> {
    let task = query
        .task
        .as_deref()
        .context("invalid_argument: descendants requires a task")?;
    let owner = work::tasks::resolve(db, task)?;
    let ids = db
        .prepare_cached(&format!(
            "SELECT ?2 UNION ALL SELECT id FROM ({DESCENDANTS}) ORDER BY 1"
        ))?
        .query_map(params![rusqlite::types::Null, owner], |r| {
            r.get::<_, i64>(0)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(digest(&json!(ids).to_string()))
}

impl Ledger {
    pub(super) fn timeline(&self, args: Map<String, Value>) -> Result<Value> {
        self.timeline_page(Selection::Timeline, args, |_| Ok(()))
    }

    pub(super) fn recap(&self, args: Map<String, Value>) -> Result<Value> {
        self.timeline_page(Selection::Recap, args, |_| Ok(()))
    }

    fn timeline_page(
        &self,
        selection: Selection,
        mut args: Map<String, Value>,
        mut observed: impl FnMut(usize) -> Result<()>,
    ) -> Result<Value> {
        let name = selection.name();
        let cursor: Option<Cursor> = args
            .remove("cursor")
            .map(serde_json::from_value)
            .transpose()
            .with_context(|| format!("cursor_invalid: expected a {name} page"))?;
        let mut query: Query = serde_json::from_value(Value::Object(args))?;
        ensure!(
            !query.all || query.task.is_none(),
            "invalid_argument: task requires a project"
        );
        ensure!(
            !query.descendants || query.task.is_some(),
            "invalid_argument: descendants requires a task"
        );
        query.event.sort();
        query.event.dedup();
        query.since = query.since.as_deref().map(bound).transpose()?;
        query.until = query.until.as_deref().map(bound).transpose()?;
        if let (Some(since), Some(until)) = (&query.since, &query.until) {
            ensure!(since < until, "invalid_argument: since must precede until");
        }
        let limit = query.limit.unwrap_or(PAGE_SIZE);
        for _ in 0..ATTEMPTS {
            let projects = match &query.project {
                Some(p) => vec![p.clone()],
                None => self.projects()?,
            };
            let scope = digest(
                &json!([
                    format!("{name}-v1"),
                    projects,
                    query.all,
                    query.task,
                    query.descendants,
                    query.event,
                    query.since,
                    query.until
                ])
                .to_string(),
            );
            if let Some(c) = &cursor {
                ensure!(
                    c.scope == scope && c.snapshots.len() == projects.len(),
                    "cursor_stale: {name} scope changed, restart the {name}"
                );
            }
            let Some(mut page) =
                self.gather(selection, &projects, &query, cursor.as_ref(), &mut observed)?
            else {
                continue;
            };
            let next = if page.rows.len() > limit {
                page.rows.truncate(limit);
                let after = page
                    .rows
                    .last()
                    .context("invalid_argument: empty page size")?
                    .0
                    .clone();
                Cursor {
                    scope,
                    snapshots: page.snapshots,
                    after,
                    subtree: page.subtree,
                }
                .encode(selection)?
            } else {
                Value::Null
            };
            return Ok(
                json!({"items":page.rows.into_iter().map(|(_, row)| row).collect::<Vec<_>>(),
                "next_cursor":next, "unavailable":page.unavailable}),
            );
        }
        bail!("conflict: workspace is changing, retry this timeline page")
    }

    fn gather(
        &self,
        selection: Selection,
        projects: &[String],
        query: &Query,
        cursor: Option<&Cursor>,
        observed: &mut impl FnMut(usize) -> Result<()>,
    ) -> Result<Option<Page>> {
        let name = selection.name();
        let mut current = Vec::new();
        let mut page = Page {
            rows: Vec::new(),
            snapshots: Vec::new(),
            unavailable: Vec::new(),
            subtree: None,
        };
        let limit = query.limit.unwrap_or(PAGE_SIZE) + 1;
        for (index, project) in projects.iter().enumerate() {
            let result = self.read_native(project, |db| {
                let snapshot = Snapshot::observe(db)?;
                let pinned = if let Some(c) = cursor {
                    let pinned = c.snapshots[index]
                        .as_ref()
                        .context("cursor_stale: project became available")?;
                    pinned.validate(db, &snapshot, selection)?;
                    pinned
                } else {
                    &snapshot
                };
                let rows = local(
                    db,
                    (index, project),
                    selection,
                    query,
                    pinned,
                    cursor.map(|c| &c.after),
                    limit,
                )?;
                // Snapshot::validate does not see moves into or out of the subtree.
                let subtree = query
                    .descendants
                    .then(|| subtree_digest(db, query))
                    .transpose()?;
                ensure!(
                    cursor.is_none_or(|c| c.subtree == subtree),
                    "cursor_stale: task subtree changed, restart the {name}"
                );
                Ok((snapshot, rows, subtree))
            });
            match result {
                Ok((snapshot, rows, subtree)) => {
                    page.subtree = subtree;
                    page.rows.extend(rows);
                    page.rows.sort_unstable_by(|a, b| b.0.cmp(&a.0));
                    page.rows.truncate(limit);
                    current.push(Some(snapshot));
                }
                Err(error) if error.is::<moves::PendingMove>() => return Ok(None),
                Err(error) if query.all && !error.to_string().starts_with("cursor_stale:") => {
                    ensure!(
                        cursor.is_none_or(|c| c.snapshots[index].is_none()),
                        "cursor_stale: project became unavailable"
                    );
                    page.unavailable
                        .push(json!({"project":project,"error":OriError::project_read(error)}));
                    current.push(None);
                }
                Err(error) => return Err(error),
            }
            observed(index)?;
        }
        // A different ORI_HOME can move a branch without updating our registry.
        // Validate all observations after the last read so their lifetimes overlap.
        if query.all {
            for (project, first) in projects.iter().zip(&current) {
                match self.read_native(project, Snapshot::observe) {
                    Ok(second) if Some(&second) == first.as_ref() => {}
                    Err(e) if first.is_none() && !e.is::<moves::PendingMove>() => {}
                    _ => return Ok(None),
                }
            }
            if self.projects()? != projects {
                return Ok(None);
            }
        }
        page.snapshots = cursor.map_or(current, |c| c.snapshots.clone());
        Ok(Some(page))
    }
}
