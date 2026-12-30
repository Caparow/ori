#[cfg(test)]
use super::{Reply, TaskList};
use crate::client_transfer::OperationClient;
#[cfg(test)]
use crate::tui::model::{NEEDS_SECTIONS, NeedsQuery};
use anyhow::{Context, Result, ensure};
use serde_json::Map;
use serde_json::Value;

// Only the transport adapter sees unchecked operation replies.
pub(in crate::tui) trait Client: OperationClient {
    fn call(
        &self,
        name: &str,
        args: Map<String, Value>,
    ) -> impl Future<Output = Result<Value>> + Send;
}

impl<C: OperationClient> Client for C {
    async fn call(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
        let data = OperationClient::operation(self, name, args).await?;
        validate_operation(name, &data)?;
        Ok(data)
    }
}

pub(super) async fn completed(
    client: &impl Client,
    name: &str,
    owner: &Map<String, Value>,
    fields: &[&str],
) -> Result<Value> {
    let record = OperationClient::operation(client, name, owner.clone()).await?;
    complete_fields(client, owner, record, fields, |data| {
        validate_operation(name, data)
    })
    .await
}

pub(super) async fn history_entry(
    client: &impl Client,
    owner: &Map<String, Value>,
    entry: Value,
) -> Result<Value> {
    if entry["truncated"] == true {
        let mut full = timeline_entry(client, owner, &entry).await?;
        validate_timeline_event(&full)?;
        if let Some(title) = entry.get("task_title") {
            full["task_title"] = title.clone();
        }
        return Ok(full);
    }
    complete_fields(client, owner, entry, &[], validate_history).await
}

pub(super) async fn decision_context(
    client: &impl Client,
    owner: &Map<String, Value>,
    record: Value,
) -> Result<Value> {
    let mut record = complete_fields(client, owner, record, &["/desc"], validate_detail).await?;
    Ok(record["desc"].take())
}

async fn complete_fields(
    client: &impl Client,
    owner: &Map<String, Value>,
    mut record: Value,
    fields: &[&str],
    check: impl FnOnce(&Value) -> Result<()>,
) -> Result<Value> {
    let cursors = match &record["continuations"] {
        Value::Null => Vec::new(),
        Value::Array(cursors) => cursors.clone(),
        _ => anyhow::bail!("Invalid field continuations"),
    };
    for mut cursor in cursors {
        let path = cursor["field"].as_str().context("missing field path")?;
        if !fields.is_empty() && !fields.contains(&path) {
            continue;
        }
        let value = record.pointer_mut(path).context("missing field")?;
        let mut text = value.as_str().unwrap_or("").to_string();
        read_continuation(client, owner, cursor["cursor"].take(), &mut text).await?;
        *value = if cursor["encoding"] == "json" {
            serde_json::from_str(&text)?
        } else {
            Value::String(text)
        };
    }
    check(&record)?;
    Ok(record)
}

async fn read_continuation(
    client: &impl Client,
    owner: &Map<String, Value>,
    mut cursor: Value,
    text: &mut String,
) -> Result<()> {
    ensure!(
        cursor.as_str().is_some_and(|s| !s.is_empty()),
        "missing field cursor"
    );
    let mut args = owner.clone();
    while !cursor.is_null() {
        args.insert("cursor".into(), cursor.clone());
        let part = client.call("task_read", args.clone()).await?;
        text.push_str(part["text"].as_str().expect("field continuation"));
        let next = &part["next_cursor"];
        ensure!(
            next.is_null() || next != &cursor,
            "non-advancing field continuation"
        );
        cursor = next.clone();
    }
    Ok(())
}

pub(super) struct Download<'a, C>(pub(super) &'a C);
impl<C: Client> OperationClient for Download<'_, C> {
    async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
        self.0.call(name, args).await
    }
}

fn dashboard(status: &Value) -> Result<()> {
    ensure!(
        status["counts"]["open_decisions"].is_u64(),
        "Missing or invalid counts.open_decisions in workspace overview"
    );
    ensure!(
        status["counts"]["blocked"].is_u64(),
        "Missing or invalid counts.blocked in workspace overview"
    );
    ensure!(
        status["counts"]["attention"].is_u64(),
        "Missing or invalid counts.attention in workspace overview"
    );
    for row in status["projects"]
        .as_array()
        .context("Missing workspace projects")?
    {
        validate_project(row)?;
        if row["error"].is_null() {
            for field in [
                "open_tasks",
                "open_decisions",
                "answered_decisions",
                "all_decisions",
                "blocked",
                "attention",
            ] {
                ensure!(
                    row[field].is_u64(),
                    "Missing or invalid {field} in a workspace project"
                );
            }
        }
    }
    Ok(())
}

fn project_status(status: &Value) -> Result<()> {
    dashboard(status)?;
    for decision in status["decisions_open"]
        .as_array()
        .context("Invalid decisions")?
    {
        validate_decision(decision)?;
    }
    validate_events(&status["recent"])
}

#[cfg(test)]
pub(in crate::tui) fn validate_reply(reply: Reply) -> Result<Reply> {
    match &reply {
        Reply::Overview(overview) => {
            dashboard(&overview.status)?;
            let status = &overview.status;
            if overview.needs.is_some() {
                for section in NEEDS_SECTIONS {
                    validate_unavailable(&status["needs_unavailable"][section.key])?;
                    section_rows(&status[section.key], section.query)?;
                }
            }
        }
        Reply::TaskWriteDetails(details) => {
            validate_detail(&details.record)?;
            for row in &details.links {
                validate_link(row)?;
            }
            for row in &details.branch {
                validate_summary(row)?;
            }
        }
        Reply::EditLatest(latest) => validate_detail(&latest.record)?,
        Reply::Settings(settings) => ensure!(
            settings.semantic_search || settings.semantic_fix.is_some(),
            "Missing search fix"
        ),
        Reply::Data(_) => {}
    }
    Ok(reply)
}

fn validate_link(row: &Value) -> Result<()> {
    let edge = &row["edge"];
    let peer = &row["peer"];
    ensure!(
        ["source", "target", "relation"]
            .iter()
            .all(|key| edge[*key].is_string())
            && ["id", "title", "type", "status"]
                .iter()
                .all(|key| peer[*key].is_string())
            && peer["archived"].is_boolean()
            && peer["ancestor_historical"].is_boolean()
            && (peer["id"] == edge["source"] || peer["id"] == edge["target"]),
        "Invalid link"
    );
    Ok(())
}

fn validate_row(row: &Value) -> Result<()> {
    ensure!(row.is_object(), "Invalid page row");
    for field in [
        "project",
        "title",
        "status",
        "type",
        "resolution",
        "answered_at",
        "created_at",
        "task_id",
        "event_id",
    ] {
        ensure!(
            row[field].is_null() || row[field].is_string(),
            "Invalid {field}"
        );
    }
    ensure!(
        row["revision"].is_null() || row["revision"].is_u64(),
        "Invalid revision"
    );
    if let Some(answered) = row["answered_at"].as_str() {
        ensure!(
            answered.parse::<jiff::Timestamp>().is_ok(),
            "Invalid answer timestamp"
        );
    }
    Ok(())
}

fn validate_task_fields(row: &Value) -> Result<()> {
    validate_row(row)?;
    for field in ["project", "id", "type", "title", "status"] {
        ensure!(row[field].is_string(), "Missing task {field}");
    }
    ensure!(
        row["tags"]
            .as_array()
            .is_some_and(|tags| tags.iter().all(Value::is_string)),
        "Invalid task tags"
    );
    ensure!(row["revision"].is_u64(), "Invalid task revision");
    ensure!(row["archived"].is_boolean(), "Invalid task archive flag");
    Ok(())
}

fn validate_summary(row: &Value) -> Result<()> {
    validate_task_fields(row)?;
    for field in ["has_children", "needs_input", "context"] {
        ensure!(row[field].is_boolean(), "Missing or invalid task {field}");
    }
    for field in ["child_done", "child_total"] {
        ensure!(row[field].is_u64(), "Missing or invalid task {field}");
    }
    Ok(())
}

fn validate_reference(row: &Value) -> Result<()> {
    ensure!(
        row["id"].is_string() && row["title"].is_string(),
        "Invalid task reference"
    );
    Ok(())
}

fn validate_decision(row: &Value) -> Result<()> {
    validate_task_fields(row)?;
    validate_reference(&row["root"])?;
    for field in [
        "desc_truncated",
        "answer_truncated",
        "free_response",
        "ancestor_historical",
    ] {
        ensure!(
            row[field].is_boolean(),
            "Missing or invalid decision {field}"
        );
    }
    ensure!(
        row["options_total"].is_u64(),
        "Missing decision option count"
    );
    for preview in row["option_previews"]
        .as_array()
        .context("Missing decision option previews")?
    {
        ensure!(
            preview["label"].is_string() && preview["truncated"].is_boolean(),
            "Invalid option preview"
        );
    }
    Ok(())
}

fn validate_ancestors(row: &Value) -> Result<()> {
    for ancestor in row["ancestors"]
        .as_array()
        .context("Missing task ancestors")?
    {
        validate_reference(ancestor)?;
    }
    ensure!(row["ancestors_omitted"].is_u64(), "Missing ancestor count");
    Ok(())
}

fn validate_detail(row: &Value) -> Result<()> {
    #[cfg(test)]
    tests::DETAIL_CHECKS.with(|count| count.set(count.get() + 1));
    validate_task_fields(row)?;
    validate_reference(&row["root"])?;
    validate_ancestors(row)?;
    ensure!(
        row["needs_input"].is_boolean() && row["historical"].is_boolean(),
        "Invalid task state"
    );
    for field in [
        "logs",
        "links",
        "artifacts",
        "notes",
        "child_done",
        "child_total",
        "decisions",
    ] {
        ensure!(
            row["counts"][field].is_u64(),
            "Missing or invalid counts.{field}"
        );
    }
    for field in ["tasks", "decisions", "open_decisions", "artifacts"] {
        ensure!(
            row["branch_counts"][field].is_u64(),
            "Missing or invalid branch_counts.{field}"
        );
    }
    if row["type"] == "decision" {
        ensure!(
            row["options"].is_null()
                || row["options"]
                    .as_array()
                    .is_some_and(|options| options.iter().all(Value::is_string)),
            "Invalid decision options"
        );
        ensure!(
            row["options_total"].is_u64(),
            "Missing decision option count"
        );
    }
    ensure!(
        row["desc"].is_null() || row["desc"].is_string(),
        "Invalid decision context"
    );
    let archive = &row["archive"];
    if !archive.is_null() || row["archived"] == true && row["parent"].is_null() {
        ensure!(
            archive["previous_status"].is_string() && archive["disposition"].is_string(),
            "Invalid archive information"
        );
    }
    Ok(())
}

fn validate_project(row: &Value) -> Result<()> {
    ensure!(row["project"].is_string(), "Invalid workspace project");
    let error = &row["error"];
    ensure!(
        error.is_null() || error["message"].is_string() && error["fix"].is_string(),
        "Invalid project error"
    );
    Ok(())
}

fn validate_unavailable(value: &Value) -> Result<()> {
    for row in value.as_array().context("Missing unavailable projects")? {
        validate_project(row)?;
        ensure!(row["error"].is_object(), "Invalid unavailable project");
    }
    Ok(())
}

fn cursor(data: &Value) -> Result<()> {
    let cursor = &data["next_cursor"];
    ensure!(
        cursor.is_null() || cursor.as_str().is_some_and(|s| !s.is_empty()),
        "Invalid page cursor"
    );
    Ok(())
}

fn page(
    data: &Value,
    field: &str,
    availability: bool,
    check: fn(&Value) -> Result<()>,
) -> Result<()> {
    cursor(data)?;
    ensure!(
        data["next_project"].is_null() || data["next_project"].is_string(),
        "Invalid next project"
    );
    if availability || !data["unavailable"].is_null() {
        validate_unavailable(&data["unavailable"])?;
    }
    for row in data[field].as_array().context("Missing page rows")? {
        ensure!(row.is_object(), "Invalid page row");
        check(row)?;
    }
    Ok(())
}

#[cfg(test)]
pub(in crate::tui) fn validate_page(data: &Value, list: TaskList) -> Result<()> {
    validate_operation(list.operation(), data)
}

fn validate_history(row: &Value) -> Result<()> {
    validate_event(row)?;
    ensure!(
        row["id"].is_null() || row["id"].is_u64(),
        "Invalid history ID"
    );
    Ok(())
}

#[cfg(test)]
pub(in crate::tui) fn validate_task(data: &Value, list: TaskList) -> Result<()> {
    validate_detail(&data["record"])?;
    ensure!(
        data["work"].is_null() || data["work"].is_object(),
        "Invalid task work"
    );
    if let Some(flow) = data.get("flow") {
        validate_flow(flow)?;
    }
    if !data["page"].is_null() || data["work"].is_object() || list != TaskList::OpenDecisions {
        validate_page(&data["page"], list)?;
    }
    for (key, list) in [
        ("notes", TaskList::Notes),
        ("children", TaskList::Children),
        ("links", TaskList::Links),
        ("history", TaskList::History),
    ] {
        if data["work"].get(key).is_some() {
            validate_page(&data["work"][key], list)?;
        }
    }
    Ok(())
}

fn validate_events(items: &Value) -> Result<()> {
    items
        .as_array()
        .context("Missing timeline items")?
        .iter()
        .try_for_each(validate_timeline_event)
}

async fn timeline_entry(
    client: &impl Client,
    owner: &Map<String, Value>,
    event: &Value,
) -> Result<Value> {
    let mut text = String::new();
    read_continuation(client, owner, event["cursor"].clone(), &mut text).await?;
    Ok(serde_json::from_str(&text)?)
}

pub(super) async fn flow_events(
    client: &impl Client,
    owner: &Map<String, Value>,
    args: Map<String, Value>,
) -> Result<Value> {
    let mut page = OperationClient::operation(client, "timeline", args).await?;
    for event in page["items"]
        .as_array_mut()
        .context("Missing timeline items")?
    {
        if event["truncated"] == true {
            *event = timeline_entry(client, owner, event).await?;
        }
    }
    validate_operation("timeline", &page)?;
    Ok(page)
}

fn validate_timeline_event(row: &Value) -> Result<()> {
    validate_event(row)?;
    ensure!(
        row["event_id"].as_str().is_some_and(|s| !s.is_empty()),
        "Missing timeline event ID"
    );
    Ok(())
}

fn validate_event(row: &Value) -> Result<()> {
    validate_row(row)?;
    ensure!(
        row["type"].as_str().is_some_and(|s| !s.is_empty()),
        "Missing timeline event type"
    );
    for (value, fields) in [
        (
            row,
            &[
                "task_id",
                "task_type",
                "title",
                "task_title",
                "question",
                "project",
                "recorded_at",
                "recorded_date",
                "previous_status",
                "previous_disposition",
                "new_status",
                "key",
                "wait_key",
                "reason",
                "source_project",
                "source_id",
                "answer",
                "text",
                "outcome",
                "checkpoint",
                "assignment",
                "result",
                "next",
                "description",
                "desc",
                "deadline",
            ][..],
        ),
        (&row["author"], &["kind", "agent", "session"]),
        (&row["artifact_change"], &["name"]),
        (&row["patch"], &["disposition"]),
        (&row["wait"], &["key"]),
    ] {
        for &field in fields {
            ensure!(
                value[field].is_null() || value[field].is_string(),
                "Invalid timeline {field}"
            );
        }
    }
    for field in ["recorded_at", "deadline"] {
        if let Some(value) = row[field].as_str() {
            ensure!(
                value.parse::<jiff::Timestamp>().is_ok(),
                "Invalid timeline {field}"
            );
        }
    }
    if let Some(date) = row["recorded_date"].as_str() {
        ensure!(
            date.parse::<jiff::civil::Date>().is_ok(),
            "Invalid timeline recorded_date"
        );
    }
    for field in ["author", "wait", "artifact_change", "patch"] {
        ensure!(
            row[field].is_null() || row[field].is_object(),
            "Invalid timeline {field}"
        );
    }
    for (value, field) in [(row, "revision"), (row, "cap")] {
        ensure!(
            value[field].is_null() || value[field].is_u64(),
            "Invalid timeline {field}"
        );
    }
    if matches!(row["type"].as_str(), Some("task_link" | "task_unlink")) {
        for field in ["source", "target", "relation"] {
            ensure!(
                row["link"][field].is_string(),
                "Invalid timeline link {field}"
            );
        }
    }
    Ok(())
}

fn validate_artifact(row: &Value) -> Result<()> {
    validate_row(row)?;
    for field in ["project", "name", "source", "path", "location"] {
        ensure!(row[field].is_string(), "Invalid file {field}");
    }
    ensure!(row["revision"].is_u64(), "Invalid file revision");
    if !row["versions"].is_null() {
        for version in row["versions"]
            .as_array()
            .context("Invalid file versions")?
        {
            ensure!(
                version["revision"].is_u64() && version["source"].is_string(),
                "Invalid file version"
            );
        }
    }
    Ok(())
}

fn validate_flow_summary(flow: &Value) -> Result<()> {
    validate_flow(flow)?;
    ensure!(
        flow["task_id"].is_string() && flow["title"].is_string() && flow["revision"].is_u64(),
        "Invalid flow summary"
    );
    validate_ancestors(flow)
}

fn validate_flow(flow: &Value) -> Result<()> {
    ensure!(flow["state"].is_string(), "Invalid flow state");
    let budget = &flow["budget"];
    ensure!(
        budget.is_null()
            || budget["used"].is_u64()
                && budget["open"].is_u64()
                && (budget["cap"].is_null() || budget["cap"].is_u64()),
        "Invalid flow budget"
    );
    Ok(())
}

macro_rules! operations {
    ($( $service:ident { $( $method:ident ),+ } )+) => { pastey::paste! {
        enum Operation { $($( [<$method:camel>], )+)+ }
        fn operation(name: &str) -> Result<Operation> {
            match name {
                $($( stringify!([<$method:snake>]) => Ok(Operation::[<$method:camel>]), )+)+
                _ => anyhow::bail!("Unknown service operation {name}"),
            }
        }
    }}
}
crate::services::declare!(operations);

fn flow_status(data: &Value) -> Result<()> {
    validate_flow(data)?;
    ensure!(
        data["revision"].is_u64(),
        "Selected flow changed before preview was read"
    );
    ensure!(
        data["open_passes"].is_array(),
        "Invalid flow preview passes"
    );
    Ok(())
}

fn receipt(data: &Value) -> Result<()> {
    ensure!(
        data["id"].is_string() && data["project"].is_string() && data["status"].is_string(),
        "Invalid task receipt"
    );
    Ok(())
}

pub(in crate::tui) fn validate_operation(name: &str, data: &Value) -> Result<()> {
    use Operation::*;
    ensure!(data.is_object(), "Invalid {name} response");
    match operation(name)? {
        TaskShow => validate_detail(data),
        TaskList => page(data, "items", true, validate_summary),
        TaskDecisions => page(data, "items", true, validate_decision),
        TaskLinks => page(data, "items", false, validate_link),
        Timeline | Recap => page(data, "items", true, validate_timeline_event),
        TaskHistory => page(data, "events", false, validate_history),
        ArtifactList => page(data, "items", false, validate_artifact),
        FlowList => page(data, "items", true, validate_flow_summary),
        SearchQuery => {
            ensure!(
                data["unavailable_count"].is_u64(),
                "Missing search unavailable count"
            );
            if !data["coverage"].is_null() {
                for row in data["coverage"].as_array().context("Invalid coverage")? {
                    validate_project(row)?;
                }
            }
            page(data, "items", false, validate_hit)
        }
        TaskTags => page(data, "items", true, validate_tag),
        ProjectStatus => project_status(data),
        FlowStatus => flow_status(data),
        ArtifactShow => {
            cursor(data)?;
            validate_artifact(data)
        }
        TaskRead => {
            ensure!(data["text"].is_string(), "Missing field continuation");
            cursor(data)
        }
        TaskAdd | TaskUpdate | TaskNote | TaskArchive | TaskReopen | TaskAnswer => receipt(data),
        TaskMove => {
            receipt(data)?;
            for row in data["mapping"].as_array().into_iter().flatten() {
                ensure!(
                    row["source_id"].is_string() && row["destination_id"].is_string(),
                    "Invalid move mapping"
                );
            }
            Ok(())
        }
        ProjectAdd | ProjectRemove => {
            ensure!(data["project"].is_string(), "Missing project path");
            Ok(())
        }
        // These actions consume only the successful acknowledgement.
        TaskLog | TaskLink | TaskUnlink | FlowPassAssertIdle => Ok(()),
        ArtifactRead => {
            ensure!(
                data["bytes_base64"].is_string() && data["sha256"].is_string(),
                "Invalid artifact contents"
            );
            Ok(())
        }
        Settings => {
            ensure!(
                data["semantic_search"].is_boolean()
                    && (data["semantic_search"] == true
                        || data["semantic_fix"].as_str().is_some_and(|s| !s.is_empty())),
                "Invalid search settings: missing semantic search fix"
            );
            Ok(())
        }
        ProjectResolve => {
            ensure!(
                data["registered"].is_boolean()
                    && (data["root"].is_null() || data["root"].is_string()),
                "Invalid project resolution"
            );
            Ok(())
        }
        TaskUpdateBulk | TaskDelete | ArtifactUpdate | ArtifactDelete | GetVersionInfo
        | Streams | ProjectList | TaskProjects | SearchRead | ArtifactAdd | ArtifactLink
        | ArtifactRemove | ArtifactUploadBegin | ArtifactUploadChunk | ArtifactUploadStatus
        | ArtifactUploadFinish | FlowStart | FlowPause | FlowAwait | FlowResume | FlowClose
        | FlowBudgetAdopt | FlowPassReserve | FlowPassFinish | FlowStartPass | FlowPassAdvance
        | TaskContext => {
            anyhow::bail!("Unsupported TUI operation {name}")
        }
    }
}

fn validate_hit(hit: &Value) -> Result<()> {
    ensure!(
        hit["field"].is_string()
            && hit["project"].is_string()
            && (hit["task_disposition"].is_null() || hit["task_disposition"].is_string())
            && match crate::tui::model::search_file(hit) {
                Some(name) => name.is_string(),
                None => hit["source"].is_null() && hit["task_id"].is_string(),
            },
        "Invalid search hit"
    );
    Ok(())
}

fn validate_tag(item: &Value) -> Result<()> {
    ensure!(item["tag"].is_string(), "Missing task tag");
    Ok(())
}

#[cfg(test)]
fn section_rows(rows: &Value, section: NeedsQuery) -> Result<()> {
    let check = match section {
        NeedsQuery::Decisions => validate_decision,
        NeedsQuery::Blocked | NeedsQuery::InProgress => validate_summary,
        NeedsQuery::Waiting => validate_flow_summary,
    };
    rows.as_array()
        .context("Missing section rows")?
        .iter()
        .try_for_each(check)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::service::{NeedsRequest, Overview, TaskWriteDetails};
    use serde_json::json;

    thread_local! {
        pub(super) static DETAIL_CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    #[tokio::test]
    async fn task_detail_checked_once_after_completion() -> Result<()> {
        struct Parts(bool);
        impl OperationClient for Parts {
            async fn operation(&self, name: &str, _: Map<String, Value>) -> Result<Value> {
                match name {
                    "task_show" => {
                        let mut row = detail();
                        row["desc"] = json!("start");
                        row["continuations"] = if self.0 {
                            json!([{"field":"/desc","cursor":"part"}])
                        } else {
                            json!([])
                        };
                        Ok(row)
                    }
                    "task_read" => Ok(json!({"text":" end"})),
                    _ => panic!("{name}"),
                }
            }
        }
        let mut counts = Vec::new();
        for continued in [false, true] {
            DETAIL_CHECKS.set(0);
            let row = completed(&Parts(continued), "task_show", &Map::new(), &[]).await?;
            assert_eq!(row["desc"], if continued { "start end" } else { "start" });
            counts.push(DETAIL_CHECKS.get());
        }
        assert_eq!(counts, [1, 1]);
        Ok(())
    }

    #[tokio::test]
    async fn restored_flow_event_requires_timeline_id() {
        struct Parts;
        impl OperationClient for Parts {
            async fn operation(&self, name: &str, _: Map<String, Value>) -> Result<Value> {
                Ok(match name {
                    "timeline" => {
                        json!({"items":[{"type":"flow_pause","event_id":"E","truncated":true,"cursor":"part"}],"unavailable":[]})
                    }
                    "task_read" => json!({"text":json!({"type":"flow_pause"}).to_string()}),
                    _ => panic!("{name}"),
                })
            }
        }
        let error = TaskList::FlowEvents
            .read(&Parts, "/a", &json!("T"), Value::Null, 0)
            .await
            .unwrap_err();
        assert_eq!(error.to_string(), "Missing timeline event ID");
    }

    fn require_fields(data: Value, validate: impl Fn(&Value) -> Result<()>) {
        fn paths(data: &Value, path: &str, fields: &mut Vec<(String, String)>) {
            if let Some(map) = data.as_object() {
                for (key, value) in map {
                    fields.push((path.into(), key.clone()));
                    paths(value, &format!("{path}/{key}"), fields);
                }
            } else if let Some(rows) = data.as_array() {
                for (i, row) in rows.iter().enumerate() {
                    paths(row, &format!("{path}/{i}"), fields);
                }
            }
        }
        validate(&data).unwrap();
        let mut fields = Vec::new();
        paths(&data, "", &mut fields);
        let mut accepted = vec![];
        for (path, key) in fields {
            let mut bad = data.clone();
            bad.pointer_mut(&path)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(&key);
            if validate(&bad).is_ok() {
                accepted.push(format!("{path}/{key}"));
            }
        }
        assert!(accepted.is_empty(), "accepted missing {accepted:?}");
    }

    fn task() -> Value {
        json!({"id":"T","project":"/p","title":"Test","status":"planned","type":"task","tags":[],"revision":1,"archived":false})
    }

    fn summary() -> Value {
        let mut row = task();
        row.as_object_mut().unwrap().extend(json!({"context":false,"has_children":false,"needs_input":false,"child_done":0,"child_total":0}).as_object().unwrap().clone());
        row
    }

    fn decision() -> Value {
        let mut row = task();
        row.as_object_mut().unwrap().extend(json!({"type":"decision","root":{"id":"T","title":"Test"},"free_response":false,"ancestor_historical":false,
            "options_total":1,"desc_truncated":false,"answer_truncated":false,"option_previews":[{"label":"Blue","truncated":false}]}).as_object().unwrap().clone());
        row
    }

    fn detail() -> Value {
        let mut row = task();
        row.as_object_mut().unwrap().extend(json!({"type":"decision","options_total":1,
            "archived":true,"archive":{"disposition":"completed","previous_status":"planned"},
            "historical":true,"needs_input":false,"root":{"id":"T","title":"Test"},
            "ancestors":[],"ancestors_omitted":0,
            "counts":{"logs":0,"links":0,"artifacts":0,"notes":0,"child_done":0,"child_total":0,"decisions":0},
            "branch_counts":{"tasks":1,"artifacts":0,"decisions":0,"open_decisions":0}}).as_object().unwrap().clone());
        row
    }

    #[test]
    fn required_page_envelopes() {
        for name in [
            "timeline",
            "task_tags",
            "task_list",
            "task_decisions",
            "flow_list",
        ] {
            require_fields(
                json!({"items":[],"unavailable":[{"project":"/p","error":{"message":"lost","fix":"retry"}}]}),
                |page| validate_operation(name, page),
            );
        }
    }

    #[test]
    fn timeline_list_requires_availability() {
        require_fields(
            json!({"items":[{"type":"note","event_id":"1"}],"unavailable":[]}),
            |p| validate_operation("timeline", p),
        );
    }

    #[test]
    fn task_pages_require_summary_fields() {
        require_fields(json!({"items":[summary()],"unavailable":[]}), |p| {
            validate_page(p, TaskList::Children)
        });
    }

    #[test]
    fn decisions_require_preview_fields() {
        require_fields(json!({"items":[decision()],"unavailable":[]}), |p| {
            validate_page(p, TaskList::Decisions)
        });
    }

    #[test]
    fn task_show_requires_detail_fields() {
        require_fields(detail(), |row| validate_operation("task_show", row));
    }

    #[test]
    fn task_write_requires_detail_fields() {
        require_fields(detail(), |row| {
            validate_reply(Reply::TaskWriteDetails(TaskWriteDetails {
                record: row.clone(),
                ..Default::default()
            }))
            .map(drop)
        });
    }

    #[test]
    fn listed_links_require_edge_and_peer_fields() {
        require_fields(
            json!({"items":[{"edge":{"source":"T","target":"P","relation":"block"},
            "peer":{"id":"P","title":"Peer","status":"planned","type":"task","archived":false,"ancestor_historical":false}}]}),
            |p| validate_operation("task_links", p),
        );
    }

    #[test]
    fn search_requires_availability_and_valid_coverage() {
        require_fields(
            json!({"items":[{"project":"/p","task_id":"T","field":"title"}],"unavailable_count":0}),
            |p| validate_operation("search_query", p),
        );
        require_fields(json!({"message":"lost","fix":"Retry."}), |error| {
            let page = json!({"items":[],"unavailable_count":1,"coverage":[{"project":"/p","error":error}]});
            validate_operation("search_query", &page)
        });
    }

    #[test]
    fn project_status_requires_the_served_events_and_decisions() {
        require_fields(crate::tui::tests::workspace_status(0), |p| {
            validate_operation("project_status", p)
        });
    }

    #[test]
    fn history_checks_the_same_event_dates_as_timeline() {
        assert!(
            validate_operation(
                "task_history",
                &json!({"events":[{"type":"note","recorded_at":"bad date"}]})
            )
            .is_err()
        );
    }

    #[test]
    fn search_and_history_reject_malformed_dispositions() {
        assert!(
            validate_hit(
                &json!({"project":"/p","field":"title","task_id":"A","task_disposition":42})
            )
            .is_err()
        );
        for event in [
            json!({"type":"status","previous_disposition":true}),
            json!({"type":"updated","patch":{"disposition":[]}}),
            json!({"type":"updated","patch":"invalid"}),
        ] {
            assert!(validate_history(&event).is_err(), "{event}");
        }
    }

    #[test]
    fn history_requires_event_type() {
        require_fields(json!({"events":[{"type":"note"}]}), |p| {
            validate_operation("task_history", p)
        });
    }

    #[test]
    fn version_history_is_optional_but_its_rows_are_checked() {
        let mut file = json!({"project":"/a","name":"file","source":"stored","revision":2,"location":"p","path":"p","next_cursor":"older"});
        validate_operation("artifact_show", &file).unwrap();
        file["versions"] = json!([{"revision":1}]);
        assert!(validate_operation("artifact_show", &file).is_err());
        file["versions"][0]["source"] = json!("stored");
        validate_operation("artifact_show", &file).unwrap();
    }

    #[test]
    fn flow_availability_requires_an_array_of_failures() {
        validate_operation("flow_list", &json!({"items":[],"unavailable":[]})).unwrap();
        for invalid in [Value::Null, json!({}), json!([{"project":"/p"}])] {
            assert!(
                validate_operation("flow_list", &json!({"items":[],"unavailable":invalid}))
                    .is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn flow_pages_require_summary_fields() {
        require_fields(
            json!({"unavailable":[],"items":[{"task_id":"T","title":"Test","state":"waiting","revision":1,
            "ancestors":[],"ancestors_omitted":0}]}),
            |p| validate_operation("flow_list", p),
        );
    }

    #[test]
    fn file_pages_require_artifact_fields() {
        require_fields(
            json!({"items":[{"project":"/p","name":"file","source":"managed","path":"file","location":"file","revision":1}]}),
            |p| validate_operation("artifact_list", p),
        );
    }

    #[test]
    fn tags_require_tag_text() {
        require_fields(json!({"items":[{"tag":"work"}],"unavailable":[]}), |p| {
            validate_operation("task_tags", p)
        });
    }

    #[test]
    fn overview_requires_section_fields() {
        let mut status = json!({"counts":{"open_decisions":1,"attention":2,"blocked":1},"projects":[],
            "blocked":[summary()],"in_progress_roots":[],"decisions_open":[decision()],"waiting":[]});
        for section in NEEDS_SECTIONS {
            status["needs_unavailable"][section.key] = json!([]);
        }
        require_fields(status, |status| {
            validate_reply(Reply::Overview(Overview {
                resolution: None,
                status: status.clone(),
                needs: Some(NeedsRequest {
                    project: None,
                    pages: [1; NEEDS_SECTIONS.len()],
                }),
            }))
            .map(drop)
        });
    }
}
