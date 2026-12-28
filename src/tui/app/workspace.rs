use super::{App, Layer, ProjectSegment, REGISTER_ROW_FIELD, View, list_identity, owner_id};
use crate::operations::into_arguments;
use crate::tui::command::{Command, Navigation};
use crate::tui::model::FlowSegment;
use crate::tui::{
    form::{Field, Form},
    service::{Query, Reply},
};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};

pub(in crate::tui) const TASK_SEGMENTS: [(&str, super::TaskFilter, Command); 3] = [
    (
        "Open",
        super::TaskFilter::Current,
        Command::Navigate(Navigation::Tasks(super::TaskFilter::Current)),
    ),
    (
        "All",
        super::TaskFilter::All,
        Command::Navigate(Navigation::Tasks(super::TaskFilter::All)),
    ),
    (
        "Archived",
        super::TaskFilter::Archived,
        Command::Navigate(Navigation::Tasks(super::TaskFilter::Archived)),
    ),
];

const FILTER_OPTIONS: &[(&str, &str, &[&str])] = &[
    (
        "type",
        "Type",
        &[
            "Any",
            "Task",
            "Milestone",
            "Defect",
            "Pull request",
            "Subtask",
            "Backlog item",
        ],
    ),
    (
        "status",
        "Status",
        &[
            "Any",
            "Planned",
            "In progress",
            "Blocked",
            "Paused",
            "Closed",
        ],
    ),
    (
        "flow_state",
        "Flow",
        &["Any", "Waiting", "Running", "Paused", "Closed"],
    ),
    ("root", "Level", &["Any", "Top-level only"]),
];

const TEXT_FILTER_KEY: &str = "text";

pub(in crate::tui) fn active_filters(owner: &Value) -> Vec<String> {
    TaskFilters::from_owner(owner).active()
}

/// The applied task filters of the project tree and All tasks: text, tags and the four choices,
/// each `None` while it reads `Any`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::tui) struct TaskFilters {
    text: String,
    tags: Vec<String>,
    kind: Option<String>,
    status: Option<String>,
    flow_state: Option<String>,
    root: Option<String>,
}

impl From<Value> for TaskFilters {
    fn from(owner: Value) -> Self {
        Self::from_owner(&owner)
    }
}

impl TaskFilters {
    /// Reads the filters from a location owner or a submitted form; `Null` means none.
    pub(in crate::tui) fn from_owner(owner: &Value) -> Self {
        let choice = |key: &str| {
            let (_, _, values) = FILTER_OPTIONS
                .iter()
                .find(|(option, _, _)| *option == key)
                .expect("task filter option");
            owner[key]
                .as_str()
                .filter(|value| *value != values[0])
                .map(str::to_owned)
        };
        Self {
            tags: owner["tags"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            text: owner[TEXT_FILTER_KEY].as_str().unwrap_or("").to_owned(),
            kind: choice("type"),
            status: choice("status"),
            flow_state: choice("flow_state"),
            root: choice("root"),
        }
    }

    /// The location owner the Filters form is filled from.
    pub(in crate::tui) fn to_owner(&self) -> Value {
        let mut owner = json!({ TEXT_FILTER_KEY: self.text });
        if !self.tags.is_empty() {
            owner["tags"] = json!(self.tags);
        }
        for (key, value) in self.chosen() {
            owner[key] = value.into();
        }
        owner
    }

    #[cfg(test)]
    pub(in crate::tui) fn text(&self) -> &str {
        &self.text
    }

    fn choices(&self) -> [(&'static str, &str); 4] {
        [
            ("type", &self.kind),
            ("status", &self.status),
            ("flow_state", &self.flow_state),
            ("root", &self.root),
        ]
        .map(|(key, value)| (key, value.as_deref().unwrap_or("")))
    }

    fn chosen(&self) -> impl Iterator<Item = (&'static str, &str)> {
        self.choices()
            .into_iter()
            .filter(|(_, value)| !value.is_empty())
    }

    /// The applied filters as the words shown to the owner.
    pub(in crate::tui) fn active(&self) -> Vec<String> {
        Some(self.text.as_str())
            .filter(|text| !text.is_empty())
            .into_iter()
            .map(str::to_owned)
            .chain(match self.tags.as_slice() {
                [] => None,
                [tag] => Some(format!("tag:{tag}")),
                tags => Some(format!("tags:{}", tags.join(","))),
            })
            .chain(self.chosen().map(|(_, value)| value.to_owned()))
            .collect()
    }

    pub(in crate::tui) fn is_active(&self) -> bool {
        !self.text.is_empty() || !self.tags.is_empty() || self.chosen().next().is_some()
    }

    /// The `task_list` arguments for the applied filters, shared by the project tree and All tasks.
    pub(super) fn arguments(&self) -> Value {
        let mut args = json!({"exclude_decisions":true});
        if !self.text.is_empty() {
            args[TEXT_FILTER_KEY] = self.text.as_str().into();
        }
        for (key, value) in self.chosen() {
            args[key] = if key == "root" {
                true.into()
            } else {
                crate::presentation::filter_value(key, value).into()
            };
        }
        if !self.tags.is_empty() {
            args["tag"] = json!(self.tags);
        }
        if self.root.is_none()
            && (!self.text.trim().is_empty()
                || !self.tags.is_empty()
                || self.kind.is_some()
                || self.status.is_some()
                || self.flow_state.is_some())
        {
            args["tree_context"] = true.into();
        }
        args
    }
}

pub(super) type TaskKey = (String, String);

#[derive(PartialEq, Eq)]
struct PreviewKey {
    scope: Option<String>,
    view: View,
    project: String,
    task: String,
    revision: Value,
    file: Value,
}

#[derive(Default)]
pub(in crate::tui) struct WorkspacePages {
    tasks: Vec<Value>,
    collapsed: HashSet<TaskKey>,
    filtered_collapsed: HashSet<TaskKey>,
    filters: TaskFilters,
    pub project_status: Option<Value>,
    project_failure: Option<(String, String)>,
    project_request: Option<(u64, String, Option<std::time::Instant>)>,
    selection_request: Option<(u64, PreviewKey, Option<std::time::Instant>)>,
    pub selection: Value,
}

impl WorkspacePages {
    pub(super) fn clear_selection(&mut self) {
        self.selection_request = None;
        self.selection = Value::Null;
    }
}

impl App {
    pub fn in_scope(&self, row: &Value) -> bool {
        self.loc
            .project
            .as_ref()
            .is_none_or(|project| row["project"] == *project)
    }

    pub fn project_badge(&self, project: &str) -> u64 {
        self.project_count(project, "attention")
    }

    /// The attention and open-decision counts of the current scope.
    pub fn scope_counts(&self) -> (u64, u64) {
        match (&self.loc.project, &self.overview) {
            (Some(path), _) => (self.project_badge(path), self.project_open_decisions(path)),
            (None, Some(data)) => (data.badge(), data.open_decisions()),
            (None, None) => (0, 0),
        }
    }

    pub fn project_open_decisions(&self, project: &str) -> u64 {
        self.project_count(project, "open_decisions")
    }

    fn project_summaries(&self) -> &[Value] {
        self.overview
            .as_ref()
            .map_or(&[], |overview| overview.projects())
    }

    pub fn failed_projects(&self) -> impl Iterator<Item = &str> {
        self.project_summaries()
            .iter()
            .filter(|row| row["error"].is_object())
            .map(|row| row["project"].as_str().expect("project path"))
    }

    fn summary_count(row: Option<&Value>, field: &str) -> u64 {
        row.filter(|row| !row["error"].is_object())
            .map_or(0, |row| row[field].as_u64().expect("project count"))
    }

    pub fn project_count(&self, project: &str, field: &str) -> u64 {
        let row = self
            .project_summaries()
            .iter()
            .find(|row| row["project"] == project);
        Self::summary_count(row, field)
    }

    pub fn project_counts(&self, field: &'static str) -> impl Fn(&str) -> u64 + '_ {
        let rows = self.project_summaries();
        let mut summaries = HashMap::with_capacity(rows.len());
        for row in rows {
            let path = row["project"].as_str().expect("project path");
            summaries.entry(path).or_insert(row);
        }
        move |project| Self::summary_count(summaries.get(project).copied(), field)
    }

    pub fn project_tab(&self) -> Option<usize> {
        self.loc.project.as_ref()?;
        match self.loc.view {
            View::Tree(_) => Some(0),
            View::Inbox(_) => Some(1),
            View::Timeline if self.loc.project_timeline_tab => Some(2),
            View::ProjectFiles => Some(3),
            _ => None,
        }
    }

    pub fn project_status(&self) -> Option<&Value> {
        let project = self.loc.project.as_deref()?;
        self.pages
            .project_status
            .as_ref()
            .filter(|status| status["project"] == project)
    }

    pub fn empty_project(&self) -> bool {
        self.project_status().is_some_and(|status| {
            let counts = &status["counts"];
            counts["all_tasks"] == 0 && counts["archived_tasks"] == 0 && counts["artifacts"] == 0
        })
    }

    pub fn show_flow_segment(&mut self, index: usize) {
        self.set_view(View::AllFlows(FlowSegment::ALL[index]));
        self.loc.index = 0;
        self.load(false);
    }

    pub fn filters_active(&self) -> bool {
        match self.loc.view {
            View::Timeline => ["groups", "task", "since", "until"]
                .iter()
                .any(|k| !self.loc.owner[*k].is_null()),
            View::Tree(_) | View::AllTasks(_) => {
                TaskFilters::from_owner(&self.loc.owner).is_active()
            }
            _ => false,
        }
    }

    pub fn clear_filters(&mut self) {
        if !self.filters_active() {
            return;
        }
        self.apply_task_filters(Map::new());
    }

    pub(super) fn task_filter_form(&self) -> Form {
        let text = Field::text(
            TEXT_FILTER_KEY,
            "Text",
            self.loc.owner[TEXT_FILTER_KEY].as_str().unwrap_or(""),
            false,
        );
        let tags = Field::text(
            "tags",
            "Tags",
            &TaskFilters::from_owner(&self.loc.owner).tags.join(", "),
            false,
        )
        .with_hint("optional, comma-separated (AND)");
        let fields = [text, tags]
            .into_iter()
            .chain(FILTER_OPTIONS.iter().map(|(key, label, values)| {
                Field::text(
                    key,
                    label,
                    self.loc.owner[*key].as_str().unwrap_or(values[0]),
                    true,
                )
                .choice(values.iter().copied())
            }))
            .collect();
        let mut form = Form::local(crate::tui::form::FormKind::TaskFilters, Map::new(), fields);
        form.title = "Filters".into();
        form.submit_label = "apply filters";
        form
    }

    pub(super) fn apply_task_filters(&mut self, filters: Map<String, Value>) {
        let filters = TaskFilters::from_owner(&Value::Object(filters));
        if matches!(self.loc.view, View::Tree(_)) {
            self.filter_tree(filters);
            return;
        }
        self.set_filter(filters.to_owner());
        self.load(false);
    }

    pub(super) fn workspace_task_rows(&mut self, items: Vec<Value>, append: bool) {
        let filters = TaskFilters::from_owner(&self.loc.owner);
        if filters != self.pages.filters {
            self.pages.filtered_collapsed.clear();
            self.pages.filters = filters;
        }
        if self.pages.selection["error"].is_string() {
            self.pages.selection_request = None;
        }
        if append {
            self.pages.tasks.extend(items);
        } else {
            self.pages.tasks = items;
        }
        self.render_workspace_tree();
    }

    pub fn loaded_tasks(&self, project: &str) -> usize {
        self.pages
            .tasks
            .iter()
            .filter(|row| row["project"] == project && row["context"] != true)
            .count()
    }

    fn render_workspace_tree(&mut self) {
        let mut rows = Vec::new();
        let collapsed = if self.pages.filters.is_active() {
            &self.pages.filtered_collapsed
        } else {
            &self.pages.collapsed
        };
        for group in self
            .pages
            .tasks
            .chunk_by(|a, b| a["project"] == b["project"])
        {
            rows.extend(flatten(group.iter().collect(), collapsed));
        }
        if !self.rows.is_empty() {
            self.viewport.remap(&self.rows, &rows);
        }
        self.rows = rows;
    }

    pub fn fold_loaded_tree(&mut self, right: bool) {
        let selected = self.selected();
        let (Some(project), Some(id)) = (selected["project"].as_str(), selected["id"].as_str())
        else {
            return;
        };
        let key = (project.to_owned(), id.to_owned());
        if selected["expanded"] == true && right {
            self.loc.index += 1;
        } else if selected["expanded"] == true || right && selected["visible_children"] == true {
            let project_tree = matches!(self.loc.view, View::Tree(_));
            let collapsed = if project_tree {
                &mut self.tree.collapsed
            } else if self.pages.filters.is_active() {
                &mut self.pages.filtered_collapsed
            } else {
                &mut self.pages.collapsed
            };
            if right {
                collapsed.remove(&key);
            } else {
                collapsed.insert(key);
            }
            if project_tree {
                self.render_tree(Some(&selected["id"]));
                return;
            }
            let identity = list_identity(&selected);
            self.render_workspace_tree();
            self.loc.index = self
                .rows
                .iter()
                .position(|row| list_identity(row) == identity)
                .expect("folded row remains visible");
        } else if !right
            && let Some(index) = self
                .rows
                .iter()
                .position(|row| row["project"] == project && row["id"] == selected["parent"])
        {
            self.loc.index = index;
        }
    }

    pub(super) fn workspace_overview_rows(&mut self) -> bool {
        let selected = list_identity(&self.selected());
        let index = self.loc.index;
        let Some(overview) = &self.overview else {
            return false;
        };
        match self.loc.view {
            View::Projects(_) => {
                let old = std::mem::take(&mut self.rows);
                self.rows = overview
                    .projects()
                    .iter()
                    .filter(|row| {
                        self.loc.view == View::Projects(ProjectSegment::Registered)
                            || row["error"].is_object()
                            || row["open_tasks"].as_u64().expect("project open tasks") > 0
                            || FlowSegment::Active.count(row) > 0
                    })
                    .cloned()
                    .collect();
                let mut ranks = HashMap::with_capacity(self.projects.len());
                for (index, path) in self.projects.iter().enumerate() {
                    ranks.entry(path.as_str()).or_insert(index);
                }
                self.rows.sort_by_key(|row| {
                    let path = row["project"].as_str().expect("project path");
                    ranks.get(path).copied().unwrap_or(usize::MAX)
                });
                let counts = &overview.status["counts"];
                if self.loc.view == View::Projects(ProjectSegment::Registered) {
                    self.status = format!(
                        "{} registered",
                        counts["projects"].as_u64().expect("registered projects")
                    );
                    self.rows
                        .push(json!({REGISTER_ROW_FIELD: true, "name": REGISTER_ROW_FIELD}));
                } else {
                    self.status = format!(
                        "{} with open work",
                        counts["active_projects"].as_u64().expect("active projects")
                    );
                }
                self.viewport.remap(&old, &self.rows);
            }
            _ => return false,
        }
        let selected = self.paging.missing_selection.take().unwrap_or(selected);
        self.loc.index = self
            .rows
            .iter()
            .position(|row| list_identity(row) == selected)
            .unwrap_or_else(|| {
                let action_rows =
                    usize::from(self.loc.view == View::Projects(ProjectSegment::Registered));
                index.min(self.rows.len().saturating_sub(1 + action_rows))
            })
            .min(self.rows.len().saturating_sub(1));
        true
    }

    fn preview_key(&self) -> Option<(PreviewKey, &Value)> {
        if !matches!(
            self.loc.view,
            View::Tree(_)
                | View::AllTasks(_)
                | View::ProjectFiles
                | View::Workspace
                | View::Inbox(_)
                | View::AllFlows(_)
        ) {
            return None;
        }
        let row = self.selected_record()?;
        let key = PreviewKey {
            scope: self.loc.project.clone(),
            view: self.loc.view.clone(),
            project: self.item_project(row)?,
            task: owner_id(row).as_str()?.to_owned(),
            revision: row["revision"].clone(),
            file: row["name"].clone(),
        };
        Some((key, row))
    }

    fn shows_project_details(&self) -> bool {
        self.project_tab().is_some() || matches!(self.loc.view, View::Workspace | View::AllFlows(_))
    }

    pub(super) fn project_failure(&self) -> Option<&str> {
        let (project, message) = self.pages.project_failure.as_ref()?;
        (self.shows_project_details() && self.loc.project.as_ref() == Some(project))
            .then_some(message)
    }

    pub fn request_page_details(&mut self) {
        if self.saving() || self.overview.is_none() || self.register_prompt {
            return;
        }
        let updated = self.updated;
        if self.shows_project_details()
            && let Some(project) = self.loc.project.clone()
            && self.project_error(&project).is_none()
            && self
                .pages
                .project_request
                .as_ref()
                .is_none_or(|(_, path, at)| *path != project || *at != updated)
        {
            let request = self.background(Query::ProjectPage(project.clone()));
            self.pages.project_request = Some((request, project, updated));
        }
        if self.inspector.is_some() {
            return;
        }
        let Some((identity, row)) = self.preview_key() else {
            self.pages.selection_request = None;
            self.pages.selection = Value::Null;
            return;
        };
        let file = self.loc.view == View::ProjectFiles;
        if self
            .pages
            .selection_request
            .as_ref()
            .is_some_and(|(_, key, at)| *key == identity && *at == updated)
        {
            return;
        }
        let args = into_arguments(json!({"project":identity.project,"task":identity.task}));
        let request = self.background(Query::RowPreview {
            args,
            file,
            flow: row["state"].is_string() && row["task_id"].is_string()
                || row["flow_state"].is_string(),
            blocked: row["status"] == "blocked",
            needs_input: row["needs_input"] == true,
        });
        self.pages.selection_request = Some((request, identity, updated));
        self.pages.selection = Value::Null;
    }

    pub(super) fn accept_page_details(
        &mut self,
        id: u64,
        result: anyhow::Result<Reply>,
    ) -> Option<anyhow::Result<Reply>> {
        if let Some((_, project, _)) = self
            .pages
            .project_request
            .as_ref()
            .filter(|(request, _, _)| id == *request)
        {
            match result {
                Ok(Reply::Data(data)) => {
                    if self
                        .pages
                        .project_failure
                        .as_ref()
                        .is_some_and(|(path, _)| path == project)
                    {
                        self.pages.project_failure = None;
                    }
                    self.pages.project_status = Some(data);
                    if self.loc.view == View::Workspace && self.project_status().is_some() {
                        self.workspace();
                    }
                }
                Err(error) if super::disconnected(error.as_ref()) => {
                    self.read_unreachable(false);
                }
                Err(error) => {
                    self.pages.project_failure = Some((project.clone(), format!("{error:#}")));
                }
                _ => unreachable!("project page reply"),
            }
        } else if self
            .pages
            .selection_request
            .as_ref()
            .is_some_and(|(request, _, _)| id == *request)
        {
            if !self
                .pages
                .selection_request
                .as_ref()
                .is_some_and(|(_, key, at)| {
                    self.preview_key()
                        .is_some_and(|(current, _)| current == *key)
                        && *at == self.updated
                })
            {
                self.pages.selection_request = None;
                self.pages.selection = Value::Null;
                return None;
            }
            match result {
                Ok(Reply::Data(data)) => {
                    let (_, key, _) = self
                        .pages
                        .selection_request
                        .as_ref()
                        .expect("selected preview request");
                    let row = self.selected_record().expect("current preview record");
                    let flow_row = row["state"].is_string() && row["task_id"].is_string();
                    let revision = if flow_row {
                        data["flow"]["revision"].as_u64()
                    } else {
                        data["revision"].as_u64()
                    };
                    if !key.file.is_string()
                        && let (Some(expected), Some(actual)) = (key.revision.as_u64(), revision)
                        && expected != actual
                    {
                        self.pages.selection = json!({"error":"Selected record changed. Refresh the list and retry.","changed":true});
                        self.retry();
                    } else {
                        self.pages.selection = data;
                    }
                }
                Err(error) if super::disconnected(error.as_ref()) => {
                    self.read_unreachable(false);
                }
                Err(error) => {
                    self.pages.selection =
                        json!({"error":format!("Could not read the selected row. {error:#}")});
                }
                _ => unreachable!("row preview reply"),
            }
        } else {
            return Some(result);
        }
        None
    }

    pub fn preview_failed(&self) -> bool {
        self.top_layer() == Layer::Browse && self.selected_preview()["error"].is_string()
    }

    pub(super) fn retry_preview(&mut self) {
        if self.pages.selection["changed"] == true {
            self.retry();
        }
        self.pages.selection_request = None;
        self.request_page_details();
    }

    pub fn selected_preview(&self) -> &Value {
        let Some((identity, _)) = self.preview_key() else {
            return &Value::Null;
        };
        if self
            .pages
            .selection_request
            .as_ref()
            .is_some_and(|(_, key, at)| *key == identity && *at == self.updated)
        {
            &self.pages.selection
        } else {
            &Value::Null
        }
    }
}

pub(super) fn flatten(rows: Vec<&Value>, collapsed: &HashSet<TaskKey>) -> Vec<Value> {
    let ids = rows
        .iter()
        .filter_map(|row| row["id"].as_str())
        .collect::<HashSet<_>>();
    let mut children = HashMap::<Option<&str>, Vec<&Value>>::new();
    for row in rows {
        let parent = row["parent"].as_str().filter(|parent| ids.contains(parent));
        children.entry(parent).or_default().push(row);
    }
    let mut visible = Vec::new();
    let mut pending = children
        .remove(&None)
        .unwrap_or_default()
        .into_iter()
        .rev()
        .map(|row| (row, 0))
        .collect::<Vec<_>>();
    while let Some((row, depth)) = pending.pop() {
        let Some(id) = row["id"].as_str() else {
            continue;
        };
        let branch = children.remove(&Some(id)).unwrap_or_default();
        let mut item = row.clone();
        if depth > 0 {
            item["depth"] = json!(depth);
        }
        if !branch.is_empty() {
            let project = row["project"].as_str().unwrap_or("");
            let expanded = !collapsed.contains(&(project.to_owned(), id.to_owned()));
            item["visible_children"] = true.into();
            item["has_children"] = true.into();
            item["expanded"] = expanded.into();
            if expanded {
                pending.extend(branch.into_iter().rev().map(|child| (child, depth + 1)));
            }
        } else if item["has_children"] == true {
            item["has_children"] = false.into();
        }
        visible.push(item);
    }
    visible
}

#[test]
fn task_filter_arguments_and_labels() {
    let expected = [
        (
            "type",
            &[
                ("Task", "task"),
                ("Milestone", "milestone"),
                ("Defect", "defect"),
                ("Pull request", "pull_request"),
                ("Subtask", "sub_task"),
                ("Backlog item", "backlog_item"),
            ][..],
        ),
        (
            "status",
            &[
                ("Planned", "planned"),
                ("In progress", "in-progress"),
                ("Blocked", "blocked"),
                ("Paused", "paused"),
                ("Closed", "closed"),
            ],
        ),
        (
            "flow_state",
            &[
                ("Waiting", "waiting"),
                ("Running", "running"),
                ("Paused", "paused"),
                ("Closed", "closed"),
            ],
        ),
        ("root", &[("Top-level only", "true")]),
    ];
    assert_eq!(FILTER_OPTIONS.len(), expected.len());
    for ((key, _, options), (field, arguments)) in FILTER_OPTIONS.iter().zip(expected) {
        assert_eq!(*key, field);
        assert_eq!(options.len(), arguments.len() + 1);
        assert_eq!(options[0], "Any");
        let any = json!({(field):"Any"});
        assert_eq!(
            TaskFilters::from_owner(&any).arguments(),
            json!({"exclude_decisions":true})
        );
        assert!(active_filters(&any).is_empty());
        for (&option, &(label, value)) in options[1..].iter().zip(arguments) {
            assert_eq!(option, label);
            let owner = json!({(field):option});
            let args = if field == "root" {
                json!({"exclude_decisions":true,"root":true})
            } else {
                json!({"exclude_decisions":true,"tree_context":true,(field):value})
            };
            assert_eq!(TaskFilters::from_owner(&owner).arguments(), args, "{label}");
            assert_eq!(active_filters(&owner), [label]);
        }
    }
}
