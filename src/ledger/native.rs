mod cleanup;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(super) use super::paging::PAGE_BYTES;
use super::{Ledger, artifacts, receipts::receipt, work};
use crate::operations::{Effect, Handler, Operation};
use anyhow::{Result, bail};
use rusqlite::Connection;
use serde_json::{Value, json};

impl Ledger {
    #[cfg(test)]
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

        let mut result = if matches!(op.name, "task_delete" | "artifact_delete") {
            cleanup::delete(self, project, op.name, args)?
        } else if op.handler == Handler::Flows {
            self.project_flows(project, args)?
        } else if op.handler == Handler::ArtifactTransfer {
            let base = self.transfer_base(project)?;
            artifacts::transfer(self, &base, project, op.name, args)?
        } else {
            let dispatch = |db: &Connection| -> Result<Value> {
                let mut out = match op.handler {
                    Handler::Work if op.name == "task_update_bulk" => {
                        json!({"updated":work::batch::update(db, project, args)?})
                    }
                    Handler::Artifact if op.name == "artifact_update" => {
                        json!({"updated":artifacts::cleanup::rename(db, project, args)?})
                    }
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
                Effect::Read => self.read_native(project, dispatch)?,
                Effect::Staging => self.stage_native(project, |db| {
                    receipt(db, project, op.name, args, || dispatch(db))
                })?,
                Effect::Mutation | Effect::Transfer => self.write_native(project, |db| {
                    receipt(db, project, op.name, args, || dispatch(db))
                })?,
                Effect::Registration => {
                    bail!("invalid_argument: registration requires a registry transaction")
                }
            }
        };
        if matches!(op.name, "artifact_link" | "artifact_remove") && args["if_revision"].is_i64() {
            self.retire_replaced_uploads(
                project,
                result["name"].as_str().expect("published artifact name"),
            );
        }
        if let Some(o) = result.as_object_mut() {
            if matches!(
                op.handler,
                Handler::Tasks | Handler::Decisions | Handler::Flows
            ) {
                o.insert("unavailable".into(), json!([]));
            }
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
