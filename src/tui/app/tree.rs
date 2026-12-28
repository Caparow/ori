use super::{App, ListPart, PageAction, Paging, Pending, View, take_field};
use crate::tui::service::{LIST_LIMIT, ReplayDepth};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Default)]
struct Branch {
    items: Vec<Value>,
    pages: usize,
    next: Value,
}

#[derive(Default)]
struct Build {
    branches: HashMap<Value, Branch>,
    background: bool,
    depth: ReplayDepth,
    status: String,
}

struct Demand {
    expanded: bool,
    pages_wanted: usize,
}
impl Demand {
    fn wanted(&self, owner: &Value, paging: &Paging) -> usize {
        self.pages_wanted
            + usize::from(
                paging
                    .requested(&ListPart::Tree(Some(owner.clone())))
                    .is_some(),
            )
    }
}

impl Default for Demand {
    fn default() -> Self {
        Self {
            expanded: false,
            pages_wanted: 1,
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Position {
    index: usize,
    selected: Option<Value>,
    first: Option<Value>,
}

#[derive(Default)]
pub(in crate::tui) struct TaskTree {
    pub(super) project: String,
    pub(super) filter: super::TaskFilter,
    positions: HashMap<super::TaskFilter, Position>,
    selected_id: Option<Value>,
    pub(in crate::tui) dirty: bool,
    demand: HashMap<Value, Demand>,
    pub(in crate::tui) filters: super::workspace::TaskFilters,
    matches: Vec<Value>,
    pub(super) collapsed: HashSet<super::workspace::TaskKey>,
    matches_filter: super::TaskFilter,
    cursor: Value,
    match_pages: usize,
    match_wanted: usize,
    build: Option<Build>,
    branches_filter: super::TaskFilter,
    branches: HashMap<Value, Branch>,
}
fn displaced(old: &[Value], rows: &[Value], selected: &Value, extra_pages: usize) -> bool {
    selected.is_string()
        && old
            .iter()
            .position(|row| row["id"] == *selected)
            .is_some_and(|index| super::seek_selection(old, rows, index, extra_pages))
}

fn root() -> Value {
    Value::Null
}

impl TaskTree {
    fn set_filters(&mut self, filters: super::workspace::TaskFilters) {
        self.filters = filters;
        self.positions.clear();
        self.selected_id = None;
        self.match_pages = 0;
        self.match_wanted = 1;
        self.cursor = Value::Null;
        self.matches.clear();
        self.collapsed.clear();
    }

    pub(in crate::tui) fn filtering(&self) -> bool {
        self.filters.is_active()
    }
    fn different_segment(&self) -> bool {
        !self.filtering() && self.branches_filter != self.filter
    }

    pub(super) fn loaded(&self) -> bool {
        if self.filtering() {
            self.matches_filter == self.filter && self.match_pages > 0
        } else {
            !self.different_segment() && self.branches.contains_key(&root())
        }
    }

    pub(super) fn extending(&self, owner: Option<&Value>) -> bool {
        let Some(build) = &self.build else {
            return false;
        };
        match owner {
            Some(owner) => build
                .branches
                .get(owner)
                .is_some_and(|branch| branch.pages >= self.demand[owner].pages_wanted),
            None => build.depth.pages >= self.match_wanted,
        }
    }

    pub(super) fn branch_served(&self, owner: &Value) -> bool {
        self.build
            .as_ref()
            .and_then(|build| build.branches.get(owner))
            .is_some_and(|branch| {
                branch.pages > self.demand[owner].pages_wanted || branch.next.is_null()
            })
    }

    pub(super) fn building(&self) -> bool {
        self.build.is_some()
    }
    pub(super) fn stop_build(&mut self) {
        self.build = None;
        self.dirty = true;
    }
    pub(super) fn background_build(&self) -> bool {
        self.build.as_ref().is_some_and(|build| build.background)
    }

    fn expanded(&self, row: &Value) -> bool {
        row["has_children"] == true && self.demand.get(&row["id"]).is_some_and(|d| d.expanded)
    }

    pub(super) fn has_continuation(&self, owner: Option<&Value>) -> bool {
        match owner {
            Some(id) => self
                .branches
                .get(id)
                .is_some_and(|branch| !branch.next.is_null()),
            None => !self.cursor.is_null(),
        }
    }

    // A missing branch starts at page one. A continuation belongs to this map alone.
    fn next_page(
        &self,
        paging: &Paging,
        branches: &HashMap<Value, Branch>,
        owner: &Value,
    ) -> Option<(Value, Value)> {
        let Some(branch) = branches.get(owner) else {
            return Some((owner.clone(), Value::Null));
        };
        let demand = &self.demand[owner];
        let wanted = if self.building() {
            demand.wanted(owner, paging)
        } else {
            demand.pages_wanted
        };
        if !branch.next.is_null() && branch.pages < wanted {
            return Some((owner.clone(), branch.next.clone()));
        }
        branch
            .items
            .iter()
            .filter(|r| self.expanded(r))
            .find_map(|r| self.next_page(paging, branches, &r["id"]))
    }

    fn flatten(&self, owner: &Value, depth: usize, rows: &mut Vec<Value>) {
        let Some(branch) = self.branches.get(owner) else {
            return;
        };
        for record in &branch.items {
            let mut item = record.clone();
            let addr = &record["id"];
            let expanded = self.expanded(record) && self.branches.contains_key(addr);
            item["depth"] = depth.into();
            item["expanded"] = json!(expanded);
            rows.push(item);
            if expanded {
                self.flatten(addr, depth + 1, rows);
            }
        }
        if !branch.next.is_null() {
            rows.push(
                json!({"page_owner":owner,"depth":depth,"title":crate::tui::picker::LOAD_MORE}),
            );
        }
    }
    pub(super) fn update(&mut self, project: &str, record: &Value) {
        if self.project != project {
            return;
        }
        if self.filter == super::TaskFilter::Current
            && record["status"] == "closed"
            && record["parent"].is_null()
        {
            if let Some(branch) = self.branches.get_mut(&root()) {
                branch.items.retain(|i| i["id"] != record["id"]);
            }
        } else if let Some(branch) = self.branches.get_mut(&record["parent"])
            && let Some(item) = branch.items.iter_mut().find(|i| i["id"] == record["id"])
        {
            for field in ["title", "status", "revision", "archived", "disposition"] {
                item[field] = record[field].clone();
            }
        }
    }
}

impl App {
    fn first_tree_id(&self) -> Option<&Value> {
        self.rows.get(self.viewport.scrolled_first()?)?.get("id")
    }

    pub(super) fn save_tree_position(&mut self) -> Position {
        self.loc.owner = self.tree.filters.to_owner();
        if !self.rows.is_empty() {
            self.tree.selected_id = self.selected().get("id").cloned();
            self.tree.positions.insert(
                self.tree.filter,
                Position {
                    index: self.loc.index,
                    selected: self.tree.selected_id.clone(),
                    first: self.first_tree_id().cloned(),
                },
            );
        }
        self.tree
            .positions
            .get(&self.tree.filter)
            .cloned()
            .unwrap_or_default()
    }

    pub(super) fn restore_tree_position(&mut self, position: Position) {
        let View::Tree(filter) = self.loc.view else {
            unreachable!()
        };
        self.select_tree();
        let filters = super::workspace::TaskFilters::from_owner(&self.loc.owner);
        if filters != self.tree.filters {
            self.tree.set_filters(filters);
        }
        self.tree.positions.insert(filter, position);
    }

    pub(super) fn show_tree(&mut self, filter: super::TaskFilter, project: String) {
        self.location(View::Tree(filter), Some(project), Value::Null);
    }
    fn select_tree(&mut self) {
        let project = self.loc.project.clone().expect("tree project");
        if self.tree.project != project {
            let old = std::mem::take(&mut self.tree);
            if !old.project.is_empty() {
                self.tree_states.insert(old.project.clone(), old);
            }
            self.tree = self.tree_states.remove(&project).unwrap_or_default();
            self.tree.project = project;
        }
    }
    pub(super) fn load_tree(&mut self, filter: super::TaskFilter) {
        self.select_tree();
        if self.tree.filter != filter {
            self.tree.filter = filter;
            self.tree.cursor = Value::Null;
            self.tree.dirty = true;
        }
        self.loc.owner = self.tree.filters.to_owner();
        if let Some(position) = self.tree.positions.get(&filter) {
            self.loc.index = position.index;
            self.tree.selected_id = position.selected.clone();
        }
        let focus = self.tree.selected_id.clone();
        self.render_tree(focus.as_ref());
        if self.tree.dirty || !self.tree.branches.contains_key(&root()) {
            self.refresh_tree();
        }
    }
    pub(super) fn render_tree(&mut self, focus: Option<&Value>) {
        let first = if self.rows.is_empty() {
            self.tree
                .positions
                .get(&self.tree.filter)
                .and_then(|p| p.first.as_ref())
        } else {
            self.first_tree_id()
        };
        let mut rows = Vec::new();
        if !self.tree.filtering() {
            if !self.tree.different_segment() {
                self.tree.flatten(&root(), 0, &mut rows);
            }
        } else if self.tree.matches_filter == self.tree.filter {
            rows =
                super::workspace::flatten(self.tree.matches.iter().collect(), &self.tree.collapsed);
            if !self.tree.cursor.is_null() {
                rows.push(json!({"filter_more":true,"title":crate::tui::picker::LOAD_MORE}));
            }
        }
        if let Some(id) = first {
            self.viewport.first = rows
                .iter()
                .position(|r| &r["id"] == id)
                .unwrap_or(self.viewport.first);
        }
        self.viewport.clamp(rows.len());
        let index = if let Some(addr) = focus {
            rows.iter().position(|r| &r["id"] == addr)
        } else if let Some(owner) = self.selected().get("page_owner") {
            rows.iter().position(|r| r.get("page_owner") == Some(owner))
        } else {
            None
        };
        self.rows = rows;
        self.loc.index = index
            .unwrap_or(self.loc.index)
            .min(self.rows.len().saturating_sub(1));
        self.status.clear();
    }
    fn query_children(&mut self, owner: Value, cursor: Value, direct: bool) {
        let mut args = json!({"project":self.tree.project,"limit":LIST_LIMIT,"view":self.tree.filter,"exclude_decisions":true});
        if owner.is_null() {
            args["root"] = json!(true);
        } else {
            args["parent"] = owner.clone();
        }
        if !cursor.is_null() {
            args["cursor"] = cursor;
        }
        self.send_tree(Some(owner), direct, args);
    }
    fn send_tree(&mut self, owner: Option<Value>, direct: bool, args: Value) {
        let pending = if direct {
            Pending::Page(ListPart::Tree(owner))
        } else {
            Pending::Tree(owner)
        };
        self.call(pending, "task_list", args);
    }
    pub(super) fn tree_page(
        &mut self,
        owner: Value,
        more: Option<PageAction>,
        mut data: Value,
    ) -> Result<()> {
        let mut items = take_field(&mut data, "items");
        let items = items.as_array_mut().context("Missing task rows")?;
        ensure!(
            data["project"]
                .as_str()
                .is_none_or(|p| p == self.tree.project),
            "Different project in task response"
        );
        ensure!(
            items
                .iter()
                .all(|r| r["id"].is_string() && r["parent"] == owner),
            "Different parent in task response"
        );
        for item in items.iter().filter(|item| item["has_children"] == true) {
            self.tree
                .demand
                .entry(item["id"].clone())
                .or_insert_with(|| Demand {
                    expanded: item["status"] != "closed" && item["archived"] != true,
                    ..Demand::default()
                });
        }
        let previous = self.selected();
        let first_new = if self.tree.build.is_none()
            && more.is_some_and(|action| action.select_added)
            && previous.get("page_owner") == Some(&owner)
        {
            items.first().map(|r| r["id"].clone())
        } else {
            None
        };
        let demand = self.tree.demand.entry(owner.clone()).or_default();
        let building = self.tree.build.is_some();
        let branches = match &mut self.tree.build {
            Some(build) => &mut build.branches,
            None => &mut self.tree.branches,
        };
        let branch = branches.entry(owner.clone()).or_default();
        branch.items.append(items);
        branch.pages += 1;
        if !building {
            demand.pages_wanted = branch.pages;
        }
        branch.next = take_field(&mut data, "next_cursor");
        if owner.is_null()
            && let Some(build) = &self.tree.build
            && !build.background
            && self.tree.branches.get(&owner).is_none_or(|held| {
                self.tree.different_segment()
                    && self
                        .tree
                        .selected_id
                        .as_ref()
                        .is_none_or(|id| held.items.iter().any(|row| row["id"] == *id))
            })
        {
            // Keep a selected child until its branch arrives with the completed build.
            self.tree.branches.clear();
            self.tree.branches_filter = self.tree.filter;
            self.tree
                .branches
                .insert(root(), build.branches[&owner].clone());
            let focus = self.tree.selected_id.clone();
            self.render_tree(focus.as_ref());
        }
        if self.tree.build.is_none() {
            if more.is_some() {
                let part = ListPart::Tree(Some(owner.clone()));
                self.paging.take(&part);
                self.clear_page_failure(&part);
            } else {
                self.paging.list_failure = None;
            }
            self.render_tree(first_new.as_ref().or(previous.get("id")));
        }
        if let Some(status) = self.availability().page_status(&data) {
            if let Some(build) = &mut self.tree.build {
                build.status = status;
            } else {
                self.status = status;
            }
        }
        self.advance_tree();
        Ok(())
    }

    fn advance_tree(&mut self) {
        let branches = self
            .tree
            .build
            .as_ref()
            .map_or(&self.tree.branches, |build| &build.branches);
        if let Some((owner, cursor)) = self.tree.next_page(&self.paging, branches, &root()) {
            self.query_children(owner, cursor, false);
            return;
        }
        if let Some(build) = &self.tree.build
            && build.background
        {
            let mut selected = self.rows.get(self.loc.index);
            while let Some(row) = selected {
                let owner = &row["parent"];
                if let Some(branch) = build.branches.get(owner) {
                    if !branch.next.is_null()
                        && self.tree.branches.get(owner).is_some_and(|old| {
                            displaced(
                                &old.items,
                                &branch.items,
                                &row["id"],
                                branch.pages.saturating_sub(
                                    self.tree.demand[owner].wanted(owner, &self.paging),
                                ),
                            )
                        })
                    {
                        self.query_children(owner.clone(), branch.next.clone(), false);
                        return;
                    }
                    break;
                }
                selected = self.rows[..self.loc.index]
                    .iter()
                    .rev()
                    .find(|r| r["id"] == *owner);
            }
        }
        let Some(mut build) = self.tree.build.take() else {
            return;
        };
        let previous = self.selected();
        let focus = previous
            .get("page_owner")
            .filter(|_| self.paging.requested.iter().any(|r| r.action.select_added))
            .and_then(|owner| {
                let old = self.tree.branches.get(owner)?;
                let new = build.branches.get(owner)?;
                let ids = |row: &Value| row["id"].clone();
                super::first_added(old.items.iter().map(ids), new.items.iter().map(ids))
                    .map(|i| ids(&new.items[i]))
            });
        let focus = if self.tree.different_segment() {
            self.tree.selected_id.clone()
        } else {
            focus
        };
        self.tree.branches_filter = self.tree.filter;
        // Pages read only to find a displaced selection do not raise the next refresh depth.
        for (owner, branch) in &mut build.branches {
            let demand = self.tree.demand.get_mut(owner).expect("loaded branch");
            branch.pages = branch.pages.min(demand.wanted(owner, &self.paging));
            demand.pages_wanted = branch.pages;
        }
        self.tree.branches = build.branches;
        for r in std::mem::take(&mut self.paging.requested) {
            self.clear_page_failure(&r.target);
        }
        self.paging.list_failure = None;
        self.refresh_page_failures();
        self.render_tree(focus.as_ref().or(previous.get("id")));
        self.status = build.status;
    }

    pub(super) fn tree_failed(&mut self, message: &str, stale: bool, direct: Option<ListPart>) {
        let build = self.tree.build.take();
        let owns_pages = build.is_some() && !self.paging.requested.is_empty();
        let mut build = build.unwrap_or_default();
        let background = build.background && !owns_pages;
        if !background && build.depth.restart(stale) {
            self.start_tree(false, build.depth);
            return;
        }
        if background {
            self.refresh.failed_lists.push(self.loc.list_scope());
            return;
        }
        self.tree.dirty = true;
        self.render_tree(None);
        if let Some(part) = direct {
            if let Some(action) = self.paging.take(&part) {
                self.page_failed(part, action, message.into());
            }
        } else if !owns_pages {
            self.paging.list_failure = Some(message.to_owned());
        } else {
            for r in std::mem::take(&mut self.paging.requested) {
                self.page_failed(r.target, r.action, message.into());
            }
        }
    }

    pub(in crate::tui) fn refresh_tree(&mut self) {
        self.start_tree(false, ReplayDepth::default());
    }

    pub(super) fn start_tree(&mut self, background: bool, depth: ReplayDepth) {
        self.refresh.interrupted_list = None;
        self.tree.dirty = false;
        self.tree.build = Some(Build {
            background,
            depth,
            ..Default::default()
        });
        if self.tree.filtering() {
            self.query_filter(Value::Null, false);
        } else {
            self.query_children(root(), Value::Null, false);
        }
    }

    pub(in crate::tui) fn filter_tree(
        &mut self,
        filters: impl Into<super::workspace::TaskFilters>,
    ) {
        self.tree.set_filters(filters.into());
        self.set_filter(self.tree.filters.to_owner());
        self.viewport.first = 0;
        self.render_tree(None);
        self.refresh_tree();
    }

    fn query_filter(&mut self, cursor: Value, direct: bool) {
        let mut args = self.tree.filters.arguments();
        args["project"] = json!(self.loc.project);
        args["view"] = json!(self.tree.filter);
        args["limit"] = json!(LIST_LIMIT);
        if !cursor.is_null() {
            args["cursor"] = cursor;
        }
        self.send_tree(None, direct, args);
    }

    pub(in crate::tui) fn filtered_rows(&mut self, mut data: Value) {
        let cursor = take_field(&mut data, "next_cursor");
        let items = super::take_rows(&mut data);
        let current = self.selected();
        if let Some(build) = &mut self.tree.build {
            // A filtered tree has a single stream of pages, with no child branches.
            let matches = build.branches.entry(root()).or_default();
            matches.items.extend(items);
            build.depth.pages += 1;
            build.depth.wanted = self.tree.match_wanted
                + usize::from(self.paging.requested(&ListPart::Tree(None)).is_some());
            if !cursor.is_null()
                && (!build.depth.complete()
                    || build.background
                        && displaced(
                            &self.tree.matches,
                            &matches.items,
                            &current["id"],
                            build.depth.pages.saturating_sub(build.depth.wanted),
                        ))
            {
                self.query_filter(cursor, false);
                return;
            }
            self.tree.matches = std::mem::take(&mut matches.items);
            self.tree.match_pages = build.depth.pages.min(build.depth.wanted);
            self.tree.build = None;
            self.paging.list_failure = None;
        } else {
            self.tree.matches.extend(items);
            self.tree.match_pages += 1;
        }
        let more = self.paging.take(&ListPart::Tree(None));
        if more.is_some() {
            self.clear_page_failure(&ListPart::Tree(None));
        }
        self.tree.match_wanted = self.tree.match_pages.max(1);
        self.tree.matches_filter = self.tree.filter;
        self.tree.cursor = cursor;
        self.refresh_page_failures();
        let on_more = current["filter_more"] == true;
        let added = (more.is_some_and(|action| action.select_added) && on_more).then(|| {
            self.rows
                .iter()
                .map(|row| row["id"].clone())
                .collect::<Vec<_>>()
        });
        let focus = current
            .get("id")
            .or(self.tree.selected_id.as_ref())
            .cloned();
        self.render_tree(focus.as_ref());
        if on_more {
            if let Some(index) = added
                .and_then(|old| {
                    super::first_added(old, self.rows.iter().map(|row| row["id"].clone()))
                })
                .or_else(|| self.rows.iter().position(|row| row["filter_more"] == true))
            {
                self.loc.index = index;
            }
        } else if focus.is_none()
            && self.selected()["context"] == true
            && let Some(index) = self
                .rows
                .iter()
                .position(|row| row["id"].is_string() && row["context"] != true)
        {
            self.loc.index = index;
        }
    }
    pub(super) fn tree_page_pending(&self) -> bool {
        self.rows
            .iter()
            .any(|row| crate::tui::picker::page_row(row) && self.tree_page_loading(row))
    }

    pub(in crate::tui) fn tree_page_loading(&self, row: &Value) -> bool {
        self.page_loading(&ListPart::Tree(row.get("page_owner").cloned()))
    }

    pub(super) fn next_tree_page(&mut self, action: PageAction) {
        let branch = if self.tree.filtering() && !self.tree.cursor.is_null() {
            None
        } else if let Some(owner) = self
            .rows
            .get(self.loc.index)
            .map(|row| row.get("page_owner").unwrap_or(&row["parent"]))
            .filter(|owner| self.rows.iter().any(|r| r.get("page_owner") == Some(owner)))
            .cloned()
            .or_else(|| {
                self.rows
                    .iter()
                    .skip(self.loc.index)
                    .chain(&self.rows[..self.loc.index.min(self.rows.len())])
                    .find_map(|row| row.get("page_owner").cloned())
            })
        {
            Some(owner)
        } else {
            if self.browse_error().is_none() {
                self.status = "End of results".into();
            }
            return;
        };
        self.paging.request(ListPart::Tree(branch.clone()), action);
        if self.tree.building()
            || self.list_refresh_pending()
            || self.refresh.interrupted_list.is_some()
        {
            return;
        }
        if let Some(owner) = branch {
            let cursor = self.tree.branches[&owner].next.clone();
            self.query_children(owner, cursor, true);
        } else {
            self.query_filter(self.tree.cursor.clone(), true);
        }
    }
    pub(in crate::tui) fn tree_right(&mut self) -> Result<()> {
        let row = self.selected();
        if crate::tui::picker::page_row(&row) {
            return self.open();
        }
        if self.tree.filtering() {
            self.fold_loaded_tree(true);
            return Ok(());
        }
        if row["has_children"] != true {
            return Ok(());
        }
        let addr = row["id"].clone();
        self.tree.demand.entry(addr.clone()).or_default().expanded = true;
        if let Some(branch) = self.tree.branches.get(&addr) {
            let focus = branch
                .items
                .first()
                .filter(|_| row["expanded"] == true)
                .map(|child| child["id"].clone())
                .unwrap_or(addr);
            self.render_tree(Some(&focus));
        } else if self.tree.build.is_none() && !self.busy() {
            self.query_children(addr, Value::Null, false);
        }
        Ok(())
    }
    pub(in crate::tui) fn tree_left(&mut self) {
        let row = self.selected();
        if self.tree.filtering() {
            self.fold_loaded_tree(false);
        } else if row["expanded"] == true {
            let addr = &row["id"];
            self.tree.demand.entry(addr.clone()).or_default().expanded = false;
            self.render_tree(Some(addr));
        } else if let Some(owner) = row.get("page_owner") {
            if let Some(index) = self.rows.iter().position(|r| r.get("id") == Some(owner)) {
                self.move_selection(index);
            }
        } else if row["parent"].is_string() {
            self.render_tree(Some(&row["parent"]));
        }
    }
    pub(in crate::tui) fn tree_disclosure(&mut self, index: usize) -> Result<()> {
        self.select_row(index);
        self.arrow(self.selected()["expanded"] != true)
    }
}

#[test]
fn tree_left_cancels_branch_activation_immediately() {
    let mut app = crate::tui::tests::ready();
    app.refresh_tree();
    for data in [
        json!({"unavailable":[],"items":[{"id":"A","has_children":true}]}),
        json!({"unavailable":[],"items":[{"id":"B","parent":"A"}],"next_cursor":"next"}),
    ] {
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Ok(crate::tui::tests::tasks_reply(data)));
    }
    app.move_by(isize::MAX);
    app.open().unwrap();
    assert!(
        app.busy()
            && app
                .pending_page_action()
                .is_some_and(|action| action.select_added)
    );
    app.tree_left();
    assert_eq!(app.selected()["id"], "A");
    assert!(!app.pending_page_action().unwrap().select_added);
}

#[cfg(test)]
fn close_and_fail_tree_refresh(app: &mut App) {
    app.close_inspector();
    assert!(app.tree.build.is_some());
    let (id, _) = app.requests.pop().expect("tree refresh");
    app.accept(id, Err(anyhow::anyhow!("Read failed")));
    assert!(app.view_error().is_some());
}

#[test]
fn inspector_receipt_cannot_close_another_projects_root() {
    let mut app = crate::tui::tests::ready();
    let original = app.selected();
    let mut other = original.clone();
    other["project"] = json!("/work/Beta");
    app.start_inspector(other.clone()).unwrap();
    assert_ne!(app.tree.project, app.inspector.as_ref().unwrap().project);
    other["status"] = json!("closed");
    app.inspector_written(other);
    close_and_fail_tree_refresh(&mut app);
    assert_eq!(app.selected(), original);
}

#[test]
fn inspector_receipt_keeps_rejected_child_after_failed_tree_refresh() {
    let mut app = crate::tui::tests::ready();
    app.refresh_tree();
    for data in [
        json!({"unavailable":[],"items":[{"id":"A","has_children":true}]}),
        json!({"unavailable":[],"items":[{"id":"B","parent":"A","status":"in-progress","revision":1}]}),
    ] {
        let (id, _) = app.requests.pop().unwrap();
        app.accept(id, Ok(crate::tui::tests::tasks_reply(data)));
    }
    app.move_by(1);
    app.open().unwrap();
    app.inspector_written(json!({
        "project":app.tree.project,"id":"B","parent":"A","title":"Rejected child",
        "status":"closed","disposition":"rejected","revision":2,"archived":false
    }));
    close_and_fail_tree_refresh(&mut app);
    let child = app.selected();
    assert_eq!(child["id"], "B");
    assert_eq!(child["revision"], 2);
    assert_eq!(
        (&child["status"], &child["disposition"]),
        (&json!("closed"), &json!("rejected"))
    );
    assert!(child.get("state").is_none());
}
