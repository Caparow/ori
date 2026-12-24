use super::{Command, Navigation};
use super::{
    form::{Form, MoveResult, TIMELINE_TASK_SCOPE, TaskWrite},
    service::{Overview, Query, Reply, TaskList, TaskPages, TaskWriteRequest, Unreachable},
    time::LocalTime,
};
use crate::error::ErrorCode;
use crate::ledger::Containing;
use crate::operations::into_arguments;
use crate::tui::form::FormKind;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const TOAST_DURATION: Duration = Duration::from_secs(5);

#[derive(Default)]
struct RefreshScope {
    all: bool,
    retry: Option<ListScope>,
    retry_task: Option<InspectorId>,
    projects: HashSet<String>,
}

impl RefreshScope {
    fn includes(&self, project: Option<&str>) -> bool {
        self.all || project.is_none_or(|path| self.projects.contains(path))
    }
}

#[derive(Default)]
struct RefreshQueue {
    queued: RefreshScope,
    fetching: Option<(u64, RefreshScope)>,
    layers: Option<RefreshScope>,
    received: Option<(Overview, RefreshScope)>,
    tasks: std::collections::VecDeque<InspectorId>,
    failed_tasks: Vec<InspectorId>,
    list: Option<ListRefresh>,
    inspector: Option<InspectLive>,
    deferred: Option<DraftRefresh>,
    list_needed: Vec<ListScope>,
    failed_lists: Vec<ListScope>,
    interrupted_list: Option<Box<ListBuffer>>,
    more: Option<ListScope>,
    open_view: bool,
    removed_project: Option<String>,
    generations: HashMap<String, Option<u64>>,
}

struct ListRefresh {
    id: u64,
    pending: Pending,
    epoch: u64,
    scope: ListScope,
    result: Option<Result<Reply>>,
}

#[derive(PartialEq, Eq)]
enum TaskRead {
    Background,
    Requested,
    Restarted,
}

struct InspectLive {
    buffered: Option<(TaskList, Value)>,
    read: TaskRead,
    pages: usize,
    more: bool,
    id: u64,
    inspector: InspectorId,
    epoch: u64,
    result: Option<Result<Reply>>,
}

enum DraftRead {
    Decision,
    History,
}

struct DraftRefresh {
    project: String,
    task: String,
    decision: bool,
}

pub(super) struct Toast {
    pub text: String,
    pub expires: Instant,
}

mod commands;
mod decision;
use decision::AnswerReview;
mod inspector;
pub(super) const RECENT_NOTES: usize = 3;
pub(super) use inspector::{InspectorDetail, TaskFile, list as task_rows, text as task_text};
mod navigation;
pub(super) mod search;
mod task_write;
mod tree;
mod workspace;
pub(super) use inspector::{Entry, Inspector, InspectorAction, TaskTab, WorkSection};
pub(super) use workspace::{FlowSegment, TASK_SEGMENTS, active_filters};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum TaskFilter {
    #[default]
    Current,
    All,
    Archived,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DecisionFilter {
    Open,
    Answered,
    All,
}
pub(super) const DECISION_SEGMENTS: [(&str, DecisionFilter); 3] = [
    ("Open", DecisionFilter::Open),
    ("Answered", DecisionFilter::Answered),
    ("All", DecisionFilter::All),
];
#[derive(Clone, PartialEq, Eq)]
pub(super) enum View {
    Workspace,
    Tree(TaskFilter),
    ActiveProjects,
    Timeline,
    File,
    AllTasks(TaskFilter),
    AllFlows(FlowSegment),
    ProjectFiles,
    Inbox(DecisionFilter),
    Decision,
    Projects,
    Task,
    History,
    HistoryEvent,
}
impl View {
    pub fn title(&self) -> &str {
        match self {
            Self::Tree(filter) => match *filter {
                TaskFilter::All => "All tasks",
                TaskFilter::Archived => "Archived tasks",
                _ => "Project work",
            },
            Self::Workspace => "Needs you",
            Self::Timeline => "Timeline",
            Self::ActiveProjects => "All projects",
            Self::AllTasks(_) => "All tasks",
            Self::AllFlows(_) => "All flows",
            Self::ProjectFiles => "Files",
            Self::File => "File details",
            Self::Inbox(status) => match *status {
                DecisionFilter::Open => "Open decisions",
                DecisionFilter::Answered => "Answered decisions",
                _ => "All decisions",
            },
            Self::Decision => "Decision",
            Self::Projects => "All projects",
            Self::Task => "Task",
            Self::History => "History",
            Self::HistoryEvent => "Event details",
        }
    }
}
#[derive(Clone, PartialEq, Eq)]
struct ListScope {
    view: View,
    project: Option<String>,
    owner: Value,
}

#[derive(Clone)]
pub(super) struct Location {
    pub project: Option<String>,
    pub view: View,
    pub owner: Value,
    pub index: usize,
    project_timeline_tab: bool,
    pub decision_filter: DecisionFilter,
    pub past_unavailable_line: bool,
}

impl Location {
    fn list_scope(&self) -> ListScope {
        let owner = match self.view {
            View::Decision | View::History => owner_id(&self.owner).clone(),
            View::Timeline | View::AllTasks(_) | View::Tree(_) => self.owner.clone(),
            _ => Value::Null,
        };
        ListScope {
            view: self.view.clone(),
            project: self.project.clone(),
            owner,
        }
    }
}
struct SavedPage {
    rows: Vec<Value>,
    next: Value,
    status: String,
    scroll: u16,
}

struct ListPosition {
    saved_page: Option<SavedPage>,
    pages: usize,
    selection: Option<Value>,
}

#[derive(Default)]
struct ListBuffer {
    rows: Vec<Value>,
    pages: usize,
    wanted: usize,
    returning: Option<Value>,
    background: bool,
    restarted: bool,
    more: bool,
}

struct NavigationLayer {
    location: Location,
    position: Option<ListPosition>,
    inspector: Option<Inspector>,
    inspector_trail: Vec<Inspector>,
    mode: Mode,
    search: Option<Box<search::Search>>,
}

fn take_field(value: &mut Value, key: &str) -> Value {
    value.get_mut(key).map(Value::take).unwrap_or(Value::Null)
}

fn take_rows(data: &mut Value) -> Vec<Value> {
    let field = if data["items"].is_array() {
        "items"
    } else {
        "events"
    };
    match take_field(data, field) {
        Value::Array(rows) => rows,
        _ => Vec::new(),
    }
}

pub(super) const MAX_SELECTION_PAGES: usize = 16;

#[derive(Default)]
pub(super) struct ListViewport {
    first: usize,
    new_rows: usize,
}

impl ListViewport {
    fn refresh(&mut self, old: &[Value], rows: &[Value]) {
        if !old.is_empty() {
            self.new_rows += new_before(old, rows, self.first);
        }
    }

    pub fn marker(&mut self, first: usize) -> Option<String> {
        self.first = first;
        if first == 0 {
            self.new_rows = 0;
        }
        (self.new_rows > 0).then(|| format!("↑ {} new", self.new_rows))
    }
}

fn new_before(old: &[Value], rows: &[Value], index: usize) -> usize {
    let known = old.iter().map(list_identity).collect::<HashSet<_>>();
    let mut seen = 0;
    let mut added = 0;
    for row in rows {
        if known.contains(&list_identity(row)) {
            if seen == index {
                break;
            }
            seen += 1;
        } else {
            added += 1;
        }
    }
    added
}

fn seek_selection(old: &[Value], rows: &[Value], index: usize, extra_pages: usize) -> bool {
    extra_pages < MAX_SELECTION_PAGES
        && old.get(index).is_some_and(|selected| {
            let key = list_identity(selected);
            !rows.iter().any(|row| list_identity(row) == key)
                && rows.len() <= index + new_before(old, rows, index)
        })
}

pub(super) const REGISTER_ROW_FIELD: &str = "register";
/// From this many unreadable projects a view over several projects shows one line in place of the banners.
pub(super) const UNAVAILABLE_LINE_FROM: usize = 2;
pub(super) const REGISTER_ROW_LABEL: &str = "Register project…";

fn list_identity(row: &Value) -> Value {
    let mut key = serde_json::Map::new();
    for field in [
        "project",
        "id",
        "task_id",
        "event_id",
        "source_id",
        "start_byte",
        "queue",
        "name",
        "option",
        "more_decisions",
        "page_owner",
    ] {
        if let Some(value) = row.get(field) {
            key.insert(field.into(), value.clone());
        }
    }
    Value::Object(key)
}

pub(super) enum Mode {
    Browse,
    Form(Box<Form>),
}
impl Mode {
    fn form(form: Form) -> Self {
        Self::Form(Box::new(form))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Layer {
    Browse,
    Detail,
    Decision,
    Task,
    Form,
    Search,
    Commands,
    MoveResult,
    Review,
    Projects,
    Unavailable,
    Actions,
    RemoveLink,
    Discard,
    Keys,
}

impl Layer {
    fn for_view(view: &View) -> Self {
        match view {
            View::Decision => Self::Decision,
            View::File | View::HistoryEvent | View::History => Self::Detail,
            _ => Self::Browse,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct InspectorId(u64);

impl Pending {
    fn is_tree(&self) -> bool {
        matches!(self, Self::TreePage { .. } | Self::TreeFilter(_))
    }
}

enum DetailRead {
    File(Value),
    History(Value),
}

enum Pending {
    TreePage {
        owner: Value,
        more: bool,
    },
    TreeFilter(bool),
    InspectMore(TaskList),
    Detail(DetailRead),
    SearchFile(String),
    UnlinkSource,
    Unlink,
    Read(bool),
    Replace(Box<ListBuffer>),
    TimelineFilter {
        filter: Value,
        from_form: bool,
    },
    Rebase,
    RebaseDecision,
    EditLatest(Vec<Value>),
    Prepare {
        write: TaskWriteRequest,
        scope: Value,
    },
    Form,
    Answer {
        choice: String,
    },
    AnswerConflict {
        choice: String,
    },
    DecisionContext,
}

enum Connection {
    Starting,
    AwaitingEvents {
        overview_loaded: bool,
        notice: Option<String>,
    },
    AwaitingOverview {
        notice: Option<String>,
    },
    Online,
}

/// Where the TUI was launched from; resolved against the registry on the first overview.
pub(super) enum Start {
    Workspace,
    Project(String),
    Directory(PathBuf),
}

pub(super) struct App {
    pub loc: Location,
    pub tree: tree::TaskTree,
    pub pages: workspace::WorkspacePages,
    pub inspector: Option<Inspector>,
    pub(super) tree_states: HashMap<String, tree::TaskTree>,
    pub project_filter: String,
    trail: Vec<NavigationLayer>,
    notice: Option<String>,
    pub port: Option<u16>,
    pub projects: Vec<String>,
    labels: HashMap<String, String>,
    pub mode: Mode,
    layers: Vec<Layer>,
    focused_project: Option<usize>,
    pub rows: Vec<Value>,
    pub scroll: u16,
    pub reveal_selection: bool,
    pub viewport: ListViewport,
    loaded_pages: usize,
    missing_selection: Option<Value>,
    pub search: Option<Box<search::Search>>,
    pub commands: Option<commands::Commands>,
    pub theme: super::Theme,
    pub prompt: Option<String>,
    pub status: String,
    pub error: bool,
    pub next: Value,
    connection: Connection,
    pub updated: Option<std::time::Instant>,
    pub unregistered: bool,
    inspector_trail: Vec<Inspector>,
    next_inspector: u64,
    refresh: RefreshQueue,
    pub overview: Option<Overview>,
    pub overview_error: Option<String>,
    decision_limit: usize,
    pub project_keys: HashMap<String, String>,
    pub toast: Option<Toast>,
    pub deferred: Option<String>,
    draft_request: Option<(u64, DraftRead)>,
    pub time: LocalTime,
    timeline_details: Option<Value>,
    pub timeline_restarted: bool,
    actions: Option<usize>,
    action_target: Option<task_write::TaskTarget>,
    quick_answer: bool,
    link_confirmation: Option<task_write::LinkConfirmation>,
    link_choices: Option<task_write::LinkChoices>,
    list_epoch: u64,
    building_list_refresh: bool,
    help: Option<usize>,
    review: Option<AnswerReview>,
    pub answer_conflict: Option<String>,
    pub decision_expanded: bool,
    pub position_chosen: bool,
    pub last_option_offset: u16,
    pub visible_options: usize,
    pub option_area: (u16, u16),
    pub decision_context_hint: bool,
    /// The frame clock of the state glyphs; `off` unless the run loop sets it.
    pub animation: super::animation::Animation,
    /// Whether the last draw showed a glyph that moves, so the run loop redraws on the frame interval.
    pub animated_on_screen: std::cell::Cell<bool>,
    pub unavailable_cursor: usize,
    pub decision_context: Option<Value>,
    pub move_result: Option<MoveResult>,
    pub quit: bool,
    pub requests: Vec<(u64, Query)>,
    generation: u64,
    pending: Option<Pending>,
    next_background: u64,
    start: Start,
    pinned_project: Option<String>,
}
pub(super) fn owner_id(row: &Value) -> &Value {
    if row["task"].is_string() {
        &row["task"]
    } else if row["task_id"].is_string() {
        &row["task_id"]
    } else {
        &row["id"]
    }
}
pub(super) fn task_label(row: &Value) -> String {
    owner_id(row).as_str().unwrap_or_default().to_owned()
}
pub(super) use crate::vocabulary::display_status;

pub(super) fn validate_reply(reply: Reply) -> Result<Reply> {
    match &reply {
        Reply::Overview(overview) => {
            ensure!(
                overview.status["counts"]["open_decisions"].is_u64(),
                "Missing or invalid counts.open_decisions in workspace overview"
            );
            ensure!(
                overview.status["counts"]["blocked"].is_u64(),
                "Missing or invalid counts.blocked in workspace overview"
            );
            ensure!(
                overview.status["counts"]["attention"].is_u64(),
                "Missing or invalid counts.attention in workspace overview"
            );
            for row in overview.status["projects"]
                .as_array()
                .context("Missing workspace projects")?
            {
                ensure!(row["project"].is_string(), "Invalid workspace project");
                let error = &row["error"];
                ensure!(
                    error.is_null() || error["message"].is_string() && error["fix"].is_string(),
                    "Invalid project error"
                );
                if error.is_null() {
                    for field in ["open_tasks", "open_decisions", "blocked", "attention"] {
                        ensure!(
                            row[field].is_u64(),
                            "Missing or invalid {field} in a workspace project"
                        );
                    }
                }
            }
            for flow in &overview.flows {
                validate_flow(flow)?;
            }
            for field in ["blocked", "in_progress_roots", "decisions_open", "recent"] {
                if !overview.status[field].is_null() {
                    ensure!(
                        overview.status[field]
                            .as_array()
                            .is_some_and(|rows| rows.iter().all(Value::is_object)),
                        "Invalid workspace {field}"
                    );
                }
            }
        }
        Reply::TaskWriteDetails(details) => {
            validate_row(&details.record)?;
            ensure!(details.record["id"].is_string(), "Missing task ID");
            for row in &details.links {
                validate_link(row)?;
            }
            for row in details.candidates.iter().chain(&details.branch) {
                ensure!(row["id"].is_string(), "Invalid task ID");
            }
        }
        Reply::EditLatest(latest) => ensure!(latest.record["id"].is_string(), "Missing edit ID"),
        Reply::Settings(settings) => ensure!(
            settings.semantic_search || settings.semantic_fix.is_some(),
            "Missing search fix"
        ),
        Reply::Data(_) => {}
    }
    Ok(reply)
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

fn validate_link(row: &Value) -> Result<()> {
    ensure!(
        row["source"].is_string() && row["target"].is_string() && row["relation"].is_string(),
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

fn validate_page(data: &Value, list: TaskList) -> Result<()> {
    let cursor = &data["next_cursor"];
    ensure!(
        cursor.is_null() || cursor.is_object() || cursor.is_string(),
        "Invalid page cursor"
    );
    let items = &data[list.rows()];
    let rows = items.as_array().context("Missing page rows")?;
    for row in rows {
        validate_row(row)?;
        match list {
            TaskList::Children | TaskList::Decisions | TaskList::OpenDecisions => {
                ensure!(row["id"].is_string(), "Invalid task ID")
            }
            TaskList::Files => ensure!(row["name"].is_string(), "Invalid file name"),
            TaskList::Links => validate_link(row)?,
            TaskList::History => ensure!(
                row["id"].is_null() || row["id"].is_u64(),
                "Invalid history ID"
            ),
            _ => {}
        }
    }
    if matches!(list, TaskList::Timeline | TaskList::Log) {
        validate_events(items)?;
    }
    Ok(())
}

fn validate_task(data: &Value, list: TaskList) -> Result<()> {
    validate_row(&data["record"])?;
    ensure!(data["record"]["id"].is_string(), "Invalid task record");
    ensure!(
        data["work"].is_null() || data["work"].is_object(),
        "Invalid task work"
    );
    if !data["flow"].is_null() {
        validate_flow(&data["flow"])?;
    }
    if !data["page"].is_null() || list != TaskList::OpenDecisions {
        validate_page(&data["page"], list)?;
    }
    for (key, list) in [
        ("children", TaskList::Children),
        ("links", TaskList::Links),
        ("history", TaskList::History),
    ] {
        if !data["work"][key].is_null() {
            validate_page(&data["work"][key], list)?;
        }
    }
    Ok(())
}

fn validate_list(data: &Value, view: &View) -> Result<()> {
    match view {
        View::Timeline => validate_page(data, TaskList::Timeline),
        View::ProjectFiles => validate_page(data, TaskList::Files),
        View::Inbox(_) => validate_page(data, TaskList::Decisions),
        View::AllTasks(_) => {
            validate_page(data, TaskList::Children)?;
            for row in data["items"].as_array().context("Missing tasks")? {
                ensure!(row["project"].is_string(), "Missing workspace task project");
            }
            Ok(())
        }
        View::History if data["items"].is_array() => validate_events(&data["items"]),
        View::History => validate_page(data, TaskList::History),
        View::Decision => {
            ensure!(data["id"].is_string(), "Invalid decision ID");
            Ok(())
        }
        _ => Ok(()),
    }
}

fn validate_events(items: &Value) -> Result<()> {
    for row in items.as_array().context("Missing timeline items")? {
        ensure!(
            row["type"].as_str().is_some_and(|s| !s.is_empty()),
            "Missing timeline event type"
        );
        ensure!(
            row["event_id"].as_str().is_some_and(|s| !s.is_empty()),
            "Missing timeline event ID"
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
        for field in ["author", "wait", "artifact_change"] {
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
    }
    Ok(())
}
pub(super) fn author_label(author: &Value) -> String {
    if author["kind"] == "owner" {
        "You".into()
    } else if let Some(agent) = author["agent"].as_str() {
        agent.to_owned()
    } else {
        crate::vocabulary::author_label(author)
    }
}
#[cfg(test)]
pub(super) use navigation::event_summary as event_label;
pub(super) use navigation::{
    event_author, event_detail, event_name, event_target, history_row, status_event_target,
    timed_event, timeline_action,
};
pub(super) fn project_name(s: &str) -> &str {
    std::path::Path::new(s)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(s)
}
pub(super) fn unavailable_title(count: usize) -> String {
    format!("Unavailable projects: {count}")
}

pub(super) fn row_title(v: &Value, now: Option<jiff::Timestamp>) -> String {
    if let Some(s) = v.as_str() {
        return project_name(s).into();
    }
    if let Some(s) = v["snippet"].as_str() {
        return s.to_owned();
    }
    if v["event_id"].is_string() {
        return timed_event(v, now);
    }
    if v["type"] == "decision"
        && let Some(q) = v["title"].as_str()
    {
        return q.to_owned();
    }
    if v["type"].is_string() && v["id"].is_number() {
        return timed_event(v, now);
    }
    if let Some(event) = v.get("event") {
        return timed_event(event, now);
    }
    for k in ["title", "description", "text", "name", "path", "type"] {
        if let Some(s) = v[k].as_str() {
            return s.to_string();
        }
    }

    let id = task_label(v);
    if !id.is_empty() {
        return id;
    }
    v.to_string()
}
impl App {
    pub fn new(start: Start, zone: jiff::tz::TimeZone) -> Self {
        let explicit = matches!(start, Start::Project(_));
        let mut s = Self {
            tree: tree::TaskTree::default(),
            pages: workspace::WorkspacePages::default(),
            inspector: None,
            tree_states: HashMap::new(),
            project_filter: String::new(),
            loc: Location {
                project: match &start {
                    Start::Project(path) => Some(path.clone()),
                    _ => None,
                },
                view: if explicit {
                    View::Tree(TaskFilter::Current)
                } else {
                    View::Workspace
                },
                owner: Value::Null,
                index: 0,
                project_timeline_tab: false,
                decision_filter: DecisionFilter::Open,
                past_unavailable_line: false,
            },
            trail: vec![],
            notice: None,
            port: None,
            projects: vec![],
            labels: HashMap::new(),
            mode: Mode::Browse,
            layers: vec![Layer::Browse],
            focused_project: None,
            rows: vec![],
            scroll: 0,
            reveal_selection: false,
            viewport: ListViewport::default(),
            loaded_pages: 0,
            missing_selection: None,
            search: None,
            commands: None,
            theme: super::Theme::Terminal,
            prompt: None,
            status: String::new(),
            error: false,
            next: Value::Null,
            connection: Connection::Starting,
            updated: None,
            unregistered: false,
            inspector_trail: Vec::new(),
            next_inspector: 0,
            refresh: RefreshQueue::default(),
            overview: None,
            overview_error: None,
            decision_limit: 12,
            project_keys: HashMap::new(),
            toast: None,
            deferred: None,
            draft_request: None,
            time: LocalTime::new(zone),
            timeline_details: None,
            timeline_restarted: false,
            actions: None,
            action_target: None,
            quick_answer: false,
            link_confirmation: None,
            link_choices: None,
            list_epoch: 0,
            building_list_refresh: false,
            help: None,
            review: None,
            answer_conflict: None,
            decision_expanded: false,
            position_chosen: false,
            last_option_offset: 0,
            visible_options: 0,
            option_area: (0, 0),
            decision_context_hint: false,
            animation: super::animation::Animation::off(),
            animated_on_screen: std::cell::Cell::new(false),
            unavailable_cursor: 0,
            decision_context: None,
            move_result: None,
            quit: false,
            requests: vec![],
            generation: 0,
            pending: None,
            next_background: u64::MAX,
            start,
            pinned_project: None,
        };
        s.refresh.queued.all = true;
        s.refresh_if_changed();
        s
    }
    pub fn trail_is_empty(&self) -> bool {
        self.trail.is_empty()
    }

    pub fn top_layer(&self) -> Layer {
        *self.layers.last().expect("base layer")
    }

    pub fn content_layer(&self) -> Layer {
        self.layers
            .iter()
            .rev()
            .copied()
            .find(|layer| *layer <= Layer::Review)
            .expect("content layer")
    }

    pub fn has_layer(&self, layer: Layer) -> bool {
        self.layers.contains(&layer)
    }

    pub fn set_layer(&mut self, layer: Layer, visible: bool) {
        match (self.layers.binary_search(&layer), visible) {
            (Ok(index), false) => {
                self.layers.remove(index);
            }
            (Err(index), true) => {
                self.toast = None;
                self.layers.insert(index, layer);
            }
            _ => return,
        }
        self.cancel_prepare();
    }

    pub fn set_mode(&mut self, mode: Mode) -> Mode {
        self.set_layer(Layer::Form, matches!(mode, Mode::Form(_)));
        let previous = std::mem::replace(&mut self.mode, mode);
        if matches!(previous, Mode::Form(_)) && !matches!(self.mode, Mode::Form(_)) {
            self.error = false;
            self.deferred = None;
            self.draft_request = None;
        }
        previous
    }

    pub fn action_selection(&self) -> usize {
        self.actions.expect("Actions layer")
    }

    pub fn set_actions(&mut self, selected: Option<usize>) {
        if selected.is_some() && self.actions.is_none() {
            self.action_target = self.target();
        }
        if selected.is_none() {
            self.action_target = None;
        }
        self.set_layer(Layer::Actions, selected.is_some());
        self.actions = selected;
        if selected.is_none() {
            self.link_choices = None;
        }
    }

    pub fn focused_project(&self) -> Option<usize> {
        self.focused_project
    }

    pub fn project_popup(&self) -> bool {
        self.has_layer(Layer::Projects)
    }

    pub fn set_focused_project(&mut self, selected: Option<usize>, popup: bool) {
        self.set_layer(Layer::Projects, popup);
        self.focused_project = selected;
    }

    pub fn unavailable_rows(&self) -> Vec<&Value> {
        self.overview
            .iter()
            .flat_map(|overview| overview.projects())
            .filter(|row| row["error"].is_object() && self.in_scope(row))
            .collect()
    }

    /// Whether the unavailable-projects line stands in for the banners in the current view.
    pub fn unavailable_line_applies(&self) -> bool {
        self.loc.project.is_none()
            && matches!(
                self.loc.view,
                View::Workspace
                    | View::Inbox(_)
                    | View::Timeline
                    | View::AllTasks(_)
                    | View::AllFlows(_)
            )
            && self.unavailable_rows().len() >= UNAVAILABLE_LINE_FROM
    }

    pub fn unavailable_line_selected(&self) -> bool {
        self.inspector.is_none()
            && !self.loc.past_unavailable_line
            && self.unavailable_line_applies()
    }

    fn move_over_unavailable_line(&mut self, by: isize) -> bool {
        if !self.unavailable_line_applies() || self.top_layer() != Layer::Browse {
            return false;
        }
        if self.unavailable_line_selected() {
            if by > 0 && !self.rows.is_empty() {
                self.loc.past_unavailable_line = true;
                if by == isize::MAX {
                    self.move_by(by);
                }
            }
            return true;
        }
        let at_top = self.rows.is_empty()
            || (by < 0 && self.moved_index(&self.rows, self.loc.index, by) == self.loc.index);
        if by < 0 && at_top {
            self.loc.past_unavailable_line = false;
            return true;
        }
        false
    }

    pub fn open_unavailable(&mut self) {
        self.unavailable_cursor = 0;
        self.set_layer(Layer::Unavailable, true);
    }

    pub fn close_unavailable(&mut self) {
        self.set_layer(Layer::Unavailable, false);
    }

    fn move_unavailable(&mut self, by: isize) {
        let last = self.unavailable_rows().len().saturating_sub(1);
        self.unavailable_cursor = match by {
            isize::MIN => 0,
            isize::MAX => last,
            by => self.unavailable_cursor.saturating_add_signed(by).min(last),
        };
    }

    pub fn keys_scroll(&self) -> usize {
        self.help.expect("keys layer")
    }

    pub fn set_keys(&mut self, scroll: Option<usize>) {
        self.set_layer(Layer::Keys, scroll.is_some());
        self.help = scroll;
    }

    pub fn toggle_keys(&mut self) {
        self.set_keys(self.help.is_none().then_some(0));
    }

    pub fn review(&self) -> &AnswerReview {
        self.review.as_ref().expect("review layer")
    }

    pub fn review_mut(&mut self) -> &mut AnswerReview {
        self.review.as_mut().expect("review layer")
    }

    pub fn close_review(&mut self) -> Option<AnswerReview> {
        self.set_layer(Layer::Review, false);
        self.review.take()
    }

    pub fn on_decision_card(&self) -> bool {
        self.loc.view == View::Decision && self.inspector.is_none()
    }

    pub fn top_bar_location(&self) -> &Location {
        std::iter::once(&self.loc)
            .chain(self.trail.iter().rev().map(|layer| &layer.location))
            .find(|location| Layer::for_view(&location.view) == Layer::Browse)
            .unwrap_or(&self.loc)
    }

    pub fn top_bar_view(&self) -> &View {
        &self.top_bar_location().view
    }
    pub fn set_view(&mut self, view: View) {
        self.pages.invalidate_selection();
        self.prompt = None;
        self.quick_answer = false;
        if self.loc.view == View::Timeline {
            self.timeline_details = None;
            self.timeline_restarted = false;
        }
        self.viewport = ListViewport::default();
        self.missing_selection = None;
        self.layers[0] = Layer::for_view(&view);
        self.loc.view = view;
    }

    /// Applies the launch location to the first overview, once, and only while nothing was navigated.
    fn resolve_start(&mut self, projects: &[String]) -> Option<String> {
        match std::mem::replace(&mut self.start, Start::Workspace) {
            Start::Workspace => {}
            Start::Directory(directory) => {
                if self.loc.view != View::Workspace
                    || self.loc.project.is_some()
                    || !self.trail_is_empty()
                    || self.top_layer() != Layer::Browse
                {
                    return None;
                }
                match crate::ledger::containing_project(&directory, projects) {
                    Ok(Containing::Registered(project)) => {
                        let project = project.to_owned();
                        self.pinned_project = Some(project.clone());
                        self.loc.project = Some(project);
                    }
                    Ok(Containing::UnregisteredRoot(root)) => {
                        return self.scope_to_unregistered(root);
                    }
                    Ok(Containing::Outside) => {}
                    Err(error) => return Some(format!("resolve working directory: {error}")),
                }
            }
            Start::Project(path) => {
                if self.loc.project.as_deref() != Some(path.as_str()) || !self.trail_is_empty() {
                    return None;
                }
                match crate::ledger::containing_project(Path::new(&path), projects) {
                    Ok(Containing::Registered(project)) if project != path => {
                        self.tree = tree::TaskTree::default();
                        self.tree_states.remove(&path);
                        self.loc.project = Some(project.to_owned());
                    }
                    Ok(Containing::Registered(_) | Containing::Outside) => {}
                    Ok(Containing::UnregisteredRoot(root)) => {
                        return self.scope_to_unregistered(root);
                    }
                    Err(error) => return Some(format!("resolve project: {error}")),
                }
            }
        }
        None
    }

    fn scope_to_unregistered(&mut self, root: PathBuf) -> Option<String> {
        match root.into_os_string().into_string() {
            Ok(root) => {
                self.loc.project = Some(root);
                None
            }
            Err(_) => Some("project path must be UTF-8".into()),
        }
    }

    fn set_projects(&mut self, mut projects: Vec<String>) {
        projects.sort();
        projects.dedup();
        if let Some(index) = self
            .pinned_project
            .as_ref()
            .and_then(|pinned| projects.iter().position(|project| project == pinned))
        {
            let pinned = projects.remove(index);
            projects.insert(0, pinned);
        }
        let suffixes = |p: &str| {
            p.rmatch_indices('/')
                .map(|(i, _)| i + 1)
                .filter(|i| *i < p.len())
                .collect::<Vec<_>>()
        };
        let mut counts = HashMap::<&str, usize>::new();
        for p in &projects {
            for i in suffixes(p) {
                *counts.entry(&p[i..]).or_default() += 1;
            }
        }
        self.labels = projects
            .iter()
            .map(|p| {
                let label = suffixes(p)
                    .into_iter()
                    .map(|i| &p[i..])
                    .find(|part| counts[part] == 1)
                    .unwrap_or(p);
                (p.clone(), label.to_owned())
            })
            .collect();
        self.projects = projects;
    }
    pub fn visible_projects(&self) -> Vec<usize> {
        let query = self.project_filter.to_lowercase();
        self.projects
            .iter()
            .enumerate()
            .filter(|(_, p)| p.to_lowercase().contains(&query))
            .map(|(i, _)| i)
            .collect()
    }
    pub fn distinct_key(&self, path: &str) -> &str {
        self.project_keys
            .get(path)
            .filter(|k| !k.eq_ignore_ascii_case(self.label(path)))
            .map_or("", String::as_str)
    }
    pub fn label<'a>(&'a self, project: &'a str) -> &'a str {
        self.labels
            .get(project)
            .map(String::as_str)
            .unwrap_or_else(|| project_name(project))
    }
    pub fn cancel_prepare(&mut self) {
        if matches!(self.pending, Some(Pending::Prepare { .. })) {
            self.discard_pending();
            self.status.clear();
        }
    }
    fn discard_pending(&mut self) {
        match self.pending.take() {
            Some(Pending::Replace(mut buffer)) => {
                buffer.rows.clear();
                buffer.pages = 0;
                buffer.restarted = false;
                self.refresh.interrupted_list = Some(buffer);
            }
            Some(pending) if pending.is_tree() => self.tree.interrupt(),
            _ => {}
        }
        self.generation += 1;
    }

    fn invalidate_list(&mut self) {
        self.refresh.interrupted_list = None;
        self.refresh.more = None;
        if self
            .refresh
            .list
            .as_ref()
            .is_some_and(|list| list.epoch == self.list_epoch && list.pending.is_tree())
        {
            self.tree.interrupt();
        }
        self.list_epoch += 1;
    }

    pub fn idle_tick(&mut self) {
        for id in std::mem::take(&mut self.refresh.failed_tasks) {
            if !self.refresh.tasks.contains(&id) {
                self.refresh.tasks.push_back(id);
            }
        }
        for scope in std::mem::take(&mut self.refresh.failed_lists) {
            self.mark_list_needed(scope);
        }
    }

    fn mark_list_needed(&mut self, scope: ListScope) {
        if !self.refresh.list_needed.contains(&scope) {
            self.refresh.list_needed.push(scope);
        }
    }

    fn take_list_needed(&mut self, scope: &ListScope) -> bool {
        let before = self.refresh.list_needed.len();
        self.refresh.list_needed.retain(|needed| needed != scope);
        self.refresh.list_needed.len() != before
    }

    fn request(&mut self, why: Pending, query: Query) {
        if self.building_list_refresh {
            let id = self.background(query);
            assert!(self.refresh.list.is_none(), "one list refresh");
            self.refresh.list = Some(ListRefresh {
                id,
                pending: why,
                epoch: self.list_epoch,
                scope: self.loc.list_scope(),
                result: None,
            });
            return;
        }
        let list_read = matches!(
            why,
            Pending::Read(_) | Pending::Replace(_) | Pending::TimelineFilter { .. }
        );
        let reloaded_scope = match &why {
            Pending::Read(false) | Pending::Replace(_) => Some(self.loc.list_scope()),
            Pending::TimelineFilter { filter, .. } => Some(ListScope {
                view: View::Timeline,
                project: self.loc.project.clone(),
                owner: filter.clone(),
            }),
            _ => None,
        };
        // A new tree request already owns the replacement build.
        if why.is_tree() {
            self.generation += 1;
            self.list_epoch += 1;
            if matches!(why, Pending::TreePage { ref owner, more: false } if owner.is_null())
                || matches!(why, Pending::TreeFilter(false))
            {
                let scope = self.loc.list_scope();
                self.refresh.failed_lists.retain(|s| s != &scope);
                self.take_list_needed(&scope);
                if self
                    .refresh
                    .list
                    .as_ref()
                    .is_some_and(|r| r.pending.is_tree())
                {
                    self.refresh.list = None;
                }
            }
        } else {
            self.discard_pending();
            if list_read {
                self.invalidate_list();
            }
            if let Some(scope) = reloaded_scope {
                self.refresh.failed_lists.retain(|failed| failed != &scope);
                self.take_list_needed(&scope);
            }
        }
        self.pending = Some(why);
        self.requests.push((self.generation, query));
        self.status = "Loading…".into();
        self.error = false;
    }

    fn background(&mut self, query: Query) -> u64 {
        let id = self.next_background;
        self.next_background -= 1;
        self.requests.push((id, query));
        id
    }
    pub fn changed(&mut self, update: super::changes::Update) {
        use super::changes::Update;
        match update {
            Update::Offline(message) => {
                self.connection = Connection::AwaitingEvents {
                    overview_loaded: false,
                    notice: Some(message),
                };
            }
            Update::Online => {
                self.reload_search_settings();
                self.refresh.generations.clear();
                self.connection =
                    match std::mem::replace(&mut self.connection, Connection::Starting) {
                        Connection::Starting => Connection::AwaitingOverview { notice: None },
                        Connection::AwaitingEvents {
                            overview_loaded: true,
                            notice: None,
                        } => Connection::Online,
                        Connection::AwaitingEvents { notice, .. } => {
                            self.refresh.queued.all = true;
                            Connection::AwaitingOverview { notice }
                        }
                        state => state,
                    };
            }
            Update::Changed {
                project,
                generation,
            } => {
                if let Some(previous) = self.refresh.generations.get(&project)
                    && matches!((*previous, generation), (Some(a), Some(b)) if a >= b)
                {
                    return;
                }
                self.refresh.generations.insert(project.clone(), generation);
                self.refresh.queued.projects.insert(project);
            }
        }
    }

    pub fn connected(&self) -> bool {
        matches!(self.connection, Connection::Online)
    }

    pub(in crate::tui) fn refuse_offline_write(&mut self) -> bool {
        let Some(reason) = self.connection_notice().map(str::to_owned) else {
            return false;
        };
        self.toast(format!(
            "Writes are disabled: Ori daemon is not reachable ({reason})."
        ));
        true
    }

    pub fn connection_notice(&self) -> Option<&str> {
        match &self.connection {
            Connection::AwaitingEvents { notice, .. } | Connection::AwaitingOverview { notice } => {
                notice.as_deref()
            }
            Connection::Starting | Connection::Online => None,
        }
    }

    fn overview_failed(&mut self, error: anyhow::Error) {
        let notice = if error.is::<Unreachable>() {
            Some(error.to_string())
        } else {
            self.overview_error = Some(format!("Could not refresh the workspace. {error:#}"));
            self.connection_notice().map(str::to_owned)
        };
        self.connection = match self.connection {
            Connection::AwaitingOverview { .. } | Connection::Online => {
                Connection::AwaitingOverview { notice }
            }
            _ => Connection::AwaitingEvents {
                overview_loaded: false,
                notice,
            },
        };
    }

    pub fn retry(&mut self) {
        self.refresh.queued.all = true;
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            expires: Instant::now() + TOAST_DURATION,
        });
    }

    pub fn refresh_if_changed(&mut self) {
        if self.has_layer(Layer::Unavailable)
            && self.unavailable_rows().len() < UNAVAILABLE_LINE_FROM
        {
            self.close_unavailable();
        }
        if self.saving() || self.busy() {
            return;
        }
        if std::mem::take(&mut self.refresh.open_view) {
            self.load(false);
        } else if self.top_layer() == Layer::Browse
            && let Some(buffer) = self.refresh.interrupted_list.take()
        {
            self.read_page(Pending::Replace(buffer), Value::Null);
        } else if self.tree.interrupted
            && matches!(self.loc.view, View::Tree(_))
            && self.top_layer() == Layer::Browse
        {
            self.refresh_tree();
        }
        if self.busy() || self.refresh.fetching.is_some() || !self.finish_inspector_refresh() {
            return;
        }
        if let Some((overview, scope)) = self.refresh.received.take() {
            self.apply_overview(overview, scope);
        }
        if self.top_layer() == Layer::Browse
            && let Some(path) = self.refresh.removed_project.take()
            && self.loc.project.as_ref() == Some(&path)
            && !self.projects.contains(&path)
        {
            self.select_scope(0);
            self.trail
                .retain(|layer| layer.location.project.as_ref() != Some(&path));
        }
        if self.busy() || !self.finish_list_refresh() {
            return;
        }
        if !self.dirty_draft()
            && let Some(draft) = self.refresh.deferred.take()
        {
            self.deferred = None;
            self.draft_request = None;
            if draft.decision
                && self.loc.view == View::Decision
                && self.loc.project.as_deref() == Some(&draft.project)
                && owner_id(&self.loc.owner) == &draft.task
            {
                self.mark_list_needed(self.loc.list_scope());
            } else if let Some(task) = &self.inspector
                && task.project == draft.project
                && owner_id(&task.record) == &draft.task
                && !self.refresh.tasks.contains(&task.id)
            {
                self.refresh.tasks.push_back(task.id);
            } else if self.inspector.is_none()
                && self.loc.project.as_deref() == Some(&draft.project)
                && self.refreshable_list()
            {
                self.mark_list_needed(self.loc.list_scope());
            }
        }
        let overview_queued = self.refresh.queued.all || !self.refresh.queued.projects.is_empty();
        if !overview_queued
            && self.refreshable_list()
            && self.take_list_needed(&self.loc.list_scope())
        {
            self.refresh_list(true);
            if self.refresh.list.is_some() {
                return;
            }
        }
        if let Some(scope) = self.refresh.layers.take() {
            self.queue_task_layers(&scope);
        }
        if self.refresh_next_task() {
            return;
        }
        if overview_queued {
            let scope = std::mem::take(&mut self.refresh.queued);
            let id = self.background(Query::Overview {
                needs_you: self.loc.view == View::Workspace,
            });
            self.refresh.fetching = Some((id, scope));
        }
    }

    fn apply_overview(&mut self, overview: Overview, scope: RefreshScope) {
        let first_overview = self.overview.is_none();
        self.project_keys.clear();
        let focused_project = self
            .focused_project
            .and_then(|index| self.projects.get(index))
            .cloned();
        let projects: Vec<_> = overview
            .projects()
            .iter()
            .map(|row| {
                let project = row["project"].as_str().expect("overview project path");
                if let Some(key) = row["key"].as_str() {
                    self.project_keys.insert(project.to_owned(), key.to_owned());
                }
                if row["error"].is_null() && self.project_error(project).is_some() {
                    let label = self.label(project).to_owned();
                    self.toast(format!("{label} is readable again."));
                }
                project.to_owned()
            })
            .collect();
        if let Some(project) = &self.loc.project
            && self.projects.contains(project)
            && !projects.contains(project)
        {
            self.refresh.removed_project = Some(project.clone());
        }
        self.trail.retain(|layer| {
            layer
                .location
                .project
                .as_ref()
                .is_none_or(|path| !self.projects.contains(path) || projects.contains(path))
        });
        let start_error = self.resolve_start(&projects);
        self.set_projects(projects);
        let focused_project = focused_project
            .and_then(|project| self.projects.iter().position(|path| path == &project));
        self.unregistered = self
            .loc
            .project
            .as_ref()
            .is_some_and(|p| !self.projects.contains(p));
        self.set_focused_project(focused_project, self.project_popup());
        self.overview = Some(overview);
        self.overview_error = None;
        self.connection = match std::mem::replace(&mut self.connection, Connection::Starting) {
            Connection::Starting => Connection::AwaitingEvents {
                overview_loaded: true,
                notice: None,
            },
            Connection::AwaitingEvents { notice, .. } => Connection::AwaitingEvents {
                overview_loaded: true,
                notice,
            },
            Connection::AwaitingOverview { .. } | Connection::Online => Connection::Online,
        };
        self.updated = Some(Instant::now());

        for layer in &mut self.trail {
            if layer.location.view == View::Timeline
                && scope.includes(layer.location.project.as_deref())
                && let Some(position) = &mut layer.position
            {
                position.saved_page = None;
            }
        }
        for (project, tree) in &mut self.tree_states {
            tree.dirty |= scope.includes(Some(project));
        }
        if !self.unregistered
            && scope.includes(self.loc.project.as_deref())
            && !matches!(self.loc.view, View::Task | View::HistoryEvent | View::File)
        {
            if self.loc.view == View::Workspace {
                self.workspace();
            } else if self.loc.view == View::Decision
                && (self.dirty_draft() || self.review.is_some())
            {
                if self.dirty_draft() {
                    self.defer_draft();
                }
            } else if !self.workspace_overview_rows() {
                if first_overview {
                    self.load(false);
                } else {
                    self.refresh_list(scope.retry.as_ref() != Some(&self.loc.list_scope()));
                }
            }
        }
        if let Some(message) = start_error {
            self.error(message);
        }
        self.refresh.layers = Some(scope);
    }

    pub fn resize_overview(&mut self, limit: usize) {
        if self.decision_limit != limit {
            self.decision_limit = limit;
            if matches!(self.loc.view, View::Workspace)
                && self.loc.owner["needs_counts"].is_array()
                && !self.error
            {
                self.workspace();
            }
        }
    }
    fn workspace(&mut self) {
        let Some(overview) = &self.overview else {
            return;
        };
        if !overview.status["in_progress_roots"].is_array() {
            if self.refresh.fetching.is_none() {
                self.retry();
            }
            return;
        }
        let mut data = if let Some(project) = &self.loc.project {
            let Some(status) = self.project_status() else {
                return;
            };
            let mut data = status.clone();
            data["in_progress_roots"] = overview.status["in_progress_roots"]
                .as_array()
                .expect("loaded roots")
                .iter()
                .filter(|row| row["project"] == *project)
                .cloned()
                .collect();
            data
        } else {
            overview.status.clone()
        };
        data["waiting"] = json!(
            overview
                .waiting()
                .filter(|row| self.in_scope(row))
                .collect::<Vec<_>>()
        );
        let old = list_identity(&self.selected());
        match self.read_overview(&data) {
            Ok(()) => {
                if self.error {
                    self.error = false;
                    self.status.clear();
                }
            }
            Err(error) => self.error(error.to_string()),
        }
        if let Some(index) = self.rows.iter().position(|row| list_identity(row) == old) {
            self.loc.index = index;
        }
    }

    pub fn retryable_view_error(&self) -> bool {
        self.error
            && !self.unregistered
            && !matches!(self.loc.view, View::Task | View::HistoryEvent | View::File)
            && !(self.loc.view == View::Decision && (self.dirty_draft() || self.review.is_some()))
    }

    pub fn project_error(&self, project: &str) -> Option<&Value> {
        self.overview.as_ref()?.projects().iter().find_map(|row| {
            (row["project"] == project && row["error"].is_object()).then_some(&row["error"])
        })
    }

    pub fn unavailable_projects(&self) -> usize {
        self.overview.as_ref().map_or(0, |overview| {
            overview
                .projects()
                .iter()
                .filter(|row| row["error"].is_object())
                .count()
        })
    }

    fn refreshable_list(&self) -> bool {
        !self.unregistered
            && !matches!(
                self.loc.view,
                View::Workspace | View::Task | View::HistoryEvent | View::File
            )
    }

    fn refresh_list(&mut self, background: bool) {
        let scope = self.loc.list_scope();
        self.refresh.failed_lists.retain(|failed| failed != &scope);
        self.take_list_needed(&scope);
        let more = self.refresh.more.as_ref() == Some(&scope);
        if more {
            self.refresh.more = None;
        }
        self.building_list_refresh = true;
        if matches!(self.loc.view, View::Tree(_)) && !self.tree.project.is_empty() {
            self.start_tree(background, false);
        } else {
            self.read_page(
                Pending::Replace(Box::new(ListBuffer {
                    wanted: self.loaded_pages + usize::from(more),
                    more,
                    background,
                    ..ListBuffer::default()
                })),
                Value::Null,
            );
        }
        self.building_list_refresh = false;
    }

    fn follows_top(&self, inspector: Option<InspectorId>) -> bool {
        let (index, details) = match (self.top_layer(), inspector) {
            (Layer::Browse, None) if self.loc.view == View::Timeline => {
                (self.loc.index, self.selected_timeline_details())
            }
            (Layer::Task, Some(id)) => {
                let task = self.inspector.as_ref().expect("task layer");
                if task.id != id
                    || task.tab == TaskTab::Work
                    || task.scroll != 0
                    || task.file.is_some()
                    || task.event_detail.is_some()
                {
                    return false;
                }
                (task.index, task.timeline_details)
            }
            _ => return false,
        };
        index == 0 && !details
    }

    fn finish_list_refresh(&mut self) -> bool {
        if self
            .refresh
            .list
            .as_ref()
            .is_some_and(|refresh| refresh.result.is_none())
        {
            return false;
        }
        if let Some(refresh) = self.refresh.list.take() {
            if self.list_epoch == refresh.epoch {
                if self.loc.view == View::Decision && (self.dirty_draft() || self.review.is_some())
                {
                    if self.dirty_draft() {
                        self.defer_draft();
                    }
                    return true;
                }
                self.building_list_refresh = true;
                self.accept_pending(refresh.pending, refresh.result.expect("list result"));
                self.building_list_refresh = false;
                if self.refresh.list_needed.contains(&refresh.scope) {
                    return false;
                }
            } else if refresh.scope == self.loc.list_scope()
                || self.trail.iter().any(|layer| {
                    layer
                        .position
                        .as_ref()
                        .is_some_and(|position| position.saved_page.is_some())
                        && layer.location.list_scope() == refresh.scope
                })
            {
                self.mark_list_needed(refresh.scope);
            }
        }
        self.refresh.list.is_none()
    }

    fn queue_task_layers(&mut self, scope: &RefreshScope) {
        let below = self
            .trail
            .iter()
            .flat_map(|layer| layer.inspector_trail.iter().chain(&layer.inspector))
            .chain(&self.inspector_trail);
        let below = below
            .filter(|task| scope.includes(Some(&task.project)))
            .map(|task| task.id);
        for id in below {
            if !self.refresh.tasks.contains(&id) {
                self.refresh.tasks.push_back(id);
            }
        }
        if let Some(id) = scope.retry_task
            && let Some(task) = self.inspector_at(id)
        {
            task.read = TaskRead::Requested;
        }
        if self.inspector.is_none()
            && self.draft_form().is_some_and(|form| {
                form.dirty() && scope.includes(form.reload_scope()["project"].as_str())
            })
        {
            self.defer_draft();
        }
        if let Some(task) = &self.inspector
            && scope.includes(Some(&task.project))
            && !self.refresh.tasks.contains(&task.id)
        {
            self.refresh.tasks.push_back(task.id);
        }
    }

    fn inspector_at(&mut self, id: InspectorId) -> Option<&mut Inspector> {
        self.inspector
            .iter_mut()
            .chain(&mut self.inspector_trail)
            .chain(
                self.trail
                    .iter_mut()
                    .flat_map(|layer| layer.inspector.iter_mut().chain(&mut layer.inspector_trail)),
            )
            .find(|task| task.id == id)
    }

    fn queue_inspector(&mut self) {
        let task = self.inspector.as_mut().expect("open inspector");
        task.read = TaskRead::Requested;
        let id = task.id;
        if self
            .refresh
            .inspector
            .as_ref()
            .is_some_and(|r| r.inspector == id)
        {
            self.refresh.inspector = None;
        }
        if !self.refresh.tasks.contains(&id) {
            self.refresh.tasks.push_back(id);
        }
        self.refresh_if_changed();
    }

    fn task_draft(&self, id: InspectorId) -> bool {
        self.dirty_draft()
            && self
                .inspector
                .as_ref()
                .is_some_and(|task| task.id == id && task.loaded)
    }

    #[cfg(test)]
    pub(super) fn queue_current_task_for_test(&mut self) {
        self.refresh
            .tasks
            .push_back(self.inspector.as_ref().unwrap().id);
    }

    fn refresh_next_task(&mut self) -> bool {
        while let Some(id) = self.refresh.tasks.pop_front() {
            if self.task_draft(id) && self.defer_draft() {
                continue;
            }
            let all_links = self.link_confirmation.is_some()
                && self.link_choices.is_some()
                && self.inspector.as_ref().is_some_and(|task| task.id == id);
            self.refresh.failed_tasks.retain(|failed| *failed != id);
            if let Some(inspector) = self.inspector_at(id) {
                let epoch = inspector.read_epoch;
                let query = Query::Task {
                    project: inspector.project.clone(),
                    id: owner_id(&inspector.record).clone(),
                    tab: inspector.tab,
                    loaded: TaskPages {
                        active: inspector.questions.len(),
                        children: task_rows(&inspector.work["children"]["items"]).len(),
                        links: task_rows(&inspector.work["links"]["items"]).len(),
                        all_links,
                        history: task_rows(&inspector.work["history"]["events"]).len(),
                    },
                };
                let inspector_pages = inspector
                    .selected_list_row()
                    .map_or(inspector.questions.len(), |(_, rows, _)| rows.len())
                    .div_ceil(super::service::TASK_PAGE_SIZE as usize)
                    .max(1);
                let read = std::mem::replace(&mut inspector.read, TaskRead::Background);
                let request = self.background(query);
                self.refresh.inspector = Some(InspectLive {
                    buffered: None,
                    read,
                    pages: inspector_pages,
                    more: false,
                    id: request,
                    inspector: id,
                    epoch,
                    result: None,
                });
                return true;
            }
        }
        false
    }

    fn finish_inspector_refresh(&mut self) -> bool {
        let Some(refresh) = &mut self.refresh.inspector else {
            return true;
        };
        let Some(result) = refresh.result.take() else {
            return false;
        };
        let refresh = self.refresh.inspector.take().expect("inspector refresh");
        self.accept_inspector_refresh(refresh, result);
        self.refresh.inspector.is_none()
    }

    fn accept_inspector_refresh(&mut self, mut refresh: InspectLive, result: Result<Reply>) {
        if self.task_draft(refresh.inspector) && self.defer_draft() {
            return;
        }
        let focused = self
            .inspector
            .as_ref()
            .is_some_and(|task| task.id == refresh.inspector);
        let follow = self.follows_top(Some(refresh.inspector));
        let Some(inspector) = self.inspector_at(refresh.inspector) else {
            return;
        };
        if inspector.read_epoch != refresh.epoch {
            return;
        }
        let task = task_label(&inspector.record);
        let mut result = result.and_then(|reply| {
            let Reply::Data(mut data) = reply else {
                anyhow::bail!("Invalid task response")
            };
            if let Some((list, mut buffered)) = refresh.buffered.take() {
                validate_page(&data, list)?;
                let page = buffered
                    .pointer_mut(list.page_path())
                    .context("Missing task page")?;
                page[list.rows()]
                    .as_array_mut()
                    .context("Missing task rows")?
                    .extend(take_rows(&mut data));
                page["next_cursor"] = take_field(&mut data, "next_cursor");
                data = buffered;
            }
            validate_task(&data, inspector.tab.list())?;
            ensure!(
                data["record"]["id"] == *owner_id(&inspector.record),
                "Daemon returned a different task."
            );
            inspector.validate_refresh(&data)?;
            Ok(Reply::Data(data))
        });
        if let Err(error) = &result {
            if refresh.read == TaskRead::Background && inspector.requested_page.is_none() {
                self.refresh.failed_tasks.push(refresh.inspector);
                return;
            }
            if error
                .downcast_ref::<super::service::ServiceError>()
                .is_some_and(|e| e.code == Some(ErrorCode::CursorStale))
                && refresh.read != TaskRead::Restarted
                && !matches!(inspector.requested_page, Some((_, true)))
            {
                if let Some((list, _)) = inspector.requested_page {
                    inspector.restart_page(list);
                }
                inspector.read = TaskRead::Restarted;
                if !self.refresh.tasks.contains(&refresh.inspector) {
                    self.refresh.tasks.push_front(refresh.inspector);
                }
                return;
            }
        }
        if let Ok(Reply::Data(mut data)) = result {
            let extra = inspector
                .requested_page
                .map(|(list, _)| list)
                .filter(|_| !refresh.more);
            let seek = || {
                if follow {
                    return None;
                }
                let (list, old, index) = inspector.selected_list_row()?;
                let page = data.pointer(list.page_path())?;
                seek_selection(old, task_rows(&page[list.rows()]), index, refresh.pages)
                    .then_some(list)
            };
            if let Some(list) = extra.or_else(seek)
                && let Some(cursor) = data
                    .pointer_mut(list.page_path())
                    .and_then(|p| p.get_mut("next_cursor"))
                    .filter(|c| !c.is_null())
            {
                let query = Query::TaskPage {
                    project: inspector.project.clone(),
                    id: owner_id(&inspector.record).clone(),
                    list,
                    cursor: cursor.take(),
                };
                refresh.buffered = Some((list, data));
                refresh.more |= extra.is_some();
                refresh.pages += 1;
                refresh.id = self.background(query);
                self.refresh.inspector = Some(refresh);
                return;
            }
            result = Ok(Reply::Data(data));
        }
        inspector.requested_page = None;
        match result {
            Ok(Reply::Data(mut data))
                if focused
                    && data["record"]["type"] == "decision"
                    && owner_id(&data["record"]) == owner_id(&inspector.record) =>
            {
                let project = inspector.project.clone();
                self.close_inspector();
                self.location(View::Decision, Some(project), data["record"].take());
            }
            Ok(Reply::Data(data)) => {
                let links_read = data["work"]["links"]["items"].is_array();
                inspector.apply_read(data, follow);
                let updated = focused && inspector.error.is_empty();
                if updated
                    && matches!(&self.mode,Mode::Form(form) if form.is_write(TaskWrite::Edit) && !form.dirty() && form.conflict().is_none())
                {
                    let latest = self.inspector.as_ref().unwrap().record.clone();
                    self.reload_task_form(latest);
                }
                if updated && links_read {
                    self.close_missing_link_confirmation();
                }
            }
            Ok(_) => inspector.error = format!("Could not refresh {task}. Invalid task response."),
            Err(error) => inspector.error = format!("Could not refresh {task}. {error:#}"),
        }
    }

    fn draft_form(&self) -> Option<&Form> {
        match &self.mode {
            Mode::Form(form) => Some(form),
            _ => None,
        }
    }

    fn dirty_draft(&self) -> bool {
        self.draft_form().is_some_and(Form::dirty)
            || self
                .review
                .as_ref()
                .is_some_and(|review| review.form.dirty())
    }

    fn defer_draft(&mut self) -> bool {
        let decision = self.loc.view == View::Decision;
        let scope = self.draft_form().map_or_else(
            || json!({"project": self.loc.project, "task": owner_id(&self.loc.owner)}),
            Form::reload_scope,
        );
        let (Some(project), Some(task)) = (scope["project"].as_str(), scope["task"].as_str())
        else {
            return false;
        };
        self.refresh.deferred = Some(DraftRefresh {
            project: project.into(),
            task: task.into(),
            decision,
        });
        if self.draft_request.is_none() && self.deferred.is_none() {
            if decision {
                let id = self.background(Query::Decision(into_arguments(
                    json!({"project":project,"task":task}),
                )));
                self.draft_request = Some((id, DraftRead::Decision));
            } else {
                self.read_draft_history(project, task);
            }
        }
        true
    }

    fn read_draft_history(&mut self, project: &str, task: &str) {
        let id = self.background(Query::Operation {
            name: "task_history".into(),
            args: into_arguments(json!({"project":project,"task":task,"limit":1})),
            edit_fields: None,
        });
        self.draft_request = Some((id, DraftRead::History));
    }

    pub(super) fn task_page_pending(&self) -> bool {
        matches!(self.pending, Some(Pending::InspectMore(_)))
    }

    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn saving(&self) -> bool {
        matches!(
            self.pending,
            Some(
                Pending::Form
                    | Pending::Answer { .. }
                    | Pending::TimelineFilter {
                        from_form: true,
                        ..
                    }
                    | Pending::UnlinkSource
                    | Pending::Unlink
                    | Pending::EditLatest(_)
            )
        )
    }
    pub fn error(&mut self, s: impl Into<String>) {
        let s = s.into();
        if s == "Choose a project first" {
            self.prompt = Some(s);
            return;
        }
        self.status = s;
        self.error = true;
    }
    pub fn selected(&self) -> Value {
        if self.unavailable_line_selected() {
            return Value::Null;
        }
        self.rows
            .get(self.loc.index)
            .cloned()
            .unwrap_or(Value::Null)
    }
    fn item_project(&self, item: &Value) -> Option<String> {
        item["project"]
            .as_str()
            .map(str::to_string)
            .or_else(|| self.loc.project.clone())
    }
    pub fn move_by(&mut self, by: isize) {
        self.reveal_selection = true;
        self.cancel_prepare();
        if self.top_layer() == Layer::Unavailable {
            self.move_unavailable(by);
            return;
        }
        if self.move_over_unavailable_line(by) {
            return;
        }
        if self.rows.is_empty() {
            self.scroll = self
                .scroll
                .saturating_add_signed(by.clamp(i16::MIN as isize, i16::MAX as isize) as i16);
        } else {
            let index = self.moved_index(&self.rows, self.loc.index, by);
            if index != self.loc.index {
                self.select_row(index);
            }
        }
    }

    fn moved_index(&self, rows: &[Value], selected: usize, by: isize) -> usize {
        if matches!(self.loc.view, View::Inbox(_)) {
            let order = self
                .grouped_decisions(rows)
                .into_iter()
                .flat_map(|(_, rows)| rows)
                .collect::<Vec<_>>();
            let index = order
                .iter()
                .position(|index| *index == selected)
                .expect("selected decision");
            order[index.saturating_add_signed(by).min(order.len() - 1)]
        } else {
            selected.saturating_add_signed(by).min(rows.len() - 1)
        }
    }

    fn selected_timeline_details(&self) -> bool {
        self.rows
            .get(self.loc.index)
            .is_some_and(|row| self.timeline_details(row))
    }

    fn restore_selection(&mut self, identity: Option<Value>) -> bool {
        let matched = identity
            .as_ref()
            .and_then(|key| self.rows.iter().position(|row| list_identity(row) == *key));
        let index = matched.unwrap_or(self.loc.index);
        self.select_row(index.min(self.rows.len().saturating_sub(1)));
        if matched.is_none()
            && matches!(
                self.loc.view,
                View::Timeline | View::History | View::Inbox(_)
            )
        {
            self.missing_selection = identity;
        }
        matched.is_some()
    }

    pub fn select_row(&mut self, index: usize) {
        if index != self.loc.index {
            self.pages.invalidate_selection();
        }
        self.missing_selection = None;
        self.loc.index = index;
        if !self.selected_timeline_details() {
            self.timeline_details = None;
        }
    }

    pub fn timeline_details(&self, row: &Value) -> bool {
        self.timeline_details
            .as_ref()
            .is_some_and(|identity| *identity == list_identity(row))
    }

    pub fn toggle_timeline_details(&mut self) {
        if let Some(row) = self.rows.get(self.loc.index) {
            self.timeline_details = (!self.timeline_details(row)).then(|| list_identity(row));
        }
    }

    fn toggle_logs(&mut self) {
        let mut filter = self.loc.owner.clone();
        super::form::toggle_logs(&mut filter);
        self.request_timeline_filter(filter, false);
    }
    pub fn clear_timeline_filter(&mut self) {
        if self.loc.owner != json!({}) {
            self.request_timeline_filter(json!({}), false);
        }
    }

    fn timeline_arguments(&self, filter: &Value) -> Value {
        let mut args = json!({"limit":25});
        if let Some(groups) = filter["groups"].as_array() {
            args["event"] = json!(super::form::timeline_events(groups));
        }
        for key in ["task", "since", "until"] {
            if let Some(value) = filter.get(key) {
                args[key] = value.clone();
            }
        }
        if let Some(project) = &self.loc.project {
            args["project"] = json!(project);
        } else {
            args["all"] = true.into();
        }
        args
    }

    fn request_timeline_filter(&mut self, filter: Value, from_form: bool) {
        let args = self.timeline_arguments(&filter);
        self.call(
            Pending::TimelineFilter { filter, from_form },
            "timeline",
            args,
        );
    }

    fn location(&mut self, view: View, project: Option<String>, owner: Value) {
        if matches!(self.loc.view, View::Tree(_)) {
            self.save_tree_position();
        }
        let saved = if matches!(
            self.loc.view,
            View::AllTasks(_)
                | View::ProjectFiles
                | View::Inbox(_)
                | View::History
                | View::Timeline
        ) && self.loaded_pages > 0
        {
            let selection = (!self.rows.is_empty()).then(|| list_identity(&self.selected()));
            Some(ListPosition {
                saved_page: (self.loc.view == View::Timeline && view == View::File).then(|| {
                    SavedPage {
                        rows: std::mem::take(&mut self.rows),
                        next: self.next.take(),
                        status: std::mem::take(&mut self.status),
                        scroll: self.scroll,
                    }
                }),
                pages: self.loaded_pages,
                selection,
            })
        } else {
            None
        };
        let mut search = self.search.take();
        if let Some(search) = &mut search {
            search.file_activation = None;
        }
        let mode = if search.is_some() {
            self.set_layer(Layer::Search, false);
            self.set_layer(Layer::Form, false);
            std::mem::replace(&mut self.mode, Mode::Browse)
        } else {
            Mode::Browse
        };
        self.trail.push(NavigationLayer {
            location: self.loc.clone(),
            position: saved,
            inspector: self.inspector.take(),
            inspector_trail: std::mem::take(&mut self.inspector_trail),
            mode,
            search,
        });
        self.status.clear();
        self.error = false;
        self.unregistered = false;
        self.set_layer(Layer::Task, false);
        self.set_view(view.clone());
        self.loc = Location {
            decision_filter: match view {
                View::Inbox(filter) => filter,
                _ if project == self.loc.project => self.loc.decision_filter,
                _ => DecisionFilter::Open,
            },
            project_timeline_tab: view == View::Timeline
                && project.is_some()
                && owner["task"].is_null(),
            view: view.clone(),
            project,
            owner,
            index: 0,
            past_unavailable_line: false,
        };
        self.reset_decision_display();
        if view == View::Decision {
            self.answer_conflict = None;
        }
        self.refresh_view();
    }
    fn refresh_view(&mut self) {
        if matches!(self.loc.view, View::Tree(_)) {
            self.tree.dirty = true;
            if let Some(tree) = self
                .loc
                .project
                .as_ref()
                .and_then(|p| self.tree_states.get_mut(p))
            {
                tree.dirty = true;
            }
        }
        self.discard_pending();
        self.invalidate_list();
        self.refresh.open_view = true;
        self.refresh_if_changed();
    }
    pub fn project(&mut self, project: String) {
        self.show_tree(TaskFilter::Current, project);
    }
    fn invalidate_lists(&mut self) {
        self.tree.dirty = true;
        for tree in self.tree_states.values_mut() {
            tree.dirty = true;
        }
    }
    pub fn arrow_labels(&self) -> ((&'static str, bool), (&'static str, bool)) {
        if let Some(ix) = self.focused_project {
            return (
                ("← Back", !self.trail.is_empty()),
                ("→ Project", ix < self.projects.len()),
            );
        }
        if self.loc.view == View::Timeline {
            return (
                ("← Back", !self.trail.is_empty()),
                ("→ Open task", !self.rows.is_empty()),
            );
        }
        let r = self.selected();
        if matches!(self.loc.view, View::Tree(_)) {
            let expanded = r["expanded"] == true;
            let filtered = self.tree.filtering();
            return (
                (
                    if expanded && !filtered {
                        "← Collapse"
                    } else {
                        "← Parent"
                    },
                    r["parent"].is_string()
                        || !filtered && (expanded || r["page_owner"].is_string()),
                ),
                (
                    if expanded {
                        "→ First child"
                    } else if r["page_owner"].is_string() || r["filter_more"] == true {
                        "→ More"
                    } else {
                        "→ Expand"
                    },
                    r["filter_more"] == true
                        || !filtered && (r["has_children"] == true || r["page_owner"].is_string()),
                ),
            );
        }
        (("← Back", !self.trail.is_empty()), ("→ Open", !r.is_null()))
    }
    /// Whether the arrow keeps its own meaning on the selected row; otherwise it stands for Esc or Enter.
    pub fn arrow_bound(&self, right: bool) -> bool {
        if self.rows.is_empty() {
            return false;
        }
        match self.loc.view {
            View::Tree(_) => {
                let labels = self.arrow_labels();
                if right { labels.1.1 } else { labels.0.1 }
            }
            View::AllTasks(_) => {
                let row = self.selected();
                if right {
                    row["expanded"] == true || row["visible_children"] == true
                } else {
                    row["expanded"] == true || row["parent"].is_string()
                }
            }
            _ => false,
        }
    }
    pub fn arrow(&mut self, right: bool) -> Result<()> {
        if matches!(self.loc.view, View::AllTasks(_)) {
            self.workspace_fold(right);
        } else if right {
            self.tree_right()?
        } else {
            self.tree_left()
        }
        Ok(())
    }
    pub fn back(&mut self) {
        if let Some(NavigationLayer {
            location,
            mut position,
            inspector,
            inspector_trail,
            mode,
            search,
        }) = self.trail.pop()
        {
            self.set_view(location.view.clone());
            self.loc = location;
            self.reset_decision_display();
            if self.loc.view != View::Decision {
                self.answer_conflict = None;
            }
            self.set_mode(mode);
            self.set_layer(Layer::Search, search.is_some());
            self.search = search;
            self.set_layer(Layer::Task, inspector.is_some());
            self.inspector = inspector;
            self.inspector_trail = inspector_trail;
            if let Some(position) = &mut position
                && let Some(page) = position.saved_page.take()
            {
                self.discard_pending();
                self.rows = page.rows;
                self.next = page.next;
                self.status = page.status;
                self.loaded_pages = position.pages;
                self.scroll = page.scroll;
                self.restore_selection(position.selection.take());
                self.error = false;
                return;
            }
            if let Some(position) = position {
                self.clear_page();
                self.loaded_pages = 0;
                self.read_page(
                    Pending::Replace(Box::new(ListBuffer {
                        wanted: position.pages,
                        returning: position.selection,
                        ..ListBuffer::default()
                    })),
                    Value::Null,
                );
            } else {
                self.refresh_view();
            }
        } else {
            self.status = "At the first screen. Press ? for keys.".into();
        }
    }
    fn call(&mut self, pending: Pending, name: &str, args: Value) {
        let args = into_arguments(args);
        let edit_fields = match &pending {
            Pending::Rebase | Pending::RebaseDecision if name == "task_show" => Some(&[][..]),
            Pending::Read(_) if matches!(self.loc.view, View::Decision) => Some(&[][..]),
            _ => None,
        };
        self.request(
            pending,
            Query::Operation {
                edit_fields,
                name: name.to_string(),
                args,
            },
        );
    }
    fn pending_overview(&self, project: Option<&str>) -> bool {
        let includes = |change: &RefreshScope| change.includes(project);
        (self.refresh.queued.all || !self.refresh.queued.projects.is_empty())
            && includes(&self.refresh.queued)
            || self
                .refresh
                .fetching
                .as_ref()
                .is_some_and(|(_, s)| includes(s))
            || self
                .refresh
                .received
                .as_ref()
                .is_some_and(|(_, s)| includes(s))
    }

    pub fn load(&mut self, more: bool) {
        if more {
            if self.busy() || matches!(self.loc.view, View::AllFlows(_)) {
                return;
            }
            if matches!(self.loc.view, View::Tree(_)) {
                self.next_tree_page();
                return;
            }
            if let Some(refresh) = &mut self.refresh.list
                && refresh.epoch == self.list_epoch
                && let Pending::Replace(buffer) = &mut refresh.pending
            {
                if !buffer.more {
                    buffer.wanted += 1;
                    buffer.more = true;
                }
                return;
            }
            let scope = self.loc.list_scope();
            if self.pending_overview(self.loc.project.as_deref())
                || self.refresh.list_needed.contains(&scope)
            {
                self.refresh.more = Some(scope);
                return;
            }
            if self.next.is_null() {
                if !self.error {
                    self.status = "End of results".into();
                }
                return;
            }
            if self.loc.view == View::Timeline {
                self.timeline_restarted = false;
            }
        } else {
            let scope = self.loc.list_scope();
            self.loaded_pages = 0;
            self.discard_pending();
            self.invalidate_list();
            self.take_list_needed(&scope);
            self.clear_page();
        }
        self.read_page(Pending::Read(more), self.next.clone());
    }
    fn clear_page(&mut self) {
        self.rows.clear();
        self.missing_selection = None;
        self.viewport = ListViewport::default();
        self.next = Value::Null;
        self.scroll = 0;
        self.reveal_selection = false;
    }

    fn read_page(&mut self, pending: Pending, cursor: Value) {
        if self.overview.is_none() {
            if self.refresh.fetching.is_none() {
                self.retry();
            }
            return;
        }
        let mut args = json!({"limit":50});
        if let Some(project) = &self.loc.project {
            args["project"] = json!(project);
        }
        let name = match self.loc.view {
            View::Projects | View::ActiveProjects | View::AllFlows(_) => {
                self.workspace_overview_rows();
                self.next = Value::Null;
                return;
            }
            View::Workspace => return self.workspace(),
            View::AllTasks(filter) => return self.query_workspace_tasks(filter, pending),
            View::Tree(filter) => return self.load_tree(filter),
            View::File | View::Task | View::HistoryEvent => return,
            View::Decision => {
                self.request_decision(Pending::Read(false));
                return;
            }
            View::Inbox(status) => {
                args["limit"] = 50.into();
                if self.loc.project.is_none() {
                    args["all"] = true.into();
                }
                args["state"] = match status {
                    DecisionFilter::Open => "open",
                    DecisionFilter::Answered => "answered",
                    DecisionFilter::All => "any",
                }
                .into();
                "task_decisions"
            }
            View::Timeline => {
                args = self.timeline_arguments(&self.loc.owner);
                "timeline"
            }
            View::History => {
                args["task"] = owner_id(&self.loc.owner).clone();
                "task_history"
            }
            View::ProjectFiles => "artifact_list",
        };
        if !cursor.is_null() {
            args["cursor"] = cursor;
        }
        self.call(pending, name, args);
    }
    pub fn accept(&mut self, id: u64, result: Result<Reply>) {
        let result = result.and_then(validate_reply);
        let Some(result) = self.accept_commands(id, result) else {
            return;
        };
        let Some(result) = self.accept_search(id, result) else {
            return;
        };
        let Some(result) = self.accept_page_details(id, result) else {
            return;
        };
        if self
            .refresh
            .fetching
            .as_ref()
            .is_some_and(|(request, _)| *request == id)
        {
            let (_, scope) = self.refresh.fetching.take().unwrap();
            match result.and_then(|reply| {
                if let Reply::Overview(overview) = &reply
                    && !overview.status["recent"].is_null()
                {
                    validate_events(&overview.status["recent"])?;
                }
                Ok(reply)
            }) {
                Ok(Reply::Overview(overview)) => {
                    self.refresh.received = Some((overview, scope));
                    self.refresh_if_changed();
                }
                Err(error) => self.overview_failed(error),
                _ => {
                    self.overview_failed(anyhow::anyhow!("Invalid workspace response from daemon."))
                }
            }
            return;
        }
        if self
            .draft_request
            .as_ref()
            .is_some_and(|(request, _)| *request == id)
        {
            let (_, read) = self.draft_request.take().expect("draft read");
            if self.dirty_draft() {
                match result {
                    Ok(Reply::Data(data)) if matches!(read, DraftRead::Decision) => {
                        let original = &self.loc.owner;
                        if data["id"] != original["id"] {
                            self.deferred =
                                Some("Invalid decision response. Your draft is kept.".into());
                        } else if [
                            "revision",
                            "title",
                            "desc",
                            "options",
                            "resolution",
                            "answer",
                            "reason",
                            "parent",
                            "archived",
                        ]
                        .iter()
                        .any(|key| data[*key] != original[*key])
                        {
                            let project = self.loc.project.clone().expect("decision project");
                            self.read_draft_history(
                                &project,
                                data["id"].as_str().expect("decision ID"),
                            );
                        }
                    }
                    Ok(Reply::Data(data)) => {
                        let actor = data["events"]
                            .get(0)
                            .map(event_author)
                            .filter(|a| !a.is_null())
                            .map_or_else(|| "Another writer".into(), author_label);
                        self.deferred =
                            Some(format!("{actor} changed this task. Your draft is kept."));
                    }
                    Err(error) => {
                        self.deferred = Some(format!(
                            "Could not read the latest change. {error:#} Your draft is kept."
                        ))
                    }
                    _ => {
                        self.deferred =
                            Some("Invalid task history response. Your draft is kept.".into())
                    }
                }
            }
            return;
        }
        if let Some(refresh) = &mut self.refresh.list
            && id == refresh.id
        {
            refresh.result = Some(result);
            self.refresh_if_changed();
            return;
        }
        if let Some(refresh) = &mut self.refresh.inspector
            && refresh.id == id
        {
            refresh.result = Some(result);
            if !self.saving() {
                self.finish_inspector_refresh();
            }
            return;
        }
        if id == self.generation
            && let Some(pending) = self.pending.take()
        {
            let reload = matches!(
                pending,
                Pending::Read(false)
                    | Pending::Replace(_)
                    | Pending::TimelineFilter { .. }
                    | Pending::TreeFilter(false)
            ) || matches!(&pending, Pending::TreePage { owner, more: false } if owner.is_null());
            self.accept_pending(pending, result);
            if reload
                && !self.error
                && !self.busy()
                && self
                    .refresh
                    .list
                    .as_ref()
                    .is_some_and(|list| list.scope == self.loc.list_scope())
            {
                self.refresh.list = None;
            }
            self.request_search_file();
        }
    }

    fn accept_pending(&mut self, pending: Pending, result: Result<Reply>) {
        let result = result.and_then(|reply| {
            if matches!(
                pending,
                Pending::Prepare {
                    write: TaskWriteRequest::Form(TaskWrite::Status),
                    ..
                }
            ) && let Reply::TaskWriteDetails(details) = &reply
            {
                ensure!(details.record["status"].is_string(), "Invalid task status");
            }
            if let Reply::Data(data) = &reply {
                match &pending {
                    Pending::Read(_) | Pending::Replace(_) => validate_list(data, &self.loc.view)?,
                    Pending::TimelineFilter { .. } => validate_events(&data["items"])?,
                    Pending::InspectMore(list) => validate_page(data, *list)?,
                    Pending::TreeFilter(_) | Pending::TreePage { .. } => {
                        validate_page(data, TaskList::Children)?
                    }
                    Pending::DecisionContext => ensure!(
                        data.is_null() || data.is_string(),
                        "Invalid decision context"
                    ),
                    Pending::Prepare { .. } | Pending::EditLatest(_) => {
                        anyhow::bail!("Unexpected read response")
                    }
                    _ => ensure!(data.is_object(), "Invalid daemon response"),
                }
            }
            Ok(reply)
        });
        let mut reply = match result {
            Ok(v) => v,
            Err(e) => {
                let text = format!("{e:#}");
                let service_error = e.downcast_ref::<super::service::ServiceError>();
                let code = service_error.and_then(|error| error.code);
                if matches!(pending, Pending::Form)
                    && let Some(error) = service_error
                    && self.read_edit_conflict(error)
                {
                    return;
                }

                if pending.is_tree() {
                    self.tree_failed(&text, code == Some(ErrorCode::CursorStale));
                    return;
                }
                if let Pending::Replace(mut buffer) = pending {
                    let all_tasks = matches!(self.loc.view, View::AllTasks(_));
                    let stale = code == Some(ErrorCode::CursorStale);
                    if buffer.background && !buffer.more {
                        self.refresh.failed_lists.push(self.loc.list_scope());
                    } else if stale && !all_tasks && !buffer.restarted {
                        self.next = Value::Null;
                        buffer.rows.clear();
                        buffer.pages = 0;
                        buffer.restarted = true;
                        self.read_page(Pending::Replace(buffer), Value::Null);
                    } else {
                        if stale {
                            self.next = Value::Null;
                        }
                        self.error(text);
                    }
                    return;
                }
                if matches!(pending, Pending::Read(true)) && code == Some(ErrorCode::CursorStale) {
                    self.next = Value::Null;
                    self.timeline_restarted = self.loc.view == View::Timeline;
                    self.read_page(
                        Pending::Replace(Box::new(ListBuffer {
                            wanted: self.loaded_pages + 1,
                            restarted: true,
                            more: true,
                            ..ListBuffer::default()
                        })),
                        Value::Null,
                    );
                    return;
                }
                if let Pending::InspectMore(list) = pending
                    && code == Some(ErrorCode::CursorStale)
                {
                    self.inspector
                        .as_mut()
                        .expect("task page")
                        .restart_page(list);
                    self.reload_inspector();
                    return;
                }
                if matches!(pending, Pending::SearchFile(_)) {
                    self.search.as_mut().expect("search file").file_error(&text);
                    return;
                }
                if matches!(pending, Pending::UnlinkSource | Pending::Unlink) {
                    self.refuse_unlink(&e);
                    return;
                }
                if matches!(pending, Pending::InspectMore(_) | Pending::Detail(_))
                    && let Some(ins) = &mut self.inspector
                {
                    ins.failed_detail = match pending {
                        Pending::Detail(read) => Some(read),
                        _ => None,
                    };
                    ins.error = text;
                    return;
                }
                if let Pending::Answer { choice } = pending {
                    if code == Some(ErrorCode::Conflict)
                        && service_error.is_some_and(|error| {
                            error.detail["current_revision"].is_u64()
                                || error.detail["answer"].is_string()
                        })
                    {
                        self.invalidate_lists();
                        self.request_decision(Pending::AnswerConflict { choice });
                        return;
                    }
                    if let Some(review) = &mut self.review {
                        review.form.refuse(&e);
                        return;
                    }
                }
                self.error(&text);
                if let Mode::Form(form) = &mut self.mode {
                    form.refuse(&e);
                }
                return;
            }
        };
        let mut pending = match pending {
            Pending::TimelineFilter { filter, from_form } if matches!(reply, Reply::Data(_)) => {
                if from_form {
                    self.set_mode(Mode::Browse);
                }
                self.loc.owner = filter;
                self.loc.index = 0;
                self.timeline_details = None;
                self.timeline_restarted = false;
                self.loaded_pages = 0;
                self.clear_page();
                Pending::Read(false)
            }
            pending => pending,
        };
        if self.loc.view == View::Timeline
            && matches!(pending, Pending::Read(_) | Pending::Replace(_))
            && let Some(groups) = self.loc.owner["groups"].as_array()
            && let Reply::Data(data) = &mut reply
        {
            data["items"]
                .as_array_mut()
                .expect("timeline items")
                .retain(|row| super::form::timeline_matches(groups, row));
        }
        if let (Pending::Replace(buffer), Reply::Data(data)) = (&mut pending, &mut reply) {
            buffer.rows.extend(take_rows(data));
            buffer.pages += 1;
            let seek = buffer.pages >= buffer.wanted
                && matches!(
                    self.loc.view,
                    View::Timeline | View::History | View::Inbox(_)
                )
                && !self.follows_top(None)
                && seek_selection(
                    &self.rows,
                    &buffer.rows,
                    self.loc.index,
                    buffer.pages.saturating_sub(self.loaded_pages),
                );
            if (buffer.pages < buffer.wanted || seek) && !data["next_cursor"].is_null() {
                self.read_page(pending, take_field(data, "next_cursor"));
                return;
            }
        }
        if !pending.is_tree() {
            self.error = false;
            self.status.clear();
        }
        match (pending, reply) {
            (Pending::TreePage { owner, more }, Reply::Data(data)) => {
                if let Err(e) = self.tree_page(owner, more, data) {
                    self.tree_failed(&e.to_string(), false);
                }
            }
            (Pending::TreeFilter(_), Reply::Data(data)) => self.filtered_rows(data),
            (Pending::TreePage { .. } | Pending::TreeFilter(_), _) => {
                self.tree_failed("Unexpected response from daemon", false);
            }
            (Pending::SearchFile(project), Reply::Data(mut file)) => {
                file["project"] = json!(project);
                self.location(View::File, Some(project), file);
            }
            (Pending::Detail(DetailRead::File(mut row)), Reply::Data(data)) => {
                if let Some(file) = data.as_object() {
                    row.as_object_mut()
                        .expect("file list row")
                        .extend(file.clone());
                }
                if let Some(task) = self.inspector.as_mut() {
                    let details = row["show_details"] == true;
                    task.file = Some(TaskFile {
                        row,
                        details,
                        scroll: 0,
                    });
                } else {
                    self.location(View::File, self.item_project(&row), row);
                }
            }
            (Pending::InspectMore(list), Reply::Data(data)) => {
                self.inspector
                    .as_mut()
                    .expect("task page")
                    .apply_page(list, data);
            }
            (Pending::Detail(DetailRead::History(_)), Reply::Data(data)) => {
                if let Some(i) = self.inspector.as_mut() {
                    i.event_detail = Some(InspectorDetail::History(data));
                    i.detail_scroll = 0;
                }
            }
            (Pending::UnlinkSource, Reply::Data(source)) => {
                if let Err(error) = self.unlink_source_read(&source) {
                    self.refuse_unlink(&error);
                }
            }
            (Pending::Unlink, Reply::Data(_)) => self.link_removed(),
            (read @ (Pending::Read(_) | Pending::Replace(_)), Reply::Data(mut data)) => {
                let more = matches!(read, Pending::Read(true))
                    || matches!(&read,Pending::Replace(b) if b.more);
                if self.loc.view == View::Decision {
                    if let Err(e) = self.accept_decision(data) {
                        self.error(format!("{e:#}"));
                    } else {
                        self.load_decision_context();
                    }
                } else {
                    let replacing = matches!(read, Pending::Replace(_));
                    let track = matches!(&read, Pending::Replace(buffer) if buffer.background)
                        && self.viewport.first > 0;
                    let (rows, identity) = if let Pending::Replace(buffer) = read {
                        let identity = buffer
                            .returning
                            .or_else(|| self.missing_selection.take())
                            .or_else(|| {
                                (!self.rows.is_empty() && !self.follows_top(None))
                                    .then(|| list_identity(&self.selected()))
                            });
                        self.loaded_pages = buffer.pages;
                        (buffer.rows, identity)
                    } else {
                        self.loaded_pages += 1;
                        let identity = (more && matches!(self.loc.view, View::Inbox(_)))
                            .then(|| list_identity(&self.selected()));
                        (take_rows(&mut data), identity)
                    };
                    let previous = track.then(|| std::mem::take(&mut self.rows));
                    self.next = take_field(&mut data, "next_cursor");
                    if matches!(self.loc.view, View::AllTasks(_)) {
                        self.workspace_task_rows(rows);
                    } else {
                        if replacing {
                            self.rows = rows;
                        } else {
                            self.rows.extend(rows);
                        }
                        if !replacing
                            && let Some(focus) = self.loc.owner.get("focus_decision")
                            && let Some(index) = self.rows.iter().position(|r| {
                                r["id"] == focus["id"] && r["project"] == focus["project"]
                            })
                        {
                            self.loc.index = index;
                        }
                    }
                    if let Some(previous) = previous {
                        self.viewport.refresh(&previous, &self.rows);
                    }
                    let matched = self.restore_selection(identity);
                    if !more
                        && !matched
                        && matches!(self.loc.view, View::AllTasks(_))
                        && (self.filters_active() || self.selected()["context"] == true)
                        && let Some(index) = self.rows.iter().position(|row| row["context"] != true)
                    {
                        self.select_row(index);
                    }
                    let (count, noun) = match self.loc.view {
                        View::Inbox(DecisionFilter::Open) => (self.rows.len(), "open"),
                        View::Inbox(DecisionFilter::Answered) => (self.rows.len(), "answered"),
                        View::Inbox(_) => (self.rows.len(), "decision"),
                        View::Projects | View::ActiveProjects => (self.rows.len(), "project"),
                        View::ProjectFiles => (self.rows.len(), "file"),
                        View::History => (self.rows.len(), "event"),
                        _ => (self.rows.len(), "task"),
                    };
                    if self.loc.view != View::Timeline {
                        self.status = format!(
                            "{}{}",
                            if matches!(noun, "open" | "answered") {
                                format!("{count} {noun}")
                            } else {
                                crate::vocabulary::counted(count as u64, noun)
                            },
                            if self.next.is_null() {
                                ""
                            } else {
                                ", more pages available"
                            }
                        );
                        if more {
                            self.status.push_str(". Page loaded");
                        }
                    }
                    let unavailable = data["unavailable"].as_array().map_or_else(
                        || {
                            data["projects"]
                                .as_array()
                                .or_else(|| data["coverage"].as_array())
                                .into_iter()
                                .flatten()
                                .filter(|row| row["error"].is_object())
                                .count()
                        },
                        Vec::len,
                    );
                    if unavailable > 0 && !self.unavailable_line_applies() {
                        self.status
                            .push_str(&format!("   {}", unavailable_title(unavailable)));
                    }
                    if data["coverage"].as_array().is_some_and(|rows| {
                        rows.iter()
                            .any(|row| row["partial"] == true && row["state"] != "unavailable")
                    }) {
                        self.status.push_str("   Indexing incomplete");
                    }
                    if let Some(n) = data["unavailable_count"].as_u64().filter(|n| *n > 0) {
                        self.status
                            .push_str(&format!("   Unavailable sources: {n}"));
                    }
                }
            }
            (Pending::DecisionContext, Reply::Data(context)) => {
                self.decision_context = Some(context);
            }
            (Pending::AnswerConflict { choice }, Reply::Data(latest)) => {
                if let Err(error) = self.answer_conflict(latest, choice) {
                    self.error(error.to_string());
                }
            }
            (Pending::RebaseDecision, Reply::Data(latest)) => {
                let option_changed = self.review.as_ref().is_some_and(|review| {
                    let args = review.form.reload_scope();
                    args["answer"].as_u64().is_some_and(|index| {
                        latest["options"]
                            .get(index.saturating_sub(1) as usize)
                            .and_then(Value::as_str)
                            != Some(review.answer.as_str())
                    })
                });
                if latest["resolution"] == "answered" || option_changed {
                    self.deferred =
                        Some("The available answer changed. Your draft is kept.".into());
                    return;
                }
                let task = task_label(&latest);
                if let Err(error) = self.accept_decision(latest) {
                    self.error(error.to_string());
                    return;
                }
                if let Mode::Form(form) = &mut self.mode {
                    form.keep_guard(&self.loc.owner);
                }
                if let Some(review) = &mut self.review {
                    review.form.keep_guard(&self.loc.owner);
                }
                self.deferred = None;
                self.toast(format!("Reloaded {task}. Your draft was kept."));
            }
            (Pending::Rebase, Reply::Data(latest)) => self.reload_task_form(latest),
            (Pending::EditLatest(changed), Reply::EditLatest(data)) => {
                self.resolve_edit_conflict(&changed, data);
            }
            (Pending::Prepare { write, scope }, Reply::TaskWriteDetails(data)) => {
                if let Err(error) = self.prepare_task_form(write, scope, data) {
                    self.error(format!("{error:#}"));
                }
            }
            (Pending::Answer { choice }, Reply::Data(_)) => self.saved_answer(&choice),
            (Pending::Form, Reply::Data(data)) => {
                let Mode::Form(form) = self.set_mode(Mode::Browse) else {
                    return;
                };
                self.deferred = None;
                self.draft_request = None;
                if form.task.is_some() {
                    if let Err(error) = self.task_written(*form, data) {
                        self.error(format!("{error:#}"));
                    }
                    return;
                }
                if form.kind == FormKind::SaveCopy {
                    self.toast("Copy saved.");
                    return;
                }
                self.invalidate_lists();
                if form.kind == FormKind::Register
                    && let Some(path) = data.as_str().or(data["project"].as_str())
                {
                    let mut projects = std::mem::take(&mut self.projects);
                    projects.push(path.into());
                    self.set_projects(projects);
                    self.toast(format!("Registered {path}."));
                    self.retry();
                    self.project(path.into());
                } else if form.kind == FormKind::AppendLog {
                    self.toast("Log entry appended.");
                    if self.inspector.is_some() {
                        self.reload_inspector();
                    }
                } else if form.kind == FormKind::Reopen {
                    self.toast("Decision reopened.");
                    self.load(false);
                } else {
                    self.error(format!("Unexpected response to {}", form.title));
                }
            }
            _ => self.error("Unexpected response from daemon"),
        }
        if let Some(text) = self.notice.take() {
            self.status = text;
        }
    }
    pub fn open(&mut self) -> Result<()> {
        if self.unavailable_line_selected() {
            self.open_unavailable();
            return Ok(());
        }
        let row = self.selected();
        ensure!(!row.is_null(), "No item selected");
        if matches!(self.loc.view, View::Tree(_)) {
            if owner_id(&row).is_string() {
                self.start_inspector(row)?;
            } else {
                self.tree_right()?;
            }
            return Ok(());
        }
        if matches!(self.loc.view, View::AllTasks(_)) {
            return self.start_inspector(row);
        }
        if matches!(self.loc.view, View::AllFlows(_)) {
            return self.inspect_tab(row, TaskTab::Flow);
        }
        if self.loc.view == View::Projects && row[REGISTER_ROW_FIELD] == true {
            return self.activate(Command::Navigate(Navigation::Register));
        }
        if matches!(self.loc.view, View::Projects | View::ActiveProjects)
            && row["project"].is_string()
        {
            self.project(row["project"].as_str().expect("project list path").into());
            return Ok(());
        }
        if self.loc.view == View::ProjectFiles {
            return self.open_file(row);
        }
        if self.loc.view == View::Timeline {
            if owner_id(&row).is_string() {
                return self.inspect_tab(row, TaskTab::Timeline);
            }
            let change = &row["artifact_change"];
            let revision = row["revision"]
                .as_u64()
                .context("Missing artifact revision")?;
            return self.open_file(json!({"project":self.item_project(&row),"name":change["name"],"revision":revision}));
        }
        if self.open_navigation(&row)? {
            return Ok(());
        }
        ensure!(
            self.loc.view == View::Workspace && owner_id(&row).is_string(),
            "No task selected"
        );
        self.start_inspector(row)
    }
    pub fn toggle_projects(&mut self) {
        if self.has_layer(Layer::Projects) {
            self.set_focused_project(None, false);
            return;
        }
        self.cancel_prepare();
        let selected = self
            .loc
            .project
            .as_ref()
            .and_then(|path| self.projects.iter().position(|project| project == path))
            .or_else(|| (!self.projects.is_empty()).then_some(0));
        self.set_focused_project(selected, true);
    }

    pub fn list_complete(&self) -> bool {
        self.loaded_pages > 0 && self.next.is_null() && !self.busy() && !self.error
    }

    pub fn cycle_tab(&mut self, delta: isize) -> Result<()> {
        if let Some(inspector) = &self.inspector {
            let tabs = inspector.tabs();
            let index = tabs
                .iter()
                .position(|tab| *tab == inspector.tab)
                .expect("inspector tab");
            let tab = tabs[(index as isize + delta).rem_euclid(tabs.len() as isize) as usize];
            return self.inspector_action(InspectorAction::Tab(tab));
        }
        let index = self
            .loc
            .project
            .as_ref()
            .and_then(|project| self.projects.iter().position(|p| p == project))
            .map_or(0, |index| index + 1);
        let index = (index as isize + delta).rem_euclid(self.projects.len() as isize + 1) as usize;
        self.select_scope(index);
        Ok(())
    }
    pub fn select_scope(&mut self, index: usize) {
        let scope = index.checked_sub(1).map(|i| self.projects[i].clone());
        if self.loc.project == scope {
            return;
        }
        match self.loc.view {
            View::Tree(_) | View::AllTasks(_) | View::Projects | View::ActiveProjects => {
                self.scope_tasks(scope)
            }
            View::ProjectFiles if scope.is_none() => {
                self.location(View::Projects, None, Value::Null)
            }
            View::Timeline => self.location(View::Timeline, scope, json!({})),
            _ => self.location(self.loc.view.clone(), scope, Value::Null),
        }
    }
    fn scope_tasks(&mut self, scope: Option<String>) {
        if let Some(project) = scope {
            let filter = if self.tree.project == project {
                self.tree.filter
            } else {
                self.tree_states
                    .get(&project)
                    .map_or(TaskFilter::Current, |tree| tree.filter)
            };
            self.show_tree(filter, project);
        } else {
            self.location(View::AllTasks(TaskFilter::Current), None, Value::Null)
        }
    }
    pub fn cycle_segment(&mut self, delta: isize) -> Result<()> {
        if let View::AllFlows(segment) = self.loc.view {
            let options = FlowSegment::ALL;
            let index = options
                .iter()
                .position(|option| *option == segment)
                .expect("flow segment");
            let next = (index as isize + delta).rem_euclid(options.len() as isize) as usize;
            self.show_flow_segment(next);
            return Ok(());
        }
        let (index, options) = match self.loc.view {
            View::Tree(filter) | View::AllTasks(filter) => (
                TASK_SEGMENTS.iter().position(|(_, f, _)| *f == filter),
                TASK_SEGMENTS.map(|(_, _, cmd)| cmd),
            ),
            View::Inbox(filter) => (
                DECISION_SEGMENTS.iter().position(|(_, f)| *f == filter),
                DECISION_SEGMENTS.map(|(_, f)| Command::Navigate(Navigation::Decisions(f))),
            ),
            View::Projects => return self.activate(Command::Navigate(Navigation::ActiveProjects)),
            View::ActiveProjects => return self.activate(Command::Navigate(Navigation::Projects)),
            _ => return Ok(()),
        };
        let index = index.expect("active segment");
        self.activate(options[(index as isize + delta).rem_euclid(options.len() as isize) as usize])
    }

    pub fn activate(&mut self, cmd: Command) -> Result<()> {
        use Command::*;
        if super::bindings::is_write(super::bindings::Action::Run(cmd))
            && self.refuse_offline_write()
        {
            return Ok(());
        }
        match cmd {
            Commands => self.open_commands(),
            Theme => {
                use super::Theme;
                self.theme = match self.theme {
                    Theme::Terminal => Theme::Light,
                    Theme::Light => Theme::Dark,
                    Theme::Dark => Theme::Terminal,
                };
            }
            Search => self.open_search(),
            Help => self.toggle_keys(),
            Refresh
                if self.top_layer() == Layer::Task
                    && let Some(read) = self
                        .inspector
                        .as_mut()
                        .expect("task layer")
                        .failed_detail
                        .take() =>
            {
                match read {
                    DetailRead::File(row) => self.open_file(row)?,
                    DetailRead::History(entry) => self.open_history(entry),
                }
            }
            Refresh
                if self.preview_failed()
                    && !self.error
                    && self.connection_notice().is_none()
                    && self.overview_error.is_none() =>
            {
                self.retry_preview();
            }
            Refresh => {
                if self.top_layer() == Layer::Task
                    && let Some(task) = &self.inspector
                {
                    self.refresh.queued.retry_task = Some(task.id);
                    if self
                        .refresh
                        .inspector
                        .as_ref()
                        .is_some_and(|r| r.inspector == task.id)
                    {
                        self.refresh.inspector = None;
                    }
                    self.refresh.failed_tasks.retain(|id| *id != task.id);
                    self.refresh.tasks.retain(|id| *id != task.id);
                }
                if matches!(self.loc.view, View::Tree(_))
                    && self
                        .refresh
                        .list
                        .as_ref()
                        .is_some_and(|r| r.pending.is_tree())
                {
                    self.refresh.list = None;
                    self.tree.cancel_refresh();
                }
                self.refresh.queued.retry = Some(self.loc.list_scope());
                self.retry();
            }
            Quit => self.quit = true,
            Context => self.toggle_decision_context(),
            Answer => self.write_decision()?,
            Owner if self.on_decision_card() => self.open_decision_owner()?,
            Owner => {
                self.open_task_owner()?;
            }
            Status => self.write_on_task(TaskWrite::Status)?,
            Note => self.write_on_task(TaskWrite::Note)?,
            AppendLog if self.inspector.is_some() => {
                self.inspector_action(InspectorAction::AppendLog)?
            }
            AppendLog => self.append_log()?,
            Reopen => self.reopen_decision()?,
            ToggleLogs => self.toggle_logs(),
            SaveCopy => self.save_file()?,
            More if self.top_layer() == Layer::Search => {
                self.search.as_mut().expect("search layer").more()
            }
            More if self.top_layer() == Layer::Task => {
                let task = self.inspector.as_ref().expect("task layer");
                if let Some(action) = task.page_entry().and_then(|entry| entry.action) {
                    self.inspector_action(action)?;
                }
            }
            More => self.load(true),
            Navigate(navigation) => {
                if self.top_layer() == Layer::Projects {
                    self.set_focused_project(None, false);
                }
                self.navigate(navigation)?;
            }
        }
        Ok(())
    }

    fn navigate(&mut self, cmd: Navigation) -> Result<()> {
        use Navigation::*;
        self.cancel_prepare();
        self.set_layer(Layer::Discard, false);
        self.set_mode(Mode::Browse);
        let scope = self.loc.project.clone();
        match cmd {
            Register => {
                self.set_focused_project(None, false);
                let directory = scope
                    .as_deref()
                    .filter(|_| self.unregistered)
                    .unwrap_or(".");
                self.set_mode(Mode::form(Form::register(directory)));
            }
            NeedsYou => self.location(View::Workspace, scope, Value::Null),
            WorkspaceDecisions => {
                self.location(View::Inbox(self.loc.decision_filter), scope, Value::Null)
            }
            WorkspaceTasks => self.scope_tasks(scope),
            WorkspaceFlows => {
                self.location(View::AllFlows(FlowSegment::Active), scope, Value::Null)
            }
            FilesOrProjects => {
                if scope.is_some() {
                    self.location(View::ProjectFiles, scope, Value::Null)
                } else {
                    self.location(View::Projects, None, Value::Null)
                }
            }
            Projects => self.location(View::Projects, None, Value::Null),
            ActiveProjects => self.location(View::ActiveProjects, None, Value::Null),
            Tree => self.scope_tasks(Some(scope.context("Choose a project first")?)),
            ProjectFiles => {
                let project = scope
                    .or_else(|| self.item_project(&self.selected()))
                    .context("Choose a project first")?;
                self.location(View::ProjectFiles, Some(project), Value::Null);
            }
            Timeline => self.location(View::Timeline, scope, json!({})),
            TaskFilters => {
                self.set_mode(Mode::form(self.task_filter_form()));
            }
            NewProjectTask => self.create_task(scope, Value::Null)?,
            FilterTimeline => {
                self.error = false;
                self.status.clear();
                self.set_mode(Mode::form(Form::timeline_filter(
                    &self.loc.owner,
                    scope.is_some(),
                    &self.time,
                    jiff::Timestamp::now(),
                )));
            }
            History => {
                ensure!(owner_id(&self.loc.owner).is_string(), "No task owner");
                self.location(View::History, scope, self.loc.owner.clone());
            }
            Back => self.back(),
            UnavailableProjects => self.open_unavailable(),
            Tasks(filter) => {
                if let Some(project) = scope {
                    self.show_tree(filter, project);
                } else {
                    self.location(View::AllTasks(filter), None, self.loc.owner.clone());
                }
            }
            Decisions(state) => {
                self.location(View::Inbox(state), scope, Value::Null);
            }
        }
        Ok(())
    }

    fn apply_timeline_filter(&mut self, mut filter: serde_json::Map<String, Value>) -> Result<()> {
        if let Some(task) = filter.remove("task") {
            let task = task.as_str().expect("task filter").trim();
            if !task.is_empty() {
                ensure!(self.loc.project.is_some(), "{TIMELINE_TASK_SCOPE}");
                filter.insert("task".into(), task.into());
            }
        }
        let bound = |key: &str, label: &str| {
            filter
                .get(key)
                .map(|value| value.as_str().expect("period filter").trim())
                .filter(|input| !input.is_empty())
                .map(|input| {
                    self.time
                        .parse_period(input)
                        .with_context(|| format!("Period {label}"))
                })
                .transpose()
        };
        let since = bound("since", "from")?;
        let until = bound("until", "to")?;
        if let (Some(since), Some(until)) = (since, until) {
            ensure!(since < until, "Start time must precede end time");
        }
        for (key, bound) in [("since", since), ("until", until)] {
            filter.remove(key);
            if let Some(bound) = bound {
                filter.insert(key.into(), bound.to_string().into());
            }
        }
        self.request_timeline_filter(Value::Object(filter), true);
        Ok(())
    }

    pub fn submit(&mut self) -> Result<()> {
        if self.saving() || self.refuse_offline_write() {
            return Ok(());
        }
        let Mode::Form(form) = &mut self.mode else {
            return Ok(());
        };
        if form.blocked() || form.conflict().is_some() {
            return Ok(());
        }
        if (form.is_write(TaskWrite::Move) || form.is_write(TaskWrite::Edit)) && !form.dirty() {
            self.set_mode(Mode::Browse);
            return Ok(());
        }
        let args = match form.arguments() {
            Ok(args) => args,
            Err(error) => {
                form.refuse(&error);
                return Ok(());
            }
        };
        if let Some(task) = &form.task
            && task.write == TaskWrite::Move
            && args.get("to_project").is_none()
            && args.get("parent").and_then(Value::as_str) == task.record["parent"].as_str()
        {
            self.set_mode(Mode::Browse);
            return Ok(());
        }
        form.error.clear();
        form.refusal = None;
        form.show_code = false;
        let name = match form.kind {
            FormKind::TaskFilters => {
                self.set_mode(Mode::Browse);
                self.apply_task_filters(args);
                return Ok(());
            }
            FormKind::TimelineFilter => {
                if let Err(error) = self.apply_timeline_filter(args) {
                    let Mode::Form(form) = &mut self.mode else {
                        unreachable!("timeline filter form");
                    };
                    form.refuse(&error);
                }
                return Ok(());
            }
            FormKind::Answer => {
                let choice = args["answer"]
                    .as_str()
                    .context("Enter an answer")?
                    .to_owned();
                self.call(
                    Pending::Answer { choice },
                    "task_answer",
                    Value::Object(args),
                );
                return Ok(());
            }
            FormKind::SaveCopy => {
                self.request(Pending::Form, Query::SaveCopy(args));
                return Ok(());
            }
            FormKind::Task => form.task.as_ref().expect("task form").write.operation(),
            FormKind::Register => "project_add",
            FormKind::Reopen => "task_reopen",
            FormKind::AppendLog => "task_log",
        };
        self.request(
            Pending::Form,
            Query::Operation {
                name: name.into(),
                args,
                edit_fields: None,
            },
        );
        Ok(())
    }
    pub fn request_reload(&mut self) {
        if self.busy() {
            return;
        }
        if self.deferred.is_some()
            && (self.review.is_some()
                || matches!(&self.mode, Mode::Form(form) if form.kind == FormKind::Answer))
        {
            self.request_decision(Pending::RebaseDecision);
            return;
        }
        if let Mode::Form(form) = &self.mode
            && (!form.error.is_empty() || self.deferred.is_some())
        {
            let scope = form.reload_scope();
            if scope["task"].is_string() && form.task.is_some() {
                self.call(
                    Pending::Rebase,
                    "task_show",
                    json!({"task":scope["task"],"project":scope["project"]}),
                );
            }
        }
    }
    pub fn discard_form(&mut self) {
        self.set_layer(Layer::Discard, false);
        self.close_review();
        let written_only = matches!(&self.mode, Mode::Form(form) if form.kind == FormKind::Answer)
            && (self.rows.is_empty() || self.quick_answer);
        self.set_mode(Mode::Browse);
        self.deferred = None;
        self.draft_request = None;
        self.status.clear();
        if written_only {
            self.back();
        }
        self.toast("Draft discarded");
    }
    pub fn escape(&mut self) {
        if self.has_layer(Layer::Unavailable) {
            self.close_unavailable();
            return;
        }
        let saving = self.saving();
        if let Some(task) = self.inspector.as_mut()
            && matches!(self.mode, Mode::Browse)
            && !saving
        {
            if task.timeline_details && task.file.is_none() && task.event_detail.is_none() {
                task.timeline_details = false;
                return;
            }
            if task.file.take().is_none() && task.event_detail.take().is_none() {
                self.close_inspector();
            }
            return;
        }
        if matches!(self.pending, Some(Pending::Prepare { .. })) {
            self.cancel_prepare();
            return;
        }
        if self.saving() {
            self.status = "Saving…".into();
            return;
        }
        if (matches!(&self.mode,Mode::Form(form) if form.dirty())
            || self
                .review
                .as_ref()
                .is_some_and(|review| review.form.dirty()))
            && !self.has_layer(Layer::Discard)
        {
            self.set_layer(Layer::Discard, true);
            self.status = "Discard changes? Enter discards. Esc keeps editing.".into();
            return;
        }
        if self.has_layer(Layer::Discard) {
            self.set_layer(Layer::Discard, false);
            self.status.clear();
            return;
        }
        if matches!(self.mode, Mode::Browse) {
            if self.loc.view != View::Timeline || self.timeline_details.take().is_none() {
                self.back();
            }
        } else {
            let written_only = matches!(&self.mode, Mode::Form(form) if form.kind == FormKind::Answer)
                && (self.rows.is_empty() || self.quick_answer);
            self.set_mode(Mode::Browse);
            self.status.clear();
            if written_only {
                self.back();
            }
        }
    }
}
