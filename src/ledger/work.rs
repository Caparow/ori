pub(super) mod decisions;
pub(super) mod evidence;
pub(super) mod flow;
mod links;
mod records;
pub(super) mod snapshot;
pub(crate) mod tags;
pub(in crate::ledger) mod tasks;
pub(super) mod transfer;
pub(super) use records::{
    CURRENT_FLOW_JOIN, FLOW_COLUMNS, flatten_review, flatten_review_summary, log_reply,
    read_summary_columns, summary_columns, text_matches, tree_context,
};
pub(super) mod status;

use super::database::work_events;
use super::native::revision;
use crate::vocabulary::Author;
use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

pub(super) fn severity(data: &str) -> String {
    format!("json_extract({data},'$.finding.severity')")
}

/// Two integer columns: closed children and all children, excluding archived ones and decisions.
pub(super) fn child_progress(owner: &str) -> String {
    include_str!("work/child_progress.sql")
        .trim()
        .replace("{owner}", owner)
}

/// The task detail query: the select list, the child-progress columns, then the FROM clause.
pub(super) static DETAIL_SQL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    [
        include_str!("work/detail_select.sql"),
        &child_progress("?1"),
        include_str!("work/detail_from.sql"),
    ]
    .join("\n")
});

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
    tags::init(db)?;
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

fn req<'a>(args: &'a Value, name: &str) -> Result<&'a str> {
    args[name]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .with_context(|| format!("invalid_argument: missing {name}"))
}
fn array(value: &Value) -> Result<&Vec<Value>> {
    value
        .as_array()
        .context("invalid_argument: address must be an array")
}
fn segment(s: &Value) -> Result<(&str, &str)> {
    let kind = req(s, "kind")?;
    let label = req(s, "id")?;
    ensure!(
        crate::operations::KINDS.contains(&kind),
        "invalid_argument: unknown address kind"
    );
    ensure!(
        crate::operations::valid_address_label(label)
            || label
                .strip_prefix('@')
                .is_some_and(|n| n.parse::<i64>().is_ok_and(|n| n > 0)),
        "invalid_argument: invalid identifier"
    );
    Ok((kind, label))
}
fn child(db: &Connection, owner: i64, kind: &str, label: &str) -> Result<Option<i64>> {
    Ok(db
        .query_row(
            "SELECT id FROM work_nodes WHERE parent=? AND kind=? AND label=?",
            params![owner, kind, label],
            |r| r.get(0),
        )
        .optional()?)
}
pub(super) fn resolve_owner(db: &Connection, address: &Value) -> Result<i64> {
    if let Some(id) = address.as_str() {
        return tasks::resolve(db, id);
    }
    let mut parent = 0;
    for s in array(address)? {
        let (kind, id) = segment(s)?;
        parent = child(db, parent, kind, id)?.with_context(|| format!("not_found: {kind} {id}"))?;
    }
    Ok(parent)
}
pub(super) fn owner_address(db: &Connection, id: i64) -> Result<Value> {
    let mut stmt=db.prepare("WITH RECURSIVE a(id,parent,kind,label,depth) AS (SELECT id,parent,kind,label,1 FROM work_nodes WHERE id=? UNION ALL SELECT n.id,n.parent,n.kind,n.label,a.depth+1 FROM work_nodes n JOIN a ON n.id=a.parent) SELECT kind,label FROM a ORDER BY depth DESC")?;
    let rows = stmt
        .query_map([id], |r| {
            Ok(json!({"kind":r.get::<_,String>(0)?,"id":r.get::<_,String>(1)?}))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    ensure!(id == 0 || !rows.is_empty(), "not_found: task");
    Ok(Value::Array(rows))
}
fn row_data(db: &Connection, id: i64) -> Result<Value> {
    let (rev, origin, data, archived): (i64, String, String, bool) = db
        .prepare_cached(
            "SELECT n.revision,n.origin,n.data,n.archived FROM work_nodes n WHERE n.id=?",
        )?
        .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .optional()?
        .context("not_found: task")?;
    let mut value: Value = serde_json::from_str(&data)?;
    value["origin"] = serde_json::from_str(&origin)?;
    value["revision"] = rev.into();
    value["archived"] = archived.into();
    Ok(value)
}
fn top(db: &Connection, id: i64) -> Result<i64> {
    if id == 0 {
        return Ok(0);
    }
    Ok(db.query_row("WITH RECURSIVE a(id,parent) AS (SELECT id,parent FROM work_nodes WHERE id=? UNION ALL SELECT n.id,n.parent FROM work_nodes n JOIN a ON n.id=a.parent) SELECT id FROM a WHERE parent=0",[id],|r|r.get(0))?)
}
fn historical(db: &Connection, owner: i64) -> Result<bool> {
    Ok(db.prepare_cached("WITH RECURSIVE ancestry(id,parent,archived) AS (
        SELECT id,parent,archived FROM work_nodes WHERE id=? UNION ALL
        SELECT n.id,n.parent,n.archived FROM ancestry a JOIN work_nodes n ON n.id=a.parent)
        SELECT EXISTS(SELECT 1 FROM ancestry a JOIN entry_status s ON s.entry_id=a.id WHERE a.archived OR s.status='closed')")?
        .query_row([owner],|r|r.get(0))?)
}

pub(super) fn active(db: &Connection, id: i64) -> Result<()> {
    if id != 0 {
        let archived: bool = db.query_row(
            "SELECT archived FROM work_nodes WHERE id=?",
            [top(db, id)?],
            |r| r.get(0),
        )?;
        ensure!(!archived, "conflict: task archived");
    }
    Ok(())
}
fn check_rev(args: &Value, rev: i64) -> Result<()> {
    if let Some(n) = args.get("if_revision").filter(|v| !v.is_null())
        && n.as_i64() != Some(rev)
    {
        return Err(crate::error::OriError::revision(rev, None).into());
    }
    Ok(())
}
fn check_task_rev(db: &Connection, owner: i64, expected: Option<i64>, current: i64) -> Result<()> {
    let Some(expected) = expected.filter(|&rev| rev != current) else {
        return Ok(());
    };
    let mut fields = std::collections::BTreeSet::new();
    let mut query = db.prepare_cached(
        "SELECT event FROM work_events WHERE owner=? AND json_extract(event,'$.revision')>?",
    )?;
    for row in query.query_map(params![owner, expected], |r| r.get::<_, String>(0))? {
        let event: Value = serde_json::from_str(&row?)?;
        let known: &[&str] = match event["type"].as_str() {
            Some("updated") => {
                if event.get("tags_added").is_some() || event.get("tags_removed").is_some() {
                    fields.insert("tags".to_owned());
                }
                if let Some(changed) = event["timeline_fields"].as_array() {
                    fields.extend(changed.iter().filter_map(Value::as_str).map(str::to_owned));
                } else if let Some(patch) = event["patch"].as_object() {
                    fields.extend(
                        patch
                            .keys()
                            .filter(|k| {
                                !matches!(
                                    k.as_str(),
                                    "id" | "task" | "request_key" | "if_revision" | "author"
                                )
                            })
                            .map(|k| match k.as_str() {
                                "tags" | "add_tags" | "remove_tags" => "tags".to_owned(),
                                _ => k.clone(),
                            }),
                    );
                }
                &[]
            }
            Some("note") => &["notes"],
            Some("task_answer" | "task_reopen") => &["answer", "status"],
            Some("archive" | "reopen") => &["archived", "status", "disposition"],
            Some("task_link" | "task_unlink") => &["links"],
            Some("move") => &["parent"],
            Some("log") => &["log"],
            _ => &[],
        };
        fields.extend(known.iter().map(|s| s.to_string()));
    }
    let fields = (!fields.is_empty()).then(|| fields.into_iter().collect());
    Err(crate::error::OriError::revision(current, fields).into())
}
fn new_data(title: &str, desc: &str, status: &str) -> Value {
    json!({"title":title,"desc":desc,"status":status,"next":null,"assignee":null,"disposition":null,
    "finding":null,"acceptance":null,"position":null,"working_revision":null,"notes":[],"references":[]})
}
fn insert_generated_node(
    db: &Connection,
    parent: i64,
    kind: &str,
    public_id: &str,
    data: &Value,
) -> Result<i64> {
    let locator: String = db.query_row(
        "SELECT '@'||(coalesce(max(id),0)+1) FROM work_nodes",
        [],
        |r| r.get(0),
    )?;
    insert_node(db, parent, kind, &locator, &json!(public_id), data, false)
}
fn insert_node(
    db: &Connection,
    parent: i64,
    kind: &str,
    label: &str,
    origin: &Value,
    data: &Value,
    archived: bool,
) -> Result<i64> {
    db.prepare_cached("INSERT INTO work_nodes(parent,kind,label,ordinal,origin,revision,archived,data) SELECT ?1,?2,?3,coalesce(max(ordinal),-1)+1,?4,?5,?6,?7 FROM work_nodes WHERE parent=?1")?.execute(params![parent,kind,label,origin.to_string(),revision(db)?,archived,data.to_string()])?;
    Ok(db.last_insert_rowid())
}
fn append_note(data: &mut Value, text: &str, author: &Author) -> Result<Value> {
    data["notes"]
        .as_array_mut()
        .context("invalid stored notes")?
        .push(json!({"text":text,"author":author}));
    Ok(json!({"type":"note","note":{"text":text}}))
}
fn store(db: &Connection, id: i64, mut data: Value) -> Result<()> {
    let object = data.as_object_mut().context("invalid object")?;
    for key in ["project", "address", "revision", "origin", "archived"] {
        object.remove(key);
    }
    let encoded = data.to_string();
    let differs: bool = db.query_row(
        "SELECT data<>?1 FROM work_nodes WHERE id=?2",
        params![encoded, id],
        |r| r.get(0),
    )?;
    if differs {
        db.execute(
            "UPDATE work_nodes SET data=?,revision=? WHERE id=?",
            params![encoded, revision(db)?, id],
        )?;
    }
    Ok(())
}
pub(in crate::ledger) struct Log<'a> {
    pub(super) text: &'a str,
    pub(super) source: Option<&'a str>,
}

pub(in crate::ledger) fn event(
    db: &Connection,
    id: i64,
    author: &Author,
    data: &Value,
    log: Option<Log<'_>>,
) -> Result<i64> {
    write_event(db, id, author, data, log, false)
}
fn write_event(
    db: &Connection,
    id: i64,
    author: &Author,
    data: &Value,
    log: Option<Log<'_>>,
    imported: bool,
) -> Result<i64> {
    let owner = match db
        .query_row("SELECT public_id FROM task_ids WHERE owner=?", [id], |r| {
            r.get::<_, String>(0)
        })
        .optional()?
    {
        Some(id) => json!(id),
        None => owner_address(db, id)?,
    };
    ensure!(
        (data["type"] == "log") == log.is_some(),
        "log payload does not match event type"
    );
    let source = if let Some(log) = &log {
        ensure!(data.get("text").is_none(), "log metadata contains text");
        ensure!(
            !log.text.trim().is_empty(),
            "invalid_argument: missing text"
        );
        log.source
    } else {
        None
    };
    db.execute(
        "INSERT INTO work_events(owner,address,event,source)
         VALUES(?1,?2,json_set(CASE WHEN NOT ?5
         THEN json_set(?3,'$.recorded_at',strftime('%Y-%m-%dT%H:%M:%fZ','now'),'$.revision',(SELECT revision FROM work_nodes WHERE id=?1)) ELSE ?3 END,'$.author',json(?6),'$.timeline_id',lower(hex(randomblob(16)))),
         CASE WHEN ?4 IS NULL AND json_extract(?3,'$.type')='log' THEN 'native-log:'||hex(randomblob(16)) ELSE ?4 END)",
        params![
            id,
            owner.to_string(),
            data.to_string(),
            source,imported,serde_json::to_string(author)?
        ],
    )?;
    let event_id = db.last_insert_rowid();
    if let Some(log) = log {
        db.execute(
            "INSERT INTO task_log_messages VALUES(?,?)",
            params![event_id, log.text.as_bytes()],
        )?;
    }
    let status = match data["type"].as_str() {
        Some("created") => data["status"].as_str(),
        Some("updated" | "task_answer" | "task_reopen") => data["new_status"].as_str(),
        Some("archive") => Some("closed"),
        Some("reopen") => data["new_status"].as_str(),
        _ => None,
    };
    if let Some(status) = status {
        db.execute("UPDATE entry_status_history SET source_event=?1, description=?4 WHERE id=(SELECT id FROM entry_status_history WHERE entry_id=?2 ORDER BY id DESC LIMIT 1) AND source_event IS NULL AND new_status=?3",params![event_id,id,status,data["reason"].as_str().or_else(||data["description"].as_str())])?;
    }
    Ok(event_id)
}
fn subtree(db: &Connection, id: i64) -> Result<Vec<i64>> {
    let mut stmt=db.prepare("WITH RECURSIVE t(id) AS (SELECT ? UNION ALL SELECT n.id FROM work_nodes n JOIN t ON n.parent=t.id) SELECT id FROM t")?;
    Ok(stmt
        .query_map([id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
pub(super) fn call(db: &Connection, project: &str, tool: &str, args: &Value) -> Result<Value> {
    let mut value = if tool.starts_with("task_") {
        tasks::call(db, project, tool, args)?
    } else if tool.starts_with("flow_") {
        flow::call(db, project, tool, args)?
    } else {
        bail!("unknown work operation {tool}")
    };
    if value.is_object() {
        value["project"] = project.into();
    }
    Ok(value)
}

#[cfg(test)]
mod tests;
