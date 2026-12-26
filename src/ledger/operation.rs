use super::Ledger;
use crate::search::SearchEngine;
use crate::{
    operations::{Effect, Handler, Operation},
    records::digest,
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};

pub(super) const MAX_CURSOR_BYTES: usize = 128 * 1024;

pub(super) fn token(value: impl Serialize) -> String {
    crate::records::opaque_encode(&value).expect("serialize ledger continuation")
}
fn decode<T: DeserializeOwned>(s: &str) -> Result<T> {
    ensure!(
        s.len() <= MAX_CURSOR_BYTES,
        "cursor_invalid: continuation exceeds maximum length"
    );
    crate::records::opaque_decode(s).context("cursor_invalid: invalid continuation")
}
fn page_output(result: &mut Value, op: &Operation) {
    if let Some(c) = result.get_mut("next_cursor").filter(|c| !c.is_null()) {
        *c = json!(token((op.name, c.take())));
    }
}
pub(super) fn task_fields(item: &mut Value) {
    if !item["id"].is_string() || !item["status"].is_string() || !item["type"].is_string() {
        return;
    }
    super::work::flatten_review(item);
    let fields = item.as_object_mut().unwrap();
    if let Some(Value::Object(finding)) = fields.remove("finding") {
        for (field, value) in finding {
            let name = match field.as_str() {
                "status" => "finding_status",
                "kind" => "finding_kind",
                other => other,
            };
            fields.insert(name.into(), value);
        }
    }
}
fn continuations(item: &mut Value) {
    if let Some(parts) = item.get_mut("continuations").and_then(Value::as_array_mut) {
        for p in parts {
            let cursor = token(("field", &*p));
            *p = json!({"field":p["field"],"encoding":p["encoding"],"offset":p["offset"],"total":p["total"],"cursor":cursor});
        }
    }
}
impl Ledger {
    pub(crate) fn execute_operation(
        &self,
        op: &'static Operation,
        mut args: Map<String, Value>,
        search: &dyn SearchEngine,
    ) -> Result<Value> {
        if op.handler == Handler::Unregister {
            let project = self.unregister(
                args["project"]
                    .as_str()
                    .context("invalid_argument: missing project")?,
            )?;
            return Ok(json!({"project":project,"removed":true}));
        }
        if let Some(Value::String(path)) = args.get_mut("project") {
            *path = self.resolve_project(path)?;
        }
        if let Some(Value::String(path)) = args.get_mut("to_project") {
            *path = Self::canonical_registered(path, &self.projects()?)?;
        }
        let project = args
            .get("project")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if op.handler == Handler::TaskRead {
            return self.read_task(project.as_deref().unwrap(), args);
        }
        if let Some(c) = args.get_mut("cursor") {
            let (name, value): (String, Value) =
                decode(c.as_str().context("cursor_invalid: expected cursor")?)?;
            ensure!(
                name == op.name,
                "cursor_stale: continuation belongs to another operation"
            );
            *c = value;
        }
        let projected = op.handler == Handler::Tasks
            && args.get("exclude_decisions") == Some(&Value::Bool(true));
        let mut result = match op.handler {
            Handler::Register | Handler::TaskRead => unreachable!(),
            Handler::Projects => json!({"projects":self.projects()?}),
            Handler::Status => {
                let path = project.as_deref();
                self.status_overview(
                    path,
                    args.get("limit").and_then(Value::as_u64),
                    args.remove("cursor")
                        .map(serde_json::from_value)
                        .transpose()?,
                    args.get("priorities")
                        .and_then(Value::as_bool)
                        .unwrap_or(true),
                )?
            }
            Handler::TaskTags => self.task_tags(&Value::Object(args))?,
            Handler::Recap => self.recap(args)?,
            Handler::Timeline => self.timeline(args)?,
            Handler::Search => {
                serde_json::to_value(search.query(serde_json::from_value(Value::Object(args))?)?)?
            }
            Handler::SearchRead => {
                serde_json::to_value(search.read(serde_json::from_value(Value::Object(args))?)?)?
            }
            _ if project.is_none() => self.workspace_page(op, args)?,
            _ => {
                args.remove("project");
                args.remove("all");
                self.scoped_operation(project.as_deref().unwrap(), op, &Value::Object(args))?
            }
        };
        task_fields(&mut result);
        for key in ["items", "events"] {
            if let Some(items) = result.get_mut(key).and_then(Value::as_array_mut) {
                for item in items {
                    task_fields(item);
                    continuations(item);
                }
            }
        }
        if let Some(event) = result.get_mut("event") {
            continuations(event);
        }
        continuations(&mut result);
        page_output(&mut result, op);
        if projected && let Some(cursor) = result["next_cursor"].as_str() {
            ensure!(
                cursor.len() <= MAX_CURSOR_BYTES,
                "cursor_invalid: generated continuation exceeded the length limit"
            );
        }
        if matches!(op.effect, Effect::Transfer | Effect::Mutation)
            && result.get("id").is_some_and(Value::is_string)
        {
            result.as_object_mut().unwrap().retain(|k, _| {
                matches!(
                    k.as_str(),
                    "id" | "project"
                        | "type"
                        | "title"
                        | "status"
                        | "revision"
                        | "parent"
                        | "archived"
                        | "mapping"
                        | "resolution"
                        | "answer"
                        | "chosen_option"
                        | "answerer"
                        | "disposition"
                )
            });
        }
        Ok(result)
    }
    fn read_task(&self, project: &str, mut args: Map<String, Value>) -> Result<Value> {
        let (source, mut cursor): (String, Value) = decode(args["cursor"].as_str().unwrap())?;
        let offset = args
            .get("offset")
            .and_then(Value::as_u64)
            .or_else(|| cursor["offset"].as_u64())
            .unwrap_or(0);
        let limit = args.get("limit").and_then(Value::as_u64);
        if source == "timeline_detail" {
            return self.timeline_detail(
                project,
                args.get("task").and_then(Value::as_str),
                cursor,
                offset,
                limit,
            );
        }
        args.get("task")
            .and_then(Value::as_str)
            .context("invalid_argument: task required for this continuation")?;
        match source.as_str() {
            "field" => {
                cursor["offset"] = offset.into();
                if let Some(limit) = limit {
                    cursor["limit"] = limit.into();
                }
                args.remove("project");
                args.insert("cursor".into(), cursor);
                let mut page = self.scoped_operation(
                    project,
                    crate::operations::lookup("task_read")?,
                    &Value::Object(args),
                )?;
                if let Some(c) = page.get_mut("next_cursor").filter(|c| !c.is_null()) {
                    *c = json!(token(("field", c.take())));
                }
                Ok(page)
            }
            _ => bail!("cursor_invalid: expected a task field or timeline detail continuation"),
        }
    }
    pub(super) fn task_tags(&self, args: &Value) -> Result<Value> {
        use super::work::tags;
        tags::validate_scope(args)?;
        let mut unavailable = Vec::new();
        let counts = if let Some(project) = args["project"].as_str() {
            self.read_native(project, |db| tags::counts(db, args))?
        } else {
            ensure!(
                args["all"] == true,
                "invalid_argument: specify project or all"
            );
            let mut totals = std::collections::BTreeMap::<String, i64>::new();
            for project in self.projects()? {
                match self.read_native(&project, |db| tags::counts(db, args)) {
                    Ok(rows) => {
                        for (tag, count) in rows {
                            *totals.entry(tag).or_default() += count;
                        }
                    }
                    Err(error) => {
                        let error = crate::error::OriError::project_read(error);
                        unavailable.push(json!({"project":project,"error":error}));
                    }
                }
            }
            let mut rows: Vec<_> = totals.into_iter().collect();
            rows.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
            rows
        };
        let items: Vec<_> = counts
            .into_iter()
            .map(|(tag, count)| json!({"tag":tag,"count":count}))
            .collect();
        Ok(json!({"items":items,"unavailable":unavailable}))
    }
    fn workspace_page(&self, op: &Operation, mut args: Map<String, Value>) -> Result<Value> {
        let projects = self.projects()?;
        let cursor = args.remove("cursor");
        args.remove("all");
        let limit = args.remove("limit").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
        if op.handler == Handler::Tasks
            && args.get("exclude_decisions") == Some(&Value::Bool(false))
        {
            args.remove("exclude_decisions");
        }
        if op.handler == Handler::Tasks
            && let Some(tag) = args.get_mut("tag")
        {
            let values: Vec<String> = serde_json::from_value(tag.take())
                .context("invalid_argument: expected tag to be a list of strings")?;
            ensure!(
                !values.is_empty(),
                "invalid_argument: tag must not be empty"
            );
            *tag = super::normalize(&values, false)?.into();
        }
        let scope = digest(&json!([op.name, projects, args]).to_string());
        // Validated here so an invalid request fails instead of marking every project unavailable.
        if op.handler == Handler::Tasks {
            super::work::tree_context(&args)?;
        }
        if op.handler == Handler::Tasks
            && args.get("root") == Some(&Value::Bool(true))
            && args.keys().all(|k| {
                matches!(
                    k.as_str(),
                    "root"
                        | "view"
                        | "status"
                        | "text"
                        | "flow_state"
                        | "tag"
                        | "type"
                        | "exclude_decisions"
                )
            })
        {
            let cursor = cursor
                .as_ref()
                .map(|value| value.as_str().context("cursor_stale: root filter changed"))
                .transpose()?;
            return self.root_tasks(&projects, &args, limit, &scope, cursor);
        }
        let (mut index, mut inner) = (0, Value::Null);
        if let Some(c) = cursor {
            ensure!(
                c["scope"] == scope,
                "cursor_stale: registry or workspace filters changed"
            );
            index = c["project"]
                .as_u64()
                .context("cursor_invalid: missing project position")? as usize;
            inner = c["page"].clone();
        }
        let mut items = Vec::new();
        let mut unavailable = Vec::new();
        let end = (index + 12).min(projects.len());
        while index < end && items.len() < limit {
            let project = &projects[index];
            args.insert("limit".into(), json!(limit - items.len()));
            if !inner.is_null() {
                args.insert("cursor".into(), inner.take());
            }
            let input = Value::Object(args.clone());
            args.remove("cursor");
            match self.scoped_operation(project, op, &input) {
                Ok(mut page) => {
                    let rows = page["items"]
                        .as_array_mut()
                        .context("invalid project page")?;
                    for row in rows.iter_mut() {
                        row["project"] = json!(project);
                    }
                    items.append(rows);
                    inner = page["next_cursor"].take();
                    if !inner.is_null() {
                        break;
                    }
                }
                Err(error) => {
                    let error = crate::error::OriError::project_read(error);
                    if matches!(
                        error.code,
                        crate::error::ErrorCode::CursorInvalid
                            | crate::error::ErrorCode::CursorStale
                    ) {
                        return Err(error.into());
                    }
                    unavailable.push(json!({"project":project,"error":error}));
                }
            }
            index += 1;
        }
        let next =
            (index < projects.len()).then(|| json!({"scope":scope,"project":index,"page":inner}));
        let mut page = json!({"items":[],"unavailable":[],"next_cursor":null});
        page["items"] = Value::Array(items);
        page["unavailable"] = Value::Array(unavailable);
        page["next_cursor"] = next.unwrap_or(Value::Null);
        Ok(page)
    }
}

#[test]
fn operation_cursor_errors() {
    use crate::error::{ErrorCode, OriError};
    for (token, message) in [
        ("!", "invalid continuation"),
        ("ew", "invalid continuation"),
        (&"A".repeat(131073), "continuation exceeds maximum length"),
    ] {
        let e = OriError::classify(decode::<Value>(token).unwrap_err());
        assert_eq!(e.code, ErrorCode::CursorInvalid);
        assert_eq!(e.message, message);
    }
}
