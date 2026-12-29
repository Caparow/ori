use super::{
    Ledger,
    connections::Observation,
    owners,
    paging::{ProjectRead, ProjectRows, WorkspaceReads, WorkspaceWords, snapshot},
    task_order, work,
};
use crate::limits::DASH_LIMIT_MAX;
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
    answered_decisions: u64,
    all_decisions: u64,
    attention: u64,
    states: BTreeMap<String, u64>,
}

#[derive(Clone, Default)]
struct Attention {
    counts: TaskCounts,
    flow_states: BTreeMap<String, u64>,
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
        let listed = work::decisions::in_decisions_or_blocked();
        // Carry the root through the active tree once. A closed or archived ancestor
        // removes its entire branch from the queue, including any unanswered questions.
        // `task_blocked` in `flow_rows` applies the same rule through `decisions::VISIBLE`.
        let (roots, needing, open_decisions, waiting_flows, states, rows, reviews, reviews_total):
            (u64, u64, u64, u64, String, String, String, u64) = db.prepare_cached(&format!("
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
                   (SELECT count(*) FROM work_flows f WHERE f.current=1 AND f.state='waiting'
                    AND NOT {listed}),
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
                   (SELECT count(*) FROM gates)", severity = work::severity("n.data")))?.query_row([limit], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?)))?;
        let states: BTreeMap<String, u64> = serde_json::from_str(&states)?;
        let blocked = states.get("blocked").copied().unwrap_or(0);
        // Lists of answered and all decisions include archived and closed branches.
        let (answered_decisions, all_decisions) = db
            .prepare_cached(
                "SELECT count(*) FILTER (WHERE answer IS NOT NULL),count(*) FROM task_questions",
            )?
            .query_row([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        result.flow_states = groups(
            db,
            "SELECT state,COUNT(*) FROM work_flows WHERE current=1 GROUP BY state",
        )?;
        result.counts = TaskCounts {
            open_tasks: roots,
            blocked,
            in_progress: states.get("in-progress").copied().unwrap_or(0),
            needs_input: needing,
            open_decisions,
            answered_decisions,
            all_decisions,
            running_flows: result.flow_states.get("running").copied().unwrap_or(0),
            waiting_flows,
            attention: open_decisions + blocked + waiting_flows,
            states,
        };
        result.reviews_total = reviews_total;
        result.reviews = serde_json::from_str(&reviews)?;
        for gate in &mut result.reviews {
            gate["project"] = project.into();
            super::continuations::flatten_review_summary(gate);
        }
        for mut row in serde_json::from_str::<Vec<Value>>(&rows)? {
            super::continuations::flatten_review_summary(&mut row);
            row["project"] = project.into();
            match row
                .as_object_mut()
                .unwrap()
                .remove("section")
                .as_ref()
                .and_then(Value::as_str)
            {
                Some("blocked") => {
                    let owner =
                        owners::resolve(db, row["id"].as_str().context("blocked row without ID")?)?;
                    work::blocked_context(db, owner, &mut row)?;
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
        self.counts.answered_decisions += other.counts.answered_decisions;
        self.counts.all_decisions += other.counts.all_decisions;
        self.counts.running_flows += other.counts.running_flows;
        self.counts.waiting_flows += other.counts.waiting_flows;
        self.counts.attention += other.counts.attention;
        for (status, count) in other.counts.states {
            *self.counts.states.entry(status).or_default() += count;
        }
        for (state, count) in other.flow_states {
            *self.flow_states.entry(state).or_default() += count;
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
        result["flow_states"] = json!(self.flow_states);
        result["decisions_open"] = questions.into();
        result["reviews"] = self.reviews.into();
        result["blocked"] = self.blocked.into();
        result["in_progress"] = self.in_progress.into();
        result["needs_input"] = self.needs_input.into();
    }
}

/// Orders open decisions oldest first; decisions without a creation time sort last.
/// `decisions::oldest` applies the same order in SQL.
pub(super) fn oldest_first(a: &Value, b: &Value) -> std::cmp::Ordering {
    let created = |v: &Value| {
        (
            v["created_at"].is_null(),
            v["created_at"].as_str().map(|value| {
                super::database::recorded_instant(value)
                    .expect("creation instant verified by decision query")
            }),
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

#[derive(Default)]
struct Cached {
    identity: Option<(u64, u64)>,
    stamp: String,
    first_page: Option<(usize, Overview)>,
    project: Option<Value>,
    flows: Option<Arc<Vec<FlowKey>>>,
}

impl Cached {
    fn refresh(&mut self, db: &Connection, reader: &mut Observation) -> Result<()> {
        let identity = reader.identity;
        let (stamp, unstamped_change) = reader.observe(db)?;
        if self.identity != Some(identity) || self.stamp != stamp || unstamped_change {
            *self = Self {
                identity: Some(identity),
                stamp: stamp.to_owned(),
                ..Self::default()
            };
        }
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
        let value =
            json!({"all_tasks":all,"archived_tasks":archived,"artifacts":artifacts,"flows":flows});
        self.project = Some(value.clone());
        Ok(value)
    }

    fn flow_keys(&mut self, db: &Connection) -> Result<Arc<Vec<FlowKey>>> {
        if self.flows.is_none() {
            self.flows = Some(Arc::new(flow_keys(db)?));
        }
        Ok(self.flows.as_ref().unwrap().clone())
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
    Ok(
        work::decisions::oldest(db, project, None, [""; 3], super::timeline::OVERVIEW as u64)?
            .into_iter()
            .map(|(_, _, v)| v)
            .collect(),
    )
}

#[derive(Default)]
struct WorkFilter<'a> {
    words: WorkspaceWords,
    in_progress_roots: bool,
    tags: Option<Vec<String>>,
    text: &'a str,
    text_matches: Option<String>,
    kind: &'a str,
    view: &'a str,
    exclude_decisions: bool,
    include_status_history: bool,
    status: &'a str,
    flow_state: &'a str,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct RowKey {
    #[serde(default)]
    sort: String,
    project: String,
    id: String,
}

#[derive(Clone)]
struct RecordMatch {
    sort: String,
    /// Orders rows of one project whose `sort` is equal; empty where `sort` is unique.
    id: String,
    item: Value,
}

fn matches(
    db: &Connection,
    project: &str,
    filter: &WorkFilter<'_>,
    after_row: &RowKey,
    count: u64,
) -> Result<Vec<RecordMatch>> {
    let (cte, source) = if filter.exclude_decisions {
        (
            format!(
                "{}{},",
                task_order::ROOTS,
                task_order::projection(false, true)
            ),
            "(SELECT n.*,t.sort AS sort_key,t.has_children FROM projected t JOIN work_nodes n ON n.id=t.id WHERE t.first_level AND NOT t.boundary) AS work_nodes",
        )
    } else {
        (
            format!("{},", task_order::ROOTS),
            "(SELECT n.*,o.sort_key FROM work_nodes n JOIN ordered_roots o ON o.id=n.id) AS work_nodes",
        )
    };
    let condition = if project > after_row.project.as_str() {
        "sort_key>=?1"
    } else {
        "sort_key>?1"
    };
    let (parent, children) = if filter.exclude_decisions {
        ("NULL AS parent", "has_children")
    } else {
        (
            "parent",
            "EXISTS(SELECT 1 FROM work_nodes child WHERE child.parent=work_nodes.id)",
        )
    };
    let active = if !filter.exclude_decisions {
        "archived=0 AND status<>'closed'"
    } else {
        "id IN (SELECT id FROM active_work_entries)"
    };
    let (text_ctes, text, context) = if let Some(matches) = &filter.text_matches {
        (
            format!("{matches},"),
            "AND id IN (SELECT id FROM text_tree)",
            "p.id NOT IN (SELECT id FROM text_hits)",
        )
    } else {
        (String::new(), "AND ?3=''", "0")
    };
    let filters = work::task_filters(
        "work_nodes",
        "status",
        active,
        ["?5", "?7", "?2", "?6", "?8", "?9", "?11"],
    );
    let no_waiting_flow = work::no_waiting_flow("work_nodes");
    let progress = super::work::child_progress("p.id");
    let severity = super::work::severity("data");
    let summary = super::work::summary_columns("n");
    let history = work::status::history_columns(filter.include_status_history);
    let flow_join = work::CURRENT_FLOW_JOIN;
    let mut stmt=db.prepare_cached(&format!("WITH RECURSIVE {cte} {text_ctes} page AS MATERIALIZED (
       SELECT id,kind,substr(json_extract(data,'$.title'),1,512) title,archived,revision,{parent},label,
       {children} has_children,substr(json_extract(data,'$.desc'),1,512) description,
       (SELECT status FROM entry_status WHERE entry_id=work_nodes.id) status,(kind<>'decision' AND id IN (SELECT id FROM entries_needing_input)) needs_input,sort_key,
       substr(json_extract(data,'$.next'),1,512) next,{severity} severity
       FROM {source} WHERE {condition}
       AND {filters} {text}
       AND (NOT ?10 OR (kind<>'decision' AND ({active}) AND status='in-progress' AND {no_waiting_flow}))
       ORDER BY sort_key LIMIT ?4)
       SELECT p.id,p.kind,p.title,p.archived,p.revision,p.parent,p.label,p.has_children,p.description,p.status,p.needs_input,p.sort_key,
       task_ids.public_id,parent_id.public_id,p.next,p.severity,{progress},{context},{summary}{history} FROM page p JOIN task_ids ON task_ids.owner=p.id
       JOIN work_nodes n ON n.id=p.id {flow_join}
       LEFT JOIN task_ids parent_id ON parent_id.owner=p.parent
       ORDER BY p.sort_key"))?;
    let mut rows = stmt.query(params![
        after_row.sort,
        filter.view,
        filter.text,
        count,
        (!filter.status.is_empty()).then_some(filter.status),
        (!filter.flow_state.is_empty()).then_some(filter.flow_state),
        (!filter.kind.is_empty()).then_some(filter.kind),
        filter
            .tags
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?,
        filter.tags.as_ref().map(Vec::len),
        filter.in_progress_roots,
        filter
            .words
            .remaining(project)
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?
    ])?;
    let mut found = Vec::new();
    while let Some(r) = rows.next()? {
        let mut entry = read_match(project, r)?;
        if filter.include_status_history {
            entry.item["status_history"] = work::status::read_history(r)?;
        }
        found.push(entry);
    }
    Ok(found)
}

fn read_match(project: &str, r: &rusqlite::Row<'_>) -> Result<RecordMatch> {
    let kind: String = r.get(1)?;
    let mut item = json!({"project":project,"id":r.get::<_,String>(12)?,"parent":r.get::<_,Option<String>>(13)?,"type":kind,"has_children":r.get::<_,bool>(7)?,"title":r.get::<_,String>(2)?,
                "desc":r.get::<_,Option<String>>(8)?,"status":r.get::<_,String>(9)?,"needs_input":r.get::<_,bool>(10)?,"archived":r.get::<_,bool>(3)?,"revision":r.get::<_,i64>(4)?,
                "next":r.get::<_,Option<String>>(14)?,"severity":r.get::<_,Option<String>>(15)?,
                "child_done":r.get::<_,i64>(16)?,"child_total":r.get::<_,i64>(17)?});
    super::work::read_summary_columns(r, 19, &mut item)?;
    item["context"] = r.get::<_, bool>(18)?.into();
    Ok(RecordMatch {
        sort: r.get(11)?,
        id: String::new(),
        item,
    })
}

fn current_roots(
    db: &Connection,
    project: &str,
    after: &RowKey,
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
        WHERE n.archived=0 AND n.kind<>'decision' AND o.status<>'closed' AND o.sort_key{comparison}?1
        ORDER BY o.sort_key LIMIT ?2)
        SELECT p.id,n.kind,substr(json_extract(n.data,'$.title'),1,512),n.archived,n.revision,n.parent,n.label,
           EXISTS(SELECT 1 FROM work_nodes child WHERE child.parent=p.id),substr(json_extract(n.data,'$.desc'),1,512),p.status,{needs_input},p.sort_key,i.public_id,NULL,
           substr(json_extract(n.data,'$.next'),1,512),{severity},{progress},0,{summary}
        FROM page p JOIN work_nodes n ON n.id=p.id {flow_join} JOIN task_ids i ON i.owner=p.id ORDER BY p.sort_key",task_order::ROOTS);
    let mut stmt = db.prepare_cached(&sql)?;
    let mut rows = stmt.query(params![after.sort, count])?;
    let mut found = Vec::new();
    while let Some(r) = rows.next()? {
        found.push(read_match(project, r)?);
    }
    Ok(found)
}

type RowPage = BTreeMap<RowKey, Value>;

fn merge_rows(page: &mut RowPage, project: &str, rows: Vec<RecordMatch>, maximum: usize) {
    for row in rows {
        page.insert(
            RowKey {
                sort: row.sort,
                project: project.to_owned(),
                id: row.id,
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
    after: RowKey,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    skipped: Vec<usize>,
}

#[derive(Deserialize, Serialize)]
struct WorkspaceCursor {
    scope: String,
    snapshot: String,
    after: RowKey,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    skipped: Vec<usize>,
}

impl Ledger {
    pub(super) fn root_tasks(
        &self,
        reads: &mut WorkspaceReads,
        projects: &[String],
        args: &serde_json::Map<String, Value>,
        count: usize,
        scope: &str,
        token: Option<&str>,
    ) -> Result<Value> {
        let text = crate::records::fold(args.get("text").and_then(Value::as_str).unwrap_or(""));
        let filter = WorkFilter {
            words: WorkspaceWords::new(projects, args)?,
            in_progress_roots: args
                .get("attention")
                .is_some_and(|v| v == "in_progress_roots"),
            text: &text,
            text_matches: (!text.is_empty())
                .then(|| work::text_matches(args, "active_work_entries")),
            kind: args.get("type").and_then(Value::as_str).unwrap_or(""),
            view: args.get("view").and_then(Value::as_str).unwrap_or("all"),
            tags: args
                .get("tag")
                .cloned()
                .map(serde_json::from_value)
                .transpose()?,
            exclude_decisions: args.get("exclude_decisions") == Some(&Value::Bool(true)),
            include_status_history: args.get("include_status_history") == Some(&Value::Bool(true)),
            status: args.get("status").and_then(Value::as_str).unwrap_or(""),
            flow_state: args.get("flow_state").and_then(Value::as_str).unwrap_or(""),
        };
        let mut page = Self::workspace_rows(
            reads,
            projects,
            count,
            scope,
            token,
            |reader, after, count| {
                let project = reader.project;
                reader.read(|db, _| matches(db, project, &filter, after, count))
            },
        )?;
        page["examined"] = projects.len().into();
        Ok(page)
    }
    /// Flows of all projects in the order of `FLOW_ORDER`.
    pub(super) fn workspace_flows(
        &self,
        reads: &mut WorkspaceReads,
        projects: &[String],
        args: &serde_json::Map<String, Value>,
        count: usize,
        scope: &str,
        token: Option<&str>,
    ) -> Result<Value> {
        let filter = FlowFilter::new(args)?;
        Self::workspace_rows(
            reads,
            projects,
            count,
            scope,
            token,
            |reader, after, count| {
                let project = reader.project;
                self.flow_reader(project, Some(reader), |db, keys| {
                    let mut rows = flow_rows(db, project, keys, &filter, after, count, 0)?;
                    for row in &mut rows {
                        row.item["project"] = project.into();
                    }
                    Ok(rows)
                })
            },
        )
    }
    /// Open decisions of all projects in the order of `oldest_first`.
    pub(super) fn workspace_decisions(
        &self,
        reads: &mut WorkspaceReads,
        projects: &[String],
        args: &serde_json::Map<String, Value>,
        count: usize,
        scope: &str,
        token: Option<&str>,
    ) -> Result<Value> {
        let text = args.get("text").and_then(Value::as_str);
        Self::workspace_rows(
            reads,
            projects,
            count,
            scope,
            token,
            |reader, after, count| {
                let project = reader.project;
                let after = [&after.sort, &after.project, &after.id].map(String::as_str);
                reader.read(|db, _| {
                    let rows = work::decisions::oldest(db, project, text, after, count)?
                        .into_iter()
                        .map(|(sort, id, item)| RecordMatch { sort, id, item })
                        .collect();
                    Ok(rows)
                })
            },
        )
    }

    /// Reads a project with the ordered keys of its current flows, kept until its next commit.
    fn flow_reader<T>(
        &self,
        project: &str,
        workspace: Option<&mut ProjectRead<'_>>,
        f: impl FnOnce(&Connection, &[FlowKey]) -> Result<T>,
    ) -> Result<T> {
        let shared = self.overview_reads.project(project);
        // Locked before the connection, as in `status_overview`.
        let mut cache = shared
            .lock()
            .map_err(|_| anyhow::anyhow!("overview reader poisoned"))?;
        let read = |db: &Connection, reader: &mut Observation| {
            cache.refresh(db, reader)?;
            let keys = cache.flow_keys(db)?;
            drop(cache);
            f(db, &keys)
        };
        match workspace {
            Some(reader) => reader.read(read),
            None => self.project_reader(project, read),
        }
    }

    pub(super) fn project_flows(&self, project: &str, args: &Value) -> Result<Value> {
        self.flow_reader(project, None, |db, keys| flows(db, project, keys, args))
    }
    /// Merges the rows `read` returns after a key, at most the given count from each project.
    fn workspace_rows(
        reads: &mut WorkspaceReads,
        projects: &[String],
        count: usize,
        scope: &str,
        token: Option<&str>,
        read: impl Fn(&mut ProjectRead<'_>, &RowKey, u64) -> Result<Vec<RecordMatch>>,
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
                serde_json::from_value::<WorkspaceCursor>(data)
                    .context("cursor_invalid: invalid workspace cursor")?,
            )
        } else {
            None
        };
        let first = RowKey::default();
        let after = cursor.as_ref().map_or(&first, |c| &c.after);
        let mut page = RowPage::new();
        let mut skipped = Vec::new();
        for (index, project) in projects.iter().enumerate() {
            if cursor
                .as_ref()
                .is_some_and(|c| c.skipped.binary_search(&index).is_ok())
            {
                reads.version_only(project);
                skipped.push(index);
            } else if let Some(rows) =
                reads.read(project, |reader| read(reader, after, count as u64 + 1))?
            {
                merge_rows(&mut page, project, rows, count + 1);
            } else {
                skipped.push(index);
            }
        }
        let versions: Vec<_> = reads.named_versions(projects).collect();
        if let Some(cursor) = cursor {
            ensure!(
                cursor.snapshot == snapshot(&versions, &cursor.skipped)?,
                "cursor_stale: project changed"
            );
        }
        let keep = super::paging::PageBudget::new(count, super::paging::PAGE_BYTES)
            .prefix(0, page.values())?;
        let next = if page.len() > keep {
            while page.len() > keep {
                page.pop_last();
            }
            let after = page.last_key_value().unwrap().0.clone();
            let token = crate::records::opaque_encode(&WorkspaceCursor {
                scope: scope.to_owned(),
                snapshot: snapshot(&versions, &skipped)?,
                after,
                skipped,
            })?;
            ensure!(
                token.len() <= MAX_CURSOR_BYTES,
                crate::error::Refusal::CONTINUATION_TOO_LONG
            );
            Some(token)
        } else {
            None
        };
        let mut result = json!({"items":[],"unavailable":[],"next_cursor":null});
        result["items"] = Value::Array(page.into_values().collect());
        result["unavailable"] = Value::Array(std::mem::take(&mut reads.unavailable));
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
        WorkspaceReads::run(self, scope, |reads, registered| {
            self.overview_attempt(
                reads,
                registered,
                scope,
                maximum,
                cursor.as_ref(),
                priorities,
            )
        })
    }

    fn overview_attempt(
        &self,
        reads: &mut WorkspaceReads,
        registered: &[String],
        scope: Option<&str>,
        maximum: usize,
        cursor: Option<&RegistryCursor>,
        priorities: bool,
    ) -> Result<Value> {
        let mut projects = Vec::new();
        let mut items = RowPage::new();
        let mut priority_items = RowPage::new();
        let mut recent = Vec::new();
        let mut open_decisions = Vec::new();
        let mut active = 0;
        let mut totals = Attention::default();
        let mut scoped_metadata = None;
        let previous = cursor.map_or(&[][..], |c| &c.skipped);
        let mut skipped = Vec::new();
        let read = |reader: &mut ProjectRead<'_>, index: usize| {
            let project = reader.project;
            if previous.binary_search(&index).is_ok() {
                return reader.read(|_, _| {
                    Err(crate::error::OriError::new(
                        crate::error::ErrorCode::ProjectUnavailable,
                        "Skipped after a read failure on an earlier page",
                    )
                    .into())
                });
            }
            let first = RowKey::default();
            let after = cursor.as_ref().map_or(&first, |c| &c.after);
            let shared = self.overview_reads.project(project);
            let mut cache = shared
                .lock()
                .map_err(|_| anyhow::anyhow!("overview reader poisoned"))?;
            reader.read(|db, reader| {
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
        let helpers = self.workers.try_lease(registered.len().saturating_sub(1));
        let width = helpers.as_ref().map_or(1, |lease| 1 + lease.count());
        for group in registered.chunks(width) {
            let start = reads.versions.len();
            let run =
                |i: usize| ProjectRead::run(self, &group[i], |reader| read(reader, start + i));
            let results = std::thread::scope(|scope| {
                let run = &run;
                let peers = (1..group.len())
                    .map(|i| scope.spawn(move || run(i)))
                    .collect::<Vec<_>>();
                let first = run(0);
                std::iter::once(first)
                    .chain(
                        peers
                            .into_iter()
                            .map(|peer| peer.join().expect("project overview reader panicked")),
                    )
                    .collect::<Vec<_>>()
            });
            for (read, result) in results {
                let project = read.project;
                if scope.is_some()
                    && let Err(error) = result
                {
                    return Err(error);
                }
                match reads.record(read, result)? {
                    ProjectRows::Available(
                        generation,
                        (
                            Overview {
                                attention,
                                rows,
                                priority,
                                activity,
                                questions,
                                key,
                            },
                            metadata,
                        ),
                    ) => {
                        if let Some(metadata) = metadata {
                            scoped_metadata = Some((project, generation, key.clone(), metadata));
                        }
                        merge_rows(&mut priority_items, project, priority, maximum);
                        merge_rows(&mut items, project, rows, maximum + 1);
                        active += usize::from(
                            attention.counts.open_tasks > 0
                                || attention
                                    .flow_states
                                    .iter()
                                    .any(|(state, count)| state != "closed" && *count > 0),
                        );
                        let mut summary = serde_json::to_value(&attention.counts)?;
                        summary["flow_states"] = json!(attention.flow_states);
                        totals.combine(attention, maximum);
                        summary["last_activity_at"] = last_activity(&activity);
                        super::timeline::merge(&mut recent, activity, projects.len());
                        open_decisions.extend(questions);
                        open_decisions.sort_by(oldest_first);
                        open_decisions.truncate(super::timeline::OVERVIEW);
                        summary["project"] = json!(project);
                        summary["key"] = json!(key);
                        projects.push(summary);
                    }
                    ProjectRows::Unavailable(mut summary) => {
                        skipped.push(reads.versions.len() - 1);
                        let default_key =
                            Some(work::tasks::default_key(project)).filter(|key| !key.is_empty());
                        summary["key"] = Value::Null;
                        summary["default_key"] = json!(default_key);
                        projects.push(summary);
                    }
                }
            }
        }
        let mut versions = vec![json!("task-order-v1")];
        versions.extend(reads.named_versions(registered));
        if let Some(c) = &cursor {
            ensure!(
                c.signature == snapshot(&versions, previous)?,
                "cursor_stale: registry or project changed"
            );
        }
        let next = if items.len() > maximum {
            items.pop_last();
            json!(RegistryCursor {
                signature: snapshot(&versions, &skipped)?,
                after: items.last_key_value().unwrap().0.clone(),
                skipped,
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
        if let Some((project, generation, key, metadata)) = scoped_metadata {
            result["project"] = project.into();
            result["key"] = key.into();
            result["generation"] = generation.into();
            result["counts"]
                .as_object_mut()
                .unwrap()
                .extend(metadata.as_object().unwrap().clone());
        }
        Ok(result)
    }
}

/// Waiting, running, paused, then closed flows; within a state the newest transition first.
const FLOW_ORDER: &str = concat!(
    "printf('%d:%015d:%019d',
        CASE state WHEN 'waiting' THEN 0 WHEN 'running' THEN 1 WHEN 'paused' THEN 2 ELSE 3 END,",
    task_order::newest_first!("since"),
    ",owner)"
);

struct FlowFilter<'a> {
    state: &'a str,
    waiting: bool,
}

impl<'a> FlowFilter<'a> {
    fn new(args: &'a serde_json::Map<String, Value>) -> Result<Self> {
        let state = args.get("state").and_then(Value::as_str).unwrap_or("");
        ensure!(
            state.is_empty() || crate::vocabulary::FLOW_FILTERS.contains(&state),
            "invalid_argument: unknown flow state"
        );
        Ok(Self {
            state,
            waiting: args.get("attention").is_some_and(|v| v == "waiting"),
        })
    }
}

/// Position of a current flow in `FLOW_ORDER`.
struct FlowKey {
    sort: String,
    owner: i64,
    waiting: bool,
}

fn flow_keys(db: &Connection) -> Result<Vec<FlowKey>> {
    let mut stmt = db.prepare_cached(&format!(
        "WITH stamped AS MATERIALIZED (
            SELECT f.owner,f.state,({since}) since,
                CASE WHEN f.state='waiting' THEN NOT {listed} ELSE 0 END waiting
            FROM work_flows f WHERE f.current=1
        )
        SELECT {FLOW_ORDER} sort_key,owner,waiting FROM stamped ORDER BY sort_key",
        listed = work::decisions::in_decisions_or_blocked(),
        since = work::flow::flow_since_sql("f.owner"),
    ))?;
    let keys = stmt.query_map([], |r| {
        Ok(FlowKey {
            sort: r.get(0)?,
            owner: r.get(1)?,
            waiting: r.get(2)?,
        })
    })?;
    Ok(keys.collect::<rusqlite::Result<_>>()?)
}

/// The ranks of `FLOW_ORDER` that a state filter selects, as the bounds of `FlowKey::sort`.
fn flow_ranks(state: &str) -> [&'static str; 2] {
    match state {
        "waiting" => ["0", "1"],
        "running" => ["1", "2"],
        "paused" => ["2", "3"],
        "closed" => ["3", "4"],
        "active" => ["0", "3"],
        _ => ["0", "4"],
    }
}

fn flow_rows(
    db: &Connection,
    project: &str,
    keys: &[FlowKey],
    filter: &FlowFilter<'_>,
    after: &RowKey,
    count: u64,
    offset: u64,
) -> Result<Vec<RecordMatch>> {
    let [first, end] =
        flow_ranks(filter.state).map(|rank| keys.partition_point(|key| *key.sort < *rank));
    let keys = &keys[first..end];
    let last = (after.sort.as_str(), after.project.as_str());
    let start = keys.partition_point(|key| (key.sort.as_str(), project) <= last);
    let page: Vec<_> = keys[start..]
        .iter()
        .filter(|key| !filter.waiting || key.waiting)
        .skip(offset as usize)
        .take(count as usize)
        .collect();
    let owners: Vec<_> = page.iter().map(|key| key.owner).collect();
    let mut stmt = db.prepare_cached(&format!(
        "SELECT f.owner,f.state,f.rev,substr(json_extract(n.data,'$.title'),1,512),
            substr(json_extract(f.data,'$.checkpoint'),1,512),json_extract(f.data,'$.wait.key'),
            substr(json_extract(f.data,'$.wait.reason'),1,512),json_type(f.data,'$.wait')='object',
            CASE WHEN f.state='closed' THEN substr(json_extract(f.data,'$.outcome'),1,512) END,
            b.owner IS NOT NULL,b.used,b.cap,b.deadline,
            ({open_passes}),
            ({since}),
            (SELECT t.public_id FROM task_ids t JOIN work_budgets r ON r.owner=t.owner
             WHERE t.owner=({root}) AND t.owner<>f.owner),
            n.kind<>'decision' AND n.current_status='blocked' AND {visible}
       FROM json_each(?1) p CROSS JOIN work_flows f ON f.owner=p.value AND f.current=1
       JOIN work_nodes n ON n.id=f.owner LEFT JOIN work_budgets b ON b.owner=f.owner AND n.parent=0
       ORDER BY p.key",
        open_passes = work::flow::open_passes_sql("f.owner"),
        since = work::flow::flow_since_sql("f.owner"),
        root = owners::top_sql("f.owner"),
        visible = work::decisions::VISIBLE,
    ))?;
    let mut rows = stmt.query([serde_json::to_string(&owners)?])?;
    let mut found = Vec::new();
    for key in page {
        let r = rows
            .next()?
            .context("listed flow without a current record")?;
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
        let mut item = json!({"task_id":owners::identifier(db,owner)?,"state":r.get::<_,String>(1)?,
            "revision":r.get::<_,i64>(2)?,"title":r.get::<_,String>(3)?,"checkpoint":r.get::<_,Option<String>>(4)?,
            "wait":wait,"outcome":r.get::<_,Option<String>>(8)?,"budget":budget,
            "since":r.get::<_,Option<String>>(14)?,"budget_root":r.get::<_,Option<String>>(15)?,
            "task_blocked":r.get::<_,bool>(16)?});
        work::attach_ancestors(db, owner, &mut item)?;
        found.push(RecordMatch {
            sort: key.sort.clone(),
            id: String::new(),
            item,
        });
    }
    Ok(found)
}

fn flows(db: &Connection, project: &str, keys: &[FlowKey], args: &Value) -> Result<Value> {
    let filter = FlowFilter::new(
        args.as_object()
            .context("invalid_argument: expected object")?,
    )?;
    let page = super::paging::page(db, project, "flow_list", args)?;
    let first = RowKey::default();
    let items = flow_rows(
        db,
        project,
        keys,
        &filter,
        &first,
        page.limit + 1,
        page.offset,
    )?
    .into_iter()
    .map(|row| row.item)
    .collect();
    super::paging::paged(
        db,
        project,
        "flow_list",
        args,
        page,
        items,
        Some(super::paging::PAGE_BYTES),
    )
}

#[cfg(test)]
pub(super) fn list_flows(db: &Connection, project: &str, args: &Value) -> Result<Value> {
    flows(db, project, &flow_keys(db)?, args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_metadata_requires_same_reader_identity_and_version() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let path = tmp.path().join("project.db");
        let db = Connection::open(&path)?;
        db.execute_batch("CREATE TABLE project_state(generation); INSERT INTO project_state VALUES(1);
            CREATE TABLE search_commits(generation,stamp); INSERT INTO search_commits VALUES(1,'stamp');")?;
        let mut cache = Cached::default();
        let mut reader = Observation::new((1, 1));
        cache.refresh(&db, &mut reader)?;
        cache.project = Some(json!("first"));
        cache.refresh(&db, &mut reader)?;
        assert_eq!(cache.project, Some(json!("first")));
        Connection::open(&path)?.execute_batch("CREATE TABLE other(value)")?;
        cache.refresh(&db, &mut reader)?;
        assert!(cache.project.is_none());
        cache.project = Some(json!("second"));
        cache.refresh(&db, &mut Observation::new((1, 2)))?;
        assert!(cache.project.is_none());
        Ok(())
    }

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
