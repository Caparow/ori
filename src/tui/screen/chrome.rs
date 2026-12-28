use super::*;
use crate::tui::bindings;
use crate::tui::command::{SECTION_FILES, SECTION_FLOWS, SECTION_TASKS};
use crate::tui::model::FlowSegment;
pub(super) struct TimelineControls {
    pub logs_on: bool,
    pub active_filters: Option<String>,
}

pub(super) const RAIL_WIDTH: u16 = 100;
/// Minimum width for an active filter summary.
const MIN_FILTER_CONTROL_COLUMNS: u16 = 8;
/// Smallest terminal that shows a list with a preview or totals below it.
const BELOW_LIST_MIN_WIDTH: u16 = 72;
const BELOW_LIST_MIN_HEIGHT: u16 = 19;
const BROWSE_AREA_MIN_HEIGHT: u16 = 15;
pub(super) const RIGHT_MARGIN: u16 = 1;
pub(super) const TAB_GAP: u16 = 2;
pub(super) type Tab = (String, Hit, bool);

pub(super) fn tabs_width(tabs: &[Tab]) -> usize {
    tabs.iter()
        .map(|(label, _, _)| label.width() + usize::from(TAB_GAP))
        .sum::<usize>()
        .saturating_sub(usize::from(TAB_GAP))
}

pub(super) fn discovery_width() -> usize {
    bindings::DISCOVERY
        .iter()
        .map(|b| b.chord().width() + 1 + b.label().width())
        .sum::<usize>()
        + usize::from(TAB_GAP)
}

pub(super) struct ViewBar {
    pub(super) views: Vec<Tab>,
    pub(super) segments: Vec<Tab>,
    pub(super) controls: Vec<Tab>,
    pub(super) discovery: bool,
}

impl ViewBar {
    fn width(&self) -> usize {
        [
            tabs_width(&self.views),
            tabs_width(&self.segments),
            tabs_width(&self.controls),
            if self.discovery { discovery_width() } else { 0 },
        ]
        .into_iter()
        .filter(|w| *w > 0)
        .map(|w| w + usize::from(TAB_GAP))
        .sum::<usize>()
        .saturating_sub(usize::from(TAB_GAP))
    }
}

pub(super) fn band2_layout(
    app: &App,
    area_width: u16,
    now: Timestamp,
    summary: impl FnOnce(&App) -> TimelineControls,
) -> ViewBar {
    let mut bar = view_bar(app, area_width, now, summary);
    let cue = bindings::segment_cue();
    if !bar.segments.is_empty()
        && bar.width() + usize::from(TAB_GAP) + cue.width()
            <= usize::from(area_width.saturating_sub(1 + RIGHT_MARGIN))
    {
        bar.segments.push((cue, Hit::CycleSegment, false));
    }
    bar
}

fn flow_label(app: &App, state: FlowSegment) -> String {
    match app
        .overview
        .as_ref()
        .and_then(|overview| overview.flow_count(app.loc.project.as_deref(), state))
    {
        Some(count) => format!("{} {count}", state.label()),
        None => state.label().to_owned(),
    }
}

fn view_bar(
    app: &App,
    area_width: u16,
    now: Timestamp,
    summary: impl FnOnce(&App) -> TimelineControls,
) -> ViewBar {
    use crate::tui::app::{DECISION_SEGMENTS, PROJECT_SEGMENTS, TASK_SEGMENTS, sections};
    let view = app.top_bar_view();
    let scope = app.loc.project.as_deref();
    let active = match view {
        View::Workspace => 0,
        View::Inbox(_) | View::Decision => 1,
        View::Timeline => 2,
        View::Tree(_) | View::AllTasks(_) => SECTION_TASKS,
        View::AllFlows(_) => SECTION_FLOWS,
        _ => SECTION_FILES,
    };
    let sections = sections(app);
    let (attention, open_decisions) = app.scope_counts();
    let view_label = |i, name: &str| {
        let count = match i {
            0 => attention,
            1 => open_decisions,
            _ => 0,
        };
        format!("{} {name}{}", bindings::section_key(i), count_mark(count))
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
                let clear = bindings::clear_hint();
                controls.push((clear.caption(), Hit::Binding(clear), false));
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
            .map(|(i, f)| (flow_label(app, f), Hit::FlowSegment(i), state == f))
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
            let summary = summary(app);
            controls.push((app.time.label(now, area_width), Hit::Label, false));
            if summary.logs_on {
                controls.push((
                    format!("· {} on", bindings::LOGS.label()),
                    Hit::Cmd(bindings::LOGS.command()),
                    false,
                ));
            }
            if let Some(text) = summary.active_filters {
                filter = Some(controls.len());
                controls.push((text, Hit::Cmd(bindings::FILTER_EVENTS.command()), false));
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
        discovery: area_width >= 140,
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
            tab.0 = bindings::section_key(i).to_owned();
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
            bar.controls[i].0 = widgets::summary_line(original, width as u16);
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
            *label = widgets::summary_line(label, width as u16);
        }
    }
    bar
}

pub(super) fn divider(frame: &mut Frame, area: Rect, p: &Palette) {
    for y in 0..area.height {
        frame.render_widget(
            Paragraph::new(styled("│", p.style(Role::Faint))),
            row_within(area, y),
        );
    }
}

pub(super) fn details_fit(width: u16, content_height: u16) -> bool {
    if width >= RAIL_WIDTH {
        content_height >= BROWSE_AREA_MIN_HEIGHT
    } else {
        width >= BELOW_LIST_MIN_WIDTH && content_height >= BELOW_LIST_MIN_HEIGHT
    }
}

pub(super) fn revision_label(revision: &serde_json::Value) -> String {
    revision.as_u64().map_or("r—".into(), |n| format!("r{n}"))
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
            widgets::text(
                frame,
                Rect::new(rect.right() - width - 1, rect.y, width, 1),
                title,
                p.boxed().patch(p.style(Role::Muted)),
            );
        }
    }
    inner
}
