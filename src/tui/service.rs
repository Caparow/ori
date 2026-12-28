mod reply;
use reply::response_error;
pub(super) use reply::{
    EditLatest, NeedsRequest, Overview, Reply, Resolution, ServiceError, Settings, TaskWriteDetails,
};
#[cfg(test)]
pub(super) use validate::validate_operation;
use validate::{Client, completed};
pub(super) mod validate;
pub(super) use super::model::TaskList;
mod http;
use super::model::TaskWrite;
use super::model::{CHOOSE_PROJECT_FIRST, NEEDS_SECTIONS, NeedsQuery};
use crate::client_transfer::{FileTransfer, transfer_file};
use crate::error::ErrorCode;
use crate::operations::into_arguments;
pub(super) use crate::rpc_client::{Unreachable, disconnected};
use anyhow::{Context, Result, ensure};
use http::Http;
use serde_json::{Map, Value, json};
use tokio::{
    sync::mpsc,
    time::{Duration, timeout},
};

pub(super) const LIST_LIMIT: usize = 50;
pub(super) const EVENT_LIMIT: usize = 25;
pub(super) const TASK_PAGE_SIZE: u16 = 16;
pub(super) const REVISION_LIMIT: u16 = 20;
const NEEDS_LIMIT: usize = 10;
const OVERVIEW_LIMIT: u16 = 100;

pub(super) enum Query {
    Overview {
        directory: Option<std::path::PathBuf>,
        needs_you: Option<NeedsRequest>,
    },
    Needs {
        request: NeedsRequest,
        section: NeedsQuery,
        cursor: Value,
    },
    Settings,
    TaskTags(Map<String, Value>),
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
        tab: super::model::TaskTab,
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
    },
    EditLatest(Map<String, Value>),
    SaveCopy(Map<String, Value>),
    FileDetails(Map<String, Value>),
    Continue {
        name: &'static str,
        args: Map<String, Value>,
        pages: usize,
    },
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

impl Overview {
    pub fn projects(&self) -> &[Value] {
        self.status["projects"]
            .as_array()
            .expect("overview projects")
    }

    pub fn flow_count(
        &self,
        scope: Option<&str>,
        segment: super::model::FlowSegment,
    ) -> Option<u64> {
        let data = match scope {
            Some(path) => self
                .projects()
                .iter()
                .find(|row| row["project"] == path && row["error"].is_null())?,
            None => &self.status,
        };
        Some(segment.count(data))
    }

    pub fn badge(&self) -> u64 {
        self.status["counts"]["attention"]
            .as_u64()
            .expect("overview attention count")
    }

    pub fn open_decisions(&self) -> u64 {
        self.status["counts"]["open_decisions"]
            .as_u64()
            .expect("overview open decision count")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TaskWriteRequest {
    Form(TaskWrite),
    AppendLog,
    Unlink,
}

impl Settings {
    fn parse(value: Value) -> Result<Self> {
        serde_json::from_value(value).context("Invalid search settings")
    }
}

pub(super) async fn worker(
    port: u16,
    requests: mpsc::Receiver<(u64, Query)>,
    replies: mpsc::Sender<(u64, Result<Reply>)>,
) {
    worker_with(Http::new(port), requests, replies).await;
}

pub(super) async fn worker_with(
    client: impl Client + Clone + Send + 'static,
    mut requests: mpsc::Receiver<(u64, Query)>,
    replies: mpsc::Sender<(u64, Result<Reply>)>,
) {
    while let Some((id, request)) = requests.recv().await {
        let client = client.clone();
        let replies = replies.clone();
        tokio::spawn(async move {
            let result = timeout(Duration::from_secs(30), async {
                match request {
                    Query::Overview {
                        directory,
                        needs_you,
                    } => {
                        let resolution = match directory {
                            Some(path) => Some(match path.to_str() {
                                Some(directory) => {
                                    match resolve_directory(&client, directory).await {
                                        Err(e) if disconnected(e.as_ref()) => return Err(e),
                                        result => result,
                                    }
                                }
                                None => Err(anyhow::anyhow!("project path must be UTF-8")),
                            }),
                            None => None,
                        };
                        let mut overview = overview(&client, needs_you).await?;
                        overview.resolution = resolution;
                        Ok(Reply::Overview(overview))
                    }
                    Query::Needs {
                        request,
                        section,
                        cursor,
                    } => {
                        let pages = request.pages[section.index()];
                        let page =
                            needs_page(&client, request.project.as_deref(), section, cursor, pages)
                                .await?;
                        if page["restarted"] == true {
                            Ok(Reply::Overview(
                                read_overview(&client, Some(request), Some((section, page)))
                                    .await?,
                            ))
                        } else {
                            Ok(Reply::Data(page))
                        }
                    }
                    Query::TaskTags(args) => Ok(Reply::Data(client.call("task_tags", args).await?)),
                    Query::ProjectPage(project) => Ok(Reply::Data(
                        client
                            .call(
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
                    Query::TaskWriteDetails { write, scope } => Ok(Reply::TaskWriteDetails(
                        task_write_details(&client, write, scope).await?,
                    )),
                    Query::EditLatest(scope) => {
                        let record = completed(&client, "task_show", &scope, &[]).await?;
                        let mut history = scope;
                        history.insert("limit".into(), json!(1));
                        let events = client.call("task_history", history).await?;
                        Ok(Reply::EditLatest(EditLatest {
                            record,
                            author: super::model::event_author(&events["events"][0]).clone(),
                        }))
                    }
                    Query::SaveCopy(args) => Ok(Reply::Data(
                        transfer(&client, FileTransfer::SaveArtifact, args).await?,
                    )),
                    Query::Continue { name, args, pages } => Ok(Reply::Data(
                        continue_list(&client, name, args, pages).await?,
                    )),
                    Query::FileDetails(args) => Ok(Reply::Data(read_file(&client, args).await?)),
                    Query::History { owner, entry } => Ok(Reply::Data(
                        validate::history_entry(&client, &owner, entry).await?,
                    )),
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
                    Query::DecisionContext { owner, record } => Ok(Reply::Data(
                        validate::decision_context(&client, &owner, record).await?,
                    )),
                    Query::Settings => Ok(Reply::Settings(Settings::parse(
                        client.call("settings", Map::new()).await?,
                    )?)),
                    Query::Operation {
                        name,
                        args,
                        edit_fields,
                        ..
                    } => Ok(Reply::Data(match edit_fields {
                        Some(fields) => completed(&client, &name, &args, fields).await?,
                        None => client.call(&name, args).await?,
                    })),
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
    pub notes: usize,
}

impl TaskList {
    pub fn page_path(self) -> &'static str {
        match self {
            Self::Notes => "/work/notes",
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

    pub fn work_key(self) -> &'static str {
        self.page_path()
            .strip_prefix("/work/")
            .expect("work section")
    }

    fn known_empty(self, record: &Value) -> bool {
        let field = match self {
            Self::Children => &record["counts"]["children"],
            Self::Links => &record["counts"]["links"],
            Self::Notes => &record["counts"]["notes"],
            Self::Log => &record["counts"]["logs"],
            Self::OpenDecisions => &record["branch_counts"]["open_decisions"],
            Self::Decisions => &record["branch_counts"]["decisions"],
            Self::Files => &record["branch_counts"]["artifacts"],
            Self::History | Self::Timeline | Self::FlowEvents => return false,
        };
        field.as_u64() == Some(0)
    }

    fn operation(self) -> &'static str {
        match self {
            Self::Children => "task_list",
            Self::Decisions | Self::OpenDecisions => "task_decisions",
            Self::Files => "artifact_list",
            Self::Links => "task_links",
            Self::History => "task_history",
            Self::Notes | Self::Log | Self::Timeline | Self::FlowEvents => "timeline",
        }
    }

    async fn read(
        self,
        client: &impl Client,
        project: &str,
        id: &Value,
        cursor: Value,
        loaded: usize,
    ) -> Result<Value> {
        let mut args = json!({"project":project,"task":id,"limit":TASK_PAGE_SIZE});
        match self {
            Self::Children => {
                args["exclude_decisions"] = true.into();
                args["parent"] = args
                    .as_object_mut()
                    .expect("task arguments")
                    .remove("task")
                    .expect("task ID");
            }
            Self::OpenDecisions | Self::Decisions => {
                args["state"] = if self == Self::OpenDecisions {
                    "open"
                } else {
                    "any"
                }
                .into();
            }
            Self::Notes => args["event"] = json!(["note"]),
            Self::Log => args["event"] = json!(["log"]),
            Self::FlowEvents => args["groups"] = json!(["flows"]),
            Self::Timeline => args["descendants"] = true.into(),
            Self::Files | Self::Links | Self::History => {}
        }
        if !cursor.is_null() {
            args["cursor"] = cursor;
        }
        let args = into_arguments(args);
        if self == Self::FlowEvents {
            let scope = into_arguments(json!({"project":project,"task":id}));
            return read_pages(
                |args| validate::flow_events(client, &scope, args),
                args,
                self.rows(),
                loaded,
            )
            .await;
        }
        read_loaded(client, self.operation(), args, self.rows(), loaded).await
    }
}

async fn read_flow(client: &impl Client, args: &Map<String, Value>) -> Result<Value> {
    completed(
        client,
        "flow_status",
        args,
        &[
            "/checkpoint",
            "/next",
            "/wait/key",
            "/wait/reason",
            "/outcome",
            "/open_passes",
        ],
    )
    .await
}

async fn read_task(
    client: &impl Client,
    project: &str,
    id: &Value,
    tab: super::model::TaskTab,
    loaded: TaskPages,
) -> Result<Value> {
    use super::model::TaskTab;
    let args = into_arguments(json!({"project":project,"task":id}));
    let read_head = completed(
        client,
        "task_show",
        &args,
        &[
            "/title",
            "/desc",
            "/requirements",
            "/next",
            "/assignee",
            "/acceptance",
            "/evidence",
            "/working_revision",
            "/pr_url",
            "/position",
            "/reason",
            "/observed",
            "/expected",
            "/reproduction",
            "/location",
        ],
    );
    let (record, flow) = tokio::try_join!(read_head, read_flow(client, &args))?;
    let read = async |list: TaskList, pages| {
        if pages <= 1 && list.known_empty(&record) {
            return Ok(json!({"items":[],"unavailable":[]}));
        }
        list.read(client, project, id, Value::Null, pages).await
    };
    let tab = tab.for_record(&record, &flow);
    let links = if loaded.all_links {
        usize::MAX
    } else {
        loaded.links
    };
    let (page, work) = tokio::try_join!(read(tab.list(), loaded.active), async {
        if tab == TaskTab::Work {
            let (notes, children, links, history) = tokio::try_join!(
                read(TaskList::Notes, loaded.notes),
                read(TaskList::Children, loaded.children),
                read(TaskList::Links, links),
                read(TaskList::History, loaded.history),
            )?;
            Ok(json!({
                (TaskList::Notes.work_key()):notes,
                (TaskList::Children.work_key()):children,
                (TaskList::Links.work_key()):links,
                (TaskList::History.work_key()):history
            }))
        } else if loaded.all_links {
            Ok(json!({"links":read(TaskList::Links, links).await?}))
        } else {
            Ok(Value::Null)
        }
    })?;
    Ok(json!({"record":record,"flow":flow,"page":page,"work":work}))
}

#[derive(Default)]
pub(super) struct ReplayDepth {
    pub pages: usize,
    pub wanted: usize,
    pub restarted: bool,
}

impl ReplayDepth {
    pub fn new(wanted: usize, append: bool) -> Self {
        Self {
            wanted,
            pages: if append { wanted.saturating_sub(1) } else { 0 },
            restarted: false,
        }
    }

    pub fn restart(&mut self, stale: bool) -> bool {
        if !stale || self.restarted {
            return false;
        }
        self.pages = 0;
        self.restarted = true;
        true
    }

    pub fn complete(&self) -> bool {
        self.pages >= self.wanted
    }

    fn advance(&mut self, previous: Option<&Value>, next: &Value, kind: &str) -> Result<()> {
        ensure!(
            next.is_null() || previous != Some(next),
            "Non-advancing {kind} cursor"
        );
        self.pages += 1;
        Ok(())
    }
}

pub(super) fn stale_cursor(e: &anyhow::Error) -> bool {
    e.downcast_ref::<ServiceError>()
        .is_some_and(|e| e.code == Some(ErrorCode::CursorStale))
}

async fn continue_list(
    client: &impl Client,
    name: &str,
    mut args: Map<String, Value>,
    pages: usize,
) -> Result<Value> {
    let field = if name == "artifact_show" {
        "versions"
    } else {
        "items"
    };
    let mut rows = Vec::new();
    let mut unavailable = Vec::new();
    let mut depth = ReplayDepth::new(pages + 1, true);
    loop {
        let mut data = match client.call(name, args.clone()).await {
            Err(e) if args.contains_key("cursor") && depth.restart(stale_cursor(&e)) => {
                args.remove("cursor");
                rows.clear();
                unavailable.clear();
                continue;
            }
            result => result?,
        };
        if name == "task_list" {
            unavailable.extend(take_unavailable(&mut data));
        }
        if let Some(batch) = data[field].as_array_mut() {
            rows.append(batch);
        }
        let cursor = data["next_cursor"].take();
        depth.advance(args.get("cursor"), &cursor, "list")?;
        if cursor.is_null() || depth.complete() {
            return Ok(
                json!({field:rows,"unavailable":unavailable,"next_cursor":cursor,"restarted":depth.restarted,"pages":depth.pages}),
            );
        }
        args.insert("cursor".into(), cursor);
    }
}

async fn read_file(client: &impl Client, args: Map<String, Value>) -> Result<Value> {
    let owner = args
        .get("task")
        .filter(|task| task.is_string())
        .map(|task| into_arguments(json!({"project":args["project"],"task":task})));
    let (mut file, task) = tokio::try_join!(client.call("artifact_show", args), async {
        if let Some(owner) = owner {
            Ok(Some(
                completed(client, "task_show", &owner, &["/title"]).await?,
            ))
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
    client: &impl Client,
    tool: &str,
    args: Map<String, Value>,
    field: &str,
    loaded: usize,
) -> Result<Value> {
    read_pages(|args| client.call(tool, args), args, field, loaded).await
}

async fn read_pages<F: Future<Output = Result<Value>>>(
    read: impl Fn(Map<String, Value>) -> F,
    mut args: Map<String, Value>,
    field: &str,
    loaded: usize,
) -> Result<Value> {
    let mut depth = ReplayDepth::new(loaded, false);
    let mut data = read(args.clone()).await?;
    depth.advance(args.get("cursor"), &data["next_cursor"], "task")?;
    while !depth.complete() && !data["next_cursor"].is_null() {
        args.insert("cursor".into(), data["next_cursor"].take());
        let mut page = read(args.clone()).await?;
        let rows = page[field].as_array_mut().context("Missing task rows")?;
        data[field].as_array_mut().expect("task rows").append(rows);
        depth.advance(args.get("cursor"), &page["next_cursor"], "task")?;
        data["next_cursor"] = page["next_cursor"].take();
    }
    data["pages"] = depth.pages.into();
    Ok(data)
}

async fn decision(client: &impl Client, owner: Map<String, Value>) -> Result<Value> {
    let record = completed(
        client,
        "task_show",
        &owner,
        &["/options", "/answer", "/reason"],
    )
    .await?;
    ensure!(record["type"] == "decision", "Expected a decision");
    Ok(record)
}

pub(super) fn take_unavailable(data: &mut Value) -> Vec<Value> {
    std::mem::take(
        data["unavailable"]
            .as_array_mut()
            .expect("page availability"),
    )
}

async fn row_preview(
    client: &impl Client,
    args: Map<String, Value>,
    file: bool,
    flow: bool,
    blocked: bool,
    needs_input: bool,
) -> Result<Value> {
    use serde_json::json;

    let mut preview = if file {
        client.call("task_show", args.clone()).await?
    } else {
        completed(
            client,
            "task_show",
            &args,
            &[
                "/title",
                "/desc",
                "/next",
                "/assignee",
                "/options",
                "/answer",
            ],
        )
        .await?
    };
    ensure!(
        args.get("task") == preview.get("id")
            && (preview["project"].is_null() || args.get("project") == preview.get("project")),
        "Different task in preview response"
    );
    if file {
        return Ok(json!({"title":preview["title"]}));
    }
    if flow {
        preview["flow"] = read_flow(client, &args).await?;
    }
    if blocked {
        let mut history = args.clone();
        history.insert("event".into(), json!(["status"]));
        history.insert("limit".into(), 1.into());
        let page = client.call("timeline", history).await?;
        if let Some(event) = page["items"].get(0) {
            preview["reason"] = event.get("reason").unwrap_or(&event["description"]).clone();
            preview["blocked_at"] = event["recorded_at"].clone();
        }
    }
    if needs_input {
        preview["decisions"] = preview["branch_counts"]["open_decisions"].clone();
    }
    Ok(preview)
}

pub(super) async fn task_write_details(
    client: &impl Client,
    write: TaskWriteRequest,
    scope: Map<String, Value>,
) -> Result<TaskWriteDetails> {
    use TaskWriteRequest::Form;

    let record = if matches!(
        write,
        Form(TaskWrite::Edit | TaskWrite::Status | TaskWrite::Note)
    ) {
        completed(client, "task_show", &scope, &[]).await?
    } else {
        client.call("task_show", scope.clone()).await?
    };
    let project = &scope["project"];
    let mut details = TaskWriteDetails {
        record,
        ..TaskWriteDetails::default()
    };
    if matches!(write, Form(TaskWrite::Move | TaskWrite::Archive)) {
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
            if let Err(error) = client.call("flow_pass_assert_idle", scope.clone()).await {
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
        }
        TaskWriteRequest::Unlink => {
            let mut args = scope;
            args.insert("limit".into(), json!(LIST_LIMIT));
            let mut links = client.call("task_links", args).await?;
            details.next_cursor = links["next_cursor"].take();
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

async fn resolve_directory(client: &impl Client, directory: &str) -> Result<Resolution> {
    let response = client
        .call(
            "project_resolve",
            into_arguments(json!({"directory":directory})),
        )
        .await?;
    Ok(serde_json::from_value(response)?)
}

pub(super) async fn overview(
    client: &impl Client,
    needs_you: Option<NeedsRequest>,
) -> Result<Overview> {
    match read_overview(client, needs_you.clone(), None).await {
        Err(error) if needs_you.is_some() && stale_cursor(&error) => {
            read_overview(client, needs_you, None).await
        }
        result => result,
    }
}

async fn read_overview(
    client: &impl Client,
    mut needs_you: Option<NeedsRequest>,
    mut replayed: Option<(NeedsQuery, Value)>,
) -> Result<Overview> {
    use serde_json::json;

    let mut status = client
        .call(
            "project_status",
            into_arguments(json!({"all": true, "limit": OVERVIEW_LIMIT})),
        )
        .await?;
    if let Some(request) = &mut needs_you {
        let project = request.project.as_deref();
        let pages =
            futures_util::future::try_join_all(NEEDS_SECTIONS.iter().zip(request.pages).map(
                |(section, n)| {
                    let ready = replayed.take_if(|(query, _)| *query == section.query);
                    async move {
                        if let Some((_, page)) = ready {
                            return Ok(page);
                        }
                        needs_page(client, project, section.query, Value::Null, n).await
                    }
                },
            ))
            .await?;
        for (i, (section, mut page)) in NEEDS_SECTIONS.iter().zip(pages).enumerate() {
            status[section.key] = page["items"].take();
            status["needs_unavailable"][section.key] = page["unavailable"].take();
            status["needs_next"][section.key] = page["next_cursor"].take();
            request.pages[i] = page["pages"].as_u64().expect("served depth") as usize;
        }
    }
    Ok(Overview {
        resolution: None,
        status,
        needs: needs_you,
    })
}

pub(super) const MAX_EMPTY_PAGES: usize = 15;

pub(super) fn continue_empty(count: &mut usize) -> bool {
    *count += 1;
    *count < MAX_EMPTY_PAGES
}

async fn needs_page(
    client: &impl Client,
    project: Option<&str>,
    section: NeedsQuery,
    mut cursor: Value,
    wanted: usize,
) -> Result<Value> {
    let (name, mut args) = match section {
        NeedsQuery::Decisions => ("task_decisions", json!({"state":"open"})),
        NeedsQuery::Blocked => ("task_list", json!({"attention":"blocked"})),
        NeedsQuery::Waiting => ("flow_list", json!({"attention":"waiting"})),
        NeedsQuery::InProgress => (
            "task_list",
            json!({"root":true,"attention":"in_progress_roots","exclude_decisions":true}),
        ),
    };
    if let Some(project) = project {
        args["project"] = json!(project);
    } else {
        args["all"] = true.into();
        if section == NeedsQuery::Decisions {
            args["interleave"] = true.into();
        }
    }
    args["limit"] = NEEDS_LIMIT.into();
    // Only an extension can start a replay. Inside an overview all queues restart together.
    let extending = !cursor.is_null();
    let mut depth = ReplayDepth::new(wanted, extending);
    let mut rows = Vec::new();
    let mut unavailable = Vec::new();
    let mut empty = 0;
    loop {
        let mut fields = into_arguments(args.clone());
        if !cursor.is_null() {
            fields.insert("cursor".into(), cursor.clone());
        }
        let mut page = match client.call(name, fields).await {
            Err(e) if extending && depth.restart(stale_cursor(&e)) => {
                cursor = Value::Null;
                rows.clear();
                unavailable.clear();
                empty = 0;
                continue;
            }
            result => result?,
        };
        unavailable.extend(take_unavailable(&mut page));
        let mut batch = items(&mut page)?;
        if let Some(path) = project
            && section == NeedsQuery::Waiting
        {
            for row in &mut batch {
                row["project"] = json!(path);
            }
        }
        let next = page["next_cursor"].take();
        depth.advance(Some(&cursor), &next, "section")?;
        cursor = next;
        let added = !batch.is_empty();
        rows.append(&mut batch);
        if cursor.is_null() {
            break;
        }
        if depth.complete() && (added || !continue_empty(&mut empty)) {
            break;
        }
    }
    Ok(
        json!({"items":rows,"pages":depth.pages,"next_cursor":cursor,"restarted":depth.restarted,"unavailable":unavailable}),
    )
}

async fn transfer(
    client: &impl Client,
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
    transfer_file(&validate::Download(client), project, kind, args, &path).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_transfer::OperationClient;
    use serde_json::json;
    use std::sync::Mutex;

    fn mock_page(name: &str, id: &str, cursor: Value) -> Value {
        use crate::tui::tests::{flow_page, list_fixture, listed_link};
        let item = match name {
            "artifact_list" => json!({"name":id}),
            "flow_list" => json!({"task_id":id,"state":"waiting"}),
            "task_links" => listed_link("T", id, "block", "Lamp"),
            "timeline" => json!({"type":"note","event_id":id}),
            "artifact_show" => {
                return json!({"name":"report","project":"/a","source":"managed","path":"report","location":"report","revision":1,
                "versions":[{"revision":1,"source":"managed"}],"next_cursor":cursor});
            }
            _ => json!({"id":id}),
        };
        let page = json!({"items":[item],"next_cursor":cursor});
        let list = match name {
            "flow_list" => return flow_page(page),
            "task_links" => TaskList::Links,
            "task_list" => TaskList::Children,
            "task_decisions" => TaskList::Decisions,
            "artifact_list" => TaskList::Files,
            "timeline" => TaskList::Timeline,
            _ => panic!("unexpected fixture {name}"),
        };
        list_fixture(page, list, "/a")
    }

    #[derive(Clone)]
    struct Malformed;
    impl OperationClient for Malformed {
        async fn operation(&self, name: &str, _: Map<String, Value>) -> Result<Value> {
            Ok(match name {
                "task_show" => crate::tui::tests::task_detail(json!({"id":"T"}), "/a"),
                "flow_status" => {
                    json!({"state":"running","task_id":"T","project":"/a","revision":1,"open_passes":[],"budget":{"used":1,"cap":4}})
                }
                "task_list" => json!({"items":[{"id":"T"}],"unavailable":[]}),
                "project_status" => {
                    json!({"project":"/a","projects":[],"counts":{},"recent":[],"decisions_open":[]})
                }
                "artifact_show" => {
                    json!({"project":"/a","name":"report","revision":1,"path":"p","source":"managed","location":"p","versions":false})
                }
                _ => json!({}),
            })
        }
    }

    async fn worker_result(
        client: impl Client + Clone + Send + 'static,
        query: Query,
    ) -> Result<Reply> {
        let (send, requests) = mpsc::channel(1);
        let (replies, mut receive) = mpsc::channel(1);
        send.send((1, query)).await.unwrap();
        drop(send);
        worker_with(client, requests, replies).await;
        receive.recv().await.expect("worker must send a reply").1
    }

    #[derive(Clone)]
    struct Continued {
        field: &'static str,
        value: Value,
    }

    impl Continued {
        fn record(&self) -> Value {
            crate::tui::tests::task_detail(
                json!({
                    "id":"T","type":"decision","resolution":"open","options":[],"options_total":2,
                    "desc":"","status":"","continuations":self.cursors()
                }),
                "/a",
            )
        }

        fn cursors(&self) -> Value {
            json!([{"field":self.field,"encoding":"json","cursor":"part"}])
        }

        fn owner() -> Map<String, Value> {
            into_arguments(json!({"project":"/a","task":"T"}))
        }

        async fn rejects(&self, query: Query, expected: &str) {
            let error = worker_result(self.clone(), query)
                .await
                .err()
                .expect("worker forwarded a malformed record");
            assert!(error.to_string().contains(expected), "{error:#}");
        }
    }

    impl OperationClient for Continued {
        async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
            assert_eq!(args["task"], "T");
            assert_eq!(args["project"], "/a");
            Ok(match name {
                "task_show" => self.record(),
                "flow_status" => {
                    json!({"state":"running","task_id":"T","project":"/a","revision":1,
                    "open_passes":[],"continuations":self.cursors()})
                }
                "timeline" => json!({"items":[],"unavailable":[]}),
                "task_history" => json!({"events":[]}),
                "task_read" => {
                    assert_eq!(args["cursor"], "part");
                    json!({"text":self.value.to_string(),"eof":true})
                }
                other => panic!("unexpected operation {other}"),
            })
        }
    }

    #[tokio::test]
    async fn cached_replies_are_checked_even_without_continuations() {
        let client = Continued {
            field: "/desc",
            value: Value::Null,
        };
        let mut record =
            crate::tui::tests::task_detail(json!({"id":"T","type":"decision","options":[]}), "/a");
        record["desc"] = json!(42);
        client
            .rejects(
                Query::DecisionContext {
                    owner: Continued::owner(),
                    record,
                },
                "decision context",
            )
            .await;
        client
            .rejects(
                Query::History {
                    owner: Continued::owner(),
                    entry: json!({"type":"note","id":"wrong"}),
                },
                "history ID",
            )
            .await;
    }

    #[tokio::test]
    async fn completed_history_checks_replaced_event() {
        let client = Continued {
            field: "",
            value: json!({"type":"note","id":"wrong"}),
        };
        client
            .rejects(
                Query::History {
                    owner: Continued::owner(),
                    entry: json!({"id":1,"type":"note","continuations":client.cursors()}),
                },
                "history ID",
            )
            .await;
    }

    #[tokio::test]
    async fn completed_context_checks_description() {
        let client = Continued {
            field: "/desc",
            value: json!(42),
        };
        client
            .rejects(
                Query::DecisionContext {
                    owner: Continued::owner(),
                    record: client.record(),
                },
                "decision context",
            )
            .await;
    }

    #[tokio::test]
    async fn completed_decision_checks_option_types() {
        let client = Continued {
            field: "/options",
            value: json!([false]),
        };
        client
            .rejects(Query::Decision(Continued::owner()), "decision options")
            .await;
    }

    #[tokio::test]
    async fn completed_flow_checks_open_passes() {
        let client = Continued {
            field: "/open_passes",
            value: json!(false),
        };
        for query in [
            Query::RowPreview {
                args: Continued::owner(),
                file: false,
                flow: true,
                blocked: false,
                needs_input: false,
            },
            Query::Task {
                project: "/a".into(),
                id: json!("T"),
                tab: crate::tui::model::TaskTab::Flow,
                loaded: TaskPages::default(),
            },
        ] {
            client.rejects(query, "flow preview passes").await;
        }
    }

    #[tokio::test]
    async fn inspector_refresh_completes_editable_text() -> Result<()> {
        struct Edit;
        impl OperationClient for Edit {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                Ok(match name {
                    "task_show" => {
                        let mut row = crate::tui::tests::task_detail(
                            json!({"id":"T","revision":5,"type":"defect","title":"Updated"}),
                            "/a",
                        );
                        let mut cursors = vec![];
                        for field in [
                            "evidence",
                            "working_revision",
                            "pr_url",
                            "position",
                            "reason",
                            "observed",
                            "expected",
                            "reproduction",
                            "location",
                        ] {
                            row[field] = "x".repeat(4096).into();
                            cursors.push(json!({"field":format!("/{field}"),"cursor":field}));
                        }
                        row["continuations"] = cursors.into();
                        row
                    }
                    "task_read" => json!({"text":args["cursor"],"eof":true}),
                    "flow_status" => {
                        json!({"state":"absent","task_id":"T","project":"/a","open_passes":[],"revision":0})
                    }
                    "timeline" => json!({"items":[],"unavailable":[]}),
                    _ => panic!("{name}"),
                })
            }
        }
        let data = read_task(
            &Edit,
            "/a",
            &json!("T"),
            crate::tui::model::TaskTab::Timeline,
            TaskPages::default(),
        )
        .await?;
        let mut form = crate::tui::form::Form::for_task(
            TaskWrite::Edit,
            Continued::owner(),
            data["record"].clone(),
        )?;
        for key in ["reason", "observed", "expected", "reproduction", "location"] {
            assert_eq!(data["record"][key].as_str().unwrap().get(4096..), Some(key));
        }
        let fields = ["evidence", "working_revision", "pr_url", "position"];
        for field in fields {
            let editor = &mut form
                .fields
                .iter_mut()
                .find(|f| f.key == field)
                .unwrap()
                .input;
            editor.insert("!");
        }
        let args = form.arguments()?;
        for field in fields {
            assert_eq!(
                args[field].as_str().unwrap().get(4096..),
                Some(format!("{field}!").as_str())
            );
        }
        Ok(())
    }

    #[tokio::test]
    async fn completed_edit_checks_all_fields() {
        let client = Continued {
            field: "/status",
            value: json!(false),
        };
        for query in [
            Query::EditLatest(Continued::owner()),
            Query::TaskWriteDetails {
                write: TaskWriteRequest::Form(TaskWrite::Edit),
                scope: Continued::owner(),
            },
            Query::Operation {
                name: "task_show".into(),
                args: Continued::owner(),
                edit_fields: Some(&[]),
            },
        ] {
            client.rejects(query, "status").await;
        }
    }

    #[tokio::test]
    async fn decision_card_and_preview_complete_the_answer() -> Result<()> {
        struct Answer;
        impl OperationClient for Answer {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                Ok(match name {
                    "task_show" => crate::tui::tests::task_detail(
                        json!({"id":"T","type":"decision","resolution":"answered","answer":"a".repeat(4096),
                            "continuations":[{"field":"/answer","cursor":"tail"}]}),
                        "/a",
                    ),
                    "task_read" => {
                        assert_eq!(args["cursor"], "tail");
                        json!({"text":" finished","eof":true})
                    }
                    other => panic!("unexpected operation {other}"),
                })
            }
        }
        let card = decision(&Answer, Continued::owner()).await?;
        assert!(card["answer"].as_str().unwrap().ends_with(" finished"));
        let preview = row_preview(&Answer, Continued::owner(), false, false, false, false).await?;
        assert_eq!(preview["answer"], card["answer"]);
        Ok(())
    }

    #[tokio::test]
    async fn preview_reads_continued_decision_options() {
        let options = json!(["Golden lamp", "Blue globe".repeat(500)]);
        let client = Continued {
            field: "/options",
            value: options.clone(),
        };
        let Reply::Data(preview) = worker_result(
            client,
            Query::RowPreview {
                args: Continued::owner(),
                file: false,
                flow: false,
                blocked: false,
                needs_input: false,
            },
        )
        .await
        .unwrap() else {
            panic!("expected preview")
        };
        assert_eq!(preview["options"][0], "Golden lamp");
        assert_eq!(preview["options"], options);
    }

    async fn worker_error(query: Query) -> String {
        worker_result(Malformed, query)
            .await
            .err()
            .expect("worker forwarded malformed data")
            .to_string()
    }

    #[tokio::test]
    async fn worker_checks_each_operation_before_delivery() {
        for name in ["task_list", "unknown_operation"] {
            worker_error(Query::Operation {
                name: name.into(),
                args: Map::new(),
                edit_fields: None,
            })
            .await;
        }
        worker_error(Query::TaskPage {
            project: "/a".into(),
            id: json!("T"),
            list: TaskList::Children,
            cursor: Value::Null,
        })
        .await;
    }

    #[tokio::test]
    async fn worker_rejects_incomplete_preview_budget() {
        let message = worker_error(Query::RowPreview {
            args: into_arguments(json!({"task":"T","project":"/a"})),
            file: false,
            flow: true,
            blocked: false,
            needs_input: false,
        })
        .await;
        assert!(message.contains("budget"), "{message}");
    }

    #[tokio::test]
    async fn worker_rejects_incomplete_project_page() {
        worker_error(Query::ProjectPage("/a".into())).await;
    }

    #[tokio::test]
    async fn worker_rejects_invalid_artifact_versions() {
        worker_error(Query::FileDetails(Map::new())).await;
    }

    #[test]
    fn unrecognized_operations_cannot_skip_validation() {
        assert!(validate_operation("missing", &json!({})).is_err());
    }

    #[derive(Default)]
    struct DetailReads(Mutex<Vec<String>>);

    impl OperationClient for DetailReads {
        async fn operation(&self, name: &str, _: Map<String, Value>) -> Result<Value> {
            self.0.lock().unwrap().push(name.into());
            Ok(match name {
                "task_show" => crate::tui::tests::task_detail(
                    json!({"type":"decision","id":"D","revision":1,"resolution":"answered","answered_at":"2026-12-01T00:00:00Z","options_total":2}),
                    "/a",
                ),
                "task_decisions" => crate::tui::tests::list_fixture(
                    json!({"items":[{"id":"D","revision":1}]}),
                    TaskList::Decisions,
                    "/a",
                ),
                "task_list" => crate::tui::tests::list_fixture(
                    json!({"items":[{"id":"D","flow_state":"running"}]}),
                    TaskList::Children,
                    "/a",
                ),
                "flow_pass_assert_idle" => json!({}),
                "flow_list" => json!({"items":[],"unavailable":[]}),
                "task_history" => json!({"events":[]}),
                "task_links" => {
                    json!({"items":[{"edge":{"source":"D","target":"T","relation":"block"},"peer":{"id":"T","type":"task","title":"Light","status":"planned","archived":false,"ancestor_historical":false}}]})
                }
                _ => panic!("{name}"),
            })
        }
    }

    #[tokio::test]
    async fn listed_links_need_no_peer_reads() {
        let client = DetailReads::default();
        let page = TaskList::Links
            .read(&client, "/a", &json!("D"), Value::Null, 0)
            .await;
        assert_eq!(*client.0.lock().unwrap(), ["task_links"]);
        assert_eq!(page.unwrap()["items"][0]["peer"]["title"], "Light");
    }

    #[tokio::test]
    async fn answered_detail_needs_no_summary_read() {
        let client = DetailReads::default();
        let data = decision(&client, into_arguments(json!({"project":"/a","task":"D"})))
            .await
            .unwrap();
        assert_eq!(*client.0.lock().unwrap(), ["task_show"]);
        assert_eq!(data["options_total"], 2);
        assert_eq!(data["answered_at"], "2026-12-01T00:00:00Z");
    }

    async fn preflight_calls(write: TaskWrite) -> Vec<String> {
        let client = DetailReads::default();
        task_write_details(
            &client,
            TaskWriteRequest::Form(write),
            into_arguments(json!({"project":"/a","task":"D"})),
        )
        .await
        .unwrap();
        client.0.into_inner().unwrap()
    }

    #[tokio::test]
    async fn archive_needs_no_flow_scan() {
        assert_eq!(
            preflight_calls(TaskWrite::Archive).await,
            ["task_show", "task_list", "flow_pass_assert_idle"]
        );
    }

    #[tokio::test]
    async fn restore_needs_no_branch_or_history_scan() {
        assert_eq!(preflight_calls(TaskWrite::Restore).await, ["task_show"]);
    }

    #[tokio::test]
    async fn link_needs_only_the_source_task() {
        assert_eq!(preflight_calls(TaskWrite::Link).await, ["task_show"]);
    }

    #[tokio::test]
    async fn composite_reads_reject_missing_availability() {
        struct Client;
        impl OperationClient for Client {
            async fn operation(&self, _: &str, _: Map<String, Value>) -> Result<Value> {
                Ok(json!({"items":[]}))
            }
        }
        assert!(
            needs_page(&Client, None, NeedsQuery::Blocked, Value::Null, 1)
                .await
                .is_err()
        );
        assert!(
            needs_page(&Client, None, NeedsQuery::Waiting, Value::Null, 1)
                .await
                .is_err()
        );
        assert!(
            continue_list(&Client, "task_list", Map::new(), 1)
                .await
                .is_err()
        );
        assert!(
            read_loaded(&Client, "timeline", Map::new(), "items", 1)
                .await
                .is_err()
        );
    }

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
            let mut page = json!({field:[],"unavailable":[]});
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
    async fn needs_you_stops_after_fifteen_empty_pages() {
        struct Client(Mutex<usize>);
        impl OperationClient for Client {
            async fn operation(&self, _: &str, _: Map<String, Value>) -> Result<Value> {
                let mut count = self.0.lock().unwrap();
                *count += 1;
                Ok(json!({"items":[],"unavailable":[],"next_cursor":count.to_string()}))
            }
        }
        let client = Client(Mutex::new(0));
        let page = needs_page(&client, None, NeedsQuery::Decisions, Value::Null, 1)
            .await
            .unwrap();
        assert_eq!(*client.0.lock().unwrap(), 15);
        assert_eq!(page["next_cursor"], "15");
    }

    #[tokio::test]
    async fn second_stale_reply_discards_buffered_rows() {
        struct Client(Mutex<usize>);
        impl OperationClient for Client {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                let mut calls = self.0.lock().unwrap();
                *calls += 1;
                assert!(*calls <= 3);
                if args.contains_key("cursor") {
                    return Err(ServiceError {
                        code: Some(ErrorCode::CursorStale),
                        message: "changed".into(),
                        fix: "retry".into(),
                        detail: Value::Null,
                    }
                    .into());
                }
                Ok(mock_page(name, "uncommitted", json!("second")))
            }
        }
        for name in ["section", "task_list", "artifact_show"] {
            let client = Client(Mutex::new(0));
            let result = if name == "section" {
                needs_page(&client, None, NeedsQuery::Blocked, json!("old"), 2).await
            } else {
                continue_list(&client, name, into_arguments(json!({"cursor":"old"})), 1).await
            };
            assert_eq!(
                result
                    .unwrap_err()
                    .downcast_ref::<ServiceError>()
                    .unwrap()
                    .code,
                Some(ErrorCode::CursorStale)
            );
            assert_eq!(*client.0.lock().unwrap(), 3);
        }
    }
    #[tokio::test]
    async fn stale_picker_and_revision_pages_replay_once() {
        struct Client;
        impl OperationClient for Client {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                match args.get("cursor").and_then(Value::as_str) {
                    Some("stale") => Err(serde_json::from_value::<ServiceError>(
                        json!({"code":"cursor_stale","message":"changed","fix":"restart"}),
                    )
                    .unwrap()
                    .into()),
                    None => Ok(mock_page(name, "A", json!("new"))),
                    Some("new") => Ok(mock_page(name, "B", Value::Null)),
                    _ => panic!("unexpected cursor"),
                }
            }
        }
        for section in NEEDS_SECTIONS {
            let page = needs_page(&Client, None, section.query, json!("stale"), 2)
                .await
                .unwrap();
            assert_eq!(page["items"].as_array().unwrap().len(), 2);
            assert!(page["next_cursor"].is_null());
        }
        for name in ["task_list", "task_links", "artifact_show"] {
            let page = continue_list(&Client, name, into_arguments(json!({"cursor":"stale"})), 1)
                .await
                .unwrap();
            assert_eq!(page["pages"], 2);
            assert_eq!(page["restarted"], true);
            assert!(page["next_cursor"].is_null());
        }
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
    async fn restored_flow_event_must_still_be_an_event() {
        struct Parts;
        impl OperationClient for Parts {
            async fn operation(&self, name: &str, _: Map<String, Value>) -> Result<Value> {
                Ok(match name {
                    "timeline" => crate::tui::tests::list_fixture(
                        json!({"items":[{"type":"flow_pause","truncated":true,"cursor":"part"}]}),
                        TaskList::FlowEvents,
                        "/a",
                    ),
                    "task_read" => json!({"text":"[]"}),
                    _ => panic!("{name}"),
                })
            }
        }
        assert!(
            TaskList::FlowEvents
                .read(&Parts, "/a", &json!("T"), Value::Null, 0)
                .await
                .is_err()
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
                    ("timeline", None) => Ok(crate::tui::tests::list_fixture(
                        json!({"items":[{"type":"flow_pause","truncated":true,
                        "cursor":"first"}],"next_cursor":"older"}),
                        TaskList::FlowEvents,
                        "/work/Alpha",
                    )),
                    ("task_read", Some("first")) => Ok(
                        json!({"text":"{\"type\":\"flow_pause\",\"event_id\":\"1\",",
                        "next_cursor":"last"}),
                    ),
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
            json!({"type":"flow_pause","event_id":"1","checkpoint":"done"})
        );
        Ok(())
    }

    #[tokio::test]
    async fn inspector_initial_reads_respect_counts() -> Result<()> {
        use crate::tui::model::TaskTab::*;
        #[derive(Default)]
        struct Reads {
            populated: bool,
            children: Option<u64>,
            child_total: u64,
            calls: Mutex<Vec<String>>,
        }
        impl OperationClient for Reads {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                self.calls.lock().unwrap().push(name.to_owned());
                crate::operations::lookup(name)?.validate(&args)?;
                Ok(match name {
                    "task_show" => {
                        let n = u64::from(self.populated);
                        let mut counts =
                            json!({"logs":n,"links":n,"notes":n,"child_total":self.child_total});
                        if let Some(children) = self.children {
                            counts["children"] = children.into();
                        }
                        crate::tui::tests::task_detail(
                            json!({"id":"T","counts":counts,
                            "branch_counts":{"open_decisions":n,"decisions":n,"artifacts":n}}),
                            "/a",
                        )
                    }
                    "flow_status" => json!({"state":"running","revision":1,"open_passes":[]}),
                    "task_history" => json!({"events":[]}),
                    "task_list" => {
                        assert_eq!(args["parent"], "T");
                        assert_eq!(args["exclude_decisions"], true);
                        mock_page(name, "C", Value::Null)
                    }
                    _ if self.populated => mock_page(name, "A", Value::Null),
                    _ => json!({"items":[],"unavailable":[]}),
                })
            }
        }
        for (populated, children, child_total) in [
            (false, Some(0), 0),
            (true, Some(1), 1),
            (true, Some(1), 0),
            (true, None, 0),
        ] {
            let client = Reads {
                populated,
                children,
                child_total,
                ..Reads::default()
            };
            for (tab, expected) in [
                (Work, 3),
                (Decisions, 2),
                (Files, 2),
                (Log, 2),
                (Timeline, 3),
                (Flow, 3),
            ] {
                let expected = if populated {
                    if tab == Work { 7 } else { 3 }
                } else {
                    expected
                };
                let data = read_task(&client, "/a", &json!("T"), tab, TaskPages::default()).await?;
                validate::validate_task(&data, tab.list())?;
                if tab == Work {
                    let items = &data["work"]["children"]["items"];
                    if populated {
                        assert_eq!(
                            items[0]["id"], "C",
                            "children={children:?} child_total={child_total}"
                        );
                    } else {
                        assert_eq!(items, &json!([]));
                    }
                }
                assert_eq!(
                    data["page"]["items"].as_array().unwrap().len(),
                    usize::from(populated)
                );
                let calls = std::mem::take(&mut *client.calls.lock().unwrap());
                assert_eq!(calls.len(), expected, "{tab:?} {calls:?}");
            }
        }
        Ok(())
    }

    #[tokio::test]
    async fn inspector_replays_pages_even_when_row_sizes_change() -> Result<()> {
        struct History;
        impl OperationClient for History {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                assert_eq!(name, "task_history");
                let start = match args.get("cursor").and_then(Value::as_str) {
                    None => 1,
                    Some("second") => 17,
                    _ => panic!("unexpected cursor"),
                };
                let events = (start..start + 16)
                    .map(|id| json!({"id":id,"type":"note"}))
                    .collect::<Vec<_>>();
                Ok(json!({"events":events,"next_cursor":if start == 1 {"second"} else {"third"}}))
            }
        }
        let data = TaskList::History
            .read(&History, "/a", &json!("T"), Value::Null, 2)
            .await?;
        assert_eq!(data["next_cursor"], "third");
        assert_eq!(data["events"][31]["id"], 32);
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
                    Ok(json!({"items":[crate::tui::tests::listed_link("T1","T2","block","Lamp")]}))
                } else if name == "task_history" {
                    Ok(json!({"events":[{"id":1,"type":"note"}],"next_cursor":null}))
                } else {
                    Ok(mock_page(
                        name,
                        "A",
                        if cursor.is_some() {
                            Value::Null
                        } else {
                            json!("more")
                        },
                    ))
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
            TaskList::Notes,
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
        assert_eq!(calls[0][1]["exclude_decisions"], true);
        assert_eq!(calls[7][1]["event"], json!(["note"]));
        assert_eq!(calls[1][1]["state"], "open");
        assert_eq!(calls[4][0], "timeline");
        assert_eq!(calls[4][1]["event"], json!(["log"]));
        assert_eq!(calls[5][1]["groups"], json!(["flows"]));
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
                if name == "timeline" {
                    let search = crate::search::memory_tests::Memory::new(
                        std::sync::Weak::<crate::ledger::Ledger>::new(),
                        String::new(),
                    );
                    return self.0.execute_operation(
                        crate::operations::lookup(name)?,
                        args,
                        &search,
                    );
                }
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
        client.operation("task_note",into_arguments(json!({"project":project,"task":root["id"],"text":"Test the beacon","author":owner}))).await?;
        let notes = TaskList::Notes
            .read(&client, &project, &root["id"], Value::Null, 0)
            .await?;
        assert_eq!(notes["items"][0]["text"], "Test the beacon");
        let archive = task_write_details(
            &client,
            TaskWriteRequest::Form(TaskWrite::Archive),
            scope.clone(),
        )
        .await?;
        assert_eq!(archive.branch.len(), 2);
        assert_eq!(archive.record["branch_counts"]["tasks"], 2);
        assert_eq!(
            archive.passes,
            vec![json!({"key":"lens-check","task_id":child["id"]})]
        );
        for task in [&root, &child] {
            assert!(
                archive
                    .branch
                    .iter()
                    .any(|row| row["id"] == task["id"] && row["flow_state"] == "running")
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
        )
        .await?;
        let archive = &restore.record["archive"];
        assert_eq!(restore.record["branch_counts"]["tasks"], 1);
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
    async fn overview_reads_one_page_per_section() {
        struct Client(Mutex<Vec<Value>>);
        impl OperationClient for Client {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                self.0.lock().unwrap().push(json!([name, args]));
                if name == "project_status" {
                    return Ok(crate::tui::tests::workspace_status(12));
                }
                assert_eq!(args["limit"], 10);
                assert_eq!(args["all"], true);
                if name == "task_decisions" {
                    assert_eq!(args["interleave"], true);
                }
                Ok(mock_page(name, "A", json!("next")))
            }
        }
        let client = Client(Mutex::new(vec![]));
        let data = overview(
            &client,
            Some(NeedsRequest {
                project: None,
                pages: [1; 4],
            }),
        )
        .await
        .unwrap();
        assert_eq!(
            data.status["needs_next"],
            json!({"decisions_open":"next","blocked":"next","waiting":"next","in_progress_roots":"next"})
        );
        assert_eq!(client.0.lock().unwrap().len(), 5);
    }
}
