mod http;
use super::app::CHOOSE_PROJECT_FIRST;
use super::form::TaskWrite;
use crate::error::ErrorCode;
use crate::native_client::{FileTransfer, OperationClient, transfer_file};
use crate::operations::into_arguments;
pub(super) use crate::rpc_client::Unreachable;
use anyhow::{Context, Result, ensure};
use http::Http;
use serde_json::{Map, Value, json};
use tokio::{
    sync::mpsc,
    time::{Duration, timeout},
};

pub(super) const TASK_PAGE_SIZE: u16 = 16;
const OVERVIEW_LIMIT: u16 = 100;

pub(super) enum Query {
    Overview {
        needs_you: bool,
    },
    Settings,
    TaskTags(Map<String, Value>),
    WorkspaceTasks(Map<String, Value>),
    ProjectPage(String),
    RowPreview {
        args: Map<String, Value>,
        file: bool,
        flow: bool,
        blocked: bool,
        needs_input: bool,
    },
    Task {
        project: String,
        id: Value,
        tab: super::app::TaskTab,
        loaded: TaskPages,
    },
    TaskPage {
        project: String,
        id: Value,
        list: TaskList,
        cursor: Value,
    },
    TaskWriteDetails {
        write: TaskWriteRequest,
        scope: Map<String, Value>,
        projects: Vec<String>,
    },
    EditLatest(Map<String, Value>),
    SaveCopy(Map<String, Value>),
    FileDetails(Map<String, Value>),
    History {
        owner: Map<String, Value>,
        entry: Value,
    },
    Decision(Map<String, Value>),
    DecisionContext {
        owner: Map<String, Value>,
        record: Value,
    },
    Operation {
        name: String,
        args: Map<String, Value>,
        edit_fields: Option<&'static [&'static str]>,
    },
}
pub(super) fn is_active_flow(flow: &Value) -> bool {
    flow["state"] != "closed"
}

pub(super) struct Overview {
    pub status: Value,
    pub flows: Vec<Value>,
}

impl Overview {
    pub fn projects(&self) -> &[Value] {
        self.status["projects"]
            .as_array()
            .expect("overview projects")
    }

    pub fn active_flows<'a>(&'a self, project: Option<&'a str>) -> impl Iterator<Item = &'a Value> {
        self.flows.iter().filter(move |flow| {
            is_active_flow(flow) && project.is_none_or(|path| flow["project"] == path)
        })
    }

    pub fn waiting(&self) -> impl Iterator<Item = &Value> {
        self.flows.iter().filter(|row| row["state"] == "waiting")
    }

    pub fn badge(&self) -> u64 {
        self.status["counts"]["attention"]
            .as_u64()
            .expect("overview attention count")
    }
}

#[derive(Clone, Copy)]
pub(super) enum TaskWriteRequest {
    Form(TaskWrite),
    Unlink,
}

pub(super) struct EditLatest {
    pub record: Value,
    pub author: Value,
}

#[derive(Default)]
pub(super) struct TaskWriteDetails {
    pub record: Value,
    pub branch: Vec<Value>,
    pub candidates: Vec<Value>,
    pub passes: Vec<Value>,
    pub unlisted_passes: u64,
    pub flows: Vec<Value>,
    pub archive: Option<Value>,
    pub links: Vec<Value>,
}

#[derive(serde::Deserialize, PartialEq, Eq)]
pub(super) struct Settings {
    pub semantic_search: bool,
    pub semantic_fix: Option<String>,
}

impl Settings {
    fn parse(value: Value) -> Result<Self> {
        let settings: Self = serde_json::from_value(value).context("Invalid search settings")?;
        ensure!(
            settings.semantic_search
                || settings
                    .semantic_fix
                    .as_deref()
                    .is_some_and(|fix| !fix.is_empty()),
            "Invalid search settings: missing semantic search fix"
        );
        Ok(settings)
    }
}

pub(super) enum Reply {
    Settings(Settings),
    Overview(Overview),
    TaskWriteDetails(TaskWriteDetails),
    EditLatest(EditLatest),
    Data(Value),
}

pub(super) async fn worker(
    port: u16,
    mut requests: mpsc::Receiver<(u64, Query)>,
    replies: mpsc::Sender<(u64, Result<Reply>)>,
) {
    let client = Http::new(port);
    while let Some((id, request)) = requests.recv().await {
        let client = client.clone();
        let replies = replies.clone();
        tokio::spawn(async move {
            let result = timeout(Duration::from_secs(30), async {
                match request {
                    Query::Overview { needs_you } => {
                        Ok(Reply::Overview(overview(&client, needs_you).await?))
                    }
                    Query::TaskTags(args) => {
                        Ok(Reply::Data(client.operation("task_tags", args).await?))
                    }
                    Query::WorkspaceTasks(args) => {
                        Ok(Reply::Data(all_items(&client, "task_list", args).await?))
                    }
                    Query::ProjectPage(project) => Ok(Reply::Data(
                        client
                            .operation(
                                "project_status",
                                into_arguments(serde_json::json!({
                                    "project":project,"limit":100
                                })),
                            )
                            .await?,
                    )),
                    Query::RowPreview {
                        args,
                        file,
                        flow,
                        blocked,
                        needs_input,
                    } => Ok(Reply::Data(
                        row_preview(&client, args, file, flow, blocked, needs_input).await?,
                    )),
                    Query::TaskWriteDetails {
                        write,
                        scope,
                        projects,
                    } => Ok(Reply::TaskWriteDetails(
                        task_write_details(&client, write, scope, projects).await?,
                    )),
                    Query::EditLatest(scope) => {
                        let mut record = client.operation("task_show", scope.clone()).await?;
                        complete_fields(&client, &scope, &mut record, &[]).await?;
                        let mut history = scope;
                        history.insert("limit".into(), json!(1));
                        let events = client.operation("task_history", history).await?;
                        Ok(Reply::EditLatest(EditLatest {
                            record,
                            author: super::app::event_author(&events["events"][0]).clone(),
                        }))
                    }
                    Query::SaveCopy(args) => Ok(Reply::Data(
                        transfer(&client, FileTransfer::SaveArtifact, args).await?,
                    )),
                    Query::FileDetails(args) => Ok(Reply::Data(read_file(&client, args).await?)),
                    Query::History { owner, mut entry } => {
                        complete_fields(&client, &owner, &mut entry, &[]).await?;
                        Ok(Reply::Data(entry))
                    }
                    Query::Task {
                        project,
                        id,
                        tab,
                        loaded,
                    } => Ok(Reply::Data(
                        read_task(&client, &project, &id, tab, loaded).await?,
                    )),
                    Query::TaskPage {
                        project,
                        id,
                        list,
                        cursor,
                    } => Ok(Reply::Data(
                        list.read(&client, &project, &id, cursor, 0).await?,
                    )),
                    Query::Decision(owner) => Ok(Reply::Data(decision(&client, owner).await?)),
                    Query::DecisionContext { owner, mut record } => {
                        complete_fields(&client, &owner, &mut record, &["/desc"]).await?;
                        Ok(Reply::Data(record["desc"].take()))
                    }
                    Query::Settings => Ok(Reply::Settings(Settings::parse(
                        client.operation("settings", Map::new()).await?,
                    )?)),
                    Query::Operation {
                        name,
                        args,
                        edit_fields,
                        ..
                    } => {
                        let completion = edit_fields.map(|fields| (args.clone(), fields));
                        let project_text = (name == "task_list"
                            && args.get("project").is_some_and(Value::is_string))
                        .then(|| args.get("text").and_then(Value::as_str).map(str::to_owned))
                        .flatten();
                        let mut value = client.operation(&name, args).await?;
                        if let Some(text) = project_text {
                            mark_tree_context(&client, &mut value, &text).await?;
                        }
                        if let Some((owner, fields)) = completion {
                            complete_fields(&client, &owner, &mut value, fields).await?;
                        }
                        Ok(Reply::Data(value))
                    }
                }
            })
            .await
            .context("request timed out; retry the unchanged action to recover its result")
            .and_then(|r| r);
            let _ = replies.send((id, result)).await;
        });
    }
}

#[derive(Default)]
pub(super) struct TaskPages {
    pub active: usize,
    pub children: usize,
    pub links: usize,
    pub all_links: bool,
    pub history: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TaskList {
    Children,
    OpenDecisions,
    Decisions,
    Files,
    Log,
    FlowEvents,
    Timeline,
    Links,
    History,
}

impl TaskList {
    pub fn page_path(self) -> &'static str {
        match self {
            Self::History => "/work/history",
            Self::Children => "/work/children",
            Self::Links => "/work/links",
            _ => "/page",
        }
    }

    pub fn rows(self) -> &'static str {
        match self {
            Self::History => "events",
            _ => "items",
        }
    }

    async fn read(
        self,
        client: &impl OperationClient,
        project: &str,
        id: &Value,
        cursor: Value,
        loaded: usize,
    ) -> Result<Value> {
        let mut args = json!({"project":project,"task":id,"limit":TASK_PAGE_SIZE});
        let tool = match self {
            Self::Children => {
                args["parent"] = args
                    .as_object_mut()
                    .expect("task arguments")
                    .remove("task")
                    .expect("task ID");
                "task_list"
            }
            Self::OpenDecisions | Self::Decisions => {
                args["state"] = if self == Self::OpenDecisions {
                    "open"
                } else {
                    "any"
                }
                .into();
                "task_decisions"
            }
            Self::Files => "artifact_list",
            Self::Log | Self::Timeline | Self::FlowEvents => {
                match self {
                    Self::Log => args["event"] = json!(["log"]),
                    Self::FlowEvents => args["event"] = json!(super::form::group_events("flows")),
                    Self::Timeline => args["descendants"] = true.into(),
                    _ => unreachable!(),
                }
                "timeline"
            }
            Self::Links => "task_links",
            Self::History => "task_history",
        };
        if !cursor.is_null() {
            args["cursor"] = cursor;
        }
        let mut page = read_loaded(client, tool, into_arguments(args), self.rows(), loaded).await?;
        if self == Self::FlowEvents {
            let scope = into_arguments(json!({"project":project,"task":id}));
            for event in page["items"]
                .as_array_mut()
                .context("missing flow events")?
            {
                if event["truncated"] == true {
                    let cursor = event.get("cursor").context("missing event cursor")?;
                    let mut text = String::new();
                    read_continuation(client, &scope, cursor.clone(), &mut text).await?;
                    *event = serde_json::from_str(&text)?;
                }
            }
        }
        if self == Self::Links {
            for edge in page["items"].as_array_mut().context("missing task links")? {
                let peer = super::form::link_peer(edge, id);
                let record = client
                    .operation(
                        "task_show",
                        into_arguments(json!({"project":project,"task":peer})),
                    )
                    .await?;
                ensure!(record["id"] == *peer, "Different linked task in response");
                edge["title"] = record["title"].clone();
            }
        }
        Ok(page)
    }
}

async fn read_task(
    client: &impl OperationClient,
    project: &str,
    id: &Value,
    tab: super::app::TaskTab,
    loaded: TaskPages,
) -> Result<Value> {
    use super::app::TaskTab;
    let args = into_arguments(json!({"project":project,"task":id}));
    let read = |list: TaskList, loaded| list.read(client, project, id, Value::Null, loaded);
    let read_head = async {
        let mut record = client.operation("task_show", args.clone()).await?;
        complete_fields(
            client,
            &args,
            &mut record,
            &[
                "/title",
                "/desc",
                "/requirements",
                "/next",
                "/assignee",
                "/notes",
                "/acceptance",
            ],
        )
        .await?;
        Ok::<_, anyhow::Error>(record)
    };
    let read_flow = async {
        let mut flow = client.operation("flow_status", args.clone()).await?;
        complete_fields(
            client,
            &args,
            &mut flow,
            &[
                "/checkpoint",
                "/next",
                "/wait/key",
                "/wait/reason",
                "/outcome",
                "/open_passes",
            ],
        )
        .await?;
        Ok(flow)
    };
    let (record, flow) = tokio::try_join!(read_head, read_flow)?;
    let tab = if tab == TaskTab::Flow && flow["state"] == "absent"
        || tab == TaskTab::Log && !record["parent"].is_null()
    {
        TaskTab::Work
    } else {
        tab
    };
    let links = if loaded.all_links {
        usize::MAX
    } else {
        loaded.links
    };
    let (page, work) = tokio::try_join!(read(tab.list(), loaded.active), async {
        if tab == TaskTab::Work {
            let (children, links, history) = tokio::try_join!(
                read(TaskList::Children, loaded.children),
                read(TaskList::Links, links),
                read(TaskList::History, loaded.history),
            )?;
            Ok(json!({"children":children,"links":links,"history":history}))
        } else if loaded.all_links {
            Ok(json!({"links":read(TaskList::Links, links).await?}))
        } else {
            Ok(Value::Null)
        }
    })?;
    Ok(json!({"record":record,"flow":flow,"page":page,"work":work}))
}

async fn read_file(client: &impl OperationClient, args: Map<String, Value>) -> Result<Value> {
    let owner = args
        .get("task")
        .filter(|task| task.is_string())
        .map(|task| into_arguments(json!({"project":args["project"],"task":task})));
    let (mut file, task) = tokio::try_join!(client.operation("artifact_show", args), async {
        if let Some(owner) = owner {
            let mut record = client.operation("task_show", owner.clone()).await?;
            complete_fields(client, &owner, &mut record, &["/title"]).await?;
            Ok(Some(record))
        } else {
            Ok(None)
        }
    })?;
    if let Some(mut task) = task {
        file["task_title"] = task["title"].take();
        file["ancestors"] = task["ancestors"].take();
        file["ancestors_omitted"] = task["ancestors_omitted"].take();
    }
    Ok(file)
}

async fn read_loaded(
    client: &impl OperationClient,
    tool: &str,
    mut args: Map<String, Value>,
    field: &str,
    loaded: usize,
) -> Result<Value> {
    let mut data = client.operation(tool, args.clone()).await?;
    ensure!(data[field].is_array(), "Missing task rows from {tool}");
    ensure!(
        data["next_cursor"].is_null() || args.get("cursor") != data.get("next_cursor"),
        "Non-advancing task cursor"
    );
    while data[field]
        .as_array()
        .is_some_and(|items| items.len() < loaded)
        && !data["next_cursor"].is_null()
    {
        args.insert("cursor".into(), data["next_cursor"].take());
        let mut page = client.operation(tool, args.clone()).await?;
        let rows = page[field].as_array_mut().context("Missing task rows")?;
        data[field].as_array_mut().expect("task rows").append(rows);
        ensure!(
            page["next_cursor"].is_null() || args.get("cursor") != page.get("next_cursor"),
            "Non-advancing task cursor"
        );
        data["next_cursor"] = page["next_cursor"].take();
    }
    Ok(data)
}

async fn decision(client: &impl OperationClient, owner: Map<String, Value>) -> Result<Value> {
    let mut record = client.operation("task_show", owner.clone()).await?;
    ensure!(record["type"] == "decision", "Expected a decision");
    complete_fields(
        client,
        &owner,
        &mut record,
        &["/options", "/answer", "/reason"],
    )
    .await?;
    if record["resolution"] == "answered" || record["created_at"].is_null() {
        let mut args = owner;
        args.extend(into_arguments(
            serde_json::json!({"direct":true,"state":"any","limit":1}),
        ));
        let listed = client.operation("task_decisions", args).await?;
        let latest = &listed["items"][0];
        ensure!(
            latest["id"] == record["id"] && latest["revision"] == record["revision"],
            "The decision changed while it was being read. Press r to retry."
        );
        for key in [
            "asker",
            "created_at",
            "answered_at",
            "answerer",
            "chosen_option",
            "reason",
        ] {
            if record[key].is_null() {
                record[key] = latest[key].clone();
            }
        }
    }
    Ok(record)
}

async fn all_items(
    client: &impl OperationClient,
    tool: &str,
    mut args: Map<String, Value>,
) -> Result<Value> {
    let mut restarted = false;
    let mut data = client.operation(tool, args.clone()).await?;
    while !data["next_cursor"].is_null() {
        args.insert("cursor".into(), data["next_cursor"].take());
        let mut page = match client.operation(tool, args.clone()).await {
            Err(error)
                if !restarted
                    && error
                        .downcast_ref::<ServiceError>()
                        .is_some_and(|error| error.code == Some(ErrorCode::CursorStale)) =>
            {
                restarted = true;
                args.remove("cursor");
                data = client.operation(tool, args.clone()).await?;
                continue;
            }
            result => result?,
        };
        data["items"]
            .as_array_mut()
            .context("Missing list rows")?
            .append(
                page["items"]
                    .as_array_mut()
                    .context("Missing list page rows")?,
            );
        if let Some(unavailable) = page["unavailable"].as_array_mut()
            && let Some(previous) = data["unavailable"].as_array_mut()
        {
            for error in unavailable.drain(..) {
                if !previous.contains(&error) {
                    previous.push(error);
                }
            }
        }
        ensure!(
            page["next_cursor"].is_null() || args.get("cursor") != page.get("next_cursor"),
            "Non-advancing list cursor"
        );
        data["next_cursor"] = page["next_cursor"].take();
    }
    Ok(data)
}

async fn mark_tree_context(
    client: &impl OperationClient,
    data: &mut Value,
    text: &str,
) -> Result<()> {
    use serde_json::json;
    let needle = crate::records::fold(text);
    let contains = |value: &Value| {
        value
            .as_str()
            .is_some_and(|value| crate::records::fold(value).contains(&needle))
    };
    let matches = data["items"]
        .as_array_mut()
        .context("Missing matching tasks")?;
    for row in matches {
        // task_list includes ancestors in a text match and exposes has_children on each row.
        if row["has_children"] != true
            || contains(&row["id"])
            || contains(&row["title"])
            || contains(&row["desc"])
            || row["tags"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|tag| format!("#{tag}").contains(&needle))
        {
            continue;
        }
        let args = into_arguments(json!({"project":row["project"],"task":row["id"]}));
        let mut record = client.operation("task_show", args.clone()).await?;
        ensure!(
            record["id"] == row["id"],
            "Different task in filter response"
        );
        complete_fields(
            client,
            &args,
            &mut record,
            &["/title", "/desc", "/notes", "/requirements"],
        )
        .await?;
        let direct = contains(&record["title"])
            || contains(&record["desc"])
            || record["notes"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|note| contains(&note["text"]))
            || record["requirements"]
                .as_array()
                .into_iter()
                .flatten()
                .any(contains);
        if !direct {
            row["context"] = true.into();
        }
    }
    Ok(())
}

async fn row_preview(
    client: &impl OperationClient,
    args: Map<String, Value>,
    file: bool,
    flow: bool,
    blocked: bool,
    needs_input: bool,
) -> Result<Value> {
    use serde_json::json;

    let record = client.operation("task_show", args.clone()).await?;
    ensure!(
        args.get("task") == record.get("id")
            && (record["project"].is_null() || args.get("project") == record.get("project")),
        "Different task in preview response"
    );
    if file {
        return Ok(json!({"title":record["title"]}));
    }
    let mut preview = record;
    complete_fields(
        client,
        &args,
        &mut preview,
        &["/title", "/desc", "/next", "/assignee", "/options"],
    )
    .await?;
    if flow {
        let mut status = client.operation("flow_status", args.clone()).await?;
        complete_fields(
            client,
            &args,
            &mut status,
            &[
                "/checkpoint",
                "/next",
                "/wait/key",
                "/wait/reason",
                "/open_passes",
                "/outcome",
            ],
        )
        .await?;
        ensure!(
            status["revision"].is_u64(),
            "Selected flow changed before preview was read"
        );
        ensure!(
            status["open_passes"].is_array(),
            "Invalid flow preview passes"
        );
        preview["flow"] = status;
    }
    if blocked {
        let mut history = args.clone();
        history.insert("event".into(), json!(["status"]));
        history.insert("limit".into(), 1.into());
        let page = client.operation("timeline", history).await?;
        if let Some(event) = page["items"].get(0) {
            preview["reason"] = event.get("reason").unwrap_or(&event["description"]).clone();
            preview["blocked_at"] = event["recorded_at"].clone();
        }
    }
    if needs_input {
        let mut decisions = args;
        decisions.insert("state".into(), "open".into());
        decisions.insert("limit".into(), 100.into());
        let data = all_items(client, "task_decisions", decisions).await?;
        preview["decisions"] = data["items"]
            .as_array()
            .context("Missing decision rows")?
            .len()
            .into();
    }
    Ok(preview)
}

pub(super) async fn task_write_details(
    client: &impl OperationClient,
    write: TaskWriteRequest,
    scope: Map<String, Value>,
    projects: Vec<String>,
) -> Result<TaskWriteDetails> {
    use TaskWriteRequest::Form;

    let mut record = client.operation("task_show", scope.clone()).await?;
    if matches!(
        write,
        Form(TaskWrite::Edit | TaskWrite::Status | TaskWrite::Note)
    ) {
        complete_fields(client, &scope, &mut record, &[]).await?;
    }
    let project = &scope["project"];
    let mut details = TaskWriteDetails {
        record,
        ..TaskWriteDetails::default()
    };
    if matches!(
        write,
        Form(TaskWrite::Move | TaskWrite::Archive | TaskWrite::Restore)
    ) {
        let mut branch = read_loaded(
            client,
            "task_list",
            into_arguments(
                json!({"project":project,"task":scope["task"],"view":"all","limit":256}),
            ),
            "items",
            usize::MAX,
        )
        .await?;
        details.branch = items(&mut branch)?;
    }
    match write {
        Form(TaskWrite::Archive) => {
            if let Err(error) = client
                .operation("flow_pass_assert_idle", scope.clone())
                .await
            {
                let refusal = error
                    .downcast_ref::<ServiceError>()
                    .filter(|error| error.code == Some(ErrorCode::OpenPasses));
                match refusal {
                    Some(refusal) => {
                        details.passes = refusal.detail["passes"]
                            .as_array()
                            .context("Missing open passes")?
                            .clone();
                        details.unlisted_passes = refusal.detail["total"]
                            .as_u64()
                            .context("Missing open pass total")?
                            .checked_sub(details.passes.len() as u64)
                            .context("Invalid open pass total")?;
                    }
                    None => return Err(error),
                }
            }
            let mut flows = read_loaded(
                client,
                "flow_list",
                into_arguments(json!({"project":project,"limit":200})),
                "items",
                usize::MAX,
            )
            .await?;
            details.flows = items(&mut flows)?;
        }
        Form(TaskWrite::Restore) => {
            let mut args = scope.clone();
            args.insert("limit".into(), json!(100));
            loop {
                let history = client.operation("task_history", args.clone()).await?;
                let events = history["events"]
                    .as_array()
                    .context("Missing task history")?;
                if let Some(event) = events.iter().find(|event| event["type"] == "archive") {
                    details.archive = Some(event.clone());
                    break;
                }
                if history["next_cursor"].is_null() {
                    break;
                }
                ensure!(
                    args.get("cursor") != history.get("next_cursor"),
                    "Non-advancing task history cursor"
                );
                args.insert("cursor".into(), history["next_cursor"].clone());
            }
        }
        Form(kind @ (TaskWrite::Move | TaskWrite::Link)) => {
            for path in projects {
                let mut page = read_loaded(
                    client, "task_list",
                    into_arguments(json!({"project":path,"view":if kind == TaskWrite::Move {"current"} else {"all"},"limit":256})),
                    "items", usize::MAX,
                ).await?;
                let mut rows = items(&mut page)?;
                for row in &mut rows {
                    ensure!(row["id"].is_string(), "Missing task candidate ID");
                    row["project"] = json!(path);
                }
                details.candidates.append(&mut rows);
            }
        }
        TaskWriteRequest::Unlink => {
            let mut args = scope;
            args.insert("limit".into(), json!(200));
            let mut links = read_loaded(client, "task_links", args, "items", usize::MAX).await?;
            details.links = items(&mut links)?;
        }
        _ => {}
    }
    Ok(details)
}

fn items(data: &mut Value) -> Result<Vec<Value>> {
    data["items"]
        .as_array_mut()
        .map(std::mem::take)
        .context("Missing items")
}

pub(super) async fn overview(client: &impl OperationClient, needs_you: bool) -> Result<Overview> {
    use serde_json::json;

    let mut status = client
        .operation(
            "project_status",
            into_arguments(json!({"all": true, "limit": OVERVIEW_LIMIT})),
        )
        .await?;
    ensure!(
        status["projects"].is_array() && status["counts"]["open_decisions"].is_u64(),
        "Invalid workspace overview"
    );
    let flows = overview_rows(
        client,
        "flow_list",
        json!({"all":true,"limit":OVERVIEW_LIMIT}),
    );
    let flows = if needs_you {
        let (flows, roots) = tokio::try_join!(
            flows,
            overview_rows(
                client,
                "task_list",
                json!({"all":true,"root":true,"status":"in-progress","limit":OVERVIEW_LIMIT})
            )
        )?;
        status["in_progress_roots"] = roots.into();
        flows
    } else {
        flows.await?
    };
    Ok(Overview { status, flows })
}

async fn overview_rows(
    client: &impl OperationClient,
    name: &str,
    args: Value,
) -> Result<Vec<Value>> {
    let mut args = into_arguments(args);
    let mut rows = Vec::new();
    loop {
        let mut page = client.operation(name, args.clone()).await?;
        rows.append(
            page["items"]
                .as_array_mut()
                .context("Missing overview rows")?,
        );
        let cursor = page["next_cursor"].take();
        if cursor.is_null() {
            return Ok(rows);
        }
        ensure!(
            args.get("cursor") != Some(&cursor),
            "Non-advancing overview cursor"
        );
        args.insert("cursor".into(), cursor);
    }
}

#[derive(Debug, serde::Deserialize)]
pub(super) struct ServiceError {
    #[serde(deserialize_with = "service_code")]
    pub code: Option<ErrorCode>,
    pub message: String,
    pub fix: String,
    #[serde(default)]
    pub detail: Value,
}
fn service_code<'de, D: serde::Deserializer<'de>>(
    decoder: D,
) -> Result<Option<ErrorCode>, D::Error> {
    let code = <String as serde::Deserialize>::deserialize(decoder)?;
    Ok(serde_json::from_value(Value::String(code)).ok())
}
impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.message, self.fix)
    }
}
impl std::error::Error for ServiceError {}
fn response_error(
    status: reqwest::StatusCode,
    envelope: Result<ServiceError>,
) -> Box<dyn std::error::Error + Send + Sync> {
    match envelope {
        Ok(error) if error.code == Some(ErrorCode::DaemonUnreachable) => Unreachable.into(),
        Ok(error) => error.into(),
        Err(_) if status == reqwest::StatusCode::SERVICE_UNAVAILABLE => Unreachable.into(),
        Err(error) => error.into(),
    }
}

pub(super) fn validate_operation(name: &str, data: &Value) -> Result<()> {
    ensure!(data.is_object(), "Invalid {name} response");
    if matches!(
        name,
        "task_list"
            | "task_tags"
            | "task_decisions"
            | "task_links"
            | "flow_list"
            | "timeline"
            | "artifact_list"
            | "task_history"
    ) {
        let field = if name == "task_history" {
            "events"
        } else {
            "items"
        };
        let rows = data[field]
            .as_array()
            .with_context(|| format!("Missing {name} rows"))?;
        ensure!(rows.iter().all(Value::is_object), "Invalid {name} row");
        ensure!(
            data["next_cursor"].is_null()
                || data["next_cursor"]
                    .as_str()
                    .is_some_and(|token| !token.is_empty()),
            "Invalid {name} cursor"
        );
    }
    Ok(())
}

async fn complete_fields(
    client: &impl OperationClient,
    owner: &Map<String, Value>,
    record: &mut Value,
    fields: &[&str],
) -> Result<()> {
    let Some(cursors) = record["continuations"].as_array().cloned() else {
        return Ok(());
    };
    for mut cursor in cursors {
        let path = cursor["field"]
            .as_str()
            .context("missing field path")?
            .to_string();
        if !fields.is_empty() && !fields.contains(&path.as_str()) {
            continue;
        }
        let is_json = cursor["encoding"] == "json";
        let value = record.pointer_mut(&path).context("missing field")?;
        let mut text = value.as_str().unwrap_or("").to_string();
        read_continuation(client, owner, cursor["cursor"].take(), &mut text).await?;
        *value = if is_json {
            serde_json::from_str(&text)?
        } else {
            Value::String(text)
        };
    }
    Ok(())
}

async fn read_continuation(
    client: &impl OperationClient,
    owner: &Map<String, Value>,
    mut cursor: Value,
    text: &mut String,
) -> Result<()> {
    let mut args = owner.clone();
    while !cursor.is_null() {
        args.insert("cursor".into(), cursor.clone());
        let part = client.operation("task_read", args.clone()).await?;
        text.push_str(
            part["text"]
                .as_str()
                .context("missing field continuation")?,
        );
        let next = &part["next_cursor"];
        ensure!(
            next.is_null() || next != &cursor,
            "non-advancing field continuation"
        );
        cursor = next.clone();
    }
    Ok(())
}

async fn transfer(
    client: &Http,
    kind: FileTransfer,
    mut args: Map<String, Value>,
) -> Result<Value> {
    let project = args
        .remove("project")
        .and_then(|v| v.as_str().map(str::to_owned))
        .context(CHOOSE_PROJECT_FIRST)?;
    let file = args
        .remove("file")
        .and_then(|s| s.as_str().map(str::to_owned))
        .context("Enter a local file path")?;
    anyhow::ensure!(file != "-", "Enter a file path in the terminal interface");
    let path = std::path::PathBuf::from(file);
    transfer_file(client, project, kind, args, &path).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Mutex;

    #[test]
    fn paged_operations_accept_only_wire_cursors() {
        for name in [
            "task_list",
            "task_decisions",
            "task_links",
            "flow_list",
            "timeline",
            "artifact_list",
            "task_history",
        ] {
            let field = if name == "task_history" {
                "events"
            } else {
                "items"
            };
            let mut page = json!({field:[]});
            validate_operation(name, &page).unwrap();
            for cursor in [Value::Null, json!("opaque")] {
                page["next_cursor"] = cursor;
                validate_operation(name, &page).unwrap();
            }
            for cursor in [json!({"after":1}), json!(""), json!(false)] {
                page["next_cursor"] = cursor;
                assert!(validate_operation(name, &page).is_err(), "{name}");
            }
        }
    }

    #[tokio::test]
    async fn all_tasks_restarts_stale_page_once() {
        struct Client(Mutex<usize>);
        impl OperationClient for Client {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                assert_eq!(name, "task_list");
                assert_eq!(args["all"], true);
                let mut count = self.0.lock().unwrap();
                *count += 1;
                match *count {
                    1 | 3 => {
                        assert!(!args.contains_key("cursor"));
                        Ok(json!({"items":[*count],"next_cursor":"more"}))
                    }
                    2 | 4 => {
                        assert_eq!(args["cursor"], "more");
                        Err(serde_json::from_value::<ServiceError>(json!({"code":"cursor_stale","message":"project or filters changed","fix":"Restart"})).unwrap().into())
                    }
                    _ => panic!("extra retry"),
                }
            }
        }
        let client = Client(Mutex::new(0));
        let err = all_items(&client, "task_list", into_arguments(json!({"all":true})))
            .await
            .unwrap_err();
        assert_eq!(
            err.downcast_ref::<ServiceError>().unwrap().code,
            Some(ErrorCode::CursorStale)
        );
        assert_eq!(*client.0.lock().unwrap(), 4);
    }

    #[test]
    fn service_unavailable_keeps_the_project_read_error() {
        use reqwest::StatusCode;
        let error = serde_json::from_value(json!({
            "code": "project_unavailable",
            "message": "Project folder cannot be read.",
            "fix": "Restore the folder."
        }))
        .unwrap();
        let error = response_error(StatusCode::SERVICE_UNAVAILABLE, Ok(error));
        let typed = error
            .downcast_ref::<ServiceError>()
            .expect("project refusal envelope");
        assert_eq!(typed.code, Some(ErrorCode::ProjectUnavailable));
        assert_eq!(typed.fix, "Restore the folder.");
        assert!(
            response_error(
                StatusCode::SERVICE_UNAVAILABLE,
                Err(anyhow::anyhow!("invalid envelope"))
            )
            .is::<Unreachable>()
        );
    }

    #[tokio::test]
    async fn flow_events_restore_truncated_payloads_without_consuming_the_page_cursor() -> Result<()>
    {
        struct Client;
        impl OperationClient for Client {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                assert_eq!(args["project"], "/work/Alpha");
                assert_eq!(args["task"], "T1");
                match (name, args.get("cursor").and_then(Value::as_str)) {
                    ("timeline", None) => {
                        Ok(json!({"items":[{"type":"flow_pause","truncated":true,
                        "cursor":"first"}],"next_cursor":"older"}))
                    }
                    ("task_read", Some("first")) => Ok(json!({"text":"{\"type\":\"flow_pause\",",
                        "next_cursor":"last"})),
                    ("task_read", Some("last")) => Ok(json!({"text":"\"checkpoint\":\"done\"}",
                        "next_cursor":null})),
                    _ => panic!("Unexpected request {name} {args:?}"),
                }
            }
        }
        let page = TaskList::FlowEvents
            .read(&Client, "/work/Alpha", &json!("T1"), Value::Null, 0)
            .await?;
        assert_eq!(page["next_cursor"], "older");
        assert_eq!(
            page["items"][0],
            json!({"type":"flow_pause","checkpoint":"done"})
        );
        Ok(())
    }

    #[tokio::test]
    async fn task_lists_use_the_daemon_read_schemas_and_keep_their_cursors() {
        #[derive(Default)]
        struct Client(Mutex<Vec<Value>>);
        impl OperationClient for Client {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                crate::operations::lookup(name)?.validate(&args)?;
                let cursor = args.get("cursor").cloned();
                self.0.lock().unwrap().push(json!([name, args]));
                if name == "task_links" {
                    Ok(json!({"items":[{"source":"T1","target":"T2","relation":"block"}]}))
                } else if name == "task_show" {
                    Ok(json!({"id":"T2","title":"Lamp"}))
                } else if name == "task_history" {
                    Ok(json!({"events":[{"id":1}],"next_cursor":null}))
                } else {
                    Ok(
                        json!({"items":[{"id":1}],"next_cursor":if cursor.is_some() { Value::Null } else { json!("more") }}),
                    )
                }
            }
        }
        let project = "/work/Alpha";
        let id = json!("T1");
        let client = Client::default();
        for list in [
            TaskList::Children,
            TaskList::OpenDecisions,
            TaskList::Decisions,
            TaskList::Files,
            TaskList::Log,
            TaskList::FlowEvents,
            TaskList::Timeline,
            TaskList::Links,
            TaskList::History,
        ] {
            list.read(&client, project, &id, Value::Null, 0)
                .await
                .unwrap();
        }
        let data = TaskList::Timeline
            .read(&client, project, &id, Value::Null, 2)
            .await
            .unwrap();
        assert_eq!(data["items"].as_array().unwrap().len(), 2);
        let calls = client.0.into_inner().unwrap();
        assert_eq!(calls[0][1]["parent"], id);
        assert_eq!(calls[1][1]["state"], "open");
        assert_eq!(calls[4][0], "timeline");
        assert_eq!(calls[4][1]["event"], json!(["log"]));
        assert!(
            calls[5][1]["event"]
                .as_array()
                .unwrap()
                .contains(&json!("flow_await"))
        );
        assert_eq!(calls[6][1]["descendants"], true);
        assert_eq!(
            calls.last().unwrap()[1],
            json!({"project":project,"task":id,"descendants":true,"limit":16,"cursor":"more"})
        );
    }

    #[tokio::test]
    async fn task_write_preflights_and_close_use_daemon_records() -> Result<()> {
        struct Local(crate::ledger::Ledger);
        impl OperationClient for Local {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                let project = args["project"].as_str().context("test project")?.to_owned();
                let args = Value::Object(args);
                self.0.native_call(&project, name, &args).map_err(|error| {
                    let envelope = crate::error::OriError::classify(error);
                    serde_json::from_value::<ServiceError>(json!(envelope))
                        .expect("daemon error envelope")
                        .into()
                })
            }
        }

        let tmp = tempfile::tempdir()?;
        let source = tmp.path().join("Beacon");
        let destination = tmp.path().join("Atlas");
        for path in [&source, &destination] {
            std::fs::create_dir(path)?;
        }
        let ledger = crate::ledger::Ledger::open(tmp.path().join("daemon"))?;
        let project = ledger.register_project(source.to_str().unwrap(), Some("BCN"))?;
        let atlas = ledger.register_project(destination.to_str().unwrap(), Some("ATL"))?;
        let client = Local(ledger);
        let owner = json!({"kind":"owner"});
        let root = client
            .operation(
                "task_add",
                into_arguments(json!({
                    "project":project, "type":"task","title":"Release the beacon","author":owner
                })),
            )
            .await?;
        let child = client.operation("task_add", into_arguments(json!({
            "project":project, "parent":root["id"], "type":"sub_task","title":"Calibrate the lens",
            "status":"in-progress","author":owner
        }))).await?;
        client
            .operation(
                "flow_budget_adopt",
                into_arguments(json!({
                    "project":project,"task":root["id"],"used":0,"cap":4,"author":owner
                })),
            )
            .await?;
        for task in [&root, &child] {
            client
                .operation(
                    "flow_start",
                    into_arguments(json!({
                        "project":project,"task":task["id"],"author":owner
                    })),
                )
                .await?;
        }
        client.operation("flow_pass_reserve", into_arguments(json!({
            "project":project,"task":child["id"],"key":"lens-check","assignment":"Check the lens",
            "author":owner
        }))).await?;
        let scope = into_arguments(json!({"project":project,"task":root["id"]}));
        let archive = task_write_details(
            &client,
            TaskWriteRequest::Form(TaskWrite::Archive),
            scope.clone(),
            vec![],
        )
        .await?;
        assert_eq!(archive.branch.len(), 2);
        assert_eq!(
            archive.passes,
            vec![json!({"key":"lens-check","task_id":child["id"]})]
        );
        let flows = archive.flows;
        for task in [&root, &child] {
            assert!(
                flows
                    .iter()
                    .any(|flow| flow["task_id"] == task["id"] && flow["state"] == "running")
            );
        }

        let close_args = into_arguments(json!({
            "project":project,"task":child["id"],"status":"closed","disposition":"completed",
            "reason":"Focus verified.","author":owner
        }));
        let child_scope = into_arguments(json!({"project":project,"task":child["id"]}));
        assert_eq!(
            client.operation("task_update", close_args).await?["status"],
            "closed"
        );
        assert_eq!(
            client.operation("flow_status", child_scope.clone()).await?["open_passes"][0]["key"],
            "lens-check"
        );
        client.operation("flow_pass_finish", into_arguments(json!({
            "project":project,"task":child["id"],"key":"lens-check","outcome":"Focus verified",
            "author":owner
        }))).await?;
        let history = client
            .operation("task_history", child_scope.clone())
            .await?;
        assert!(
            history["events"]
                .as_array()
                .unwrap()
                .iter()
                .any(|event| event["new_status"] == "closed")
        );
        let moved = client.operation("task_move", into_arguments(json!({
            "project":project,"task":child["id"],"to_project":atlas,"root":true,"author":owner
        }))).await?;
        let mapping = &moved["mapping"][0];
        assert_eq!(mapping["source_id"], child["id"]);
        assert_eq!(mapping["destination_id"], moved["id"]);
        assert!(client.operation("task_show", child_scope).await.is_err());
        let new_scope = into_arguments(json!({"project":atlas,"task":moved["id"]}));
        assert_eq!(
            client.operation("task_show", new_scope).await?["title"],
            "Calibrate the lens"
        );

        client
            .operation(
                "flow_close",
                into_arguments(json!({
                    "project":project,"task":root["id"],"outcome":"Moved the lens","author":owner
                })),
            )
            .await?;
        client.operation("task_archive", into_arguments(json!({
            "project":project,"task":root["id"],"archive_disposition":"cancelled","author":owner
        }))).await?;
        let restore = task_write_details(
            &client,
            TaskWriteRequest::Form(TaskWrite::Restore),
            scope.clone(),
            vec![],
        )
        .await?;
        let archive = restore.archive.context("Missing archive event")?;
        assert_eq!(archive["disposition"], "cancelled");
        assert_eq!(archive["previous_status"], "planned");
        let mut reopen = scope;
        reopen.insert("author".into(), owner.clone());
        assert_eq!(
            client.operation("task_reopen", reopen).await?["status"],
            "planned"
        );
        client.operation("task_add", into_arguments(json!({
            "project":project,"parent":root["id"],"type":"decision","title":"Which lens?", "options":["A","B"],
            "author":owner
        }))).await?;
        let error = client
            .operation(
                "task_update",
                into_arguments(json!({
                    "project":project,"task":root["id"],"status":"closed","disposition":"completed",
                    "author":owner
                })),
            )
            .await
            .unwrap_err();
        let refusal = error.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(refusal.code, Some(ErrorCode::Conflict));
        assert!(
            refusal.message.contains("open decision"),
            "{}",
            refusal.message
        );
        Ok(())
    }

    #[tokio::test]
    async fn overview_follows_every_flow_cursor() {
        #[derive(Default)]
        struct Client(Mutex<Vec<Value>>);
        impl OperationClient for Client {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                let mut requests = self.0.lock().unwrap();
                requests.push(json!([name, args]));
                Ok(match name {
                    "project_status" => {
                        json!({"projects": [], "counts": {"open_decisions": 15, "blocked": 0, "attention": 16}})
                    }
                    "task_list" => json!({"items":[{"id":"C"}]}),
                    "flow_list" => match args
                        .get("cursor")
                        .map(|v| &v["after"])
                        .and_then(Value::as_u64)
                    {
                        None => {
                            json!({"items": [{"task_id": "A", "state": "running"}], "next_cursor": {"after": 1}})
                        }
                        Some(1) => {
                            json!({"items": [{"task_id": "B", "state": "waiting"}], "next_cursor": {"after": 2}})
                        }
                        Some(2) => {
                            json!({"items": [{"task_id": "C", "state": "paused"}], "next_cursor": null})
                        }
                        _ => panic!("Unexpected flow cursor"),
                    },
                    _ => panic!("Unexpected operation {name}"),
                })
            }
        }
        let client = Client::default();
        let overview = overview(&client, true).await.unwrap();
        assert_eq!(
            overview
                .flows
                .iter()
                .map(|row| row["task_id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["A", "B", "C"]
        );
        assert_eq!(overview.badge(), 16);
        assert_eq!(overview.status["in_progress_roots"], json!([{"id":"C"}]));
        let requests = client.0.into_inner().unwrap();
        assert!(requests.contains(&json!(["task_list", {"all": true, "root": true, "status":"in-progress", "limit": OVERVIEW_LIMIT}])));
        assert_eq!(
            requests
                .into_iter()
                .filter(|request| request[0] != "task_list")
                .collect::<Vec<_>>(),
            [
                json!(["project_status", {"all": true, "limit": OVERVIEW_LIMIT}]),
                json!(["flow_list", {"all": true, "limit": OVERVIEW_LIMIT}]),
                json!(["flow_list", {"all": true, "limit": OVERVIEW_LIMIT, "cursor": {"after": 1}}]),
                json!(["flow_list", {"all": true, "limit": OVERVIEW_LIMIT, "cursor": {"after": 2}}]),
            ]
        );
    }

    #[tokio::test]
    async fn project_text_marks_only_ancestors_without_direct_matches() {
        struct Client;
        impl OperationClient for Client {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                assert_eq!(name, "task_show");
                Ok(match args["task"].as_str().unwrap() {
                    "BCN-T-3" => json!({"id":"BCN-T-3","title":"Release the harbour beacon"}),
                    "BCN-M-4" => json!({"id":"BCN-M-4","title":"Commission the lens",
                        "notes":[{"text":"Check the LANTERN."}]}),
                    task => panic!("Unexpected preview for {task}"),
                })
            }
        }
        let mut page = json!({"items":[
            {"project":"/beacon","id":"BCN-T-3","has_children":true},
            {"project":"/beacon","id":"BCN-M-4","has_children":true},
            {"project":"/beacon","id":"BCN-D-7","has_children":false},
            {"project":"/beacon","id":"BCN-T-8","has_children":true,"title":"Lantern"},
            {"project":"/beacon","id":"BCN-T-9","has_children":true,"desc":"Lantern"},
            {"project":"/beacon","id":"BCN-T-10","has_children":true,"tags":["lantern"]}
        ]});
        mark_tree_context(&Client, &mut page, "lantern")
            .await
            .unwrap();
        assert_eq!(page["items"][0]["context"], true);
        assert!(page["items"][1]["context"].is_null() && page["items"][2]["context"].is_null());
    }
}
