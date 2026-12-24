use super::{App, Pending, View, take_field, unavailable_title};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::HashMap;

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
    restarted: bool,
    more: bool,
    status: String,
}

struct Demand {
    expanded: bool,
    pages_wanted: usize,
}
impl Default for Demand {
    fn default() -> Self {
        Self {
            expanded: false,
            pages_wanted: 1,
        }
    }
}

#[derive(Default)]
struct Position {
    index: usize,
    selected: Option<Value>,
    first: Option<Value>,
}

#[derive(Default)]
pub(crate) struct TaskTree {
    pub(super) project: String,
    pub(super) filter: super::TaskFilter,
    positions: HashMap<super::TaskFilter, Position>,
    selected_id: Option<Value>,
    pub(crate) dirty: bool,
    pub(super) interrupted: bool,
    demand: HashMap<Value, Demand>,
    pub(crate) filters: super::workspace::TaskFilters,
    matches: Vec<Value>,
    matches_filter: super::TaskFilter,
    cursor: Value,
    match_pages: usize,
    match_wanted: usize,
    build: Option<Build>,
    branches_filter: super::TaskFilter,
    branches: HashMap<Value, Branch>,
}
const PAGE: usize = 30;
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
    pub(crate) fn filtering(&self) -> bool {
        self.filters.is_active()
    }
    fn different_segment(&self) -> bool {
        !self.filtering() && self.branches_filter != self.filter
    }

    pub(super) fn cancel_refresh(&mut self) {
        self.build = None;
        self.interrupted = false;
    }

    pub(super) fn interrupt(&mut self) {
        self.build = None;
        self.dirty = true;
        self.interrupted = true;
    }

    fn expanded(&self, row: &Value) -> bool {
        row["has_children"] == true && self.demand.get(&row["id"]).is_some_and(|d| d.expanded)
    }
    fn wants_more(&self, owner: &Value, branch: &Branch) -> bool {
        !branch.next.is_null()
            && self
                .demand
                .get(owner)
                .is_some_and(|d| branch.pages < d.pages_wanted)
    }

    // A missing branch starts at page one. A continuation belongs to this map alone.
    fn next_page(
        &self,
        branches: &HashMap<Value, Branch>,
        owner: &Value,
    ) -> Option<(Value, Value)> {
        let Some(branch) = branches.get(owner) else {
            return Some((owner.clone(), Value::Null));
        };
        if self.wants_more(owner, branch) {
            return Some((owner.clone(), branch.next.clone()));
        }
        branch
            .items
            .iter()
            .filter(|r| self.expanded(r))
            .find_map(|r| self.next_page(branches, &r["id"]))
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
            let title = if self.build.is_some() && self.wants_more(owner, branch) {
                "Loading…"
            } else {
                "Load more"
            };
            rows.push(json!({"page_owner":owner,"depth":depth,"title":title}));
        }
    }
    pub(super) fn update(&mut self, record: &Value) {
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
            for field in ["title", "state", "revision", "archived"] {
                item[field] = record[field].clone();
            }
        }
    }
}

impl App {
    pub(super) fn save_tree_position(&mut self) {
        if self.rows.is_empty() {
            return;
        }
        self.tree.selected_id = self.selected().get("id").cloned();
        self.tree.positions.insert(
            self.tree.filter,
            Position {
                index: self.loc.index,
                selected: self.tree.selected_id.clone(),
                first: self
                    .rows
                    .get(usize::from(self.scroll))
                    .and_then(|r| r.get("id"))
                    .cloned(),
            },
        );
    }

    pub(super) fn show_tree(&mut self, filter: super::TaskFilter, project: String) {
        self.location(View::Tree(filter), Some(project), Value::Null);
    }
    pub(super) fn load_tree(&mut self, filter: super::TaskFilter) {
        let project = self.loc.project.clone().expect("tree project");
        self.tree.build = None;
        if self.tree.project != project {
            let old = std::mem::take(&mut self.tree);
            if !old.project.is_empty() {
                self.tree_states.insert(old.project.clone(), old);
            }
            self.tree = self.tree_states.remove(&project).unwrap_or_default();
            self.tree.project = project;
        }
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
        let first = self
            .rows
            .get(usize::from(self.scroll))
            .and_then(|r| r.get("id"))
            .or_else(|| self.tree.positions.get(&self.tree.filter)?.first.as_ref());
        let mut rows = Vec::new();
        if !self.tree.filtering() {
            if !self.tree.different_segment() {
                self.tree.flatten(&root(), 0, &mut rows);
            }
        } else if self.tree.matches_filter == self.tree.filter {
            rows =
                super::workspace::flatten(self.tree.matches.iter().collect(), &Default::default());
            if !self.tree.cursor.is_null() {
                rows.push(json!({"filter_more":true,"title":"Load more matches"}));
            }
        }
        if (self.scroll > 0 || self.rows.is_empty())
            && let Some(index) = first.and_then(|id| rows.iter().position(|r| &r["id"] == id))
        {
            self.scroll = u16::try_from(index).unwrap_or(u16::MAX);
        }
        self.rows = rows;
        let index = focus.and_then(|addr| self.rows.iter().position(|r| &r["id"] == addr));
        self.loc.index = index
            .unwrap_or(self.loc.index)
            .min(self.rows.len().saturating_sub(1));
        self.status.clear();
    }
    fn query_children(&mut self, owner: Value, cursor: Value) {
        let mut args = json!({"project":self.tree.project,"limit":PAGE,"view":self.tree.filter,"exclude_decisions":true});
        if owner.is_null() {
            args["root"] = json!(true);
        } else {
            args["parent"] = owner.clone();
        }
        let more = !cursor.is_null();
        if more {
            args["cursor"] = cursor;
        }
        self.call(Pending::TreePage { owner, more }, "task_list", args);
    }
    pub(super) fn tree_page(&mut self, owner: Value, more: bool, mut data: Value) -> Result<()> {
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
        let first_new =
            if self.tree.build.is_none() && more && previous.get("page_owner") == Some(&owner) {
                items.first().map(|r| r["id"].clone())
            } else {
                None
            };
        self.tree.demand.entry(owner.clone()).or_default();
        let branches = match &mut self.tree.build {
            Some(build) => &mut build.branches,
            None => &mut self.tree.branches,
        };
        let branch = branches.entry(owner.clone()).or_default();
        if !more {
            *branch = Branch::default();
        }
        branch.items.append(items);
        branch.pages += 1;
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
            self.error = false;
            self.render_tree(first_new.as_ref().or(previous.get("id")));
        }
        if let Some(unavailable) = data["unavailable"]
            .as_array()
            .filter(|rows| !rows.is_empty() && !self.unavailable_line_applies())
        {
            let status = unavailable_title(unavailable.len());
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
        if let Some((owner, cursor)) = self.tree.next_page(branches, &root()) {
            self.query_children(owner, cursor);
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
                                branch
                                    .pages
                                    .saturating_sub(self.tree.demand[owner].pages_wanted),
                            )
                        })
                    {
                        self.query_children(owner.clone(), branch.next.clone());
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
        let Some(build) = self.tree.build.take() else {
            return;
        };
        let previous = self.selected();
        let focus = previous.get("page_owner").and_then(|owner| {
            let old = self.tree.branches.get(owner)?;
            let new = build.branches.get(owner)?;
            if new.pages > old.pages {
                new.items.get(old.items.len())?.get("id").cloned()
            } else {
                None
            }
        });
        let focus = if self.tree.different_segment() {
            self.tree.selected_id.clone()
        } else {
            focus
        };
        self.tree.branches_filter = self.tree.filter;
        self.tree.branches = build.branches;
        for (owner, branch) in &self.tree.branches {
            let demand = self.tree.demand.get_mut(owner).expect("loaded branch");
            demand.pages_wanted = demand.pages_wanted.min(branch.pages);
        }
        self.error = false;
        self.render_tree(focus.as_ref().or(previous.get("id")));
        self.status = build.status;
        if focus.is_none()
            && let Some(owner) = previous.get("page_owner")
            && let Some(index) = self
                .rows
                .iter()
                .position(|r| r.get("page_owner") == Some(owner))
        {
            self.loc.index = index;
        }
    }

    pub(super) fn tree_failed(&mut self, message: &str, stale: bool) {
        let build = self.tree.build.take();
        if build.as_ref().is_some_and(|b| b.background && !b.more) {
            self.refresh.failed_lists.push(self.loc.list_scope());
            return;
        }
        if stale && !build.is_some_and(|b| b.restarted) {
            self.start_tree(false, true);
            return;
        }
        self.tree.dirty = true;
        self.render_tree(None);
        self.error(message);
    }

    pub(crate) fn refresh_tree(&mut self) {
        self.start_tree(false, false);
    }

    pub(super) fn start_tree(&mut self, background: bool, restarted: bool) {
        self.tree.interrupted = false;
        self.tree.dirty = false;
        self.tree.build = Some(Build {
            background,
            restarted,
            ..Build::default()
        });
        if self.tree.filtering() {
            self.query_filter(Value::Null);
        } else {
            self.query_children(root(), Value::Null);
        }
    }

    pub(crate) fn filter_tree(&mut self, filters: impl Into<super::workspace::TaskFilters>) {
        self.tree.filters = filters.into();
        self.loc.owner = self.tree.filters.to_owner();
        self.tree.positions.clear();
        self.tree.selected_id = None;
        self.tree.match_pages = 0;
        self.tree.match_wanted = 1;
        self.tree.cursor = Value::Null;
        self.tree.matches.clear();
        self.loc.index = 0;
        self.scroll = 0;
        self.render_tree(None);
        self.refresh_tree();
    }

    fn query_filter(&mut self, cursor: Value) {
        let mut args = self.tree.filters.arguments();
        args["project"] = json!(self.loc.project);
        args["view"] = json!(self.tree.filter);
        args["limit"] = json!(50);
        args["exclude_decisions"] = json!(true);
        let more = !cursor.is_null();
        if more {
            args["cursor"] = cursor;
        }
        self.call(Pending::TreeFilter(more), "task_list", args);
    }

    fn more_matches(&mut self) {
        self.tree.match_wanted = self.tree.match_pages + 1;
        if let Some(build) = &mut self.tree.build {
            build.more = true;
        } else if !self.pending_overview(self.loc.project.as_deref())
            && !self.refresh.list_needed.contains(&self.loc.list_scope())
        {
            self.query_filter(self.tree.cursor.clone());
        }
    }

    pub(crate) fn filtered_rows(&mut self, mut data: Value) {
        let cursor = take_field(&mut data, "next_cursor");
        let items = super::take_rows(&mut data);
        let current = self.selected();
        if let Some(build) = &mut self.tree.build {
            // A filtered tree has a single stream of pages, with no child branches.
            let matches = build.branches.entry(root()).or_default();
            matches.items.extend(items);
            matches.pages += 1;
            if !cursor.is_null()
                && (matches.pages < self.tree.match_wanted
                    || build.background
                        && displaced(
                            &self.tree.matches,
                            &matches.items,
                            &current["id"],
                            matches.pages.saturating_sub(self.tree.match_wanted),
                        ))
            {
                self.query_filter(cursor);
                return;
            }
            self.tree.matches = std::mem::take(&mut matches.items);
            self.tree.match_pages = matches.pages;
            self.tree.build = None;
        } else {
            self.tree.matches.extend(items);
            self.tree.match_pages += 1;
        }
        self.tree.match_wanted = self.tree.match_wanted.min(self.tree.match_pages);
        self.tree.matches_filter = self.tree.filter;
        self.tree.cursor = cursor;
        self.error = false;
        let focus = current
            .get("id")
            .or(self.tree.selected_id.as_ref())
            .cloned();
        self.render_tree(focus.as_ref());
        if focus.is_none()
            && self.selected()["context"] == true
            && let Some(index) = self
                .rows
                .iter()
                .position(|row| row["id"].is_string() && row["context"] != true)
        {
            self.loc.index = index;
        }
    }
    fn more_children(&mut self, owner: Value) {
        self.tree
            .demand
            .entry(owner.clone())
            .or_default()
            .pages_wanted = self.tree.branches[&owner].pages + 1;
        if let Some(build) = &mut self.tree.build {
            build.more = true;
            self.render_tree(None);
        } else if !self.busy()
            && !self.pending_overview(self.loc.project.as_deref())
            && !self.refresh.list_needed.contains(&self.loc.list_scope())
        {
            self.query_children(owner.clone(), self.tree.branches[&owner].next.clone());
        }
    }
    pub(crate) fn next_tree_page(&mut self) {
        if self.error || self.busy() && self.tree.build.is_none() {
            return;
        }
        if self.tree.filtering() && !self.tree.cursor.is_null() {
            self.more_matches();
        } else if let Some(owner) = self
            .rows
            .iter()
            .skip(self.loc.index)
            .chain(&self.rows[..self.loc.index.min(self.rows.len())])
            .find_map(|row| row.get("page_owner").cloned())
        {
            self.more_children(owner);
        } else {
            self.status = "End of results".into();
        }
    }
    pub(crate) fn tree_right(&mut self) -> Result<()> {
        let row = self.selected();
        if row["filter_more"] == true {
            self.more_matches();
            return Ok(());
        }
        if self.tree.filtering() {
            return Ok(());
        }
        if let Some(owner) = row.get("page_owner") {
            self.more_children(owner.clone());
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
            self.query_children(addr, Value::Null);
        }
        Ok(())
    }
    pub(crate) fn tree_left(&mut self) {
        let row = self.selected();
        if row["expanded"] == true && !self.tree.filtering() {
            let addr = &row["id"];
            self.tree.demand.entry(addr.clone()).or_default().expanded = false;
            self.render_tree(Some(addr));
        } else if let Some(owner) = row.get("page_owner") {
            self.render_tree(Some(owner));
        } else if row["parent"].is_string() {
            self.render_tree(Some(&row["parent"]));
        }
    }
    pub(crate) fn tree_disclosure(&mut self, index: usize) -> Result<()> {
        self.loc.index = index;
        if matches!(self.loc.view, View::AllTasks(_)) {
            self.workspace_fold(self.selected()["expanded"] != true);
            return Ok(());
        }
        if self.tree.filtering() {
            return Ok(());
        }
        if self.selected()["expanded"] == true {
            self.tree_left();
            Ok(())
        } else {
            self.tree_right()
        }
    }
}
