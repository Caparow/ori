use super::command::{Command, Navigation, hints::HintId};
pub(super) use super::command::{DecisionFilter, ProjectSegment, TaskFilter};
#[cfg(test)]
pub(super) use super::model::NeedsQuery;
pub(super) use super::model::{
    CHOOSE_PROJECT_FIRST, FlowSegment, NEEDS_SECTIONS, TaskTab, event_author,
};
#[cfg(test)]
pub(super) use super::picker::LOAD_MORE;
pub(super) use super::picker::{ListAnchor, ListViewport, PageAction, Picker};
use super::picker::{
    PageRequest, ReadRequest, first_added, list_identity, new_before, page_row, replay_index,
};
use super::{
    form::{Form, MoveResult, TIMELINE_TASK_SCOPE, TaskWrite},
    service::{
        Overview, Query, Reply, TaskList, TaskPages, TaskWriteRequest, Unreachable, disconnected,
    },
    time::LocalTime,
};
use crate::error::ErrorCode;
use crate::operations::into_arguments;
use crate::presentation::project_name;
use crate::tui::form::FormKind;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    time::{Duration, Instant},
};

pub(super) enum Retry {
    Overview,
    Versions,
    Detail(DetailRead),
    Preview,
}

pub(super) enum Prompt {
    ChooseProject,
    LoadMoreFailed,
}

const TOAST_DURATION: Duration = Duration::from_secs(5);

pub(super) struct Toast {
    pub failure: bool,
    pub text: String,
    pub expires: Instant,
}

mod commands;
pub(super) use commands::sections;
mod decision;
use decision::AnswerReview;
pub(super) use decision::SubmittedAnswer;
mod inspector;
pub(super) use inspector::{InspectorDetail, TaskFile, list as task_rows, text as task_text};
mod navigation;
mod paging;
mod refresh;
mod submit;
pub(super) use super::model::View;
use paging::{ListBuffer, ListPart, ListPosition, Paging, SavedPage};
use refresh::{ListRefresh, RefreshQueue};
use submit::Submission;
pub(super) mod search;
mod task_write;
mod tree;
mod workspace;
#[cfg(test)]
pub(super) use super::service::validate::validate_reply;
pub(super) use inspector::{Inspector, InspectorAction, WorkSection};
pub(super) use workspace::{TASK_SEGMENTS, active_filters};

impl DecisionFilter {
    pub(super) fn count_label(self, count: usize) -> String {
        match self {
            Self::Open => format!("{count} open"),
            Self::Answered => format!("{count} answered"),
            Self::All => crate::presentation::counted(count as u64, "decision"),
        }
    }

    pub(super) fn count_field(self) -> &'static str {
        match self {
            Self::Open => "open_decisions",
            Self::Answered => "answered_decisions",
            Self::All => "all_decisions",
        }
    }
    pub(super) fn order_hint(self, app: &App) -> &'static str {
        match self {
            Self::Open => "oldest first",
            Self::Answered if app.list_complete() => "newest answer first",

            _ => "",
        }
    }
}

pub(super) struct Availability<'a> {
    pub any: bool,
    pub banner: Option<&'a Value>,
    pub collapsed: bool,
    pub count: Option<usize>,
}

impl Availability<'_> {
    fn page_status(&self, data: &Value) -> Option<String> {
        let rows = data["unavailable"]
            .as_array()
            .expect("task list availability");
        (!self.collapsed && !rows.is_empty()).then(|| unavailable_title(rows.len()))
    }
}

pub(super) const PROJECT_SEGMENTS: [(&str, ProjectSegment); 2] = [
    ("With open work", ProjectSegment::Active),
    ("All registered", ProjectSegment::Registered),
];

pub(super) const DECISION_SEGMENTS: [(&str, DecisionFilter); 3] = [
    ("Open", DecisionFilter::Open),
    ("Answered", DecisionFilter::Answered),
    ("All", DecisionFilter::All),
];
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
            Self::Projects(ProjectSegment::Active) => "All projects",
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
            Self::Projects(ProjectSegment::Registered) => "All projects",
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
struct NavigationLayer {
    location: Location,
    position: Option<ListPosition>,
    tree_position: Option<tree::Position>,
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

#[derive(Default, Clone, Copy)]
pub(super) struct ColumnAnchor {
    row: Option<(usize, isize)>,
    restore: bool,
}

impl ColumnAnchor {
    pub fn restored(&self) -> Option<(usize, isize)> {
        self.restore.then_some(self.row).flatten()
    }

    pub fn remember(&mut self, row: Option<(usize, isize)>) {
        self.row = row;
    }

    fn cancel_restore(&mut self) {
        self.restore = false;
    }

    fn remap(&mut self, index: Option<usize>) {
        self.row = self.row.and_then(|(_, offset)| index.map(|i| (i, offset)));
        self.restore = self.row.is_some();
    }
}

#[derive(Default)]
pub(super) struct RevisionPosition {
    error: Option<String>,
    pub selected: Option<usize>,
    pub anchor: ColumnAnchor,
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

fn project_label<'a>(labels: &'a HashMap<String, String>, project: &'a str) -> &'a str {
    labels
        .get(project)
        .map(String::as_str)
        .unwrap_or_else(|| project_name(project))
}

fn link_identity(link: &Value) -> Value {
    json!(["link", link["edge"]])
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

struct ActionError {
    message: String,
    prepare: Option<(TaskWriteRequest, Value)>,
}

#[derive(Clone)]
pub(super) enum DetailRead {
    File(Value),
    History(Value),
    Timeline(Value),
}

enum Pending {
    Page(ListPart),
    Versions(PageAction),
    // A filtered stream has no branch. The root branch has a null owner.
    Tree(Option<Value>),
    InspectMore(InspectorId),
    Detail(DetailRead),
    SearchFile {
        project: String,
        revision: u64,
    },
    UnlinkSource,
    Unlink,
    Read,
    Replace(Box<ListBuffer>),
    TimelineFilter {
        scope: ListScope,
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
    Answer(SubmittedAnswer),
    AnswerConflict(SubmittedAnswer),
    DecisionContext,
}

/// Where the TUI was launched from; resolved against the registry on the first overview.
pub(super) enum Start {
    Workspace,
    Project(String),
    Directory(PathBuf),
}

#[derive(Default)]
pub(super) struct TextViewport {
    pub max_scroll: u16,
    pub height: u16,
}

impl TextViewport {
    pub fn scroll(&self, offset: u16, delta: isize) -> u16 {
        // A page must not skip lines in a short detail pane. Keep Home and End absolute.
        let page = self.height as isize;
        let delta = match delta {
            isize::MIN | isize::MAX => delta,
            _ => delta.clamp(-page, page),
        };
        super::picker::scroll_delta(offset, delta).min(self.max_scroll)
    }
}

#[derive(Default)]
pub(super) struct FrameOutcome {
    pub search: Option<usize>,
    pub commands: Option<usize>,
    pub links: Option<usize>,
    pub parent: Option<usize>,
    pub projects: Option<usize>,
    pub unavailable: Option<usize>,
    pub timeline: Option<TextViewport>,
    pub activity: Option<TextViewport>,
    pub review: Option<TextViewport>,
    pub keys: Option<usize>,
    pub move_scroll: Option<u16>,
    pub wrap_width: Option<u16>,
    pub animated: bool,
    pub decision_context_hint: bool,
    pub option_area: Option<(u16, u16)>,
    pub visible_options: usize,
    pub last_option_offset: u16,
    pub position_chosen: bool,
    pub scroll: Option<u16>,
    pub detail_scroll: Option<u16>,
    pub task_scroll: Option<(u16, ColumnAnchor)>,
    pub record_scroll: Option<std::ops::RangeInclusive<u16>>,
    pub file_scroll: Option<(u16, ColumnAnchor)>,
    first: Option<usize>,
}

impl FrameOutcome {
    pub fn list_marker(&mut self, app: &App, first: Option<usize>) -> Option<String> {
        let first = first?;
        let (viewport, first) = match app.top_layer() {
            Layer::Browse => (&app.viewport, first),
            Layer::Detail if app.loc.view == View::History => (&app.viewport, first),
            Layer::Task => {
                let task = app.inspector.as_ref()?;
                (&task.viewport, task.list_first(first)?)
            }
            _ => return None,
        };
        self.first = Some(first);
        viewport.marker(first)
    }
}

impl App {
    pub fn apply_frame(&mut self, outcome: Option<FrameOutcome>) {
        let Some(outcome) = outcome else {
            return;
        };
        self.decision_context_hint = outcome.decision_context_hint;
        self.animated_on_screen = outcome.animated;
        if let Some(start) = outcome.keys {
            self.set_keys(Some(start));
        }
        if let Some(scroll) = outcome.move_scroll {
            self.move_result.as_mut().expect("move result").scroll = scroll;
        }
        if let Some(width) = outcome.wrap_width
            && let Mode::Form(form) = &mut self.mode
        {
            form.wrap_width = width;
        }
        if let Some(size) = outcome.option_area {
            self.option_area = size;
            self.visible_options = outcome.visible_options;
            self.last_option_offset = outcome.last_option_offset;
            self.position_chosen = outcome.position_chosen;
        }
        if let Some(scroll) = outcome.scroll {
            self.scroll = scroll;
        }
        if let Some((scroll, anchor)) = outcome.file_scroll {
            if let Some(file) = self.inspector.as_mut().and_then(|task| task.file.as_mut()) {
                file.scroll = scroll;
                file.position.anchor = anchor;
            } else {
                self.scroll = scroll;
                self.file_position.anchor = anchor;
            }
        }
        if let Some(task) = &mut self.inspector {
            if let Some(scroll) = outcome.detail_scroll {
                task.detail_scroll = scroll;
            }
            if let Some((scroll, anchor)) = outcome.task_scroll {
                task.scroll = scroll;
                task.anchor = anchor;
                task.record_scroll = outcome.record_scroll.map(inspector::RecordScroll::Lines);
            }
        }
        if let Some(first) = outcome.projects {
            self.project_viewport.first = first;
        }
        if let Some(first) = outcome.unavailable {
            self.unavailable_viewport.first = first;
        }
        if let Some(first) = outcome.search {
            self.search.as_mut().expect("search").viewport.first = first;
        }
        if let Some(first) = outcome.commands {
            self.commands
                .as_mut()
                .expect("commands")
                .picker
                .viewport
                .first = first;
        }
        if let Some(first) = outcome.links {
            self.link_choices_mut()
                .expect("links")
                .picker
                .viewport
                .first = first;
        }
        if let Some(first) = outcome.parent
            && let Mode::Form(form) = &mut self.mode
        {
            form.task
                .as_mut()
                .expect("parent picker")
                .picker
                .viewport
                .first = first;
        }
        if let Some(viewport) = outcome.review {
            let review = self.review_mut();
            review.scroll = review.scroll.min(viewport.max_scroll);
            review.viewport = viewport;
        }
        if let Some(viewport) = outcome.timeline {
            self.scroll = self.scroll.min(viewport.max_scroll);
            self.timeline_viewport = viewport;
        }
        if let Some(viewport) = outcome.activity {
            let task = self.inspector.as_mut().expect("timeline inspector");
            task.detail_scroll = task.detail_scroll.min(viewport.max_scroll);
            task.timeline_viewport = viewport;
        }
        if let Some(first) = outcome.first {
            if self.top_layer() == Layer::Task {
                self.inspector
                    .as_mut()
                    .expect("task layer")
                    .viewport
                    .place(first);
            } else {
                self.viewport.place(first);
            }
        }
    }
}

pub(super) struct App {
    pub loc: Location,
    pub tree: tree::TaskTree,
    pub pages: workspace::WorkspacePages,
    pub inspector: Option<Inspector>,
    pub(super) tree_states: HashMap<String, tree::TaskTree>,
    pub project_viewport: ListViewport,
    trail: Vec<NavigationLayer>,
    pub port: Option<u16>,
    pub projects: Vec<String>,
    labels: HashMap<String, String>,
    pub mode: Mode,
    layers: Vec<Layer>,
    focused_project: Option<usize>,
    pub rows: Vec<Value>,
    paging: Paging,
    pub scroll: u16,
    pub viewport: ListViewport,
    pub search: Option<Box<search::Search>>,
    pub commands: Option<commands::Commands>,
    pub theme: super::theme::Theme,
    pub details_visible: bool,
    pub prompt: Option<Prompt>,
    pub status: String,
    action_error: Option<ActionError>,
    pub next: Value,
    pub next_project: Option<String>,
    pub updated: Option<std::time::Instant>,
    pub register_prompt: bool,
    inspector_trail: Vec<Inspector>,
    next_inspector: u64,
    refresh: RefreshQueue,
    pub overview: Option<Overview>,
    pub overview_error: Option<String>,

    pub project_keys: HashMap<String, String>,
    pub toast: Option<Toast>,
    pub deferred: Option<String>,
    pub time: LocalTime,
    timeline_details: Option<Value>,
    pub timeline_viewport: TextViewport,
    pub timeline_restarted: bool,
    pub file_position: RevisionPosition,
    actions: Option<usize>,
    action_target: Option<task_write::TaskTarget>,
    submission: Submission,
    link_confirmation: Option<task_write::LinkConfirmation>,
    link_choices: Option<task_write::LinkChoices>,
    help: Option<usize>,
    pub answer_conflict: Option<SubmittedAnswer>,
    pub decision_expanded: bool,
    pub position_chosen: bool,
    pub last_option_offset: u16,
    pub visible_options: usize,
    pub option_area: (u16, u16),
    pub decision_context_hint: bool,
    /// The frame clock of the state glyphs; `off` unless the run loop sets it.
    pub animation: super::animation::Animation,
    /// Whether the last draw showed a glyph that moves, so the run loop redraws on the frame interval.
    pub animated_on_screen: bool,
    pub unavailable_cursor: usize,
    pub unavailable_viewport: ListViewport,
    decision_context: Option<Result<Value, String>>,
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

pub(super) fn author_label(author: &Value) -> String {
    if author["kind"] == "owner" {
        "You".into()
    } else if let Some(agent) = author["agent"].as_str() {
        agent.to_owned()
    } else {
        crate::presentation::author_label(author)
    }
}
#[cfg(test)]
pub(super) use navigation::event_summary;
pub(super) use navigation::{
    event_detail, event_name, event_target, history_row, status_event_target, timed_event,
    timeline_action,
};
pub(super) fn tag_text(tags: &Value) -> String {
    tags.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|tag| format!("#{tag}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn unavailable_sources(count: u64) -> String {
    format!("Unavailable sources: {count}")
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
            project_viewport: ListViewport::default(),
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
            port: None,
            projects: vec![],
            labels: HashMap::new(),
            mode: Mode::Browse,
            layers: vec![Layer::Browse],
            focused_project: None,
            rows: vec![],
            paging: Paging::default(),
            scroll: 0,
            viewport: ListViewport::default(),
            search: None,
            commands: None,
            theme: super::theme::Theme::Terminal,
            details_visible: true,
            prompt: None,
            status: String::new(),
            action_error: None,
            next: Value::Null,
            next_project: None,
            updated: None,
            register_prompt: false,
            inspector_trail: Vec::new(),
            next_inspector: 0,
            refresh: RefreshQueue::default(),
            overview: None,
            overview_error: None,

            project_keys: HashMap::new(),
            toast: None,
            deferred: None,
            time: LocalTime::new(zone),
            timeline_details: None,
            timeline_viewport: Default::default(),
            timeline_restarted: false,
            file_position: RevisionPosition::default(),
            actions: None,
            action_target: None,
            submission: Submission::default(),
            link_confirmation: None,
            link_choices: None,
            help: None,
            answer_conflict: None,
            decision_expanded: false,
            position_chosen: false,
            last_option_offset: 0,
            visible_options: 0,
            option_area: (0, 0),
            decision_context_hint: false,
            animation: super::animation::Animation::off(),
            animated_on_screen: false,
            unavailable_cursor: 0,
            unavailable_viewport: ListViewport::default(),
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
        if matches!(self.mode, Mode::Form(_)) {
            self.cancel_draft_reads();
        }
        self.set_layer(Layer::Form, matches!(mode, Mode::Form(_)));
        let previous = std::mem::replace(&mut self.mode, mode);
        if matches!(previous, Mode::Form(_)) && !matches!(self.mode, Mode::Form(_)) {
            self.deferred = None;
            self.refresh.draft_request = None;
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
        if !popup {
            self.project_viewport = ListViewport::default();
        }
        self.set_layer(Layer::Projects, popup);
        self.focused_project = selected;
    }

    pub fn unavailable_rows(&self) -> Vec<&Value> {
        self.unavailable_tabs()
            .into_iter()
            .filter(|row| self.in_scope(row))
            .collect()
    }

    pub fn unavailable_tabs(&self) -> Vec<&Value> {
        let Some(overview) = &self.overview else {
            return vec![];
        };
        let mut pages = Vec::new();
        if self.loc.project.is_none() {
            match self.loc.view {
                View::Workspace => {
                    for section in NEEDS_SECTIONS {
                        if let Some(rows) =
                            overview.status["needs_unavailable"][section.key].as_array()
                        {
                            pages.extend(rows);
                        }
                    }
                }
                View::AllTasks(_) | View::Inbox(_) | View::Timeline | View::AllFlows(_) => {
                    pages.extend(&self.paging.list_unavailable)
                }
                _ => {}
            }
        }
        let mut first_page = HashMap::with_capacity(pages.len());
        for &row in &pages {
            let path = row["project"].as_str().expect("project path");
            first_page.entry(path).or_insert(row);
        }
        let mut result = Vec::new();
        let mut seen = HashSet::with_capacity(overview.projects().len());
        for row in overview.projects().iter().chain(pages) {
            let path = row["project"].as_str().expect("project path");
            if !seen.insert(path) {
                continue;
            }
            if row["error"].is_object() {
                result.push(row);
            } else if let Some(&report) = first_page.get(path) {
                result.push(report);
            }
        }
        result
    }

    pub fn availability(&self) -> Availability<'_> {
        let rows = self.unavailable_rows();
        let eligible = matches!(
            self.loc.view,
            View::Workspace
                | View::Inbox(_)
                | View::Timeline
                | View::AllTasks(_)
                | View::AllFlows(_)
        );
        let all = self.loc.project.is_none();
        let collapsed = eligible && all && rows.len() >= UNAVAILABLE_LINE_FROM;
        Availability {
            any: !rows.is_empty(),
            banner: match rows.as_slice() {
                [row] if eligible && all => Some(*row),
                [row] if eligible && self.browse_error().is_none() => {
                    let duplicate = self.overview_error.as_ref().is_some_and(|notice| {
                        let error = &row["error"];
                        let message = error["message"]
                            .as_str()
                            .expect("project read error message");
                        let fix = error["fix"].as_str().expect("project read error fix");
                        *notice == Self::overview_notice(format_args!("{message} {fix}"))
                    });
                    (!duplicate).then_some(*row)
                }
                _ => None,
            },
            collapsed,
            count: (all && !collapsed && !rows.is_empty()).then_some(rows.len()),
        }
    }

    pub fn unavailable_line_applies(&self) -> bool {
        self.availability().collapsed
    }

    pub fn unavailable_line_selected(&self) -> bool {
        self.inspector.is_none()
            && !self.loc.past_unavailable_line
            && self.unavailable_line_applies()
    }

    pub fn open_unavailable(&mut self) {
        self.unavailable_cursor = 0;
        self.unavailable_viewport = ListViewport::default();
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
    fn reset_list(&mut self) {
        self.discard_pending();
        self.supersede_list_read();
        self.paging.requested.clear();
        self.refresh.queued.retry = None;
        self.paging.clear_failures();
    }

    fn set_filter(&mut self, owner: Value) {
        self.reset_list();
        self.loc.owner = owner;
        self.loc.index = 0;
    }

    pub fn set_view(&mut self, view: View) {
        self.reset_list();
        self.pages.clear_selection();
        self.action_error = None;
        self.prompt = None;
        self.submission.quick_answer = false;
        self.submission.reason = None;
        if self.loc.view == View::Timeline {
            self.timeline_details = None;
            self.timeline_restarted = false;
        }
        self.viewport = ListViewport::default();
        self.file_position = RevisionPosition::default();
        self.paging.missing_selection = None;
        self.layers[0] = Layer::for_view(&view);
        self.loc.view = view;
        self.reset_decision_display();
    }

    /// Applies the launch location to the first overview, once, and only while nothing was navigated.
    fn resolve_start(&mut self, overview: &Overview) -> Option<String> {
        let context = match std::mem::replace(&mut self.start, Start::Workspace) {
            Start::Directory(_)
                if self.loc.view == View::Workspace
                    && self.loc.project.is_none()
                    && self.trail_is_empty()
                    && self.top_layer() == Layer::Browse =>
            {
                "resolve working directory"
            }
            Start::Project(path)
                if self.loc.project.as_ref() == Some(&path) && self.trail_is_empty() =>
            {
                "resolve project"
            }
            _ => return None,
        };
        let resolved = match overview.resolution.as_ref().expect("launch resolution") {
            Ok(value) => value,
            Err(error) => return Some(format!("{context}: {error}")),
        };
        if let Some(root) = &resolved.root {
            if resolved.registered {
                self.pinned_project = Some(root.clone());
            }
            if let Some(path) = &self.loc.project
                && path != root
            {
                self.tree = tree::TaskTree::default();
                self.tree_states.remove(path);
            }
            self.loc.project = Some(root.clone());
        }
        None
    }

    /// The scope stays on an unregistered folder after `register_prompt` is cleared by navigation.
    fn scope_unregistered(&self) -> bool {
        self.overview.is_some()
            && self
                .loc
                .project
                .as_ref()
                .is_some_and(|path| !self.projects.contains(path))
    }

    pub(super) fn no_projects(&self) -> bool {
        self.overview.is_some() && self.projects.is_empty()
    }

    pub(super) fn can_register_here(&self) -> bool {
        self.scope_unregistered() || self.no_projects()
    }

    pub(super) fn has_pinned_project(&self) -> bool {
        self.pinned_project
            .as_ref()
            .is_some_and(|p| self.projects.first() == Some(p))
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
        self.labels = crate::records::project_labels(&projects);
        self.projects = projects;
    }
    pub fn distinct_key(&self, path: &str) -> &str {
        self.project_keys
            .get(path)
            .filter(|k| !k.eq_ignore_ascii_case(self.label(path)))
            .map_or("", String::as_str)
    }
    pub fn label<'a>(&'a self, project: &'a str) -> &'a str {
        project_label(&self.labels, project)
    }
    fn discard_pending(&mut self) {
        match self.pending.take() {
            Some(Pending::InspectMore(id)) => {
                if self
                    .inspector
                    .as_ref()
                    .is_some_and(|task| task.id == id && task.requested.is_some())
                    && !self.refresh.tasks.contains(&id)
                {
                    self.refresh.tasks.push_back(id);
                }
            }
            Some(Pending::Read) => self.refresh.interrupted_list = Some(1),
            Some(Pending::Replace(buffer)) => {
                self.refresh.interrupted_list = Some(buffer.depth.wanted);
            }
            Some(Pending::Tree(_)) => {
                self.tree.stop_build();
                self.refresh.interrupted_list = Some(self.paging.loaded_pages);
            }
            _ => {}
        }
        self.generation += 1;
    }

    fn supersede_list_read(&mut self) {
        self.refresh.interrupted_list = None;
        if let Some(list) = &self.refresh.list
            && list.epoch == self.refresh.list_epoch
            && list.pending.is_tree()
        {
            self.tree.stop_build();
        }
        self.refresh.list_epoch += 1;
    }

    fn request(&mut self, why: Pending, query: Query) {
        if self.refresh.building_list_refresh {
            let id = self.background(query);
            assert!(self.refresh.list.is_none(), "one list refresh");
            self.refresh.list = Some(ListRefresh {
                id,
                pending: why,
                epoch: self.refresh.list_epoch,
                scope: self.loc.list_scope(),
                result: None,
            });
            return;
        }
        let list_read = matches!(
            why,
            Pending::Read
                | Pending::Page(ListPart::Rows)
                | Pending::Replace(_)
                | Pending::TimelineFilter { .. }
        );
        let reloaded_scope = match &why {
            Pending::Read | Pending::Replace(_) => Some(self.loc.list_scope()),
            Pending::TimelineFilter { scope, .. } => Some(scope.clone()),
            _ => None,
        };
        // A new tree request already owns the replacement build.
        if why.is_tree() {
            self.generation += 1;
            self.refresh.list_epoch += 1;
            if why.reloads_tree() {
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
                self.supersede_list_read();
            }
            if let Some(scope) = reloaded_scope {
                self.refresh.failed_lists.retain(|failed| failed != &scope);
                self.take_list_needed(&scope);
            }
        }
        if !matches!(
            why,
            Pending::Page(ListPart::Section(_)) | Pending::SearchFile { .. }
        ) {
            self.status = "Loading…".into();
        }
        if match &why {
            Pending::Prepare { write, scope } => self
                .action_error
                .as_ref()
                .and_then(|failure| failure.prepare.as_ref())
                .is_some_and(|(failed, target)| failed == write && target == scope),
            Pending::Form | Pending::Answer(_) | Pending::Unlink => true,
            _ => false,
        } {
            self.action_error = None;
        }
        self.pending = Some(why);
        self.requests.push((self.generation, query));
    }

    fn background(&mut self, query: Query) -> u64 {
        let id = self.next_background;
        self.next_background -= 1;
        self.requests.push((id, query));
        id
    }
    pub fn toast(&mut self, text: impl Into<String>) {
        self.show_toast(text.into(), false);
    }

    fn show_toast(&mut self, text: String, failure: bool) {
        self.toast = Some(Toast {
            text,
            failure,
            expires: Instant::now() + TOAST_DURATION,
        });
    }

    fn needs_request(&self) -> super::service::NeedsRequest {
        self.overview
            .as_ref()
            .and_then(|o| o.needs.as_ref())
            .filter(|n| n.project == self.loc.project)
            .cloned()
            .unwrap_or_else(|| super::service::NeedsRequest {
                project: self.loc.project.clone(),
                pages: [1; NEEDS_SECTIONS.len()],
            })
    }
    fn needs_target(&self) -> Option<usize> {
        self.rows
            .iter()
            .skip(self.loc.index)
            .chain(self.rows.iter().take(self.loc.index))
            .find_map(|r| r["needs_more"].as_u64().map(|n| n as usize))
    }
    fn workspace(&mut self) {
        let Some(overview) = &self.overview else {
            return;
        };
        if !overview
            .needs
            .as_ref()
            .is_some_and(|n| n.project == self.loc.project)
        {
            if self.refresh.fetching.is_none() {
                self.retry();
            }
            return;
        }
        let mut data = overview.status.clone();
        if let Some(project) = &self.loc.project
            && let Some(summary) = overview
                .projects()
                .iter()
                .find(|r| r["project"] == *project)
        {
            data["counts"] = summary.clone();
        }
        let old = self
            .paging
            .missing_selection
            .take()
            .unwrap_or_else(|| list_identity(&self.selected()));
        if let Err(error) = self.read_overview(&data) {
            self.overview_error = Some(error.to_string());
        }
        self.refresh_page_failures();
        if let Some(index) = self.rows.iter().position(|row| list_identity(row) == old) {
            self.loc.index = index;
        }
    }

    pub(super) fn retry_target(&self) -> Option<Retry> {
        if self.connection_notice().is_some() || self.overview_error.is_some() {
            return Some(Retry::Overview);
        }
        if self.retry_versions() {
            return Some(Retry::Versions);
        }
        let failed = self.retryable_view_error();
        let overview = match self.top_layer() {
            Layer::Task => {
                let task = self.inspector.as_ref()?;
                if task.file.is_none()
                    && !matches!(self.pending, Some(Pending::Detail(_)))
                    && let Some((read, _)) = &task.failed_detail
                {
                    return Some(Retry::Detail(read.clone()));
                }
                failed
                    || task.file.is_none()
                        && (task.awaiting_retry() || task.visible_error(self).is_some())
            }
            Layer::Browse | Layer::Projects => {
                if !failed && self.preview_failed() {
                    return Some(Retry::Preview);
                }
                let availability = self.availability();
                failed
                    || availability.banner.is_some()
                    || availability.collapsed
                    || self
                        .focused_project()
                        .and_then(|i| self.projects.get(i))
                        .or(self.loc.project.as_ref())
                        .is_some_and(|p| self.project_error(p).is_some())
                    || matches!(self.loc.view, View::Projects(_))
                        && self.selected()["error"].is_object()
            }
            Layer::Unavailable => true,
            Layer::Decision => failed,
            Layer::Detail if self.loc.view == View::History => failed,
            _ => false,
        };
        overview.then_some(Retry::Overview)
    }

    pub fn retryable_view_error(&self) -> bool {
        self.browse_error().is_some()
            && !self.register_prompt
            && !matches!(self.loc.view, View::Task | View::HistoryEvent | View::File)
            && !(self.loc.view == View::Decision && self.monitor_draft())
    }

    pub fn project_error(&self, project: &str) -> Option<&Value> {
        self.overview.as_ref()?.projects().iter().find_map(|row| {
            (row["project"] == project && row["error"].is_object()).then_some(&row["error"])
        })
    }

    pub fn unavailable_projects(&self) -> usize {
        if self.loc.project.is_none() {
            return self.unavailable_rows().len();
        }
        self.overview.as_ref().map_or(0, |overview| {
            overview
                .projects()
                .iter()
                .filter(|row| row["error"].is_object())
                .count()
        })
    }

    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn error(&mut self, s: impl Into<String>) {
        let s = s.into();
        if s == CHOOSE_PROJECT_FIRST {
            self.prompt = Some(Prompt::ChooseProject);
            return;
        }
        self.action_error = Some(ActionError {
            message: s,
            prepare: None,
        });
    }
    fn selected_row(&self) -> Option<&Value> {
        if self.unavailable_line_selected() {
            return None;
        }
        self.rows.get(self.loc.index)
    }

    pub fn selected(&self) -> Value {
        self.selected_row().cloned().unwrap_or(Value::Null)
    }

    pub(in crate::tui) fn selected_record(&self) -> Option<&Value> {
        self.selected_row().filter(|row| match self.loc.view {
            View::Projects(_) => row["project"].is_string(),
            View::ProjectFiles => row["name"].is_string(),
            View::Timeline => row["event_id"].is_string(),
            _ => owner_id(row).is_string(),
        })
    }

    /// While pages remain, the larger of the overview's count and the loaded rows; then the loaded rows.
    pub fn open_decision_total(&self, counted: u64, loaded: usize) -> usize {
        if self.next.is_null() {
            loaded
        } else {
            loaded.max(counted as usize)
        }
    }

    fn item_project(&self, item: &Value) -> Option<String> {
        item["project"]
            .as_str()
            .map(str::to_string)
            .or_else(|| self.loc.project.clone())
    }
    pub fn move_by(&mut self, by: isize) {
        self.cancel_prepare();
        if self.top_layer() == Layer::Unavailable {
            self.move_unavailable(by);
            return;
        }
        let leading =
            usize::from(self.top_layer() == Layer::Browse && self.unavailable_line_applies());
        let len = leading + self.rows.len() + usize::from(self.has_load_more_row());
        if len == 0 {
            self.scroll = self
                .scroll
                .saturating_add_signed(by.clamp(i16::MIN as isize, i16::MAX as isize) as i16);
            return;
        }
        let current = if leading > 0 && !self.loc.past_unavailable_line {
            0
        } else {
            leading + self.loc.index
        };
        let next = current.saturating_add_signed(by).min(len - 1);
        if next != current {
            if next < leading {
                self.cancel_page_action();
            }
            self.move_selection(next.saturating_sub(leading));
            if leading > 0 {
                self.loc.past_unavailable_line = next > 0;
            }
        }
    }

    pub(super) fn selected_timeline_details(&self) -> bool {
        self.selected_row()
            .is_some_and(|row| self.timeline_details(row))
    }

    fn restore_selection(&mut self, identity: Option<Value>) -> bool {
        let matched = identity
            .as_ref()
            .and_then(|key| self.rows.iter().position(|row| list_identity(row) == *key));
        let index = matched.unwrap_or(self.loc.index);
        self.set_selection(index.min(self.rows.len().saturating_sub(1)));
        if matched.is_none()
            && matches!(
                self.loc.view,
                View::Timeline | View::History | View::Inbox(_)
            )
        {
            self.paging.missing_selection = identity;
        }
        matched.is_some()
    }

    pub fn select_row(&mut self, index: usize) {
        self.loc.past_unavailable_line = true;
        self.move_selection(index);
    }

    fn move_selection(&mut self, index: usize) {
        if index != self.loc.index {
            self.cancel_page_action();
        }
        self.set_selection(index);
    }

    fn set_selection(&mut self, index: usize) {
        if index != self.loc.index {
            self.pages.clear_selection();
        }
        self.paging.missing_selection = None;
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
        let Some(row) = self.selected_row() else {
            return;
        };
        if row["truncated"] == true {
            self.open_history(row.clone());
            return;
        }
        self.timeline_details = (!self.timeline_details(row)).then(|| list_identity(row));
        self.scroll = 0;
        self.timeline_viewport = Default::default();
    }

    fn toggle_logs(&mut self) {
        let mut filter = self.loc.owner.clone();
        super::form::toggle_logs(&mut filter);
        self.request_timeline_filter(self.loc.project.clone(), filter, false);
    }
    pub fn clear_timeline_filter(&mut self) {
        if self.loc.owner != json!({}) {
            self.request_timeline_filter(self.loc.project.clone(), json!({}), false);
        }
    }

    fn timeline_arguments(project: Option<&str>, filter: &Value) -> Value {
        let mut args = json!({"limit":super::service::EVENT_LIMIT});
        for key in ["groups", "task", "since", "until"] {
            if let Some(value) = filter.get(key) {
                args[key] = value.clone();
            }
        }
        if let Some(project) = project {
            args["project"] = json!(project);
        } else {
            args["all"] = true.into();
        }
        args
    }

    fn request_timeline_filter(&mut self, project: Option<String>, filter: Value, from_form: bool) {
        if !from_form {
            self.paging.requested.clear();
        }
        let args = Self::timeline_arguments(project.as_deref(), &filter);
        let scope = ListScope {
            view: View::Timeline,
            project,
            owner: filter,
        };
        self.call(
            Pending::TimelineFilter { scope, from_form },
            "timeline",
            args,
        );
    }

    fn location(&mut self, view: View, project: Option<String>, owner: Value) {
        let tree_position =
            matches!(self.loc.view, View::Tree(_)).then(|| self.save_tree_position());
        let save_position = match self.loc.view {
            View::AllTasks(_)
            | View::ProjectFiles
            | View::Inbox(_)
            | View::History
            | View::Timeline
            | View::AllFlows(_) => self.paging.loaded_pages > 0,
            View::Workspace | View::Projects(_) | View::File => true,
            View::Tree(_) | View::Decision | View::Task | View::HistoryEvent => false,
        };
        let saved = save_position.then(|| {
            let selection = (!self.rows.is_empty() && !self.load_more_selected())
                .then(|| list_identity(&self.selected()));
            ListPosition {
                first: self
                    .viewport
                    .scrolled_first()
                    .and_then(|i| ListViewport::record(&self.rows, i).map(|key| (i, key))),
                saved_page: (self.loc.view == View::File
                    || self.loc.view == View::Timeline && view == View::File)
                    .then(|| SavedPage {
                        rows: std::mem::take(&mut self.rows),
                        unavailable: std::mem::take(&mut self.paging.list_unavailable),
                        next: self.next.take(),
                        next_project: self.next_project.take(),
                        status: std::mem::take(&mut self.status),
                        scroll: self.scroll,
                        viewport: std::mem::take(&mut self.viewport),
                        revisions: RevisionPosition {
                            error: None,
                            ..std::mem::take(&mut self.file_position)
                        },
                    }),
                pages: self.paging.loaded_pages,
                selection,
            }
        });
        let mut search = self.search.take();
        if let Some(search) = &mut search {
            search.file_activation = None;
        }
        let mode = if search.is_some() {
            self.cancel_draft_reads();
            if let Some(picker) = self.picker_mut_at(Layer::Form)
                && picker.request.take().is_some()
            {
                picker.due = Some(Instant::now());
            }
            self.set_layer(Layer::Search, false);
            self.set_layer(Layer::Form, false);
            std::mem::replace(&mut self.mode, Mode::Browse)
        } else {
            Mode::Browse
        };
        self.cancel_task_read();
        self.trail.push(NavigationLayer {
            location: self.loc.clone(),
            position: saved,
            tree_position,
            inspector: self.inspector.take(),
            inspector_trail: std::mem::take(&mut self.inspector_trail),
            mode,
            search,
        });
        self.status.clear();
        self.register_prompt = false;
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
        self.refresh.open_view = true;
        self.refresh_if_changed();
    }
    pub fn project(&mut self, project: String) {
        self.show_tree(TaskFilter::Current, project);
    }
    fn mark_trees_dirty(&mut self) {
        self.tree.dirty = true;
        for tree in self.tree_states.values_mut() {
            tree.dirty = true;
        }
    }
    /// Whether the arrow keeps its own meaning on the selected row; otherwise it stands for Esc or Enter.
    pub fn arrow_bound(&self, right: bool) -> bool {
        if self.rows.is_empty() {
            return false;
        }
        match self.loc.view {
            View::Tree(_) => {
                if let Some(index) = self.focused_project {
                    return if right {
                        index < self.projects.len()
                    } else {
                        !self.trail.is_empty()
                    };
                }
                let row = self.selected();
                if right {
                    row["filter_more"] == true
                        || row["has_children"] == true
                        || row["page_owner"].is_string()
                } else {
                    row["parent"].is_string()
                        || row["expanded"] == true
                        || row["page_owner"].is_string()
                }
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
            self.fold_loaded_tree(right);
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
            tree_position,
            inspector,
            inspector_trail,
            mode,
            search,
        }) = self.trail.pop()
        {
            self.set_view(location.view.clone());
            self.loc = location;
            if let Some(position) = tree_position {
                self.restore_tree_position(position);
            }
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
                self.rows = page.rows;
                self.paging.list_unavailable = page.unavailable;
                self.next = page.next;
                self.next_project = page.next_project;
                self.paging.stale_page = false;
                self.status = page.status;
                self.paging.loaded_pages = position.pages;
                self.scroll = page.scroll;
                self.viewport = page.viewport;
                self.file_position = page.revisions;
                self.restore_selection(position.selection.take());
                return;
            }
            if let Some(position) = position {
                self.begin_list();
                self.paging.missing_selection = position.selection;
                if let Some((index, key)) = position.first {
                    self.viewport.first = index;
                    self.viewport.returning = Some(key);
                }
                self.read_page(
                    Pending::Replace(Box::new(ListBuffer {
                        depth: super::service::ReplayDepth::new(position.pages, false),
                        ..ListBuffer::default()
                    })),
                    Value::Null,
                );
            } else {
                self.refresh_view();
            }
        } else {
            self.status = format!(
                "At the first screen. Press {} for keys.",
                HintId::Keys.chord()
            );
        }
    }
    fn call(&mut self, pending: Pending, name: &str, args: Value) {
        let args = into_arguments(args);
        let edit_fields = match &pending {
            Pending::Rebase if name == "task_show" => Some(&[][..]),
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
    pub fn accept(&mut self, id: u64, result: Result<Reply>) {
        let Some(result) = self.accept_choices(id, result) else {
            return;
        };
        let Some(result) = self.accept_search(id, result) else {
            return;
        };
        let Some(result) = self.accept_page_details(id, result) else {
            return;
        };
        let Some(result) = self.accept_refresh(id, result) else {
            return;
        };
        if id == self.generation
            && let Some(pending) = self.pending.take()
        {
            let reload = matches!(
                pending,
                Pending::Read | Pending::Replace(_) | Pending::TimelineFilter { .. }
            ) || pending.reloads_tree();
            self.accept_pending(pending, result);
            if reload
                && self.paging.list_failure.is_none()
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
        if let Pending::SearchFile { revision, .. } = &pending
            && self
                .search
                .as_ref()
                .is_none_or(|search| search.revision != *revision)
        {
            return;
        }
        if let Pending::Prepare { write, scope } = pending {
            self.status.clear();
            let prepared = result.and_then(|reply| {
                let Reply::TaskWriteDetails(data) = reply else {
                    unreachable!("task write preflight")
                };
                self.prepare_task_form(write, &scope, data)
            });
            if let Err(error) = prepared {
                match &mut self.mode {
                    Mode::Form(form) => form.refuse(&error),
                    Mode::Browse => {
                        self.action_error = Some(ActionError {
                            message: format!("{error:#}"),
                            prepare: Some((write, scope)),
                        })
                    }
                }
            }
            return;
        }
        let result = result.and_then(|reply| {
            if pending.is_read() {
                ensure!(
                    matches!(reply, Reply::Data(_))
                        || matches!(
                            (&pending, &reply),
                            (Pending::Page(ListPart::Section(_)), Reply::Overview(_))
                        ),
                    "Unexpected response from daemon"
                );
            }
            Ok(reply)
        });
        let reply = match result {
            Ok(v) => v,
            Err(e) => {
                if pending.is_read() && disconnected(e.as_ref()) {
                    let page = matches!(
                        pending,
                        Pending::Page(_) | Pending::Versions(_) | Pending::InspectMore(_)
                    ) || matches!(pending, Pending::Replace(_) | Pending::Tree(_))
                        && !self.paging.requested.is_empty();
                    if pending.is_tree() {
                        self.tree.stop_build();
                    }
                    self.read_unreachable(page);
                    self.status.clear();
                    return;
                }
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
                    let direct = if let Pending::Page(part) = pending {
                        Some(part)
                    } else {
                        None
                    };
                    self.tree_failed(&text, code == Some(ErrorCode::CursorStale), direct);
                    return;
                }
                if let Pending::Page(part) = pending {
                    if part == ListPart::Rows && code == Some(ErrorCode::CursorStale) {
                        self.restart_more();
                    } else if let Some(action) = self.paging.take(&part) {
                        self.page_failed(part, action, text);
                    }
                    return;
                }
                if let Pending::Replace(mut buffer) = pending {
                    let stale = code == Some(ErrorCode::CursorStale);
                    if buffer.background && self.paging.requested(&ListPart::Rows).is_none() {
                        self.refresh.failed_lists.push(self.loc.list_scope());
                    } else if buffer.depth.restart(stale) {
                        if self.refresh_stale_order() {
                            return;
                        }
                        buffer.rows.clear();
                        buffer.unavailable.clear();
                        self.read_page(Pending::Replace(buffer), Value::Null);
                    } else if let Some(action) = self.paging.take(&ListPart::Rows) {
                        self.page_failed(ListPart::Rows, action, text);
                    } else {
                        self.paging.list_failure = Some(text);
                    }
                    return;
                }
                if matches!(
                    pending,
                    Pending::Read
                        | Pending::TimelineFilter {
                            from_form: false,
                            ..
                        }
                ) {
                    self.paging.list_failure = Some(text);
                    self.status.clear();
                    return;
                }
                if let Pending::InspectMore(_) = pending
                    && code == Some(ErrorCode::CursorStale)
                {
                    self.inspector.as_mut().expect("task page").restart_page();
                    self.reload_inspector();
                    return;
                }
                if matches!(pending, Pending::SearchFile { .. }) {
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
                    match pending {
                        Pending::Detail(read) => ins.failed_detail = Some((read, text)),
                        Pending::InspectMore(_) => {
                            ins.failed_page = ins.requested.take();
                            ins.error = text;
                        }
                        _ => unreachable!(),
                    }
                    return;
                }
                self.status.clear();
                match pending {
                    Pending::Versions(_) => {
                        self.revision_position_mut().error = Some(text);
                        return;
                    }
                    Pending::DecisionContext => {
                        self.decision_context = Some(Err(text));
                        return;
                    }
                    Pending::Detail(_) => {
                        self.paging.list_failure = Some(text);
                        return;
                    }
                    _ => {}
                }
                if let Pending::Answer(answer) = pending {
                    if code == Some(ErrorCode::Conflict)
                        && service_error.is_some_and(|error| {
                            error.detail["current_revision"].is_u64()
                                || error.detail["answer"].is_string()
                        })
                    {
                        self.mark_trees_dirty();
                        self.request_decision(Pending::AnswerConflict(answer));
                        return;
                    }
                    if let Some(review) = &mut self.submission.review {
                        review.form.refuse(&e);
                        return;
                    }
                }
                match &mut self.mode {
                    Mode::Form(form) => form.refuse(&e),
                    Mode::Browse => self.error(text),
                }
                return;
            }
        };
        let Some((pending, reply)) = self.prepare_page(pending, reply) else {
            return;
        };
        if !matches!(
            pending,
            Pending::Page(ListPart::Section(_)) | Pending::Tree(_) | Pending::SearchFile { .. }
        ) {
            self.status.clear();
        }
        match (pending, reply) {
            (Pending::SearchFile { project, .. }, Reply::Data(mut file)) => {
                self.search.as_mut().expect("search file").file_opened();
                file["project"] = json!(project);
                file["from_search"] = true.into();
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
                    task.finish_detail();
                    task.file = Some(TaskFile {
                        position: RevisionPosition::default(),
                        row,
                        details,
                        scroll: 0,
                    });
                } else {
                    self.location(View::File, self.item_project(&row), row);
                }
            }
            (Pending::Detail(DetailRead::History(_)), Reply::Data(data)) => {
                if let Some(i) = self.inspector.as_mut() {
                    i.finish_detail();
                    i.event_detail = Some(InspectorDetail::History(data));
                    i.detail_scroll = 0;
                } else {
                    self.open_history_event(&data);
                }
            }
            (Pending::Detail(DetailRead::Timeline(entry)), Reply::Data(data)) => {
                if let Some(task) = self.inspector.as_mut() {
                    task.finish_detail();
                    if let Some(row) = task.questions.get_mut(task.index)
                        && *row == entry
                    {
                        *row = data;
                        task.timeline_details = true;
                        task.timeline_viewport = Default::default();
                    }
                } else if self.selected_row() == Some(&entry) {
                    self.rows[self.loc.index] = data;
                    self.toggle_timeline_details();
                }
            }
            (Pending::DecisionContext, Reply::Data(context)) => {
                self.decision_context = Some(Ok(context));
            }
            (
                pending @ (Pending::Page(_)
                | Pending::Tree(_)
                | Pending::Versions(_)
                | Pending::InspectMore(_)
                | Pending::Read
                | Pending::Replace(_)),
                reply,
            ) => {
                self.accept_page(pending, reply);
            }
            (pending, reply) => self.accept_submission(pending, reply),
        }
    }
    pub fn open(&mut self) -> Result<()> {
        if self.unavailable_line_selected() {
            self.open_unavailable();
            return Ok(());
        }
        if self.load_more_selected() {
            self.load(true);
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
        if self.loc.view == View::Projects(ProjectSegment::Registered)
            && row[REGISTER_ROW_FIELD] == true
        {
            return self.activate(Command::Navigate(Navigation::Register));
        }
        if matches!(self.loc.view, View::Projects(_)) && row["project"].is_string() {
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
    pub fn toggle_details(&mut self) {
        self.details_visible = !self.details_visible;
    }

    pub(super) fn can_toggle_details(&self) -> bool {
        self.top_layer() == Layer::Browse
            && !self.projects.is_empty()
            && !self.empty_project()
            && !self.register_prompt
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
            .unwrap_or(0);
        self.set_focused_project(Some(selected), true);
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
        match self.top_bar_view().clone() {
            View::Tree(_) | View::AllTasks(_) | View::Projects(_) => self.scope_tasks(scope),
            View::ProjectFiles if scope.is_none() => self.location(
                View::Projects(ProjectSegment::Registered),
                None,
                Value::Null,
            ),
            View::Timeline => self.location(View::Timeline, scope, json!({})),
            view => self.location(view, scope, Value::Null),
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
                TASK_SEGMENTS.map(|(_, _, cmd)| cmd).to_vec(),
            ),
            View::Inbox(filter) => (
                DECISION_SEGMENTS.iter().position(|(_, f)| *f == filter),
                DECISION_SEGMENTS
                    .map(|(_, f)| Command::Navigate(Navigation::Decisions(f)))
                    .to_vec(),
            ),
            View::Projects(segment) => (
                PROJECT_SEGMENTS
                    .iter()
                    .position(|(_, state)| *state == segment),
                PROJECT_SEGMENTS
                    .map(|(_, s)| Command::Navigate(Navigation::Projects(s)))
                    .to_vec(),
            ),
            _ => return Ok(()),
        };
        let index = index.expect("active segment");
        self.activate(options[(index as isize + delta).rem_euclid(options.len() as isize) as usize])
    }

    pub fn activate(&mut self, cmd: Command) -> Result<()> {
        use Command::*;
        if cmd.is_write() && self.refuse_offline_write() {
            return Ok(());
        }
        match cmd {
            Commands => self.open_commands(),
            Theme => {
                use super::theme::Theme;
                self.theme = match self.theme {
                    Theme::Terminal => Theme::Light,
                    Theme::Light => Theme::Dark,
                    Theme::Dark => Theme::Terminal,
                };
            }
            Search => self.open_search(),
            Help => self.toggle_keys(),
            Refresh => match self.retry_target() {
                Some(Retry::Versions) => self.more_versions()?,
                Some(Retry::Detail(DetailRead::File(row))) => self.open_file(row)?,
                Some(Retry::Detail(DetailRead::History(entry) | DetailRead::Timeline(entry))) => {
                    self.open_history(entry)
                }
                Some(Retry::Preview) => self.retry_preview(),
                Some(Retry::Overview) | None => {
                    self.action_error = None;
                    if self.top_layer() == Layer::Task
                        && let Some(task) = &mut self.inspector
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
                        task.requested = task.requested.or(task.failed_page);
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
                        self.tree.stop_build();
                    }
                    self.retry_pages();
                    self.retry();
                }
            },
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
            ToggleDetails => self.toggle_details(),
            SaveCopy => self.save_file()?,
            More if self.top_layer() == Layer::Actions && self.link_choices.is_some() => {
                self.more_choices()
            }
            More if self.revisions().is_some() => self.more_versions()?,
            More if self.top_layer() == Layer::Search => self.more_search_results(),
            More if self.top_layer() == Layer::Task => {
                let task = self.inspector.as_ref().expect("task layer");
                if let Some(action) = task.page_entry() {
                    self.inspector_action(action)?;
                }
            }
            More => self.load(true),
            Navigate(navigation) => self.navigate(navigation)?,
        }
        Ok(())
    }

    fn navigate(&mut self, cmd: Navigation) -> Result<()> {
        use Navigation::*;
        let picker = self.top_layer() == Layer::Projects;
        if picker {
            self.set_focused_project(None, false);
        }
        self.cancel_prepare();
        self.set_layer(Layer::Discard, false);
        self.set_mode(Mode::Browse);
        let scope = if picker && matches!(cmd, WorkspaceTasks | WorkspaceFlows) {
            None
        } else {
            self.loc.project.clone()
        };
        match cmd {
            Register => {
                let directory = scope
                    .as_deref()
                    .filter(|_| self.scope_unregistered())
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
            FilesOrProjects if picker => {
                self.location(View::Projects(ProjectSegment::Active), None, Value::Null)
            }
            FilesOrProjects => {
                if scope.is_some() {
                    self.location(View::ProjectFiles, scope, Value::Null)
                } else {
                    self.location(
                        View::Projects(ProjectSegment::Registered),
                        None,
                        Value::Null,
                    )
                }
            }
            Projects(s) => self.location(View::Projects(s), None, Value::Null),
            Timeline => self.location(View::Timeline, scope, json!({})),
            TaskFilters => {
                self.set_mode(Mode::form(self.task_filter_form()));
            }
            NewProjectTask => self.create_task(scope, Value::Null)?,
            FilterTimeline => {
                self.set_mode(Mode::form(Form::timeline_filter(
                    &self.loc.owner,
                    scope.is_none().then(|| {
                        self.projects
                            .iter()
                            .map(|p| (p.clone(), self.label(p).to_owned()))
                            .collect()
                    }),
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
            if matches!(self.pending, Some(Pending::Versions(_))) {
                task.file = None;
                self.discard_pending();
                return;
            }
            if task.file.take().is_none() && task.event_detail.take().is_none() {
                self.close_inspector();
            }
            return;
        }
        if self.preparing() {
            self.cancel_prepare();
            return;
        }
        if self.saving() {
            self.status = "Saving…".into();
            return;
        }
        if (matches!(&self.mode,Mode::Form(form) if form.dirty())
            || self.submission.reason.is_some()
            || self
                .submission
                .review
                .as_ref()
                .is_some_and(|review| review.form.dirty()))
            && !self.has_layer(Layer::Discard)
        {
            self.set_layer(Layer::Discard, true);
            self.status = format!(
                "Discard changes? {} discards. {} keeps editing.",
                HintId::Enter.chord(),
                HintId::LeaveEsc.chord()
            );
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
            self.leave_form();
        }
    }
}

#[test]
fn list_reply_status() {
    use DecisionFilter::{All, Answered, Open};

    let mut app = App::new(
        Start::Project("/work/Alpha".into()),
        jiff::tz::TimeZone::UTC,
    );
    app.set_view(View::Tree(TaskFilter::Current));
    let data = json!({"items":[{"id":"T1"}],"next_cursor":null});
    app.paging.request(
        ListPart::Rows,
        PageAction {
            select_added: false,
        },
    );
    app.accept_pending(
        Pending::Page(ListPart::Rows),
        Ok(crate::tui::tests::tasks_reply(data)),
    );
    assert_eq!(app.status, "1 task. Page loaded");

    for (view, next, head) in [
        (View::Inbox(Open), true, "0 open"),
        (View::Inbox(Answered), false, "0 answered"),
        (View::Inbox(Answered), true, "0 answered"),
        (View::Inbox(All), true, "0 decisions"),
        (View::AllFlows(FlowSegment::All), true, "0 flows"),
        (View::AllFlows(FlowSegment::Active), false, "0 flows"),
        (View::ProjectFiles, false, "0 files"),
        (View::History, true, "0 events"),
        (View::Timeline, true, ""),
    ] {
        let mut app = App::new(
            Start::Project("/work/Alpha".into()),
            jiff::tz::TimeZone::UTC,
        );
        app.set_view(view);
        app.status = "Existing status".into();
        let mut data = json!({"items":[],"next_cursor":next.then_some("next"),"coverage":[{"partial":true}],"unavailable_count":2});
        if matches!(app.loc.view, View::ProjectFiles | View::History) {
            app.accept_pending(Pending::Read, Ok(Reply::Data(data)));
            assert_eq!(
                app.status,
                format!("{head}   Indexing incomplete   Unavailable sources: 2")
            );
            continue;
        }
        data["unavailable"] =
            json!([{"project":"/work/Beta","error":{"message":"offline","fix":"Retry."}}]);
        if matches!(app.loc.view, View::AllFlows(_)) {
            let mut all = crate::tui::tests::ready();
            all.loc.project = None;
            all.set_view(app.loc.view.clone());
            all.load(false);
            let (id, _) = all.requests.pop().unwrap();
            all.accept(id, Ok(Reply::Data(data.clone())));
            assert_eq!(all.status, head);
            assert_eq!(all.unavailable_projects(), 1);
        }
        app.accept_pending(Pending::Read, Ok(Reply::Data(data)));
        assert_eq!(
            app.status,
            format!(
                "{head}   Unavailable projects: 1   Indexing incomplete   Unavailable sources: 2"
            )
        );
    }
}
