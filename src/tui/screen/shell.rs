use super::*;
use crate::tui::app::{ProjectSegment, REGISTER_ROW_LABEL};
use crate::tui::bindings::{self, Action, Binding};
use crossterm::event::KeyCode;
use std::time::Instant;

const RAIL_WIDTH: u16 = 110;
const ACTIONS_COLUMNS: u16 = 49;
const RAIL_COLUMNS: u16 = 40;
const PROJECT_POPUP_COLUMNS: u16 = 32;
const HIDDEN_TABS_COLUMNS: u16 = 8;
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
const PROJECT_TAB_BADGE_COLUMNS: u16 = 3;
/// Columns of the tab bar kept free beside the project tabs.
const TAB_BAR_RESERVED_COLUMNS: u16 = 18;
/// Columns of the sub-bar kept free beside its filter control, per view.
const FILTER_CONTROL_RESERVED_COLUMNS: u16 = 48;
const TIMELINE_FILTER_RESERVED_COLUMNS: u16 = 35;
const SUBBAR_LABEL_RESERVED_COLUMNS: u16 = 25;
const SUBBAR_CONTROL_RESERVED_COLUMNS: u16 = 24;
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
fn hint_line(hints: &[(&str, &str)], width: usize, p: &Palette) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut used = 0;
    for (key, label) in hints {
        let separator = if spans.is_empty() { "" } else { SEPARATOR };
        let needed = separator.width() + key.width() + 1 + label.width();
        if used + needed > width {
            break;
        }
        used += needed;
        if !separator.is_empty() {
            spans.push(styled(separator, p.style(Role::Muted)));
        }
        spans.push(styled(*key, p.style(Role::Accent).bold()));
        spans.push(styled(format!(" {label}"), p.style(Role::Muted)));
    }
    Line::from(spans)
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
    let active = match app.top_bar_view() {
        View::Workspace => 0,
        View::Inbox(_) | View::Decision => 1,
        View::Timeline => 2,
        View::Tree(_) | View::AllTasks(_) => bindings::SECTION_TASKS,
        View::AllFlows(_) => bindings::SECTION_FLOWS,
        _ => bindings::SECTION_FILES,
    };
    let sections = bindings::sections(app);
    let scope_project = app.loc.project.as_deref();
    let (scope, nav, sub) = (
        row_within(area, 0),
        row_within(area, u16::from(area.height > 1)),
        row_within(area, 2),
    );
    if area.height > 1 {
        frame.render_widget(
            Paragraph::new(" Ori ").style(p.style(Role::Canvas).patch(p.style(Role::Text)).bold()),
            scope,
        );
        let hint = if area.width >= PROJECT_HINT_MIN_WIDTH {
            " ⇥ project "
        } else {
            ""
        };
        let available = scope.width.saturating_sub(6 + hint.width() as u16);
        let mut labels = vec![("All Projects".to_owned(), String::new(), false)];
        for path in &app.projects {
            let badge = if app.project_error(path).is_some() {
                "(!)".into()
            } else {
                match app.project_badge(path) {
                    0 => String::new(),
                    n => format!("({n})"),
                }
            };
            let name = tree::summary_line(
                app.label(path),
                available
                    .saturating_sub(badge.width() as u16 + PROJECT_TAB_BADGE_COLUMNS)
                    .min(MAX_PROJECT_TAB_NAME_COLUMNS),
            );
            labels.push((name, badge, app.project_error(path).is_some()));
        }
        let current = match scope_project {
            None => Some(0),
            Some(path) => app.projects.iter().position(|p| p == path).map(|i| i + 1),
        };
        let mut start = current.unwrap_or(0);
        let label_width = |i: usize| labels[i].0.width() + labels[i].1.width() + 2;
        let all_width: usize = (0..labels.len()).map(|i| label_width(i) + 1).sum();
        let available = if all_width <= usize::from(available) + 1 {
            available
        } else {
            available.saturating_sub(HIDDEN_TABS_COLUMNS)
        };
        let mut used = label_width(start) + 1;
        while start > 0 && used + label_width(start - 1) < usize::from(available) {
            start -= 1;
            used += label_width(start) + 1;
        }
        let mut x = 5;
        let mut shown = 0;
        for (i, (name, badge, error)) in labels.iter().enumerate().skip(start) {
            let width = label_width(i) as u16;
            if x + width > available + 5 {
                break;
            }
            shown += 1;
            let rect = workspace::columns(scope, x, width);
            let active = Some(i) == current;
            let edge = if active {
                p.style(Role::Accent).bold()
            } else {
                p.style(Role::Muted)
            };
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    styled(if active { "[" } else { " " }, edge),
                    styled(
                        name.clone(),
                        if *error { p.style(Role::Failure) } else { edge },
                    ),
                    styled(
                        badge.clone(),
                        p.style(if *error { Role::Failure } else { Role::Needs }),
                    ),
                    styled(if active { "]" } else { " " }, edge),
                ])),
                rect,
            );
            targets.push((rect, Hit::Scope(i)));
            x += width + 1;
        }
        let hidden = labels.len() - shown;
        if hidden > 0 {
            let unreadable = labels
                .iter()
                .enumerate()
                .any(|(i, label)| label.2 && !(start..start + shown).contains(&i));
            let marker = format!("+{hidden}{}", if unreadable { "(!)" } else { "" });
            let rect = workspace::columns(scope, x, marker.width() as u16);
            workspace::text(
                frame,
                rect,
                &marker,
                p.style(if unreadable {
                    Role::Failure
                } else {
                    Role::Muted
                }),
            );
        }
        if !hint.is_empty() {
            let rect = workspace::columns(
                scope,
                scope.width - hint.width() as u16,
                hint.width() as u16,
            );
            workspace::text(frame, rect, hint, p.style(Role::Muted));
            targets.push((rect, Hit::Scope((current.unwrap_or(0) + 1) % labels.len())));
        }
        let project = scope_project;
        let name = project.map_or("Workspace", |path| app.label(path));
        let name = tree::summary_line(name, area.width / 4);
        let loaded = if app.next.is_null() { "" } else { "+" };
        let path = project.unwrap_or("");
        let row_count = match app.loc.owner["needs_counts"].as_array() {
            Some(counts) if app.loc.view == View::Workspace => counts
                .iter()
                .map(|count| count.as_u64().expect("needs-you count"))
                .sum::<u64>()
                as usize,
            _ => app.rows.len(),
        };
        let noun = if row_count == 1 && loaded.is_empty() {
            "row"
        } else {
            "rows"
        };
        let unavailable = match app.unavailable_projects() {
            0 => String::new(),
            count if project.is_none() && !app.unavailable_line_applies() => {
                format!("  ·  {}", unavailable_title(count))
            }
            _ => String::new(),
        };
        let rows = if app.loc.view == View::File {
            String::new()
        } else {
            format!("{row_count}{loaded} {noun}{unavailable}  ·  ")
        };
        let title = format!(
            " {} / {}  ·  {rows}{}  {path}",
            name.to_uppercase(),
            sections[active].0.to_uppercase(),
            app.time.label(now, area.width)
        );
        subbar(frame, app, sub, &title, &mut targets, p);
    }
    frame.render_widget(Block::default().style(p.style(Role::Bar)), nav);
    let badge = match scope_project {
        Some(path) if app.project_error(path).is_some() => 0,
        Some(path) => app.project_badge(path),
        None => app.overview.as_ref().map_or(0, |data| data.badge()),
    };
    let compact = area.width < NARROW_WIDTH;
    let labels = sections
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let name = if compact && i == bindings::SECTION_TASKS {
                "Tasks"
            } else if compact && i == bindings::SECTION_FLOWS {
                "Flows"
            } else {
                name
            };
            if i == 0 && badge > 0 {
                format!("1 {name} {badge}")
            } else {
                format!("{} {name}", i + 1)
            }
        })
        .collect::<Vec<_>>();
    let width = labels.iter().map(|label| label.width() + 2).sum::<usize>();
    let slots = sections
        .iter()
        .enumerate()
        .map(|(i, (_, command))| {
            let label = if width > usize::from(area.width) && i != active {
                &labels[i][..1]
            } else {
                labels[i].as_str()
            };
            (label, Hit::Cmd(*command), i == active)
        })
        .collect::<Vec<_>>();
    tab_buttons(
        2,
        frame,
        workspace::columns(nav, 1, nav.width),
        &slots,
        &mut targets,
        p,
    );
    if let Some(port) = app.port {
        let address = format!("ori tui · :{port} ");
        if width + address.width() + 2 <= usize::from(area.width) {
            let columns = address.width() as u16;
            workspace::text(
                frame,
                workspace::columns(nav, nav.width - columns, columns),
                &address,
                p.style(Role::Muted),
            );
        }
    }
    if matches!(
        app.top_layer(),
        Layer::Browse | Layer::Task | Layer::Decision | Layer::Detail
    ) {
        hits.extend(targets);
    }
}

/// Columns kept clear to the right of the top bar's right-aligned group.
const RIGHT_MARGIN: u16 = 1;

fn subbar(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    browse_title: &str,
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
        tab_buttons(
            2,
            frame,
            workspace::columns(area, left + 1, width),
            &tabs,
            hits,
            p,
        );
        return;
    }
    if app.on_decision_card() {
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
        return;
    }
    let mut labels = match app.loc.view {
        View::Inbox(filter) => crate::tui::app::DECISION_SEGMENTS
            .into_iter()
            .map(|(label, state)| {
                (
                    label.to_owned(),
                    Hit::Cmd(Command::Navigate(Navigation::Decisions(state))),
                    filter == state,
                )
            })
            .collect(),
        View::AllFlows(segment) => crate::tui::app::FlowSegment::ALL
            .into_iter()
            .enumerate()
            .map(|(index, state)| {
                (
                    if area.width >= WIDE_ROW_WIDTH {
                        workspace::flow_label(app, state)
                    } else {
                        state.label().to_owned()
                    },
                    Hit::FlowSegment(index),
                    state == segment,
                )
            })
            .collect(),
        View::Projects(segment) => crate::tui::app::PROJECT_SEGMENTS
            .into_iter()
            .map(|(label, state)| {
                (
                    label.to_owned(),
                    Hit::Cmd(Command::Navigate(Navigation::Projects(state))),
                    state == segment,
                )
            })
            .collect(),
        View::Tree(filter) | View::AllTasks(filter) => {
            let mut segments = crate::tui::app::TASK_SEGMENTS
                .into_iter()
                .map(|(label, state, cmd)| (label.to_owned(), Hit::Cmd(cmd), state == filter))
                .collect::<Vec<_>>();
            let label = if app.filters_active() {
                format!(
                    "{} {}",
                    bindings::filter_hint(),
                    crate::tui::app::active_filters(&app.loc.owner).join(", ")
                )
            } else {
                bindings::filter_hint()
            };
            let available = area.width.saturating_sub(FILTER_CONTROL_RESERVED_COLUMNS);
            segments.push((
                tree::summary_line(&label, available.max(MIN_FILTER_CONTROL_COLUMNS)),
                Hit::Cmd(Command::Navigate(Navigation::TaskFilters)),
                false,
            ));
            if app.filters_active()
                && let Some(binding) = bindings::hints(app)
                    .into_iter()
                    .find(|b| b.action == Action::ClearFilter)
            {
                segments.push((
                    bindings::clear_hint(area.width < NARROW_WIDTH),
                    Hit::Binding(binding),
                    false,
                ));
            }
            segments
        }
        View::Timeline => {
            let controls = timeline::subbar_summary(app);
            vec![
                (controls.logs, Hit::Cmd(Command::ToggleLogs), false),
                (
                    tree::summary_line(
                        &controls.filters,
                        area.width.saturating_sub(TIMELINE_FILTER_RESERVED_COLUMNS),
                    ),
                    Hit::Cmd(Command::Navigate(Navigation::FilterTimeline)),
                    false,
                ),
            ]
        }
        _ => Vec::new(),
    };
    if let [(label, _, _)] = labels.as_mut_slice() {
        *label = tree::summary_line(
            label,
            area.width.saturating_sub(SUBBAR_LABEL_RESERVED_COLUMNS),
        );
    }
    let width = labels
        .iter()
        .map(|(label, _, _)| label.width() + 2)
        .sum::<usize>()
        .saturating_sub(2);
    let control_width =
        (width as u16).min(area.width.saturating_sub(SUBBAR_CONTROL_RESERVED_COLUMNS));
    let left = area
        .width
        .saturating_sub(control_width + u16::from(control_width > 0) + RIGHT_MARGIN);
    workspace::text(
        frame,
        workspace::columns(area, 0, left),
        &tree::summary_line(browse_title, left),
        p.style(Role::Muted),
    );
    let tabs = labels
        .iter()
        .map(|(label, hit, selected)| (label.as_str(), hit.clone(), *selected))
        .collect::<Vec<_>>();
    tab_buttons(
        2,
        frame,
        workspace::columns(area, left + 1, control_width),
        &tabs,
        hits,
        p,
    );
}

fn hint_label(app: &App, binding: Binding) -> std::borrow::Cow<'static, str> {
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
        Action::Move(_) if binding.label == "scroll" || binding.label == "navigate" => {
            HintPriority::Navigation
        }
        Action::Move(_)
        | Action::Run(Command::Answer | Command::Navigate(Navigation::Register))
        | Action::Segment(-1)
        | Action::Tab(-1) => HintPriority::Secondary,
        Action::Tab(1) if binding.label == "next field" => HintPriority::Layer,
        Action::ClearFilter | Action::Tab(1) | Action::Segment(1) => HintPriority::Navigation,
        _ => HintPriority::Layer,
    }
}

fn fit_hints(app: &App, mut hints: Vec<Binding>, width: usize) -> Vec<Binding> {
    while hint_width(app, &hints) > width {
        let Some((index, _)) = hints
            .iter()
            .enumerate()
            .rev()
            .min_by_key(|(_, binding)| hint_priority(**binding))
        else {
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
    now: Instant,
    tree_status: Option<&str>,
) {
    frame.render_widget(Block::default().style(p.style(Role::Bar)), area);
    if let Some(toast) = &app.toast
        && now < toast.expires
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
    let mut all = bindings::hints(app);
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
    let status = clean(status).replace(['\n', '\t'], " ");
    let status_width = Span::raw(&status).width();
    let status_space = status_width + 2;
    let status = (!status.is_empty() && hint_width(app, &required) + status_space <= hint_capacity)
        .then_some(status);
    let hints = fit_hints(
        app,
        all,
        hint_capacity - status.as_ref().map_or(0, |_| status_space),
    );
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
    if let Some(status) = status {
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

pub(super) fn browse_area(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    now: Timestamp,
) -> (Rect, Option<Rect>) {
    if app.projects.is_empty() || area.height < BROWSE_AREA_MIN_HEIGHT {
        return (area, None);
    }
    if area.width < RAIL_WIDTH {
        if area.width >= BELOW_LIST_MIN_WIDTH
            && area.height >= BELOW_LIST_MIN_HEIGHT
            && app.rows.is_empty()
            && app.loc.view == View::Workspace
            && app.overview.is_some()
        {
            let [list, status] = Layout::vertical([
                Constraint::Min(1),
                Constraint::Length(EMPTY_WORKSPACE_TOTALS_ROWS),
            ])
            .areas(area);
            p.fill(frame.buffer_mut(), status);
            scope_status(frame, app, status, p, false, 0);
            return (list, None);
        }
        if area.width >= BELOW_LIST_MIN_WIDTH
            && area.height >= BELOW_LIST_MIN_HEIGHT
            && !app.rows.is_empty()
        {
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
    if let Some(hit) = previews(frame, app, rail, p, now) {
        hits.push((hit, Hit::Preview(app.loc.index)));
    }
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
    hints: Vec<(&'static str, &'static str)>,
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
    hints: Vec<(&'static str, &'static str)>,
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
        hints: vec![("enter", "inspect file")],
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
        hints: vec![("enter", "open flow tab"), ("a", "actions")],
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
        p,
        now,
        row,
        detail,
        project,
    } = *input;
    let mut hints: Vec<(&'static str, &'static str)> = Vec::new();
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
    let context = overview::context_path(app, row, false, width.saturating_sub(2));
    facts.text("path", context, Role::Muted);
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
            hints = vec![("R", "reopen")];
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
                    format!("{} more options · enter inspect", total - shown),
                    Role::Muted,
                );
            }
            if app.connection_notice().is_none() {
                hints = vec![("enter", "choose"), ("w", "write")];
            }
        }
    } else {
        hints = vec![("enter", "inspect"), ("a", "actions")];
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

fn previews(frame: &mut Frame, app: &App, area: Rect, p: &Palette, now: Timestamp) -> Option<Rect> {
    let overview = app.overview.as_ref()?;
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
        return None;
    }
    let content = preview_content(app, overview, area.width, area.height, p, now);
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
    let left = PREVIEW_LABEL_COLUMNS.min(usize::from(body.width / 2));
    for fact in content.facts {
        let label = if fact.label.is_empty() {
            String::new()
        } else {
            format!("{} ", tree::summary_line(&fact.label, (left - 1) as u16))
        };
        let label = format!("{label:<left$}");
        let value_width = usize::from(body.width).saturating_sub(left).max(1);
        if let [span] = fact.spans.as_slice() {
            let indent = " ".repeat(left);
            for (index, text) in help_label_lines(&clean(&span.content), value_width)
                .into_iter()
                .enumerate()
            {
                lines.push(Line::from(vec![
                    styled(
                        if index == 0 {
                            label.clone()
                        } else {
                            indent.clone()
                        },
                        p.style(Role::Muted),
                    ),
                    styled(text, span.style),
                ]));
            }
        } else {
            let mut spans = vec![styled(label, p.style(Role::Muted))];
            spans.extend(cut_spans(fact.spans, value_width));
            lines.push(Line::from(spans));
        }
    }
    if !content.hints.is_empty() {
        lines.push(hint_line(&content.hints, usize::from(body.width), p));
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
    (!row.is_null()).then_some(Rect::new(
        area.x,
        area.y,
        area.width,
        preview_area.height + 1,
    ))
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
    let content = preview_content(app, overview, pane.width, pane.height, p, now);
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
    for (offset, (label, spans)) in facts.into_iter().take(usize::from(height - 2)).enumerate() {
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
    hits.push((rect, Hit::Preview(app.loc.index)));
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
        if let Some(events) = status.and_then(|data| data["recent"].as_array()) {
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
        let panel = modal(frame, area, width, height, "Remove link", p);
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
    let panel = modal(frame, area, width, height, "Actions", p);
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
