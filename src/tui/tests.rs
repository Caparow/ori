// Keep each test with the view or state it asserts on; refresh_tests holds refresh, paging and buffering behaviour.
use super::animation::Animation;
use super::{
    app::{ProjectSegment, Start, View},
    service::{EditLatest, Overview, Query, Reply, TaskWriteDetails, TaskWriteRequest},
    *,
};
use crate::operations;
use crate::tui::form::FormKind;
use crossterm::event::{KeyEventState, MouseEvent, MouseEventKind};
use ratatui::{backend::TestBackend, layout::Rect, style::Style};
use serde_json::{Value, json};

const PROJECT: &str = "/work/Alpha";

/// The fixture spelling of a hint: `BackEsc` is `back-esc`.
fn fixture_id(id: bindings::HintId) -> String {
    let mut name = String::new();
    for letter in format!("{id:?}").chars() {
        if letter.is_uppercase() && !name.is_empty() {
            name.push('-');
        }
        name.extend(letter.to_lowercase());
    }
    name
}

fn fill(row: &mut Value, fields: Value) {
    if let Some(row) = row.as_object_mut() {
        for (key, value) in fields.as_object().unwrap() {
            row.entry(key).or_insert_with(|| value.clone());
        }
    }
}

fn task_fields(row: &mut Value, project: &str, kind: &str) {
    fill(
        row,
        json!({"project":project,"title":"","type":kind,"tags":[],"status":"planned","revision":1,"archived":false}),
    );
}

fn task_summary(row: &mut Value, project: &str) {
    task_fields(row, project, "task");
    fill(
        row,
        json!({"context":false,"needs_input":false,"has_children":false,"child_done":0,"child_total":0}),
    );
}

fn root_ref(row: &mut Value) {
    let root = json!({"id":row["id"],"title":row["title"]});
    fill(row, json!({"root":root}));
    fill(&mut row["root"], root);
}

fn decision_fields(row: &mut Value, project: &str) {
    task_fields(row, project, "decision");
    root_ref(row);
    let total = row["options"].as_array().map_or(0, Vec::len);
    let previews = row["options"]
        .as_array()
        .into_iter()
        .flatten()
        .take(20)
        .map(|label| json!({"label":label,"truncated":false}))
        .collect::<Vec<_>>();
    fill(
        row,
        json!({"free_response":previews.is_empty(),"options_total":total,"option_previews":previews,"desc_truncated":false,"answer_truncated":false,"ancestor_historical":false}),
    );
    row.as_object_mut().unwrap().remove("options");
}

pub(super) fn task_detail(mut row: Value, project: &str) -> Value {
    if !row.is_object() {
        return row;
    }
    let decision =
        row["type"] == "decision" || row["options"].is_array() || row["resolution"].is_string();
    task_fields(
        &mut row,
        project,
        if decision { "decision" } else { "task" },
    );
    root_ref(&mut row);
    if decision {
        let total = row["options"].as_array().map_or(0, Vec::len);
        fill(&mut row, json!({"options_total":total}));
    }
    if row["parent"].is_string() && row["parent_title"].is_string() && row["ancestors"].is_null() {
        let mut path = Vec::new();
        if row["root"]["id"] != row["parent"] {
            path.push(row["root"].clone());
        }
        path.push(json!({"id":row["parent"],"title":row["parent_title"]}));
        row["ancestors"] = json!(path);
    }
    fill(
        &mut row,
        json!({"historical":false,"needs_input":false,"ancestors":[],"ancestors_omitted":0,"counts":{},"branch_counts":{}}),
    );
    ancestor_fields(&mut row);
    fill(
        &mut row["counts"],
        json!({"logs":0,"links":0,"artifacts":0,"notes":0,"child_done":0,"child_total":0,"decisions":0}),
    );
    fill(
        &mut row["branch_counts"],
        json!({"tasks":1,"open_decisions":0,"decisions":0,"artifacts":0}),
    );
    if row["archived"] == true && row["parent"].is_null() {
        fill(
            &mut row,
            json!({"archive":{"disposition":"completed","previous_status":"planned"}}),
        );
    }
    row
}

fn availability(rows: &mut Value) {
    for row in rows.as_array_mut().into_iter().flatten() {
        if !row["error"].is_object() {
            row["error"] = json!({"message":row["error"].as_str().unwrap_or("Unavailable")});
        }
        fill(&mut row["error"], json!({"fix":"Retry."}));
    }
}

pub(super) fn tasks_reply(page: Value) -> Reply {
    Reply::Data(list_fixture(page, service::TaskList::Children, PROJECT))
}

fn decision_reply(row: Value) -> Reply {
    Reply::Data(task_detail(row, PROJECT))
}

fn write_reply(details: TaskWriteDetails) -> Reply {
    Reply::TaskWriteDetails(task_write_fixture(details, PROJECT))
}

fn page_fixture(mut page: Value) -> Value {
    if page["items"].is_array() {
        fill(&mut page, json!({"unavailable":[]}));
        availability(&mut page["unavailable"]);
    }
    page
}

fn page_reply(items: Value) -> Reply {
    Reply::Data(page_fixture(json!({"items":items})))
}

fn ancestor_fields(row: &mut Value) {
    for ancestor in row["ancestors"].as_array_mut().into_iter().flatten() {
        fill(ancestor, json!({"id":"parent","title":""}));
    }
}

fn flow_summary(row: &mut Value) {
    fill(
        row,
        json!({"task_id":row["id"],"title":"","revision":1,"ancestors":[],"ancestors_omitted":0}),
    );
    ancestor_fields(row);
}

pub(super) fn flow_page(mut page: Value) -> Value {
    for row in page["items"].as_array_mut().into_iter().flatten() {
        flow_summary(row);
    }
    page_fixture(page)
}

pub(super) fn list_fixture(mut page: Value, list: service::TaskList, project: &str) -> Value {
    use service::TaskList;
    if list != TaskList::Links {
        page = page_fixture(page);
    }
    if page["items"].is_array() {
        for row in page["items"].as_array_mut().unwrap() {
            match list {
                TaskList::Files => {
                    fill(
                        row,
                        json!({"project":project,"source":"managed","path":"","location":"","revision":1}),
                    );
                    let source = row["source"].clone();
                    for version in row["versions"].as_array_mut().into_iter().flatten() {
                        fill(version, json!({"source":source}));
                    }
                }
                TaskList::Children => task_summary(row, project),
                TaskList::Decisions | TaskList::OpenDecisions => decision_fields(row, project),
                TaskList::Notes | TaskList::FlowEvents => fill(
                    row,
                    json!({"event_id":"1","type":if list==TaskList::Notes {"note"} else {"flow"}}),
                ),
                _ => {}
            }
        }
    }
    page
}

fn section_fixture(status: &mut Value, project: &str) {
    for section in model::NEEDS_SECTIONS {
        if status[section.key].is_null() {
            status[section.key] = json!([]);
        }
        let unavailable = &mut status["needs_unavailable"][section.key];
        if unavailable.is_null() {
            *unavailable = json!([]);
        }
        availability(unavailable);
        for row in status[section.key].as_array_mut().into_iter().flatten() {
            match section.query {
                model::NeedsQuery::Decisions => decision_fields(row, project),
                model::NeedsQuery::Blocked | model::NeedsQuery::InProgress => {
                    task_summary(row, project)
                }
                model::NeedsQuery::Waiting => flow_summary(row),
            }
        }
    }
}

fn task_write_fixture(mut details: TaskWriteDetails, project: &str) -> TaskWriteDetails {
    details.record = task_detail(details.record, project);
    for row in &mut details.branch {
        task_summary(row, project);
    }
    details
}

fn fixture_data(query: &Query, mut data: Value, project: &str) -> Value {
    use service::TaskList;
    match query {
        Query::Task { tab, project, .. } => {
            data["record"] = task_detail(data["record"].take(), project);
            if tab.list() == TaskList::OpenDecisions {
                fill(&mut data, json!({"page":{"items":[]}}));
            }
            data["page"] = list_fixture(data["page"].take(), tab.list(), project);
            for (field, list) in [
                ("children", TaskList::Children),
                ("notes", TaskList::Notes),
                ("links", TaskList::Links),
            ] {
                if data["work"][field].is_object() {
                    data["work"][field] = list_fixture(data["work"][field].take(), list, project);
                }
            }
            data
        }
        Query::TaskPage { list, project, .. } => list_fixture(data, *list, project),
        Query::Needs {
            request, section, ..
        } => {
            fill(&mut data, json!({"pages": request.pages[section.index()]}));
            match section {
                model::NeedsQuery::Decisions => list_fixture(data, TaskList::Decisions, project),
                model::NeedsQuery::Waiting => flow_page(data),
                _ => list_fixture(data, TaskList::Children, project),
            }
        }
        Query::Decision(_) => task_detail(data, project),
        Query::Operation { name, .. } if name == "search_query" => search_page(data),
        _ => {
            let name = match query {
                Query::Operation { name, .. } => name.as_str(),
                Query::Continue { name, .. } => name,
                _ => "",
            };
            match name {
                "task_show" => task_detail(data, project),
                "task_list" => list_fixture(data, TaskList::Children, project),
                "task_decisions" => list_fixture(data, TaskList::Decisions, project),
                "artifact_list" => list_fixture(data, TaskList::Files, project),
                "flow_list" => flow_page(data),
                _ => page_fixture(data),
            }
        }
    }
}

pub(super) fn workspace_status(open_decisions: u64) -> Value {
    status_fixture(
        json!({"projects":[],"counts":{"open_decisions":open_decisions,"attention":open_decisions,"blocked":0}}),
    )
}

fn status_fixture(mut status: Value) -> Value {
    fill(&mut status, json!({"decisions_open":[],"recent":[]}));
    status
}

fn project_row(project: &str) -> Value {
    json!({"project":project,"open_tasks":0,"open_decisions":0,"blocked":0,"attention":0})
}

fn empty_project_overview(app: &mut App) {
    overview_reply(
        app,
        json!({"projects":[project_row(PROJECT)],"counts":{"attention":0,"open_decisions":0,"blocked":0}}),
        vec![],
    );
}

fn overview_reply(app: &mut App, status: Value, flows: Vec<Value>) {
    let root = match &app.requests.last().expect("overview request").1 {
        Query::Overview {
            directory: Some(path),
            ..
        } => status["projects"].as_array().and_then(|rows| {
            rows.iter()
                .find_map(|row| row["project"].as_str().filter(|p| Path::new(p) == path))
        }),
        _ => None,
    }
    .map(str::to_owned);
    launch_reply(
        app,
        status,
        flows,
        Ok(service::Resolution {
            registered: root.is_some(),
            root,
        }),
    );
}

fn launch_reply(
    app: &mut App,
    mut status: Value,
    flows: Vec<Value>,
    resolution: anyhow::Result<service::Resolution>,
) {
    let (id, query) = app.requests.pop().expect("overview request");
    let Query::Overview {
        directory,
        needs_you,
    } = query
    else {
        panic!("expected overview")
    };
    if needs_you.is_some() && status["in_progress_roots"].is_null() {
        status["in_progress_roots"] = json!([]);
    }
    let fill_flow_states = |scope: &mut Value| {
        if scope["flow_states"].is_null() {
            for flow in &flows {
                if scope["project"].is_null() || scope["project"] == flow["project"] {
                    let state = flow["state"].as_str().unwrap();
                    let count = &mut scope["flow_states"][state];
                    *count = json!(count.as_u64().unwrap_or(0) + 1);
                }
            }
        }
    };
    fill_flow_states(&mut status);
    for row in status["projects"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .filter(|row| row["error"].is_null())
    {
        fill_flow_states(row);
        for field in [
            "open_tasks",
            "open_decisions",
            "answered_decisions",
            "all_decisions",
            "blocked",
            "attention",
        ] {
            if row[field].is_null() {
                row[field] = json!(0);
            }
        }
    }
    if let Some(projects) = status["projects"].as_array() {
        let active = projects
            .iter()
            .filter(|row| {
                row["error"].is_null()
                    && (row["open_tasks"].as_u64().unwrap() > 0
                        || ["running", "waiting", "paused"]
                            .iter()
                            .any(|state| row["flow_states"][state].as_u64().is_some_and(|n| n > 0)))
            })
            .count();
        let counts = json!({"projects":projects.len(),"active_projects":active});
        fill(&mut status["counts"], counts);
    }
    if status["waiting"].is_null() {
        status["waiting"] = json!(
            flows
                .iter()
                .filter(|f| f["state"] == "waiting")
                .collect::<Vec<_>>()
        );
    }
    if let Some(needs) = &needs_you {
        section_fixture(&mut status, needs.project.as_deref().unwrap_or(PROJECT));
    }
    app.accept(
        id,
        service::validate::validate_reply(Reply::Overview(Overview {
            status,
            needs: needs_you,
            resolution: directory.map(|_| resolution),
        })),
    );
}

pub(super) fn ready() -> App {
    let mut app = App::new(Start::Project(PROJECT.into()), jiff::tz::TimeZone::UTC);
    overview_reply(
        &mut app,
        json!({
            "projects": [{"project": PROJECT,"attention":0}, {"project": "/work/Beta","attention":0}],
            "counts": {"attention":0,"open_decisions": 0, "blocked": 0},
        }),
        vec![],
    );
    respond(
        &mut app,
        json!({"items":[{"parent":null,"id":"T1","title":"Inspect source","branch_counts":{"tasks":1},"revision":4,"status":"in-progress"}],"next_cursor":null}),
    );
    app.changed(changes::Update::Online);
    app.requests.clear();
    app
}

fn project_flows(items: Value) -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Char('5'));
    respond(&mut app, json!({"items":items}));
    app
}

fn preview_flow(app: &mut App, flow: Value) {
    preview_flow_reply(app, json!({"flow":flow}));
}

fn preview_flow_reply(app: &mut App, data: Value) {
    app.request_page_details();
    let (id, query) = app.requests.pop().unwrap();
    assert!(matches!(query, Query::RowPreview { flow: true, .. }));
    app.accept(id, Ok(Reply::Data(data)));
}

fn flow_app(state: &str, status: &str) -> App {
    let mut app = ready();
    app.rows = vec![
        json!({"project":PROJECT,"id":"T0","title":"Selected row","status":"planned"}),
        json!({"project":PROJECT,"id":"T1","title":"Inspect source","status":status,"flow_state":state}),
    ];
    app
}

fn search_page(mut data: Value) -> Value {
    for hit in data["items"].as_array_mut().into_iter().flatten() {
        if hit["artifact"].is_string() && hit["field"] != "log" {
            fill(hit, json!({"source":"stored"}));
        }
        fill(hit, json!({"field":"note"}));
    }
    if data["unavailable_count"].is_null() {
        data["unavailable_count"] = json!(0);
    }
    data
}

// Most UI tests inject the worker's assembled reply directly.
fn page_response(name: &str, data: Value) -> anyhow::Result<Reply> {
    service::validate_operation(name, &data)?;
    Ok(Reply::Data(data))
}

fn fixture_reply(query: &Query, data: Value) -> anyhow::Result<Reply> {
    match query {
        Query::Operation { name, .. } if name == "task_history" && data["items"].is_array() => {
            return page_response("timeline", data);
        }
        Query::Operation { name, .. }
            if matches!(
                name.as_str(),
                "timeline"
                    | "task_history"
                    | "task_list"
                    | "task_decisions"
                    | "flow_list"
                    | "artifact_list"
                    | "search_query"
                    | "task_show"
            ) =>
        {
            return page_response(name, data);
        }
        Query::Continue { name, .. } if *name != "artifact_show" => {
            return page_response(name, data);
        }
        Query::TaskTags(_) => return page_response("task_tags", data),
        Query::Task { tab, .. } => service::validate::validate_task(&data, tab.list())?,
        Query::TaskPage { list, .. } => service::validate::validate_page(&data, *list)?,
        Query::Decision(_) => return page_response("task_show", data),
        _ => {}
    }
    Ok(Reply::Data(data))
}

fn respond(app: &mut App, data: Value) {
    let (id, query) = app.requests.pop().unwrap();
    let data = fixture_data(&query, data, app.loc.project.as_deref().unwrap_or(PROJECT));
    app.accept(id, fixture_reply(&query, data));
}

fn take_task_write(app: &mut App, expected: form::TaskWrite) -> (u64, Value) {
    let (id, query) = app.requests.pop().expect("task write preflight");
    let Query::TaskWriteDetails {
        write: TaskWriteRequest::Form(write),
        scope,
        ..
    } = query
    else {
        panic!("expected task write preflight");
    };
    assert!(write == expected);
    (id, Value::Object(scope))
}

fn respond_to_task_write(app: &mut App, write: form::TaskWrite, details: TaskWriteDetails) {
    let (id, _) = take_task_write(app, write);
    app.accept(
        id,
        Ok(Reply::TaskWriteDetails(task_write_fixture(
            details,
            app.loc.project.as_deref().unwrap_or(PROJECT),
        ))),
    );
}

fn respond_to_link_choices(app: &mut App, record: Value, links: Vec<Value>) {
    let (id, query) = app.requests.pop().expect("link choices request");
    assert!(matches!(
        query,
        Query::TaskWriteDetails {
            write: TaskWriteRequest::Unlink,
            ..
        }
    ));
    app.accept(
        id,
        Ok(write_reply(TaskWriteDetails {
            record,
            links,
            ..TaskWriteDetails::default()
        })),
    );
}

fn respond_to_edit(app: &mut App, record: Value) {
    respond_to_task_write(
        app,
        form::TaskWrite::Edit,
        TaskWriteDetails {
            record,
            ..TaskWriteDetails::default()
        },
    );
}

fn empty_pages_until_manual_read(app: &mut App, operation: &str, mut page: Value) {
    for index in 0..15 {
        let [(_, Query::Operation { name, args, .. })] = app.requests.as_slice() else {
            panic!("expected one {operation} request at page {index}")
        };
        assert_eq!(name, operation);
        if index > 0 {
            assert_eq!(args["cursor"], index.to_string());
        }
        page["next_cursor"] = json!((index + 1).to_string());
        respond(app, page.clone());
    }
    assert!(app.requests.is_empty());
}

fn pending_operation<'a>(app: &'a App, expected: &str) -> &'a serde_json::Map<String, Value> {
    let [(_, Query::Operation { name, args, .. })] = app.requests.as_slice() else {
        panic!("expected one {expected} request")
    };
    assert_eq!(name, expected);
    args
}

fn take_tool(app: &mut App, expected: &str) -> (u64, Value) {
    let (id, query) = app.requests.pop().unwrap();
    let (name, args) = match query {
        Query::Operation { name, args, .. } => (name, args),
        Query::Decision(args) => ("task_show".into(), args),
        _ => panic!("expected {expected}"),
    };
    assert_eq!(name, expected);
    (id, Value::Object(args))
}

fn take_settings(app: &mut App) -> u64 {
    let (id, query) = app.requests.pop().expect("settings request");
    assert!(matches!(query, Query::Settings));
    id
}

fn settings(app: &mut App, semantic_search: bool, semantic_fix: Option<&str>) {
    let id = take_settings(app);
    app.accept(
        id,
        Ok(Reply::Settings(service::Settings {
            semantic_search,
            semantic_fix: semantic_fix.map(str::to_owned),
        })),
    );
}

fn wrapped_read_error() -> String {
    format!("Read failed. {}", "Permission denied. ".repeat(16))
}

fn service_failure(code: &str, message: &str) -> anyhow::Error {
    serde_json::from_value::<service::ServiceError>(json!({
        "code":code,"message":message,"fix":"Check the request."
    }))
    .unwrap()
    .into()
}

fn timeline_reply(row: Value) -> App {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[row]}));
    app
}

pub(super) fn listed_link(
    source: &str,
    target: impl AsRef<str>,
    relation: &str,
    title: &str,
) -> Value {
    let target = target.as_ref();
    let peer = if target == "T1" { source } else { target };
    json!({"edge":{"source":source,"target":target,"relation":relation},
        "peer":{"id":peer,"title":title,"type":"task","status":"planned","archived":false,"ancestor_historical":false}})
}

fn duplicate_link() -> Value {
    json!({"type":"task_link","task_id":"BCN-T-33","link":{"source":"BCN-T-8","target":"BCN-T-33","relation":"duplicate"},"author":{"kind":"owner"},"recorded_at":"2026-12-17T12:00:00Z"})
}

const UNREADABLE: [(&str, &str); 3] = [
    ("garbage", "file is not a database"),
    ("locked", "Permission denied"),
    ("moved", "the project folder is missing"),
];

fn workspace_with_unreadable_projects(unreadable: usize) -> App {
    let mut app = App::new(Start::Workspace, jiff::tz::TimeZone::UTC);
    let mut projects = vec![json!({"project":PROJECT,"key":"ALP","attention":9})];
    for (name, cause) in UNREADABLE.iter().take(unreadable) {
        let project = format!("/work/{name}");
        let error = crate::error::OriError::project_missing(&project, cause);
        projects.push(json!({"project":project,"error":error}));
    }
    let blocked = (1..=9)
        .map(|n| json!({"id":format!("ALP-T-{n}"),"project":PROJECT,"title":format!("Blocked work {n}"),"status":"blocked"}))
        .collect::<Vec<_>>();
    overview_reply(
        &mut app,
        json!({"projects":projects,"counts":{"attention":9,"open_decisions":0,"blocked":9},"blocked":blocked}),
        vec![],
    );
    app
}

struct ReviewClient;

impl crate::client_transfer::OperationClient for ReviewClient {
    async fn operation(
        &self,
        name: &str,
        _args: serde_json::Map<String, Value>,
    ) -> anyhow::Result<Value> {
        Ok(match name {
            "project_status" => workspace_status(0),
            "task_show" => task_detail(
                json!({"id":"T1","title":"Inspect source","project":PROJECT,"revision":4}),
                PROJECT,
            ),
            "task_list" if _args.contains_key("all") => panic!("unexpected workspace task_list"),
            "task_list" | "flow_list" => json!({"items":[],"next_cursor":null,"unavailable":[]}),
            "flow_pass_assert_idle" => {
                return Err(service::ServiceError {
                    code: Some(crate::error::ErrorCode::OpenPasses),
                    message: "unfinished passes".into(),
                    fix: String::new(),
                    detail: json!({"passes":[{"key":"first","task_id":"T1"}],"total":4}),
                }
                .into());
            }
            _ => panic!("{name}"),
        })
    }
}

fn press(app: &mut App, code: KeyCode) {
    event(
        app,
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        &vec![],
    )
    .unwrap();
}

fn control(app: &mut App, c: char) {
    event(
        app,
        Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)),
        &vec![],
    )
    .unwrap();
}

fn paste(app: &mut App, value: &str) {
    event(app, Event::Paste(value.into()), &vec![]).unwrap();
}

fn mouse(app: &mut App, hits: &Hits, rect: Rect, kind: MouseEventKind) {
    event(
        app,
        Event::Mouse(MouseEvent {
            kind,
            column: rect.x,
            row: rect.y,
            modifiers: KeyModifiers::NONE,
        }),
        hits,
    )
    .unwrap();
}

fn find(app: &mut App, query: &str) {
    press(app, KeyCode::Char('/'));
    settings(app, true, None);
    respond(app, json!({"items":[]}));
    paste(app, query);
    app.request_search();
}

fn selected_inspector(page: Option<Value>) -> (App, Value) {
    let mut app = ready();
    let record = app.selected();
    app.open().unwrap();
    let mut reply = json!({"record":record});
    if let Some(page) = page {
        reply["page"] = page;
    }
    respond(&mut app, reply);
    (app, record)
}

fn empty_timeline() -> App {
    let mut app = ready();
    app.activate(Command::Navigate(Navigation::Timeline))
        .unwrap();
    respond(&mut app, json!({"items":[]}));
    app
}

fn paged_timeline(app: &mut App) {
    press(app, KeyCode::Char('3'));
    respond(
        app,
        json!({"items":[burst_events(11)[0]],"next_cursor":"next"}),
    );
}

fn workspace_task_filter(app: &mut App) {
    press(app, KeyCode::Char('p'));
    press(app, KeyCode::Char('4'));
    respond(app, json!({"items":[]}));
    press(app, KeyCode::Char('f'));
}

fn edit_selected(app: &mut App) {
    let record = app.selected();
    press(app, KeyCode::Enter);
    respond(app, json!({"record":record,"page":{"items":[]}}));
    press(app, KeyCode::Char('e'));
}

fn edit_form(app: &mut App) -> Value {
    let record = app.selected();
    edit_selected(app);
    respond_to_edit(app, record.clone());
    record
}

fn recent_workspace(recent: Value) -> App {
    let mut app = ready();
    app.overview.as_mut().unwrap().status["recent"] = recent;
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('1'));
    app
}

fn load_files(app: &mut App, task: Value, page: Value) {
    files_tab(app, json!({"record":task,"page":{"items":[]}}));
    respond(app, json!({"record":task,"page":page}));
}

fn files_tab(app: &mut App, reply: Value) {
    app.open().unwrap();
    respond(app, reply);
    app.inspector_action(app::InspectorAction::Tab(app::TaskTab::Files))
        .unwrap();
}

fn render(app: &mut App, width: u16, height: u16) -> (String, Hits) {
    render_at(app, width, height, jiff::Timestamp::UNIX_EPOCH)
}

fn render_at(app: &mut App, width: u16, height: u16, now: jiff::Timestamp) -> (String, Hits) {
    render_at_instant(app, width, height, now, draw_time(app))
}

fn draw_time(app: &App) -> std::time::Instant {
    app.toast
        .as_ref()
        .map(|toast| toast.expires - std::time::Duration::from_nanos(1))
        .or(app.updated)
        .unwrap_or_else(std::time::Instant::now)
}

fn render_at_instant(
    app: &mut App,
    width: u16,
    height: u16,
    now: jiff::Timestamp,
    instant: std::time::Instant,
) -> (String, Hits) {
    let (buffer, hits) =
        render_buffer_at_instant(app, width, height, now, theme::Theme::Terminal, instant);
    let lines = (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    (lines.join("\n"), hits)
}

fn render_buffer(
    app: &mut App,
    width: u16,
    height: u16,
    now: jiff::Timestamp,
) -> (ratatui::buffer::Buffer, Hits) {
    render_buffer_with_theme(app, width, height, now, theme::Theme::Terminal)
}

fn render_buffer_with_theme(
    app: &mut App,
    width: u16,
    height: u16,
    now: jiff::Timestamp,
    theme: theme::Theme,
) -> (ratatui::buffer::Buffer, Hits) {
    render_buffer_at_instant(app, width, height, now, theme, draw_time(app))
}

fn render_buffer_at_instant(
    app: &mut App,
    width: u16,
    height: u16,
    now: jiff::Timestamp,
    theme: theme::Theme,
    instant: std::time::Instant,
) -> (ratatui::buffer::Buffer, Hits) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let mut hits = vec![];
    terminal
        .draw(|f| {
            let (targets, outcome) = screen::draw(f, app, &theme.palette(), now, instant);
            hits = targets;
            app.apply_frame(outcome);
        })
        .unwrap();
    (terminal.backend().buffer().clone(), hits)
}

const THEMES: [theme::Theme; 3] = [
    theme::Theme::Terminal,
    theme::Theme::Light,
    theme::Theme::Dark,
];

fn assert_record_selection(buffer: &ratatui::buffer::Buffer, theme: theme::Theme, rect: Rect) {
    use theme::Role;
    let palette = theme.palette();
    let mut fill = ratatui::buffer::Cell::default();
    fill.set_style(
        palette
            .style(Role::Selection)
            .patch(palette.style(Role::SelectionText)),
    );
    for y in rect.y.saturating_sub(1)..(rect.bottom() + 1).min(buffer.area.bottom()) {
        let selected = (rect.top()..rect.bottom()).contains(&y);
        assert_eq!(
            buffer[(rect.x, y)].symbol() == theme::SELECTION_BAR,
            selected,
            "{theme:?} row {y}"
        );
        let mut x = rect.left() + 1;
        while x < rect.right() {
            assert_eq!(
                buffer[(x, y)].style() == fill.style(),
                selected,
                "{theme:?} cell {x},{y}"
            );
            // TestBackend stores a wide grapheme and its style in the leading cell.
            x += unicode_width::UnicodeWidthStr::width(buffer[(x, y)].symbol()).max(1) as u16;
        }
    }
}

fn list_part(screen: &str, needle: &str) -> String {
    let divider = screen.lines().find_map(|line| {
        let (list, _) = line.split_once("│ ── ")?;
        Some(list.chars().count())
    });
    screen
        .lines()
        .take_while(|line| {
            ![
                "── PREVIEW · ",
                "── FLOW · ",
                "── EVENT · ",
                "── PROJECT · ",
                "── FILE · ",
            ]
            .iter()
            .any(|prefix| line.trim_start().starts_with(prefix))
        })
        .map(|line| {
            line.chars()
                .take(divider.unwrap_or(usize::MAX))
                .collect::<String>()
        })
        .find(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("{needle} not in list\n{screen}"))
        .trim_end()
        .to_owned()
}

fn preview_rect(hits: &Hits) -> Rect {
    hits.iter()
        .find(|(_, hit)| matches!(hit, Hit::Preview(_)))
        .expect("preview")
        .0
}

fn preview_caption(screen: &str, hits: &Hits) -> String {
    let rect = preview_rect(hits);
    assert!(
        usize::from(rect.bottom()) + 1 < screen.lines().count(),
        "{screen}"
    );
    hit_text(screen, Rect::new(rect.x, rect.bottom(), rect.width, 1))
}

fn hit_text(frame: &str, rect: Rect) -> String {
    frame
        .lines()
        .skip(rect.y.into())
        .take(rect.height.into())
        .flat_map(|line| line.chars().skip(rect.x.into()).take(rect.width.into()))
        .collect()
}

/// The cell of the task row `T1` that holds `text` (searched by its first character).
fn row_cell(
    app: &mut App,
    theme: theme::Theme,
    anchor: &str,
    offset: isize,
) -> (String, ratatui::style::Style) {
    let (buffer, _) = render_buffer_with_theme(app, 100, 30, jiff::Timestamp::UNIX_EPOCH, theme);
    for y in 0..30 {
        let line = (0..100)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>();
        if line.contains("Inspect source")
            && let Some(at) = line.find(anchor)
        {
            let x = (line[..at].chars().count() as isize + offset) as u16;
            return (buffer[(x, y)].symbol().to_owned(), buffer[(x, y)].style());
        }
    }
    panic!("no task row with {anchor}");
}

fn mark_at_frame(state: &str, frame: u64, theme: theme::Theme) -> (String, ratatui::style::Style) {
    let mut app = flow_app(state, "in-progress");
    app.animation = Animation::at_frame(frame);
    row_cell(&mut app, theme, " Inspect source", -1)
}

fn footer_row(screen: &str) -> &str {
    screen.lines().last().expect("rendered screen has rows")
}

fn history_screen(events: Value) -> String {
    let mut app = ready();
    let row = app.selected();
    app.open().unwrap();
    respond(
        &mut app,
        json!({"record":row,"work":{"history":{"events":events},"links":{"items":[listed_link("T1", "T2", "relate", "")]}}}),
    );
    render(&mut app, 160, 40).0
}

fn assert_history_roles(app: &mut App, checks: &[(&str, theme::Role, bool)]) {
    let frame = render(app, 160, 40).0;
    let theme = THEMES[1];
    let (buffer, _) = render_buffer_with_theme(app, 160, 40, jiff::Timestamp::UNIX_EPOCH, theme);
    for &(label, role, bold) in checks {
        let (y, line) = frame
            .lines()
            .enumerate()
            .find(|(_, l)| l.contains(label))
            .unwrap();
        let x = line[..line.find(label).unwrap()].chars().count();
        let cell = &buffer[(x as u16, y as u16)];
        assert_eq!(Some(cell.fg), theme.palette().style(role).fg, "{label}");
        assert_eq!(
            cell.modifier.contains(ratatui::style::Modifier::BOLD),
            bold,
            "{label}"
        );
    }
}

fn assert_owner_scoped_log_history(app: &mut App) {
    let mut record = app.selected();
    record["type"] = json!("decision");
    record["resolution"] = json!("answered");
    app.set_view(View::Decision);
    app.loc.owner = record;
    press(app, KeyCode::Char('h'));
    let (id, args) = take_tool(app, "task_history");
    assert_eq!(args["task"], "T1");
    app.accept(
        id,
        Ok(Reply::Data(
            json!({"events":[{"event":{"text":"Progress"}}]}),
        )),
    );
    app.open().unwrap();
    assert!(render(app, 120, 40).0.contains("Progress"));
}

fn decision_summary(detail: &Value) -> Value {
    let mut row = detail.clone();
    row.as_object_mut().unwrap().remove("continuations");
    decision_fields(&mut row, PROJECT);
    row
}

fn review_first_option(app: &mut App) {
    let decision = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which lamp?",
        "revision":7,"resolution":"open","options_total":2,"options":["First","Second"],"parent":"T1","detail_loaded":true});
    app.loc.owner = decision;
    app.set_view(View::Decision);
    app.loc.index = 0;
    app.rows = vec![
        json!({"option":0,"title":"First"}),
        json!({"option":1,"title":"Second"}),
    ];
    press(app, KeyCode::Enter);
}

fn answered_inbox() -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Char('2'));
    respond(&mut app, json!({"items":[]}));
    press(&mut app, KeyCode::Char('v'));
    assert_eq!(
        pending_operation(&app, "task_decisions")["state"],
        "answered"
    );
    app
}

fn decision_card(question: Value) -> App {
    let mut app = if question["resolution"] == "answered" {
        answered_inbox()
    } else {
        let mut app = ready();
        press(&mut app, KeyCode::Char('2'));
        assert_eq!(pending_operation(&app, "task_decisions")["state"], "open");
        app
    };
    assert_eq!(
        pending_operation(&app, "task_decisions")["project"],
        question["project"]
    );
    respond(&mut app, json!({"items":[decision_summary(&question)]}));
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.requests.as_slice(),[(_,Query::Decision(args))] if args["project"]==question["project"] && args["task"]==question["id"])
    );
    respond(&mut app, question);
    app
}

fn written_card(answer: Option<&str>) -> App {
    let resolution = if answer.is_some() { "answered" } else { "open" };
    let question = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Which supplier?",
        "resolution":resolution,"revision":7,"options_total":0,"options":[],"answer":answer});
    decision_card(question)
}

fn refused_register_form() -> App {
    let mut app = ready();
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('R'));
    control(&mut app, 'u');
    paste(&mut app, "absent-project");
    control(&mut app, 's');
    let (id, _) = take_tool(&mut app, "project_add");
    app.accept(
        id,
        Err(service_failure(
            "invalid_argument",
            "Directory could not be read",
        )),
    );
    app
}

fn panel_text(screen: &str, title: &str) -> String {
    let mut lines = screen.lines();
    let Some(top) = lines.find(|row| row.contains(&format!("┌ {title} "))) else {
        return screen.to_owned();
    };
    let x = top
        .find(&format!("┌ {title} "))
        .map(|offset| top[..offset].chars().count())
        .unwrap();
    let width = top.chars().skip(x).position(|c| c == '┐').unwrap();
    lines
        .take_while(|row| row.chars().nth(x) != Some('└'))
        .map(|row| row.chars().skip(x + 1).take(width - 1).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn assert_selection_is_inside_overlay(buffer: &ratatui::buffer::Buffer, overlay: Rect) {
    use ratatui::style::Modifier;

    let mut overlay_has_fill = false;
    let mut overlay_has_bar = false;
    for y in 3..buffer.area.bottom() {
        for x in buffer.area.left()..buffer.area.right() {
            let cell = &buffer[(x, y)];
            let fill = cell.modifier.contains(Modifier::REVERSED);
            let bar = cell.symbol() == theme::SELECTION_BAR;
            if overlay.contains((x, y).into()) {
                overlay_has_fill |= fill;
                overlay_has_bar |= bar;
            } else {
                assert!(
                    !fill && !bar,
                    "{}x{}: selection outside overlay at ({x}, {y}): fill={fill}, glyph={:?}",
                    buffer.area.width,
                    buffer.area.height,
                    cell.symbol()
                );
            }
        }
    }
    assert!(overlay_has_fill && overlay_has_bar);
}

fn selection_views() -> Vec<(&'static str, App)> {
    let decision = json!({"project":PROJECT,"id":"Q1","type":"decision","title":"Choose a lamp",
        "parent":"T1","resolution":"open","options":["First","Second"]});
    let task = json!({"project":PROJECT,"id":"T1","title":"Inspect lamp","status":"planned"});
    let unrelated = json!({"project":PROJECT,"id":"T2","title":"Replace bulb","status":"blocked",
        "queue":"blocked"});
    let pages = [
        (
            "1",
            View::Workspace,
            None,
            vec![task.clone(), unrelated.clone()],
        ),
        (
            "2",
            View::Inbox(crate::tui::app::DecisionFilter::Open),
            None,
            vec![decision_summary(&decision)],
        ),
        (
            "3",
            View::Timeline,
            None,
            vec![json!({"project":PROJECT,"task_id":"T1","type":"created",
            "recorded_at":"2026-12-17T00:00:00Z","title":"Inspect lamp"})],
        ),
        (
            "4",
            View::AllTasks(crate::tui::app::TaskFilter::Current),
            None,
            vec![task.clone()],
        ),
        (
            "5",
            View::AllFlows(app::FlowSegment::Active),
            None,
            vec![json!({"project":PROJECT,"task_id":"F1",
            "title":"Run checks","state":"running"})],
        ),
        (
            "6",
            View::Projects(ProjectSegment::Registered),
            None,
            vec![project_row(PROJECT)],
        ),
        (
            "t",
            View::Tree(crate::tui::app::TaskFilter::All),
            Some(PROJECT),
            vec![task, unrelated],
        ),
        (
            "A",
            View::ProjectFiles,
            Some(PROJECT),
            vec![json!({"project":PROJECT,"id":"A1","name":"lamp.txt"})],
        ),
    ];
    let mut views: Vec<_> = pages
        .into_iter()
        .map(|(name, view, project, rows)| {
            let mut app = ready();
            app.set_view(view);
            app.loc.project = project.map(str::to_owned);
            app.rows = rows;
            (name, app)
        })
        .collect();

    let mut card = ready();
    press(&mut card, KeyCode::Char('2'));
    respond(&mut card, json!({"items":[decision_summary(&decision)]}));
    press(&mut card, KeyCode::Enter);
    respond(&mut card, decision);
    assert_eq!(card.top_layer(), Layer::Decision);
    views.push(("Decision card", card));
    views
}

fn assert_overlay_preserves_cell(
    before: &ratatui::buffer::Buffer,
    with_overlay: &ratatui::buffer::Buffer,
    x: u16,
    y: u16,
) {
    use ratatui::style::Modifier;

    let original = &before[(x, y)];
    let actual = &with_overlay[(x, y)];
    let size = before.area;
    let position = format!(
        "{}x{}: cell ({x}, {y}) outside the overlay",
        size.width, size.height
    );
    if y < 3 {
        assert_eq!(actual, original, "{position}");
    } else if original.modifier.contains(Modifier::REVERSED) {
        assert_eq!(actual.symbol(), original.symbol(), "{position}");
        assert!(!actual.modifier.contains(Modifier::REVERSED), "{position}");
    } else if original.symbol() == theme::SELECTION_BAR {
        assert_eq!(actual.symbol(), " ", "{position}");
        assert!(!actual.modifier.contains(Modifier::REVERSED), "{position}");
    } else {
        assert_eq!(actual, original, "{position}");
    }
}

fn page_change(app: &mut App, generation: u64) {
    app.changed(changes::Update::Changed {
        project: PROJECT.into(),
        generation: Some(generation),
    });
    app.refresh_if_changed();
}

fn refuse_page(app: &mut App) {
    let (id, args) = take_tool(app, "task_list");
    assert!(args.get("cursor").is_some());
    app.accept(id, Err(service_failure("cursor_stale", "project changed")));
}

fn check_second_page_refresh(mut app: App) {
    let page = |start| {
        let items = (start..start + 50)
            .map(|i| match app.loc.view {
                View::ProjectFiles => json!({"name":format!("file-{i}")}),
                View::Inbox(app::DecisionFilter::Answered) => json!({
                    "project":PROJECT,"id":format!("Q{i}"),"resolution":"answered",
                    "answered_at":format!("2026-12-17T12:{:02}:{:02}Z", (99 - i) / 60, (99 - i) % 60)
                }),
                _ => json!({"project":PROJECT,"id":format!("Q{i}"),"resolution":"open"}),
            })
            .collect::<Vec<_>>();
        json!({"items":items,"next_cursor":(start == 0).then_some("more")})
    };
    let (mut first, mut second) = (page(0), page(50));
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, second.clone());
    app.loc.index = 50;
    let selected = app.selected();
    let status = app.status.clone();
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    for page in [&mut first, &mut second] {
        for row in page["items"].as_array_mut().unwrap() {
            row["revision"] = json!(2);
        }
    }
    respond(&mut app, first);
    app.refresh_if_changed();
    assert_eq!(app.rows.len(), 100);
    assert_eq!(app.selected(), selected);
    assert_eq!(app.status, status);
    render(&mut app, 80, 24);
    assert!(app.loc.index < app.rows.len());
    respond(&mut app, second);
    app.refresh_if_changed();
    assert_eq!(app.rows.len(), 100);
    let mut refreshed = selected;
    refreshed["revision"] = json!(2);
    assert_eq!(app.selected(), refreshed);
    assert!(app.rows.iter().all(|row| row["revision"] == 2));
    render(&mut app, 80, 24);
}

fn check_refresh_keeps_up_presses(mut app: App, key: &str) {
    let rows = (0..100)
        .map(|i| match app.loc.view {
            View::ProjectFiles => json!({"name":format!("file-{i}")}),
            View::History => json!({"type":"note","event_id":i.to_string(),"task_id":"T1"}),
            View::Inbox(_) => {
                json!({"project":PROJECT,"id":format!("Q{i}"),"resolution":"answered",
                "answered_at":format!("2026-12-17T12:{:02}:{:02}Z", (99-i)/60, (99-i)%60)})
            }
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();
    let first = json!({"items":&rows[..50],"next_cursor":"more"});
    let second = json!({"items":&rows[50..]});
    respond(&mut app, first.clone());
    press(&mut app, KeyCode::Char(']'));
    respond(&mut app, second);
    press(&mut app, KeyCode::End);
    assert_eq!(app.selected()[key], rows[99][key]);
    page_change(&mut app, 1);
    burst_overview(&mut app, 1);
    respond(&mut app, first);
    assert_eq!(app.requests.len(), 1);
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.selected()[key], rows[97][key]);
    respond(&mut app, json!({"items":&rows[51..]}));
    assert_eq!(app.selected()[key], rows[97][key]);
}

fn check_read_retry(app: &mut App) {
    let screen = render(app, 120, 24).0;
    assert!(footer_row(&screen).contains("r retry"), "{screen}");
    press(app, KeyCode::Char('r'));
    app.refresh_if_changed();
    assert!(matches!(
        app.requests.as_slice(),
        [(_, Query::Overview { .. })]
    ));
}

fn burst_events(generation: u64) -> Vec<Value> {
    (-13..=generation as i64)
        .rev()
        .map(|n| {
            json!({"project":PROJECT,"task_id":"T1","event_id":n.to_string(),
                "type":"note","text":format!("tl {n}"),"recorded_at":"2026-12-17T12:00:00Z"})
        })
        .collect()
}

fn burst_task(generation: u64) -> Value {
    json!({"project":PROJECT,"id":"T1","title":"Task","status":"blocked","revision":generation})
}

fn burst_overview(app: &mut App, generation: u64) {
    assert_eq!(app.requests.len(), 1);
    let mut recent = burst_events(generation).remove(0);
    recent["task_id"] = json!(format!("T{generation}"));
    overview_reply(
        app,
        json!({"projects":[{"project":PROJECT,"open_tasks":generation,"attention":0}],
            "counts":{"blocked":1,"attention":1,"open_decisions":0},"blocked":[burst_task(generation)],
            "recent":[recent]}),
        vec![json!({"project":PROJECT,"task_id":"T1","state":"running","revision":generation})],
    );
    app.refresh_if_changed();
}

fn burst_list(app: &mut App, generation: u64) {
    assert_eq!(app.requests.len(), 1);
    let items = match app.loc.view {
        View::Timeline => burst_events(generation),
        View::Inbox(_) => vec![json!({"project":PROJECT,"id":"D1","revision":generation})],
        View::ProjectFiles => vec![json!({"name":"file","revision":generation})],
        View::AllFlows(_) => {
            vec![json!({"project":PROJECT,"task_id":"T1","state":"running","revision":generation})]
        }
        View::AllTasks(_) => vec![burst_task(generation)],
        _ => unreachable!(),
    };
    respond(app, json!({"items":items}));
    assert!(app.view_error().is_none(), "{:?}", app.view_error());
}

fn burst_inspector(app: &mut App, generation: u64) {
    let tab = app.inspector.as_ref().unwrap().tab;
    assert!(
        matches!(app.requests.as_slice(), [(_, Query::Task { tab: requested, .. })] if *requested == tab)
    );
    let items = if tab == app::TaskTab::Timeline {
        burst_events(generation)
    } else {
        vec![]
    };
    respond(
        app,
        json!({"record":burst_task(generation),"flow":{"state":"running"},"page":{"items":items}}),
    );
}

mod decision_tests;
mod detect_tests;
mod flows_tests;
mod footer_tests;
mod form_tests;
mod needs_you_tests;
mod projects_tests;
mod refresh_tests;
mod search_tests;
mod shell_tests;
mod task_tests;
mod theme_tests;
mod timeline_tests;
mod tree_tests;

#[test]
fn bindings_per_layer_are_unchanged() {
    use bindings::BINDING_TABLES;
    let mut app = ready();
    let check = |state: &str, app: &App| {
        let mut keys = std::collections::BTreeMap::new();
        let modified = [
            ("Ctrl+C", KeyCode::Char('c'), KeyModifiers::CONTROL),
            ("Ctrl+K", KeyCode::Char('k'), KeyModifiers::CONTROL),
            ("Ctrl+O", KeyCode::Char('o'), KeyModifiers::CONTROL),
            ("Ctrl+R", KeyCode::Char('r'), KeyModifiers::CONTROL),
            ("Ctrl+S", KeyCode::Char('s'), KeyModifiers::CONTROL),
            ("Alt+Enter", KeyCode::Enter, KeyModifiers::ALT),
            ("Shift+Enter", KeyCode::Enter, KeyModifiers::SHIFT),
            ("Shift+Tab", KeyCode::BackTab, KeyModifiers::SHIFT),
        ];
        let mut inputs = std::collections::BTreeMap::new();
        for binding in BINDING_TABLES.iter().flat_map(|table| *table) {
            let chord = if binding.modifiers.is_empty() {
                match binding.key {
                    KeyCode::Char(' ') => "Space".to_string(),
                    KeyCode::Char(c) => c.to_string(),
                    key => format!("{key:?}"),
                }
            } else {
                let &(chord, key, modifiers) = modified
                    .iter()
                    .find(|(caption, _, _)| *caption == binding.chord())
                    .expect("known modified key");
                assert_eq!(
                    (binding.key, binding.modifiers),
                    (key, modifiers),
                    "{chord}"
                );
                chord.to_owned()
            };
            let event = KeyEvent::new(binding.key, binding.modifiers);
            if let Some(other) = inputs.insert(chord.clone(), event) {
                assert_eq!(other, event, "{chord}");
            }
        }
        for (chord, event) in inputs {
            if let Some(action) = bindings::resolve(app, event) {
                keys.insert(chord, action);
            }
        }
        use bindings::Action::*;
        let expected: &[(&str, bindings::Action)] = match state {
            "tree" => &[
                ("/", Run(Command::Search)),
                ("1", Run(Command::Navigate(Navigation::NeedsYou))),
                ("2", Run(Command::Navigate(Navigation::WorkspaceDecisions))),
                ("3", Run(Command::Navigate(Navigation::Timeline))),
                ("4", Run(Command::Navigate(Navigation::WorkspaceTasks))),
                ("5", Run(Command::Navigate(Navigation::WorkspaceFlows))),
                ("6", Run(Command::Navigate(Navigation::FilesOrProjects))),
                (": Ctrl+K", Run(Command::Commands)),
                ("?", Run(Command::Help)),
                (
                    "Backspace Esc Left",
                    Run(Command::Navigate(Navigation::Back)),
                ),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Enter Right", Open),
                ("Home g", Move(isize::MIN)),
                ("L", Run(Command::AppendLog)),
                ("N", Run(Command::Navigate(Navigation::NewProjectTask))),
                ("P", Projects),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Tab", Tab(1)),
                ("Up k", Move(-1)),
                ("V", Segment(-1)),
                ("]", Run(Command::More)),
                ("a", Actions),
                ("c", Run(Command::Note)),
                ("d", ToggleDetails),
                ("e", Menu(bindings::TaskAction::Edit)),
                ("f", Run(Command::Navigate(Navigation::TaskFilters))),
                ("l", Menu(bindings::TaskAction::Link)),
                ("m", Menu(bindings::TaskAction::Move)),
                ("n", Menu(bindings::TaskAction::Add)),
                (
                    "p",
                    Run(Command::Navigate(Navigation::Projects(
                        ProjectSegment::Registered,
                    ))),
                ),
                ("q", Run(Command::Quit)),
                ("r", Run(Command::Refresh)),
                ("s", Run(Command::Status)),
                ("Shift+Tab", Tab(-1)),
                ("u", Menu(bindings::TaskAction::Unlink)),
                ("v", Segment(1)),
                ("x", Menu(bindings::TaskAction::Archive)),
            ],
            "P" => &[
                ("4", Run(Command::Navigate(Navigation::WorkspaceTasks))),
                ("5", Run(Command::Navigate(Navigation::WorkspaceFlows))),
                ("6", Run(Command::Navigate(Navigation::FilesOrProjects))),
                ("?", Run(Command::Help)),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Enter Right", Open),
                ("Esc Left", Escape),
                ("Home g", Move(isize::MIN)),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("R", Run(Command::Navigate(Navigation::Register))),
                ("Up k", Move(-1)),
                (
                    "p",
                    Run(Command::Navigate(Navigation::Projects(
                        ProjectSegment::Registered,
                    ))),
                ),
            ],
            "a" => &[
                ("?", Run(Command::Help)),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Enter Right", Open),
                ("Esc Left", Escape),
                ("Home g", Move(isize::MIN)),
                ("L", Menu(bindings::TaskAction::Log)),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Up k", Move(-1)),
                ("c", Menu(bindings::TaskAction::Note)),
                ("e", Menu(bindings::TaskAction::Edit)),
                ("l", Menu(bindings::TaskAction::Link)),
                ("m", Menu(bindings::TaskAction::Move)),
                ("n", Menu(bindings::TaskAction::Add)),
                ("s", Menu(bindings::TaskAction::Status)),
                ("u", Menu(bindings::TaskAction::Unlink)),
                ("x", Menu(bindings::TaskAction::Archive)),
            ],
            "?" => &[
                ("?", Run(Command::Help)),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Esc Left", Escape),
                ("Home g", Move(isize::MIN)),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Up k", Move(-1)),
            ],
            ":" => &[
                (
                    "+ / 1 2 3 4 5 6 : ? Backspace End G Home L Left N P R Right Space Tab V X ] a Alt+Enter c Ctrl+C Ctrl+K Ctrl+O Ctrl+R Ctrl+S d e f g h i j k l m n o p q r s Shift+Enter Shift+Tab u v w x",
                    Input,
                ),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Down", Move(1)),
                ("Enter", Open),
                ("Esc", Escape),
                ("Up", Move(-1)),
            ],
            "/" => &[
                (
                    "+ / 1 2 3 4 5 6 : ? Backspace Down End Enter G Home L Left N P R Right Space V X ] a Alt+Enter c Ctrl+C Ctrl+K Ctrl+O Ctrl+S d e f g h i j k l m n o p q r s Shift+Enter u v w x",
                    Input,
                ),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Esc", Escape),
                ("Tab", Tab(1)),
                ("Up", Move(-1)),
                ("Ctrl+R", ResetSearch),
                ("Shift+Tab", Tab(-1)),
            ],
            "N" => &[
                ("/", Run(Command::Search)),
                ("?", Run(Command::Help)),
                ("Down Tab", Tab(1)),
                ("Enter", Open),
                ("Esc", Escape),
                ("Left", Arrow(false)),
                ("Right", Arrow(true)),
                ("Up Shift+Tab", Tab(-1)),
                ("Ctrl+R", Reload),
                ("Ctrl+S", Submit),
            ],
            "f" => &[
                (
                    "+ / 1 2 3 4 5 6 : ? Backspace End G Home L Left N P PageDown PageUp R Right Space V X ] a Alt+Enter c Ctrl+C Ctrl+K Ctrl+O d e f g h i j k l m n o p q r s Shift+Enter u v w x",
                    Input,
                ),
                ("Down Tab", Tab(1)),
                ("Enter", Open),
                ("Esc", Escape),
                ("Up Shift+Tab", Tab(-1)),
                ("Ctrl+R", Reload),
                ("Ctrl+S", Submit),
            ],
            "3" => &[
                ("/", Run(Command::Search)),
                ("1", Run(Command::Navigate(Navigation::NeedsYou))),
                ("2", Run(Command::Navigate(Navigation::WorkspaceDecisions))),
                ("3", Run(Command::Navigate(Navigation::Timeline))),
                ("4", Run(Command::Navigate(Navigation::WorkspaceTasks))),
                ("5", Run(Command::Navigate(Navigation::WorkspaceFlows))),
                ("6", Run(Command::Navigate(Navigation::FilesOrProjects))),
                (": Ctrl+K", Run(Command::Commands)),
                ("?", Run(Command::Help)),
                (
                    "Backspace Esc Left",
                    Run(Command::Navigate(Navigation::Back)),
                ),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("f", Run(Command::Navigate(Navigation::FilterTimeline))),
                ("Home g", Move(isize::MIN)),
                ("N", Run(Command::Navigate(Navigation::NewProjectTask))),
                ("P", Projects),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Tab", Tab(1)),
                ("Up k", Move(-1)),
                ("V", Segment(-1)),
                ("]", Run(Command::More)),
                ("d", ToggleDetails),
                ("L", Run(Command::ToggleLogs)),
                (
                    "p",
                    Run(Command::Navigate(Navigation::Projects(
                        ProjectSegment::Registered,
                    ))),
                ),
                ("q", Run(Command::Quit)),
                ("r", Run(Command::Refresh)),
                ("Shift+Tab", Tab(-1)),
                ("v", Segment(1)),
                ("X", ClearFilter),
            ],
            "p" => &[
                ("/", Run(Command::Search)),
                ("1", Run(Command::Navigate(Navigation::NeedsYou))),
                ("2", Run(Command::Navigate(Navigation::WorkspaceDecisions))),
                ("3", Run(Command::Navigate(Navigation::Timeline))),
                ("4", Run(Command::Navigate(Navigation::WorkspaceTasks))),
                ("5", Run(Command::Navigate(Navigation::WorkspaceFlows))),
                ("6", Run(Command::Navigate(Navigation::FilesOrProjects))),
                (": Ctrl+K", Run(Command::Commands)),
                ("?", Run(Command::Help)),
                (
                    "Backspace Esc Left",
                    Run(Command::Navigate(Navigation::Back)),
                ),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Enter Right", Open),
                ("Home g", Move(isize::MIN)),
                ("N", Run(Command::Navigate(Navigation::NewProjectTask))),
                ("P", Projects),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("R", Run(Command::Navigate(Navigation::Register))),
                ("Tab", Tab(1)),
                ("Up k", Move(-1)),
                ("V", Segment(-1)),
                ("]", Run(Command::More)),
                ("d", ToggleDetails),
                (
                    "p",
                    Run(Command::Navigate(Navigation::Projects(
                        ProjectSegment::Registered,
                    ))),
                ),
                ("q", Run(Command::Quit)),
                ("r", Run(Command::Refresh)),
                ("Shift+Tab", Tab(-1)),
                ("v", Segment(1)),
            ],
            "Unavailable" => &[
                ("?", Run(Command::Help)),
                ("Backspace Esc", Escape),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Home g", Move(isize::MIN)),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Up k", Move(-1)),
                ("r", Run(Command::Refresh)),
            ],
            "MoveResult" => &[
                ("?", Run(Command::Help)),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Enter Right", Open),
                ("Esc Left", Escape),
                ("Home g", Move(isize::MIN)),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Up k", Move(-1)),
            ],
            "Discard" => &[("?", Run(Command::Help)), ("Enter", Open), ("Esc", Escape)],
            "review" => &[
                (
                    "+ / 1 2 3 4 5 6 : ? Backspace Down End Enter G Home L Left N P PageDown PageUp R Right Space Tab Up V X ] a Alt+Enter c Ctrl+C Ctrl+K Ctrl+O Ctrl+R d e f g h i j k l m n o p q r s Shift+Enter Shift+Tab u v w x",
                    Input,
                ),
                ("Ctrl+S", Submit),
                ("Esc", Escape),
            ],
            "decision" => &[
                ("/", Run(Command::Search)),
                ("1", Run(Command::Navigate(Navigation::NeedsYou))),
                ("2", Run(Command::Navigate(Navigation::WorkspaceDecisions))),
                ("3", Run(Command::Navigate(Navigation::Timeline))),
                ("4", Run(Command::Navigate(Navigation::WorkspaceTasks))),
                ("5", Run(Command::Navigate(Navigation::WorkspaceFlows))),
                ("6", Run(Command::Navigate(Navigation::FilesOrProjects))),
                (": Ctrl+K", Run(Command::Commands)),
                ("?", Run(Command::Help)),
                ("Backspace Esc Left", Escape),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Enter Right", Open),
                ("Home g", Move(isize::MIN)),
                ("N", Run(Command::Navigate(Navigation::NewProjectTask))),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Tab", Tab(1)),
                ("Shift+Tab", Tab(-1)),
                ("Up k", Move(-1)),
                ("a", Actions),
                ("h", Run(Command::Navigate(Navigation::History))),
                (
                    "p",
                    Run(Command::Navigate(Navigation::Projects(
                        ProjectSegment::Registered,
                    ))),
                ),
                ("w", Run(Command::Answer)),
            ],
            "written" => &[
                (
                    "+ / 1 2 3 4 5 6 : ? Backspace Down End G Home L Left N P PageDown PageUp R Right Space Up V X ] a c Ctrl+C Ctrl+K Ctrl+O d e f g h i j k l m n o p q r s u v w x",
                    Input,
                ),
                ("Tab", Tab(1)),
                ("Enter Alt+Enter Shift+Enter", Newline),
                ("Esc", Escape),
                ("Shift+Tab", Tab(-1)),
                ("Ctrl+R", Reload),
                ("Ctrl+S", Submit),
            ],
            "detail" => &[
                ("/", Run(Command::Search)),
                ("1", Run(Command::Navigate(Navigation::NeedsYou))),
                ("2", Run(Command::Navigate(Navigation::WorkspaceDecisions))),
                ("3", Run(Command::Navigate(Navigation::Timeline))),
                ("4", Run(Command::Navigate(Navigation::WorkspaceTasks))),
                ("5", Run(Command::Navigate(Navigation::WorkspaceFlows))),
                ("6", Run(Command::Navigate(Navigation::FilesOrProjects))),
                (": Ctrl+K", Run(Command::Commands)),
                ("?", Run(Command::Help)),
                ("Backspace Esc Left", Escape),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Home g", Move(isize::MIN)),
                ("N", Run(Command::Navigate(Navigation::NewProjectTask))),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Tab", Tab(1)),
                ("Shift+Tab", Tab(-1)),
                ("Up k", Move(-1)),
                (
                    "p",
                    Run(Command::Navigate(Navigation::Projects(
                        ProjectSegment::Registered,
                    ))),
                ),
            ],
            "task" => &[
                ("/", Run(Command::Search)),
                ("1", Run(Command::Navigate(Navigation::NeedsYou))),
                ("2", Run(Command::Navigate(Navigation::WorkspaceDecisions))),
                ("3", Run(Command::Navigate(Navigation::Timeline))),
                ("4", Run(Command::Navigate(Navigation::WorkspaceTasks))),
                ("5", Run(Command::Navigate(Navigation::WorkspaceFlows))),
                ("6", Run(Command::Navigate(Navigation::FilesOrProjects))),
                (": Ctrl+K", Run(Command::Commands)),
                ("?", Run(Command::Help)),
                ("Backspace Esc Left", Escape),
                ("Down j", Move(1)),
                ("End G", Move(isize::MAX)),
                ("Enter Right", Open),
                ("Home g", Move(isize::MIN)),
                ("L", Run(Command::AppendLog)),
                ("N", Run(Command::Navigate(Navigation::NewProjectTask))),
                ("PageDown", Move(10)),
                ("PageUp", Move(-10)),
                ("Tab", Tab(1)),
                ("Up k", Move(-1)),
                ("a", Actions),
                ("c", Run(Command::Note)),
                ("e", Menu(bindings::TaskAction::Edit)),
                ("i", Details),
                ("l", Menu(bindings::TaskAction::Link)),
                ("m", Menu(bindings::TaskAction::Move)),
                ("n", Menu(bindings::TaskAction::Add)),
                (
                    "p",
                    Run(Command::Navigate(Navigation::Projects(
                        ProjectSegment::Registered,
                    ))),
                ),
                ("r", Run(Command::Refresh)),
                ("s", Run(Command::Status)),
                ("Shift+Tab", Tab(-1)),
                ("u", Menu(bindings::TaskAction::Unlink)),
                ("x", Menu(bindings::TaskAction::Archive)),
            ],
            "remove" => &[("?", Run(Command::Help)), ("Enter", Open), ("Esc", Escape)],
            _ => unreachable!(),
        };
        let mut actions = std::collections::BTreeMap::new();
        for &(chords, action) in expected {
            for chord in chords.split_whitespace() {
                assert_eq!(
                    actions.insert(chord.to_owned(), action),
                    None,
                    "{state} {chord}"
                );
            }
        }
        assert_eq!(keys, actions, "{state}");
    };
    check("tree", &app);
    for c in ['P', 'a', '?', ':', '/', 'N', 'f', '3', 'p'] {
        let mut state = ready();
        press(&mut state, KeyCode::Char(c));
        check(&c.to_string(), &state);
    }
    for layer in [Layer::Unavailable, Layer::MoveResult, Layer::Discard] {
        app.set_layer(layer, true);
        check(&format!("{layer:?}"), &app);
        app.set_layer(layer, false);
    }
    review_first_option(&mut app);
    check("review", &app);
    press(&mut app, KeyCode::Esc);
    check("decision", &app);
    press(&mut app, KeyCode::Char('w'));
    check("written", &app);
    let mut app = ready();
    app.set_view(View::HistoryEvent);
    check("detail", &app);
    let mut app = ready();
    press(&mut app, KeyCode::Enter);
    respond(
        &mut app,
        json!({"record":{"id":"T1","revision":4,"status":"planned","counts":{"links":1}}}),
    );
    check("task", &app);
    app.confirm_remove_link(listed_link("T1", "T2", "relate", ""));
    check("remove", &app);
}

#[test]
fn list_part_matches_only_list_cells() {
    let screen = "                                                                               │ ── PREVIEW · BCN-Q-18 ──
 ── DECISIONS ── 15                                                            │┌──────────────────────────────────────┐
 ▌? BCN-Q-18 Which lamp supplier for berth 1?                              BCN ││Which lamp supplier for berth 1?      │";
    let row = list_part(screen, "BCN-Q-18");
    assert!(
        row.contains("BCN-Q-18 Which lamp supplier") && row.ends_with("BCN"),
        "{row}"
    );
    let tree = "                 │ ── PREVIEW · T2 ──
   │ └─ T2 Child ││preview only";
    assert_eq!(list_part(tree, "T2"), "   │ └─ T2 Child");
    assert!(std::panic::catch_unwind(|| list_part(tree, "preview only")).is_err());
    for title in ["PREVIEW", "PROJECT", "FILE"] {
        let below = format!(" T1 Work\n ── {title} · T1 ──\n   details");
        assert!(
            std::panic::catch_unwind(|| list_part(&below, "details")).is_err(),
            "{title}"
        );
    }
    assert!(std::panic::catch_unwind(|| list_part(screen, "missing")).is_err());
}

fn check_last_bracket_page(app: &mut App, width: u16, height: u16, page: Value) {
    press(app, KeyCode::End);
    let (before, _) = render(app, width, height);
    let slot = before
        .lines()
        .position(|line| line.contains(theme::SELECTION_BAR) && line.contains(app::LOAD_MORE))
        .unwrap_or_else(|| panic!("{before}"));
    let first = app.viewport.first;
    press(app, KeyCode::Char(']'));
    if app.top_layer() == Layer::Search {
        app.request_search();
    }
    respond(app, page);
    let (after, _) = render(app, width, height);
    let line = after.lines().nth(slot).unwrap();
    assert!(
        line.contains(theme::SELECTION_BAR)
            && !line.contains(app::LOAD_MORE)
            && !line.contains("more rows"),
        "{after}"
    );
    if matches!(app.top_layer(), Layer::Browse | Layer::Detail) {
        assert_eq!(app.viewport.first, first, "{after}");
    }
}

fn first_visible(app: &mut App) -> usize {
    let (screen, hits) = render(app, 80, 16);
    hits.iter()
        .find_map(|(_, hit)| match (app.top_layer(), hit) {
            (Layer::Browse | Layer::Detail, Hit::Open(i))
            | (Layer::Actions, Hit::LinkChoice(i))
            | (Layer::Task, Hit::InspectorIndex(i))
            | (Layer::Search, Hit::SearchResult(i)) => Some(*i),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{screen}"))
}

fn click_hint(app: &mut App, width: u16, height: u16, text: &str) {
    let theme = theme::Theme::Dark;
    let (buffer, hits) =
        render_buffer_with_theme(app, width, height, jiff::Timestamp::UNIX_EPOCH, theme);
    let (x, y) = (0..height)
        .find_map(|y| {
            let row = (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>();
            row.split_once(text)
                .map(|(before, _)| (before.chars().count() as u16, y))
        })
        .unwrap_or_else(|| panic!("missing {text:?} at {width}x{height}"));
    let key = KeyCode::Char(text.chars().next().unwrap());
    let right = (x + text.len() as u16 + 1).min(width);
    let target = Rect::new(x - 1, y, right - x + 1, 1);
    let matches = hits
        .iter()
        .filter_map(|(rect, hit)| {
            (rect.y == y && matches!(hit, Hit::Binding(b) if b.key == key)).then_some(*rect)
        })
        .collect::<Vec<_>>();
    assert_eq!(matches, [target], "{text} at {width}x{height}");
    let palette = theme.palette();
    assert_eq!(
        Some(buffer[(x, y)].fg),
        palette.style(theme::Role::Accent).fg
    );
    assert!(
        buffer[(x, y)]
            .modifier
            .contains(ratatui::style::Modifier::BOLD)
    );
    assert_eq!(
        Some(buffer[(x + 2, y)].fg),
        palette.style(theme::Role::Muted).fg
    );
    if y < height - 1 {
        app.toggle_projects();
        let (_, overlay) = render(app, width, height);
        assert!(
            !overlay
                .iter()
                .any(|(r, h)| r.y == y && matches!(h, Hit::Binding(b) if b.key == key))
        );
        app.toggle_projects();
    }
    mouse(app, &hits, target, MouseEventKind::Down(MouseButton::Left));
}

async fn worker_reply(
    app: &mut App,
    client: impl crate::client_transfer::OperationClient + Clone + Send + 'static,
) {
    let (requests, queue) = tokio::sync::mpsc::channel(1);
    let (replies, mut results) = tokio::sync::mpsc::channel(1);
    requests
        .send(app.requests.pop().expect("worker request"))
        .await
        .unwrap();
    drop(requests);
    service::worker_with(client, queue, replies).await;
    let (id, result) = results.recv().await.unwrap();
    app.accept(id, result);
}
