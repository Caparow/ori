use crate::{
    error::OriError,
    export::{ExportFormat, ExportRequest},
    ledger::{owners, work},
    vocabulary::KINDS,
};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, Row};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub(super) struct Source<'a> {
    pub db: &'a Connection,
    pub cancelled: &'a dyn Fn() -> bool,
}

pub(super) struct Selection {
    pub nodes: Vec<Node>,
    pub ids: HashSet<String>,
}

pub(super) struct Node {
    pub owner: i64,
    pub id: String,
    pub kind: String,
    pub parent: Option<String>,
    ordinal: i64,
    revision: i64,
}

pub(super) struct Task {
    pub data: Value,
    pub tags: Vec<String>,
    pub decision: Option<Value>,
    pub affected: Option<String>,
    pub links: Vec<Value>,
    pub history: Vec<History>,
    pub flows: Vec<Flow>,
    pub budget: Option<Budget>,
    pub passes: Vec<Pass>,
}

#[derive(Serialize)]
pub(super) struct History {
    pub previous_status: Option<String>,
    pub status: String,
    pub description: Option<String>,
    pub recorded_at: Option<String>,
    pub source_event: Option<i64>,
    pub author: Option<Value>,
}

#[derive(Serialize)]
pub(super) struct Flow {
    pub id: i64,
    pub current: bool,
    pub state: String,
    pub revision: i64,
    pub data: Value,
}

#[derive(Serialize)]
pub(super) struct Budget {
    pub owner: String,
    pub initial: i64,
    pub used: i64,
    pub cap: Option<i64>,
    pub deadline: Option<String>,
    pub revision: i64,
}

#[derive(Serialize)]
pub(super) struct Pass {
    pub budget: Option<String>,
    pub flow: Option<i64>,
    pub key: String,
    pub round: i64,
    pub assignment: String,
    pub outcome: Option<String>,
    pub active: bool,
    pub origin_project: Option<String>,
    pub origin_address: Option<String>,
}

const NODE: &str = "SELECT n.id,t.public_id,n.kind,p.public_id,n.ordinal,n.revision
     FROM work_nodes n JOIN task_ids t ON t.owner=n.id LEFT JOIN task_ids p ON p.owner=n.parent";

fn node(row: &Row<'_>) -> rusqlite::Result<Node> {
    Ok(Node {
        owner: row.get(0)?,
        id: row.get(1)?,
        kind: row.get(2)?,
        parent: row.get(3)?,
        ordinal: row.get(4)?,
        revision: row.get(5)?,
    })
}

impl Source<'_> {
    pub fn check(&self) -> Result<()> {
        ensure!(!(self.cancelled)(), "conflict: export cancelled");
        Ok(())
    }

    pub fn selection(&self, request: &ExportRequest) -> Result<Selection> {
        const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;
        let mut picks = Vec::new();
        let mut ids = HashSet::new();
        let mut lookup = self.db.prepare(&format!("{NODE} WHERE t.public_id=?"))?;
        for item in &request.items {
            self.check()?;
            ensure!(
                (1..=MAX_SAFE_INTEGER).contains(&item.if_revision),
                "invalid_argument: expected a positive safe integer revision"
            );
            ensure!(
                ids.insert(item.task.clone()),
                "invalid_argument: duplicate task {}",
                item.task
            );
            let task = lookup
                .query_row([&item.task], node)
                .optional()?
                .with_context(|| format!("not_found: task {}", item.task))?;
            ensure!(
                KINDS.contains(&task.kind.as_str()) && task.kind != "decision",
                "invalid_argument: {} cannot be selected",
                task.id
            );
            ensure!(
                task.revision == item.if_revision as i64,
                OriError::revision(task.revision, None)
            );
            picks.push(task);
        }
        let mut children = self.db.prepare(&format!("{NODE} WHERE n.parent=?"))?;
        let mut index = 0;
        while index < picks.len() {
            self.check()?;
            for child in children.query_map([picks[index].owner], node)? {
                self.check()?;
                let child = child?;
                if ids.insert(child.id.clone()) {
                    picks.push(child);
                }
            }
            index += 1;
        }
        picks.sort_unstable_by_key(|n| std::cmp::Reverse((n.ordinal, n.owner)));
        let mut roots = Vec::new();
        let mut branches = HashMap::<String, Vec<Node>>::new();
        for row in picks {
            if let Some(parent) = row.parent.as_ref().filter(|id| ids.contains(*id)) {
                branches.entry(parent.clone()).or_default().push(row);
            } else {
                roots.push(row);
            }
        }
        let mut nodes = Vec::with_capacity(ids.len());
        while let Some(row) = roots.pop() {
            if let Some(children) = branches.remove(&row.id) {
                roots.extend(children);
            }
            nodes.push(row);
        }
        ensure!(
            nodes.len() == ids.len(),
            "conflict: inconsistent task hierarchy"
        );
        Ok(Selection { nodes, ids })
    }

    pub fn task(&self, node: &Node, format: ExportFormat) -> Result<Task> {
        self.check()?;
        let db = self.db;
        let owner = node.owner;
        let data = owners::row_data(db, owner)?;
        let decision = if node.kind == "decision" {
            let mut question = json!({});
            work::decisions::fields(db, owner, &mut question)?;
            Some(question)
        } else {
            None
        };
        let affected = db
            .prepare_cached(&owners::affected_sql("?"))?
            .query_row([owner], |row| row.get(0))
            .optional()?;
        let links = db
            .prepare_cached(
                "SELECT s.public_id,l.relation,t.public_id FROM task_links l
             JOIN task_ids s ON s.owner=l.source JOIN task_ids t ON t.owner=l.target
             WHERE l.source=?1 OR l.target=?1 ORDER BY l.source,l.target,l.relation",
            )?
            .query_map([owner], |row| {
                Ok(json!({"source":row.get::<_,String>(0)?,
                "relation":row.get::<_,String>(1)?, "target":row.get::<_,String>(2)?}))
            })?
            .collect::<rusqlite::Result<_>>()?;
        let mut flows = Vec::new();
        let mut stmt = db.prepare_cached(
            "SELECT id,current,state,rev,data FROM work_flows WHERE owner=? ORDER BY id",
        )?;
        let mut rows = stmt.query([owner])?;
        while let Some(row) = rows.next()? {
            self.check()?;
            flows.push(Flow {
                id: row.get(0)?,
                current: row.get(1)?,
                state: row.get(2)?,
                revision: row.get(3)?,
                data: serde_json::from_str(row.get_ref(4)?.as_str()?)?,
            });
        }
        let mut task = Task {
            data,
            tags: work::tags::for_owner(db, owner)?,
            decision,
            affected,
            links,
            flows,
            history: Vec::new(),
            budget: None,
            passes: Vec::new(),
        };
        if format == ExportFormat::Summary {
            return Ok(task);
        }
        let mut stmt = db.prepare_cached(
            "SELECT h.previous_status,h.new_status,h.description,h.recorded_at,h.source_event,
             json_extract(e.event,'$.author') FROM entry_status_history h
             LEFT JOIN work_events e ON e.id=h.source_event AND e.owner=h.entry_id
             WHERE h.entry_id=? ORDER BY h.id",
        )?;
        let mut rows = stmt.query([owner])?;
        while let Some(row) = rows.next()? {
            self.check()?;
            task.history.push(History {
                previous_status: row.get(0)?,
                status: row.get(1)?,
                description: row.get(2)?,
                recorded_at: row.get(3)?,
                source_event: row.get(4)?,
                author: row
                    .get::<_, Option<String>>(5)?
                    .map(|s| serde_json::from_str(&s))
                    .transpose()?,
            });
        }
        task.budget = db
            .prepare_cached(
                "SELECT t.public_id,b.initial,b.used,b.cap,b.deadline,b.rev FROM work_budgets b
             JOIN task_ids t ON t.owner=b.owner WHERE b.owner=?",
            )?
            .query_row([owners::top(db, owner)?], |row| {
                Ok(Budget {
                    owner: row.get(0)?,
                    initial: row.get(1)?,
                    used: row.get(2)?,
                    cap: row.get(3)?,
                    deadline: row.get(4)?,
                    revision: row.get(5)?,
                })
            })
            .optional()?;
        let mut stmt = db.prepare_cached(
            "SELECT b.public_id,p.flow,p.key,p.round,p.assignment,p.outcome,p.active,o.project,o.address
             FROM work_passes p LEFT JOIN task_ids b ON b.owner=p.budget
             LEFT JOIN pass_budget_origin o ON o.pass=p.rowid WHERE p.owner=? ORDER BY p.round,p.rowid")?;
        let mut rows = stmt.query([owner])?;
        while let Some(row) = rows.next()? {
            self.check()?;
            task.passes.push(Pass {
                budget: row.get(0)?,
                flow: row.get(1)?,
                key: row.get(2)?,
                round: row.get(3)?,
                assignment: row.get(4)?,
                outcome: row.get(5)?,
                active: row.get(6)?,
                origin_project: row.get(7)?,
                origin_address: row.get(8)?,
            });
        }
        Ok(task)
    }

    pub fn events(
        &self,
        owner: i64,
        mut visit: impl FnMut(i64, Value) -> Result<()>,
    ) -> Result<()> {
        let mut stmt = self
            .db
            .prepare_cached("SELECT id,event FROM task_event_content WHERE owner=? ORDER BY id")?;
        let mut rows = stmt.query([owner])?;
        while let Some(row) = rows.next()? {
            self.check()?;
            visit(
                row.get(0)?,
                serde_json::from_str(row.get_ref(1)?.as_str()?)?,
            )?;
        }
        Ok(())
    }
}
