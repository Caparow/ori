use crate::tui::{app::FrameOutcome, command::Command};
use ratatui::layout::Rect;

pub(super) const MIN_MODAL_WIDTH: u16 = 60;
pub(super) const MIN_MODAL_HEIGHT: u16 = 14;
#[derive(Clone)]
pub(in crate::tui) enum Hit {
    Scope(usize),
    Projects,
    CycleSegment,
    Label,
    Preview(usize),
    Cmd(Command),
    Binding(crate::tui::bindings::Binding),
    Command(usize),
    Menu(usize),
    TreeToggle(usize),
    FlowSegment(usize),
    Inspector(crate::tui::app::InspectorAction),
    InspectorIndex(usize),
    Open(usize),
    SearchResult(usize),
    SearchFocus(crate::tui::app::search::Focus),
    Project(String),
    Field(usize),
    MoreParents,
    MoveParent(String),
    Revision(usize),
    LinkChoice(usize),
    ToggleMore,
}
pub(in crate::tui) type Hits = Vec<(Rect, Hit)>;

#[derive(Default)]
pub(super) struct Output {
    pub(super) targets: Hits,
    pub(super) placement: Placement,
    pub(super) outcome: FrameOutcome,
}

#[derive(Default)]
pub(super) struct Placement {
    pub(super) first: Option<usize>,
    pub(super) bottom: u16,
    pub(super) selected: Option<Rect>,
}

impl Placement {
    pub(super) fn row(&mut self, index: usize, rect: Rect) {
        self.first.get_or_insert(index);
        self.bottom = self.bottom.max(rect.bottom());
    }
}

pub(super) const SELECTION_BAR_WIDTH: u16 = 1;

pub(super) const MIN_TASK_TITLE_CELLS: usize = 8;
/// Below this height the scope bar collapses.
pub(super) const SHORT_TERMINAL_HEIGHT: u16 = 16;
/// Below this width the footer uses the short clear hint.
pub(super) const NARROW_WIDTH: u16 = 90;

/// From this width (book T20) rows keep their right-hand fields on the title line.
pub(super) const WIDE_ROW_WIDTH: u16 = 100;

pub(super) fn is_short(area: Rect) -> bool {
    area.height < SHORT_TERMINAL_HEIGHT
}
pub(super) fn fits_modal(area: Rect) -> bool {
    area.width >= MIN_MODAL_WIDTH && area.height >= MIN_MODAL_HEIGHT
}

pub(super) fn grant(left: &mut u16, wanted: u16) -> u16 {
    let rows = wanted.min(*left);
    *left -= rows;
    rows
}

pub(super) fn optional_rows(height: u16, required: u16, wanted: u16) -> u16 {
    wanted.min(height.saturating_sub(required))
}

pub(super) fn take_rows(area: &mut Rect, wanted: u16) -> Rect {
    let height = grant(&mut area.height, wanted);
    let rows = Rect { height, ..*area };
    area.y += height;
    rows
}

pub(super) fn below(mut area: Rect, rows: u16) -> Rect {
    take_rows(&mut area, rows);
    area
}

pub(super) fn row_within(area: Rect, y: u16) -> Rect {
    Rect::new(
        area.x,
        area.y.saturating_add(y.min(area.height)),
        area.width,
        u16::from(y < area.height),
    )
}
pub(super) fn range(index: usize, len: usize, height: u16) -> std::ops::Range<usize> {
    let height = usize::from(height);
    let start = index
        .saturating_sub(height.saturating_sub(1))
        .min(len.saturating_sub(height));
    start..(start + height).min(len)
}
pub(super) fn browse_indent(area: Rect) -> u16 {
    if area.x == 0 { 1 } else { 2 }
}
