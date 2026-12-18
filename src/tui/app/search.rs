use super::{App, Layer, Pending, Query, Reply, View};
use crate::operations::into_arguments;
use crate::tui::{
    form::Editor,
    service::{ServiceError, Settings},
};
use anyhow::{Context, Result};
use serde_json::{Value, json};

const MODES: [(&str, &str); 4] = [
    ("ranked", "Best match"),
    ("exact", "Exact"),
    ("regex", "Pattern"),
    ("semantic", "Similar meaning"),
];
const SEMANTIC_MODE: usize = 3;
const MAX_FIELDS: usize = 2;
const MAX_EMPTY_PAGES: usize = 15;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum Focus {
    Query,
    Scope,
    Mode,
    Closed,
}

impl Focus {
    const ORDER: [Self; 4] = [Self::Query, Self::Scope, Self::Mode, Self::Closed];

    pub fn step(self, delta: isize) -> Self {
        Self::ORDER[(self as isize + delta).rem_euclid(Self::ORDER.len() as isize) as usize]
    }
}

pub(in crate::tui) struct TaskMatch {
    pub record: Value,
    pub title: Option<Value>,
    pub fields: Vec<Value>,
}

#[derive(Clone)]
pub(in crate::tui) enum Selection {
    Task(Value),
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

pub(in crate::tui) fn file_field(hit: &Value) -> bool {
    hit["source_kind"] == "artifact"
}

impl Results {
    fn append(&mut self, hits: Vec<Value>) -> Result<()> {
        for hit in &hits {
            anyhow::ensure!(
                hit["project"].is_string()
                    && (hit["task_id"].is_string() || hit["artifact"].is_string()),
                "Invalid search hit"
            );
            if file_field(hit) {
                anyhow::ensure!(
                    hit["artifact"].is_string() && hit["location"].is_string(),
                    "Invalid file search hit"
                );
            }
        }
        for hit in hits {
            let project = hit["project"]
                .as_str()
                .context("Missing search hit project")?;
            if let Some(task) = hit["task_id"].as_str() {
                let index = self.tasks.iter().position(|row| {
                    row.record["project"] == project && row.record["task_id"] == task
                });
                let row = if let Some(index) = index {
                    &mut self.tasks[index]
                } else {
                    self.tasks.push(TaskMatch {
                        record: json!({
                            "project": project, "task_id": task, "title": hit["task_title"],
                            "status": hit["task_status"], "type": hit["task_type"],
                        }),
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
                    && !(hit["field"] == "location"
                        && hit["location"]
                            .as_str()
                            .is_some_and(|location| location.starts_with("storage/")))
                    && !row.fields.iter().any(|field| {
                        if file_field(&hit) || file_field(field) {
                            file_field(&hit)
                                && file_field(field)
                                && field["artifact"] == hit["artifact"]
                        } else {
                            field["field"] == hit["field"]
                        }
                    })
                {
                    row.fields.push(hit);
                }
            } else if hit["artifact"].is_string()
                && !self
                    .files
                    .iter()
                    .any(|file| file["project"] == project && file["artifact"] == hit["artifact"])
            {
                self.files.push(hit);
            }
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.tasks.len() + self.files.len()
    }

    fn selection(&self, index: usize) -> Option<Selection> {
        if let Some(task) = self.tasks.get(index) {
            Some(Selection::Task(task.record.clone()))
        } else {
            self.files
                .get(index - self.tasks.len())
                .cloned()
                .map(Selection::File)
        }
    }

    fn index_of(&self, selection: &Selection) -> Option<usize> {
        match selection {
            Selection::Task(record) => self.tasks.iter().position(|row| {
                row.record["project"] == record["project"]
                    && row.record["task_id"] == record["task_id"]
            }),
            Selection::File(hit) => self
                .files
                .iter()
                .position(|row| {
                    row["project"] == hit["project"] && row["artifact"] == hit["artifact"]
                })
                .map(|index| self.tasks.len() + index),
        }
    }
}

pub(super) struct FileActivation {
    project: String,
    name: String,
}

pub(in crate::tui) struct Search {
    pub editor: Editor,
    pub focus: Focus,
    project: Option<String>,
    all: bool,
    mode: usize,
    closed: bool,
    settings: Option<Settings>,
    settings_request: Option<u64>,
    settings_error: Option<String>,
    query_error: Option<String>,
    query_request: Option<(u64, u64)>,
    pub(super) file_activation: Option<FileActivation>,
    revision: u64,
    needs_query: bool,
    cursor: Value,
    empty_pages: usize,
    pub results: Results,
    pub selected: usize,
    pub first: usize,
}

impl Search {
    fn new(project: Option<String>) -> Self {
        Self {
            editor: Editor::default(),
            focus: Focus::Query,
            all: project.is_none(),
            project,
            mode: 0,
            closed: false,
            settings: None,
            settings_request: None,
            settings_error: None,
            query_error: None,
            query_request: None,
            file_activation: None,
            revision: 0,
            needs_query: false,
            cursor: Value::Null,
            empty_pages: 0,
            results: Results::default(),
            selected: 0,
            first: 0,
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
            Focus::Mode | Focus::Closed => true,
        }
    }

    pub fn mode(&self) -> &str {
        MODES[self.mode].1
    }

    pub fn closed(&self) -> &str {
        if self.closed {
            "closed shown"
        } else {
            "closed hidden"
        }
    }

    pub fn change(&mut self, delta: isize) {
        match self.focus {
            Focus::Query => unreachable!("search choice"),
            Focus::Scope if self.project.is_some() => self.all = !self.all,
            Focus::Scope => return,
            Focus::Mode => {
                self.mode = (self.mode as isize + delta).rem_euclid(MODES.len() as isize) as usize
            }
            Focus::Closed => self.closed = !self.closed,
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
        self.revision += 1;
        self.needs_query = !self.editor.value.trim().is_empty();
        self.query_error = None;
        self.cursor = Value::Null;
        self.empty_pages = 0;
        self.results = Results::default();
        self.selected = 0;
        self.first = 0;
    }

    pub fn move_by(&mut self, delta: isize) {
        let last = self.results.len().saturating_sub(1);
        let next = self.selected.saturating_add_signed(delta);
        if next > last && self.selected == last {
            self.more();
        }
        self.selected = next.min(last);
    }

    pub fn more(&mut self) {
        self.needs_query |= !self.cursor.is_null() && self.query_request.is_none();
    }

    fn query(&mut self) -> Option<Query> {
        if !self.needs_query
            || self.query_request.is_some()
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
        let mut args = json!({
            "text": self.editor.value.trim(), "mode": MODES[self.mode].0,
            "verbose": true, "active_only": !self.closed,
        });
        if let Some(project) = self.project() {
            args["project"] = project.into();
        } else {
            args["all"] = true.into();
        }
        if !self.cursor.is_null() {
            args["cursor"] = self.cursor.clone();
        }
        Some(Query::Operation {
            name: "search_query".into(),
            args: into_arguments(args),
            edit_fields: None,
        })
    }

    fn receive_settings(&mut self, reply: Result<Reply>) {
        self.settings_request = None;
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

    fn receive_results(&mut self, reply: Result<Reply>) {
        let (_, revision) = self.query_request.take().expect("pending search query");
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
            let empty = hits.is_empty();
            let selected = self.results.selection(self.selected);
            self.results.append(hits)?;
            if let Some(selected) = selected {
                self.selected = self
                    .results
                    .index_of(&selected)
                    .expect("retained search result");
            }
            self.cursor = data["next_cursor"].take();
            if empty && self.empty_pages < MAX_EMPTY_PAGES && !self.cursor.is_null() {
                self.empty_pages += 1;
                self.more();
            } else {
                self.empty_pages = 0;
            }
            let errors = data["coverage"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|row| row["error"].is_object())
                .map(|row| {
                    search_error(
                        row["error"]["message"]
                            .as_str()
                            .unwrap_or("Project unavailable."),
                        row["error"]["fix"].as_str().unwrap_or(""),
                    )
                })
                .collect::<Vec<_>>();
            if !errors.is_empty() {
                self.query_error = Some(errors.join("\n"));
            }
            Ok(())
        });
        if let Err(error) = result {
            let detail = error.downcast_ref::<ServiceError>().map_or_else(
                || format!("{error:#}"),
                |error| search_error(&error.message, &error.fix),
            );
            self.query_error = Some(format!("Could not search. {detail}"));
        }
    }

    pub(super) fn file_error(&mut self, error: &str) {
        self.query_error = Some(format!("Could not open the project file. {error}"));
    }

    pub fn message(&self) -> Option<(&str, bool)> {
        if let Some(error) = self
            .settings_error
            .as_deref()
            .or(self.query_error.as_deref())
        {
            return Some((error, true));
        }
        if self.mode == SEMANTIC_MODE {
            match &self.settings {
                Some(settings) if !settings.semantic_search => {
                    return Some((
                        settings
                            .semantic_fix
                            .as_deref()
                            .expect("semantic search fix"),
                        true,
                    ));
                }
                None => return Some(("Loading search settings…", false)),
                Some(_) => {}
            }
        }
        if self.query_request.is_some() || self.needs_query {
            Some(("Searching…", false))
        } else if !self.editor.value.trim().is_empty() && self.results.len() == 0 {
            Some(("No matches.", false))
        } else {
            None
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
        search.settings_request = Some(self.background(Query::Settings));
        self.search = Some(Box::new(search));
    }

    pub fn close_search(&mut self) {
        if matches!(self.pending, Some(Pending::SearchFile(_))) {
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
        }
    }

    pub fn open_search_result(&mut self) -> Result<()> {
        let search = self.search.as_ref().expect("search layer");
        match search.results.selection(search.selected) {
            Some(Selection::Task(record)) => {
                if record["type"] != "decision" {
                    self.location(View::Task, self.item_project(&record), Value::Null);
                }
                self.start_inspector(record)
            }
            Some(Selection::File(hit)) => {
                if !matches!(self.pending, Some(Pending::SearchFile(_))) {
                    self.search.as_mut().expect("search layer").file_activation =
                        Some(FileActivation {
                            project: hit["project"]
                                .as_str()
                                .expect("search result project")
                                .into(),
                            name: hit["artifact"].as_str().expect("project file name").into(),
                        });
                    self.request_search_file();
                }
                Ok(())
            }
            _ => Ok(()),
        }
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
        let query = Query::FileDetails(into_arguments(json!({
            "project": file.project, "name": file.name, "versions": true,
        })));
        let status = std::mem::take(&mut self.status);
        let error = self.error;
        self.request(Pending::SearchFile(file.project), query);
        self.status = status;
        self.error = error;
    }

    pub fn request_search(&mut self) {
        if self.saving() {
            return;
        }
        if let Some(query) = self.search.as_mut().and_then(|search| search.query()) {
            let id = self.background(query);
            let search = self.search.as_mut().expect("search layer");
            search.query_request = Some((id, search.revision));
        }
    }

    pub(super) fn accept_search(&mut self, id: u64, reply: Result<Reply>) -> Option<Result<Reply>> {
        for search in self.search.iter_mut().chain(
            self.trail
                .iter_mut()
                .filter_map(|layer| layer.search.as_mut()),
        ) {
            if search.settings_request == Some(id) {
                search.receive_settings(reply);
                return None;
            }
            if search
                .query_request
                .is_some_and(|(request, _)| request == id)
            {
                search.receive_results(reply);
                return None;
            }
        }
        Some(reply)
    }
}
