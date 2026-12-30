use super::continuations::{bounded_as, field_scope, flatten_review};
use crate::records::digest;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

pub(super) fn init(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE native_clock(counter INTEGER NOT NULL);
    INSERT INTO native_clock SELECT 0 WHERE NOT EXISTS(SELECT 1 FROM native_clock);
    CREATE TABLE native_receipts(key TEXT PRIMARY KEY,signature TEXT NOT NULL,result TEXT NOT NULL);")?;
    Ok(())
}
pub(super) fn revision(db: &Connection) -> Result<i64> {
    Ok(db.query_row(
        "UPDATE native_clock SET counter=counter+1 RETURNING counter",
        [],
        |r| r.get(0),
    )?)
}
fn signature(tool: &str, a: &Value, omit: &str) -> String {
    let mut args = a.clone();
    if let Some(o) = args.as_object_mut() {
        o.remove(omit);
    }
    digest(Value::Array(vec![tool.into(), args]).to_string().as_bytes())
}
const MAX_REQUEST_KEY_BYTES: usize = 512;

pub(super) fn check_request_key(key: Option<&str>) -> Result<Option<&str>> {
    ensure!(
        key.is_none_or(|k| !k.is_empty() && k.len() <= MAX_REQUEST_KEY_BYTES),
        "invalid_argument: request key length"
    );
    Ok(key)
}

pub(super) fn receipt(
    db: &Connection,
    project: &str,
    tool: &str,
    a: &Value,
    run: impl FnOnce() -> Result<Value>,
) -> Result<Value> {
    let Some(key) = check_request_key(a["request_key"].as_str())? else {
        return run();
    };
    let sig = signature(tool, a, "request_key");
    if let Some((old, result)) = db
        .query_row(
            "SELECT signature,result FROM native_receipts WHERE key=?",
            [key],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?
    {
        ensure!(
            old == sig,
            "conflict: request key reused with different arguments"
        );
        let mut result: Value = serde_json::from_str(&result)?;
        if let Some(event) = result["log_receipt"].as_i64() {
            let mut reply = log_reply(db, project, event, Some(&result))?;
            if let Some(id) = result.get("task_id") {
                reply["task_id"] = id.clone();
            }
            return Ok(reply);
        }
        if matches!(tool, "flow_start_pass" | "flow_pass_advance") {
            rebind_flow_reply(db, project, &mut result)?;
        }
        return Ok(result);
    }
    let result = run()?;
    let saved = if tool == "task_log" {
        json!({"log_receipt":result["log_receipt"],"event_id":result["event_id"],
            "task_id":result["task_id"],"revision":result["revision"],"project":project})
        .to_string()
    } else {
        result.to_string()
    };
    db.execute(
        "INSERT INTO native_receipts(key,signature,result) VALUES(?,?,?)",
        params![key, sig, saved],
    )?;
    Ok(result)
}

fn rebind_flow_reply(db: &Connection, project: &str, result: &mut Value) -> Result<()> {
    let flow = &mut result["flow"];
    let original = flow["project"]
        .as_str()
        .context("missing flow receipt project")?;
    if original == project {
        return Ok(());
    }
    if flow["continuations"].is_array() {
        let task = flow["task_id"]
            .as_str()
            .context("missing flow receipt task")?;
        let owner: Option<i64> = db
            .query_row(
                "SELECT owner FROM task_ids WHERE public_id=?",
                [task],
                |row| row.get(0),
            )
            .optional()?;
        let original = original.to_owned();
        if let Some(owner) = owner {
            for cursor in flow["continuations"].as_array_mut().unwrap() {
                // Preserve the saved content pin; rebind only for the original owner.
                if cursor["scope"] == field_scope(&original, owner, cursor) {
                    cursor["scope"] = field_scope(project, owner, cursor).into();
                }
            }
        }
    }
    flow["project"] = project.into();
    result["receipt"]["project"] = project.into();
    Ok(())
}

pub(in crate::ledger) fn log_reply(
    db: &Connection,
    project: &str,
    event: i64,
    receipt: Option<&Value>,
) -> Result<Value> {
    if let Some(saved) = receipt {
        let matches: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM work_events e JOIN task_ids t ON t.owner=e.owner
             WHERE e.id=? AND t.public_id=? AND json_extract(e.event,'$.type')='log'
               AND json_extract(e.event,'$.timeline_id')=? AND json_extract(e.event,'$.revision')=?)",
            params![event, saved["task_id"].as_str(), saved["event_id"].as_str(), saved["revision"].as_i64()],
            |r| r.get(0),
        )?;
        ensure!(
            matches,
            "conflict: original task log is no longer available"
        );
    }
    let (owner, raw): (i64, String) = db.query_row(
        "SELECT owner,event FROM task_event_content WHERE id=?",
        [event],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let mut data: Value = serde_json::from_str(&raw)?;
    flatten_review(&mut data);
    let event_id = data
        .as_object_mut()
        .context("invalid log event")?
        .remove("timeline_id")
        .context("missing log identity")?;
    let revision = data["revision"].as_i64().context("missing log revision")?;
    let content = bounded_as(project, owner, data, "event", event)?;
    let mut reply = json!({"event_id":event_id,"log_receipt":event,"revision":revision});
    reply["event"] = content;
    Ok(reply)
}
