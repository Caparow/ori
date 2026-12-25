#[cfg(test)]
mod tests;
use super::{Ledger, artifacts, database, work};
use crate::operations::{Effect, Handler, LIST_LIMIT_MAX, Operation};
use crate::records::digest;
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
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
        let result: Value = serde_json::from_str(&result)?;
        if let Some(event) = result["log_receipt"].as_i64() {
            let project = result["project"]
                .as_str()
                .context("invalid log receipt project")?;
            let mut reply = work::log_reply(db, project, event, Some(&result))?;
            reply["project"] = project.into();
            if let Some(id) = result.get("task_id") {
                reply["task_id"] = id.clone();
            }
            return Ok(reply);
        }
        return Ok(result);
    }
    let result = run()?;
    let saved = if tool == "task_log" {
        json!({"log_receipt":result["log_receipt"],"event_id":result["event_id"],
            "task_id":result["task_id"],"revision":result["revision"],"project":result["project"]})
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
    let mut kept = items.len().min(limit as usize);
    if let Some(stop) = byte_stop {
        let mut bytes = 0;
        for (index, item) in items.iter().take(kept).enumerate() {
            bytes += serde_json::to_vec(item)?.len();
            if index > 0 && bytes > stop {
                kept = index;
                break;
            }
        }
    }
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
pub(super) fn chunk(path: Value, offset: u64, size: u64, sha: &str, data: &[u8]) -> Value {
    let mut chunk = json!({"path":path,"offset":offset,"size":size,"next_offset":offset+data.len() as u64,"eof":offset+data.len() as u64==size,"sha256":sha,"bytes_base64":null});
    chunk["bytes_base64"] = Value::String(STANDARD.encode(data));
    chunk
}
impl Ledger {
    pub fn native_call(&self, project: &str, tool: &str, args: &Value) -> Result<Value> {
        let op = crate::operations::lookup(tool)?;
        self.scoped_operation(project, op, args)
    }
    pub(super) fn scoped_operation(
        &self,
        project: &str,
        op: &Operation,
        args: &Value,
    ) -> Result<Value> {
        if op.handler == Handler::Move
            && let Some(dest) = args["to_project"].as_str()
            && dest != project
        {
            return self.move_project(project, dest, args);
        }

        let mut result =
            if op.handler == Handler::ArtifactTransfer {
                let base = self.transfer_base(project)?;
                artifacts::transfer(self, &base, project, op.name, args)?
            } else {
                let dispatch = |db: &Connection| -> Result<Value> {
                    let mut out = match op.handler {
                        Handler::Flows => super::dashboard::flows(db, project, args)?,
                        Handler::Artifact => artifacts::call(
                            db,
                            &super::project_data(std::path::Path::new(project)),
                            project,
                            op.name,
                            args,
                        )?,
                        Handler::Flow
                        | Handler::Work
                        | Handler::Decisions
                        | Handler::Tasks
                        | Handler::Move
                        | Handler::TaskRead => work::call(db, project, op.name, args)?,
                        _ => bail!(
                            "invalid_argument: {} cannot run as a project operation",
                            op.name
                        ),
                    };
                    if matches!(op.handler, Handler::Flow | Handler::Artifact) {
                        work::tasks::owner_result(db, &mut out)?;
                    }
                    Ok(out)
                };
                match op.effect {
                    Effect::Read => self.read_project(project, op.has("cursor"), dispatch)?,
                    Effect::Staging => self
                        .stage_native(project, |db| receipt(db, op.name, args, || dispatch(db)))?,
                    Effect::Mutation | Effect::Transfer => self
                        .write_native(project, |db| receipt(db, op.name, args, || dispatch(db)))?,
                    Effect::Registration => {
                        bail!("invalid_argument: registration requires a registry transaction")
                    }
                }
            };
        if let Some(o) = result.as_object_mut() {
            if op.name == "task_log" {
                o.remove("log_receipt");
            }
            if let (Some(source), Some(location)) = (
                o.get("source").and_then(Value::as_str),
                o.get("location").and_then(Value::as_str),
            ) {
                let path = artifacts::files::absolute(
                    std::path::Path::new(project),
                    location,
                    source == "stored",
                );
                o.insert("path".into(), json!(path));
            }
            o.insert("project".into(), json!(project));
        }
        Ok(result)
    }
}
