use super::{
    Ledger,
    continuations::task_fields,
    paging::{MAX_CURSOR_BYTES, PAGE_BYTES, PageBudget, WorkspaceReads, WorkspaceWords, token},
};
use crate::search::SearchEngine;
use crate::{
    operations::{Handler, Operation},
    records::digest,
};
use anyhow::{Context, Result, bail, ensure};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

fn decode<T: DeserializeOwned>(s: &str) -> Result<T> {
    ensure!(
        s.len() <= MAX_CURSOR_BYTES,
        "cursor_invalid: continuation exceeds maximum length"
    );
    crate::records::opaque_decode(s).context("cursor_invalid: invalid continuation")
}
fn continuation(value: impl serde::Serialize) -> Result<String> {
    let encoded = token(value);
    ensure!(
        encoded.len() <= MAX_CURSOR_BYTES,
        crate::error::Refusal::CONTINUATION_TOO_LONG
    );
    Ok(encoded)
}

fn page_output(result: &mut Value, scope: &str) -> Result<()> {
    if let Some(c) = result.get_mut("next_cursor").filter(|c| !c.is_null()) {
        *c = continuation((scope, c.take()))?.into();
    }
    Ok(())
}
fn continuations(item: &mut Value) -> Result<()> {
    if let Some(parts) = item.get_mut("continuations").and_then(Value::as_array_mut) {
        for p in parts {
            let cursor = continuation(("field", &*p))?;
            *p = json!({"field":p["field"],"encoding":p["encoding"],"offset":p["offset"],"total":p["total"],"cursor":cursor});
        }
    }
    Ok(())
}
impl Ledger {
    pub(crate) fn execute_operation(
        &self,
        op: &'static Operation,
        mut args: Map<String, Value>,
        search: &dyn SearchEngine,
    ) -> Result<Value> {
        if op.handler == Handler::Resolve {
            return self.resolve_directory(
                args["directory"]
                    .as_str()
                    .context("invalid_argument: missing directory")?,
            );
        }
        if op.handler == Handler::Register {
            let root = args
                .get("project")
                .and_then(Value::as_str)
                .context("invalid_argument: missing project")?;
            let key = args
                .get("key")
                .map(|key| {
                    key.as_str()
                        .context("invalid_argument: expected a project key")
                })
                .transpose()?;
            let project = self.register_project(root, key)?;
            return self.registration_details(&project);
        }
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
            return self.read_task(project.as_deref().unwrap(), op, args);
        }
        let (cursor_scope, stale): (&str, &str) = match op.handler {
            Handler::Status | Handler::Tasks => {
                let scope = if project.is_some() { "project" } else { "all" };
                (
                    &format!("{}:{scope}", op.name),
                    "cursor_stale: operation or project scope changed",
                )
            }
            _ => (
                op.name,
                "cursor_stale: continuation belongs to another operation",
            ),
        };
        if let Some(c) = args.get_mut("cursor") {
            let (scope, value): (String, Value) =
                decode(c.as_str().context("cursor_invalid: expected cursor")?)?;
            ensure!(scope == cursor_scope, "{stale}");
            ensure!(!value.is_null(), "cursor_invalid: missing continuation");
            if op.handler == Handler::Search {
                ensure!(value.is_string(), "cursor_invalid: expected search cursor");
            }
            *c = value;
        }
        if op.handler == Handler::Tasks
            && let Some(words) = args.get_mut("words")
        {
            let folded =
                crate::records::fold(words.as_str().context("invalid_argument: expected words")?);
            let parts: Vec<_> = folded.split_whitespace().collect();
            ensure!(
                !parts.is_empty(),
                "invalid_argument: words must not be blank"
            );
            *words = json!(parts);
        }
        // Omitted and false select the same list, so they share its cursors.
        if args.get("interleave") == Some(&Value::Bool(false)) {
            args.remove("interleave");
        }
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
                        .transpose()
                        .context("cursor_invalid: expected status cursor")?,
                    args.get("priorities")
                        .and_then(Value::as_bool)
                        .unwrap_or(true),
                )?
            }
            Handler::TaskProjects => self.task_projects(
                project,
                args["task"]
                    .as_str()
                    .context("invalid_argument: expected task")?,
            )?,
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
                    continuations(item)?;
                }
            }
        }
        if let Some(event) = result.get_mut("event") {
            continuations(event)?;
        }
        continuations(&mut result)?;
        page_output(&mut result, cursor_scope)?;
        Ok(result)
    }
    fn resolve_directory(&self, directory: &str) -> Result<Value> {
        let directory = Self::canonical_project(directory)?;
        let path = std::path::Path::new(&directory);
        let access = |error: std::io::Error| {
            crate::error::OriError::project_storage(
                error.into(),
                &directory,
                crate::storage_error::Access::Read,
            )
        };
        ensure!(
            path.metadata().map_err(access)?.is_dir(),
            "invalid_argument: expected a directory"
        );
        Ok(
            match super::containing_project(path, &self.projects()?).map_err(access)? {
                super::Containing::Registered(root) => json!({"root":root,"registered":true}),
                super::Containing::UnregisteredRoot(root) => {
                    json!({"root":root,"registered":false})
                }
                super::Containing::Outside => json!({"root":null,"registered":false}),
            },
        )
    }
    fn task_projects(&self, project: Option<String>, task: &str) -> Result<Value> {
        let contains = |db: &rusqlite::Connection| super::work::tasks::contains(db, task);
        if let Some(path) = project {
            let projects = self
                .read_native(&path, contains)?
                .then_some(path)
                .into_iter()
                .collect::<Vec<_>>();
            return Ok(json!({"projects":projects,"unavailable":[]}));
        }
        WorkspaceReads::run(self, None, |reads, paths| {
            let mut projects = Vec::new();
            for path in paths {
                if reads.read(path, |r| r.read(|db, _| contains(db)))? == Some(true) {
                    projects.push(path);
                }
            }
            Ok(json!({"projects":projects,"unavailable":reads.unavailable}))
        })
    }
    fn read_task(
        &self,
        project: &str,
        op: &Operation,
        mut args: Map<String, Value>,
    ) -> Result<Value> {
        let (source, cursor): (String, Value) = decode(args["cursor"].as_str().unwrap())?;
        if source == "timeline_detail" {
            let offset = args
                .get("offset")
                .and_then(Value::as_u64)
                .or_else(|| cursor["offset"].as_u64())
                .unwrap_or(0);
            let limit = args.get("limit").and_then(Value::as_u64);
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
                args.remove("project");
                args.insert("cursor".into(), cursor);
                let mut page = self.scoped_operation(project, op, &Value::Object(args))?;
                page_output(&mut page, "field")?;
                Ok(page)
            }
            _ => bail!("cursor_invalid: expected a task field or timeline detail continuation"),
        }
    }
    pub(super) fn task_tags(&self, args: &Value) -> Result<Value> {
        use super::work::tags;
        crate::vocabulary::tag_scope(
            args.as_object()
                .context("invalid_argument: expected object")?,
        )?;
        let (counts, unavailable) = if let Some(project) = args["project"].as_str() {
            (
                self.read_native(project, |db| tags::counts(db, args))?,
                Vec::new(),
            )
        } else {
            ensure!(
                args["all"] == true,
                "invalid_argument: specify project or all"
            );
            WorkspaceReads::run(self, None, |reads, projects| {
                let mut totals = std::collections::BTreeMap::<String, i64>::new();
                for project in projects {
                    if let Some(rows) =
                        reads.read(project, |r| r.read(|db, _| tags::counts(db, args)))?
                    {
                        for (tag, count) in rows {
                            *totals.entry(tag).or_default() += count;
                        }
                    }
                }
                let mut rows: Vec<_> = totals.into_iter().collect();
                rows.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
                Ok((rows, std::mem::take(&mut reads.unavailable)))
            })?
        };
        let items: Vec<_> = counts
            .into_iter()
            .map(|(tag, count)| json!({"tag":tag,"count":count}))
            .collect();
        Ok(json!({"items":items,"unavailable":unavailable}))
    }
    fn workspace_page(&self, op: &Operation, mut args: Map<String, Value>) -> Result<Value> {
        let cursor = args.remove("cursor");
        args.remove("all");
        let limit = args.remove("limit").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
        if op.handler == Handler::Tasks {
            super::work::tasks::normalize_filters(&mut args)?;
        }
        let order = args.remove("project_order");
        WorkspaceReads::run(self, None, |reads, projects| {
            let explicit = order.is_some();
            let mut ordered = Vec::new();
            if let Some(order) = order.clone() {
                let prefix: Vec<String> = serde_json::from_value(order)
                    .context("invalid_argument: expected project_order paths")?;
                let mut remaining = projects.iter().collect::<std::collections::HashSet<_>>();
                for path in &prefix {
                    if !remaining.remove(path) {
                        ensure!(
                            cursor.is_none() || projects.contains(path),
                            "cursor_stale: registry or order changed"
                        );
                        bail!(
                            "invalid_argument: unknown or duplicate project in project_order: {path}"
                        );
                    }
                }
                ordered = prefix;
                ordered.extend(projects.iter().filter(|p| remaining.contains(p)).cloned());
            }
            let scope = digest(&json!([op.name, projects, explicit, ordered, args]).to_string());
            if explicit {
                *projects = ordered;
            }
            if op.handler == Handler::Tasks
                && !explicit
                && args.get("root") == Some(&Value::Bool(true))
                && args
                    .get("attention")
                    .is_none_or(|v| v == "in_progress_roots")
                && args.keys().all(|k| {
                    matches!(
                        k.as_str(),
                        "root"
                            | "words"
                            | "attention"
                            | "view"
                            | "status"
                            | "text"
                            | "flow_state"
                            | "tag"
                            | "type"
                            | "exclude_decisions"
                            | "include_status_history"
                    )
                })
            {
                let cursor = cursor
                    .as_ref()
                    .map(|value| value.as_str().context("cursor_stale: root filter changed"))
                    .transpose()?;
                return self.root_tasks(reads, projects, &args, limit, &scope, cursor);
            }
            let interleaved = op.handler == Handler::Decisions
                && args.get("interleave") == Some(&Value::Bool(true));
            if op.handler == Handler::Flows || interleaved {
                let cursor = cursor
                    .as_ref()
                    .map(|value| value.as_str().context("cursor_stale: filters changed"))
                    .transpose()?;
                return if interleaved {
                    self.workspace_decisions(reads, projects, &args, limit, &scope, cursor)
                } else {
                    self.workspace_flows(reads, projects, &args, limit, &scope, cursor)
                };
            }
            ensure!(
                matches!(op.handler, Handler::Tasks | Handler::Decisions),
                "invalid_argument: operation requires a project"
            );
            let words = WorkspaceWords::new(projects, &args)?;
            let (mut index, mut inner) = (0, Value::Null);
            if let Some(c) = &cursor {
                ensure!(
                    c["scope"] == scope,
                    "cursor_stale: registry or workspace filters changed"
                );
                index = c["project"]
                    .as_u64()
                    .context("cursor_invalid: missing project position")?
                    as usize;
                ensure!(
                    index < projects.len(),
                    "cursor_invalid: invalid project position"
                );
                inner = c["page"].clone();
            }
            let continuation = cursor.as_ref().map(|_| index);
            let read = |db: &rusqlite::Connection, project: &str, count: usize, cursor: &Value| {
                let mut query = args.clone();
                if let Some(remaining) = words.remaining(project) {
                    query.insert("words".into(), json!(remaining));
                }
                query.insert("limit".into(), json!(count));
                if !cursor.is_null() {
                    query.insert("cursor".into(), cursor.clone());
                }
                let query = Value::Object(query);
                let mut page = if op.handler == Handler::Tasks {
                    super::work::tasks::list(db, project, &query)?
                } else {
                    super::work::call(db, project, op.name, &query)?
                };
                let next = page["next_cursor"].take();
                let Some(Value::Array(rows)) = page.get_mut("items").map(Value::take) else {
                    bail!("invalid project page");
                };
                Ok((rows, next))
            };
            for project in &projects[..index] {
                reads.version_only(project);
            }
            let mut items = Vec::new();
            let mut budget = PageBudget::new(limit, PAGE_BYTES);
            while index < projects.len() {
                let project = &projects[index];
                // A full page reads on for one row, so its cursor always leads to another row.
                let count = (limit - items.len()).max(1);
                let cursor = inner.take();
                let result = reads.read(project, |reader| {
                    let mut read_page =
                        |count| reader.read(|db, _| read(db, project, count, &cursor));
                    let (rows, next) = read_page(count)?;
                    workspace_prefix(rows, next, items.len(), &mut budget, read_page)
                })?;
                match result {
                    Some(None) => break,
                    Some(Some((mut rows, next))) => {
                        items.append(&mut rows);
                        inner = next;
                        if !inner.is_null() {
                            break;
                        }
                    }
                    None => {}
                }
                index += 1;
            }
            for project in &projects[reads.versions.len()..] {
                reads.version_only(project);
            }
            let snapshot = |index: usize, page: &Value| -> Result<_> {
                Ok(digest(&serde_json::to_vec(&(
                    &reads.versions,
                    index,
                    page,
                ))?))
            };
            if let (Some(c), Some(start)) = (&cursor, continuation) {
                ensure!(
                    c["snapshot"] == snapshot(start, &c["page"])?,
                    "cursor_stale: project changed"
                );
            }
            let mut page = json!({"items":[],"unavailable":[],"next_cursor":null});
            page["items"] = Value::Array(items);
            page["unavailable"] = Value::Array(std::mem::take(&mut reads.unavailable));
            if index < projects.len() {
                page["next_project"] = json!(projects[index]);
                page["next_cursor"] = json!({"scope":scope,"project":index,"page":inner,"snapshot":snapshot(index,&inner)?});
            }
            Ok(page)
        })
    }
}

fn workspace_prefix(
    mut rows: Vec<Value>,
    mut next: Value,
    used: usize,
    budget: &mut PageBudget,
    mut reread: impl FnMut(usize) -> Result<(Vec<Value>, Value)>,
) -> Result<Option<(Vec<Value>, Value)>> {
    loop {
        let mut staged = *budget;
        let fitting = staged.prefix(used, rows.iter())?;
        if fitting == rows.len() {
            *budget = staged;
            return Ok(Some((rows, next)));
        }
        if fitting == 0 {
            return Ok(None);
        }
        // Each reread lowers the row limit. Charge only the rows returned with their cursor.
        (rows, next) = reread(fitting)?;
    }
}

#[test]
fn workspace_reread_rechecks_the_byte_limit() -> Result<()> {
    let mut budget = PageBudget::new(3, PAGE_BYTES);
    let first = json!({"title":"B"});
    let remaining = serde_json::to_vec(&first)?.len();
    let used_bytes = PAGE_BYTES - remaining;
    assert!(budget.admit(0, used_bytes));
    let mut reads = 0;
    let page = workspace_prefix(
        vec![first, json!({"title":"second"})],
        Value::Null,
        1,
        &mut budget,
        |limit| {
            reads += 1;
            assert_eq!(limit, 1);
            Ok((vec![json!({"title":"BB"})], json!("next")))
        },
    )?;
    assert_eq!(reads, 1);
    assert!(page.is_none());
    if let Some((rows, _)) = page {
        let bytes = used_bytes + serde_json::to_vec(&rows[0])?.len();
        assert!(bytes <= PAGE_BYTES, "{bytes} bytes");
    }
    assert!(budget.admit(1, remaining));
    Ok(())
}

#[test]
fn failed_workspace_reread_leaves_room_for_the_next_project() {
    let mut budget = PageBudget::new(3, PAGE_BYTES);
    assert!(budget.admit(0, PAGE_BYTES - 2));
    let result = workspace_prefix(
        vec![json!(10), json!(20)],
        Value::Null,
        1,
        &mut budget,
        |limit| {
            assert_eq!(limit, 1);
            bail!("project became unreadable")
        },
    );
    assert!(result.is_err());
    assert!(budget.admit(1, 2));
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
