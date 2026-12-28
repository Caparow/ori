use super::service::{Query, Reply};
use crate::operations::into_arguments;
use anyhow::Result;
use serde_json::Value;
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};
pub(super) fn scroll_delta(scroll: u16, delta: isize) -> u16 {
    match delta {
        isize::MIN => 0,
        isize::MAX => u16::MAX,
        delta => scroll.saturating_add_signed(delta as i16),
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PageAction {
    pub select_added: bool,
}

#[derive(Clone, Copy)]
pub(super) struct PageRequest<T, A = PageAction> {
    pub target: T,
    pub action: A,
}

pub(super) type ReadRequest<T> = PageRequest<T, Option<PageAction>>;

impl PageAction {
    pub(super) fn cancel(action: Option<&mut Self>) {
        if let Some(action) = action {
            action.select_added = false;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PageState {
    End,
    More,
    Loading,
}

pub(super) struct ListPage {
    pub position: usize,
    pub loaded: usize,
    pub state: PageState,
    /// Whether the counted rows have an unread page: the `+` of the position.
    pub unread: bool,
}

impl ListPage {
    pub(super) fn for_sections<T>(
        sections: impl IntoIterator<Item = impl AsRef<[T]>>,
        mut index: usize,
        is_more: impl Fn(&T) -> bool,
        more: bool,
        loading: bool,
    ) -> Self {
        for section in sections {
            let rows = section.as_ref();
            if index < rows.len() {
                let unread = rows.last().is_some_and(&is_more);
                let loaded = rows.len() - usize::from(unread);
                return Self {
                    unread,
                    ..Self::new(index, loaded, more, loading)
                };
            }
            index -= rows.len();
        }
        Self::new(0, 0, more, loading)
    }

    pub(super) fn new(index: usize, loaded: usize, more: bool, loading: bool) -> Self {
        let state = if !more {
            PageState::End
        } else if loading {
            PageState::Loading
        } else {
            PageState::More
        };
        Self {
            position: (index + 1).min(loaded),
            loaded,
            state,
            unread: more,
        }
    }
    pub fn more(&self) -> bool {
        self.state != PageState::End
    }
    pub fn loading(&self) -> bool {
        self.state == PageState::Loading
    }
    pub fn label(&self) -> &'static str {
        Self::continuation_label(self.loading())
    }
    pub fn continuation_label(loading: bool) -> &'static str {
        if loading { "Loading…" } else { LOAD_MORE }
    }
}

pub(super) const LOAD_MORE: &str = "Load more";

#[derive(Default)]
pub(super) struct ListViewport {
    pub first: usize,
    new_rows: usize,
    pub(super) returning: Option<Value>,
}

pub(super) struct ListAnchor {
    pub first: usize,
    pub selected: usize,
}

impl ListViewport {
    pub(super) fn clamp(&mut self, len: usize) {
        self.first = self.first.min(len.saturating_sub(1));
    }

    pub fn anchor(&self, selected: usize) -> ListAnchor {
        ListAnchor {
            first: self.first,
            selected,
        }
    }

    pub(super) fn scrolled_first(&self) -> Option<usize> {
        (self.first > 0).then_some(self.first)
    }

    pub(super) fn remap_index(&mut self, len: usize, locate: impl FnOnce(usize) -> Option<usize>) {
        self.first = self.scrolled_first().and_then(locate).unwrap_or(self.first);
        self.clamp(len);
    }

    pub(super) fn record(rows: &[Value], i: usize) -> Option<Value> {
        rows.get(i).filter(|row| !page_row(row)).map(list_identity)
    }

    pub(super) fn remap(&mut self, old: &[Value], rows: &[Value]) {
        let returning = self.returning.take();
        self.remap_index(rows.len(), |i| {
            let key = returning.or_else(|| Self::record(old, i))?;
            rows.iter().position(|row| list_identity(row) == key)
        });
    }

    pub(super) fn refresh(&mut self, old: &[Value], rows: &[Value]) {
        if let Some(first) = self.scrolled_first()
            && !old.is_empty()
        {
            self.new_rows += new_before(old, rows, first);
        }
        self.remap(old, rows);
    }

    pub fn place(&mut self, first: usize) {
        self.first = first;
        if first == 0 {
            self.new_rows = 0;
        }
    }

    pub fn marker(&self, first: usize) -> Option<String> {
        (first > 0 && self.new_rows > 0).then(|| format!("↑ {} new", self.new_rows))
    }
}

pub(super) fn new_before(old: &[Value], rows: &[Value], index: usize) -> usize {
    let known = old.iter().map(list_identity).collect::<HashSet<_>>();
    if let Some(anchor) = ListViewport::record(old, index)
        && let Some(first) = rows.iter().position(|row| list_identity(row) == anchor)
    {
        return rows[..first]
            .iter()
            .filter(|row| !known.contains(&list_identity(row)))
            .count();
    }
    let mut seen = 0;
    let mut added = 0;
    for row in rows {
        if known.contains(&list_identity(row)) {
            if seen == index {
                break;
            }
            seen += 1;
        } else {
            added += 1;
        }
    }
    added
}

pub(super) fn first_added<Id: Eq + std::hash::Hash>(
    old: impl IntoIterator<Item = Id>,
    mut new: impl Iterator<Item = Id>,
) -> Option<usize> {
    let previous: HashSet<_> = old.into_iter().collect();
    new.position(|id| !previous.contains(&id))
}

pub(super) fn replay_index<Id: Eq + std::hash::Hash>(
    old: Vec<Id>,
    selected: usize,
    mut new: impl Iterator<Item = Id>,
) -> Option<usize> {
    if let Some(key) = old.get(selected) {
        new.position(|id| id == *key)
    } else {
        first_added(old, new)
    }
}

pub(super) fn list_identity(row: &Value) -> Value {
    let mut key = serde_json::Map::new();
    for field in [
        "project",
        "id",
        "task_id",
        "event_id",
        "source_id",
        "start_byte",
        "queue",
        "name",
        "edge",
        "option",
        "needs_more",
        "page_owner",
    ] {
        if let Some(value) = row.get(field) {
            key.insert(field.into(), value.clone());
        }
    }
    Value::Object(key)
}

pub fn page_row(row: &Value) -> bool {
    row.get("page_owner").is_some() || row["filter_more"] == true || row["needs_more"].is_number()
}
const DEBOUNCE: Duration = Duration::from_millis(150);

#[derive(Default)]
pub(in crate::tui) struct Picker {
    pub viewport: ListViewport,
    pub cursor: Value,
    pages: usize,
    pub(super) request: Option<PageRequest<u64>>,
    pub(super) due: Option<Instant>,
    empty: usize,
    restart_pending: bool,
    pub error: Option<String>,
    pub unavailable: Vec<String>,
}

impl Picker {
    pub(super) fn first(cursor: Value) -> Self {
        Self {
            cursor,
            pages: 1,
            ..Self::default()
        }
    }
    pub fn edit(&mut self) {
        *self = Self {
            due: Some(Instant::now() + DEBOUNCE),
            ..Self::default()
        };
    }
    pub fn more(&self) -> bool {
        !self.cursor.is_null() || self.error.is_some()
    }
    pub fn select(&mut self, selected: &mut usize, index: usize) {
        if *selected != index {
            PageAction::cancel(self.request.as_mut().map(|r| &mut r.action));
        }
        *selected = index;
    }
    pub fn step(&mut self, selected: &mut usize, count: usize, delta: isize) {
        let last = (count + usize::from(self.more())).saturating_sub(1);
        let index = selected.saturating_add_signed(delta).min(last);
        self.select(selected, index);
    }
    pub fn loaded(&self) -> bool {
        self.pages > 0
    }
    pub fn first_page_pending(&self) -> bool {
        !self.loaded() && (self.due.is_some() || self.request.is_some())
    }
    pub fn page(&self, index: usize, count: usize) -> ListPage {
        ListPage::new(index, count, self.more(), self.request.is_some())
    }
    pub(super) fn query(&self, name: &'static str, mut args: Value) -> Query {
        args["limit"] = crate::tui::service::LIST_LIMIT.into();
        if !self.cursor.is_null() {
            args["cursor"] = self.cursor.clone();
        }
        Query::Continue {
            name,
            args: into_arguments(args),
            pages: self.pages,
        }
    }
    pub(super) fn receive(&mut self, result: Result<Reply>) -> Option<(Vec<Value>, bool)> {
        let result = result.map(|reply| {
            let Reply::Data(mut page) = reply else {
                unreachable!("picker response")
            };
            let rows = page["items"].as_array_mut().expect("picker items");
            let items = std::mem::take(rows);
            let unavailable = crate::tui::service::take_unavailable(&mut page)
                .into_iter()
                .map(|report| {
                    report["project"]
                        .as_str()
                        .expect("unavailable project")
                        .to_owned()
                })
                .collect::<Vec<_>>();
            (page, items, unavailable)
        });
        self.request = None;
        let (mut page, items, unavailable) = match result {
            Ok(data) => data,
            Err(e) => {
                self.error = Some(format!("Could not load choices. {e:#}"));
                return None;
            }
        };
        let replace = self.pages == 0 || page["restarted"] == true;
        if replace {
            self.unavailable.clear();
        }
        for path in unavailable {
            if !self.unavailable.contains(&path) {
                self.unavailable.push(path);
            }
        }
        self.pages = page["pages"]
            .as_u64()
            .map_or(self.pages + 1, |n| n as usize);
        self.cursor = page["next_cursor"].take();
        self.error = None;
        Some((items, replace))
    }
    pub(super) fn restore(
        &mut self,
        old: Option<Vec<Value>>,
        selected: usize,
        rows: Vec<Value>,
        keep_more: bool,
    ) -> usize {
        let count = rows.len();
        let restored = if let Some(old) = old {
            self.viewport.remap_index(rows.len(), |i| {
                let key = old.get(i)?;
                rows.iter().position(|row| row == key)
            });
            replay_index(old, selected, rows.into_iter()).unwrap_or(selected)
        } else {
            selected
        };
        if keep_more {
            count
        } else {
            restored.min((count + usize::from(self.more())).saturating_sub(1))
        }
    }

    pub(super) fn page_update(&mut self, replace: bool, empty: bool) -> (bool, bool) {
        self.restart_pending |= replace;
        let again = empty && self.more() && crate::tui::service::continue_empty(&mut self.empty);
        if !again {
            self.empty = 0;
        }
        let replace = !again && std::mem::take(&mut self.restart_pending);
        (replace, again)
    }
}
