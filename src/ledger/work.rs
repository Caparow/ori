pub(super) mod batch;
mod context;
pub(super) mod decisions;
pub(super) mod evidence;
pub(super) mod flow;
mod links;
mod mutation;
use mutation::{
    append_note, check_rev, check_task_rev, insert_generated_node, new_data, store, subtree,
};
mod records;
pub(super) mod snapshot;
pub(crate) mod tags;
pub(in crate::ledger) mod tasks;
pub(super) mod transfer;
pub(super) use records::{
    CURRENT_FLOW_JOIN, DETAIL_SQL, FLOW_COLUMNS, ancestors, attach_ancestors, blocked_context,
    child_progress, no_waiting_flow, read_summary_columns, severity, summary_columns, task_filters,
    text_matches,
};
pub(super) mod status;

use super::database::work_events;
use super::events::{Log, event, write_event};
use super::owners::{
    self, active, array, child, historical, owner_address, req, resolve_owner, row_data, segment,
    top,
};
use super::receipts::revision;
use crate::vocabulary::Author;
use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

pub(super) fn init(db: &Connection) -> Result<()> {
    let work_events = work_events();
    db.execute_batch(&format!("
    CREATE TABLE work_nodes(
        id INTEGER PRIMARY KEY, parent INTEGER NOT NULL, kind TEXT NOT NULL, label TEXT NOT NULL,
        ordinal INTEGER NOT NULL, origin TEXT NOT NULL, revision INTEGER NOT NULL,
        archived INTEGER NOT NULL DEFAULT 0,
        current_status TEXT GENERATED ALWAYS AS (json_extract(data,'$.status')) STORED NOT NULL,
        data TEXT NOT NULL, UNIQUE(parent,kind,label));
    CREATE TABLE task_ids(owner INTEGER PRIMARY KEY REFERENCES work_nodes(id) ON DELETE CASCADE,public_id TEXT NOT NULL UNIQUE);
    CREATE TABLE task_affected(owner INTEGER PRIMARY KEY REFERENCES work_nodes(id) ON DELETE CASCADE,target INTEGER NOT NULL REFERENCES work_nodes(id));
    CREATE INDEX task_affected_target ON task_affected(target);
    CREATE INDEX work_order ON work_nodes(parent,ordinal,id,archived,current_status,kind);
    {work_events};
    CREATE INDEX work_event_owner ON work_events(owner,id);
    CREATE TABLE work_flows(
        id INTEGER PRIMARY KEY,owner INTEGER NOT NULL REFERENCES work_nodes(id),current INTEGER NOT NULL,
        state TEXT NOT NULL,rev INTEGER NOT NULL,data TEXT NOT NULL);
    CREATE UNIQUE INDEX current_flow ON work_flows(owner) WHERE current=1;
    CREATE TABLE work_wait_keys(key TEXT PRIMARY KEY,flow INTEGER NOT NULL REFERENCES work_flows(id));
    CREATE TABLE work_budgets(
        owner INTEGER PRIMARY KEY REFERENCES work_nodes(id),initial INTEGER NOT NULL,used INTEGER NOT NULL,
        cap INTEGER,deadline TEXT,rev INTEGER NOT NULL);
    CREATE TABLE work_passes(
        budget INTEGER REFERENCES work_budgets(owner),owner INTEGER NOT NULL REFERENCES work_nodes(id),
        flow INTEGER REFERENCES work_flows(id),key TEXT NOT NULL,round INTEGER NOT NULL,assignment TEXT NOT NULL,
        outcome TEXT,active INTEGER NOT NULL,PRIMARY KEY(budget,key),UNIQUE(budget,round));
    "))?;
    flow_periods(db)?;
    decisions::init(db)?;
    super::database::schema::init_tags(db)?;
    db.execute_batch("CREATE TABLE task_log_messages(event INTEGER PRIMARY KEY REFERENCES work_events(id) ON DELETE CASCADE,text BLOB NOT NULL);
        CREATE VIEW work_event_content AS SELECT e.id,e.owner,e.address,e.source,
        CASE WHEN m.event IS NULL THEN e.event ELSE json_set(e.event,'$.text',CAST(m.text AS TEXT)) END event
        FROM work_events e LEFT JOIN task_log_messages m ON m.event=e.id")?;
    evidence::init(db)?;
    db.execute_batch("CREATE TABLE moved_event_pins(event INTEGER PRIMARY KEY REFERENCES work_events(id) ON DELETE CASCADE,pin TEXT NOT NULL);
        CREATE VIEW task_event_content AS SELECT e.id,e.owner,e.address,
        CASE WHEN p.event IS NULL THEN e.event ELSE json_set(e.event,'$.artifact',json(p.pin)) END event
        FROM work_event_content e LEFT JOIN moved_event_pins p ON p.event=e.id")?;
    status::init(db)
}

fn flow_periods(db: &Connection) -> Result<()> {
    db.execute_batch("
        CREATE TABLE work_flow_periods(owner INTEGER PRIMARY KEY REFERENCES work_nodes(id),revision INTEGER NOT NULL);
        CREATE TRIGGER flow_period_create AFTER INSERT ON work_nodes BEGIN
            UPDATE native_clock SET counter=counter+1;
            INSERT INTO work_flow_periods SELECT NEW.id,counter FROM native_clock;
        END;
        CREATE TRIGGER flow_period_reopen AFTER UPDATE OF archived ON work_nodes
        WHEN OLD.archived AND NOT NEW.archived BEGIN
            UPDATE native_clock SET counter=counter+1;
            INSERT OR REPLACE INTO work_flow_periods SELECT NEW.id,counter FROM native_clock;
        END;
        CREATE TRIGGER flow_period_adopt BEFORE UPDATE OF revision ON work_nodes BEGIN
            INSERT OR IGNORE INTO work_flow_periods VALUES(OLD.id,OLD.revision);
        END;")?;
    Ok(())
}

pub(super) fn call(db: &Connection, project: &str, tool: &str, args: &Value) -> Result<Value> {
    if tool == "task_context" {
        context::read(db, project, args)
    } else if tool.starts_with("task_") {
        tasks::call(db, project, tool, args)
    } else if tool.starts_with("flow_") {
        flow::call(db, project, tool, args)
    } else {
        bail!("unknown work operation {tool}")
    }
}

#[cfg(test)]
mod tests;
