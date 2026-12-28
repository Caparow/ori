use super::*;
use crate::ledger::database;
use crate::records::digest;
use crate::vocabulary::Author;
use anyhow::{Context, ensure};

#[cfg(test)]
mod tests;

fn snapshot(
    db: &Connection,
    project: &str,
    tool: &str,
    args: &Value,
    recursive: bool,
) -> Result<String> {
    let token: String = db.query_row("SELECT token FROM project_state", [], |r| r.get(0))?;
    let stamp = database::commit_stamp(db)?;
    let keep_current = args["keep_current"] == true;
    Ok(digest(&serde_json::to_vec(&(
        project,
        token,
        stamp,
        tool,
        &args["items"],
        recursive,
        keep_current,
    ))?))
}

pub(super) fn delete(ledger: &Ledger, project: &str, tool: &str, args: &Value) -> Result<Value> {
    let dry_run = match args.get("dry_run") {
        None => false,
        Some(value) => value
            .as_bool()
            .context("invalid_argument: expected a boolean dry_run")?,
    };
    ensure!(
        !dry_run || (args.get("request_key").is_none() && args.get("snapshot").is_none()),
        "invalid_argument: omit request_key and snapshot for a dry run"
    );
    let run = |db: &Connection| -> Result<Value> {
        Author::read(&args["author"])?;
        let recursive = args["recursive"] == true;
        let mut result = json!({"dry_run":dry_run});
        if dry_run {
            result["snapshot"] = snapshot(db, project, tool, args, recursive)?.into();
        } else if let Some(expected) = args.get("snapshot") {
            ensure!(
                expected == &snapshot(db, project, tool, args, recursive)?,
                "conflict: deletion snapshot changed. Preview the selection again."
            );
        }
        let (tasks, (files, versions)) = if tool == "task_delete" {
            let tasks = work::batch::select_deletion(db, args, recursive)?;
            let counts = artifacts::cleanup::branch(db, !dry_run)?;
            if !dry_run {
                work::transfer::remove(db, project)?;
            }
            db.execute_batch("DROP TABLE temp.moving_nodes")?;
            (tasks, counts)
        } else {
            (0, artifacts::cleanup::files(db, args, !dry_run)?)
        };
        result["tasks"] = tasks.into();
        result["artifacts"] = files.into();
        result["versions"] = versions.into();
        Ok(result)
    };
    let mut result = if dry_run {
        ledger.read_native(project, run)?
    } else {
        ledger.write_native(project, |db| receipt(db, project, tool, args, || run(db)))?
    };
    result["cleanup_pending"] = (!dry_run && ledger.drain_artifacts(project)).into();
    Ok(result)
}
