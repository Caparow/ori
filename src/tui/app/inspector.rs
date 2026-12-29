use super::{App, DetailRead, Form, Mode, PageAction, PageRequest, Pending, Query, View, owner_id};
use crate::tui::model::TaskTab;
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

#[derive(Clone)]
pub(in crate::tui) enum InspectorAction {
    Tab(TaskTab),
    Artifact(Value),
    Decision(Value),
    AppendLog,
    BrowseTimeline(bool),
    OpenPeer(Value),
    Link(Value),
    History(Value),
    Event(Value),
    Note(Value),
    More(TaskList, Value),
}

impl InspectorAction {
    fn opens(&self, record: &Value) -> bool {
        match self {
            Self::History(_) => false,
            Self::Event(entry) => owner_id(entry) != owner_id(record),
            _ => true,
        }
    }

    fn identity(&self) -> Value {
        match self {
            Self::Artifact(row) => json!(["file", row["task_id"], row["name"]]),
            Self::Decision(row) => json!(["decision", row["id"]]),
            Self::History(row) | Self::Event(row) => json!(["event", row["event_id"], row["id"]]),
            Self::OpenPeer(peer) => json!(["peer", peer["id"]]),
            Self::Link(row) => super::link_identity(row),
            Self::Tab(tab) => json!(["tab", format!("{tab:?}")]),
            Self::More(list, _) => json!(["more", format!("{list:?}")]),
            Self::Note(note) => json!(["note", note["event_id"]]),
            _ => unreachable!("action belongs to a key or tab"),
        }
    }
}

pub(in crate::tui) enum InspectorDetail {
    Text(String),
    History(Value),
}

pub(in crate::tui) struct TaskFile {
    pub position: super::RevisionPosition,
    pub row: Value,
    pub details: bool,
    pub scroll: u16,
}

#[derive(PartialEq, Eq)]
pub(super) enum TaskRead {
    Background,
    Cancelled,
    Requested,
    Restarted,
}

pub(super) type SectionPage = PageRequest<SectionTarget>;

#[derive(Clone, Copy)]
pub(super) struct SectionTarget {
    pub list: TaskList,
    pub restarted: bool,
}

pub(super) enum RecordScroll {
    Start,
    End,
    Lines(std::ops::RangeInclusive<u16>),
}

pub(in crate::tui) struct Inspector {
    pub(super) id: super::InspectorId,
    pub(super) read_epoch: u64,
    pub(super) read: TaskRead,
    pub anchor: super::ColumnAnchor,
    pub file: Option<TaskFile>,
    pub event_detail: Option<InspectorDetail>,
    pub detail_scroll: u16,
    pub project: String,
    pub tab: TaskTab,
    pub record: Value,
    pub flow: Value,
    pub work: Value,

    pub questions: Vec<Value>,
    pub(super) active_pages: usize,
    pub next: Value,
    pub(super) requested: Option<SectionPage>,
    pub index: usize,
    pub scroll: u16,
    pub(super) record_scroll: Option<RecordScroll>,
    pub reveal: bool,
    pub loaded: bool,
    pub error: String,
    pub(super) failed_detail: Option<(DetailRead, String)>,
    pub(super) failed_page: Option<SectionPage>,
    pub timeline_details: bool,
    pub timeline_viewport: super::TextViewport,
    pub viewport: super::ListViewport,
    pub missing_selection: Option<Value>,
}

pub(in crate::tui) fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

pub(in crate::tui) fn text(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}

impl Inspector {
    fn clear_page_error(&mut self) {
        self.error.clear();
        self.failed_page = None;
    }

    pub(super) fn finish_detail(&mut self) {
        self.failed_detail = None;
    }

    pub(in crate::tui) fn awaiting_retry(&self) -> bool {
        self.read == TaskRead::Cancelled
    }

    pub(in crate::tui) fn visible_error(&self, app: &App) -> Option<String> {
        if !app.shows_read_errors() {
            return None;
        }
        let detail = self
            .failed_detail
            .as_ref()
            .filter(|_| !matches!(app.pending, Some(Pending::Detail(_))))
            .map(|(_, message)| message.as_str());
        let page = (!self.error.is_empty()
            && !self
                .failed_page
                .is_some_and(|page| app.task_page_list() == Some(page.target.list)))
        .then_some(self.error.as_str());
        match (detail, page) {
            (Some(detail), Some(page)) => Some(format!("{detail} {page}")),
            (Some(message), None) | (None, Some(message)) => Some(message.into()),
            (None, None) => None,
        }
    }

    fn scroll_identity(&self) -> Option<Value> {
        if self.scroll == 0 {
            return None;
        }
        self.anchor.row.and_then(|(index, _)| {
            self.actions()
                .nth(index)
                .filter(|action| !matches!(action, InspectorAction::More(..)))
                .map(|action| action.identity())
        })
    }

    pub(super) fn apply_read(&mut self, mut data: Value, follow: bool) {
        let request = self.requested.take();
        let first = self.scroll_identity();
        let advancing = request.filter(|page| page.action.select_added).and_then(|page| {
            let list = page.target.list;
            if !matches!(self.selected_action(), Some(InspectorAction::More(target, _)) if target == list) {
                return None;
            }
            self.action_sections()
                .into_iter()
                .enumerate()
                .find_map(|(index, section)| {
                    let InspectorAction::More(target, _) = section.last()? else {
                        return None;
                    };
                    (*target == list).then(|| {
                        let ids = section.iter().map(InspectorAction::identity);
                        (self.tab, index, ids.collect::<Vec<_>>())
                    })
                })
        });
        let mut selected = if follow || advancing.is_some() {
            None
        } else {
            self.missing_selection
                .take()
                .or_else(|| self.selected_action().map(|action| action.identity()))
        };
        self.record = data["record"].take();
        self.flow = data["flow"].take();
        self.loaded = true;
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
        self.active_pages = Self::page_count(&page);
        if self.tab != TaskTab::Work {
            self.viewport
                .refresh(&self.questions, list(&page[self.tab.list().rows()]));
        }
        self.questions = page[self.tab.list().rows()]
            .as_array_mut()
            .map(std::mem::take)
            .unwrap_or_default();
        self.next = page["next_cursor"].take();
        if self.failed_page.is_none_or(|page| {
            request.is_some_and(|read| read.target.list == page.target.list)
                || self.work_page_entry(page.target.list).is_none()
        }) {
            self.clear_page_error();
        }
        if let Some((tab, index, previous)) = advancing
            && self.tab == tab
        {
            let sections = self.action_sections();
            let section = &sections[index];
            selected = super::first_added(previous, section.iter().map(InspectorAction::identity))
                .map(|i| &section[i])
                .or_else(|| {
                    section
                        .last()
                        .filter(|action| matches!(action, InspectorAction::More(_, _)))
                })
                .map(InspectorAction::identity);
        }
        self.restore_position(selected, first, follow);
        self.reveal |= request.is_some();
    }

    pub(super) fn page_count(page: &Value) -> usize {
        page["pages"].as_u64().unwrap_or(1) as usize
    }

    pub(super) fn apply_page(&mut self, mut page: Value) {
        let Some(request) = self.requested.take() else {
            return;
        };
        let first = self.scroll_identity();
        let list = request.target.list;
        let selected = self.selected_action().and_then(|action| {
            (!(request.action.select_added
                && matches!(action, InspectorAction::More(target, _) if target == list)))
            .then(|| action.identity())
        });
        let rows = page[list.rows()].as_array_mut().expect("task page rows");
        if self.tab.list() == list {
            if self.tab == TaskTab::Flow && selected.is_none() && !rows.is_empty() {
                self.index = 0;
            }
            self.questions.append(rows);
            self.active_pages += 1;
            self.next = page["next_cursor"].take();
        } else {
            let current = &mut self.work[list.work_key()];
            current["pages"] = (Self::page_count(current) + 1).into();
            current[list.rows()]
                .as_array_mut()
                .expect("work page rows")
                .append(rows);
            current["next_cursor"] = page["next_cursor"].take();
        }
        if self.failed_page.is_none_or(|page| page.target.list == list) {
            self.clear_page_error();
        }
        self.reveal = true;
        self.restore_position(selected, first, false);
    }

    fn restore_position(&mut self, selected: Option<Value>, first: Option<Value>, follow: bool) {
        self.record_scroll = None;
        let index = first
            .filter(|_| !follow)
            .and_then(|key| self.actions().position(|action| action.identity() == key));
        self.anchor.remap(index);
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

    pub(super) fn change_tab(&mut self, tab: TaskTab) {
        self.tab = tab;
        self.requested = None;
        self.clear_page_error();
        self.finish_detail();
        self.file = None;
        self.event_detail = None;
        self.viewport = super::ListViewport::default();
        self.missing_selection = None;
        self.timeline_details = false;
        self.scroll = 0;
        self.record_scroll = None;
        self.anchor = Default::default();
        self.loaded = false;
        self.questions.clear();
        self.active_pages = 0;
        self.next = Value::Null;
    }

    pub fn tabs(&self) -> Vec<TaskTab> {
        use TaskTab::*;
        let mut tabs = vec![Work, Decisions, Files];
        if Log.for_record(&self.record, &self.flow) == Log {
            tabs.push(Log);
        }
        if self.flow["state"].is_string() && Flow.for_record(&self.record, &self.flow) == Flow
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

    pub fn budget_root(&self) -> Option<&str> {
        let root = self.record["root"]["id"].as_str()?;
        (!self.flow["budget"].is_null() && self.record["id"] != root).then_some(root)
    }

    pub fn can_append_log(&self) -> bool {
        self.loaded && self.record["parent"].is_null() && self.record["archived"] != true
    }

    pub fn selected_file(&self) -> Option<Value> {
        match self.selected_action() {
            Some(InspectorAction::Artifact(row)) => Some(row),
            _ => None,
        }
    }

    pub fn open_decisions(&self) -> u64 {
        if !self.loaded {
            return 0;
        }
        self.record["branch_counts"]["open_decisions"]
            .as_u64()
            .expect("branch decision count")
    }

    pub fn work_sections(&self) -> [(WorkSection, Vec<InspectorAction>); 5] {
        let children = list(&self.work["children"]["items"]);
        let mut mentioned = std::collections::HashSet::new();
        let mut subtasks = children
            .iter()
            .filter(|row| row["type"] != "decision")
            .map(|row| {
                mentioned.insert(text(&row["id"]));
                InspectorAction::OpenPeer(row.clone())
            })
            .collect::<Vec<_>>();
        let mut open = self
            .questions
            .iter()
            .filter(|row| row["resolution"] != "answered" && !mentioned.contains(text(&row["id"])))
            .take(3)
            .cloned()
            .map(InspectorAction::Decision)
            .collect::<Vec<_>>();
        if self.open_decisions() > open.len() as u64 {
            open.push(InspectorAction::Tab(TaskTab::Decisions));
        }
        let mut notes = list(&self.work["notes"]["items"])
            .iter()
            .cloned()
            .map(InspectorAction::Note)
            .collect::<Vec<_>>();
        notes.extend(self.work_page_entry(TaskList::Notes));
        let mut links = list(&self.work["links"]["items"])
            .iter()
            .cloned()
            .map(InspectorAction::Link)
            .collect::<Vec<_>>();
        let mut history = list(&self.work["history"]["events"])
            .iter()
            .cloned()
            .map(InspectorAction::History)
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
            (WorkSection::Notes, notes),
            (WorkSection::History, history),
        ]
    }

    fn work_page_entry(&self, list: TaskList) -> Option<InspectorAction> {
        let cursor = if list == self.tab.list() {
            &self.next
        } else {
            self.work.get(list.work_key())?.get("next_cursor")?
        };
        (!cursor.is_null()).then(|| InspectorAction::More(list, cursor.clone()))
    }

    pub fn page_entry(&self) -> Option<InspectorAction> {
        if self.tab != TaskTab::Work {
            return self.work_page_entry(self.tab.list());
        }
        let actions = self.actions().collect::<Vec<_>>();
        let at = self.index.min(actions.len());
        actions[at..]
            .iter()
            .chain(&actions[..at])
            .find(|action| matches!(action, InspectorAction::More(..)))
            .cloned()
    }

    pub(super) fn restart_page(&mut self) {
        if let Some(request) = &mut self.requested {
            request.target.restarted = true;
        }
    }

    pub(super) fn selected_list_row(&self) -> Option<(TaskList, &[Value], usize)> {
        let action = self.selected_action()?;
        let (list, rows, entry) = match action {
            InspectorAction::Note(entry) => {
                (TaskList::Notes, list(&self.work["notes"]["items"]), entry)
            }
            InspectorAction::OpenPeer(entry) => (
                TaskList::Children,
                list(&self.work["children"]["items"]),
                entry,
            ),
            InspectorAction::Link(entry) => {
                (TaskList::Links, list(&self.work["links"]["items"]), entry)
            }
            InspectorAction::History(entry) if self.tab == TaskTab::Work => (
                TaskList::History,
                list(&self.work["history"]["events"]),
                entry,
            ),
            InspectorAction::History(entry)
            | InspectorAction::Artifact(entry)
            | InspectorAction::Event(entry)
            | InspectorAction::Decision(entry) => {
                (self.tab.list(), self.questions.as_slice(), entry)
            }
            _ => return None,
        };
        let index = rows.iter().position(|row| row == &entry)?;
        Some((list, rows, index))
    }

    pub fn list_first(&self, first: usize) -> Option<usize> {
        let first = if self.tab == TaskTab::Work {
            let offset = self
                .actions()
                .position(|action| matches!(action, InspectorAction::History(_)))?;
            first.saturating_sub(offset)
        } else {
            first
        };
        Some(first)
    }

    pub fn selected_action(&self) -> Option<InspectorAction> {
        self.actions().nth(self.index)
    }

    /// Whether Enter on the selected row leads anywhere: log and history rows, and events of
    /// the shown task itself, only have details.
    pub fn selected_opens(&self) -> bool {
        self.selected_action()
            .is_some_and(|action| action.opens(&self.record))
    }

    pub fn actions(&self) -> impl Iterator<Item = InspectorAction> + use<> {
        let mut actions = match self.tab {
            TaskTab::Work => self
                .work_sections()
                .into_iter()
                .flat_map(|(_, rows)| rows)
                .collect::<Vec<_>>(),
            TaskTab::Flow => self
                .questions
                .iter()
                .rev()
                .cloned()
                .map(InspectorAction::History)
                .collect(),
            tab => self
                .questions
                .iter()
                .cloned()
                .map(|row| match tab {
                    TaskTab::Decisions => InspectorAction::Decision(row),
                    TaskTab::Files => InspectorAction::Artifact(row),
                    TaskTab::Log => InspectorAction::History(row),
                    TaskTab::Timeline => InspectorAction::Event(row),
                    _ => unreachable!(),
                })
                .collect(),
        };
        if self.tab != TaskTab::Work {
            actions.extend(self.work_page_entry(self.tab.list()));
        }
        actions.into_iter()
    }

    pub(super) fn action_sections(&self) -> Vec<Vec<InspectorAction>> {
        if self.tab != TaskTab::Work {
            return vec![self.actions().collect()];
        }
        self.work_sections()
            .into_iter()
            .map(|(_, entries)| entries)
            .collect()
    }

    pub fn navigation_index(&self, delta: isize) -> usize {
        let count = self.actions().count();
        self.index
            .saturating_add_signed(delta)
            .min(count.saturating_sub(1))
    }

    pub fn select(&mut self, index: usize) {
        if index != self.index {
            self.timeline_details = false;
            self.record_scroll = None;
        }
        self.missing_selection = None;
        self.index = index;
    }

    pub fn record_top(
        &self,
        first: u16,
        last: u16,
        reveal: bool,
        anchor: &mut super::ColumnAnchor,
    ) -> u16 {
        match self.record_scroll {
            Some(RecordScroll::Lines(ref previous))
                if self.tab == TaskTab::Work && previous.contains(&self.scroll) =>
            {
                anchor.cancel_restore();
                first
                    .saturating_add(self.scroll - previous.start())
                    .min(last)
            }
            _ if !reveal => self.scroll,
            Some(RecordScroll::Start) => first,
            Some(RecordScroll::End) => last,
            _ => self.scroll.clamp(first, last),
        }
    }

    pub fn step(&mut self, delta: isize) {
        let next = self.navigation_index(delta);
        let within_record = match (&self.record_scroll, delta) {
            (Some(RecordScroll::Lines(lines)), -1) => self.scroll > *lines.start(),
            (Some(RecordScroll::Lines(lines)), 1) => self.scroll < *lines.end(),
            _ => false,
        };
        if within_record || (next == self.index && delta != 0) {
            self.scroll = self.scroll.saturating_add_signed(delta.signum() as i16);
            self.reveal = matches!(&self.record_scroll, Some(RecordScroll::Lines(lines)) if lines.contains(&self.scroll));
        } else {
            self.select(next);
            if delta != 0 {
                self.record_scroll = Some(if delta > 0 {
                    RecordScroll::Start
                } else {
                    RecordScroll::End
                });
            }
            self.reveal = true;
        }
    }
}

impl App {
    pub(in crate::tui) fn scroll_file(&mut self, delta: isize) {
        self.file_position.anchor.cancel_restore();
        self.scroll = crate::tui::picker::scroll_delta(self.scroll, delta);
    }

    pub(in crate::tui) fn move_inspector(&mut self, movement: impl FnOnce(&mut Inspector)) {
        let task = self.inspector.as_mut().expect("task layer");
        let previous = task.index;
        if let Some(file) = &mut task.file {
            file.position.anchor.cancel_restore();
        } else if task.event_detail.is_none() {
            task.anchor.cancel_restore();
        }
        movement(task);
        if previous != task.index {
            if let Some(request) = &mut task.requested {
                request.action.select_added = false;
            }
            PageAction::cancel(task.failed_page.as_mut().map(|p| &mut p.action));
        }
    }

    pub(super) fn open_file(&mut self, row: Value) -> Result<()> {
        let mut args = self.file_arguments(&row)?;
        args.insert("versions".into(), true.into());
        args.insert("limit".into(), crate::tui::service::REVISION_LIMIT.into());
        self.request(
            Pending::Detail(DetailRead::File(row)),
            Query::FileDetails(args),
        );
        Ok(())
    }

    pub(in crate::tui) fn revision_label(&self) -> &'static str {
        crate::tui::picker::ListPage::continuation_label(matches!(
            self.pending,
            Some(Pending::Versions(_))
        ))
    }
    fn revision_file(&self) -> Option<(&Value, bool)> {
        match self.top_layer() {
            super::Layer::Task => {
                let file = self.inspector.as_ref()?.file.as_ref()?;
                Some((&file.row, file.details))
            }
            super::Layer::Detail if self.loc.view == View::File => {
                Some((&self.loc.owner, self.loc.owner["show_details"] == true))
            }
            _ => None,
        }
    }

    pub(in crate::tui) fn revisions(&self) -> Option<&Value> {
        let (row, details) = self.revision_file()?;
        (details && (!list(&row["versions"]).is_empty() || !row["next_cursor"].is_null()))
            .then_some(row)
    }

    pub(super) fn revision_position(&self) -> &super::RevisionPosition {
        self.inspector
            .as_ref()
            .and_then(|t| t.file.as_ref())
            .map_or(&self.file_position, |f| &f.position)
    }

    pub(super) fn revision_position_mut(&mut self) -> &mut super::RevisionPosition {
        self.inspector
            .as_mut()
            .and_then(|t| t.file.as_mut())
            .map_or(&mut self.file_position, |f| &mut f.position)
    }

    pub(in crate::tui) fn revision_index(&self) -> Option<usize> {
        self.revision_position().selected
    }

    pub(in crate::tui) fn select_revision(&mut self, index: usize) {
        if self.revision_index() != Some(index)
            && let Some(Pending::Versions(action)) = &mut self.pending
        {
            PageAction::cancel(Some(action));
        }
        let position = self.revision_position_mut();
        position.anchor.cancel_restore();
        position.selected = Some(index);
    }

    pub(in crate::tui) fn retry_versions(&self) -> bool {
        self.revision_position().error.is_some() && self.revision_file().is_some() && !self.busy()
    }

    pub(in crate::tui) fn more_versions(&mut self) -> Result<()> {
        let Some((row, _)) = self.revision_file() else {
            return Ok(());
        };
        if self.busy() || row["next_cursor"].is_null() {
            return Ok(());
        }
        let mut args = self.file_arguments(row)?;
        if row["from_search"] == true {
            args.remove("revision");
        }
        args.insert("versions".into(), true.into());
        args.insert("limit".into(), crate::tui::service::REVISION_LIMIT.into());
        args.insert("cursor".into(), row["next_cursor"].clone());
        let pages = row["version_pages"].as_u64().unwrap_or(1) as usize;
        self.request(
            Pending::Versions(PageAction {
                select_added: self.load_more_focused(),
            }),
            Query::Continue {
                name: "artifact_show",
                args,
                pages,
            },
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

    pub(in crate::tui) fn selected_file(&self) -> Option<Value> {
        if let Some(task) = &self.inspector {
            task.file
                .as_ref()
                .map(|file| file.row.clone())
                .or_else(|| task.selected_file())
        } else if self.loc.view == super::View::ProjectFiles {
            self.selected_record().cloned()
        } else {
            (self.loc.view == View::File).then(|| self.loc.owner.clone())
        }
    }
    pub(in crate::tui) fn save_file(&mut self) -> Result<()> {
        let row = self.selected_file().context("Choose a file first")?;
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
        let target = if let Some(file) = self.selected_file() {
            file["task_id"]
                .as_str()
                .zip(
                    self.inspector
                        .as_ref()
                        .map(|task| task.project.clone())
                        .or_else(|| self.item_project(&file)),
                )
                .map(|(id, project)| (project, id.to_owned(), TaskTab::Work))
        } else if let Some(task) = &self.inspector {
            task.budget_root()
                .map(|root| (task.project.clone(), root.to_owned(), TaskTab::Flow))
        } else if matches!(self.loc.view, super::View::AllFlows(_)) {
            let row = self.selected();
            row["budget_root"]
                .as_str()
                .zip(self.item_project(&row))
                .map(|(root, project)| (project, root.to_owned(), TaskTab::Flow))
        } else {
            None
        };
        if let Some((project, id, tab)) = target {
            self.inspect_tab(json!({"project":project,"id":id}), tab)?;
        }
        Ok(())
    }

    pub(super) fn open_history(&mut self, entry: Value) {
        let timeline = self
            .inspector
            .as_ref()
            .map_or(self.loc.view == View::Timeline, |task| {
                task.tab == TaskTab::Timeline
            });
        let project = entry["project"]
            .as_str()
            .or_else(|| self.inspector.as_ref().map(|task| task.project.as_str()))
            .or(self.loc.project.as_deref())
            .expect("event project");
        let mut owner = into_arguments(json!({"project":project}));
        let id = if entry["truncated"] == true {
            &entry["task_id"]
        } else {
            owner_id(
                self.inspector
                    .as_ref()
                    .map_or(&self.loc.owner, |task| &task.record),
            )
        };
        if id.is_string() {
            owner.insert("task".into(), id.clone());
        }
        let read = if timeline {
            DetailRead::Timeline(entry.clone())
        } else {
            DetailRead::History(entry.clone())
        };
        self.request(Pending::Detail(read), Query::History { owner, entry });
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
            Some(InspectorAction::Event(entry)) if entry["truncated"] == true => {
                self.open_history(entry)
            }
            Some(InspectorAction::Event(_)) => {
                task.timeline_viewport = Default::default();
                task.timeline_details = !task.timeline_details;
            }
            Some(InspectorAction::History(entry))
                if task.tab == TaskTab::Work || entry["truncated"] == true =>
            {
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
            read: TaskRead::Requested,
            anchor: Default::default(),
            file: None,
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
            active_pages: 0,
            next: Value::Null,
            requested: None,
            index: 0,
            scroll: 0,
            record_scroll: None,
            reveal: false,
            loaded: false,
            error: String::new(),
            failed_detail: None,
            failed_page: None,
        });
        self.set_layer(super::Layer::Task, true);
        self.queue_inspector();
        Ok(())
    }
    pub(super) fn cancel_task_read(&mut self) {
        if matches!(
            self.pending,
            Some(Pending::InspectMore(_) | Pending::Detail(_) | Pending::Versions(_))
        ) {
            if matches!(self.pending, Some(Pending::InspectMore(_)))
                && let Some(task) = &mut self.inspector
            {
                task.requested = None;
            }
            self.pending = None;
            self.generation += 1;
        }
    }

    pub(super) fn reload_inspector(&mut self) {
        let i = self.inspector.as_mut().expect("open task");
        i.read_epoch += 1;
        self.queue_inspector();
    }
    pub(super) fn inspector_written(&mut self, data: Value) {
        self.set_mode(Mode::Browse);
        self.mark_trees_dirty();
        let Some(i) = &mut self.inspector else { return };
        if data["status"].is_string() && data["id"] == *super::owner_id(&i.record) {
            self.tree.update(&i.project, &data);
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
        if !self.pending.as_mut().is_some_and(|read| {
            read.is_tree()
                || matches!(read, Pending::Page(_))
                || matches!(read, Pending::Replace(_)) && !self.paging.requested.is_empty()
        }) {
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
        let queued = self.inspector.as_ref().is_some_and(|task| {
            self.pending_overview(Some(&task.project)) || self.refresh.tasks.contains(&task.id)
        });
        let reading = self.task_page_pending();
        let i = self.inspector.as_mut().context("Open a task first")?;
        if !action.opens(&i.record) {
            return Ok(());
        }
        let project = i.project.clone();
        let scope = json!({"project":project,"task":*super::owner_id(&i.record)});
        match action {
            InspectorAction::Artifact(row) => {
                self.open_file(row)?;
            }
            InspectorAction::Tab(tab) => {
                if i.tab != tab && i.tabs().contains(&tab) {
                    i.change_tab(tab);
                    i.index = 0;
                    self.cancel_task_read();
                    self.reload_inspector();
                }
            }
            InspectorAction::OpenPeer(peer) => {
                self.start_inspector(json!({"project":project,"id":peer["id"]}))?;
            }
            InspectorAction::AppendLog => {
                ensure!(i.can_append_log(), "Open Log on an active top-level task");
                self.append_log()?;
            }
            InspectorAction::History(entry) | InspectorAction::Event(entry) => {
                self.inspect_tab(entry, TaskTab::Timeline)?;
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
                self.location(View::Timeline, Some(project), filters);
            }
            InspectorAction::Link(edge) => {
                let peer = edge["peer"]["id"].clone();
                self.start_inspector(json!({"project":project,"id":peer}))?;
            }
            InspectorAction::Note(note) => {
                if note["truncated"] == true {
                    self.open_history(note);
                } else {
                    i.event_detail = Some(InspectorDetail::History(note));
                }
            }
            InspectorAction::More(list, cursor) => {
                if reading {
                    return Ok(());
                }
                let select_added = matches!(i.selected_action(), Some(InspectorAction::More(..)));
                let page = PageRequest {
                    target: SectionTarget {
                        list,
                        restarted: false,
                    },
                    action: PageAction { select_added },
                };
                i.requested = Some(page);
                if queued
                    || self
                        .refresh
                        .inspector
                        .as_ref()
                        .is_some_and(|r| r.inspector == i.id)
                {
                    return Ok(());
                }
                i.read_epoch += 1;
                let id = i.id;
                self.request(
                    Pending::InspectMore(id),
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
