use super::inspector::TaskRead;
use super::*;

#[derive(Default)]
pub(super) struct RefreshScope {
    pub(super) all: bool,
    pub(super) retry: Option<ListScope>,
    pub(super) retry_task: Option<InspectorId>,
    pub(super) projects: HashSet<String>,
}

impl RefreshScope {
    fn includes(&self, project: Option<&str>) -> bool {
        self.all || project.is_none_or(|path| self.projects.contains(path))
    }
}

#[derive(Default)]
pub(super) struct RefreshQueue {
    connection: Connection,
    pub(super) draft_request: Option<(u64, DraftRead)>,
    pub(super) list_epoch: u64,
    pub(super) building_list_refresh: bool,
    pub(super) queued: RefreshScope,
    pub(super) fetching: Option<(u64, RefreshScope)>,
    pub(super) layers: Option<RefreshScope>,
    received: Option<(Overview, RefreshScope)>,
    pub(super) tasks: std::collections::VecDeque<InspectorId>,
    pub(super) failed_tasks: Vec<InspectorId>,
    pub(super) list: Option<ListRefresh>,
    pub(super) inspector: Option<InspectLive>,
    pub(super) deferred: Option<DraftRefresh>,
    list_needed: Vec<ListScope>,
    pub(super) failed_lists: Vec<ListScope>,
    pub(super) interrupted_list: Option<usize>,
    pub(super) open_view: bool,
    removed_project: Option<String>,
    generations: HashMap<String, Option<u64>>,
}

pub(super) struct ListRefresh {
    pub(super) id: u64,
    pub(super) pending: Pending,
    pub(super) epoch: u64,
    pub(super) scope: ListScope,
    pub(super) result: Option<Result<Reply>>,
}

pub(super) struct InspectLive {
    buffered: Option<(TaskList, Value)>,
    served: Option<TaskList>,
    pub(super) id: u64,
    pub(super) inspector: InspectorId,
    pub(super) epoch: u64,
    pub(super) result: Option<Result<Reply>>,
}

impl RefreshQueue {
    fn inspector_read(&self, task: &Inspector) -> Option<&InspectLive> {
        self.inspector
            .as_ref()
            .filter(|live| live.inspector == task.id && live.epoch == task.read_epoch)
    }

    pub(super) fn inspector_page_in_flight(
        &self,
        task: &Inspector,
        pending: Option<&Pending>,
    ) -> bool {
        matches!(pending, Some(Pending::InspectMore(id)) if *id == task.id)
            || self
                .inspector_read(task)
                .and_then(|live| live.buffered.as_ref())
                .is_some_and(|(list, _)| task.requested.is_some_and(|r| r.target.list == *list))
    }
}

pub(super) enum DraftRead {
    Decision,
    Task(u64),
    History,
}

pub(super) struct DraftRefresh {
    pub(super) project: String,
    pub(super) task: String,
    pub(super) decision: bool,
    recheck: bool,
    inspector: Option<InspectorId>,
}

#[derive(Default)]
enum Connection {
    #[default]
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

impl App {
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

    pub(super) fn take_list_needed(&mut self, scope: &ListScope) -> bool {
        let before = self.refresh.list_needed.len();
        self.refresh.list_needed.retain(|needed| needed != scope);
        self.refresh.list_needed.len() != before
    }

    pub fn changed(&mut self, update: crate::tui::changes::Update) {
        use crate::tui::changes::Update;
        match update {
            Update::Offline(message) => {
                self.refresh.connection = Connection::AwaitingEvents {
                    overview_loaded: false,
                    notice: Some(message),
                };
            }
            Update::Online => {
                self.reload_search_settings();
                self.refresh.generations.clear();
                self.refresh.connection =
                    match std::mem::replace(&mut self.refresh.connection, Connection::Starting) {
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
                    && matches!((*previous, generation), (Some(a), Some(b)) if a >= b && b != crate::records::REMOVED_GENERATION.unsigned_abs())
                {
                    return;
                }
                self.refresh.generations.insert(project.clone(), generation);
                self.refresh.queued.projects.insert(project);
            }
        }
    }

    pub fn connected(&self) -> bool {
        matches!(self.refresh.connection, Connection::Online)
    }

    pub(in crate::tui) fn refuse_offline_write(&mut self) -> bool {
        let Some(reason) = self.connection_notice().map(str::to_owned) else {
            return false;
        };
        self.show_toast(format!("Writes are disabled: {reason}"), true);
        true
    }

    pub fn connection_notice(&self) -> Option<&str> {
        match &self.refresh.connection {
            Connection::AwaitingEvents { notice, .. } | Connection::AwaitingOverview { notice } => {
                notice.as_deref()
            }
            Connection::Starting | Connection::Online => None,
        }
    }

    pub(super) fn overview_notice(error: impl std::fmt::Display) -> String {
        format!("Could not refresh the workspace. {error:#}")
    }

    fn overview_failed(&mut self, scope: &RefreshScope, error: anyhow::Error) {
        if disconnected(error.as_ref()) {
            self.read_unreachable(false);
            return;
        }
        self.fail_queued_pages(Some(scope));
        self.overview_error = Some(Self::overview_notice(error));
        self.await_overview(self.connection_notice().map(str::to_owned));
    }

    fn fail_queued_pages(&mut self, scope: Option<&RefreshScope>) {
        if scope.is_none_or(|s| s.includes(self.loc.project.as_deref()) && !self.replacing()) {
            self.fail_unsent_pages(scope.is_some() && !self.needs_missing());
        }
        for task in self
            .inspector
            .iter_mut()
            .chain(&mut self.inspector_trail)
            .chain(
                self.trail
                    .iter_mut()
                    .flat_map(|layer| layer.inspector.iter_mut().chain(&mut layer.inspector_trail)),
            )
        {
            let live = self.refresh.inspector_read(task);
            let served = live
                .and_then(|read| read.served)
                .is_some_and(|list| task.requested.is_some_and(|r| r.target.list == list));
            let in_flight = live.is_some();
            if scope.is_none() && task.read != TaskRead::Background && !in_flight {
                self.refresh.tasks.retain(|id| *id != task.id);
                task.read = if task.loaded {
                    TaskRead::Background
                } else {
                    TaskRead::Cancelled
                };
            }
            if !served
                && !self
                    .refresh
                    .inspector_page_in_flight(task, self.pending.as_ref())
                && scope.is_none_or(|s| {
                    !in_flight
                        && s.includes(Some(&task.project))
                        && !self.refresh.tasks.contains(&task.id)
                })
            {
                task.failed_page = task.requested.take().or(task.failed_page);
            }
        }
    }

    pub(super) fn read_unreachable(&mut self, page: bool) {
        if self.refresh.queued.retry.take().is_some() {
            self.refresh.queued.retry_task = None;
            self.refresh.queued.all = false;
        }
        self.fail_queued_pages(None);
        self.refresh.interrupted_list = None;
        self.drop_queued_search();
        if let Some(picker) = self.picker_mut() {
            picker.due = None;
        }
        if page {
            self.prompt = Some(Prompt::LoadMoreFailed);
        }
        self.await_overview(Some(Unreachable.to_string()));
    }

    fn await_overview(&mut self, notice: Option<String>) {
        self.refresh.connection = match self.refresh.connection {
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
        } else if self.layers.len() == 1
            && !self.replacing()
            && !self.list_refresh_pending()
            && (self.refresh.interrupted_list.is_some()
                || self.paging.requested.iter().any(|r| {
                    !matches!(r.target, ListPart::Section(_)) && !self.page_in_flight(&r.target)
                }))
        {
            self.replace_list(false);
        }
        if self.busy() || self.refresh.fetching.is_some() || !self.finish_inspector_refresh() {
            return;
        }
        let applied_overview = self.refresh.received.is_some();
        if let Some((overview, scope)) = self.refresh.received.take() {
            self.overview_error = None;
            if matches!(self.prompt, Some(Prompt::LoadMoreFailed)) {
                self.prompt = None;
            }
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
        if !self.monitor_draft()
            && let Some(draft) = self.refresh.deferred.take()
        {
            self.deferred = None;
            self.refresh.draft_request = None;
            let refresh_decision = self.loc.view == View::Decision
                && self.loc.project.as_deref() == Some(&draft.project)
                && (draft.inspector.is_some()
                    || draft.decision && owner_id(&self.loc.owner) == &draft.task);
            if refresh_decision
                || (self.inspector.is_none()
                    && self.loc.project.as_deref() == Some(&draft.project)
                    && self.refreshable_list())
            {
                self.mark_list_needed(self.loc.list_scope());
            }
            if let Some(id) = draft.inspector
                && !self.refresh.tasks.contains(&id)
            {
                self.refresh.tasks.push_back(id);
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
        if (!overview_queued || applied_overview)
            && self.loc.view == View::Workspace
            && self.dispatch_section()
        {
            return;
        }
        if overview_queued {
            let scope = std::mem::take(&mut self.refresh.queued);
            let id = self.background(Query::Overview {
                directory: match &self.start {
                    Start::Workspace => None,
                    Start::Project(path) => Some(path.into()),
                    Start::Directory(path) => Some(path.clone()),
                },
                needs_you: (self.loc.view == View::Workspace).then(|| self.needs_request()),
            });
            self.refresh.fetching = Some((id, scope));
        }
    }

    pub(super) fn apply_needs_overview(&mut self, overview: Overview) {
        self.apply_overview(
            overview,
            RefreshScope {
                all: true,
                ..Default::default()
            },
        );
    }

    fn apply_overview(&mut self, overview: Overview, scope: RefreshScope) {
        let first_overview = self.overview.is_none();
        let popup = self.project_popup().then(|| self.projects.clone());
        let unavailable = self.has_layer(Layer::Unavailable).then(|| {
            self.unavailable_rows()
                .iter()
                .map(|row| row["project"].clone())
                .collect::<Vec<_>>()
        });
        let failed: HashSet<_> = self.failed_projects().map(str::to_owned).collect();
        self.project_keys.clear();
        let projects: Vec<_> = overview
            .projects()
            .iter()
            .map(|row| {
                let project = row["project"].as_str().expect("overview project path");
                if let Some(key) = row["key"].as_str() {
                    self.project_keys.insert(project.to_owned(), key.to_owned());
                }
                if row["error"].is_null() && failed.contains(project) {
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
        let start_error = self.resolve_start(&overview);
        self.set_projects(projects);
        if let Some(old) = popup {
            self.project_viewport.remap_index(self.projects.len(), |i| {
                let path = old.get(i)?;
                self.projects.iter().position(|p| p == path)
            });
            self.focused_project = self.focused_project.map(|index| match old.get(index) {
                None => self.projects.len(),
                Some(path) => self
                    .projects
                    .iter()
                    .position(|p| p == path)
                    .unwrap_or_else(|| index.min(self.projects.len().saturating_sub(1))),
            });
        }
        self.overview = Some(overview);
        if let Some(old) = unavailable {
            let mut viewport = std::mem::take(&mut self.unavailable_viewport);
            let rows = self.unavailable_rows();
            let locate = |i: usize| {
                let path = old.get(i)?;
                rows.iter().position(|row| row["project"] == *path)
            };
            let len = rows.len();
            viewport.remap_index(len, locate);
            let selected = locate(self.unavailable_cursor);
            self.unavailable_viewport = viewport;
            self.unavailable_cursor = selected
                .unwrap_or(self.unavailable_cursor)
                .min(len.saturating_sub(1));
        }
        self.register_prompt = self.scope_unregistered();
        self.refresh.connection =
            match std::mem::replace(&mut self.refresh.connection, Connection::Starting) {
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
        if !self.register_prompt
            && (scope.includes(self.loc.project.as_deref())
                || self.loc.view == View::Workspace && self.needs_missing())
            && !matches!(self.loc.view, View::Task | View::HistoryEvent | View::File)
        {
            if self.loc.view == View::Workspace {
                self.workspace();
            } else if self.loc.view == View::Decision && self.monitor_draft() {
                self.defer_draft();
            } else if !self.workspace_overview_rows() {
                if first_overview {
                    self.load(false);
                } else {
                    self.refresh_list(scope.retry.as_ref() != Some(&self.loc.list_scope()));
                }
            }
        }
        if scope.includes(self.loc.project.as_deref()) && !self.replacing() {
            self.fail_unsent_pages(true);
        }
        if let Some(message) = start_error {
            self.error(message);
        }
        self.refresh.layers = Some(scope);
    }

    fn refreshable_list(&self) -> bool {
        !self.register_prompt
            && !matches!(
                self.loc.view,
                View::Workspace | View::Task | View::HistoryEvent | View::File
            )
    }

    pub(super) fn list_refresh_pending(&self) -> bool {
        self.pending_overview(self.loc.project.as_deref())
            || self.refresh.list_needed.contains(&self.loc.list_scope())
    }

    fn dispatch_section(&mut self) -> bool {
        if self.needs_missing() {
            return false;
        }
        while let Some(request) = self
            .paging
            .requested
            .iter()
            .find(|r| !self.page_in_flight(&r.target))
        {
            let ListPart::Section(index) = request.target else {
                unreachable!()
            };
            if self.request_section(index) {
                return true;
            }
            self.paging.take(&ListPart::Section(index));
        }
        false
    }

    fn refresh_list(&mut self, background: bool) {
        let scope = self.loc.list_scope();
        self.refresh.failed_lists.retain(|failed| failed != &scope);
        self.take_list_needed(&scope);
        // A stale extension resumes as a foreground read once membership is fresh.
        self.refresh.building_list_refresh = !self.replaying_project_order();
        self.replace_list(background);
        self.refresh.building_list_refresh = false;
    }

    fn replace_list(&mut self, background: bool) {
        let depth = self
            .refresh
            .interrupted_list
            .take()
            .unwrap_or(self.paging.loaded_pages);
        if matches!(self.loc.view, View::Tree(_)) && !self.tree.project.is_empty() {
            self.start_tree(background, crate::tui::service::ReplayDepth::default());
        } else {
            let mut depth = crate::tui::service::ReplayDepth::new(depth, false);
            depth.restarted = self.replaying_project_order();
            self.read_page(
                Pending::Replace(Box::new(ListBuffer {
                    depth,
                    background,
                    ..ListBuffer::default()
                })),
                Value::Null,
            );
        }
    }

    pub(super) fn follows_top(&self, inspector: Option<InspectorId>) -> bool {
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
            if self.refresh.list_epoch == refresh.epoch {
                if self.loc.view == View::Decision && self.monitor_draft() {
                    self.defer_draft();
                    return true;
                }
                self.refresh.building_list_refresh = true;
                self.accept_pending(refresh.pending, refresh.result.expect("list result"));
                self.refresh.building_list_refresh = false;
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
            && self.loc.view != View::Decision
            && !self.pending_overview(self.loc.project.as_deref())
            && self.monitor_draft()
            && self
                .draft_form()
                .is_some_and(|form| scope.includes(form.reload_scope()["project"].as_str()))
        {
            self.defer_draft();
        }
        if let Some(task) = &self.inspector
            && scope.includes(Some(&task.project))
            && !self.refresh.tasks.contains(&task.id)
            && !(self.loc.view == View::Decision && self.monitor_draft())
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

    pub(super) fn queue_inspector(&mut self) {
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

    fn defer_task(&mut self, id: InspectorId) -> bool {
        self.draft_form().is_some_and(Form::dirty)
            && self
                .inspector
                .as_ref()
                .is_some_and(|task| task.id == id && task.loaded)
            && self.defer_draft()
    }

    #[cfg(test)]
    pub(in crate::tui) fn queue_current_task_for_test(&mut self) {
        self.refresh
            .tasks
            .push_back(self.inspector.as_ref().unwrap().id);
    }

    fn refresh_next_task(&mut self) -> bool {
        while let Some(id) = self.refresh.tasks.pop_front() {
            if self.defer_task(id) {
                continue;
            }
            let all_links = self.link_confirmation.is_some()
                && self.link_choices.is_some()
                && self.inspector.as_ref().is_some_and(|task| task.id == id);
            self.refresh.failed_tasks.retain(|failed| *failed != id);
            if let Some(inspector) = self.inspector_at(id)
                && !inspector.awaiting_retry()
            {
                let epoch = inspector.read_epoch;
                let query = Query::Task {
                    project: inspector.project.clone(),
                    id: owner_id(&inspector.record).clone(),
                    tab: inspector.tab,
                    loaded: TaskPages {
                        active: inspector.active_pages,
                        notes: Inspector::page_count(&inspector.work["notes"]),
                        children: Inspector::page_count(&inspector.work["children"]),
                        links: Inspector::page_count(&inspector.work["links"]),
                        all_links,
                        history: Inspector::page_count(&inspector.work["history"]),
                    },
                };
                let request = self.background(query);
                self.refresh.inspector = Some(InspectLive {
                    buffered: None,
                    served: None,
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
        if let Err(error) = &result
            && disconnected(error.as_ref())
        {
            let page = inspector.requested.is_some();
            self.read_unreachable(focused && page);
            return;
        }
        if self.defer_task(refresh.inspector) {
            return;
        }
        let inspector = self
            .inspector_at(refresh.inspector)
            .expect("current inspector");
        let follow = follow && inspector.requested.is_none();
        let task = task_label(&inspector.record);
        let mut result = result.and_then(|reply| {
            let Reply::Data(mut data) = reply else {
                anyhow::bail!("Invalid task response")
            };
            if let Some((list, mut buffered)) = refresh.buffered.take() {
                let page = buffered
                    .pointer_mut(list.page_path())
                    .context("Missing task page")?;
                page[list.rows()]
                    .as_array_mut()
                    .context("Missing task rows")?
                    .extend(take_rows(&mut data));
                page["next_cursor"] = take_field(&mut data, "next_cursor");
                page["pages"] = (Inspector::page_count(page) + 1).into();
                if inspector.requested.is_some_and(|r| r.target.list == list) {
                    refresh.served = Some(list);
                }
                data = buffered;
            }
            ensure!(
                data["record"]["id"] == *owner_id(&inspector.record),
                "Daemon returned a different task."
            );
            Ok(Reply::Data(data))
        });
        if let Err(error) = &result {
            if inspector.read == TaskRead::Background && inspector.requested.is_none() {
                self.refresh.failed_tasks.push(refresh.inspector);
                return;
            }
            if crate::tui::service::stale_cursor(error)
                && inspector.read != TaskRead::Restarted
                && !inspector.requested.is_some_and(|r| r.target.restarted)
            {
                inspector.restart_page();
                inspector.read = TaskRead::Restarted;
                if !self.refresh.tasks.contains(&refresh.inspector) {
                    self.refresh.tasks.push_front(refresh.inspector);
                }
                return;
            }
        }
        if let Ok(Reply::Data(mut data)) = result {
            let tab = inspector.tab.for_record(&data["record"], &data["flow"]);
            if tab != inspector.tab {
                inspector.change_tab(tab);
            }
            let extra = inspector.requested.map(|r| r.target.list);
            if let Some(list) = extra
                && data
                    .pointer(list.page_path())
                    .is_some_and(|page| page["next_cursor"].is_null())
            {
                refresh.served = Some(list);
            }
            let extra = extra.filter(|list| Some(*list) != refresh.served);
            let seek = || {
                if follow {
                    return None;
                }
                let (list, old, index) = inspector.selected_list_row()?;
                let page = data.pointer(list.page_path())?;
                seek_selection(
                    old,
                    task_rows(&page[list.rows()]),
                    index,
                    Inspector::page_count(page),
                )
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
                refresh.id = self.background(query);
                self.refresh.inspector = Some(refresh);
                return;
            }
            result = Ok(Reply::Data(data));
        }
        inspector.read = TaskRead::Background;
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
                } else if updated && let Some(form) = self.draft_form() {
                    let scope = form.reload_scope();
                    let latest = &self.inspector.as_ref().unwrap().record;
                    if scope["task"] == latest["id"]
                        && scope["if_revision"].is_u64()
                        && scope["if_revision"] != latest["revision"]
                    {
                        self.deferred =
                            Some("This task changed. Reload to review the current version.".into());
                    }
                }
                if updated && links_read {
                    self.close_missing_link_confirmation();
                }
            }
            Ok(_) => inspector.error = format!("Could not refresh {task}. Invalid task response."),
            Err(error) => {
                inspector.failed_page = inspector.requested.take();
                inspector.error = format!("Could not refresh {task}. {error:#}");
            }
        }
    }

    fn draft_form(&self) -> Option<&Form> {
        match &self.mode {
            Mode::Form(form) => Some(form),
            _ => None,
        }
    }

    pub(super) fn monitor_draft(&self) -> bool {
        self.submission.review.is_some()
            || self.draft_form().is_some_and(|form| {
                form.dirty()
                    || (self.inspector.is_none() || !form.is_write(TaskWrite::Edit))
                        && form.reload_scope()["if_revision"].is_u64()
            })
    }

    fn defer_draft(&mut self) -> bool {
        let decision = self.loc.view == View::Decision && self.inspector.is_none();
        let scope = self.draft_form().map_or_else(
            || json!({"project": self.loc.project, "task": owner_id(&self.loc.owner)}),
            Form::reload_scope,
        );
        let (Some(project), Some(task)) = (scope["project"].as_str(), scope["task"].as_str())
        else {
            return false;
        };
        if let Some(active) = &mut self.refresh.deferred
            && self.refresh.draft_request.is_some()
            && active.project == project
            && active.task == task
        {
            active.recheck = true;
            return true;
        }
        self.refresh.draft_request = None;
        self.refresh.deferred = Some(DraftRefresh {
            project: project.into(),
            task: task.into(),
            decision,
            recheck: false,
            inspector: self.inspector.as_ref().map(|ins| ins.id),
        });
        if self.deferred.is_none() {
            let args = into_arguments(json!({"project":project,"task":task}));
            let (query, read) = if decision {
                (Query::Decision(args), DraftRead::Decision)
            } else if let Some(revision) = scope["if_revision"].as_u64() {
                (
                    Query::Operation {
                        name: "task_show".into(),
                        args,
                        edit_fields: None,
                    },
                    DraftRead::Task(revision),
                )
            } else {
                return true;
            };
            let id = self.background(query);
            self.refresh.draft_request = Some((id, read));
        }
        true
    }

    fn read_draft_history(&mut self) {
        let draft = self.refresh.deferred.as_ref().expect("deferred draft");
        let id = self.background(Query::Operation {
            name: "task_history".into(),
            args: into_arguments(json!({"project":draft.project,"task":draft.task,"limit":1})),
            edit_fields: None,
        });
        self.refresh.draft_request = Some((id, DraftRead::History));
    }

    pub(super) fn pending_overview(&self, project: Option<&str>) -> bool {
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

    pub(super) fn accept_refresh(
        &mut self,
        id: u64,
        result: Result<Reply>,
    ) -> Option<Result<Reply>> {
        if self
            .refresh
            .fetching
            .as_ref()
            .is_some_and(|(request, _)| *request == id)
        {
            let (_, scope) = self.refresh.fetching.take().unwrap();
            match result {
                Ok(Reply::Overview(overview)) => {
                    self.refresh.received = Some((overview, scope));
                    self.refresh_if_changed();
                }
                Err(error) => self.overview_failed(&scope, error),
                _ => self.overview_failed(
                    &scope,
                    anyhow::anyhow!("Invalid workspace response from daemon."),
                ),
            }
            return None;
        }
        if self
            .refresh
            .draft_request
            .as_ref()
            .is_some_and(|(request, _)| *request == id)
        {
            let (_, read) = self.refresh.draft_request.take().expect("draft read");
            if let Err(error) = &result
                && disconnected(error.as_ref())
            {
                self.read_unreachable(false);
            } else if self.monitor_draft() {
                match (read, result) {
                    (DraftRead::Task(revision), Ok(Reply::Data(data))) => {
                        let draft = self.refresh.deferred.as_ref().expect("deferred draft");
                        if data["id"] != draft.task || data["project"] != draft.project {
                            self.deferred =
                                Some("Invalid task response. Your draft is kept.".into());
                        } else if data["revision"] != revision {
                            self.read_draft_history();
                        }
                    }
                    (DraftRead::Decision, Ok(Reply::Data(data))) => {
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
                            self.read_draft_history();
                        }
                    }
                    (DraftRead::History, Ok(Reply::Data(data))) => {
                        let actor = data["events"]
                            .get(0)
                            .map(event_author)
                            .filter(|a| !a.is_null())
                            .map_or_else(|| "Another writer".into(), author_label);
                        self.deferred =
                            Some(format!("{actor} changed this task. Your draft is kept."));
                    }
                    (_, Err(error)) => {
                        self.deferred = Some(format!(
                            "Could not read the latest change. {error:#} Your draft is kept."
                        ))
                    }
                    _ => {
                        self.deferred =
                            Some("Invalid task history response. Your draft is kept.".into())
                    }
                }
                if self.deferred.is_none()
                    && self.refresh.draft_request.is_none()
                    && self
                        .refresh
                        .deferred
                        .as_ref()
                        .is_some_and(|draft| draft.recheck)
                {
                    self.defer_draft();
                }
            }
            return None;
        }
        if let Some(refresh) = &mut self.refresh.list
            && id == refresh.id
        {
            refresh.result = Some(result);
            self.refresh_if_changed();
            return None;
        }
        if let Some(refresh) = &mut self.refresh.inspector
            && refresh.id == id
        {
            refresh.result = Some(result);
            if !self.saving() {
                self.finish_inspector_refresh();
            }
            return None;
        }
        Some(result)
    }
}
