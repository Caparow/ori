use super::{App, Layer, PageAction, Pending, Query, ReadRequest, Reply, TaskTab, View};
use crate::operations::into_arguments;
use crate::tui::model::search_file;
use crate::tui::{
    command::hints::HintId,
    form::Editor,
    service::{ReplayDepth, ServiceError, Settings},
};
use anyhow::Result;
use serde_json::{Value, json};
use std::collections::HashMap;

const MODES: [(&str, &str); 4] = [
    ("ranked", "Best match"),
    ("exact", "Exact text"),
    ("regex", "Pattern"),
    ("semantic", "Similar meaning"),
];
const SEMANTIC_MODE: usize = 3;
const MAX_FIELDS: usize = 2;
const CLOSED_STATUS: &str = "closed";
use crate::tui::service::continue_empty;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum Focus {
    Query,
    Scope,
    Mode,
    Closed,
    Type,
    Status,
    Field,
    Tag,
}
const FIELDS: &[(&str, &[&str])] = &[
    ("Titles", &["title"]),
    ("Descriptions", &["description"]),
    ("Requirements", &["requirements"]),
    ("Tags", &["tag"]),
    ("Notes", &["note"]),
    ("Logs", &["log"]),
    ("Decisions", &["question", "option", "answer", "reason"]),
    ("Files", &["name", "filename", "file"]),
];

impl Focus {
    const ORDER: [Self; 8] = [
        Self::Query,
        Self::Scope,
        Self::Mode,
        Self::Closed,
        Self::Type,
        Self::Status,
        Self::Field,
        Self::Tag,
    ];

    pub fn step(self, delta: isize) -> Self {
        Self::ORDER[(self as isize + delta).rem_euclid(Self::ORDER.len() as isize) as usize]
    }
}

pub(in crate::tui) struct TaskMatch {
    pub record: Value,
    tab: TaskTab,
    pub title: Option<Value>,
    pub fields: Vec<Value>,
}

#[derive(Clone)]
pub(in crate::tui) enum Selection {
    Task(Value, TaskTab),
    File(Value),
}

#[derive(Default)]
pub(in crate::tui) struct Results {
    pub tasks: Vec<TaskMatch>,
    pub files: Vec<Value>,
}

pub(in crate::tui) fn title_field(hit: &Value) -> bool {
    if hit["task_type"] == "decision" {
        hit["field"] == "question"
    } else {
        hit["field"] == "title"
    }
}

fn identity(hit: &Value) -> (&Value, &Value, Option<&Value>) {
    (&hit["project"], &hit["task_id"], search_file(hit))
}

impl Results {
    fn append(&mut self, hits: Vec<Value>) {
        for hit in hits {
            let project = &hit["project"];
            if search_file(&hit).is_some() {
                if let Some(existing) = self
                    .files
                    .iter_mut()
                    .find(|file| identity(file) == identity(&hit))
                {
                    if existing["field"] != "file" && hit["field"] == "file" {
                        *existing = hit;
                    }
                } else {
                    self.files.push(hit);
                }
            } else if let Some(task) = hit["task_id"].as_str() {
                let index = self
                    .tasks
                    .iter()
                    .position(|row| identity(&row.record) == identity(&hit));
                let row = if let Some(index) = index {
                    &mut self.tasks[index]
                } else {
                    self.tasks.push(TaskMatch {
                        record: json!({
                            "project": project, "task_id": task, "title": hit["task_title"],
                            "status": hit["task_status"], "type": hit["task_type"],
                            "archived": hit["task_archived"], "disposition": hit["task_disposition"],
                            "flow_state": hit["flow_state"], "wait_key": hit["wait_key"],
                        }),
                        tab: if hit["field"] == "log" {
                            TaskTab::Log
                        } else {
                            TaskTab::Work
                        },
                        title: None,
                        fields: Vec::new(),
                    });
                    self.tasks.last_mut().expect("inserted task match")
                };
                if title_field(&hit) {
                    if row.title.is_none() {
                        row.title = Some(hit);
                    }
                } else if row.fields.len() < MAX_FIELDS
                    && !matches!(
                        hit["field"].as_str(),
                        Some("id" | "session" | "working_revision")
                    )
                    && !row
                        .fields
                        .iter()
                        .any(|field| field["field"] == hit["field"])
                {
                    row.fields.push(hit);
                }
            }
        }
    }

    pub fn len(&self) -> usize {
        self.tasks.len() + self.files.len()
    }

    fn selection(&self, index: usize) -> Option<Selection> {
        if let Some(task) = self.tasks.get(index) {
            Some(Selection::Task(task.record.clone(), task.tab))
        } else {
            self.files
                .get(index - self.tasks.len())
                .cloned()
                .map(Selection::File)
        }
    }

    fn identities(&self) -> impl Iterator<Item = (&Value, &Value, Option<&Value>)> {
        self.tasks
            .iter()
            .map(|row| &row.record)
            .chain(&self.files)
            .map(identity)
    }
}

pub(super) struct FileActivation {
    project: String,
    task: Option<String>,
    name: String,
}

/// Which finished work a search includes; archived items stay hidden unless asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Visibility {
    ClosedShown,
    ClosedHidden,
    ArchivedShown,
}

/// Ordered by how much is included; the arrows move along it without wrapping.
const VISIBILITIES: [Visibility; 3] = [
    Visibility::ClosedHidden,
    Visibility::ClosedShown,
    Visibility::ArchivedShown,
];

/// The values chosen on one facet and the value the arrows currently point at.
#[derive(Default)]
struct Facet {
    chosen: Vec<usize>,
    cursor: usize,
}

impl Facet {
    fn toggle(&mut self) {
        match self.chosen.iter().position(|value| *value == self.cursor) {
            Some(position) => {
                self.chosen.remove(position);
            }
            None => {
                self.chosen.push(self.cursor);
                self.chosen.sort_unstable();
            }
        }
    }

    fn step(&mut self, delta: isize, size: usize) {
        if size != 0 {
            self.cursor = (self.cursor as isize + delta).rem_euclid(size as isize) as usize;
        }
    }

    fn label(&self, name: &str, focused: bool, value: impl Fn(usize) -> String) -> String {
        if focused {
            let mark = if self.chosen.contains(&self.cursor) {
                " ✓"
            } else {
                ""
            };
            let count = if self.chosen.is_empty() {
                String::new()
            } else {
                format!(" ({})", self.chosen.len())
            };
            format!("{name}: {}{mark}{count}", value(self.cursor))
        } else if self.chosen.is_empty() {
            format!("{name}: Any")
        } else {
            let values = self
                .chosen
                .iter()
                .map(|index| value(*index))
                .collect::<Vec<_>>();
            format!("{name}: {}", values.join(", "))
        }
    }
}

struct QueryTarget {
    id: u64,
    revision: u64,
}

pub(in crate::tui) struct Search {
    pub editor: Editor,
    pub focus: Focus,
    /// Whether a filter cell has been entered with Space; only then Space toggles values.
    pub inside_filter: bool,
    /// Sources the search could not read, as counted by the server for the latest page.
    pub unavailable_sources: u64,
    project: Option<String>,
    all: bool,
    mode: usize,
    visibility: Visibility,
    kind: Facet,
    status: Facet,
    field: Facet,
    tag: Facet,
    known_tags: Vec<String>,
    tag_scope: Option<(bool, Visibility)>,
    tag_request: Option<u64>,
    tag_error: Option<String>,
    pub tag_unavailable: usize,
    settings: Option<Settings>,
    settings_request: Option<u64>,
    settings_error: Option<String>,
    query_error: Option<String>,
    activation_error: Option<String>,
    coverage_error: Option<String>,
    query_request: ReadRequest<Option<QueryTarget>>,
    pub(super) file_activation: Option<FileActivation>,
    pub(super) revision: u64,
    needs_query: bool,
    cursor: Value,
    empty_pages: usize,
    pub viewport: super::ListViewport,
    pub results: Results,
    pub selected: usize,
    depth: ReplayDepth,
    replay: Option<(Results, Value)>,
}

impl Search {
    fn new(project: Option<String>) -> Self {
        Self {
            editor: Editor::default(),
            focus: Focus::Query,
            inside_filter: false,
            all: project.is_none(),
            unavailable_sources: 0,
            project,
            mode: 0,
            visibility: Visibility::ClosedShown,
            kind: Facet::default(),
            status: Facet::default(),
            field: Facet::default(),
            tag: Facet::default(),
            known_tags: Vec::new(),
            tag_scope: None,
            tag_request: None,
            tag_error: None,
            tag_unavailable: 0,
            settings: None,
            settings_request: None,
            settings_error: None,
            query_error: None,
            activation_error: None,
            coverage_error: None,
            query_request: ReadRequest {
                target: None,
                action: None,
            },
            file_activation: None,
            revision: 0,
            needs_query: false,
            cursor: Value::Null,
            empty_pages: 0,
            viewport: Default::default(),
            results: Results::default(),
            selected: 0,
            depth: ReplayDepth::new(1, false),
            replay: None,
        }
    }

    pub fn project(&self) -> Option<&str> {
        if self.all {
            None
        } else {
            self.project.as_deref()
        }
    }

    pub fn can_change_setting(&self) -> bool {
        match self.focus {
            Focus::Query => false,
            Focus::Scope => self.project.is_some(),
            Focus::Tag => !self.known_tags.is_empty() && self.tag_request.is_none(),
            Focus::Mode | Focus::Closed | Focus::Type | Focus::Status | Focus::Field => true,
        }
    }

    pub fn can_filter(&self) -> bool {
        matches!(
            self.focus,
            Focus::Type | Focus::Status | Focus::Field | Focus::Tag
        ) && self.can_change_setting()
    }

    pub fn mode(&self) -> &str {
        MODES[self.mode].1
    }

    pub fn engine_label(&self) -> &str {
        match self.mode {
            0..SEMANTIC_MODE => self.mode(),
            SEMANTIC_MODE => match &self.settings {
                Some(settings) if settings.semantic_search => "Lexical + semantic",
                Some(_) => "Semantic unavailable",
                None => "Semantic settings pending",
            },
            _ => unreachable!("search mode"),
        }
    }

    pub fn ranked(&self) -> bool {
        MODES[self.mode].0 == "ranked"
    }

    pub fn closed(&self) -> &str {
        match self.visibility {
            Visibility::ClosedShown => "closed shown",
            Visibility::ClosedHidden => "closed hidden",
            Visibility::ArchivedShown => "archived shown",
        }
    }

    pub fn facets(&self) -> [(Focus, String); 4] {
        let focused = |focus| self.inside_filter && self.focus == focus;
        [
            (
                Focus::Type,
                self.kind.label("Type", focused(Focus::Type), |i| {
                    crate::presentation::kind_label(crate::vocabulary::KINDS[i]).into()
                }),
            ),
            (
                Focus::Status,
                self.status.label("Status", focused(Focus::Status), |i| {
                    crate::presentation::status_label(crate::tui::form::statuses()[i]).into()
                }),
            ),
            (
                Focus::Field,
                self.field
                    .label("Field", focused(Focus::Field), |i| FIELDS[i].0.into()),
            ),
            (
                Focus::Tag,
                if self.known_tags.is_empty() {
                    if self.tag_unavailable > 0 {
                        "Tag: Unknown".into()
                    } else {
                        "Tag: None".into()
                    }
                } else {
                    self.tag.label("Tag", focused(Focus::Tag), |i| {
                        format!("#{}", self.known_tags[i])
                    })
                },
            ),
        ]
    }

    pub fn reset(&mut self) {
        self.kind = Facet::default();
        self.status = Facet::default();
        self.field = Facet::default();
        self.tag = Facet::default();
        self.visibility = Visibility::ClosedShown;
        self.focus = Focus::Query;
        self.inside_filter = false;
        self.restart();
    }
    pub fn clear_facet(&mut self) {
        match self.focus {
            Focus::Type => self.kind.chosen.clear(),
            Focus::Status => self.status.chosen.clear(),
            Focus::Field => self.field.chosen.clear(),
            Focus::Tag => self.tag.chosen.clear(),
            _ => return,
        }
        self.restart();
    }

    pub fn set_focus(&mut self, focus: Focus) {
        self.focus = focus;
        self.inside_filter = false;
    }

    /// Leaves an entered filter; false when none was entered.
    pub fn leave_filter(&mut self) -> bool {
        std::mem::take(&mut self.inside_filter)
    }

    pub fn toggle_choice(&mut self) {
        if !self.can_filter() {
            return;
        }
        if !self.inside_filter {
            self.inside_filter = true;
            return;
        }
        match self.focus {
            Focus::Type => self.kind.toggle(),
            Focus::Status => {
                self.status.toggle();
                if self.status_chosen(CLOSED_STATUS) && self.visibility == Visibility::ClosedHidden
                {
                    self.visibility = Visibility::ClosedShown;
                }
            }
            Focus::Field => self.field.toggle(),
            Focus::Tag => self.tag.toggle(),
            _ => return,
        }
        self.restart();
    }

    fn status_chosen(&self, status: &str) -> bool {
        self.status
            .chosen
            .iter()
            .any(|index| crate::tui::form::statuses()[*index] == status)
    }

    pub fn change(&mut self, delta: isize) {
        match self.focus {
            Focus::Query => unreachable!("search choice"),
            Focus::Scope if self.project.is_some() => self.all = !self.all,
            Focus::Scope => return,
            Focus::Mode => {
                self.mode = (self.mode as isize + delta).rem_euclid(MODES.len() as isize) as usize
            }
            Focus::Closed => {
                let position = VISIBILITIES
                    .iter()
                    .position(|visibility| *visibility == self.visibility)
                    .expect("listed visibility");
                let target = (position as isize + delta).clamp(0, VISIBILITIES.len() as isize - 1);
                if target as usize == position {
                    return;
                }
                self.visibility = VISIBILITIES[target as usize];
                if self.visibility == Visibility::ClosedHidden {
                    let statuses = crate::tui::form::statuses();
                    self.status
                        .chosen
                        .retain(|index| statuses[*index] != CLOSED_STATUS);
                }
            }
            Focus::Type => return self.kind.step(delta, crate::vocabulary::KINDS.len()),
            Focus::Status => return self.status.step(delta, crate::tui::form::statuses().len()),
            Focus::Field => return self.field.step(delta, FIELDS.len()),
            Focus::Tag if self.can_change_setting() => {
                return self.tag.step(delta, self.known_tags.len());
            }
            Focus::Tag => return,
        }
        self.restart();
    }

    pub fn edit(&mut self, edit: impl FnOnce(&mut Editor)) {
        let before = self.editor.value.clone();
        edit(&mut self.editor);
        if self.editor.value != before {
            self.restart();
        }
    }

    fn restart(&mut self) {
        self.file_activation = None;
        self.activation_error = None;
        self.revision += 1;
        self.needs_query = !self.editor.value.trim().is_empty();
        self.query_error = None;
        self.coverage_error = None;
        self.unavailable_sources = 0;
        self.cursor = Value::Null;
        self.empty_pages = 0;
        self.query_request.action = None;
        self.viewport = Default::default();
        self.results = Results::default();
        self.selected = 0;
        self.depth = ReplayDepth::new(1, false);
        self.replay = None;
    }

    pub(in crate::tui) fn page(&self) -> crate::tui::picker::ListPage {
        crate::tui::picker::ListPage::new(
            self.selected,
            self.results.len(),
            !self.cursor.is_null(),
            self.needs_query || self.query_request.target.is_some(),
        )
    }
    pub fn move_by(&mut self, delta: isize) {
        let len = self.results.len() + usize::from(self.page().more());
        self.select(
            self.selected
                .saturating_add_signed(delta)
                .min(len.saturating_sub(1)),
        );
    }

    pub fn select(&mut self, index: usize) {
        if index != self.selected {
            PageAction::cancel(self.query_request.action.as_mut());
        }
        self.selected = index;
    }

    fn interrupt_query(&mut self) {
        if self.replay.take().is_some() {
            self.depth = ReplayDepth::new(self.depth.wanted, true);
        }
        self.query_request.action = None;
    }

    fn load_more(&mut self, action: PageAction) {
        if !self.cursor.is_null() && self.query_request.target.is_none() && !self.needs_query {
            self.needs_query = true;
            self.depth = ReplayDepth::new(self.depth.pages + 1, true);
            self.query_request.action = Some(action);
        }
    }

    fn scope_args(&self) -> Value {
        let mut args = json!({"active_only": self.visibility == Visibility::ClosedHidden});
        if self.visibility == Visibility::ClosedShown {
            args["archived"] = false.into();
        }
        if let Some(project) = self.project() {
            args["project"] = project.into();
        } else {
            args["all"] = true.into();
        }
        args
    }

    fn selected_tags(&self) -> Vec<&str> {
        self.tag
            .chosen
            .iter()
            .map(|&index| self.known_tags[index].as_str())
            .collect()
    }

    fn tag_query(&mut self) -> Option<Query> {
        let scope = (self.all, self.visibility);
        if self.tag_scope == Some(scope) {
            return None;
        }
        self.tag_scope = Some(scope);
        self.tag_error = None;
        self.tag_unavailable = 0;
        Some(Query::TaskTags(into_arguments(self.scope_args())))
    }

    fn receive_tags(&mut self, reply: Result<Reply>) {
        // Input can change the scope before the next dispatch installs a new request ID.
        if self.tag_scope != Some((self.all, self.visibility)) {
            return;
        }
        let tags = reply.map(|reply| {
            let Reply::Data(data) = reply else {
                unreachable!("task tags reply")
            };
            self.tag_unavailable = data["unavailable"]
                .as_array()
                .expect("tag availability")
                .len();
            data["items"]
                .as_array()
                .expect("task tags")
                .iter()
                .map(|item| item["tag"].as_str().expect("task tag").to_owned())
                .collect::<Vec<_>>()
        });
        match tags {
            Ok(mut tags) => {
                // Counts and ordering can both change when switching scope.
                let selected = self.selected_tags();
                if self.tag_unavailable > 0 {
                    for &tag in &selected {
                        if !tags.iter().any(|known| known == tag) {
                            tags.push(tag.to_owned());
                        }
                    }
                }
                let chosen = tags
                    .iter()
                    .enumerate()
                    .filter_map(|(index, name)| selected.contains(&name.as_str()).then_some(index))
                    .collect();
                self.tag = Facet { chosen, cursor: 0 };
                self.known_tags = tags;
                if self.known_tags.is_empty() && self.focus == Focus::Tag {
                    self.inside_filter = false;
                }
            }
            Err(error) => self.tag_error = Some(format!("Could not read task tags. {error:#}")),
        }
    }

    fn query(&mut self) -> Option<Query> {
        if !self.needs_query
            || (self.tag_request.is_some() && !self.tag.chosen.is_empty())
            || self.query_request.target.is_some()
            || (self.mode == SEMANTIC_MODE
                && (self.settings_request.is_some()
                    || self.settings_error.is_some()
                    || !self
                        .settings
                        .as_ref()
                        .is_some_and(|settings| settings.semantic_search)))
        {
            return None;
        }
        self.needs_query = false;
        self.query_error = None;
        self.coverage_error = None;
        let mut args = self.scope_args();
        args["text"] = self.editor.value.trim().into();
        args["mode"] = MODES[self.mode].0.into();
        args["verbose"] = true.into();
        args["limit"] = crate::tui::service::EVENT_LIMIT.into();
        if !self.tag.chosen.is_empty() {
            args["tag"] = json!(self.selected_tags());
        }
        if !self.kind.chosen.is_empty() {
            args["type"] = json!(
                self.kind
                    .chosen
                    .iter()
                    .map(|index| crate::vocabulary::KINDS[*index])
                    .collect::<Vec<_>>()
            );
        }
        if !self.status.chosen.is_empty() {
            args["status"] = json!(
                self.status
                    .chosen
                    .iter()
                    .map(|index| crate::tui::form::statuses()[*index])
                    .collect::<Vec<_>>()
            );
        }
        if !self.field.chosen.is_empty() {
            let mut fields: Vec<&str> = Vec::new();
            for index in &self.field.chosen {
                for field in FIELDS[*index].1 {
                    if !fields.contains(field) {
                        fields.push(field);
                    }
                }
            }
            args["field"] = json!(fields);
        }
        let cursor = self.replay.as_ref().map_or(&self.cursor, |(_, c)| c);
        if !cursor.is_null() {
            args["cursor"] = cursor.clone();
        }
        Some(Query::Operation {
            name: "search_query".into(),
            args: into_arguments(args),
            edit_fields: None,
        })
    }

    fn receive_settings(&mut self, reply: Result<Reply>) {
        match reply {
            Ok(Reply::Settings(settings)) => {
                self.settings_error = None;
                let changed = self
                    .settings
                    .as_ref()
                    .is_some_and(|previous| previous != &settings);
                self.settings = Some(settings);
                if changed && self.mode == SEMANTIC_MODE {
                    self.restart();
                }
            }
            Ok(_) => unreachable!("settings reply"),
            Err(error) => {
                self.settings_error = Some(format!("Could not read search settings. {error:#}"))
            }
        }
    }

    fn receive_results(
        &mut self,
        reply: Result<Reply>,
        labels: &HashMap<String, String>,
        revision: u64,
    ) {
        if revision != self.revision {
            return;
        }
        let result = reply.and_then(|reply| {
            let Reply::Data(mut data) = reply else {
                unreachable!("search reply")
            };
            let Value::Array(hits) = super::take_field(&mut data, "items") else {
                anyhow::bail!("Missing search results.");
            };
            let selected = self.results.selection(self.selected);
            let first = self
                .viewport
                .scrolled_first()
                .and_then(|i| self.results.selection(i));
            let tasks = self.results.tasks.len();
            let count = self.results.len();
            let cursor = data["next_cursor"].take();
            let added = if let Some((mut results, _)) = self.replay.take() {
                results.append(hits);
                self.depth.pages += 1;
                if !self.depth.complete() && !cursor.is_null() {
                    self.replay = Some((results, cursor));
                    self.needs_query = true;
                    return Ok(());
                }
                let added = super::first_added(self.results.identities(), results.identities());
                self.results = results;
                added
            } else {
                self.results.append(hits);
                self.depth.pages += 1;
                (self.results.len() > count).then_some(if self.results.tasks.len() > tasks {
                    tasks
                } else {
                    count
                })
            };
            let action = self
                .query_request
                .action
                .take()
                .unwrap_or(PageAction { select_added: true });
            self.cursor = cursor;
            let position = |selection| match selection {
                Some(Selection::Task(old, _) | Selection::File(old)) => self
                    .results
                    .identities()
                    .position(|id| id == identity(&old)),
                _ => None,
            };
            self.viewport.first = position(first).unwrap_or(self.viewport.first);
            self.selected = if selected.is_some() {
                position(selected).unwrap_or(self.selected)
            } else if action.select_added {
                added.unwrap_or(self.results.len())
            } else if self.cursor.is_null() {
                count
            } else {
                self.results.len()
            };
            self.selected = self
                .selected
                .min((self.results.len() + usize::from(!self.cursor.is_null())).saturating_sub(1));
            if added.is_none() && !self.cursor.is_null() && continue_empty(&mut self.empty_pages) {
                self.load_more(action);
            } else {
                self.viewport
                    .clamp(self.results.len() + usize::from(!self.cursor.is_null()));
                self.empty_pages = 0;
            }
            self.unavailable_sources = data["unavailable_count"]
                .as_u64()
                .expect("search unavailable count");
            let errors = data["coverage"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|row| row["error"].is_object())
                .map(|row| {
                    let path = row["project"].as_str().expect("coverage project");
                    let name = super::project_label(labels, path);
                    format!(
                        "{name} could not be searched: {}",
                        search_error(
                            row["error"]["cause"]
                                .as_str()
                                .or_else(|| row["error"]["message"].as_str())
                                .expect("coverage error message"),
                            row["error"]["fix"].as_str().expect("coverage error fix"),
                        )
                    )
                })
                .collect::<Vec<_>>();
            if !errors.is_empty() {
                self.coverage_error = Some(errors.join("\n"));
            }
            Ok(())
        });
        if let Err(error) = result {
            if !self.cursor.is_null()
                && self
                    .depth
                    .restart(crate::tui::service::stale_cursor(&error))
            {
                self.replay = Some((Results::default(), Value::Null));
                self.needs_query = true;
                return;
            }
            self.interrupt_query();
            let detail = error.downcast_ref::<ServiceError>().map_or_else(
                || format!("{error:#}"),
                |error| search_error(&error.message, &error.fix),
            );
            self.query_error = Some(format!("Could not search. {detail}"));
        }
    }

    pub(super) fn file_opened(&mut self) {
        self.activation_error = None;
    }

    pub(super) fn file_error(&mut self, error: &str) {
        self.activation_error = Some(format!("Could not open the project file. {error}"));
    }

    pub fn message(&self) -> Option<(std::borrow::Cow<'_, str>, bool)> {
        if let Some(error) = self
            .settings_error
            .as_deref()
            .or(self.activation_error.as_deref())
            .or(self.query_error.as_deref())
            .or(self.tag_error.as_deref())
        {
            return Some((error.into(), true));
        }
        if self.mode == SEMANTIC_MODE {
            match &self.settings {
                Some(settings) if !settings.semantic_search => {
                    return Some((
                        settings
                            .semantic_fix
                            .as_deref()
                            .expect("semantic search fix")
                            .into(),
                        true,
                    ));
                }
                None => return Some(("Loading search settings…".into(), false)),
                Some(_) => {}
            }
        }
        if self.query_request.target.is_some() || self.needs_query {
            Some(("Searching…".into(), false))
        } else if !self.editor.value.trim().is_empty()
            && self.depth.pages > 0
            && self.results.len() == 0
            && self.cursor.is_null()
        {
            let query = self.editor.value.trim();
            let recovery = match self.visibility {
                Visibility::ClosedHidden => format!(
                    "{} to the filters and choose closed shown or archived shown, or clear",
                    HintId::Filters.chord()
                ),
                Visibility::ClosedShown => format!(
                    "{} to the filters and choose archived shown, or clear",
                    HintId::Filters.chord()
                ),
                Visibility::ArchivedShown => "Clear".into(),
            };
            let no_match = format!(
                "No matches for “{query}”. {recovery} the type, status, field and tag filters; {} resets them.",
                HintId::Reset.chord()
            );
            Some(match self.coverage_error.as_deref() {
                Some(errors) if self.project().is_some() => (errors.into(), true),
                Some(errors) => (format!("{errors}\n{no_match}").into(), true),
                None => (no_match.into(), false),
            })
        } else {
            self.coverage_error
                .as_deref()
                .map(|errors| (errors.into(), true))
        }
    }
}

fn search_error(message: &str, fix: &str) -> String {
    if fix.is_empty() {
        return message.into();
    }
    let separator = if message.ends_with(['.', '!', '?']) {
        " "
    } else {
        ". "
    };
    format!("{message}{separator}{fix}")
}

impl App {
    pub fn open_search(&mut self) {
        if let Some(search) = &mut self.search {
            search.focus = Focus::Query;
            search.inside_filter = false;
            return;
        }
        let project = self
            .inspector
            .as_ref()
            .map(|task| task.project.clone())
            .or_else(|| self.loc.project.clone());
        self.set_actions(None);
        self.set_focused_project(None, false);
        self.set_layer(Layer::Search, true);
        let mut search = Search::new(project);
        search.tag_request = Some(self.background(search.tag_query().expect("initial tag scope")));
        search.settings_request = Some(self.background(Query::Settings));
        self.search = Some(Box::new(search));
    }

    pub fn close_search(&mut self) {
        if matches!(self.pending, Some(Pending::SearchFile { .. })) {
            self.generation += 1;
            self.pending = None;
        }
        self.search = None;
        self.set_layer(Layer::Search, false);
    }

    pub(super) fn reload_search_settings(&mut self) {
        let count = self
            .trail
            .iter()
            .filter(|layer| layer.search.is_some())
            .count()
            + usize::from(self.search.is_some());
        let mut requests = (0..count)
            .map(|_| self.background(Query::Settings))
            .collect::<Vec<_>>();
        for search in self
            .trail
            .iter_mut()
            .filter_map(|layer| layer.search.as_mut())
            .chain(self.search.as_mut())
        {
            search.settings_request = requests.pop();
            if search.depth.pages == 0
                && search.query_error.is_none()
                && search.query_request.target.is_none()
            {
                search.needs_query = !search.editor.value.trim().is_empty();
            }
        }
    }

    pub fn open_search_result(&mut self) -> Result<()> {
        let search = self.search.as_mut().expect("search layer");
        if search.selected == search.results.len() {
            self.more_search_results();
            return Ok(());
        }
        match search.results.selection(search.selected) {
            Some(Selection::Task(record, tab)) => {
                if record["type"] != "decision" {
                    self.location(View::Task, self.item_project(&record), Value::Null);
                }
                self.inspect_tab(record, tab)
            }
            Some(Selection::File(hit)) => {
                if !matches!(self.pending, Some(Pending::SearchFile { .. })) {
                    self.search.as_mut().expect("search layer").file_activation =
                        Some(FileActivation {
                            project: hit["project"]
                                .as_str()
                                .expect("search result project")
                                .into(),
                            task: hit["task_id"].as_str().map(str::to_owned),
                            name: hit["artifact"].as_str().expect("file name").into(),
                        });
                    self.request_search_file();
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub(in crate::tui) fn search_message(&self) -> Option<(std::borrow::Cow<'_, str>, bool)> {
        if matches!(self.pending, Some(Pending::SearchFile { .. })) {
            return None;
        }
        self.search.as_ref()?.message()
    }

    pub(super) fn request_search_file(&mut self) {
        if self.busy() {
            return;
        }
        let Some(file) = self
            .search
            .as_mut()
            .and_then(|search| search.file_activation.take())
        else {
            return;
        };
        let mut args = into_arguments(json!({
            "project": file.project, "name": file.name, "versions": true,"limit":crate::tui::service::REVISION_LIMIT,
        }));
        if let Some(task) = file.task {
            args.insert("task".into(), task.into());
        }
        let query = Query::FileDetails(args);
        let revision = self.search.as_ref().expect("search layer").revision;
        self.request(
            Pending::SearchFile {
                project: file.project,
                revision,
            },
            query,
        );
    }

    pub(in crate::tui) fn more_search_results(&mut self) {
        let select_added = self.load_more_focused();
        self.search
            .as_mut()
            .expect("search layer")
            .load_more(PageAction { select_added });
    }

    pub fn request_search(&mut self) {
        if self.saving() {
            return;
        }
        if let Some(query) = self.search.as_mut().and_then(|search| search.tag_query()) {
            let id = self.background(query);
            self.search.as_mut().expect("search layer").tag_request = Some(id);
        }
        if let Some(query) = self.search.as_mut().and_then(|search| search.query()) {
            let id = self.background(query);
            let search = self.search.as_mut().expect("search layer");
            search.query_request.target = Some(QueryTarget {
                id,
                revision: search.revision,
            });
        }
    }

    pub(super) fn drop_queued_search(&mut self) {
        for search in self.search.iter_mut().chain(
            self.trail
                .iter_mut()
                .filter_map(|layer| layer.search.as_mut()),
        ) {
            search.file_activation = None;
            search.needs_query = false;
            if search.query_request.target.is_none() {
                search.interrupt_query();
            }
        }
    }

    pub(super) fn accept_search(&mut self, id: u64, reply: Result<Reply>) -> Option<Result<Reply>> {
        let labels = &self.labels;
        for search in self.search.iter_mut().chain(
            self.trail
                .iter_mut()
                .filter_map(|layer| layer.search.as_mut()),
        ) {
            enum Read {
                Tags,
                Settings,
                Results(QueryTarget),
            }
            let read = if search
                .tag_request
                .take_if(|request| *request == id)
                .is_some()
            {
                Read::Tags
            } else if search
                .settings_request
                .take_if(|request| *request == id)
                .is_some()
            {
                Read::Settings
            } else if let Some(request) = search
                .query_request
                .target
                .take_if(|request| request.id == id)
            {
                Read::Results(request)
            } else {
                continue;
            };
            if let Err(error) = &reply
                && super::disconnected(error.as_ref())
            {
                let more =
                    matches!(read, Read::Results(_)) && search.query_request.action.is_some();
                self.read_unreachable(more);
                return None;
            }
            match read {
                Read::Tags => search.receive_tags(reply),
                Read::Settings => search.receive_settings(reply),
                Read::Results(request) => search.receive_results(reply, labels, request.revision),
            }
            return None;
        }
        Some(reply)
    }
}
