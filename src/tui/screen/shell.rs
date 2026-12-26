use super::*;
use crate::tui::app::{ProjectSegment, REGISTER_ROW_LABEL};
use crate::tui::bindings::{self, Action, Binding};
use crossterm::event::KeyCode;
use std::time::Instant;

const RAIL_WIDTH: u16 = 110;
const ACTIONS_COLUMNS: u16 = 49;
const RAIL_COLUMNS: u16 = 40;
const PROJECT_POPUP_COLUMNS: u16 = 32;
const RECOMMENDED: &str = "Recommended";
const PART_SEPARATOR_MARK: &str = "·";
const PREVIEW_LABEL_COLUMNS: usize = 12;
const MIN_FREE_RAIL_ROWS_FOR_RECENT: u16 = 8;
/// Rows of the totals block under a below-list preview: heading and four counts.
const MIN_BELOW_TOTALS_ROWS: u16 = 5;
const MAX_BELOW_TOTALS_ROWS: u16 = 14;
/// Rows above the totals block that stay free for a filter prompt or the first list row.
const BELOW_TOTALS_LIST_ROWS_KEPT: u16 = 2;
const MAX_RECENT_PAIRS: u16 = 5;
/// Cells of the budget meter in the flow facts.
const BUDGET_METER_CELLS: usize = 10;
/// Terminal height up to which a preview lists few options, and how many it lists there and above.
const COMPACT_PREVIEW_HEIGHT: u16 = 36;
const COMPACT_PREVIEW_OPTIONS: usize = 3;
const TALL_PREVIEW_OPTIONS: usize = 5;
/// Columns a preview option line leaves for its label, bracketed number and mark.
const OPTION_LINE_RESERVED_COLUMNS: u16 = 14;
/// Width of a totals label, so the counts line up.
const TOTALS_LABEL_COLUMNS: usize = 18;
/// Terminal width from which the scope bar shows the project hint.
const PROJECT_HINT_MIN_WIDTH: u16 = 65;
const MAX_PROJECT_TAB_NAME_COLUMNS: u16 = 24;
/// Columns of the tab bar kept free beside the project tabs.
const TAB_BAR_RESERVED_COLUMNS: u16 = 18;
/// Minimum width for an active filter summary.
const MIN_FILTER_CONTROL_COLUMNS: u16 = 8;
/// Smallest terminal that shows a list with a preview or totals below it.
const BELOW_LIST_MIN_WIDTH: u16 = 72;
const BELOW_LIST_MIN_HEIGHT: u16 = 19;
const BROWSE_AREA_MIN_HEIGHT: u16 = 15;
/// Rows of the totals block that replaces an empty workspace list.
const EMPTY_WORKSPACE_TOTALS_ROWS: u16 = 5;
const DECISION_DESCRIPTION_RESERVED_COLUMNS: u16 = 14;
/// Terminal height from which the workspace preview column lists recent events.
const RECENT_EVENTS_MIN_HEIGHT: u16 = 20;
const RECENT_EVENTS_RESERVED_ROWS: u16 = 15;
const MAX_MENU_ROWS: u16 = 10;
const MENU_CHROME_ROWS: u16 = 3;

/// One labelled line of a preview: a single span wraps, several spans are cut with `…`.
struct Fact {
    kind: FactKind,
    label: String,
    spans: Vec<Span<'static>>,
}

/// The facts a single-row preview can lead with; every other fact is `Other`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FactKind {
    Retry,
    Reason,
    Wait,
    Budget,
    Passes,
    Category,
    Time,
    Versions,
    Task,
    Next,
    Path,
    Other,
}

struct Facts<'a> {
    p: &'a Palette,
    rows: Vec<Fact>,
}

impl Facts<'_> {
    fn text(&mut self, label: &str, value: String, role: Role) {
        self.text_as(FactKind::Other, label, value, role);
    }

    fn text_as(&mut self, kind: FactKind, label: &str, value: String, role: Role) {
        if !value.is_empty() {
            let span = styled(value, self.p.style(role));
            self.parts_as(kind, label, vec![span]);
        }
    }

    fn parts(&mut self, label: &str, spans: Vec<Span<'static>>) {
        self.parts_as(FactKind::Other, label, spans);
    }

    fn parts_as(&mut self, kind: FactKind, label: &str, spans: Vec<Span<'static>>) {
        self.rows.push(Fact {
            kind,
            label: label.to_owned(),
            spans,
        });
    }
}

/// `title` cut to `cells`, with no part separator left before the ellipsis.
fn cut_before_separator(title: &str, cells: u16) -> String {
    let cut = tree::summary_line(title, cells);
    let Some(body) = cut.strip_suffix('…') else {
        return cut;
    };
    match body.trim_end().strip_suffix(PART_SEPARATOR_MARK) {
        Some(head) => format!("{} …", head.trim_end()),
        None => cut,
    }
}

/// Cuts `spans` to `width` cells, ending in `…` when anything was dropped.
fn cut_spans(spans: Vec<Span<'static>>, width: usize) -> Vec<Span<'static>> {
    if spans.iter().map(Span::width).sum::<usize>() <= width {
        return spans;
    }
    let mut remaining = width.saturating_sub(1);
    let mut cut = Vec::new();
    for span in spans {
        let used = span.width().min(remaining);
        if used < span.width() {
            let text = tree::summary_line(&format!("{}…", span.content), (used + 1) as u16);
            cut.push(Span::styled(
                format!("{}…", text.trim_end_matches('…')),
                span.style,
            ));
            return cut;
        }
        remaining -= used;
        cut.push(span);
    }
    cut
}

/// Key and label pairs in footer form, ending before the first pair that does not fit.
fn hint_line(
    hints: &[(Binding, &str)],
    width: usize,
    p: &Palette,
) -> (Line<'static>, Vec<(u16, u16, Binding)>) {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut targets = Vec::new();
    let mut used = 0;
    for (binding, label) in hints {
        let separator = if spans.is_empty() { "" } else { SEPARATOR };
        let cells = binding.chord.width() + 1 + label.width();
        let x = used + separator.width();
        if x + cells > width {
            break;
        }
        used = x + cells;
        targets.push((x as u16, cells as u16, *binding));
        if !separator.is_empty() {
            spans.push(styled(separator, p.style(Role::Muted)));
        }
        spans.push(styled(binding.chord, p.style(Role::Accent).bold()));
        spans.push(styled(format!(" {label}"), p.style(Role::Muted)));
    }
    (Line::from(spans), targets)
}

const RIGHT_MARGIN: u16 = 1;
const TAB_GAP: u16 = 2;
const DISCOVERY: [(&str, Command); 2] = [
    ("/ search", Command::Search),
    (": commands", Command::Commands),
];

type Tab = (String, Hit, bool);

fn tabs_width(tabs: &[Tab]) -> usize {
    tabs.iter()
        .map(|(label, _, _)| label.width() + usize::from(TAB_GAP))
        .sum::<usize>()
        .saturating_sub(usize::from(TAB_GAP))
}

const DISCOVERY_WIDTH: usize = 20;

struct ViewBar {
    views: Vec<Tab>,
    segments: Vec<Tab>,
    controls: Vec<Tab>,
    discovery: bool,
}

impl ViewBar {
    fn width(&self) -> usize {
        [
            tabs_width(&self.views),
            tabs_width(&self.segments),
            tabs_width(&self.controls),
            if self.discovery { DISCOVERY_WIDTH } else { 0 },
        ]
        .into_iter()
        .filter(|w| *w > 0)
        .map(|w| w + usize::from(TAB_GAP))
        .sum::<usize>()
        .saturating_sub(usize::from(TAB_GAP))
    }
}

fn band2_layout(app: &App, area_width: u16, now: Timestamp) -> ViewBar {
    use crate::tui::app::{DECISION_SEGMENTS, FlowSegment, PROJECT_SEGMENTS, TASK_SEGMENTS};
    let view = app.top_bar_view();
    let scope = app.loc.project.as_deref();
    let active = match view {
        View::Workspace => 0,
        View::Inbox(_) | View::Decision => 1,
        View::Timeline => 2,
        View::Tree(_) | View::AllTasks(_) => bindings::SECTION_TASKS,
        View::AllFlows(_) => bindings::SECTION_FLOWS,
        _ => bindings::SECTION_FILES,
    };
    let sections = bindings::sections(app);
    let badge = match scope {
        Some(path) if app.project_error(path).is_some() => 0,
        Some(path) => app.project_badge(path),
        None => app.overview.as_ref().map_or(0, |data| data.badge()),
    };
    let view_label = |i, name: &str| {
        if i == 0 && badge > 0 {
            format!("1 {name} {badge}")
        } else {
            format!("{} {name}", i + 1)
        }
    };
    let mut controls = Vec::new();
    let mut filter = None;
    let segments = match app.loc.view {
        _ if app.inspector.is_some() => Vec::new(),
        View::Tree(state) | View::AllTasks(state) => {
            let owner = &app.top_bar_location().owner;
            let filters = crate::tui::app::active_filters(owner);
            if !filters.is_empty() {
                filter = Some(controls.len());
                controls.push((
                    format!("· {}", filters.join(", ")),
                    Hit::Cmd(Command::Navigate(Navigation::TaskFilters)),
                    false,
                ));
                controls.push(("x clear".into(), Hit::Binding(bindings::CLEAR), false));
            }
            TASK_SEGMENTS
                .into_iter()
                .map(|(label, f, cmd)| (label.into(), Hit::Cmd(cmd), state == f))
                .collect()
        }
        View::Inbox(state) => DECISION_SEGMENTS
            .into_iter()
            .map(|(label, f)| {
                (
                    label.into(),
                    Hit::Cmd(Command::Navigate(Navigation::Decisions(f))),
                    state == f,
                )
            })
            .collect(),
        View::AllFlows(state) => FlowSegment::ALL
            .into_iter()
            .enumerate()
            .map(|(i, f)| {
                (
                    workspace::flow_label(app, f),
                    Hit::FlowSegment(i),
                    state == f,
                )
            })
            .collect(),
        View::Projects(state) => PROJECT_SEGMENTS
            .into_iter()
            .map(|(label, f)| {
                (
                    label.into(),
                    Hit::Cmd(Command::Navigate(Navigation::Projects(f))),
                    state == f,
                )
            })
            .collect(),
        View::Timeline => {
            let summary = timeline::view_bar_summary(app);
            controls.push((app.time.label(now, area_width), Hit::Label, false));
            if summary.logs_on {
                controls.push(("· logs on".into(), Hit::Cmd(Command::ToggleLogs), false));
            }
            if let Some(text) = summary.active_filters {
                filter = Some(controls.len());
                controls.push((
                    text,
                    Hit::Cmd(Command::Navigate(Navigation::FilterTimeline)),
                    false,
                ));
            }
            Vec::new()
        }
        _ => Vec::new(),
    };
    let mut bar = ViewBar {
        views: sections
            .iter()
            .enumerate()
            .map(|(i, (name, cmd))| (view_label(i, name), Hit::Cmd(*cmd), i == active))
            .collect(),
        segments,
        controls,
        discovery: true,
    };
    let available = usize::from(area_width.saturating_sub(1 + RIGHT_MARGIN));
    if bar.width() <= available {
        return bar;
    }
    bar.discovery = false;
    if bar.width() <= available {
        return bar;
    }
    if scope.is_none() {
        for (i, name) in [(3, "Tasks"), (4, "Flows"), (5, "Projects")] {
            bar.views[i].0 = view_label(i, name);
        }
    }
    if bar.width() <= available {
        return bar;
    }
    for (i, tab) in bar.views.iter_mut().enumerate() {
        if i != active {
            tab.0.truncate(1);
        }
    }
    if bar.width() <= available {
        return bar;
    }
    let selected_segment = bar.segments.iter().find(|t| t.2).map(|t| t.0.clone());
    if matches!(view, View::AllFlows(_)) {
        for drop_active in [false, true] {
            for (label, _, selected) in &mut bar.segments {
                if (drop_active || !*selected)
                    && let Some((name, _)) = label.split_once(' ')
                {
                    label.truncate(name.len());
                }
            }
            if bar.width() <= available {
                return bar;
            }
        }
    }
    let original_filter = filter.map(|i| bar.controls[i].0.clone());
    let fit_filter = |bar: &mut ViewBar| {
        if let (Some(i), Some(original)) = (filter, &original_filter) {
            bar.controls[i].0.clone_from(original);
            let excess = bar.width().saturating_sub(available);
            let width = original
                .width()
                .saturating_sub(excess)
                .max(MIN_FILTER_CONTROL_COLUMNS.into());
            bar.controls[i].0 = tree::summary_line(original, width as u16);
        }
    };
    fit_filter(&mut bar);
    if bar.width() <= available {
        return bar;
    }
    if let Some(segment) = selected_segment {
        bar.segments = vec![(segment, Hit::CycleSegment, true)];
    }
    fit_filter(&mut bar);
    if bar.width() <= available {
        return bar;
    }
    let prev = sections[(active + sections.len() - 1) % sections.len()].1;
    let next = sections[(active + 1) % sections.len()].1;
    bar.views = vec![
        ("‹".into(), Hit::Cmd(prev), false),
        (bar.views[active].0.clone(), Hit::Cmd(next), true),
        ("›".into(), Hit::Cmd(next), false),
    ];
    fit_filter(&mut bar);
    if bar.width() > available
        && let Some(i) = filter
    {
        bar.controls[i].0 = "· …".into();
    }
    if bar.width() > available
        && matches!(view, View::Timeline)
        && let Some((zone, _, _)) = bar.controls.first_mut()
    {
        *zone = app.time.zone_name(now);
    }
    while bar.width() > available && !bar.controls.is_empty() {
        bar.controls.pop();
    }
    let excess = bar.width().saturating_sub(available);
    if excess > 0
        && let Some((label, _, _)) = bar.segments.first_mut()
    {
        let width = label.width().saturating_sub(excess);
        if width == 0 {
            bar.segments.clear();
        } else {
            *label = tree::summary_line(label, width as u16);
        }
    }
    bar
}

fn view_bar_shows_discovery(app: &App, area_width: u16, now: Timestamp) -> bool {
    band2_layout(app, area_width, now).discovery
}

fn chrome_active(app: &App) -> bool {
    matches!(
        app.top_layer(),
        Layer::Browse | Layer::Task | Layer::Decision | Layer::Detail
    )
}

pub(super) fn top(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    now: Timestamp,
) {
    let mut targets = Vec::new();
    if area.height > 1 {
        scope_bar(frame, app, row_within(area, 0), &mut targets, p);
    }
    let nav = row_within(area, u16::from(area.height > 1));
    frame.render_widget(Block::default().style(p.style(Role::Bar)), nav);
    let bar = band2_layout(app, nav.width, now);
    let mut right = nav.width.saturating_sub(RIGHT_MARGIN);
    if bar.discovery {
        right -= DISCOVERY_WIDTH as u16;
        let mut x = right;
        for (label, cmd) in DISCOVERY {
            let rect = workspace::columns(nav, x, label.width() as u16);
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    styled(&label[..1], p.style(Role::Accent).bold()),
                    styled(&label[1..], p.style(Role::Muted)),
                ])),
                rect,
            );
            let left = rect.x.saturating_sub(1).max(nav.x);
            let right = (rect.right() + 1).min(nav.right());
            targets.push((Rect::new(left, rect.y, right - left, 1), Hit::Cmd(cmd)));
            x += rect.width + TAB_GAP;
        }
        right = right.saturating_sub(TAB_GAP);
    }
    for (tabs, style) in [
        (&bar.controls, TabStyle::Segment),
        (&bar.segments, TabStyle::Segment),
    ] {
        if tabs.is_empty() {
            continue;
        }
        let width = (tabs_width(tabs) as u16).min(right);
        right -= width;
        let slots = tabs
            .iter()
            .map(|(l, hit, active)| (l.as_str(), hit.clone(), *active))
            .collect::<Vec<_>>();
        tab_buttons(
            style,
            TAB_GAP,
            frame,
            workspace::columns(nav, right, width),
            &slots,
            &mut targets,
            p,
        );
        right = right.saturating_sub(TAB_GAP);
    }
    let slots = bar
        .views
        .iter()
        .map(|(l, hit, active)| (l.as_str(), hit.clone(), *active))
        .collect::<Vec<_>>();
    tab_buttons(
        TabStyle::ViewNav,
        TAB_GAP,
        frame,
        workspace::columns(nav, 1, right.saturating_sub(1)),
        &slots,
        &mut targets,
        p,
    );
    if chrome_active(app) {
        hits.extend(targets);
    }
}

fn scope_bar(frame: &mut Frame, app: &App, scope: Rect, hits: &mut Hits, p: &Palette) {
    let background = if p.terminal_theme() {
        Role::Bar
    } else {
        Role::Canvas
    };
    frame.render_widget(Block::default().style(p.style(background)), scope);
    workspace::text(
        frame,
        workspace::columns(scope, 0, 5),
        " Ori ",
        p.style(Role::Text).bold(),
    );
    let mut labels = vec![("All Projects".to_owned(), String::new(), false)];
    for path in &app.projects {
        let error = app.project_error(path).is_some();
        let badge = match (error, app.project_badge(path)) {
            (true, _) => "(!)".into(),
            (false, 0) => String::new(),
            (false, n) => format!("({n})"),
        };
        let name = tree::summary_line(
            app.label(path),
            scope
                .width
                .saturating_sub(9 + badge.width() as u16)
                .min(MAX_PROJECT_TAB_NAME_COLUMNS),
        );
        labels.push((name, badge, error));
    }
    let current = match app.loc.project.as_deref() {
        None => Some(0),
        Some(path) => app.projects.iter().position(|p| p == path).map(|i| i + 1),
    };
    let pinned = 1 + usize::from(app.has_pinned_project());
    let pivot = current.unwrap_or(pinned).max(pinned).min(labels.len());
    let hint = " ⇥ project ";
    let mut show_hint = scope.width >= PROJECT_HINT_MIN_WIDTH;
    let available = |show_hint| {
        usize::from(scope.width.saturating_sub(5)) - if show_hint { hint.width() } else { 0 }
    };
    let width = |labels: &[(String, String, bool)], items: &[(usize, usize)]| -> usize {
        items
            .iter()
            .flat_map(|&(lo, hi)| &labels[lo..hi])
            .map(|(name, badge, _)| name.width() + badge.width() + 3)
            .sum::<usize>()
            .saturating_sub(1)
    };
    let marker = |name: &str, hidden: &[(String, String, bool)]| {
        if hidden.is_empty() {
            String::new()
        } else if hidden.iter().any(|l| l.2) {
            format!("{name}(!)")
        } else {
            name.into()
        }
    };
    let all = [(0, labels.len())];
    let mut pin_start = 0;
    let mut pin_end = pinned;
    let (mut lo, mut hi) = (pinned, labels.len());
    if width(&labels, &all) > available(show_hint) {
        labels[0].0 = "All".into();
        if width(&labels, &all) > available(show_hint) {
            (lo, hi) = (pivot, (pivot + 1).min(labels.len()));
            let cost = |labels: &[(String, String, bool)], pin_start, pin_end, lo, hi| {
                let overflow = |hidden: &[(String, String, bool)]| {
                    if hidden.is_empty() {
                        0
                    } else if hidden.iter().any(|label| label.2) {
                        6
                    } else {
                        3
                    }
                };
                let left = if pin_start < pin_end {
                    overflow(&labels[..pin_start]) + overflow(&labels[pin_end..lo])
                } else {
                    overflow(&labels[..lo])
                };
                width(labels, &[(pin_start, pin_end), (lo, hi)]) + left + overflow(&labels[hi..])
            };
            labels[0].0 = "All Projects".into();
            if cost(&labels, 0, pinned, lo, hi) > available(show_hint) {
                labels[0].0 = "All".into();
            }
            if cost(&labels, 0, pinned, lo, hi) > available(show_hint) {
                show_hint = false;
            }
            if cost(&labels, 0, pinned, lo, hi) > available(show_hint) && current != Some(0) {
                pin_start = 1;
            }
            if cost(&labels, pin_start, pinned, lo, hi) > available(show_hint) && current != Some(1)
            {
                pin_end = pin_start.max(usize::from(current == Some(0)));
            }
            loop {
                let (left, right) = (
                    lo > pinned
                        && cost(&labels, pin_start, pin_end, lo - 1, hi) <= available(show_hint),
                    hi < labels.len()
                        && cost(&labels, pin_start, pin_end, lo, hi + 1) <= available(show_hint),
                );
                if left && (!right || pivot - lo < hi - pivot) {
                    lo -= 1;
                } else if right {
                    hi += 1;
                } else {
                    break;
                }
            }
        }
    }
    let mut x = 5;
    let limit = scope.width - if show_hint { hint.width() as u16 } else { 0 };
    let (before_pinned, left) = if pin_start < pin_end {
        (
            marker("+L", &labels[..pin_start]),
            marker("+L", &labels[pin_end..lo]),
        )
    } else {
        (String::new(), marker("+L", &labels[..lo]))
    };
    let right = marker("+R", &labels[hi..]);
    let draw_marker = |frame: &mut Frame, hits: &mut Hits, x: &mut u16, label: &str| {
        if label.is_empty() {
            return;
        }
        let rect = workspace::columns(
            scope,
            *x,
            (label.width() as u16).min(limit.saturating_sub(*x)),
        );
        if rect.is_empty() {
            return;
        }
        workspace::text(
            frame,
            rect,
            label,
            p.style(if label.ends_with(')') {
                Role::Failure
            } else {
                Role::Muted
            }),
        );
        let left = rect.x.saturating_sub(1).max(scope.x);
        let right = (rect.right() + 1).min(scope.x + limit);
        hits.push((Rect::new(left, rect.y, right - left, 1), Hit::Projects));
        *x += rect.width + 1;
    };
    for (group, overflow) in [(pin_start..pin_end, &before_pinned), (lo..hi, &left)] {
        draw_marker(frame, hits, &mut x, overflow);
        for i in group.clone() {
            let (name, badge, error) = &labels[i];
            let right_space = if Some(i) == current && !right.is_empty() {
                right.width() as u16 + 1
            } else {
                0
            };
            let room = limit.saturating_sub(x + right_space);
            if room < 3 {
                break;
            }
            let name = tree::summary_line(name, room.saturating_sub(badge.width() as u16 + 2));
            let cell = workspace::columns(scope, x, (name.width() + badge.width() + 2) as u16);
            let active = current == Some(i);
            let edge = if active {
                p.style(Role::Accent).bold()
            } else {
                p.style(Role::Muted)
            };
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    styled(if active { "[" } else { " " }, edge),
                    styled(name, if *error { p.style(Role::Failure) } else { edge }),
                    styled(
                        badge.clone(),
                        p.style(if *error { Role::Failure } else { Role::Needs }),
                    ),
                    styled(if active { "]" } else { " " }, edge),
                ])),
                cell,
            );
            let gap =
                u16::from(i + 1 < group.end || (group.end == pinned && left.is_empty() && lo < hi));
            hits.push((
                workspace::columns(scope, x, cell.width + gap),
                Hit::Scope(i),
            ));
            x += cell.width + 1;
        }
    }
    draw_marker(frame, hits, &mut x, &right);
    if show_hint {
        let rect = workspace::columns(scope, limit, hint.width() as u16);
        workspace::text(frame, rect, hint, p.style(Role::Muted));
        hits.push((rect, Hit::Scope((current.unwrap_or(0) + 1) % labels.len())));
    }
}

pub(super) fn record_header(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
) {
    if area.is_empty() {
        return;
    }
    if let Some(task) = &app.inspector {
        let mut labels = task
            .tabs()
            .into_iter()
            .map(|tab| (tab, task.tab_label(tab)))
            .collect::<Vec<_>>();
        if labels
            .iter()
            .map(|(_, label)| label.width() + 2)
            .sum::<usize>()
            .saturating_sub(2)
            > usize::from(area.width.saturating_sub(TAB_BAR_RESERVED_COLUMNS))
        {
            for (tab, label) in &mut labels {
                *label = tab.label().to_owned();
            }
        }
        let tabs = labels
            .iter()
            .map(|(tab, label)| {
                (
                    label.as_str(),
                    Hit::Inspector(crate::tui::app::InspectorAction::Tab(*tab)),
                    *tab == task.tab,
                )
            })
            .collect::<Vec<_>>();
        let desired = tabs
            .iter()
            .map(|(label, _, _)| label.width() + 2)
            .sum::<usize>()
            .saturating_sub(2);
        let width = (desired as u16).min(area.width.saturating_sub(TAB_BAR_RESERVED_COLUMNS));
        let title = format!(
            " ┌ TASK {} · {} · {}",
            task_label(&task.record),
            revision_label(&task.record["revision"]),
            app.label(&task.project)
        );
        let left = area.width.saturating_sub(width + 1 + RIGHT_MARGIN);
        workspace::text(
            frame,
            workspace::columns(area, 0, left),
            &cut_before_separator(&title, left),
            p.style(Role::Accent),
        );
        let mut targets = Vec::new();
        tab_buttons(
            TabStyle::Inspector,
            2,
            frame,
            workspace::columns(area, left + 1, width),
            &tabs,
            &mut targets,
            p,
        );
        if chrome_active(app) {
            hits.extend(targets);
        }
    } else if app.on_decision_card() {
        let title = format!(
            " ┌ DECISION {} · {} · {}",
            task_label(&app.loc.owner),
            app.loc
                .project
                .as_deref()
                .map_or("", |path| app.label(path)),
            revision_label(&app.loc.owner["revision"])
        );
        workspace::text(frame, area, &title, p.style(Role::Accent));
    }
}

fn hint_label(app: &App, binding: Binding) -> std::borrow::Cow<'static, str> {
    if binding.action == Action::ToggleDetails {
        return if app.details_visible {
            "hide details"
        } else {
            "show details"
        }
        .into();
    }
    if binding.action == Action::Run(Command::Owner) {
        if app.on_decision_card()
            && let Some(owner) = app.loc.owner["parent"].as_str()
        {
            return format!("open {owner}").into();
        }
        let file = app
            .inspector
            .as_ref()
            .and_then(|task| task.file.as_ref())
            .map(|file| &file.row)
            .or_else(|| (app.loc.view == View::File).then_some(&app.loc.owner));
        if let Some(owner) = file.and_then(|row| row["task_id"].as_str()) {
            return format!("open {owner}").into();
        }
    }
    if binding.action == Action::Run(Command::Owner)
        && let Some(owner) = app
            .inspector
            .as_ref()
            .filter(|task| task.tab == crate::tui::app::TaskTab::Flow && task.file.is_none())
            .and_then(crate::tui::app::Inspector::budget_root)
    {
        return format!("open {owner}").into();
    }
    if binding.action == Action::Open
        && let Some(result) = &app.move_result
    {
        return format!("open {}", result.id).into();
    }
    if binding.action == Action::Submit
        && let Mode::Form(form) = &app.mode
        && form.is_write(TaskWrite::Move)
    {
        let count = form.task.as_ref().expect("move form").branch.len().max(1);
        return format!("move {}", crate::vocabulary::counted(count as u64, "task")).into();
    }
    binding.label.into()
}

fn hint_width(app: &App, hints: &[Binding]) -> usize {
    hints
        .iter()
        .map(|&binding| binding.chord.width() + 1 + hint_label(app, binding).width())
        .sum::<usize>()
        + hints.len().saturating_sub(1) * SEPARATOR.width()
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum HintPriority {
    Secondary,
    Layer,
    Navigation,
    Discover,
    Retry,
    Keys,
    Primary,
    Escape,
}

fn hint_priority(binding: Binding) -> HintPriority {
    if binding.key == KeyCode::Esc {
        return HintPriority::Escape;
    }
    if (binding.key == KeyCode::Enter && binding.action != Action::Newline)
        || binding.action == Action::Submit
    {
        return HintPriority::Primary;
    }
    match binding.action {
        Action::Run(Command::Help) => HintPriority::Keys,
        Action::Run(Command::Refresh) => HintPriority::Retry,
        Action::Run(Command::Search | Command::Commands) => HintPriority::Discover,
        Action::Move(_) if matches!(binding.label, "scroll" | "navigate") => {
            HintPriority::Navigation
        }
        Action::Move(_)
        | Action::Tab(-1)
        | Action::Segment(_)
        | Action::Run(
            Command::Answer
            | Command::Navigate(Navigation::Projects(_) | Navigation::Register)
            | Command::Note
            | Command::AppendLog,
        )
        | Action::Menu(bindings::TaskAction::Edit) => HintPriority::Secondary,
        Action::Tab(1) if binding.label == "next project" => HintPriority::Secondary,
        Action::Tab(1) if matches!(binding.label, "next tab" | "filters") => {
            HintPriority::Navigation
        }
        Action::ClearFilter | Action::Arrow(_) => HintPriority::Navigation,
        _ => HintPriority::Layer,
    }
}

fn fit_hints(app: &App, mut hints: Vec<Binding>, width: usize) -> Vec<Binding> {
    while hint_width(app, &hints) > width {
        let Some((index, _)) = hints.iter().enumerate().rev().min_by_key(|(_, binding)| {
            (
                hint_priority(**binding),
                binding.action == Action::ToggleDetails,
            )
        }) else {
            break;
        };
        hints.remove(index);
    }
    hints
}

pub(super) fn footer(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    (now, instant): (Timestamp, Instant),
    tree_status: Option<&str>,
) {
    frame.render_widget(Block::default().style(p.style(Role::Bar)), area);
    if let Some(toast) = &app.toast
        && instant < toast.expires
        && !matches!(app.top_layer(), Layer::Discard | Layer::RemoveLink)
    {
        frame.render_widget(
            Paragraph::new(styled(
                format!(" ✓ {}", clean(&toast.text).replace(['\n', '\t'], " ")),
                p.style(Role::Success),
            )),
            area,
        );
        return;
    }
    let option_status =
        (app.top_layer() == Layer::Decision && !app.decision_expanded && !app.rows.is_empty())
            .then(|| format!("option {} of {}", app.loc.index + 1, app.rows.len()));
    let search_status = (app.top_layer() == Layer::Search).then(|| {
        let results = &app.search.as_ref().expect("search layer").results;
        if results.len() == 0 {
            String::new()
        } else {
            match results.len() {
                1 => "1 match".to_owned(),
                count => format!("{count} matches"),
            }
        }
    });
    let status = if let Some(prompt) = app.prompt.as_deref() {
        prompt
    } else if app.loc.view == View::File {
        ""
    } else if let Some(status) = search_status.as_deref() {
        status
    } else if app.top_layer() == Layer::Task
        && let Some(marker) = tree_status
    {
        marker
    } else if app.error
        || matches!(
            app.top_layer(),
            Layer::Task
                | Layer::Discard
                | Layer::Form
                | Layer::Commands
                | Layer::MoveResult
                | Layer::Review
                | Layer::RemoveLink
                | Layer::Keys
                | Layer::Actions
        )
    {
        ""
    } else {
        option_status
            .as_deref()
            .or(tree_status)
            .unwrap_or(app.status.as_str())
    };
    let unavailable = app.unavailable_projects();
    let unavailable = (app.loc.project.is_none()
        && unavailable > 0
        && !app.unavailable_line_applies()
        && matches!(
            app.top_layer(),
            Layer::Browse | Layer::Projects | Layer::Unavailable
        ))
    .then(|| unavailable_title(unavailable));
    let mut status = clean(status).replace(['\n', '\t'], " ");
    if let Some(title) = &unavailable
        && !status.contains(title)
    {
        if !status.is_empty() {
            status.push_str(SEPARATOR);
        }
        status.push_str(title);
    }
    let terminal = frame.area();
    let content_height = terminal
        .height
        .saturating_sub(if is_short(terminal) { 2 } else { 3 });
    let show_details_hint = details_fit(terminal.width, content_height);
    let mut all = bindings::hints_for(
        app,
        !view_bar_shows_discovery(app, terminal.width, now),
        show_details_hint,
    );
    if area.width < NARROW_WIDTH
        && matches!(app.loc.view, View::Tree(_))
        && let Some(clear) = all.iter_mut().find(|b| b.action == Action::ClearFilter)
    {
        clear.label = "clear";
    }

    let hint_capacity = usize::from(area.width).saturating_sub(1);
    if app.top_layer() == Layer::Review && hint_width(app, &all[..2]) > hint_capacity {
        all[1].label = "back";
    }
    let required = all
        .iter()
        .copied()
        .filter(|&hint| hint_priority(hint) > HintPriority::Navigation)
        .collect::<Vec<_>>();
    let fits = |status: &str| hint_width(app, &required) + status.width() + 2 <= hint_capacity;
    if !fits(&status) {
        status = unavailable.unwrap_or_default();
    }
    let status_width = status.width();
    let status_space = if status_width > 0 && status_width + 2 <= hint_capacity {
        status_width + 2
    } else {
        0
    };
    let hints = fit_hints(app, all, hint_capacity - status_space);
    let mut text = vec![Span::raw(" ")];
    let mut x = area.x + 1;
    for (i, hint) in hints.into_iter().enumerate() {
        if i > 0 {
            text.push(styled(SEPARATOR, p.style(Role::Muted)));
            x += SEPARATOR.width() as u16;
        }
        let label = hint_label(app, hint);
        let width = (hint.chord.width() + 1 + label.width()) as u16;
        if x.saturating_add(width) > area.right() {
            break;
        }
        text.push(styled(hint.chord, p.style(Role::Accent)).bold());
        text.push(styled(format!(" {label}"), p.style(Role::Muted)));
        hits.push((Rect::new(x, area.y, width, 1), Hit::Binding(hint)));
        x += width;
    }
    frame.render_widget(Paragraph::new(Line::from(text)), area);
    if status_space > 0 {
        let width = status_width as u16 + 1;
        let cell = Rect::new(area.right() - width, area.y, width, 1);
        frame.render_widget(Paragraph::new(styled(status, p.style(Role::Muted))), cell);
    }
}

fn divider(frame: &mut Frame, area: Rect, p: &Palette) {
    for y in 0..area.height {
        frame.render_widget(
            Paragraph::new(styled("│", p.style(Role::Faint))),
            row_within(area, y),
        );
    }
}

fn details_fit(width: u16, content_height: u16) -> bool {
    if width >= RAIL_WIDTH {
        content_height >= BROWSE_AREA_MIN_HEIGHT
    } else {
        width >= BELOW_LIST_MIN_WIDTH && content_height >= BELOW_LIST_MIN_HEIGHT
    }
}

pub(super) fn browse_area(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    now: Timestamp,
) -> (Rect, Option<Rect>) {
    if !app.details_visible || app.projects.is_empty() || !details_fit(area.width, area.height) {
        return (area, None);
    }
    if area.width < RAIL_WIDTH {
        if app.rows.is_empty() && app.loc.view == View::Workspace && app.overview.is_some() {
            let [list, status] = Layout::vertical([
                Constraint::Min(1),
                Constraint::Length(EMPTY_WORKSPACE_TOTALS_ROWS),
            ])
            .areas(area);
            p.fill(frame.buffer_mut(), status);
            scope_status(frame, app, status, p, false, 0);
            return (list, None);
        }
        if !app.rows.is_empty() {
            let [list, preview] = Layout::vertical([
                Constraint::Min(1),
                Constraint::Length(BELOW_PREVIEW_MIN_ROWS),
            ])
            .areas(area);
            return (list, Some(preview));
        }
        return (area, None);
    }
    let [main, rule, rail] = Layout::horizontal([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(RAIL_COLUMNS),
    ])
    .areas(area);
    p.fill(frame.buffer_mut(), rail);
    divider(frame, rule, p);
    previews(frame, app, rail, hits, p, now);
    (main, None)
}

fn projects(frame: &mut Frame, app: &App, area: Rect, hits: &mut Hits, p: &Palette) {
    const FIRST_PROJECT: u16 = 5;
    let selection = DrawContext::new(p, true);
    let counts = app
        .overview
        .as_ref()
        .map(|overview| &overview.status["counts"]);
    let totals = [
        (
            4,
            "All tasks",
            " open",
            matches!(&app.loc.view, View::AllTasks(_)),
            Command::Navigate(Navigation::WorkspaceTasks),
            counts.and_then(|counts| {
                counts["states"]
                    .as_object()
                    .map(|states| states.values().filter_map(serde_json::Value::as_u64).sum())
                    .or_else(|| counts["open_tasks"].as_u64())
            }),
        ),
        (
            5,
            "All flows",
            "",
            matches!(&app.loc.view, View::AllFlows(_)),
            Command::Navigate(Navigation::WorkspaceFlows),
            app.overview
                .as_ref()
                .map(|overview| overview.flows.len() as u64),
        ),
        (
            6,
            "All projects",
            "",
            matches!(&app.loc.view, View::Projects(_)),
            Command::Navigate(Navigation::Projects(ProjectSegment::Active)),
            app.overview.as_ref().map(|_| app.projects.len() as u64),
        ),
    ];
    for (y, (key, title, suffix, active, command, count)) in totals.into_iter().enumerate() {
        let cell = row_within(area, y as u16);
        if cell.is_empty() {
            break;
        }
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(format!(" {key} "), p.style(Role::Muted)),
                styled(
                    title,
                    if active {
                        p.style(Role::Accent).bold().underlined()
                    } else {
                        p.style(Role::Text)
                    },
                ),
            ])),
            cell,
        );
        if let Some(count) = count {
            let count = format!("{count}{suffix} ");
            frame.render_widget(
                Paragraph::new(styled(count, p.style(Role::Muted))).right_aligned(),
                cell,
            );
        }
        hits.push((cell, Hit::Cmd(command)));
    }
    let unavailable = app.unavailable_projects();
    if unavailable > 0 {
        frame.render_widget(
            Paragraph::new(styled(
                format!(" {}", unavailable_title(unavailable)),
                p.style(Role::Failure),
            )),
            row_within(area, totals.len() as u16),
        );
    }
    if !app.projects.is_empty() {
        frame.render_widget(
            Paragraph::new(styled(" Projects", p.style(Role::Text)).bold()),
            row_within(area, FIRST_PROJECT - 1),
        );
    }
    let visible = app.visible_projects();
    let context = app
        .focused_project()
        .and_then(|index| app.projects.get(index))
        .or(app.loc.project.as_ref())
        .and_then(|path| app.project_error(path));
    let error_lines = context.map(|context| {
        let message = context["message"]
            .as_str()
            .expect("project read error message");
        let fix = context["fix"].as_str().expect("project read error fix");
        Paragraph::new(format!("{message}\n{fix}\nr retry"))
            .style(p.style(Role::Failure))
            .wrap(Wrap { trim: true })
    });
    let selected = app.focused_project().or_else(|| {
        app.loc
            .project
            .as_ref()
            .and_then(|project| app.projects.iter().position(|path| path == project))
    });
    let register_focused = selected == Some(app.projects.len());
    let top = if register_focused {
        visible.len().saturating_sub(1)
    } else {
        visible
            .iter()
            .position(|index| Some(*index) == selected)
            .unwrap_or(0)
    };
    let error_height = error_lines.as_ref().map_or(0, |widget| {
        (widget.line_count(area.width) as u16).min(area.height.saturating_sub(FIRST_PROJECT + 2))
    });
    let register_rows = if area.height <= FIRST_PROJECT + 2 {
        1
    } else {
        2
    };
    let capacity = area
        .height
        .saturating_sub(FIRST_PROJECT + error_height + register_rows);
    let shown = range(top, visible.len(), capacity);
    if shown.len() < visible.len() {
        let hidden = visible.len() - shown.len();
        frame.render_widget(
            Paragraph::new(styled(format!(" {hidden} more "), p.style(Role::Muted)))
                .right_aligned(),
            row_within(area, FIRST_PROJECT - 1),
        );
    }
    let register_y =
        (FIRST_PROJECT + shown.len() as u16 + register_rows - 1).min(area.height.saturating_sub(1));
    for (y, index) in shown.enumerate() {
        let index = visible[index];
        let path = &app.projects[index];
        let error = app.project_error(path);
        let name = app.label(path);
        let key = app.distinct_key(path);
        let count = app
            .overview
            .as_ref()
            .and_then(|overview| {
                overview
                    .projects()
                    .iter()
                    .find(|row| row["project"] == *path)
            })
            .and_then(|row| row["open_decisions"].as_u64())
            .filter(|count| *count != 0)
            .map_or_else(String::new, |count| format!(" {count}"));
        let count = if count.is_empty() {
            count
        } else {
            format!("{count} ")
        };
        let available = area
            .width
            .saturating_sub((count.width() + 1 + 2 * usize::from(error.is_some())) as u16);
        let label = if key.is_empty() {
            tree::summary_line(name, available)
        } else {
            let capacity = available.saturating_sub(1);
            let key_width =
                (key.width() as u16).min(capacity - (name.width() as u16).min(capacity / 2));
            let key = tree::summary_line(key, key_width);
            let name = tree::summary_line(name, capacity.saturating_sub(key.width() as u16));
            format!("{key} {name}")
        };
        let cell = row_within(area, FIRST_PROJECT + y as u16);
        let (prefix, name) = if key.is_empty() {
            ("", label.as_str())
        } else {
            label.split_once(' ').unwrap_or(("", &label))
        };
        let role = if error.is_some() {
            Role::Failure
        } else {
            Role::Text
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(
                    if error.is_some() {
                        format!(" ! {prefix}")
                    } else {
                        format!(" {prefix}")
                    },
                    p.style(if error.is_some() {
                        Role::Failure
                    } else {
                        Role::Muted
                    }),
                ),
                styled(
                    if prefix.is_empty() {
                        name.to_owned()
                    } else {
                        format!(" {name}")
                    },
                    if app.loc.project.as_ref() == Some(path) {
                        p.style(Role::Accent).bold().underlined()
                    } else {
                        p.style(role)
                    },
                ),
            ])),
            cell,
        );
        frame.render_widget(
            Paragraph::new(styled(count, p.style(Role::Needs)).bold()).right_aligned(),
            cell,
        );
        selection.select(
            frame.buffer_mut(),
            cell,
            app.focused_project() == Some(index),
        );
        hits.push((cell, Hit::Project(path.clone())));
    }
    if let Some(widget) = error_lines {
        let y = area.bottom().saturating_sub(error_height + 1);
        frame.render_widget(
            widget,
            Rect::new(area.x + 1, y, area.width.saturating_sub(1), error_height),
        );
    }
    if area.height > FIRST_PROJECT {
        let cell = row_within(area, register_y);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(" R", p.style(Role::Text)).bold(),
                styled(format!(" {REGISTER_ROW_LABEL}"), p.style(Role::Muted)),
            ])),
            cell,
        );
        selection.select(frame.buffer_mut(), cell, register_focused);
        hits.push((cell, Hit::Cmd(Command::Navigate(Navigation::Register))));
    }
}

/// Everything a preview shows, before layout.
struct PreviewContent {
    heading: String,
    title: String,
    facts: Vec<Fact>,
    hints: Vec<(Binding, &'static str)>,
    options: Option<String>,
    flow: bool,
}

pub(super) fn revision_label(revision: &serde_json::Value) -> String {
    revision.as_u64().map_or("r—".into(), |n| format!("r{n}"))
}

/// What one preview view contributes besides its facts.
struct ViewPreview {
    heading: String,
    title: String,
    hints: Vec<(Binding, &'static str)>,
    options: Option<String>,
}

impl ViewPreview {
    fn new(heading: String, title: String) -> Self {
        Self {
            heading,
            title,
            hints: Vec::new(),
            options: None,
        }
    }
}

/// The selection and surroundings every preview view reads.
#[derive(Clone, Copy)]
struct PreviewInput<'a> {
    app: &'a App,
    overview: &'a crate::tui::service::Overview,
    width: u16,
    height: u16,
    value_width: u16,
    p: &'a Palette,
    now: Timestamp,
    row: &'a serde_json::Value,
    detail: &'a serde_json::Value,
    project: Option<&'a str>,
}

fn show(item: &serde_json::Value, field: &str) -> String {
    item[field].as_str().unwrap_or_default().to_owned()
}

fn preview_content(
    app: &App,
    overview: &crate::tui::service::Overview,
    width: u16,
    height: u16,
    value_width: u16,
    p: &Palette,
    now: Timestamp,
) -> PreviewContent {
    let row = app.selected();
    let detail = app.selected_preview();
    let input = PreviewInput {
        app,
        overview,
        width,
        height,
        value_width,
        p,
        now,
        row: &row,
        detail,
        project: row["project"].as_str().or(app.loc.project.as_deref()),
    };
    let flow = row["state"].is_string()
        && row["task_id"].is_string()
        && (matches!(app.loc.view, View::AllFlows(_)) || row["queue"] == "waiting");
    let mut facts = Facts {
        p,
        rows: Vec::new(),
    };
    let view = if row.is_null() {
        ViewPreview::new("PREVIEW".into(), "No selection".into())
    } else if row[crate::tui::app::REGISTER_ROW_FIELD] == true {
        ViewPreview::new("PREVIEW".into(), REGISTER_ROW_LABEL.into())
    } else if matches!(app.loc.view, View::Projects(_)) {
        project_preview(&input, &mut facts)
    } else if app.loc.view == View::ProjectFiles {
        file_preview(&input, &mut facts)
    } else if app.loc.view == View::Timeline {
        event_preview(&input, &mut facts)
    } else if flow {
        flow_preview(&input, &mut facts)
    } else {
        task_preview(&input, &mut facts)
    };
    if let Some(error) = detail["error"].as_str() {
        facts.rows.insert(
            0,
            Fact {
                kind: FactKind::Retry,
                label: "retry".into(),
                spans: vec![styled(format!("r retry · {error}"), p.style(Role::Failure))],
            },
        );
    }
    PreviewContent {
        heading: view.heading,
        title: view.title,
        facts: facts.rows,
        hints: view.hints,
        options: view.options,
        flow,
    }
}

fn project_preview(input: &PreviewInput, facts: &mut Facts) -> ViewPreview {
    let PreviewInput {
        app,
        overview,
        row,
        project,
        ..
    } = *input;
    let active_flows = |path: &str| overview.active_flows(Some(path)).count();
    let path = project.unwrap_or_else(|| row.as_str().unwrap_or(""));
    let name = app.label(path);
    let key = app.project_keys.get(path).map_or("", String::as_str);
    if row["error"].is_object() {
        facts.text("error", show(&row["error"], "message"), Role::Failure);
        facts.text_as(
            FactKind::Retry,
            "retry",
            show(&row["error"], "fix"),
            Role::Muted,
        );
    } else {
        for (label, field, role) in [
            ("open roots", "open_tasks", Role::Text),
            ("decisions", "open_decisions", Role::Needs),
            ("blocked", "blocked", Role::Failure),
        ] {
            let count = row[field].as_u64().expect("project count");
            facts.text(label, count.to_string(), role);
        }
        facts.text("flows", active_flows(path).to_string(), Role::Progress);
    }
    facts.text("path", path.into(), Role::Muted);
    let title = if key.is_empty() {
        name.to_string()
    } else {
        format!("[{key}] {name}")
    };
    ViewPreview::new(format!("PROJECT · {name}"), title)
}

fn file_preview(input: &PreviewInput, facts: &mut Facts) -> ViewPreview {
    let PreviewInput { row, detail, .. } = *input;
    facts.text("storage", task::file_kind_label(row).into(), Role::Text);
    facts.text("revision", revision_label(&row["revision"]), Role::Text);
    if let Some(count) = row["version_count"].as_u64() {
        facts.text_as(
            FactKind::Versions,
            "versions",
            crate::vocabulary::counted(count, "revision"),
            Role::Muted,
        );
    }

    facts.text(
        "size",
        if row["size"].is_u64() {
            workspace::file_size(row)
        } else {
            "—".into()
        },
        Role::Text,
    );
    let owner = task_label(row);
    facts.text_as(
        FactKind::Task,
        "task",
        if owner.is_empty() {
            PROJECT_OWNER.into()
        } else {
            format!("{owner} {}", show(detail, "title"))
        },
        Role::Text,
    );
    facts.text(
        "mime",
        row["mime"]
            .as_str()
            .or(row["media_type"].as_str())
            .unwrap_or("")
            .into(),
        Role::Muted,
    );
    if row["source"] != "stored" {
        facts.text("source", workspace::file_location(row).into(), Role::Muted);
    }
    facts.text("summary", show(row, "summary"), Role::Muted);
    ViewPreview {
        hints: vec![(bindings::ARTIFACT_DETAILS, "details")],
        ..ViewPreview::new(format!("FILE · {}", show(row, "name")), show(row, "name"))
    }
}

fn event_preview(input: &PreviewInput, facts: &mut Facts) -> ViewPreview {
    let PreviewInput {
        app,
        now,
        row,
        project,
        ..
    } = *input;
    if let Some(path) = project {
        facts.text("project", app.label(path).into(), Role::Ident);
    }
    facts.text_as(
        FactKind::Category,
        "category",
        crate::tui::app::event_name(row["type"].as_str().unwrap_or("")).into(),
        Role::Text,
    );
    facts.text_as(
        FactKind::Time,
        "time",
        format!(
            "{} ({})",
            app.time.clock(&show(row, "recorded_at")),
            super::super::time::relative(&show(row, "recorded_at"), now)
        ),
        Role::Muted,
    );
    facts.text("revision", revision_label(&row["revision"]), Role::Muted);
    facts.text(
        "",
        timeline::extra(row, app).unwrap_or_default(),
        Role::Text,
    );
    let owner = task_label(row);
    let action = crate::tui::app::timeline_action(row);
    ViewPreview::new(
        format!(
            "EVENT · {}",
            if owner.is_empty() {
                PROJECT_OWNER
            } else {
                &owner
            }
        ),
        format!(
            "{} {}",
            crate::tui::app::author_label(crate::tui::app::event_author(row)),
            action.strip_suffix(" on").unwrap_or(&action)
        ),
    )
}

fn flow_preview(input: &PreviewInput, facts: &mut Facts) -> ViewPreview {
    let PreviewInput {
        app,
        p,
        now,
        row,
        detail,
        project,
        ..
    } = *input;
    let status = &detail["flow"];
    let mut state = workspace::flow_badge_spans(app, p, row["state"].as_str().unwrap_or(""));
    state.push(styled(
        format!(" ({})", revision_label(&row["revision"])),
        p.style(Role::Muted),
    ));
    facts.parts("state", state);
    let budget = if status["budget"].is_object() {
        &status["budget"]
    } else {
        &row["budget"]
    };
    if budget["used"].is_u64() {
        let mut spans = if budget["cap"].is_u64() {
            let mut bar = meter_spans(budget, BUDGET_METER_CELLS, p);
            bar.push(styled(" ", p.style(Role::Text)));
            bar
        } else {
            Vec::new()
        };
        spans.push(styled(
            budget["used"].to_string(),
            p.style(Role::Text).bold(),
        ));
        spans.push(styled(
            format!(
                "/{}r",
                budget["cap"]
                    .as_u64()
                    .map_or_else(|| "∞".into(), |cap| cap.to_string())
            ),
            p.style(Role::Muted),
        ));
        facts.parts_as(FactKind::Budget, "budget", spans);
    } else if let Some(root) = row["budget_root"].as_str() {
        facts.text_as(
            FactKind::Budget,
            "budget",
            format!("shared with {root}"),
            Role::Muted,
        );
    }
    if let Some(deadline) = budget["deadline"].as_str().and_then(|at| app.time.day(at)) {
        facts.text(
            "deadline",
            crate::tui::time::LocalTime::due_date(deadline),
            Role::Muted,
        );
    }
    if let Some(passes) = status["open_passes"].as_array() {
        facts.text_as(
            FactKind::Passes,
            "passes",
            format!("{} open", passes.len()),
            Role::Text,
        );
    } else if detail.is_null() {
        facts.text_as(FactKind::Passes, "passes", "Loading…".into(), Role::Muted);
    }
    let source = if status.is_object() { status } else { row };
    let wait = [source, row]
        .into_iter()
        .map(|item| &item["wait"])
        .find(|wait| wait["key"].is_string());
    if let Some(wait) = wait {
        let reason = show(wait, "reason");
        let reason = if reason.is_empty() {
            reason
        } else {
            format!(" — {reason}")
        };
        facts.text_as(
            FactKind::Wait,
            "wait",
            format!("await: {}{reason}", show(wait, "key")),
            Role::Needs,
        );
    }
    for (kind, field) in [
        (FactKind::Other, "checkpoint"),
        (FactKind::Next, "next"),
        (FactKind::Other, "outcome"),
    ] {
        facts.text_as(kind, field, show(source, field), Role::Muted);
    }
    if let Some(path) = project {
        facts.text("project", app.label(path).into(), Role::Ident);
    }
    ViewPreview {
        hints: vec![
            (bindings::OPEN_FLOW, "open flow tab"),
            (bindings::WORK_ACTIONS, "actions"),
        ],
        ..ViewPreview::new(
            format!("FLOW · {}", task_label(row)),
            row_title(row, Some(now)),
        )
    }
}

fn task_preview(input: &PreviewInput, facts: &mut Facts) -> ViewPreview {
    let PreviewInput {
        app,
        overview,
        width,
        height,
        value_width,
        p,
        now,
        row,
        detail,
        project,
    } = *input;
    let mut hints: Vec<(Binding, &'static str)> = Vec::new();
    let mut options_line = None;
    let field = |key: &str| {
        detail[key]
            .as_str()
            .or(row[key].as_str())
            .unwrap_or("")
            .to_owned()
    };
    let state = crate::vocabulary::display_status(row).unwrap_or("");
    let kind = crate::vocabulary::kind_label(row["type"].as_str().unwrap_or(""));
    let mut status = vec![styled(
        crate::vocabulary::status_label(state),
        p.style(status_role(state)),
    )];
    if !kind.is_empty() {
        status.push(styled(format!(" · {kind}"), p.style(Role::Muted)));
    }
    facts.parts("status", status);
    if let Some(path) = project {
        facts.text("project", app.label(path).into(), Role::Ident);
    }
    let path_record = if detail["ancestors"].is_array() {
        detail
    } else {
        row
    };
    let context = overview::context_path(app, path_record, false, value_width);
    facts.text_as(FactKind::Path, "path", context, Role::Muted);
    if let Some(asker) = row["asker"]["agent"]
        .as_str()
        .or(detail["asker"]["agent"].as_str())
    {
        facts.parts(
            "asked by",
            vec![
                styled(asker.to_owned(), p.actor_style(&row["asker"])),
                styled(
                    format!(
                        " · {}",
                        super::super::time::relative(row["created_at"].as_str().unwrap_or(""), now)
                    ),
                    p.style(Role::Muted),
                ),
            ],
        );
    }
    facts.text("assignee", field("assignee"), Role::Text);
    let tags = detail.get("tags").unwrap_or(&row["tags"]);
    facts.text("tags", crate::tui::app::tag_text(tags), Role::Ident);
    if detail["needs_input"] == true || row["needs_input"] == true {
        facts.text("needs input", "Yes".into(), Role::Needs);
    }
    let severity = field("severity");
    if !severity.is_empty() {
        facts.parts(
            "severity",
            vec![styled(
                super::overview::severity_label(&severity),
                p.severity_style(&severity),
            )],
        );
    }
    if detail["blocking"] == true || row["blocking"] == true {
        facts.text("blocking", "Yes".into(), Role::Failure);
    }
    facts.text_as(FactKind::Reason, "reason", field("reason"), Role::Failure);
    let description = field("desc");
    let description = if row["type"] == "decision" {
        tree::summary_line(
            &description,
            width.saturating_sub(DECISION_DESCRIPTION_RESERVED_COLUMNS),
        )
    } else {
        description
    };
    facts.text("description", description, Role::Text);
    facts.text_as(FactKind::Next, "next", field("next"), Role::Text);
    let progress = tree::progress_spans(row, p, false);
    if !progress.is_empty() {
        facts.parts("progress", progress);
    }
    if let Some(state) = row["flow_state"].as_str() {
        let mut flow = workspace::flow_badge_spans(app, p, state);
        if let Some(budget) = overview
            .flows
            .iter()
            .find(|flow| flow["project"].as_str() == project && flow["task_id"] == row["id"])
            .map(|flow| &flow["budget"])
            .filter(|budget| budget["used"].is_u64())
        {
            flow.push(styled(
                format!(
                    " {}/{}r",
                    budget["used"],
                    budget["cap"]
                        .as_u64()
                        .map_or_else(|| "∞".into(), |cap| cap.to_string())
                ),
                p.style(Role::Muted),
            ));
        }
        facts.parts("flow", flow);
        if let Some(key) = row["wait_key"].as_str() {
            facts.text_as(FactKind::Wait, "wait", format!("await: {key}"), Role::Needs);
        }
    }
    if let Some(count) = detail["decisions"].as_u64().filter(|count| *count > 0) {
        facts.text(
            "decisions",
            format!("{count} open in this branch"),
            Role::Needs,
        );
    }
    if row["type"] == "decision" {
        if row["resolution"] == "answered" {
            facts.text("answer", field("answer"), Role::Success);
            hints = vec![(bindings::REOPEN, "reopen")];
        } else if let Some(options) = detail["options"]
            .as_array()
            .or_else(|| row["options"].as_array())
        {
            let total = options.len().max(overview::option_count(row));
            let shown = options.len().min(if height <= COMPACT_PREVIEW_HEIGHT {
                COMPACT_PREVIEW_OPTIONS
            } else {
                TALL_PREVIEW_OPTIONS
            });
            options_line = Some(
                options
                    .iter()
                    .enumerate()
                    .map(|(index, opt)| format!("{} {}", index + 1, opt.as_str().unwrap_or("")))
                    .collect::<Vec<_>>()
                    .join(SEPARATOR),
            );
            for (index, opt) in options.iter().take(shown).enumerate() {
                let text = opt.as_str().unwrap_or("");
                let mark = if index == 0 {
                    format!("  {RECOMMENDED}")
                } else {
                    String::new()
                };
                let room = width.saturating_sub(OPTION_LINE_RESERVED_COLUMNS + mark.width() as u16);
                facts.text(
                    &format!("[{}]", index + 1),
                    format!("{}{mark}", tree::summary_line(text, room)),
                    Role::Text,
                );
            }
            if total > shown {
                facts.text(
                    "",
                    format!("{} more options · enter open", total - shown),
                    Role::Muted,
                );
            }
            if app.connection_notice().is_none() {
                hints = vec![
                    (bindings::OPEN, "choose"),
                    (bindings::WRITE_ANSWER, "write"),
                ];
            }
        }
    } else {
        hints = vec![
            (bindings::OPEN, "open"),
            (bindings::WORK_ACTIONS, "actions"),
        ];
    }
    if detail.is_null() && row["id"].is_string() {
        facts.text("", "Loading selected task…".into(), Role::Muted);
    }
    ViewPreview {
        hints,
        options: options_line,
        ..ViewPreview::new(
            format!("PREVIEW · {}", task_label(row)),
            row_title(row, Some(now)),
        )
    }
}

fn previews(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    now: Timestamp,
) {
    let Some(overview) = app.overview.as_ref() else {
        return;
    };
    let row = app.selected();
    let recent = app.loc.view == View::Workspace && area.height >= RECENT_EVENTS_MIN_HEIGHT;
    let recent_count = if recent {
        usize::from(area.height.saturating_sub(RECENT_EVENTS_RESERVED_ROWS) / 2)
            .min(usize::from(MAX_RECENT_PAIRS))
    } else {
        0
    };
    if row.is_null() && app.loc.view == View::Workspace {
        scope_status(frame, app, area, p, recent, recent_count);
        return;
    }
    let body_width = area.width.saturating_sub(2);
    let left = (PREVIEW_LABEL_COLUMNS as u16).min(body_width / 2);
    let value_width = body_width.saturating_sub(left).max(1);
    let content = preview_content(app, overview, area.width, area.height, value_width, p, now);
    workspace::section_heading(frame, row_within(area, 0), &content.heading, p);
    let reserve = 5 + if recent {
        1 + (recent_count as u16) * 2
    } else {
        0
    };
    let mut preview_area = Rect::new(
        area.x,
        area.y + 1,
        area.width,
        area.height.saturating_sub(1 + reserve),
    );
    let box_widget = Block::default()
        .borders(Borders::ALL)
        .border_style(p.style(Role::Faint))
        .style(p.boxed());
    let body = box_widget.inner(preview_area);
    let title = tree::summary_line(&content.title, body.width.saturating_mul(2));
    let mut lines = help_label_lines(&clean(&title), usize::from(body.width.max(1)))
        .into_iter()
        .map(|text| Line::from(styled(text, p.style(Role::Text).bold())))
        .collect::<Vec<_>>();
    let label_columns = PREVIEW_LABEL_COLUMNS.min(usize::from(body.width / 2));
    for fact in content.facts {
        let left = if fact.label.is_empty() {
            0
        } else {
            label_columns
        };
        let label = if fact.label.is_empty() {
            String::new()
        } else {
            format!("{} ", tree::summary_line(&fact.label, (left - 1) as u16))
        };
        let label = format!("{label:<left$}");
        let value_width = usize::from(body.width).saturating_sub(left).max(1);
        if let [span] = fact.spans.as_slice() {
            let indent = " ".repeat(left);
            let mut wrapped = help_label_lines(&clean(&span.content), value_width);
            if fact.label == "tags" && wrapped.len() > 2 {
                wrapped.truncate(2);
                wrapped[1].push('…');
                wrapped[1] = tree::summary_line(&wrapped[1], value_width as u16);
            }
            for (index, text) in wrapped.into_iter().enumerate() {
                let mut spans = vec![styled(
                    if index == 0 {
                        label.clone()
                    } else {
                        indent.clone()
                    },
                    p.style(Role::Muted),
                )];
                if fact.label == "tags" {
                    spans.extend(task::tag_spans(&text, p));
                } else {
                    spans.push(styled(text, span.style));
                }
                lines.push(Line::from(spans));
            }
        } else {
            let mut spans = vec![styled(label, p.style(Role::Muted))];
            spans.extend(cut_spans(fact.spans, value_width));
            lines.push(Line::from(spans));
        }
    }
    let hint_index = lines.len();
    let (hint, targets) = hint_line(&content.hints, usize::from(body.width), p);
    if !targets.is_empty() {
        lines.push(hint);
    }
    preview_area.height = preview_area.height.min(lines.len() as u16 + 2);
    let body = box_widget.inner(preview_area);
    frame.render_widget(box_widget, preview_area);
    frame.render_widget(Paragraph::new(lines), body);
    scope_status(
        frame,
        app,
        workspace::below(area, preview_area.bottom() - area.y),
        p,
        recent,
        recent_count,
    );
    if row.is_null() {
        return;
    }
    let height = if !targets.is_empty() && hint_index < usize::from(body.height) {
        let y = body.y + hint_index as u16;
        hits.extend(targets.into_iter().map(|(x, width, binding)| {
            (Rect::new(body.x + x, y, width, 1), Hit::Binding(binding))
        }));
        y - area.y
    } else {
        preview_area.height + 1
    };
    hits.push((
        Rect::new(area.x, area.y, area.width, height),
        Hit::Preview(app.loc.index),
    ));
}

/// Rows a preview shows below the list: a heading, the title and one row per fact.
pub(super) const BELOW_PREVIEW_MIN_ROWS: u16 = 3;

/// The fact that stands alone when the preview has a single fact row, by priority.
fn leading_fact(content: &PreviewContent, view: &View) -> Option<(String, Vec<Span<'static>>)> {
    let by_kind = |kind: FactKind| content.facts.iter().find(|fact| fact.kind == kind);
    let single = |fact: &Fact| (fact.label.clone(), fact.spans.clone());
    if let Some(fact) = by_kind(FactKind::Retry) {
        return Some(single(fact));
    }
    if let Some(options) = &content.options {
        return Some(("options".into(), vec![Span::raw(options.clone())]));
    }
    if let Some(fact) = by_kind(FactKind::Reason) {
        return Some(single(fact));
    }
    if content.flow {
        if let Some(fact) = by_kind(FactKind::Wait) {
            return Some(single(fact));
        }
        if let Some(fact) = by_kind(FactKind::Budget).or_else(|| by_kind(FactKind::Passes)) {
            return Some(single(fact));
        }
    }
    if *view == View::Timeline {
        let category = by_kind(FactKind::Category)?;
        let mut spans = category.spans.clone();
        if let Some(time) = by_kind(FactKind::Time) {
            spans.push(Span::raw(SEPARATOR));
            spans.extend(time.spans.clone());
        }
        return Some(("category".into(), spans));
    }
    if *view == View::ProjectFiles
        && let Some(fact) = by_kind(FactKind::Versions).or_else(|| by_kind(FactKind::Task))
    {
        return Some(single(fact));
    }
    by_kind(FactKind::Next)
        .or_else(|| by_kind(FactKind::Path))
        .or_else(|| content.facts.first())
        .map(single)
}

/// Draws the preview below a narrow list: three rows, growing into the rows the list leaves free.
pub(super) fn below_preview(
    frame: &mut Frame,
    app: &App,
    pane: Rect,
    list: Rect,
    hits: &mut Hits,
    p: &Palette,
    now: Timestamp,
) {
    let Some(overview) = app.overview.as_ref() else {
        return;
    };
    let value_width = pane
        .width
        .saturating_sub(1 + PREVIEW_LABEL_COLUMNS as u16 + 1)
        .max(1);
    let content = preview_content(app, overview, pane.width, pane.height, value_width, p, now);
    let painted = hits
        .iter()
        .map(|(rect, _)| *rect)
        .filter(|rect| rect.intersects(list))
        .map(|rect| rect.bottom())
        .max()
        .unwrap_or(list.y);
    let free = list.bottom().saturating_sub(painted);
    let extra = free
        .saturating_sub(1)
        .min(content.facts.len().saturating_sub(1) as u16);
    let preview_height = BELOW_PREVIEW_MIN_ROWS + extra;
    let spare = free
        .saturating_sub(1 + extra + BELOW_TOTALS_LIST_ROWS_KEPT)
        .min(MAX_BELOW_TOTALS_ROWS);
    let totals_height = if spare >= MIN_BELOW_TOTALS_ROWS {
        spare
    } else {
        0
    };
    let height = preview_height + totals_height;
    let rect = Rect::new(pane.x, pane.bottom() - height, pane.width, height);
    let height = preview_height;
    frame.render_widget(ratatui::widgets::Clear, rect);
    p.fill(frame.buffer_mut(), rect);
    workspace::section_heading(frame, row_within(rect, 0), &content.heading, p);
    workspace::text(
        frame,
        row_within(rect, 1),
        &format!(" {}", content.title),
        p.style(Role::Text).bold(),
    );
    let width = usize::from(rect.width).saturating_sub(1);
    let lead = leading_fact(&content, &app.loc.view);
    let mut facts = Vec::new();
    if extra == 0 {
        facts.extend(lead);
    } else {
        let lead_label = lead.as_ref().map(|(label, _)| label.clone());
        facts.extend(lead);
        for fact in &content.facts {
            if lead_label.as_ref() != Some(&fact.label) {
                facts.push((fact.label.clone(), fact.spans.clone()));
            }
        }
    }
    for (offset, (label, mut spans)) in facts.into_iter().take(usize::from(height - 2)).enumerate()
    {
        if label == "tags" {
            spans = spans
                .iter()
                .flat_map(|span| task::tag_spans(&span.content, p))
                .collect();
        }
        let mut line = vec![styled(
            format!(
                " {:<width$}",
                tree::summary_line(&label, (PREVIEW_LABEL_COLUMNS - 1) as u16),
                width = PREVIEW_LABEL_COLUMNS
            ),
            p.style(Role::Muted),
        )];
        let used = line[0].width();
        line.extend(cut_spans(spans, width.saturating_sub(used)));
        frame.render_widget(
            Paragraph::new(Line::from(line)),
            row_within(rect, 2 + offset as u16),
        );
    }
    if totals_height > 0 {
        let totals = Rect::new(rect.x, rect.y + preview_height, rect.width, totals_height);
        scope_status(frame, app, totals, p, false, 0);
    }
    if !app.selected().is_null() {
        hits.push((rect, Hit::Preview(app.loc.index)));
    }
}

fn scope_status(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    p: &Palette,
    recent: bool,
    recent_count: usize,
) {
    let overview = app.overview.as_ref().expect("overview status");
    let scope = app.loc.project.as_deref();
    let counts = scope
        .and_then(|path| {
            overview
                .projects()
                .iter()
                .find(|item| item["project"] == path)
        })
        .or_else(|| scope.is_none().then_some(&overview.status["counts"]));
    let mut y = 0;
    let scope_name = scope.map_or("WORKSPACE".into(), |path| app.label(path).to_uppercase());
    workspace::section_heading(
        frame,
        row_within(area, y),
        &format!("{scope_name} STATUS"),
        p,
    );
    y += 1;
    if let Some(counts) = counts.filter(|counts| counts["error"].is_null()) {
        for (glyph, name, count, role) in [
            (
                crate::vocabulary::status_glyph("open"),
                "Open decisions",
                counts["open_decisions"]
                    .as_u64()
                    .expect("open decision count"),
                Role::Needs,
            ),
            (
                crate::vocabulary::status_glyph("blocked"),
                "Blocked tasks",
                counts["blocked"].as_u64().expect("blocked count"),
                Role::Failure,
            ),
            (
                crate::vocabulary::flow_glyph("waiting"),
                "Flows waiting",
                overview.waiting().filter(|r| app.in_scope(r)).count() as u64,
                Role::Needs,
            ),
            (
                crate::vocabulary::flow_glyph("running"),
                "Active flows",
                overview.active_flows(scope).count() as u64,
                Role::Progress,
            ),
        ] {
            workspace::text(
                frame,
                row_within(area, y),
                &format!(
                    " {:<TOTALS_LABEL_COLUMNS$} {count}",
                    format!("{glyph} {name}")
                ),
                p.style(role),
            );
            y += 1;
        }
        let unavailable = app.unavailable_projects();
        if scope.is_none() && unavailable > 0 {
            workspace::text(
                frame,
                row_within(area, y),
                &format!(" ! {}", unavailable_title(unavailable)),
                p.style(Role::Failure),
            );
            y += 1;
        }
    }
    let free = area.bottom().saturating_sub(area.y + y);
    let recent_count = if recent {
        recent_count
    } else if app.loc.view != View::Timeline && free >= MIN_FREE_RAIL_ROWS_FOR_RECENT {
        usize::from(((free - 1) / 2).min(MAX_RECENT_PAIRS))
    } else {
        0
    };
    if recent_count > 0 {
        let status = if scope.is_some() {
            app.project_status()
        } else {
            Some(&overview.status)
        };
        if let Some(events) = status
            .and_then(|data| data["recent"].as_array())
            .filter(|events| !events.is_empty())
        {
            workspace::section_heading(frame, row_within(area, y), "RECENT EVENTS", p);
            y += 1;
            for event in events.iter().take(recent_count) {
                let [clock, activity] =
                    timeline::recent_pair(event, app, area.width, &DrawContext::new(p, false));
                frame.render_widget(Paragraph::new(clock), row_within(area, y));
                frame.render_widget(Paragraph::new(activity), row_within(area, y + 1));
                y += 2;
            }
        }
    }
}

pub(super) fn modal(
    frame: &mut Frame,
    area: Rect,
    width: u16,
    height: u16,
    title: &str,
    right_title: Option<&str>,
    p: &Palette,
) -> Rect {
    let rect = area.centered(
        Constraint::Length(width.min(area.width)),
        Constraint::Length(height.min(area.height)),
    );
    let background = frame.area();
    p.scrim(frame.buffer_mut(), background);
    clear(frame, rect, p);
    let mut panel = Block::default()
        .borders(Borders::ALL)
        .style(p.boxed())
        .border_style(p.style(Role::Accent));
    if !title.is_empty() {
        panel = panel
            .title(format!(" {title} "))
            .title_style(p.style(Role::Accent).bold());
    }
    let inner = panel.inner(rect);
    frame.render_widget(panel, rect);
    if let Some(title) = right_title {
        let width = title.width() as u16;
        if width + 2 < rect.width {
            workspace::text(
                frame,
                Rect::new(rect.right() - width - 1, rect.y, width, 1),
                title,
                p.boxed().patch(p.style(Role::Muted)),
            );
        }
    }
    inner
}

fn overlay(frame: &mut Frame, area: Rect, left: bool, p: &Palette) -> Rect {
    clear(frame, area, p);
    let rule = Rect::new(
        if left { area.x } else { area.right() - 1 },
        area.y,
        1,
        area.height,
    );
    divider(frame, rule, p);
    let mut inside = workspace::columns(area, u16::from(left), area.width - 1);
    if left && area.height > 1 {
        inside.height -= 1;
        frame.render_widget(
            Paragraph::new(styled(
                format!("└{}", "─".repeat(inside.width.into())),
                p.style(Role::Faint),
            )),
            row_within(area, inside.height),
        );
    }
    frame.buffer_mut().set_style(inside, p.boxed());
    workspace::columns(inside, 1, inside.width.saturating_sub(2))
}

pub(super) fn popup(frame: &mut Frame, app: &App, area: Rect, hits: &mut Hits, p: &Palette) {
    hits.clear();
    let width = area.width.min(PROJECT_POPUP_COLUMNS);
    let menu = Rect::new(area.x, area.y, width, area.height);
    let menu = overlay(frame, menu, false, p);
    projects(frame, app, menu, hits, p);
}

pub(super) fn commands(frame: &mut Frame, app: &App, area: Rect, hits: &mut Hits, p: &Palette) {
    let menu = app.commands.as_ref().expect("commands layer");
    hits.clear();
    frame.render_widget(
        Paragraph::new(editor_window(&menu.editor, area.width, p.style(Role::Text))),
        row_within(area, 0),
    );
    let selected = DrawContext::new(p, true);
    let labels = menu.labels();
    let visible = range(
        menu.selected,
        labels.len(),
        area.height
            .saturating_sub(MENU_CHROME_ROWS)
            .min(MAX_MENU_ROWS),
    );
    if labels.len() == 0 {
        workspace::text(
            frame,
            row_within(area, 2),
            " No matching commands",
            p.style(Role::Muted),
        );
    }
    for (offset, (index, label)) in labels
        .enumerate()
        .take(visible.end)
        .skip(visible.start)
        .enumerate()
    {
        let line = row_within(area, 2 + offset as u16);
        workspace::text(
            frame,
            line,
            &format!(
                "  {}",
                tree::summary_line(label, line.width.saturating_sub(2))
            ),
            p.style(Role::Text),
        );
        selected.select(frame.buffer_mut(), line, index == menu.selected);
        hits.push((line, Hit::Command(index)));
    }
    if let Some(error) = &menu.error {
        workspace::text(
            frame,
            row_within(area, area.height.saturating_sub(1)),
            error,
            p.style(Role::Failure),
        );
    }
}

pub(super) fn actions(frame: &mut Frame, app: &App, area: Rect, hits: &mut Hits, p: &Palette) {
    hits.clear();
    let width = area.width.saturating_sub(2).min(ACTIONS_COLUMNS);
    if let Some(choices) = app.link_choices() {
        let height = (choices.links.len() as u16 + 3).min(area.height);
        let panel = modal(frame, area, width, height, "Remove link", None, p);
        let owner = &choices.owner["id"];
        let id = owner.as_str().expect("link owner");
        let line = super::form::line;
        line(
            frame,
            row_within(panel, 0),
            &format!(" Remove a link from {id}"),
            Role::Text,
            p,
        );
        let selection = DrawContext::new(p, true);
        for (offset, index) in super::range(
            choices.selected,
            choices.links.len(),
            panel.height.saturating_sub(1),
        )
        .enumerate()
        {
            let cell = row_within(panel, offset as u16 + 1);
            let copy = crate::tui::form::link_text(&choices.links[index], owner);
            line(frame, cell, &format!(" {copy}"), Role::Text, p);
            selection.select(frame.buffer_mut(), cell, index == choices.selected);
            hits.push((cell, Hit::LinkChoice(index)));
        }
        return;
    }
    let items = bindings::action_items(app);
    let has_separator = items
        .iter()
        .any(|(binding, _)| binding.action == Action::Menu(crate::tui::bindings::TaskAction::Move));
    let height = (items.len() as u16 + 2 + u16::from(has_separator)).min(area.height);
    let panel = modal(frame, area, width, height, "Actions", None, p);
    let width = panel.width;
    let selected = app.action_selection();
    let separator = has_separator && usize::from(panel.height) > items.len();
    let visible = range(selected, items.len(), panel.height);

    let selection = DrawContext::new(p, true);
    let mut y = 0;
    for index in visible {
        let (binding, disabled) = &items[index];
        if separator && binding.action == Action::Menu(crate::tui::bindings::TaskAction::Move) {
            frame.render_widget(
                Paragraph::new(styled("─".repeat(width.into()), p.style(Role::Muted))),
                row_within(panel, y),
            );
            y += 1;
        }
        let cell = row_within(panel, y);
        let label = tree::summary_line(disabled.unwrap_or(binding.label), width.saturating_sub(4));
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(format!(" {}  ", binding.chord), p.style(Role::Text)).bold(),
                styled(
                    label,
                    p.style(if disabled.is_some() {
                        Role::Muted
                    } else {
                        Role::Text
                    }),
                ),
            ])),
            cell,
        );
        selection.select(frame.buffer_mut(), cell, selected == index);
        if !cell.is_empty() {
            hits.push((cell, Hit::Menu(index)));
        }
        y += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(spans: &[Span<'static>]) -> String {
        spans.iter().map(|span| span.content.as_ref()).collect()
    }

    #[test]
    fn cut_spans_reserves_the_last_cell_at_a_span_boundary() {
        let width = 17;
        let spans = vec![
            Span::raw("used 12"),
            Span::raw("/50 rounds"),
            Span::raw(" (r7)"),
        ];
        let cut = cut_spans(spans, width);
        let cells = cut.iter().map(Span::width).sum::<usize>();
        assert_eq!(joined(&cut), "used 12/50 round…");
        assert_eq!(cells, 17);

        let cut = cut_spans(vec![Span::raw("a"), Span::raw("b")], 1);
        assert_eq!(joined(&cut), "…");
        assert_eq!(cut.iter().map(Span::width).sum::<usize>(), 1);
    }

    #[test]
    fn an_over_wide_multi_part_fact_is_cut_with_an_ellipsis_within_its_width() {
        let spans = vec![
            Span::raw("used 12"),
            Span::raw("/50 rounds"),
            Span::raw(" (r7)"),
        ];
        let cut = cut_spans(spans.clone(), 14);
        assert_eq!(joined(&cut), "used 12/50 ro…");
        assert_eq!(cut.iter().map(Span::width).sum::<usize>(), 14);
        assert_eq!(joined(&cut_spans(spans, 40)), "used 12/50 rounds (r7)");
    }
}
