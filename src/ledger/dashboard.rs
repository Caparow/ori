use super::{Ledger, database, task_order, work};
use crate::operations::DASH_LIMIT_MAX;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

const PAGE_SIZE: u64 = 25;

fn limit(value: Option<u64>) -> Result<u64> {
    let value = value.unwrap_or(PAGE_SIZE);
    ensure!(
        (1..=DASH_LIMIT_MAX).contains(&value),
        "invalid_argument: limit must be 1–{DASH_LIMIT_MAX}"
    );
    Ok(value)
}

#[derive(Clone, Default, Serialize)]
struct TaskCounts {
    open_tasks: u64,
    blocked: u64,
    in_progress: u64,
    needs_input: u64,
    running_flows: u64,
    waiting_flows: u64,
    open_decisions: u64,
    attention: u64,
    states: BTreeMap<String, u64>,
}

#[derive(Clone, Default)]
struct Attention {
    counts: TaskCounts,
    reviews: Vec<Value>,
    reviews_total: u64,
    blocked: Vec<Value>,
    in_progress: Vec<Value>,
    needs_input: Vec<Value>,
}

impl Attention {
    fn read(db: &Connection, project: &str, limit: usize) -> Result<Self> {
        let mut result = Self::default();
        let [flow_state, wait_key] = work::FLOW_COLUMNS;
        let flow_join = work::CURRENT_FLOW_JOIN;
        // Carry the root through the active tree once. A closed or archived ancestor
        // removes its entire branch from the queue, including any unanswered questions.
        let (roots, needing, open_decisions, running_flows, waiting_flows, states, rows, reviews, reviews_total):
            (u64, u64, u64, u64, u64, String, String, String, u64) = db.prepare_cached(&format!("
            WITH RECURSIVE active(id,parent,root,kind,status) AS MATERIALIZED (
                SELECT n.id,n.parent,n.id,n.kind,n.current_status FROM work_nodes n
                WHERE n.parent=0 AND NOT n.archived AND n.current_status<>'closed'
                UNION ALL
                SELECT n.id,n.parent,a.root,n.kind,n.current_status FROM active a
                JOIN work_nodes n ON n.parent=a.id
                WHERE NOT n.archived AND n.current_status<>'closed'
            ), needs(id) AS (
                SELECT a.parent FROM active a JOIN task_questions q ON q.owner=a.id
                WHERE q.answer IS NULL AND a.parent<>0
                UNION SELECT n.parent FROM needs p JOIN work_nodes n ON n.id=p.id WHERE n.parent<>0
            ), counted AS (
                SELECT a.status,count(*) n,sum(a.parent=0) roots,count(needs.id) needing
                FROM active a LEFT JOIN needs ON needs.id=a.id
                WHERE a.kind<>'decision' GROUP BY a.status
            ), gates(id) AS (
                SELECT a.id FROM active a JOIN work_nodes n ON n.id=a.id
                WHERE a.kind<>'decision' AND json_extract(n.data,'$.review') IS NOT NULL
            ), blocks(finding,id) AS (
                SELECT a.id,t.id FROM active a JOIN work_nodes n ON n.id=a.id
                LEFT JOIN task_affected f ON f.owner=a.id
                JOIN active t ON t.id=coalesce(f.target,a.parent)
                WHERE a.kind IN ('defect','backlog_item') AND json_extract(n.data,'$.finding.blocking')=1
                  AND json_extract(n.data,'$.finding.status') IS NOT 'Closed'
                UNION ALL SELECT b.finding,n.parent FROM blocks b JOIN work_nodes n ON n.id=b.id WHERE n.parent<>0
            ), blockers(target,total) AS (
                SELECT id,count(*) FROM blocks GROUP BY id
            ), selected(section,id,root) AS (
                SELECT 'blocked',id,root FROM (SELECT id,root FROM active WHERE kind<>'decision' AND status='blocked' ORDER BY id LIMIT ?1)
                UNION ALL SELECT 'in_progress',id,root FROM (SELECT id,root FROM active WHERE kind<>'decision' AND status='in-progress' ORDER BY id LIMIT ?1)
                UNION ALL SELECT 'needs_input',id,root FROM (SELECT a.id,a.root FROM needs JOIN active a ON a.id=needs.id WHERE a.kind<>'decision' ORDER BY a.id LIMIT ?1)
            )
            SELECT (SELECT coalesce(sum(roots),0) FROM counted),
                   (SELECT coalesce(sum(needing),0) FROM counted),
                   (SELECT count(*) FROM task_questions q JOIN active a ON a.id=q.owner WHERE q.answer IS NULL),
                   (SELECT count(*) FROM work_flows f JOIN active a ON a.id=f.owner WHERE f.current=1 AND f.state='running'),
                   (SELECT count(*) FROM work_flows f WHERE f.current=1 AND f.state='waiting'
                    AND NOT EXISTS(SELECT 1 FROM active a WHERE a.id=f.owner AND a.kind<>'decision' AND a.status='blocked')),
                   (SELECT json_group_object(status,n) FROM counted),
                   (SELECT json_group_array(json_object('section',s.section,'id',i.public_id,'title',substr(json_extract(n.data,'$.title'),1,512),'type',n.kind,'status',n.current_status,
                    'flow_state',{flow_state},'wait_key',{wait_key},'review',json_extract(n.data,'$.review'),
                    'severity',{severity},'root',json_object('id',r.public_id,'title',substr(json_extract(root.data,'$.title'),1,512))) ORDER BY s.id)
                    FROM selected s JOIN work_nodes n ON n.id=s.id {flow_join} JOIN task_ids i ON i.owner=s.id
                    JOIN work_nodes root ON root.id=s.root JOIN task_ids r ON r.owner=s.root),
                   (SELECT json_group_array(json_object('task_id',i.public_id,'title',substr(json_extract(n.data,'$.title'),1,512),
                       'review',json_extract(n.data,'$.review'),'open_blocking_findings',coalesce(b.total,0)) ORDER BY a.id)
                    FROM (SELECT id FROM gates ORDER BY id LIMIT ?1) a
                    JOIN work_nodes n ON n.id=a.id JOIN task_ids i ON i.owner=a.id
                    LEFT JOIN blockers b ON b.target=a.id),
                   (SELECT count(*) FROM gates)", severity = work::severity("n.data")))?.query_row([limit], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?,r.get(8)?)))?;
        let states: BTreeMap<String, u64> = serde_json::from_str(&states)?;
        let blocked = states.get("blocked").copied().unwrap_or(0);
        result.counts = TaskCounts {
            open_tasks: roots,
            blocked,
            in_progress: states.get("in-progress").copied().unwrap_or(0),
            needs_input: needing,
            open_decisions,
            running_flows,
            waiting_flows,
            attention: open_decisions + blocked + waiting_flows,
            states,
        };
        result.reviews_total = reviews_total;
        result.reviews = serde_json::from_str(&reviews)?;
        for gate in &mut result.reviews {
            gate["project"] = project.into();
            work::flatten_review_summary(gate);
        }
        for mut row in serde_json::from_str::<Vec<Value>>(&rows)? {
            work::flatten_review_summary(&mut row);
            row["project"] = project.into();
            match row
                .as_object_mut()
                .unwrap()
                .remove("section")
                .as_ref()
                .and_then(Value::as_str)
            {
                Some("blocked") => {
                    blocked_context(db, &mut row)?;
                    result.blocked.push(row)
                }
                Some("in_progress") => result.in_progress.push(row),
                Some("needs_input") => result.needs_input.push(row),
                _ => unreachable!("attention query returned an invalid section"),
            }
        }
        Ok(result)
    }

    fn combine(&mut self, other: Self, limit: usize) {
        self.reviews_total += other.reviews_total;
        self.counts.open_tasks += other.counts.open_tasks;
        self.counts.blocked += other.counts.blocked;
        self.counts.in_progress += other.counts.in_progress;
        self.counts.needs_input += other.counts.needs_input;
        self.counts.open_decisions += other.counts.open_decisions;
        self.counts.running_flows += other.counts.running_flows;
        self.counts.waiting_flows += other.counts.waiting_flows;
        self.counts.attention += other.counts.attention;
        for (status, count) in other.counts.states {
            *self.counts.states.entry(status).or_default() += count;
        }
        for (to, from) in [
            (&mut self.reviews, other.reviews),
            (&mut self.blocked, other.blocked),
            (&mut self.in_progress, other.in_progress),
            (&mut self.needs_input, other.needs_input),
        ] {
            to.extend(from.into_iter().take(limit - to.len()));
        }
    }

    fn write(self, result: &mut Value, questions: Vec<Value>) {
        result["more"] = json!({
            "reviews": self.reviews_total > self.reviews.len() as u64,
            "blocked": self.counts.blocked > self.blocked.len() as u64,
            "in_progress": self.counts.in_progress > self.in_progress.len() as u64,
            "needs_input": self.counts.needs_input > self.needs_input.len() as u64,
            "decisions_open": self.counts.open_decisions > questions.len() as u64
        });
        result["decisions_open"] = questions.into();
        result["reviews"] = self.reviews.into();
        result["blocked"] = self.blocked.into();
        result["in_progress"] = self.in_progress.into();
        result["needs_input"] = self.needs_input.into();
    }
}

/// Adds the reason and time of the latest status change and the ancestor path.
fn blocked_context(db: &Connection, row: &mut Value) -> Result<()> {
    let owner = work::tasks::resolve(db, row["id"].as_str().context("blocked row without ID")?)?;
    let (reason, recorded_at) = db
        .prepare_cached(
            "SELECT substr(description,1,512),recorded_at FROM entry_status_history
            WHERE entry_id=? ORDER BY id DESC LIMIT 1",
        )?
        .query_row([owner], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, Option<String>>(1)?,
            ))
        })?;
    row["reason"] = reason.into();
    row["recorded_at"] = recorded_at.into();
    work::tasks::attach_ancestors(db, owner, row)
}

/// Orders open decisions oldest first; decisions without a creation time sort last.
fn oldest_first(a: &Value, b: &Value) -> std::cmp::Ordering {
    let created = |v: &Value| {
        (
            v["created_at"].is_null(),
            v["created_at"].as_str().map(str::to_owned),
        )
    };
    created(a)
        .cmp(&created(b))
        .then_with(|| a["project"].as_str().cmp(&b["project"].as_str()))
        .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
}

fn groups(db: &Connection, sql: &str) -> Result<BTreeMap<String, u64>> {
    Ok(db
        .prepare(sql)?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?)
}

#[derive(Clone)]
struct Overview {
    generation: i64,
    stamp: String,
    attention: Attention,
    rows: Vec<RecordMatch>,
    priority: Vec<RecordMatch>,
    activity: Vec<(super::timeline::Position, Value)>,
    questions: Vec<Value>,
    key: String,
}

#[derive(Default)]
pub(super) struct OverviewReads {
    projects: Mutex<BTreeMap<String, Arc<Mutex<Cached>>>>,
}
impl OverviewReads {
    pub(super) fn remove(&self, project: &str) {
        self.projects
            .lock()
            .expect("overview read lock poisoned")
            .remove(project);
    }
    fn project(&self, project: &str) -> Arc<Mutex<Cached>> {
        let mut projects = self.projects.lock().expect("overview read lock poisoned");
        projects.entry(project.to_owned()).or_default().clone()
    }
}

pub(super) struct Observation {
    pub identity: (u64, u64),
    previous: Option<(i64, String)>,
}
impl Observation {
    pub fn new(identity: (u64, u64)) -> Self {
        Self {
            identity,
            previous: None,
        }
    }
}

#[derive(Default)]
struct Cached {
    identity: Option<(u64, u64)>,
    stamp: String,
    first_page: Option<(usize, Overview)>,
    project: Option<Value>,
}

impl Cached {
    fn refresh(&mut self, db: &Connection, reader: &mut Observation) -> Result<()> {
        let stamp = database::commit_stamp(db)?;
        let version = db.pragma_query_value(None, "data_version", |row| row.get::<_, i64>(0))?;
        // SQLite data_version can only be compared across reads on the same connection.
        let unstamped_change = reader
            .previous
            .as_ref()
            .is_some_and(|(old_version, old_stamp)| *old_version != version && *old_stamp == stamp);
        if self.identity != Some(reader.identity) || self.stamp != stamp || unstamped_change {
            *self = Self {
                identity: Some(reader.identity),
                stamp: stamp.clone(),
                ..Self::default()
            };
        }
        reader.previous = Some((version, stamp));
        Ok(())
    }

    fn project_metadata(&mut self, db: &Connection) -> Result<Value> {
        if let Some(value) = &self.project {
            return Ok(value.clone());
        }
        let (all, archived, artifacts, flows): (u64, u64, u64, u64) = db.query_row(
            "SELECT (SELECT count(*) FROM work_nodes WHERE parent=0),
                    (SELECT count(*) FROM work_nodes WHERE parent=0 AND archived),
                    (SELECT count(*) FROM artifact_names),
                    (SELECT count(*) FROM work_flows WHERE current=1)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;
        let value = json!({"counts":{"all_tasks":all,"archived_tasks":archived,"artifacts":artifacts,"flows":flows},
            "flow_states":groups(db,"SELECT state,COUNT(*) FROM work_flows WHERE current=1 GROUP BY state")?});
        self.project = Some(value.clone());
        Ok(value)
    }
}

fn last_activity(items: &[(super::timeline::Position, Value)]) -> Value {
    items.first().map_or(Value::Null, |(_, v)| {
        if v["recorded_at"].is_null() {
            v["recorded_date"].clone()
        } else {
            v["recorded_at"].clone()
        }
    })
}

fn pending(db: &Connection, project: &str, count: u64) -> Result<Vec<Value>> {
    if count == 0 {
        return Ok(Vec::new());
    }
    Ok(work::decisions::summaries(
        db,
        project,
        Some("open"),
        "",
        0,
        super::timeline::OVERVIEW as u64,
    )?
    .into_iter()
    .map(|(_, v)| v)
    .collect())
}

#[derive(Default)]
struct WorkFilter<'a> {
    tags: Option<Vec<String>>,
    text: &'a str,
    kind: &'a str,
    view: &'a str,
    roots: bool,
    exclude_decisions: bool,
    status: &'a str,
    flow_state: &'a str,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct TaskKey {
    #[serde(default)]
    sort: String,
    project: String,
}

#[derive(Clone)]
struct RecordMatch {
    sort: String,
    item: Value,
}

fn matches(
    db: &Connection,
    project: &str,
    filter: &WorkFilter<'_>,
    after_id: i64,
    after_task: &TaskKey,
    count: u64,
) -> Result<Vec<RecordMatch>> {
    let (cte, source, sort, condition, order, after): (_, _, _, _, _, &dyn rusqlite::ToSql) =
        if filter.roots {
            (
                if filter.exclude_decisions {
                    format!("{}{},", task_order::ROOTS, task_order::projection(false))
                } else {
                    format!("{},", task_order::ROOTS)
                },
                if filter.exclude_decisions {
                    "(SELECT n.*,t.sort AS sort_key,t.has_children FROM projected t JOIN work_nodes n ON n.id=t.id WHERE t.first_level AND NOT t.boundary) AS work_nodes"
                } else {
                    "(SELECT n.*,o.sort_key FROM work_nodes n JOIN ordered_roots o ON o.id=n.id) AS work_nodes"
                },
                "sort_key",
                if project > after_task.project.as_str() {
                    "sort_key>=?1"
                } else {
                    "sort_key>?1"
                },
                "sort_key",
                &after_task.sort,
            )
        } else {
            (
                String::new(),
                "work_nodes",
                "'' AS sort_key",
                "id>?1",
                "id",
                &after_id,
            )
        };
    let (parent, children) = if filter.exclude_decisions {
        ("NULL AS parent", "has_children")
    } else {
        (
            "parent",
            "EXISTS(SELECT 1 FROM work_nodes child WHERE child.parent=work_nodes.id)",
        )
    };
    let active = if filter.roots && !filter.exclude_decisions {
        "archived=0 AND status<>'closed'"
    } else {
        "id IN (SELECT id FROM active_work_entries)"
    };
    let text = if filter.text.is_empty() {
        "AND ?3=''".into()
    } else {
        let active = matches!(filter.view, "current" | "findings").then_some("active_work_entries");
        format!(
            "AND id IN ({})",
            super::work::text_matches(active, filter.exclude_decisions)
        )
    };
    let progress = super::work::child_progress("p.id");
    let severity = super::work::severity("data");
    let summary = super::work::summary_columns("n");
    let flow_join = work::CURRENT_FLOW_JOIN;
    let mut stmt=db.prepare_cached(&format!("WITH RECURSIVE {cte} page AS MATERIALIZED (
       SELECT id,kind,substr(json_extract(data,'$.title'),1,512) title,archived,revision,{parent},label,
       {children} has_children,substr(json_extract(data,'$.desc'),1,512) description,
       (SELECT status FROM entry_status WHERE entry_id=work_nodes.id) status,(kind<>'decision' AND id IN (SELECT id FROM entries_needing_input)) needs_input,{sort},
       substr(json_extract(data,'$.next'),1,512) next,{severity} severity
       FROM {source} WHERE {condition}
       AND (?2='all' OR (?2='archived' AND archived=1) OR (({active}) AND (?2='current' OR (?2='findings' AND kind IN ('defect','backlog_item')))))
       {text}
       AND (?7='' OR kind=?7)
       AND (?8 IS NULL OR (SELECT count(*) FROM task_tags tt WHERE tt.owner=work_nodes.id AND tt.tag IN (SELECT value FROM json_each(?8)))=?9)
       AND (?5='' OR status=?5)
       AND (?6='' OR EXISTS(SELECT 1 FROM work_flows WHERE owner=work_nodes.id AND current=1 AND state=?6))
       ORDER BY {order} LIMIT ?4)
       SELECT p.id,p.kind,p.title,p.archived,p.revision,p.parent,p.label,p.has_children,p.description,p.status,p.needs_input,p.sort_key,
       task_ids.public_id,parent_id.public_id,p.next,p.severity,{progress},{summary} FROM page p JOIN task_ids ON task_ids.owner=p.id
       JOIN work_nodes n ON n.id=p.id {flow_join}
       LEFT JOIN task_ids parent_id ON parent_id.owner=p.parent
       ORDER BY p.{order}"))?;
    let mut rows = stmt.query(params![
        after,
        filter.view,
        filter.text,
        count,
        filter.status,
        filter.flow_state,
        filter.kind,
        filter
            .tags
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?,
        filter.tags.as_ref().map(Vec::len)
    ])?;
    let mut found = Vec::new();
    while let Some(r) = rows.next()? {
        found.push(read_match(project, r)?);
    }
    Ok(found)
}

fn read_match(project: &str, r: &rusqlite::Row<'_>) -> Result<RecordMatch> {
    let kind: String = r.get(1)?;
    let mut item = json!({"project":project,"id":r.get::<_,String>(12)?,"parent":r.get::<_,Option<String>>(13)?,"type":kind,"has_children":r.get::<_,bool>(7)?,"title":r.get::<_,String>(2)?,
                "desc":r.get::<_,Option<String>>(8)?,"status":r.get::<_,String>(9)?,"needs_input":r.get::<_,bool>(10)?,"archived":r.get::<_,bool>(3)?,"revision":r.get::<_,i64>(4)?,
                "next":r.get::<_,Option<String>>(14)?,"severity":r.get::<_,Option<String>>(15)?,
                "child_done":r.get::<_,i64>(16)?,"child_total":r.get::<_,i64>(17)?});
    super::work::read_summary_columns(r, 18, &mut item)?;
    Ok(RecordMatch {
        sort: r.get(11)?,
        item,
    })
}

fn current_roots(
    db: &Connection,
    project: &str,
    after: &TaskKey,
    count: u64,
    pending: bool,
) -> Result<Vec<RecordMatch>> {
    let comparison = if project > after.project.as_str() {
        ">="
    } else {
        ">"
    };
    let needs_input = if pending {
        "(n.kind<>'decision' AND p.id IN (SELECT id FROM entries_needing_input))"
    } else {
        "0"
    };
    let progress = super::work::child_progress("p.id");
    let severity = super::work::severity("n.data");
    let summary = super::work::summary_columns("n");
    let flow_join = work::CURRENT_FLOW_JOIN;
    let sql = format!("WITH {}, page AS MATERIALIZED (
        SELECT o.id,o.status,o.sort_key FROM ordered_roots o JOIN work_nodes n ON n.id=o.id
        WHERE n.archived=0 AND o.status<>'closed' AND o.sort_key{comparison}?1
        ORDER BY o.sort_key LIMIT ?2)
        SELECT p.id,n.kind,substr(json_extract(n.data,'$.title'),1,512),n.archived,n.revision,n.parent,n.label,
           EXISTS(SELECT 1 FROM work_nodes child WHERE child.parent=p.id),substr(json_extract(n.data,'$.desc'),1,512),p.status,{needs_input},p.sort_key,i.public_id,NULL,
           substr(json_extract(n.data,'$.next'),1,512),{severity},{progress},{summary}
        FROM page p JOIN work_nodes n ON n.id=p.id {flow_join} JOIN task_ids i ON i.owner=p.id ORDER BY p.sort_key",task_order::ROOTS);
    let mut stmt = db.prepare_cached(&sql)?;
    let mut rows = stmt.query(params![after.sort, count])?;
    let mut found = Vec::new();
    while let Some(r) = rows.next()? {
        found.push(read_match(project, r)?);
    }
    Ok(found)
}

type TaskPage = BTreeMap<TaskKey, Value>;

fn merge_tasks(page: &mut TaskPage, project: &str, rows: Vec<RecordMatch>, maximum: usize) {
    for row in rows {
        page.insert(
            TaskKey {
                sort: row.sort,
                project: project.to_owned(),
            },
            row.item,
        );
        if page.len() > maximum {
            page.pop_last();
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct RegistryCursor {
    signature: String,
    #[serde(flatten)]
    after: TaskKey,
}

#[derive(Deserialize, Serialize)]
struct WorkspaceTaskCursor {
    scope: String,
    snapshot: String,
    after: TaskKey,
}

impl Ledger {
    pub(super) fn root_tasks(
        &self,
        projects: &[String],
        args: &serde_json::Map<String, Value>,
        count: usize,
        scope: &str,
        token: Option<&str>,
    ) -> Result<Value> {
        let text = crate::records::fold(args.get("text").and_then(Value::as_str).unwrap_or(""));
        let filter = WorkFilter {
            text: &text,
            kind: args.get("type").and_then(Value::as_str).unwrap_or(""),
            view: args.get("view").and_then(Value::as_str).unwrap_or("all"),
            roots: true,
            tags: args
                .get("tag")
                .cloned()
                .map(serde_json::from_value)
                .transpose()?,
            exclude_decisions: args.get("exclude_decisions") == Some(&Value::Bool(true)),
            status: args.get("status").and_then(Value::as_str).unwrap_or(""),
            flow_state: args.get("flow_state").and_then(Value::as_str).unwrap_or(""),
        };
        self.workspace_tasks(projects, &filter, count, scope, token)
    }
    fn workspace_tasks(
        &self,
        projects: &[String],
        filter: &WorkFilter<'_>,
        count: usize,
        scope: &str,
        token: Option<&str>,
    ) -> Result<Value> {
        const MAX_CURSOR_BYTES: usize = 16_384;
        let cursor = if let Some(token) = token {
            ensure!(
                token.len() <= MAX_CURSOR_BYTES,
                "cursor_invalid: invalid workspace cursor"
            );
            let data: Value = crate::records::opaque_decode(token)
                .context("cursor_invalid: invalid workspace cursor")?;
            ensure!(
                data["scope"] == scope && data.get("after").is_some(),
                "cursor_stale: registry or search changed"
            );
            Some(
                serde_json::from_value::<WorkspaceTaskCursor>(data)
                    .context("cursor_invalid: invalid workspace cursor")?,
            )
        } else {
            None
        };
        let first = TaskKey::default();
        let after = cursor.as_ref().map_or(&first, |c| &c.after);
        let mut page = TaskPage::new();
        let mut versions = Vec::new();
        let mut unavailable = Vec::new();
        for project in projects {
            let result = self.read_project(project, true, |db| {
                Ok((
                    database::project_generation(db)?,
                    database::commit_stamp(db)?,
                    matches(db, project, filter, 0, after, count as u64 + 1)?,
                ))
            });
            match result {
                Ok((generation, stamp, rows)) => {
                    versions.push(json!([project, generation, stamp]));
                    merge_tasks(&mut page, project, rows, count + 1);
                }
                Err(e) => {
                    versions.push(json!([project, null]));
                    unavailable.push(
                        json!({"project":project,"error":crate::error::OriError::project_read(e)}),
                    );
                }
            }
        }
        let snapshot = crate::records::digest(&serde_json::to_string(&versions)?);
        ensure!(
            cursor.is_none_or(|c| c.snapshot == snapshot),
            "cursor_stale: project changed"
        );
        let mut keep = count;
        if filter.exclude_decisions {
            let mut bytes = 0;
            for (index, item) in page.values().take(count).enumerate() {
                bytes += serde_json::to_vec(item)?.len();
                if index > 0 && bytes > super::native::PAGE_BYTES {
                    keep = index;
                    break;
                }
            }
        }
        let next = if page.len() > keep {
            while page.len() > keep {
                page.pop_last();
            }
            let after = page.last_key_value().unwrap().0.clone();
            let token = crate::records::opaque_encode(&WorkspaceTaskCursor {
                scope: scope.to_owned(),
                snapshot,
                after,
            })?;
            ensure!(
                !filter.exclude_decisions || token.len() <= MAX_CURSOR_BYTES,
                "cursor_invalid: generated continuation exceeded the length limit"
            );
            Some(token)
        } else {
            None
        };
        let mut result =
            json!({"items":[],"unavailable":[],"examined":projects.len(),"next_cursor":null});
        result["items"] = Value::Array(page.into_values().collect());
        result["unavailable"] = Value::Array(unavailable);
        result["next_cursor"] = next.into();
        Ok(result)
    }

    pub(super) fn status_overview(
        &self,
        scope: Option<&str>,
        maximum: Option<u64>,
        cursor: Option<RegistryCursor>,
        priorities: bool,
    ) -> Result<Value> {
        let maximum = limit(maximum)? as usize;
        let mut projects = Vec::new();
        let mut items = TaskPage::new();
        let mut versions = vec![json!("task-order-v1")];
        let mut priority_items = TaskPage::new();
        let mut recent = Vec::new();
        let mut open_decisions = Vec::new();
        let mut active = 0;
        let mut totals = Attention::default();
        let mut scoped_metadata = None;
        let read = |project: &String| {
            let first = TaskKey::default();
            let after = cursor.as_ref().map_or(&first, |c| &c.after);
            let shared = self.overview_reads.project(project);
            let mut cache = shared
                .lock()
                .map_err(|_| anyhow::anyhow!("overview reader poisoned"))?;
            self.project_reader(project, false, |db, reader| {
                cache.refresh(db, reader)?;
                let metadata = scope.map(|_| cache.project_metadata(db)).transpose()?;
                if cursor.is_none()
                    && let Some((limit, page)) = &cache.first_page
                    && *limit == maximum
                {
                    return Ok((page.clone(), metadata));
                }
                let attention = Attention::read(db, project, maximum)?;
                let counts = &attention.counts;
                let rows = if counts.open_tasks > 0 {
                    current_roots(
                        db,
                        project,
                        after,
                        (maximum + 1) as u64,
                        counts.open_decisions > 0,
                    )?
                } else {
                    Vec::new()
                };
                let priority = if priorities && cursor.is_some() && counts.open_tasks > 0 {
                    current_roots(
                        db,
                        project,
                        &first,
                        maximum as u64,
                        counts.open_decisions > 0,
                    )?
                } else {
                    Vec::new()
                };
                let questions = pending(db, project, counts.open_decisions)?;
                let page = Overview {
                    generation: database::project_generation(db)?,
                    stamp: cache.stamp.clone(),
                    attention,
                    rows,
                    priority,
                    activity: super::timeline::recent(db, project)?,
                    questions,
                    key: db.query_row("SELECT key FROM task_project", [], |r| r.get(0))?,
                };
                if cursor.is_none() {
                    cache.first_page = Some((maximum, page.clone()));
                }
                Ok((page, metadata))
            })
        };
        let registered = match scope {
            Some(p) => vec![p.to_owned()],
            None => self.projects()?,
        };
        let helpers = self.workers.try_lease(registered.len().saturating_sub(1));
        let width = helpers.as_ref().map_or(1, |lease| 1 + lease.count());
        for group in registered.chunks(width) {
            let results = std::thread::scope(|scope| {
                let peers = group[1..]
                    .iter()
                    .map(|project| scope.spawn(|| read(project)))
                    .collect::<Vec<_>>();
                let first = read(&group[0]);
                std::iter::once(first)
                    .chain(
                        peers
                            .into_iter()
                            .map(|peer| peer.join().expect("project overview reader panicked")),
                    )
                    .collect::<Vec<_>>()
            });
            for (project, result) in group.iter().zip(results) {
                match result {
                    Ok((
                        Overview {
                            generation: g,
                            stamp,
                            attention,
                            rows,
                            priority,
                            activity,
                            questions,
                            key,
                        },
                        metadata,
                    )) => {
                        if let Some(metadata) = metadata {
                            scoped_metadata = Some((project.clone(), g, key.clone(), metadata));
                        }
                        merge_tasks(&mut priority_items, project, priority, maximum);
                        merge_tasks(&mut items, project, rows, maximum + 1);
                        active += usize::from(
                            attention.counts.open_tasks > 0 || attention.counts.running_flows > 0,
                        );
                        let mut summary = serde_json::to_value(&attention.counts)?;
                        totals.combine(attention, maximum);
                        summary["last_activity_at"] = last_activity(&activity);
                        super::timeline::merge(&mut recent, activity, projects.len());
                        open_decisions.extend(questions);
                        open_decisions.sort_by(oldest_first);
                        open_decisions.truncate(super::timeline::OVERVIEW);
                        summary["project"] = json!(project);
                        summary["key"] = json!(key);
                        projects.push(summary);
                        versions.push(json!([project, g, stamp]));
                    }
                    Err(e) if scope.is_some() => return Err(e),
                    Err(e) => {
                        let default_key =
                            Some(work::tasks::default_key(project)).filter(|key| !key.is_empty());
                        projects.push(json!({
                            "project": project,
                            "key": null,
                            "default_key": default_key,
                            "error": crate::error::OriError::project_read(e)
                        }));
                        versions.push(json!([project, null]));
                    }
                }
            }
        }
        let signature = crate::records::digest(&serde_json::to_string(&versions)?);
        if let Some(c) = &cursor {
            ensure!(
                c.signature == signature,
                "cursor_stale: registry or project changed"
            );
        }
        let next = if items.len() > maximum {
            items.pop_last();
            json!(RegistryCursor {
                signature,
                after: items.last_key_value().unwrap().0.clone()
            })
        } else {
            Value::Null
        };
        let items = items.into_values().collect::<Vec<_>>();
        let priority_items = if priorities && cursor.is_none() {
            items.clone()
        } else {
            priority_items.into_values().collect()
        };
        let mut counts = serde_json::to_value(&totals.counts)?;
        counts["projects"] = json!(projects.len());
        counts["active_projects"] = json!(active);
        let counts_complete = projects
            .iter()
            .all(|project| project.get("error").is_none());
        let mut result = json!({"counts_complete":counts_complete,"last_activity_at":last_activity(&recent),"recent":[],"projects":[],
            "counts":null,"priority_items":[],"items":[],"next_cursor":null});
        result["recent"] = Value::Array(recent.into_iter().map(|(_, row)| row).collect());
        result["projects"] = Value::Array(projects);
        result["counts"] = counts;
        result["priority_items"] = Value::Array(priority_items);
        result["items"] = Value::Array(items);
        result["next_cursor"] = next;
        totals.write(&mut result, open_decisions);
        if let Some((project, generation, key, mut metadata)) = scoped_metadata {
            result["project"] = project.into();
            result["key"] = key.into();
            result["generation"] = generation.into();
            result["flow_states"] = metadata["flow_states"].take();
            result["counts"]
                .as_object_mut()
                .unwrap()
                .extend(metadata["counts"].take().as_object().unwrap().clone());
        }
        Ok(result)
    }
}

pub(super) fn flows(db: &Connection, project: &str, args: &Value) -> Result<Value> {
    let state = args["state"].as_str().unwrap_or("");
    ensure!(
        state.is_empty() || crate::operations::FLOW_STATES.contains(&state),
        "invalid_argument: unknown flow state"
    );
    let page = super::native::page(db, project, "flow_list", args)?;
    let mut stmt = db.prepare(&format!(
        "SELECT f.owner,f.state,f.rev,substr(json_extract(n.data,'$.title'),1,512),
            substr(json_extract(f.data,'$.checkpoint'),1,512),json_extract(f.data,'$.wait.key'),
            substr(json_extract(f.data,'$.wait.reason'),1,512),json_type(f.data,'$.wait')='object',
            CASE WHEN f.state='closed' THEN substr(json_extract(f.data,'$.outcome'),1,512) END,
            b.owner IS NOT NULL,b.used,b.cap,b.deadline,
            ({open_passes}),
            ({since}),
            (SELECT t.public_id FROM task_ids t JOIN work_budgets r ON r.owner=t.owner
             WHERE t.owner=({root}) AND t.owner<>f.owner)
       FROM work_flows f JOIN work_nodes n ON n.id=f.owner LEFT JOIN work_budgets b ON b.owner=f.owner
       WHERE f.current=1 AND (?1='' OR f.state=?1) ORDER BY f.owner LIMIT ?2 OFFSET ?3",
        open_passes = work::flow::open_passes_sql("f.owner"),
        since = work::flow::flow_since_sql("f.owner"),
        root = work::flow::budget_root_sql("f.owner"),
    ))?;
    let mut rows = stmt.query(params![state, page.limit + 1, page.offset])?;
    let mut items = Vec::new();
    while let Some(r) = rows.next()? {
        let owner: i64 = r.get(0)?;
        let wait = if r.get::<_, bool>(7)? {
            json!({"key":r.get::<_,Option<String>>(5)?,"reason":r.get::<_,Option<String>>(6)?})
        } else {
            Value::Null
        };
        let budget = if r.get::<_, bool>(9)? {
            json!({"used":r.get::<_,i64>(10)?,"cap":r.get::<_,Option<i64>>(11)?,
                "deadline":r.get::<_,Option<String>>(12)?,"open":r.get::<_,i64>(13)?})
        } else {
            Value::Null
        };
        let mut item = json!({"task_id":work::tasks::identifier(db,owner)?,"state":r.get::<_,String>(1)?,
            "revision":r.get::<_,i64>(2)?,"title":r.get::<_,String>(3)?,"checkpoint":r.get::<_,Option<String>>(4)?,
            "wait":wait,"outcome":r.get::<_,Option<String>>(8)?,"budget":budget,
            "since":r.get::<_,Option<String>>(14)?,"budget_root":r.get::<_,Option<String>>(15)?});
        work::tasks::attach_ancestors(db, owner, &mut item)?;
        items.push(item);
    }
    super::native::paged(
        db,
        project,
        "flow_list",
        args,
        page,
        items,
        Some(super::native::PAGE_BYTES),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oldest_first_sorts_missing_creation_time_last() {
        let row = |id: &str, created: Value| json!({"project":"p","id":id,"created_at":created});
        let mut rows = [
            row("a", Value::Null),
            row("b", "2026-02-01T00:00:00Z".into()),
            row("c", "2026-01-01T00:00:00Z".into()),
        ];
        rows.sort_by(oldest_first);
        let ids: Vec<_> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["c", "b", "a"]);
    }
}
