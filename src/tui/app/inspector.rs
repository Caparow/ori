use super::{App, DetailRead, Form, Mode, Pending, Query, View, owner_id};
use crate::tui::form::{link_peer, link_text};
use crate::{operations::into_arguments, tui::service::TaskList};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

pub(in crate::tui) enum WorkSection {
    Subtasks,
    OpenDecisions,
    Links,
    Notes,
    History,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TaskTab {
    Work,
    Decisions,
    Files,
    Log,
    Flow,
    Timeline,
}

impl TaskTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Work => "Work",
            Self::Decisions => "Decisions",
            Self::Files => "Files",
            Self::Log => "Log",
            Self::Flow => "Flow",
            Self::Timeline => "Timeline",
        }
    }

    pub(in crate::tui) fn list(self) -> TaskList {
        match self {
            Self::Work => TaskList::OpenDecisions,
            Self::Decisions => TaskList::Decisions,
            Self::Files => TaskList::Files,
            Self::Log => TaskList::Log,
            Self::Flow => TaskList::FlowEvents,
            Self::Timeline => TaskList::Timeline,
        }
    }
}

#[derive(Clone)]
pub(crate) enum InspectorAction {
    Tab(TaskTab),
    Artifact(Value),
    Decision(Value),
    AppendLog,
    BrowseTimeline(bool),
    OpenPeer(Value),
    Link(Value),
    History(Value),
    Event(Value),
    OlderNotes,
    More(TaskList, Value),
}

impl InspectorAction {
    fn identity(&self) -> Value {
        match self {
            Self::Artifact(row) => json!(["file", row["task_id"], row["name"]]),
            Self::Decision(row) => json!(["decision", row["id"]]),
            Self::History(row) | Self::Event(row) => json!(["event", row["event_id"], row["id"]]),
            Self::OpenPeer(peer) => json!(["peer", peer["id"]]),
            Self::Link(row) => {
                json!(["link", row["source"], row["target"], row["relation"]])
            }
            Self::Tab(tab) => json!(["tab", format!("{tab:?}")]),
            Self::More(list, _) => json!(["more", format!("{list:?}")]),
            Self::OlderNotes => json!("older notes"),
            _ => unreachable!("action belongs to a key or tab"),
        }
    }
}

pub(in crate::tui) enum InspectorDetail {
    Text(String),
    History(Value),
}

pub(in crate::tui) struct TaskFile {
    pub row: Value,
    pub details: bool,
    pub scroll: u16,
}

pub(crate) struct Inspector {
    pub(super) id: super::InspectorId,
    pub(super) read_epoch: u64,
    pub(super) read: super::TaskRead,
    pub scroll_row: Option<(usize, isize)>,
    pub restore_scroll: bool,
    pub file: Option<TaskFile>,
    pub event_detail: Option<InspectorDetail>,
    pub detail_scroll: u16,
    pub project: String,
    pub tab: TaskTab,
    pub record: Value,
    pub flow: Value,
    pub work: Value,

    pub questions: Vec<Value>,
    pub next: Value,
    pub(super) requested_page: Option<(TaskList, bool)>,
    pub index: usize,
    pub work_selected: bool,
    pub scroll: u16,
    pub reveal: bool,
    pub loaded: bool,
    pub error: String,
    pub(super) failed_detail: Option<DetailRead>,
    pub show_older_notes: bool,
    pub timeline_details: bool,
    pub timeline_viewport: super::TimelineViewport,
    viewport: super::ListViewport,
    pub missing_selection: Option<Value>,
}

pub(crate) struct Entry {
    pub text: String,
    pub action: Option<InspectorAction>,
}

impl Entry {
    fn row(text: impl Into<String>, action: InspectorAction) -> Self {
        Self {
            text: text.into(),
            action: Some(action),
        }
    }
}

pub(in crate::tui) fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

pub(in crate::tui) fn text(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}

fn age(row: &Value, field: &str, now: jiff::Timestamp) -> String {
    crate::tui::time::relative(text(&row[field]), now)
}

impl Inspector {
    fn clear_error(&mut self) {
        self.error.clear();
        self.failed_detail = None;
    }

    pub(super) fn validate_refresh(&self, data: &Value) -> Result<()> {
        if !self.loaded {
            return Ok(());
        }
        ensure!(data["page"].is_object(), "Missing task page");
        ensure!(
            !self.flow.is_object() || data["flow"].is_object(),
            "Missing task flow"
        );
        for path in [
            "/title",
            "/status",
            "/counts/decisions",
            "/counts/artifacts",
            "/counts/logs",
            "/branch_counts/decisions",
            "/branch_counts/open_decisions",
            "/branch_counts/artifacts",
        ] {
            if self.record.pointer(path).is_some_and(|v| !v.is_null()) {
                let value = data["record"].pointer(path).context("Missing task field")?;
                ensure!(
                    if path.starts_with("/counts/") || path.starts_with("/branch_counts/") {
                        value.is_u64()
                    } else {
                        value.is_string()
                    },
                    "Invalid task field {path}"
                );
            }
        }
        if self.tab == TaskTab::Work {
            for key in ["history", "links", "children"] {
                ensure!(
                    !self.work[key].is_object() || data["work"][key].is_object(),
                    "Missing task {key}"
                );
            }
        }
        Ok(())
    }

    pub(super) fn apply_read(&mut self, mut data: Value, follow: bool) {
        let first = self.scroll_row.and_then(|(index, offset)| {
            self.actions()
                .nth(index)
                .map(|action| (action.identity(), offset))
        });
        let selected = if follow {
            None
        } else {
            self.missing_selection
                .take()
                .or_else(|| self.selected_action().map(|action| action.identity()))
        };
        self.record = data["record"].take();
        self.flow = data["flow"].take();
        self.loaded = true;
        if !self.tabs().contains(&self.tab) {
            self.tab = TaskTab::Work;
        }
        if self.tab == TaskTab::Work {
            self.viewport.refresh(
                list(&self.work["history"]["events"]),
                list(&data["work"]["history"]["events"]),
            );
            self.work = data["work"].take();
        } else if data["work"]["links"].is_object() {
            self.work["links"] = data["work"]["links"].take();
        }
        let mut page = data["page"].take();
        if self.tab != TaskTab::Work {
            self.viewport
                .refresh(&self.questions, list(&page[self.tab.list().rows()]));
        }
        self.questions = page[self.tab.list().rows()]
            .as_array_mut()
            .map(std::mem::take)
            .unwrap_or_default();
        self.next = page["next_cursor"].take();
        self.clear_error();
        if self.tab == TaskTab::Files {
            self.questions
                .sort_by_key(|row| (row["source"] != "stored", !row["url"].is_string()));
        }
        self.restore_selection(selected);
        self.scroll_row = first.and_then(|(key, offset)| {
            self.actions()
                .position(|action| action.identity() == key)
                .map(|index| (index, offset))
        });
        self.restore_scroll = self.scroll_row.is_some() && !follow;
    }

    pub(super) fn apply_page(&mut self, list: TaskList, mut page: Value) {
        let selected = self.selected_action().and_then(|action| {
            (!matches!(action, InspectorAction::More(_, _))).then(|| action.identity())
        });
        let rows = page[list.rows()].as_array_mut().expect("task page rows");
        if self.tab.list() == list {
            self.questions.append(rows);
            self.next = page["next_cursor"].take();
        } else {
            let current = &mut self.work[match list {
                TaskList::Children => "children",
                TaskList::Links => "links",
                TaskList::History => "history",
                _ => unreachable!("work list"),
            }];
            current[list.rows()]
                .as_array_mut()
                .expect("work page rows")
                .append(rows);
            current["next_cursor"] = page["next_cursor"].take();
        }
        self.clear_error();
        if self.tab == TaskTab::Files {
            self.questions
                .sort_by_key(|row| (row["source"] != "stored", !row["url"].is_string()));
        }
        self.restore_selection(selected);
        self.reveal = true;
    }

    fn restore_selection(&mut self, selected: Option<Value>) {
        let restored = selected.as_ref().and_then(|identity| {
            self.actions()
                .position(|action| action.identity() == *identity)
        });
        if restored.is_none() {
            self.missing_selection = selected;
            self.timeline_details = false;
        }
        self.index = restored
            .unwrap_or(self.index)
            .min(self.actions().count().saturating_sub(1));
    }

    pub fn tabs(&self) -> Vec<TaskTab> {
        use TaskTab::*;
        let mut tabs = vec![Work, Decisions, Files];
        if self.record["parent"].is_null() {
            tabs.push(Log);
        }
        if self.flow["state"]
            .as_str()
            .is_some_and(|state| state != "absent")
            || self.tab == Flow && !self.loaded
        {
            tabs.push(Flow);
        }
        tabs.push(Timeline);
        tabs
    }

    pub fn tab_count(&self, tab: TaskTab) -> Option<u64> {
        match tab {
            TaskTab::Decisions => self.record["branch_counts"]["decisions"].as_u64(),
            TaskTab::Files => self.record["branch_counts"]["artifacts"].as_u64(),
            TaskTab::Log => self.record["counts"]["logs"].as_u64(),
            _ => None,
        }
    }

    pub fn tab_label(&self, tab: TaskTab) -> String {
        match self.tab_count(tab) {
            Some(count) => format!("{} {count}", tab.label()),
            None => tab.label().into(),
        }
    }

    pub fn budget_root(&self) -> Option<&str> {
        let root = self.record["root"]["id"].as_str()?;
        (!self.flow["budget"].is_null() && self.record["id"] != root).then_some(root)
    }

    pub fn can_append_log(&self) -> bool {
        self.loaded
            && self.record["parent"].is_null()
            && self.record["historical"] != true
            && self.record["archived"] != true
    }

    pub fn selected_file(&self) -> Option<Value> {
        match self.selected_action() {
            Some(InspectorAction::Artifact(row)) => Some(row),
            _ => None,
        }
    }

    pub fn older_notes_entry(&self) -> Option<Entry> {
        let older = list(&self.record["notes"])
            .len()
            .checked_sub(super::RECENT_NOTES)?;
        if older == 0 {
            return None;
        }
        let label = if self.show_older_notes {
            "Hide older notes".into()
        } else {
            format!(
                "c add note · {}",
                crate::vocabulary::counted(older as u64, "older note")
            )
        };
        Some(Entry::row(label, InspectorAction::OlderNotes))
    }

    pub fn work_sections(&self, now: jiff::Timestamp) -> [(WorkSection, Vec<Entry>); 5] {
        let children = list(&self.work["children"]["items"]);
        let mut mentioned = std::collections::HashSet::new();
        let mut subtasks = children
            .iter()
            .filter(|row| row["type"] != "decision")
            .map(|row| {
                mentioned.insert(text(&row["id"]));
                Entry::row(
                    format!("{}   {}", super::task_label(row), text(&row["title"])),
                    InspectorAction::OpenPeer(row.clone()),
                )
            })
            .collect::<Vec<_>>();
        let decisions = self
            .questions
            .iter()
            .filter(|row| row["resolution"] != "answered" && !mentioned.contains(text(&row["id"])))
            .collect::<Vec<_>>();
        let mut open = decisions
            .iter()
            .take(3)
            .map(|row| {
                let who = if row["parent"] != self.record["id"] {
                    format!(
                        " for {}",
                        row["parent_title"].as_str().unwrap_or(text(&row["parent"]))
                    )
                } else {
                    String::new()
                };
                Entry::row(
                    format!(
                        "{}
{}{who}, {}",
                        text(&row["title"]),
                        super::task_label(row),
                        age(row, "created_at", now)
                    ),
                    InspectorAction::Decision((*row).clone()),
                )
            })
            .collect::<Vec<_>>();
        if decisions.len() > 3 || !self.next.is_null() {
            let remaining = decisions.len().saturating_sub(3);
            let message = if self.next.is_null() {
                format!("{remaining} more in Decisions")
            } else {
                "More in Decisions".into()
            };
            open.push(Entry::row(
                message,
                InspectorAction::Tab(TaskTab::Decisions),
            ));
        }
        let mut links = list(&self.work["links"]["items"])
            .iter()
            .map(|edge| {
                Entry::row(
                    format!(
                        "{} {}",
                        link_text(edge, &self.record["id"]),
                        text(&edge["title"])
                    )
                    .trim_end()
                    .to_owned(),
                    InspectorAction::Link(edge.clone()),
                )
            })
            .collect::<Vec<_>>();
        let mut history = list(&self.work["history"]["events"])
            .iter()
            .map(|event| Entry::row("", InspectorAction::History(event.clone())))
            .collect::<Vec<_>>();
        for (entries, list) in [
            (&mut subtasks, TaskList::Children),
            (&mut links, TaskList::Links),
            (&mut history, TaskList::History),
        ] {
            entries.extend(self.work_page_entry(list));
        }
        [
            (WorkSection::OpenDecisions, open),
            (WorkSection::Subtasks, subtasks),
            (WorkSection::Links, links),
            (
                WorkSection::Notes,
                self.older_notes_entry().into_iter().collect(),
            ),
            (WorkSection::History, history),
        ]
    }

    pub fn entries(&self, now: jiff::Timestamp) -> Vec<Entry> {
        let mut entries: Vec<Entry> = match self.tab {
            TaskTab::Work => {
                return self
                    .work_sections(now)
                    .into_iter()
                    .flat_map(|(_, rows)| rows)
                    .collect();
            }
            TaskTab::Flow => self
                .questions
                .iter()
                .rev()
                .map(|event| Entry::row("", InspectorAction::History(event.clone())))
                .collect(),
            tab => self
                .questions
                .iter()
                .map(|row| match tab {
                    TaskTab::Decisions => Entry::row(
                        format!(
                            "{}   {}   {}",
                            super::task_label(row),
                            text(&row["title"]),
                            if row["resolution"] == "answered" {
                                "Answered"
                            } else {
                                "Open"
                            }
                        ),
                        InspectorAction::Decision(row.clone()),
                    ),
                    TaskTab::Files => {
                        Entry::row(text(&row["name"]), InspectorAction::Artifact(row.clone()))
                    }
                    TaskTab::Log => Entry::row(
                        format!(
                            "{}  {}
{}",
                            age(row, "recorded_at", now),
                            super::author_label(&row["author"]),
                            text(&row["text"])
                        ),
                        InspectorAction::History(row.clone()),
                    ),
                    TaskTab::Timeline => Entry::row("", InspectorAction::Event(row.clone())),
                    _ => unreachable!(),
                })
                .collect(),
        };
        if self.tab != TaskTab::Timeline {
            entries.extend(self.page_entry());
        }
        entries
    }

    fn work_page_entry(&self, list: TaskList) -> Option<Entry> {
        let label = match list {
            TaskList::History => "Older history",
            TaskList::Links => "More links",
            TaskList::Children => "More subtasks",
            _ => unreachable!("work page"),
        };
        let cursor = self
            .work
            .pointer(list.page_path().trim_start_matches("/work"))?
            .get("next_cursor")?;
        (!cursor.is_null()).then(|| Entry::row(label, InspectorAction::More(list, cursor.clone())))
    }

    pub fn page_entry(&self) -> Option<Entry> {
        if self.tab == TaskTab::Work {
            return [TaskList::History, TaskList::Links, TaskList::Children]
                .into_iter()
                .find_map(|list| self.work_page_entry(list));
        }
        if self.next.is_null() {
            return None;
        }
        let label = match self.tab {
            TaskTab::Decisions => "More decisions",
            TaskTab::Files => "More files",
            TaskTab::Log => "Older entries",
            TaskTab::Flow => "Older events",
            TaskTab::Timeline => "Older events",
            TaskTab::Work => return None,
        };
        Some(Entry::row(
            label,
            InspectorAction::More(self.tab.list(), self.next.clone()),
        ))
    }

    pub(super) fn restart_page(&mut self, list: TaskList) {
        self.requested_page = Some((list, true));
        if list == self.tab.list() {
            self.next = Value::Null;
        } else if let Some(page) = self
            .work
            .pointer_mut(list.page_path().trim_start_matches("/work"))
        {
            page["next_cursor"] = Value::Null;
        }
    }

    pub(super) fn selected_list_row(&self) -> Option<(TaskList, &[Value], usize)> {
        let action = self.selected_action()?;
        let (list, rows, entry) = match action {
            InspectorAction::History(entry) if self.tab == TaskTab::Work => (
                TaskList::History,
                list(&self.work["history"]["events"]),
                entry,
            ),
            InspectorAction::History(entry)
            | InspectorAction::Event(entry)
            | InspectorAction::Decision(entry) => {
                (self.tab.list(), self.questions.as_slice(), entry)
            }
            _ => return None,
        };
        let index = rows.iter().position(|row| row == &entry)?;
        Some((list, rows, index))
    }

    pub fn list_marker(&mut self, first: usize) -> Option<String> {
        let first = if self.tab == TaskTab::Work {
            let offset = self
                .actions()
                .position(|action| matches!(action, InspectorAction::History(_)))?;
            first.saturating_sub(offset)
        } else {
            first
        };
        self.viewport.marker(first)
    }

    pub fn selected_action(&self) -> Option<InspectorAction> {
        if self.tab == TaskTab::Work && !self.work_selected {
            return None;
        }
        self.actions().nth(self.index)
    }

    pub fn actions(&self) -> impl Iterator<Item = InspectorAction> + use<> {
        let now = jiff::Timestamp::UNIX_EPOCH;
        let entries = self.entries(now);
        entries.into_iter().filter_map(|entry| entry.action)
    }

    pub fn navigation_index(&self, delta: isize) -> usize {
        let count = self.actions().count();
        self.index
            .saturating_add_signed(delta)
            .min(count.saturating_sub(1))
    }

    pub fn step(&mut self, delta: isize) {
        if self.tab == TaskTab::Work && !self.work_selected && self.actions().next().is_some() {
            self.work_selected = true;
            self.index = self.navigation_index(isize::MIN);
            self.reveal = true;
            return;
        }
        let next = self.navigation_index(delta);
        if next == self.index && delta != 0 {
            self.scroll = self.scroll.saturating_add_signed(delta.signum() as i16);
            self.reveal = false;
        } else {
            self.missing_selection = None;
            self.index = next;
            self.timeline_details = false;
            self.reveal = true;
        }
    }
}

impl App {
    pub(super) fn open_file(&mut self, row: Value) -> Result<()> {
        let mut args = self.file_arguments(&row)?;
        args.insert("versions".into(), true.into());
        if let Some(task) = &mut self.inspector {
            task.clear_error();
        }
        self.request(
            Pending::Detail(DetailRead::File(row)),
            Query::FileDetails(args),
        );
        Ok(())
    }

    fn file_arguments(&self, row: &Value) -> Result<serde_json::Map<String, Value>> {
        let project = self
            .inspector
            .as_ref()
            .map(|task| task.project.clone())
            .or_else(|| self.item_project(row))
            .context("Missing file project")?;
        let mut args = into_arguments(
            json!({"project":project,"name":row["name"],"revision":row["revision"]}),
        );
        if let Some(owner) = row.get("task_id").or_else(|| row.get("address")) {
            args.insert("task".into(), owner.clone());
        }
        Ok(args)
    }

    pub(in crate::tui) fn save_file(&mut self) -> Result<()> {
        let row = if let Some(task) = &self.inspector {
            task.file
                .as_ref()
                .map(|file| file.row.clone())
                .or_else(|| task.selected_file())
        } else if self.loc.view == super::View::ProjectFiles {
            Some(self.selected())
        } else {
            Some(self.loc.owner.clone())
        }
        .context("Choose a file first")?;
        ensure!(row["source"] == "stored", "Choose a stored file");
        let args = self.file_arguments(&row)?;
        let mut form = Form::local(
            crate::tui::form::FormKind::SaveCopy,
            args,
            vec![super::super::form::Field::text(
                "file",
                "Save to local path",
                "",
                true,
            )],
        );
        form.title = "Save a copy".into();
        self.set_mode(Mode::form(form));
        Ok(())
    }

    pub(in crate::tui) fn open_task_owner(&mut self) -> Result<()> {
        let target = if let Some(task) = &self.inspector {
            if let Some(file) = &task.file {
                file.row["task_id"]
                    .as_str()
                    .map(|id| (task.project.clone(), id.to_owned(), TaskTab::Work))
            } else {
                task.budget_root()
                    .map(|root| (task.project.clone(), root.to_owned(), TaskTab::Flow))
            }
        } else {
            self.loc.owner["task_id"]
                .as_str()
                .zip(self.loc.project.clone())
                .map(|(id, project)| (project, id.to_owned(), TaskTab::Work))
        };
        if let Some((project, id, tab)) = target {
            self.inspect_tab(json!({"project":project,"id":id}), tab)?;
        }
        Ok(())
    }

    pub(super) fn open_history(&mut self, entry: Value) {
        let task = self.inspector.as_mut().expect("task layer");
        task.clear_error();
        let owner = into_arguments(json!({"project":task.project,"task":owner_id(&task.record)}));
        self.request(
            Pending::Detail(DetailRead::History(entry.clone())),
            Query::History { owner, entry },
        );
    }

    pub(in crate::tui) fn task_details(&mut self) -> Result<()> {
        let task = self.inspector.as_mut().expect("task layer");
        if let Some(file) = &mut task.file {
            file.details = !file.details;
            return Ok(());
        }
        if task.event_detail.take().is_some() {
            return Ok(());
        }
        task.detail_scroll = 0;
        match task.selected_action() {
            Some(InspectorAction::Event(_)) => {
                task.timeline_viewport = Default::default();
                task.timeline_details = !task.timeline_details;
            }
            Some(InspectorAction::History(entry)) if task.tab == TaskTab::Work => {
                self.open_history(entry);
            }
            Some(InspectorAction::History(event)) => {
                task.event_detail = Some(InspectorDetail::History(event));
            }
            Some(InspectorAction::Artifact(row)) => {
                self.open_file(row)?;
                if let Some(Pending::Detail(DetailRead::File(row))) = &mut self.pending {
                    row["show_details"] = true.into();
                }
            }
            _ => {
                task.event_detail = Some(InspectorDetail::Text(format!(
                    "Technical details\nTask ID: {}\nRevision: r{}\nCreated: {}\nUpdated: {}\nGit: {}\nPR: {}\nTitle: {}\nAssignee: {}\nNext step: {}\nDescription: {}",
                    super::task_label(&task.record),
                    task.record["revision"],
                    self.time.exact_with_utc(text(&task.record["created_at"])),
                    self.time.exact_with_utc(text(&task.record["updated_at"])),
                    task.record["working_revision"].as_str().unwrap_or("—"),
                    task.record["pr_url"].as_str().unwrap_or("—"),
                    text(&task.record["title"]),
                    text(&task.record["assignee"]),
                    text(&task.record["next"]),
                    text(&task.record["desc"]),
                )));
            }
        }
        Ok(())
    }
    pub(super) fn start_inspector(&mut self, record: Value) -> Result<()> {
        self.inspect_tab(record, TaskTab::Work)
    }
    pub(super) fn inspect_tab(&mut self, record: Value, tab: TaskTab) -> Result<()> {
        ensure!(super::owner_id(&record).is_string(), "Select a task");
        let project = self
            .item_project(&record)
            .context("Missing entry project")?;
        if record["type"] == "decision" {
            self.location(View::Decision, Some(project), record);
            return Ok(());
        }
        self.cancel_prepare();
        self.cancel_task_read();
        if let Some(previous) = self.inspector.take() {
            self.inspector_trail.push(previous);
        }
        let id = super::InspectorId(self.next_inspector);
        self.next_inspector += 1;
        self.inspector = Some(Inspector {
            id,
            read_epoch: 0,
            read: super::TaskRead::Requested,
            scroll_row: None,
            restore_scroll: false,
            file: None,
            show_older_notes: false,
            timeline_details: false,
            timeline_viewport: Default::default(),
            viewport: super::ListViewport::default(),
            missing_selection: None,
            flow: Value::Null,
            work: Value::Null,

            event_detail: None,
            detail_scroll: 0,
            project,
            tab,
            record,
            questions: vec![],
            next: Value::Null,
            requested_page: None,
            index: 0,
            work_selected: true,
            scroll: 0,
            reveal: false,
            loaded: false,
            error: String::new(),
            failed_detail: None,
        });
        self.set_layer(super::Layer::Task, true);
        self.queue_inspector();
        Ok(())
    }
    fn cancel_task_read(&mut self) {
        if matches!(
            self.pending,
            Some(Pending::InspectMore(_) | Pending::Detail(_))
        ) {
            self.discard_pending();
        }
    }

    pub(super) fn reload_inspector(&mut self) {
        let i = self.inspector.as_mut().expect("open task");
        i.clear_error();
        i.read_epoch += 1;
        self.queue_inspector();
    }
    pub(super) fn inspector_written(&mut self, data: Value) {
        self.set_mode(Mode::Browse);
        self.invalidate_lists();
        let Some(i) = &mut self.inspector else { return };
        if data["status"].is_string() && data["id"] == *super::owner_id(&i.record) {
            self.tree.update(&data);
            for key in [
                "title",
                "status",
                "parent",
                "revision",
                "archived",
                "disposition",
            ] {
                i.record[key] = data[key].clone();
            }
        }
        self.reload_inspector();
    }
    pub fn close_inspector(&mut self) {
        let Some(_) = self.inspector.take() else {
            return;
        };
        if !self.pending.as_ref().is_some_and(Pending::is_tree) {
            self.discard_pending();
        }
        self.set_mode(Mode::Browse);
        if let Some(previous) = self.inspector_trail.pop() {
            self.inspector = Some(previous);
            return;
        }
        self.set_layer(super::Layer::Task, false);
        if self.loc.view == View::Task {
            self.back();
            return;
        }
        if self.tree.dirty && matches!(self.loc.view, View::Tree(_)) {
            self.refresh_tree();
        }
    }
    pub fn inspector_action(&mut self, action: InspectorAction) -> Result<()> {
        if self.saving() {
            return Ok(());
        }
        self.cancel_prepare();
        let refreshing = self.inspector.as_ref().is_some_and(|task| {
            self.pending_overview(Some(&task.project))
                || self.refresh.tasks.contains(&task.id)
                || self
                    .refresh
                    .inspector
                    .as_ref()
                    .is_some_and(|r| r.inspector == task.id)
        });
        let i = self.inspector.as_mut().context("Open a task first")?;
        let project = i.project.clone();
        let scope = json!({"project":project,"task":*super::owner_id(&i.record)});
        match action {
            InspectorAction::Artifact(row) => {
                self.open_file(row)?;
            }
            InspectorAction::Tab(tab) => {
                if i.tab != tab && i.tabs().contains(&tab) {
                    i.file = None;
                    i.event_detail = None;
                    i.tab = tab;
                    i.viewport = super::ListViewport::default();
                    i.missing_selection = None;
                    i.requested_page = None;
                    i.show_older_notes = false;
                    i.timeline_details = false;
                    i.index = 0;
                    i.work_selected = true;
                    i.scroll = 0;
                    i.scroll_row = None;
                    i.restore_scroll = false;
                    i.loaded = false;
                    i.questions.clear();
                    i.next = Value::Null;
                    self.cancel_task_read();
                    self.reload_inspector();
                }
            }
            InspectorAction::OpenPeer(peer) => {
                self.start_inspector(json!({"project":project,"id":peer["id"]}))?;
            }
            InspectorAction::AppendLog => {
                ensure!(i.can_append_log(), "Open Log on an active top-level task");
                self.set_mode(Mode::form(Form::append_log(into_arguments(scope))));
            }
            InspectorAction::History(_) => {}
            InspectorAction::Event(entry) => {
                if owner_id(&entry) != owner_id(&i.record) {
                    self.inspect_tab(entry, TaskTab::Timeline)?;
                }
            }
            InspectorAction::BrowseTimeline(logs) => {
                let task = if logs && !i.record["parent"].is_null() {
                    i.record["root"]["id"]
                        .as_str()
                        .or(i.record["root"].as_str())
                } else {
                    scope["task"].as_str()
                }
                .context("Task ID required")?;
                let mut filters = json!({"task":task});
                if logs {
                    filters["groups"] = json!(["logs"]);
                }
                self.inspector = None;
                self.set_layer(super::Layer::Task, false);
                self.location(View::Timeline, Some(project), filters);
            }
            InspectorAction::Link(edge) => {
                let peer = link_peer(&edge, &i.record["id"]).clone();
                self.start_inspector(json!({"project":project,"id":peer}))?;
            }
            InspectorAction::OlderNotes => {
                i.show_older_notes = !i.show_older_notes;
            }
            InspectorAction::More(list, cursor) => {
                if matches!(self.pending, Some(Pending::InspectMore(pending)) if pending == list) {
                    return Ok(());
                }
                if refreshing || i.requested_page.is_some() {
                    i.requested_page.get_or_insert((list, false));
                    return Ok(());
                }
                i.read_epoch += 1;
                self.request(
                    Pending::InspectMore(list),
                    Query::TaskPage {
                        project,
                        id: scope["task"].clone(),
                        list,
                        cursor,
                    },
                );
            }
            InspectorAction::Decision(q) => {
                self.location(View::Decision, Some(project), q);
            }
        }
        Ok(())
    }
}
