use super::*;
use crate::tui::picker::ListPage;

#[derive(Default)]
pub(super) struct Paging {
    pub(super) requested: Vec<PageRequest<ListPart>>,
    pub(super) list_failure: Option<String>,
    failures: Vec<(PageRequest<ListPart>, Option<String>)>,
    pub(super) list_unavailable: Vec<Value>,
    pub(super) loaded_pages: usize,
    pub(super) empty_pages: usize,
    pub(super) stale_page: bool,
    pub(super) missing_selection: Option<Value>,
}

#[derive(Clone, PartialEq)]
pub(super) enum ListPart {
    Rows,
    Tree(Option<Value>),
    Section(usize),
}

pub(super) struct SavedPage {
    pub(super) unavailable: Vec<Value>,
    pub(super) revisions: RevisionPosition,
    pub(super) rows: Vec<Value>,
    pub(super) next: Value,
    pub(super) next_project: Option<String>,
    pub(super) status: String,
    pub(super) scroll: u16,
    pub(super) viewport: ListViewport,
}

pub(super) struct ListPosition {
    pub(super) first: Option<(usize, Value)>,
    pub(super) saved_page: Option<SavedPage>,
    pub(super) pages: usize,
    pub(super) selection: Option<Value>,
}

#[derive(Default)]
pub(super) struct ListBuffer {
    pub(super) unavailable: Vec<Value>,
    pub(super) rows: Vec<Value>,
    pub(super) depth: crate::tui::service::ReplayDepth,
    pub(super) background: bool,
}

impl Paging {
    pub(super) fn request(&mut self, target: ListPart, action: PageAction) {
        if self.requested(&target).is_none() {
            self.requested.push(PageRequest { target, action });
        }
    }
    pub(super) fn requested(&self, part: &ListPart) -> Option<PageAction> {
        self.requested
            .iter()
            .find(|r| &r.target == part)
            .map(|r| r.action)
    }
    pub(super) fn take(&mut self, part: &ListPart) -> Option<PageAction> {
        let i = self.requested.iter().position(|r| &r.target == part)?;
        Some(self.requested.remove(i).action)
    }
    pub(super) fn clear_failures(&mut self) {
        self.failures.clear();
        self.list_failure = None;
    }
}

impl Pending {
    pub(super) fn is_read(&self) -> bool {
        matches!(
            self,
            Self::Read
                | Self::Replace(_)
                | Self::Tree(_)
                | Self::Page(_)
                | Self::TimelineFilter { .. }
                | Self::Versions(_)
                | Self::InspectMore(_)
                | Self::SearchFile { .. }
                | Self::DecisionContext
                | Self::Detail(_)
        )
    }

    pub(super) fn is_tree(&self) -> bool {
        matches!(self, Self::Tree(_) | Self::Page(ListPart::Tree(_)))
    }

    pub(super) fn reloads_tree(&self) -> bool {
        matches!(self, Self::Tree(owner) if owner.as_ref().is_none_or(Value::is_null))
    }
}

#[cfg(test)]
impl App {
    pub(in crate::tui) fn queued_more(&self) -> bool {
        !self.replacing()
            && self
                .paging
                .requested
                .iter()
                .any(|r| !self.page_in_flight(&r.target))
    }
}

impl App {
    fn list_reads(&self) -> impl Iterator<Item = &Pending> {
        self.pending.iter().chain(
            self.refresh
                .list
                .iter()
                .filter(|read| read.epoch == self.refresh.list_epoch)
                .map(|read| &read.pending),
        )
    }

    // Only the active read can own a sent page. Discarding it leaves the demand unsent.
    pub(super) fn page_in_flight(&self, target: &ListPart) -> bool {
        self.list_reads().any(|read| match (read, target) {
            (Pending::Page(part), _) => part == target,
            (Pending::Replace(buffer), ListPart::Rows) => buffer.depth.complete(),
            (Pending::Tree(owner), ListPart::Tree(part)) => {
                owner == part && self.tree.extending(owner.as_ref())
            }
            _ => false,
        })
    }

    pub(super) fn fail_unsent_pages(&mut self, keep_sections: bool) {
        for page in std::mem::take(&mut self.paging.requested) {
            if self.page_in_flight(&page.target)
                || matches!(&page.target, ListPart::Tree(Some(owner)) if self.tree.branch_served(owner))
                || keep_sections && matches!(page.target, ListPart::Section(_))
            {
                self.paging.requested.push(page);
            } else if !self
                .paging
                .failures
                .iter()
                .any(|(failed, _)| failed.target == page.target)
            {
                self.paging.failures.push((page, None));
            }
        }
    }

    pub(super) fn replacing(&self) -> bool {
        self.tree.building() || self.list_reads().any(|p| matches!(p, Pending::Replace(_)))
    }

    pub(in crate::tui) fn view_loaded(&self) -> bool {
        match self.loc.view {
            View::Projects(_) => self.overview.is_some(),
            View::Workspace => self.overview.is_some() && !self.needs_missing(),
            View::Tree(_) => self.tree.loaded(),
            View::Decision => self.loc.owner["detail_loaded"] == true,
            View::File | View::HistoryEvent | View::Task => true,
            View::AllTasks(_)
            | View::Inbox(_)
            | View::AllFlows(_)
            | View::Timeline
            | View::History
            | View::ProjectFiles => self.paging.loaded_pages > 0,
        }
    }

    pub(in crate::tui) fn view_loading(&self) -> bool {
        !self.register_prompt
            && self.connection_notice().is_none()
            && self.overview_error.is_none()
            && self.browse_error().is_none()
            && (self.pending_overview(self.loc.project.as_deref())
                || self.list_reads().any(|read| {
                    matches!(
                        read,
                        Pending::Read
                            | Pending::Replace(_)
                            | Pending::Tree(_)
                            | Pending::TimelineFilter { .. }
                    )
                }))
    }

    pub(in crate::tui) fn shows_read_errors(&self) -> bool {
        self.content_layer() != Layer::Search && !matches!(self.mode, Mode::Form(_))
    }

    pub(in crate::tui) fn view_error(&self) -> Option<String> {
        if let Mode::Form(form) = &self.mode
            && !form.error.is_empty()
        {
            return Some(form.error.clone());
        }
        self.browse_error()
    }

    pub(in crate::tui) fn browse_error(&self) -> Option<String> {
        self.read_errors(None)
    }

    pub(in crate::tui) fn read_errors(&self, overview: Option<&str>) -> Option<String> {
        let mut messages = Vec::new();
        let visible =
            |message: &&str| overview.is_none_or(|notice| notice != Self::overview_notice(message));
        let reading_list = self.list_reads().any(|pending| match pending {
            Pending::Read
            | Pending::TimelineFilter {
                from_form: false, ..
            } => true,
            Pending::Replace(buffer) => !buffer.background,
            Pending::Tree(_) => !self.tree.background_build(),
            _ => false,
        });
        for message in self
            .paging
            .list_failure
            .as_deref()
            .filter(|_| !reading_list)
            .into_iter()
            .chain(
                self.paging
                    .failures
                    .iter()
                    .filter(|(page, _)| !self.page_loading(&page.target))
                    .filter_map(|(_, text)| text.as_deref()),
            )
            .filter(visible)
        {
            if !messages.contains(&message) {
                messages.push(message);
            }
        }
        let detail = self
            .project_failure()
            .filter(visible)
            .filter(|message| !messages.contains(message))
            .map(|message| format!("Could not read the project. {message}"));
        for message in self
            .revision_position()
            .error
            .as_deref()
            .filter(|_| !matches!(self.pending, Some(Pending::Versions(_))))
            .into_iter()
            .chain(self.decision_context_error())
            .chain(detail.as_deref())
            .chain(
                self.action_error
                    .as_ref()
                    .map(|failure| failure.message.as_str()),
            )
        {
            if !messages.contains(&message) {
                messages.push(message);
            }
        }
        if let Some(notice) = overview {
            messages.insert(0, notice);
        }
        (!messages.is_empty()).then(|| messages.join("\n"))
    }

    pub(super) fn page_loading(&self, part: &ListPart) -> bool {
        self.paging.requested(part).is_some()
    }

    pub(super) fn page_failed(&mut self, part: ListPart, action: PageAction, message: String) {
        self.paging.failures.retain(|(page, _)| page.target != part);
        self.paging.failures.push((
            PageRequest {
                target: part,
                action,
            },
            Some(message),
        ));
    }

    pub(super) fn clear_page_failure(&mut self, part: &ListPart) {
        self.paging
            .failures
            .retain(|(page, _)| &page.target != part);
    }

    pub(super) fn refresh_page_failures(&mut self) {
        if self.paging.failures.is_empty() {
            return;
        }
        self.paging.failures.retain(|(page, _)| match &page.target {
            ListPart::Tree(owner) => self.tree.has_continuation(owner.as_ref()),
            ListPart::Rows => !self.next.is_null(),
            ListPart::Section(index) => self.rows.iter().any(|row| row["needs_more"] == *index),
        });
    }

    pub(super) fn retry_pages(&mut self) {
        self.refresh.queued.retry = Some(self.loc.list_scope());
        for i in 0..self.paging.failures.len() {
            let (page, _) = &self.paging.failures[i];
            self.paging.request(page.target.clone(), page.action);
        }
    }

    pub(in crate::tui) fn task_page_list(&self) -> Option<TaskList> {
        Some(self.inspector.as_ref()?.requested?.target.list)
    }

    pub(in crate::tui) fn task_page_pending(&self) -> bool {
        self.task_page_list().is_some()
    }

    #[cfg(test)]
    pub(in crate::tui) fn task_page_action(&self) -> Option<PageAction> {
        let task = self.inspector.as_ref()?;
        let request = task.requested?;
        self.refresh
            .inspector_page_in_flight(task, self.pending.as_ref())
            .then_some(request.action)
    }

    fn list_loading(&self) -> bool {
        if self.loc.view == View::Workspace
            && let Some(index) = self.needs_target()
        {
            return self.loading_section(index);
        }
        self.busy()
            || self.page_loading(&ListPart::Rows)
            || matches!(self.loc.view, View::Tree(_)) && self.tree_page_pending()
    }

    pub fn list_page(&self) -> Option<ListPage> {
        match self.top_layer() {
            Layer::Commands => {
                let menu = self.commands.as_ref()?;
                return Some(menu.picker.page(menu.selected, menu.labels().len()));
            }
            Layer::Actions => {
                let links = self.link_choices()?;
                return Some(links.picker.page(links.selected, links.links.len()));
            }
            Layer::Form => {
                if let Mode::Form(form) = &self.mode
                    && form.choosing_parent()
                {
                    let task = form.task.as_ref()?;
                    return Some(
                        task.picker
                            .page(task.parent_index, form.parent_matches().count()),
                    );
                }
            }
            _ => {}
        }
        if let Some(row) = self.revisions() {
            return Some(ListPage::new(
                self.revision_index().unwrap_or(0),
                task_rows(&row["versions"]).len(),
                !row["next_cursor"].is_null(),
                self.busy(),
            ));
        }
        if self.top_layer() == Layer::Task {
            let task = self.inspector.as_ref()?;
            if task.event_detail.is_some() || task.file.is_some() {
                return None;
            }
            return Some(ListPage::for_sections(
                task.action_sections(),
                task.index,
                |action| matches!(action, InspectorAction::More(..)),
                task.page_entry().is_some(),
                self.task_page_pending(),
            ));
        }
        if self.top_layer() == Layer::Search {
            return self.search.as_deref().map(search::Search::page);
        }
        if !matches!(self.top_layer(), Layer::Browse | Layer::Detail) {
            return None;
        }
        self.browse_page()
    }

    pub(in crate::tui) fn browse_page(&self) -> Option<ListPage> {
        let leading = usize::from(self.unavailable_line_applies());
        let warning = self.unavailable_line_selected();
        match self.loc.view {
            View::Inbox(_)
            | View::ProjectFiles
            | View::History
            | View::Timeline
            | View::AllFlows(_)
            | View::Projects(_) => Some(ListPage::new(
                if warning { 0 } else { self.loc.index + leading },
                self.rows.len() + leading,
                !self.next.is_null(),
                self.list_loading(),
            )),
            View::Workspace | View::Tree(_) | View::AllTasks(_) => {
                let mut loaded = leading;
                let mut position = 0;
                let mut more = matches!(self.loc.view, View::AllTasks(_)) && !self.next.is_null();
                for (i, row) in self.rows.iter().enumerate() {
                    if page_row(row) {
                        more = true;
                    } else {
                        loaded += 1;
                    }
                    if i <= self.loc.index {
                        position = loaded;
                    }
                }
                Some(ListPage::new(
                    if warning {
                        0
                    } else {
                        position.saturating_sub(1)
                    },
                    loaded,
                    more,
                    self.list_loading(),
                ))
            }
            _ => None,
        }
    }

    pub fn loading_section(&self, index: usize) -> bool {
        self.page_loading(&ListPart::Section(index))
    }
    /// Needs you holds no queues for this scope until an overview read for it arrives.
    pub fn needs_missing(&self) -> bool {
        self.overview.as_ref().is_some_and(|overview| {
            overview
                .needs
                .as_ref()
                .is_none_or(|needs| needs.project != self.loc.project)
        })
    }
    pub fn has_load_more_row(&self) -> bool {
        !matches!(self.loc.view, View::Tree(_) | View::Workspace)
            && self.browse_page().is_some_and(|page| page.more())
    }

    pub fn trailing_more(&self) -> bool {
        self.loc.index + 1 == self.rows.len() && self.has_load_more_row()
    }

    pub fn load_more_selected(&self) -> bool {
        (self.rows.get(self.loc.index).is_some_and(page_row)
            || self.loc.index == self.rows.len() && self.has_load_more_row())
            && !self.unavailable_line_selected()
    }

    /// Whether Enter has a row or line of a browse list to act on.
    pub fn enter_opens_row(&self) -> bool {
        !self.rows.is_empty() || self.unavailable_line_selected() || self.load_more_selected()
    }

    /// Whether Enter acts on a `Load more` row.
    pub fn load_more_focused(&self) -> bool {
        if let Some(row) = self.revisions() {
            return self.revision_index() == Some(task_rows(&row["versions"]).len());
        }
        match self.top_layer() {
            Layer::Actions => self
                .link_choices()
                .is_some_and(|links| links.selected == links.links.len()),
            Layer::Search => self
                .search
                .as_ref()
                .is_some_and(|search| search.selected == search.results.len()),
            Layer::Browse | Layer::Detail => self.load_more_selected(),
            Layer::Task => self.inspector.as_ref().is_some_and(|task| {
                matches!(task.selected_action(), Some(InspectorAction::More(..)))
            }),
            _ => false,
        }
    }

    #[cfg(test)]
    pub(in crate::tui) fn pending_page_action(&self) -> Option<&PageAction> {
        self.paging
            .requested
            .iter()
            .find(|r| {
                self.page_in_flight(&r.target)
                    || self.replacing()
                    || self.refresh.interrupted_list.is_some()
            })
            .map(|r| &r.action)
    }
    pub(super) fn cancel_page_action(&mut self) {
        for (page, _) in &mut self.paging.failures {
            PageAction::cancel(Some(&mut page.action));
        }
        for r in &mut self.paging.requested {
            r.action.select_added = false;
        }
    }

    pub fn load(&mut self, more: bool) {
        if more {
            self.load_more(PageAction {
                select_added: self.load_more_focused(),
            });
            return;
        }
        self.begin_list();
        self.read_page(Pending::Read, Value::Null);
    }

    pub(super) fn begin_list(&mut self) {
        self.paging.empty_pages = 0;
        let scope = self.loc.list_scope();
        self.paging.loaded_pages = 0;
        self.discard_pending();
        self.supersede_list_read();
        self.take_list_needed(&scope);
        self.paging.take(&ListPart::Rows);
        self.clear_page();
    }

    pub(super) fn load_more(&mut self, action: PageAction) {
        if self.list_loading() {
            return;
        }
        let refreshing = self.replacing();
        if matches!(self.loc.view, View::Tree(_)) {
            return self.next_tree_page(action);
        }
        if self.loc.view == View::Workspace {
            let Some(index) = self.needs_target() else {
                return;
            };
            if self.needs_missing() && !self.pending_overview(None) {
                self.retry();
            }
            self.paging.request(ListPart::Section(index), action);
            self.refresh_if_changed();
            return;
        } else if self.next.is_null() && !self.paging.stale_page {
            if self.browse_error().is_none() && !refreshing && !self.list_refresh_pending() {
                self.status = "End of results".into();
            }
            return;
        }
        self.paging.request(ListPart::Rows, action);
        self.paging.empty_pages = 0;
        if !refreshing && !self.list_refresh_pending() && self.refresh.interrupted_list.is_none() {
            if self.paging.stale_page {
                self.restart_more();
            } else {
                if self.loc.view == View::Timeline {
                    self.timeline_restarted = false;
                }
                self.read_page(Pending::Page(ListPart::Rows), self.next.clone());
            }
        }
    }

    pub(super) fn request_section(&mut self, index: usize) -> bool {
        let section = NEEDS_SECTIONS[index];
        let cursor =
            self.overview.as_ref().expect("overview").status["needs_next"][section.key].clone();
        if cursor.is_null() {
            return false;
        }
        let mut request = self.needs_request();
        request.pages[index] += 1;
        self.request(
            Pending::Page(ListPart::Section(index)),
            Query::Needs {
                section: section.query,
                cursor,
                request,
            },
        );
        true
    }

    fn uses_project_order(&self) -> bool {
        self.loc.project.is_none() && matches!(self.loc.view, View::AllTasks(_) | View::Inbox(_))
    }

    pub(super) fn replaying_project_order(&self) -> bool {
        self.uses_project_order() && self.paging.stale_page && self.page_loading(&ListPart::Rows)
    }

    pub(super) fn refresh_stale_order(&mut self) -> bool {
        if !self.uses_project_order() {
            return false;
        }
        self.paging.stale_page = true;
        if !self.pending_overview(None) {
            self.retry();
        }
        true
    }

    pub(super) fn restart_more(&mut self) {
        if self.refresh_stale_order() {
            return;
        }
        self.paging.stale_page = true;
        self.timeline_restarted = self.loc.view == View::Timeline;
        self.read_page(
            Pending::Replace(Box::new(ListBuffer {
                depth: crate::tui::service::ReplayDepth {
                    wanted: self.paging.loaded_pages,
                    restarted: true,
                    pages: 0,
                },
                ..ListBuffer::default()
            })),
            Value::Null,
        );
    }
    fn clear_page(&mut self) {
        self.rows.clear();
        self.paging.list_unavailable.clear();
        self.paging.missing_selection = None;
        self.viewport = ListViewport::default();
        self.next = Value::Null;
        self.next_project = None;
        self.paging.stale_page = false;
        self.scroll = 0;
    }

    pub(super) fn read_page(&mut self, pending: Pending, cursor: Value) {
        if self.overview.is_none() {
            if self.refresh.fetching.is_none() {
                self.retry();
            }
            return;
        }
        let mut args = json!({"limit":crate::tui::service::LIST_LIMIT});
        if let Some(project) = &self.loc.project {
            args["project"] = json!(project);
        }
        let name = match self.loc.view {
            View::AllFlows(segment) => {
                if self.loc.project.is_none() {
                    args["all"] = true.into();
                }
                if segment != FlowSegment::All {
                    args["state"] = segment.label().to_ascii_lowercase().into();
                }
                "flow_list"
            }
            View::Projects(_) => {
                self.workspace_overview_rows();
                self.next = Value::Null;
                return;
            }
            View::Workspace => return self.workspace(),
            View::AllTasks(filter) => {
                args = super::workspace::TaskFilters::from_owner(&self.loc.owner).arguments();
                args["limit"] = crate::tui::service::LIST_LIMIT.into();
                args["view"] = json!(filter);
                "task_list"
            }
            View::Tree(filter) => return self.load_tree(filter),
            View::File | View::Task | View::HistoryEvent => return,
            View::Decision => {
                self.request_decision(Pending::Read);
                return;
            }
            View::Inbox(status) => {
                args["state"] = match status {
                    DecisionFilter::Open => "open",
                    DecisionFilter::Answered => "answered",
                    DecisionFilter::All => "any",
                }
                .into();
                "task_decisions"
            }
            View::Timeline => {
                args = Self::timeline_arguments(self.loc.project.as_deref(), &self.loc.owner);
                "timeline"
            }
            View::History => {
                args["task"] = owner_id(&self.loc.owner).clone();
                "task_history"
            }
            View::ProjectFiles => "artifact_list",
        };
        if self.uses_project_order() {
            let registry = self
                .overview
                .as_ref()
                .expect("workspace")
                .projects()
                .iter()
                .map(|p| p["project"].as_str().expect("project path"))
                .collect::<HashSet<_>>();
            args["all"] = true.into();
            args["project_order"] = self
                .projects
                .iter()
                .map(String::as_str)
                .filter(|path| registry.contains(path))
                .collect();
        }
        if !cursor.is_null() {
            args["cursor"] = cursor;
        }
        self.call(pending, name, args);
    }
    pub fn list_complete(&self) -> bool {
        self.paging.loaded_pages > 0
            && self.next.is_null()
            && !self.busy()
            && self.browse_error().is_none()
    }

    fn list_coverage(&self, data: &mut Value) -> Vec<Value> {
        match self.loc.view {
            View::AllTasks(_) | View::Inbox(_) | View::Timeline | View::AllFlows(_) => {
                crate::tui::service::take_unavailable(data)
            }
            _ => Vec::new(),
        }
    }

    fn append_project_coverage(&mut self, data: &Value, unavailable: usize) {
        if unavailable > 0 {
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
                .push_str(&format!("   {}", unavailable_sources(n)));
        }
    }

    pub(super) fn prepare_page(
        &mut self,
        pending: Pending,
        mut reply: Reply,
    ) -> Option<(Pending, Reply)> {
        let mut pending = match pending {
            Pending::TimelineFilter { scope, from_form } if matches!(reply, Reply::Data(_)) => {
                if from_form {
                    self.set_mode(Mode::Browse);
                }
                self.loc.project = scope.project;
                self.set_filter(scope.owner);
                self.timeline_details = None;
                self.timeline_restarted = false;
                self.paging.loaded_pages = 0;
                self.clear_page();
                Pending::Read
            }
            pending => pending,
        };
        if let (Pending::Replace(buffer), Reply::Data(data)) = (&mut pending, &mut reply) {
            buffer.rows.extend(take_rows(data));
            buffer.unavailable.extend(self.list_coverage(data));
            buffer.depth.pages += 1;
            let more = self.paging.requested(&ListPart::Rows).is_some();
            let complete = buffer.depth.pages >= buffer.depth.wanted + usize::from(more);
            let seek = complete
                && matches!(
                    self.loc.view,
                    View::Timeline | View::History | View::Inbox(_)
                )
                && (more || !self.follows_top(None))
                && seek_selection(
                    &self.rows,
                    &buffer.rows,
                    self.loc.index,
                    buffer.depth.pages.saturating_sub(self.paging.loaded_pages),
                );
            if (!complete || seek) && !data["next_cursor"].is_null() {
                self.read_page(pending, take_field(data, "next_cursor"));
                return None;
            }
        }
        Some((pending, reply))
    }

    pub(super) fn accept_page(&mut self, pending: Pending, reply: Reply) {
        let direct = matches!(pending, Pending::Page(_));
        if (direct || matches!(pending, Pending::Replace(_)) && self.page_loading(&ListPart::Rows))
            && !self.unavailable_line_applies()
        {
            self.loc.past_unavailable_line = true;
        }
        match (pending, reply) {
            (
                Pending::Page(ListPart::Section(index)),
                reply @ (Reply::Overview(_) | Reply::Data(_)),
            ) => {
                let Some(action) = self.paging.take(&ListPart::Section(index)) else {
                    return;
                };
                self.clear_page_failure(&ListPart::Section(index));
                let previous = (action.select_added && self.selected()["needs_more"] == index)
                    .then(|| {
                        self.rows
                            .iter()
                            .filter(|row| !page_row(row))
                            .map(list_identity)
                            .collect::<Vec<_>>()
                    });
                match reply {
                    Reply::Overview(overview) => self.apply_needs_overview(overview),
                    Reply::Data(mut page) => {
                        let overview = self.overview.as_mut().expect("overview");
                        let status = &mut overview.status;
                        let key = NEEDS_SECTIONS[index].key;
                        let coverage = &mut status["needs_unavailable"][key];
                        coverage
                            .as_array_mut()
                            .expect("section coverage")
                            .extend(crate::tui::service::take_unavailable(&mut page));
                        status[key]
                            .as_array_mut()
                            .expect("section")
                            .extend(take_rows(&mut page));
                        status["needs_next"][key] = page["next_cursor"].take();
                        overview.needs.as_mut().expect("Needs you").pages[index] =
                            page["pages"].as_u64().expect("served depth") as usize;
                        self.workspace();
                    }
                    _ => unreachable!(),
                }
                if let Some(old) = previous
                    && let Some(added) = {
                        let mut section = self.rows.iter().enumerate().filter(|(_, row)| {
                            row["queue"] == NEEDS_SECTIONS[index].queue && !page_row(row)
                        });
                        first_added(old, section.clone().map(|(_, row)| list_identity(row)))
                            .and_then(|i| section.nth(i).map(|(index, _)| index))
                    }
                {
                    self.loc.index = added;
                }
            }
            (Pending::Tree(target) | Pending::Page(ListPart::Tree(target)), Reply::Data(data)) => {
                if let Some(owner) = target {
                    let part = ListPart::Tree(Some(owner.clone()));
                    let action = if direct {
                        self.paging.requested(&part)
                    } else {
                        None
                    };
                    if let Err(error) = self.tree_page(owner, action, data) {
                        self.tree_failed(&error.to_string(), false, action.map(|_| part));
                    }
                } else {
                    self.filtered_rows(data);
                }
            }
            (Pending::Versions(action), Reply::Data(mut data)) => {
                let (row, position) =
                    if let Some(file) = self.inspector.as_mut().and_then(|t| t.file.as_mut()) {
                        (&mut file.row, &mut file.position)
                    } else {
                        (&mut self.loc.owner, &mut self.file_position)
                    };
                position.error = None;
                let index = position.selected;
                let old = task_rows(&row["versions"]);
                let on_more = index == Some(old.len());
                if data["restarted"] == true {
                    let revision = |v: &Value| v["revision"].clone();
                    let first = position.anchor.row.and_then(|(i, _)| {
                        let first = old.get(i)?;
                        task_rows(&data["versions"])
                            .iter()
                            .position(|v| v["revision"] == first["revision"])
                    });
                    position.anchor.remap(first);
                    position.selected = index.map(|i| {
                        replay_index(
                            old.iter().map(revision).collect(),
                            i,
                            task_rows(&data["versions"]).iter().map(revision),
                        )
                        .unwrap_or(i)
                    });
                }
                if data["restarted"] == true || row["versions"].is_null() {
                    row["versions"] = json!([]);
                }
                row["next_cursor"] = data["next_cursor"].take();
                row["version_pages"] = data["pages"].take();
                let more = !row["next_cursor"].is_null();
                let versions = row["versions"].as_array_mut().expect("file versions");
                versions.append(data["versions"].as_array_mut().expect("version page"));
                position.selected = if on_more && more && !action.select_added {
                    Some(versions.len())
                } else {
                    let last = (versions.len() + usize::from(more && on_more)).saturating_sub(1);
                    position.selected.map(|i| i.min(last))
                };
            }
            (Pending::InspectMore(_), Reply::Data(data)) => {
                self.inspector.as_mut().expect("task page").apply_page(data);
            }
            (
                read @ (Pending::Read | Pending::Page(ListPart::Rows) | Pending::Replace(_)),
                Reply::Data(mut data),
            ) => {
                let action = self.paging.requested(&ListPart::Rows);
                let more = action.is_some();
                if !more || matches!(read, Pending::Replace(_)) {
                    self.paging.list_failure = None;
                }
                if more {
                    self.clear_page_failure(&ListPart::Rows);
                }
                if self.loc.view == View::Decision {
                    if let Err(e) = self.accept_decision(data) {
                        self.paging.list_failure = Some(format!("{e:#}"));
                    } else {
                        self.load_decision_context();
                    }
                } else {
                    let replacing = matches!(read, Pending::Replace(_));
                    let index = self.loc.index;
                    let on_load_more =
                        self.load_more_selected() || more && index == self.rows.len();
                    let before = self.rows.len();
                    let previous_ids = (more && (on_load_more || replacing))
                        .then(|| self.rows.iter().map(list_identity).collect::<Vec<_>>());
                    let returning = self.rows.is_empty();
                    let track = matches!(&read, Pending::Replace(buffer) if buffer.background);
                    let (rows, identity, unavailable) = if let Pending::Replace(buffer) = read {
                        let identity = self.paging.missing_selection.take().or_else(|| {
                            (!self.rows.is_empty()
                                && !on_load_more
                                && (more || !self.follows_top(None)))
                            .then(|| list_identity(&self.selected()))
                        });
                        self.paging.loaded_pages = buffer.depth.pages;
                        (buffer.rows, identity, buffer.unavailable)
                    } else {
                        self.paging.loaded_pages += 1;
                        let identity = (more
                            && !on_load_more
                            && matches!(self.loc.view, View::Inbox(_) | View::AllTasks(_)))
                        .then(|| list_identity(&self.selected()));
                        (
                            take_rows(&mut data),
                            identity,
                            self.list_coverage(&mut data),
                        )
                    };
                    let unavailable_count = unavailable.len();
                    if self.loc.project.is_none() {
                        if replacing {
                            self.paging.list_unavailable = unavailable;
                        } else {
                            self.paging.list_unavailable.extend(unavailable);
                        }
                    }
                    let previous = replacing.then(|| std::mem::take(&mut self.rows));
                    self.paging.stale_page = false;
                    self.next = take_field(&mut data, "next_cursor");
                    self.refresh_page_failures();
                    self.next_project = data["next_project"].as_str().map(str::to_owned);
                    if matches!(self.loc.view, View::AllTasks(_)) {
                        self.workspace_task_rows(rows, more && !replacing);
                    } else if replacing {
                        self.rows = rows;
                    } else {
                        self.rows.extend(rows);
                    }
                    if let Some(previous) = previous {
                        if track {
                            self.viewport.refresh(&previous, &self.rows);
                        } else {
                            self.viewport.remap(&previous, &self.rows);
                        }
                    }
                    let added = previous_ids
                        .and_then(|old| first_added(old, self.rows.iter().map(list_identity)));
                    let advanced = added.filter(|_| {
                        on_load_more && action.is_some_and(|action| action.select_added)
                    });
                    let matched = if let Some(new) = advanced {
                        self.set_selection(new);
                        true
                    } else if on_load_more && !self.next.is_null() {
                        self.set_selection(self.rows.len());
                        true
                    } else {
                        self.restore_selection(identity)
                    };
                    let page_added = added.is_some() || self.rows.len() > before;
                    if !page_added
                        && self.overview.is_some()
                        && (!replacing || more)
                        && !self.next.is_null()
                        && matches!(
                            self.loc.view,
                            View::AllTasks(_) | View::Timeline | View::Inbox(_)
                        )
                        && crate::tui::service::continue_empty(&mut self.paging.empty_pages)
                    {
                        self.read_page(
                            if more {
                                Pending::Page(ListPart::Rows)
                            } else {
                                Pending::Read
                            },
                            self.next.clone(),
                        );
                        return;
                    }
                    self.paging.take(&ListPart::Rows);
                    let back_on_load_more = returning && !matched && index == self.rows.len();
                    if self.has_load_more_row() && back_on_load_more {
                        self.set_selection(self.rows.len());
                    }
                    if !more
                        && !matched
                        && matches!(self.loc.view, View::AllTasks(_))
                        && (self.filters_active() || self.selected()["context"] == true)
                        && let Some(index) = self.rows.iter().position(|row| row["context"] != true)
                    {
                        self.set_selection(index);
                    }
                    if self.loc.view != View::Timeline {
                        let count = self.rows.len();
                        self.status = match self.loc.view {
                            View::Inbox(DecisionFilter::Open) => {
                                let (_, open) = self.scope_counts();
                                DecisionFilter::Open
                                    .count_label(self.open_decision_total(open, count))
                            }
                            View::Inbox(filter) => filter.count_label(count),
                            View::ProjectFiles => {
                                crate::presentation::counted(count as u64, "file")
                            }
                            View::History => crate::presentation::counted(count as u64, "event"),
                            View::AllFlows(_) => crate::presentation::counted(count as u64, "flow"),
                            _ => crate::presentation::counted(count as u64, "task"),
                        };
                        if more {
                            self.status.push_str(". Page loaded");
                        }
                    }
                    if self.loc.project.is_some() {
                        self.append_project_coverage(&data, unavailable_count);
                    }
                }
            }
            _ => unreachable!("page reply checked before dispatch"),
        }
    }
}
