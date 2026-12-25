use super::*;
use crate::tui::app::{
    FlowSegment, REGISTER_ROW_FIELD, REGISTER_ROW_LABEL, TASK_SEGMENTS, TaskFilter, active_filters,
};
use crate::vocabulary::Motion;
use serde_json::Value;

pub(super) fn below(area: Rect, rows: u16) -> Rect {
    let rows = rows.min(area.height);
    Rect::new(area.x, area.y + rows, area.width, area.height - rows)
}

pub(super) fn columns(row: Rect, x: u16, width: u16) -> Rect {
    let x = x.min(row.width);
    Rect::new(row.x + x, row.y, width.min(row.width - x), row.height)
}

/// The served cause of a project read error, or its whole message when the server names none. No closing period.
pub(super) fn error_headline(error: &serde_json::Value) -> &str {
    error["cause"]
        .as_str()
        .or_else(|| error["message"].as_str())
        .expect("project read error message")
        .trim_end_matches('.')
}

/// The accented ` ── TITLE ──` rule that opens a pane section.
pub(super) fn section_heading(frame: &mut Frame, rect: Rect, title: &str, p: &Palette) {
    text(
        frame,
        rect,
        &format!(" ── {title} ──"),
        p.style(Role::Accent).bold(),
    );
}

pub(super) fn text(frame: &mut Frame, rect: Rect, value: &str, style: Style) {
    if !rect.is_empty() {
        frame.render_widget(
            Paragraph::new(styled(tree::summary_line(value, rect.width), style)),
            rect,
        );
    }
}

pub(super) fn window(
    len: usize,
    selected: usize,
    capacity: u16,
    height: impl Fn(usize) -> u16,
) -> Vec<(usize, u16)> {
    if len == 0 || capacity == 0 {
        return Vec::new();
    }
    let selected = selected.min(len - 1);
    let mut start = selected;
    let mut used = height(selected);
    while start > 0 && used.saturating_add(height(start - 1)) <= capacity {
        start -= 1;
        used += height(start);
    }
    let mut y = 0;
    (start..len)
        .map_while(|index| {
            let top = y;
            y += height(index);
            (top < capacity && (y <= capacity || index == selected)).then_some((index, top))
        })
        .collect()
}

/// Width of the longest task ID among the rows of a list, so every title starts in one column.
pub(super) fn id_column_width(rows: &[Value]) -> u16 {
    rows.iter()
        .map(|row| task_label(row).width() as u16)
        .max()
        .unwrap_or(0)
}

pub(super) fn more_rows(frame: &mut Frame, area: Rect, remaining: usize, p: &Palette) {
    if remaining > 0 {
        let rows = crate::vocabulary::counted(remaining as u64, "more row");
        text(
            frame,
            row_within(area, area.height.saturating_sub(1)),
            &format!(" ↓ {rows}"),
            p.style(Role::Muted),
        );
    }
}

pub(super) fn project_head(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    _hits: &mut Hits,
    p: &Palette,
    _now: Timestamp,
) -> Rect {
    let pad = " ".repeat(browse_indent(area).into());
    if app.empty_project() {
        for (i, value) in [
            " No tasks yet",
            " N creates the first task. Agents add work over MCP.",
            " Import an earlier ledger with ori project import SNAPSHOT",
        ]
        .into_iter()
        .enumerate()
        {
            let style = if i == 0 {
                p.style(Role::Text).bold()
            } else {
                p.style(Role::Muted)
            };
            text(
                frame,
                row_within(area, 3 + i as u16),
                &format!("{pad}{}", value.trim_start()),
                style,
            );
        }
        return below(area, area.height);
    }
    below(area, 1)
}

pub(super) fn task_segments(
    frame: &mut Frame,
    app: &App,
    row: Rect,
    filter: TaskFilter,
    hits: &mut Hits,
    p: &Palette,
) {
    let workspace = matches!(app.loc.view, View::AllTasks(_));
    let heading = format!(
        "{}{}",
        " ".repeat(browse_indent(row).into()),
        if workspace { "All tasks  " } else { "" }
    );
    text(frame, row, &heading, p.style(Role::Text).bold());
    let x = heading.width() as u16;
    let tabs = TASK_SEGMENTS.map(|(label, view, cmd)| (label, Hit::Cmd(cmd), view == filter));
    tab_buttons(2, frame, columns(row, x, row.width), &tabs, hits, p);
    let tabs_width: u16 = TASK_SEGMENTS
        .iter()
        .map(|(label, _, _)| label.width() as u16 + 2)
        .sum();
    let filter_rect = columns(row, x + tabs_width + 2, row.width);
    let filters = active_filters(&app.loc.owner);
    let description = if filters.is_empty() {
        crate::tui::bindings::filter_hint()
    } else {
        format!(
            "Filters {}  {}",
            filters.join(", "),
            crate::tui::bindings::filter_change_hint()
        )
    };
    text(frame, filter_rect, &description, p.style(Role::Muted));
    if !filter_rect.is_empty() {
        hits.push((
            filter_rect,
            Hit::Cmd(Command::Navigate(Navigation::TaskFilters)),
        ));
    }
}

fn segment_header(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    tabs: &[(&str, Hit, bool)],
    hits: &mut Hits,
    p: &Palette,
) {
    let row = row_within(area, 1);
    let title = format!("{}{title}  ", " ".repeat(browse_indent(area).into()));
    text(frame, row, &title, p.style(Role::Text).bold());
    tab_buttons(
        2,
        frame,
        columns(row, title.width() as u16, row.width),
        tabs,
        hits,
        p,
    );
}

/// A glyph and its style at the frame on screen: a spinning glyph shows the frame of the clock, a
/// glowing one the brightness of the clock, a still one its still form. Drawing a moving glyph
/// tells the run loop to redraw on the frame interval.
pub(in crate::tui) fn motion_glyph(
    app: &App,
    p: &Palette,
    (still, role): (&'static str, Role),
    motion: Motion,
) -> (&'static str, Style) {
    let style = motion_style(app, p, role, motion);
    if motion == Motion::Spin && app.animation.enabled() {
        return (app.animation.spin(), style);
    }
    (still, style)
}

/// The style of a role under a motion: a glowing role follows the clock, every other one is
/// still. Drawing a moving style tells the run loop to redraw on the frame interval.
fn motion_style(app: &App, p: &Palette, role: Role, motion: Motion) -> Style {
    let animation = app.animation;
    if !animation.enabled() {
        return p.style(role);
    }
    match motion {
        Motion::Still => p.style(role),
        Motion::Spin => {
            app.animated_on_screen.set(true);
            p.style(role)
        }
        Motion::Glow => {
            app.animated_on_screen.set(true);
            p.glow(role, animation.glow())
        }
    }
}

/// The style of a task status word or its bracketed glyph: a glowing status follows the clock.
pub(in crate::tui) fn status_style(app: &App, p: &Palette, status: &str) -> Style {
    motion_style(
        app,
        p,
        status_role(status),
        crate::vocabulary::status_motion(status),
    )
}

/// The glyph a task row carries after its ID for its flow, and a flow row at its start: the
/// state's glyph in the state's role, a muted `◌` without a flow (book S7, S8).
pub(in crate::tui) fn flow_mark(app: &App, p: &Palette, state: &str) -> (&'static str, Style) {
    let role = if flow_role(state) == Role::Text {
        Role::Muted
    } else {
        flow_role(state)
    };
    motion_glyph(
        app,
        p,
        (crate::vocabulary::flow_glyph(state), role),
        crate::vocabulary::flow_motion(state),
    )
}

/// The glyph and word of a flow state, `◐ Waiting`; empty without a flow.
pub(in crate::tui) fn flow_badge_spans(app: &App, p: &Palette, state: &str) -> Vec<Span<'static>> {
    let (text, role) = flow_badge(state);
    if text.is_empty() {
        return Vec::new();
    }
    let (glyph, style) = flow_mark(app, p, state);
    let word = text.split_once(' ').map_or("", |(_, word)| word);
    vec![
        styled(glyph.to_owned(), style),
        styled(format!(" {word}"), word_style(app, p, state, role)),
    ]
}

/// The word of a flow state glows with its glyph.
fn word_style(app: &App, p: &Palette, state: &str, role: Role) -> Style {
    let motion = match crate::vocabulary::flow_motion(state) {
        Motion::Spin => Motion::Still,
        motion => motion,
    };
    motion_style(app, p, role, motion)
}

pub(in crate::tui) fn flow_badge(state: &str) -> (String, Role) {
    let glyph = match state {
        "running" | "waiting" | "paused" | "closed" => crate::vocabulary::flow_glyph(state),
        _ => "",
    };
    let label = crate::vocabulary::FLOWS
        .iter()
        .find(|(key, _)| *key == state)
        .map_or("", |(_, label)| label);
    let badge = if glyph.is_empty() || label.is_empty() {
        String::new()
    } else {
        format!("{glyph} {label}")
    };
    (badge, flow_role(state))
}

/// Budget of a flow row: the used rounds in Text bold, the cap, root reference or dash in Muted.
fn budget_spans(rounds: &str, p: &Palette) -> Vec<Span<'static>> {
    match rounds.split_once('/') {
        Some((used, cap)) => vec![
            styled(used.to_owned(), p.style(Role::Text).bold()),
            styled(format!("/{cap}"), p.style(Role::Muted)),
        ],
        None => vec![styled(rounds.to_owned(), p.style(Role::Muted))],
    }
}

pub(super) fn flow_label(app: &App, state: FlowSegment) -> String {
    let count = app.overview.as_ref().map_or(0, |data| {
        data.flows
            .iter()
            .filter(|row| app.in_scope(row) && state.matches(row))
            .count()
    });
    format!("{} {count}", state.label())
}

pub(super) fn flows(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    segment: FlowSegment,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let labels = FlowSegment::ALL.map(|state| flow_label(app, state));
    let tabs = FlowSegment::ALL
        .into_iter()
        .enumerate()
        .map(|(index, state)| {
            (
                labels[index].as_str(),
                Hit::FlowSegment(index),
                segment == state,
            )
        })
        .collect::<Vec<_>>();
    let title = if app.loc.project.is_some() {
        "Flows"
    } else {
        "All flows"
    };
    let compact = is_short(frame.area());
    if compact {
        segment_header(frame, area, title, &tabs, hits, p);
    }
    let list = below(area, if compact { 3 } else { 1 });
    if app.rows.is_empty() {
        text(
            frame,
            row_within(list, 0),
            " No flows in this state.",
            p.style(Role::Muted),
        );
        return;
    }
    let capacity = list
        .height
        .saturating_sub(u16::from(app.rows.len() > usize::from(list.height)));
    let rounds = |row: &Value| {
        let budget = &row["budget"];
        if let Some(used) = budget["used"].as_u64() {
            format!(
                "{used}/{}r",
                budget["cap"]
                    .as_u64()
                    .map_or_else(|| "∞".into(), |cap| cap.to_string())
            )
        } else if let Some(root) = row["budget_root"].as_str() {
            format!("→{root}")
        } else {
            "—".into()
        }
    };
    let project_label = |row: &Value| {
        row["project"]
            .as_str()
            .map_or_else(String::new, |path| app.label(path).to_owned())
    };
    let project_width = if app.loc.project.is_none() {
        app.rows
            .iter()
            .map(|row| project_label(row).width() as u16)
            .max()
            .unwrap_or(0)
            .min(12)
            + 1
    } else {
        0
    };
    let budget_width = app
        .rows
        .iter()
        .map(|row| rounds(row).width() as u16)
        .max()
        .unwrap_or(0)
        .min(16);
    let right_width =
        (project_width + FLOW_BADGE_WIDTH + budget_width + 1).min(list.width.saturating_sub(23));
    let mut last = 0;
    let id_column = id_column_width(&app.rows);
    for (index, y) in window(app.rows.len(), app.loc.index, capacity, |_| 1) {
        last = index;
        let row = &app.rows[index];
        let cell = row_within(list, y);
        let id = task_label(row);
        let flow_state = row["state"].as_str().unwrap_or("");
        let badge = flow_badge_spans(app, p, flow_state);
        let rounds = rounds(row);
        let right_width = right_width.min(cell.width.saturating_sub(id_column + 13));
        let right_x = cell.width.saturating_sub(right_width + 1);
        let id_width = id_column.min(right_x.saturating_sub(6));
        if let Some(glyph) = badge.first() {
            frame.render_widget(
                Paragraph::new(Line::from(vec![glyph.clone()])),
                columns(cell, 1, 1),
            );
        }
        text(frame, columns(cell, 3, id_width), &id, p.style(Role::Ident));
        let title_width = right_x.saturating_sub(5 + id_width);
        let wait = row["wait"]["key"]
            .as_str()
            .filter(|_| row["state"] == "waiting")
            .map(|key| wait_text(key, title_width / 2));
        let wait_width = wait.as_ref().map_or(0, |wait| wait.width() as u16 + 2);
        let title = row_title(row, Some(now));
        let title = tree::summary_line(&title, title_width.saturating_sub(wait_width));
        let title_end = title.width() as u16;
        text(
            frame,
            columns(cell, 4 + id_width, title_width.saturating_sub(wait_width)),
            &title,
            p.style(Role::Text),
        );
        if let Some(wait) = wait {
            text(
                frame,
                columns(cell, 6 + id_width + title_end, wait_width - 2),
                &wait,
                p.style(Role::Needs),
            );
        }
        if right_width >= project_width + FLOW_BADGE_WIDTH + 1 + budget_width {
            text(
                frame,
                columns(cell, right_x, project_width.saturating_sub(1)),
                &project_label(row),
                p.style(Role::Ident),
            );
            frame.render_widget(
                Paragraph::new(Line::from(badge)),
                columns(cell, right_x + project_width, FLOW_BADGE_WIDTH),
            );
            frame.render_widget(
                Paragraph::new(Line::from(budget_spans(&rounds, p))),
                columns(
                    cell,
                    right_x + project_width + FLOW_BADGE_WIDTH + 1,
                    budget_width,
                ),
            );
        } else {
            let mut spans = badge;
            spans.push(Span::raw(" "));
            spans.extend(budget_spans(&rounds, p));
            frame.render_widget(
                Paragraph::new(Line::from(spans)),
                columns(cell, right_x, right_width),
            );
        }
        p.select(frame.buffer_mut(), cell, index == app.loc.index);
        hits.push((cell, Hit::Open(index)));
    }
    more_rows(frame, list, app.rows.len().saturating_sub(last + 1), p);
}

const WAIT_LABEL: &str = "await: ";

/// Fewest columns of a wait key, ellipsis included, worth showing before its label gives way.
const MIN_WAIT_KEY_COLUMNS: u16 = 5;

/// `await: <key>` cut with an ellipsis to `width`; the label is dropped when it would leave the key unreadable.
fn wait_text(key: &str, width: u16) -> String {
    if width >= WAIT_LABEL.width() as u16 + MIN_WAIT_KEY_COLUMNS
        || key.width() as u16 + WAIT_LABEL.width() as u16 <= width
    {
        tree::summary_line(&format!("{WAIT_LABEL}{key}"), width)
    } else {
        tree::summary_line(key, width)
    }
}

/// Columns of the flow badge, `● Running`.
const FLOW_BADGE_WIDTH: u16 = 9;

/// Width of the flow count of a project row, `99 flows`.
const FLOWS_WIDTH: usize = 8;

pub(super) fn projects(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    _now: Timestamp,
) {
    let tabs = crate::tui::app::PROJECT_SEGMENTS.map(|(label, state)| {
        (
            label,
            Hit::Cmd(Command::Navigate(Navigation::Projects(state))),
            app.loc.view == View::Projects(state),
        )
    });
    let compact = is_short(frame.area());
    if compact {
        segment_header(frame, area, "All projects", &tabs, hits, p);
    }
    let list = below(area, if compact { 3 } else { 1 });
    if app.rows.is_empty() {
        text(
            frame,
            row_within(list, 0),
            " No projects with open work.",
            p.style(Role::Muted),
        );
        return;
    }
    let capacity = list
        .height
        .saturating_sub(u16::from(app.rows.len() > usize::from(list.height)));
    let name_width = app
        .rows
        .iter()
        .filter(|row| row[REGISTER_ROW_FIELD] != true)
        .map(|row| {
            let path = row
                .as_str()
                .or(row["project"].as_str())
                .expect("project path");
            let key = app.project_keys.get(path).map_or("", String::as_str);
            (key.width() + app.label(path).width() + 3) as u16
        })
        .max()
        .unwrap_or(0)
        .min(list.width / 3);
    let right_width = 28.min(list.width / 2);
    let mut last = 0;
    for (index, y) in window(app.rows.len(), app.loc.index, capacity, |_| 1) {
        last = index;
        let row = &app.rows[index];
        if row[REGISTER_ROW_FIELD] == true {
            let cell = row_within(list, y);
            text(
                frame,
                columns(cell, 2, cell.width.saturating_sub(2)),
                REGISTER_ROW_LABEL,
                p.style(Role::Muted),
            );
            p.select(frame.buffer_mut(), cell, index == app.loc.index);
            hits.push((cell, Hit::Open(index)));
            continue;
        }
        let project = row
            .as_str()
            .or(row["project"].as_str())
            .expect("project row path");
        let active = app
            .overview
            .as_ref()
            .map_or(0, |o| o.active_flows(Some(project)).count());
        let error = row["error"].is_object();
        let count = |field: &str| row[field].as_u64().unwrap_or(0);
        let right = if error {
            tree::summary_line(error_headline(&row["error"]), right_width)
        } else {
            format!(
                "{:>2} open · {:>2} dec · {:>FLOWS_WIDTH$}",
                count("open_tasks"),
                count("open_decisions"),
                crate::vocabulary::counted(active as u64, "flow"),
            )
        };
        let cell = row_within(list, y);
        let right_x = cell.width.saturating_sub(right_width + 1);
        let key = app.project_keys.get(project).map_or("", String::as_str);
        let key_label = if key.is_empty() {
            String::new()
        } else {
            format!("[{key}]")
        };
        let name = if key.is_empty() {
            app.label(project).to_owned()
        } else {
            format!("{key_label} {}", app.label(project))
        };
        let name_cell = columns(cell, 2, name_width);
        text(
            frame,
            name_cell,
            &name,
            p.style(if error { Role::Failure } else { Role::Text }),
        );
        if !error {
            text(
                frame,
                columns(cell, 2, key_label.width() as u16),
                &key_label,
                p.style(Role::Ident),
            );
        }
        let path_cell = columns(cell, 3 + name_width, right_x.saturating_sub(4 + name_width));
        text(
            frame,
            path_cell,
            &tree::middle(project, path_cell.width),
            p.style(Role::Muted),
        );
        let right_field = columns(cell, right_x, right_width);
        text(
            frame,
            columns(
                right_field,
                right_width.saturating_sub(right.width() as u16),
                right_width,
            ),
            &right,
            p.style(if error { Role::Failure } else { Role::Text }),
        );
        p.select(frame.buffer_mut(), cell, index == app.loc.index);
        hits.push((cell, Hit::Open(index)));
    }
    more_rows(frame, list, app.rows.len().saturating_sub(last + 1), p);
}

pub(super) fn file_location(row: &Value) -> &str {
    row["url"]
        .as_str()
        .or(row["path"].as_str())
        .or(row["location"].as_str())
        .unwrap_or("")
}

pub(super) fn file_size(row: &Value) -> String {
    row["size"].as_u64().map_or_else(String::new, |size| {
        if size < BYTES_PER_KB {
            format!("{size} B")
        } else if size < KB_ROUNDS_TO_MB {
            format!("{} KB", one_decimal(size, BYTES_PER_KB))
        } else {
            format!("{} MB", one_decimal(size, BYTES_PER_KB * BYTES_PER_KB))
        }
    })
}

const BYTES_PER_KB: u64 = 1000;
const KB_ROUNDS_TO_MB: u64 = 999_950;

fn one_decimal(size: u64, unit: u64) -> String {
    let tenths = (size * 10 + unit / 2) / unit;
    match tenths % 10 {
        0 => format!("{}", tenths / 10),
        fraction => format!("{}.{fraction}", tenths / 10),
    }
}

#[cfg(test)]
mod tests {
    use super::{file_size, more_rows};
    use serde_json::json;

    #[test]
    fn sizes_step_by_a_thousand_with_one_decimal() {
        for (size, expected) in [
            (0, "0 B"),
            (999, "999 B"),
            (1000, "1 KB"),
            (1500, "1.5 KB"),
            (999_949, "999.9 KB"),
            (2_300_000, "2.3 MB"),
            (1_000_000_000, "1000 MB"),
        ] {
            assert_eq!(file_size(&json!({"size": size})), expected, "{size}");
        }
    }

    #[test]
    fn remaining_row_labels() {
        use ratatui::{Terminal, backend::TestBackend};
        let palette = crate::tui::theme::Theme::Terminal.palette();
        for (remaining, expected) in [(1, "↓ 1 more row"), (2, "↓ 2 more rows")] {
            let mut terminal = Terminal::new(TestBackend::new(20, 1)).unwrap();
            let frame = terminal
                .draw(|f| more_rows(f, f.area(), remaining, &palette))
                .unwrap();
            let text: String = frame
                .buffer
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            assert_eq!(text.trim(), expected);
        }
    }
}
