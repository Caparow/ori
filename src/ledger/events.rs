use super::owners::owner_address;
use crate::vocabulary::Author;
use anyhow::{Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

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
pub(super) fn write_event(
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
