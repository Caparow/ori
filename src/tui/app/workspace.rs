use super::{App, Layer, Pending, View, list_identity, owner_id};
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
            Self::Active => row["state"] != "closed",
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
            "Decision",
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
    ("root", "Top-level only", &["No", "Yes"]),
];

fn filter_value(key: &str, value: &str) -> String {
    match (key, value) {
        ("type", "Subtask") => "sub_task".into(),
        ("status", "In progress") => "in-progress".into(),
        _ => value.to_ascii_lowercase().replace(' ', "_"),
    }
}

pub(in crate::tui) fn active_filters(owner: &Value) -> Vec<&str> {
    FILTER_OPTIONS
        .iter()
        .filter_map(|(key, label, values)| {
            let choice = owner[*key].as_str()?;
            (choice != values[0]).then_some(if *key == "root" { *label } else { choice })
        })
        .collect()
}

type TaskKey = (String, String);

#[derive(Default)]
pub(in crate::tui) struct WorkspacePages {
    tasks: Vec<Value>,
    collapsed: HashSet<TaskKey>,
    pub project_status: Option<Value>,
    project_request: Option<(u64, String, Option<std::time::Instant>)>,
    selection_request: Option<(u64, Value, Option<std::time::Instant>)>,
    pub selection: Value,
}

impl App {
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
        self.loc.view = View::AllFlows(FlowSegment::ALL[index]);
        self.loc.index = 0;
        self.rows.clear();
        self.workspace_overview_rows();
    }

    pub fn filters_active(&self) -> bool {
        match self.loc.view {
            View::Timeline => ["event", "task", "since", "until"]
                .iter()
                .any(|k| !self.loc.owner[*k].is_null()),
            View::Tree(_) => !self.tree.query.is_empty(),
            View::AllTasks(_) => !active_filters(&self.loc.owner).is_empty(),
            _ => false,
        }
    }

    pub fn clear_filters(&mut self) {
        if !self.filters_active() {
            return;
        }
        if matches!(self.loc.view, View::Tree(_)) {
            self.filter_tree(String::new());
        } else {
            self.apply_task_filters(Map::new());
        }
    }

    pub(super) fn task_filter_form(&self) -> Form {
        let fields = FILTER_OPTIONS
            .iter()
            .map(|(key, label, values)| {
                Field::text(
                    key,
                    label,
                    self.loc.owner[*key].as_str().unwrap_or(values[0]),
                    true,
                )
                .choice(values.iter().copied())
            })
            .collect();
        let mut form = Form::local(crate::tui::form::FormKind::TaskFilters, Map::new(), fields);
        form.title = "Filters".into();
        form.submit_label = "apply filters";
        form
    }

    pub(super) fn apply_task_filters(&mut self, filters: Map<String, Value>) {
        self.loc.owner = Value::Object(filters);
        self.loc.index = 0;
        self.load(false);
    }

    pub(super) fn query_workspace_tasks(&mut self, view: super::TaskFilter, pending: Pending) {
        let mut args = json!({"all":true,"limit":100,"view":view});
        for (key, _, values) in FILTER_OPTIONS {
            if let Some(value) = self.loc.owner[*key]
                .as_str()
                .filter(|value| *value != values[0])
            {
                args[*key] = if *key == "root" {
                    true.into()
                } else {
                    filter_value(key, value).into()
                };
            }
        }
        if args["root"].is_null()
            && ["type", "status", "flow_state"]
                .iter()
                .any(|key| !args[*key].is_null())
        {
            args["tree_context"] = true.into();
        }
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
        for group in groups.into_values() {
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
                    .filter(|row| segment.matches(row))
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
            View::Projects | View::ActiveProjects => {
                self.rows = overview
                    .projects()
                    .iter()
                    .filter(|row| {
                        self.loc.view == View::Projects
                            || row["error"].is_object()
                            || row["open_tasks"].as_u64().unwrap_or(0) > 0
                            || overview.flows.iter().any(|flow| {
                                flow["project"] == row["project"] && flow["state"] != "closed"
                            })
                    })
                    .cloned()
                    .collect();
                self.status = if self.loc.view == View::Projects {
                    format!("{} registered", self.rows.len())
                } else {
                    format!("{} with open work", self.rows.len())
                };
            }
            _ => return false,
        }
        self.loc.index = self
            .rows
            .iter()
            .position(|row| list_identity(row) == selected)
            .unwrap_or(index)
            .min(self.rows.len().saturating_sub(1));
        self.error = false;
        true
    }

    pub fn request_page_details(&mut self) {
        if self.saving() || self.overview.is_none() || self.unregistered {
            return;
        }
        let updated = self.updated;
        if self.project_tab().is_some()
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
        if self.inspector.is_some()
            || !matches!(
                self.loc.view,
                View::Tree(_) | View::AllTasks(_) | View::ProjectFiles
            )
        {
            return;
        }
        let row = self.selected();
        let Some(project) = self.item_project(&row) else {
            return;
        };
        let Some(task) = owner_id(&row).as_str() else {
            return;
        };
        let file = self.loc.view == View::ProjectFiles;
        let identity = json!([project, task, row["revision"], file]);
        if self
            .pages
            .selection_request
            .as_ref()
            .is_some_and(|(_, key, at)| *key == identity && *at == updated)
        {
            return;
        }
        let args = into_arguments(json!({"project":project,"task":task}));
        let request = self.background(Query::RowPreview {
            args,
            file,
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
                Ok(Reply::Data(data)) => self.pages.project_status = Some(data),
                Err(error) => {
                    if self.project_tab().is_some()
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
            match result {
                Ok(Reply::Data(data)) => self.pages.selection = data,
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
        self.top_layer() == Layer::Browse
            && matches!(
                self.loc.view,
                View::Tree(_) | View::AllTasks(_) | View::ProjectFiles
            )
            && self.selected_preview()["error"].is_string()
    }

    pub(super) fn retry_preview(&mut self) {
        self.pages.selection_request = None;
        self.request_page_details();
    }

    pub fn selected_preview(&self) -> &Value {
        let row = self.selected();
        let identity = json!([
            self.item_project(&row),
            owner_id(&row),
            row["revision"],
            self.loc.view == View::ProjectFiles
        ]);
        if self
            .pages
            .selection_request
            .as_ref()
            .is_some_and(|(_, key, _)| *key == identity)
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
