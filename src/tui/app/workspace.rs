use super::{
    App, Layer, Pending, ProjectSegment, REGISTER_ROW_FIELD, View, list_identity, owner_id,
};
use crate::operations::into_arguments;
use crate::tui::{Command, Navigation};
use crate::tui::{
    form::{Field, Form},
    service::{Query, Reply},
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum FlowSegment {
    Active,
    Waiting,
    Running,
    Paused,
    Closed,
    All,
}

impl FlowSegment {
    pub const ALL: [Self; 6] = [
        Self::Active,
        Self::Waiting,
        Self::Running,
        Self::Paused,
        Self::Closed,
        Self::All,
    ];

    pub fn matches(self, row: &Value) -> bool {
        match self {
            Self::Active => crate::tui::service::is_active_flow(row),
            Self::Waiting => row["state"] == "waiting",
            Self::Running => row["state"] == "running",
            Self::Paused => row["state"] == "paused",
            Self::Closed => row["state"] == "closed",
            Self::All => true,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Waiting => "Waiting",
            Self::Running => "Running",
            Self::Paused => "Paused",
            Self::Closed => "Closed",
            Self::All => "All",
        }
    }
}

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
                crate::vocabulary::filter_value(key, value).into()
            };
        }
        if !self.tags.is_empty() {
            args["tag"] = json!(self.tags);
        }
        if self.root.is_none()
            && (!self.tags.is_empty()
                || self.kind.is_some()
                || self.status.is_some()
                || self.flow_state.is_some())
        {
            args["tree_context"] = true.into();
        }
        args
    }
}

type TaskKey = (String, String);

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
    pub project_status: Option<Value>,
    project_request: Option<(u64, String, Option<std::time::Instant>)>,
    selection_request: Option<(u64, PreviewKey, Option<std::time::Instant>)>,
    pub selection: Value,
}

impl WorkspacePages {
    pub(super) fn invalidate_selection(&mut self) {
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
        let Some(data) = &self.overview else { return 0 };
        let Some(counts) = data.projects().iter().find(|row| row["project"] == project) else {
            return 0;
        };
        if counts["error"].is_object() {
            return 0;
        }
        counts["attention"]
            .as_u64()
            .expect("project attention count")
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
            status["counts"]["all_tasks"] == 0 && status["counts"]["archived_tasks"] == 0
        })
    }

    pub fn show_flow_segment(&mut self, index: usize) {
        self.pages.invalidate_selection();
        self.loc.view = View::AllFlows(FlowSegment::ALL[index]);
        self.loc.index = 0;
        self.rows.clear();
        self.workspace_overview_rows();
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
        self.loc.owner = filters.to_owner();
        self.loc.index = 0;
        self.load(false);
    }

    pub(super) fn query_workspace_tasks(&mut self, view: super::TaskFilter, pending: Pending) {
        let mut args = TaskFilters::from_owner(&self.loc.owner).arguments();
        args["all"] = true.into();
        args["limit"] = 100.into();
        args["view"] = json!(view);
        self.request(pending, Query::WorkspaceTasks(into_arguments(args)));
    }

    pub(super) fn workspace_task_rows(&mut self, items: Vec<Value>) {
        if self.pages.selection["error"].is_string() {
            self.pages.selection_request = None;
        }
        self.pages.tasks = items;
        self.render_workspace_tree();
    }

    fn render_workspace_tree(&mut self) {
        let mut groups = BTreeMap::<&str, Vec<&Value>>::new();
        for row in &self.pages.tasks {
            groups
                .entry(row["project"].as_str().expect("workspace task project"))
                .or_default()
                .push(row);
        }
        let mut rows = Vec::new();
        let mut groups = groups.into_iter().collect::<Vec<_>>();
        groups.sort_by_key(|(project, _)| {
            self.projects
                .iter()
                .position(|tab| tab == project)
                .unwrap_or(usize::MAX)
        });
        for (_, group) in groups {
            rows.extend(flatten(group, &self.pages.collapsed));
        }
        self.rows = rows;
    }

    pub fn workspace_fold(&mut self, right: bool) {
        let selected = self.selected();
        let (Some(project), Some(id)) = (selected["project"].as_str(), selected["id"].as_str())
        else {
            return;
        };
        let key = (project.to_owned(), id.to_owned());
        if selected["expanded"] == true && right {
            self.loc.index += 1;
        } else if selected["expanded"] == true || right && selected["visible_children"] == true {
            if right {
                self.pages.collapsed.remove(&key);
            } else {
                self.pages.collapsed.insert(key);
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
            View::AllFlows(segment) => {
                self.rows = overview
                    .flows
                    .iter()
                    .filter(|row| self.in_scope(row) && segment.matches(row))
                    .cloned()
                    .collect();
                self.rows.sort_by(|a, b| {
                    let order = |row: &Value| {
                        FlowSegment::ALL
                            .iter()
                            .skip(1)
                            .position(|segment| segment.matches(row))
                            .expect("flow state")
                    };
                    let since = |row: &Value| {
                        row["since"]
                            .as_str()
                            .and_then(|s| s.parse::<jiff::Timestamp>().ok())
                    };
                    order(a)
                        .cmp(&order(b))
                        .then_with(|| since(b).cmp(&since(a)))
                });
                self.status = format!("{} shown, all loaded", self.rows.len());
            }
            View::Projects(_) => {
                self.rows = overview
                    .projects()
                    .iter()
                    .filter(|row| {
                        self.loc.view == View::Projects(ProjectSegment::Registered)
                            || row["error"].is_object()
                            || row["open_tasks"].as_u64().expect("project open tasks") > 0
                            || overview.flows.iter().any(|flow| {
                                flow["project"] == row["project"]
                                    && crate::tui::service::is_active_flow(flow)
                            })
                    })
                    .cloned()
                    .collect();
                self.rows.sort_by_key(|row| {
                    self.projects
                        .iter()
                        .position(|tab| row["project"] == *tab)
                        .unwrap_or(usize::MAX)
                });
                self.status = if self.loc.view == View::Projects(ProjectSegment::Registered) {
                    format!("{} registered", self.rows.len())
                } else {
                    format!("{} with open work", self.rows.len())
                };
                if self.loc.view == View::Projects(ProjectSegment::Registered) {
                    self.rows
                        .push(json!({REGISTER_ROW_FIELD: true, "name": REGISTER_ROW_FIELD}));
                }
            }
            _ => return false,
        }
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
        self.error = false;
        true
    }

    fn preview_key(&self) -> Option<PreviewKey> {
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
        let row = self.rows.get(self.loc.index)?;
        Some(PreviewKey {
            scope: self.loc.project.clone(),
            view: self.loc.view.clone(),
            project: self.item_project(row)?,
            task: owner_id(row).as_str()?.to_owned(),
            revision: row["revision"].clone(),
            file: row["name"].clone(),
        })
    }

    pub fn request_page_details(&mut self) {
        if self.saving() || self.overview.is_none() || self.unregistered {
            return;
        }
        let updated = self.updated;
        if (self.project_tab().is_some()
            || matches!(self.loc.view, View::Workspace | View::AllFlows(_)))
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
        let Some(identity) = self.preview_key() else {
            self.pages.selection_request = None;
            self.pages.selection = Value::Null;
            return;
        };
        let row = self.selected();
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
            flow: row["state"].is_string() && row["task_id"].is_string(),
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
        if self
            .pages
            .project_request
            .as_ref()
            .is_some_and(|(request, _, _)| id == *request)
        {
            match result {
                Ok(Reply::Data(data)) => {
                    self.pages.project_status = Some(data);
                    if self.loc.view == View::Workspace && self.project_status().is_some() {
                        self.workspace();
                    }
                }
                Err(error) => {
                    if (self.project_tab().is_some() || self.loc.view == View::Workspace)
                        && self
                            .pages
                            .project_request
                            .as_ref()
                            .is_some_and(|(_, path, _)| Some(path) == self.loc.project.as_ref())
                    {
                        self.error(format!("Could not read the project. {error:#}"));
                    }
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
                    self.preview_key().as_ref() == Some(key) && *at == self.updated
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
                    let revision = if data["flow"].is_object() {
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
        let Some(identity) = self.preview_key() else {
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
