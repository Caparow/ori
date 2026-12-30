use super::{
    Ledger, database, owners,
    paging::{MAX_CURSOR_BYTES, token},
};
use crate::{
    error::OriError,
    records::digest,
    vocabulary::{CREATED_GROUPS, TIMELINE_GROUPS},
};
use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

#[cfg(test)]
mod tests;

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
    groups: Option<Vec<String>>,
    since: Option<String>,
    until: Option<String>,
    limit: Option<usize>,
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

pub(super) const VISIBLE_EVENT: &str = "(json_array_length(e.event,'$.timeline_fields') IS NOT 0
    OR json_extract(e.event,'$.tags_added') IS NOT NULL OR json_extract(e.event,'$.tags_removed') IS NOT NULL)";
pub(super) const ACTION: &str =
    "CASE WHEN kind='updated' AND old IS NOT new THEN 'status' ELSE kind END";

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
        .map(|id| owners::resolve(db, id))
        .transpose()?;
    let project_events = if snapshot.project_event != 0 && owner.is_none() {
        "UNION ALL SELECT json_extract(event,'$.recorded_at'),1,id,json_extract(event,'$.type'),NULL,NULL,json_extract(event,'$.author.kind'),0,NULL
            FROM project_events WHERE id<=?3"
    } else {
        ""
    };
    let predicate = selection.predicate();
    let sql = format!("WITH facts(at,src,id,kind,old,new,author,verdict_changed,task_kind) AS (
        SELECT coalesce(json_extract(e.event,'$.recorded_at'),h.recorded_at,json_extract(e.event,'$.recorded_date'),''),
            0,e.id,json_extract(e.event,'$.type'),coalesce(json_extract(e.event,'$.previous_status'),h.previous_status),
            coalesce(json_extract(e.event,'$.new_status'),h.new_status),
            json_extract(e.event,'$.author.kind'),
            json_extract(e.event,'$.previous_verdict') IS NOT json_extract(e.event,'$.new_verdict'),n.kind
        FROM work_events e JOIN work_nodes n ON n.id=e.owner LEFT JOIN entry_status_history h ON h.source_event=e.id
        WHERE e.id<=?1 AND (?2 IS NULL OR e.owner=?2 OR (?13 AND e.owner IN ({DESCENDANTS})))
            AND {VISIBLE_EVENT}
        {project_events}),
        actions AS (
        SELECT CASE WHEN length(at)=10 THEN at||'T00:00:00.000000000Z'
                    WHEN length(at)=24 THEN substr(at,1,23)||'000000Z' ELSE at END instant, src,id,author,verdict_changed,task_kind,
            {ACTION} action FROM facts)
        SELECT instant,src,id,action FROM actions
        WHERE (?4 IS NULL OR instant>=?4) AND (?5 IS NULL OR (instant<>'' AND instant<?5))
            AND {predicate}
            AND (?14 IS NULL OR action<>'created' OR (task_kind IS 'decision')=?14)
            AND (instant,?7,src,id)<(?8,?9,?10,?11)
        ORDER BY instant DESC,src DESC,id DESC LIMIT ?12");
    let mut statement = db.prepare_cached(&sql)?;
    let filters =
        (query.groups.is_some() || !query.event.is_empty()).then(|| json!(query.event).to_string());
    let created_decision = query.groups.as_ref().and_then(|groups| {
        let decisions = groups.iter().any(|key| key == CREATED_GROUPS.decision);
        let lifecycle = groups.iter().any(|key| key == CREATED_GROUPS.otherwise);
        (decisions != lifecycle).then_some(decisions)
    });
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
        query.descendants,
        created_decision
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
        let item = preview(db, project, &position, &action)?;
        results.push((position, item));
    }
    Ok(results)
}

fn subtree_digest(db: &Connection, query: &Query) -> Result<String> {
    let task = query
        .task
        .as_deref()
        .context("invalid_argument: descendants requires a task")?;
    let owner = owners::resolve(db, task)?;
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
        self.timeline_page(Selection::Timeline, args)
    }

    pub(super) fn recap(&self, args: Map<String, Value>) -> Result<Value> {
        self.timeline_page(Selection::Recap, args)
    }

    fn timeline_page(&self, selection: Selection, mut args: Map<String, Value>) -> Result<Value> {
        let name = selection.name();
        let cursor: Option<Cursor> = args
            .remove("cursor")
            .map(serde_json::from_value)
            .transpose()
            .with_context(|| format!("cursor_invalid: expected a {name} page"))?;
        let mut query: Query = serde_json::from_value(Value::Object(args))?;
        crate::vocabulary::timeline_scope(query.all, query.task.is_some(), query.descendants)?;
        if let Some(groups) = &mut query.groups {
            ensure!(
                matches!(selection, Selection::Timeline) && query.event.is_empty(),
                "invalid_argument: choose groups or event"
            );
            groups.sort();
            groups.dedup();
            for key in groups {
                let group = TIMELINE_GROUPS
                    .iter()
                    .find(|g| g.key == key)
                    .context("invalid_argument: unknown timeline group")?;
                query
                    .event
                    .extend(group.events.iter().map(|event| (*event).to_owned()));
            }
        }
        query.event.sort();
        query.event.dedup();
        (query.since, query.until) =
            crate::vocabulary::timeline_window(query.since.as_deref(), query.until.as_deref())?;
        let limit = query.limit.unwrap_or(PAGE_SIZE);
        for _ in 0..super::paging::WORKSPACE_ATTEMPTS {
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
                    query.groups,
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
            let Some(mut page) = self.gather(selection, &projects, &query, cursor.as_ref())? else {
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
        let mut unavailable = Vec::new();
        for (index, project) in projects.iter().enumerate() {
            current.push(None);
            let result = self.read_native(project, |db| {
                let snapshot = current[index].insert(Snapshot::observe(db)?);
                let pinned = if let Some(pinned) = cursor.and_then(|c| c.snapshots[index].as_ref())
                {
                    pinned.validate(db, snapshot, selection)?;
                    pinned
                } else {
                    snapshot
                };
                let rows = local(
                    db,
                    (index, project),
                    selection,
                    query,
                    pinned,
                    // A failed project has no position in the merged page.
                    cursor
                        .filter(|c| c.snapshots[index].is_some())
                        .map(|c| &c.after),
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
                ensure!(
                    cursor.is_none_or(|c| c.snapshots[index].is_some()),
                    "cursor_stale: project became available"
                );
                Ok((rows, subtree))
            });
            match result {
                Ok((rows, subtree)) => {
                    page.subtree = subtree;
                    page.rows.extend(rows);
                    page.rows.sort_unstable_by(|a, b| b.0.cmp(&a.0));
                    page.rows.truncate(limit);
                }
                Err(error) if error.is::<database::schema::PendingMove>() => return Ok(None),
                Err(error) if query.all && !error.to_string().starts_with("cursor_stale:") => {
                    ensure!(
                        cursor.is_none_or(|c| c.snapshots[index].is_none()),
                        "cursor_stale: project became unavailable"
                    );
                    page.unavailable
                        .push(json!({"project":project,"error":OriError::project_read(error)}));
                    unavailable.push(index);
                }
                Err(error) => return Err(error),
            }
        }
        // A different ORI_HOME can move a branch without updating our registry.
        // Validate all observations after the last read so their lifetimes overlap.
        if query.all {
            for (project, first) in projects.iter().zip(&current) {
                match self.read_native(project, Snapshot::observe) {
                    Ok(second) if Some(&second) == first.as_ref() => {}
                    Err(e) if first.is_none() && !e.is::<database::schema::PendingMove>() => {}
                    _ => return Ok(None),
                }
            }
            if self.projects()? != projects {
                return Ok(None);
            }
        }
        for index in unavailable {
            current[index] = None;
        }
        page.snapshots = cursor.map_or(current, |c| c.snapshots.clone());
        Ok(Some(page))
    }
}

const PREVIEW_BYTES: usize = 1024;
const PREVIEW_ITEMS: usize = 16;
const READ_SIZE: usize = 8192;

#[derive(Serialize, Deserialize)]
struct Pin {
    source: Source,
    row: i64,
    action: String,
    digest: String,
    offset: usize,
}

/// The event with its task title, which callers keep outside the pin digest.
fn event(
    db: &Connection,
    project: &str,
    source: Source,
    id: i64,
) -> Result<(Value, Option<String>)> {
    let sql = match source {
        Source::Event => {
            "SELECT e.event,t.public_id,n.kind,h.previous_status,h.new_status,h.description,
            h.recorded_at,m.text,p.pin,e.address,
            substr(json_extract(n.data,'$.title'),1,512)
            FROM work_events e JOIN task_ids t ON t.owner=e.owner JOIN work_nodes n ON n.id=e.owner
            LEFT JOIN entry_status_history h ON h.source_event=e.id
            LEFT JOIN task_log_messages m ON m.event=e.id
            LEFT JOIN moved_event_pins p ON p.event=e.id WHERE e.id=?"
        }
        Source::Project => {
            "SELECT event,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL FROM project_events WHERE id=?"
        }
    };
    let mut stmt = db.prepare_cached(sql)?;
    let mut rows = stmt.query([id])?;
    let row = rows
        .next()?
        .context("cursor_stale: timeline event missing")?;
    let mut value: Value = serde_json::from_str(&row.get::<_, String>(0)?)?;
    crate::ledger::continuations::flatten_review(&mut value);
    for (i, key) in [
        "task_id",
        "task_type",
        "previous_status",
        "new_status",
        "description",
        "recorded_at",
    ]
    .iter()
    .enumerate()
    {
        if value[*key].is_null()
            && let Some(field) = row.get::<_, Option<String>>(i + 1)?
        {
            value[*key] = field.into();
        }
    }
    if let Some(bytes) = row.get::<_, Option<Vec<u8>>>(7)? {
        value["text"] = String::from_utf8(bytes)?.into();
    }
    if let Some(pin) = row.get::<_, Option<String>>(8)? {
        value["artifact"] = serde_json::from_str(&pin)?;
    }
    if let Some(address) = row.get::<_, Option<String>>(9)? {
        let original: Value = serde_json::from_str(&address)?;
        if original != value["task_id"] {
            value["original_owner"] = original;
        }
    }
    let identity = value
        .as_object_mut()
        .unwrap()
        .remove("timeline_id")
        .context("missing timeline identity")?;
    value["event_id"] = identity;
    value["project"] = project.into();
    if let Some(note) = value.as_object_mut().unwrap().remove("note") {
        value["text"] = note["text"].clone();
    }
    if let Some(reason) = value["patch"].get("reason") {
        value["reason"] = reason.clone();
    }
    if let Some(fields) = value.as_object_mut().unwrap().remove("timeline_fields") {
        let fields = fields.as_array().context("invalid timeline fields")?;
        value["patch"]
            .as_object_mut()
            .unwrap()
            .retain(|key, _| fields.iter().any(|name| name == key));
    }
    if let Some(patch) = value.get_mut("patch").and_then(Value::as_object_mut) {
        for k in [
            "author",
            "task",
            "if_revision",
            "request_key",
            "tags",
            "add_tags",
            "remove_tags",
        ] {
            patch.remove(k);
        }
    }
    let change = &value["artifact_change"];
    let file_revision = [&change["revision"], &change["previous_revision"]]
        .into_iter()
        .find(|revision| !revision.is_null())
        .cloned();
    if let Some(revision) = file_revision {
        value["revision"] = revision;
    }
    value.as_object_mut().unwrap().retain(|_, v| !v.is_null());
    Ok((value, row.get(10)?))
}

fn shorten(value: &mut Value) -> bool {
    match value {
        Value::String(text) if text.len() > PREVIEW_BYTES => {
            text.truncate(text.floor_char_boundary(PREVIEW_BYTES));
            true
        }
        Value::Array(items) => {
            let mut truncated = items.len() > PREVIEW_ITEMS;
            items.truncate(PREVIEW_ITEMS);
            for item in items {
                truncated |= shorten(item);
            }
            truncated
        }
        Value::Object(fields) => {
            let mut truncated = false;
            for item in fields.values_mut() {
                truncated |= shorten(item);
            }
            truncated
        }
        _ => false,
    }
}

fn preview(db: &Connection, project: &str, position: &Position, action: &str) -> Result<Value> {
    let (mut item, title) = event(db, project, position.source, position.id)?;
    item["type"] = action.into();
    let raw = item.to_string();
    let mut truncated = false;
    for (key, field) in item.as_object_mut().unwrap() {
        if !matches!(
            key.as_str(),
            "project" | "task_id" | "tags" | "tags_added" | "tags_removed"
        ) {
            truncated |= shorten(field);
        }
    }
    if truncated {
        let pin = Pin {
            source: position.source,
            row: position.id,
            action: action.into(),
            digest: digest(&raw),
            offset: 0,
        };
        item["cursor"] = token(("timeline_detail", pin)).into();
        item["truncated"] = true.into();
    }
    // Added after the pin digest so a later title change keeps the pin readable.
    item["task_title"] = title.into();
    Ok(item)
}

impl Ledger {
    pub(in crate::ledger) fn timeline_detail(
        &self,
        project: &str,
        task: Option<&str>,
        cursor: Value,
        offset: u64,
        limit: Option<u64>,
    ) -> Result<Value> {
        let mut pin: Pin =
            serde_json::from_value(cursor).context("cursor_invalid: invalid timeline pin")?;
        let limit = limit.unwrap_or(READ_SIZE as u64) as usize;
        let offset = offset as usize;
        self.read_native(project, |db| {
            let (mut item, _) = event(db,project,pin.source,pin.row)?;
            item["type"] = pin.action.clone().into();
            let bytes = item.to_string();
            ensure!(task == item["task_id"].as_str() && digest(&bytes) == pin.digest,
                "cursor_stale: wrong project, task or timeline event");
            ensure!(offset <= bytes.len() && bytes.is_char_boundary(offset), "invalid_argument: invalid UTF-8 offset");
            let end = bytes.floor_char_boundary(offset.saturating_add(limit));
            ensure!(end > offset || offset == bytes.len(), "invalid_argument: increase limit to fit a UTF-8 character");
            pin.offset = end;
            let next = (end < bytes.len()).then(|| token(("timeline_detail", pin)));
            Ok(json!({"text":&bytes[offset..end],"offset":offset,"total":bytes.len(),"eof":next.is_none(),"next_cursor":next}))
        })
    }
}
