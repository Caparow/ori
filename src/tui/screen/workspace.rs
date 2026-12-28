use super::widgets::*;
use super::*;
use crate::presentation::Motion;
use crate::tui::app::{FlowSegment, REGISTER_ROW_FIELD, REGISTER_ROW_LABEL};
use serde_json::Value;

pub(super) fn project_head(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    p: &Palette,
    _now: Timestamp,
) -> Rect {
    let pad = " ".repeat(browse_indent(area).into());
    if app.empty_project() {
        for (i, value) in [
            " No tasks yet",
            &format!(
                " {} creates the first task. Agents add work over MCP.",
                HintId::New.chord()
            ),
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

/// A glyph and its style at the frame on screen: a spinning glyph shows the frame of the clock, a
/// glowing one the brightness of the clock, a still one its still form. Drawing a moving glyph
/// tells the run loop to redraw on the frame interval.
pub(in crate::tui) fn motion_glyph<'a>(
    app: &App,
    animated: &mut bool,
    p: &Palette,
    (still, role): (&'a str, Role),
    motion: Motion,
) -> (&'a str, Style) {
    let (glyph, glow) = app.animation.glyph(still, motion, animated);
    (
        glyph,
        glow.map_or_else(|| p.style(role), |brightness| p.glow(role, brightness)),
    )
}

pub(in crate::tui) fn status_spans(
    app: &App,
    animated: &mut bool,
    p: &Palette,
    status: &str,
    tight: bool,
    muted: bool,
) -> Vec<Span<'static>> {
    let glyph = crate::presentation::status_glyph(status);
    let label = crate::presentation::status_label(status);
    let motion = crate::presentation::status_motion(status);
    let glowing = motion == Motion::Glow;
    let role = status_role(status);
    let style = p.style(if muted { Role::Muted } else { role });
    if muted || !glowing {
        let text = if tight {
            format!("[{glyph}]")
        } else if glowing {
            format!("{glyph} {label}")
        } else {
            label.into()
        };
        return vec![styled(text, style)];
    }
    let (glyph, glyph_style) = motion_glyph(app, animated, p, (glyph, role), motion);
    let glyph = styled(glyph, glyph_style);
    if tight {
        vec![styled("[", style), glyph, styled("]", style)]
    } else {
        vec![glyph, styled(format!(" {label}"), style)]
    }
}

/// The glyph a task row carries after its ID for its flow, and a flow row at its start: the
/// state's glyph in the state's role, a muted `◌` without a flow (book S7, S8).
pub(in crate::tui) fn flow_mark(
    app: &App,
    animated: &mut bool,
    p: &Palette,
    state: &str,
) -> (&'static str, Style) {
    let role = if flow_role(state) == Role::Text {
        Role::Muted
    } else {
        flow_role(state)
    };
    motion_glyph(
        app,
        animated,
        p,
        (crate::presentation::flow_glyph(state), role),
        crate::presentation::flow_motion(state),
    )
}

/// The glyph and word of a flow state, `◐ Waiting`; empty without a flow.
pub(in crate::tui) fn flow_badge_spans(
    app: &App,
    animated: &mut bool,
    p: &Palette,
    state: &str,
) -> Vec<Span<'static>> {
    let (text, role) = flow_badge(state);
    if text.is_empty() {
        return Vec::new();
    }
    let (glyph, style) = flow_mark(app, animated, p, state);
    let word = text.split_once(' ').map_or("", |(_, word)| word);
    vec![
        styled(glyph.to_owned(), style),
        styled(format!(" {word}"), p.style(role)),
    ]
}

pub(in crate::tui) fn flow_badge(state: &str) -> (String, Role) {
    let glyph = match state {
        "running" | "waiting" | "paused" | "closed" => crate::presentation::flow_glyph(state),
        _ => "",
    };
    let label = crate::presentation::FLOWS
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
fn budget_spans(row: &Value, p: &Palette) -> Vec<Span<'static>> {
    if let Some(rounds) = BudgetRounds::of(&row["budget"]) {
        rounds.spans(p)
    } else if let Some(root) = row["budget_root"].as_str() {
        vec![styled(format!("→{root}"), p.style(Role::Muted))]
    } else {
        vec![styled("—", p.style(Role::Muted))]
    }
}

pub(super) const LIST_MIN_ROWS: u16 = 2; // Gap and selected flow or project.

pub(super) fn flows(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let list = below(area, 1);
    let budget_width = app
        .rows
        .iter()
        .map(|row| Line::from(budget_spans(row, p)).width() as u16)
        .max()
        .unwrap_or(0)
        .min(16);
    let id_column = id_column_width(&app.rows);
    let right_limit = list.width.saturating_sub(23.max(id_column + 13));
    let state_width = FLOW_BADGE_WIDTH + 1 + budget_width;
    let project_limit = usize::from(right_limit.saturating_sub(state_width));
    let project_label = |path| {
        let label = app.label(path);
        (app.loc.project.is_none() && label.width() < project_limit).then_some(label)
    };
    let project_width = app
        .rows
        .iter()
        .filter_map(|row| row["project"].as_str().and_then(project_label))
        .map(|label| label.width() as u16 + 1)
        .max()
        .unwrap_or(0);
    let compact = right_limit < FLOW_BADGE_WIDTH;
    let right_width = (project_width + state_width).min(right_limit.max(FLOW_BADGE_WIDTH));
    let right_x = list.width.saturating_sub(right_width + u16::from(!compact));
    let id_x = 3;
    let id_width = id_column.min(right_x.saturating_sub(id_x + 3));
    let title_x = id_x + id_width + 1;
    let title_width = right_x.saturating_sub(title_x + 1);
    for (index, y) in paged_window(frame, app, list, |_| 1, p) {
        let Some(row) = app.rows.get(index) else {
            load_more_row(frame, app, row_within(list, y), 2, output, p);
            continue;
        };
        let cell = row_within(list, y);
        let id = task_label(row);
        let flow_state = row["state"].as_str().unwrap_or("");
        let badge = flow_badge_spans(app, &mut output.outcome.animated, p, flow_state);
        let rounds = budget_spans(row, p);
        if let Some(glyph) = badge.first() {
            frame.render_widget(
                Paragraph::new(Line::from(vec![glyph.clone()])),
                columns(cell, 1, 1),
            );
        }
        text(
            frame,
            columns(cell, id_x, id_width),
            &id,
            p.style(Role::Ident),
        );
        let wait = row["wait"]["key"]
            .as_str()
            .filter(|key| row["state"] == "waiting" && !key.is_empty())
            .map(|key| wait_text(key, title_width / 2));
        let wait_width = wait.as_ref().map_or(0, |wait| wait.width() as u16 + 2);
        let title = row_title(row, Some(now));
        let title_width = title_width + u16::from(compact && wait.is_none());
        let title = widgets::summary_line(&title, title_width.saturating_sub(wait_width));
        let title_end = title.width() as u16;
        text(
            frame,
            columns(cell, title_x, title_width.saturating_sub(wait_width)),
            &title,
            p.style(Role::Text),
        );
        if let Some(wait) = wait {
            text(
                frame,
                columns(cell, title_x + title_end + 2, wait_width - 2),
                &wait,
                p.style(Role::Needs),
            );
        }

        if let Some(label) = row["project"].as_str().and_then(project_label) {
            text(
                frame,
                columns(cell, right_x, project_width - 1),
                label,
                p.style(Role::Ident),
            );
        }
        frame.render_widget(
            Paragraph::new(Line::from(badge)),
            columns(cell, right_x + project_width, FLOW_BADGE_WIDTH),
        );
        let budget_x = project_width + FLOW_BADGE_WIDTH + 1;
        let available = right_width.saturating_sub(budget_x);
        if available > 0 {
            frame.render_widget(
                Paragraph::new(Line::from(widgets::cut_spans(rounds, available.into()))),
                columns(cell, right_x + budget_x, available),
            );
        }
        p.select(frame.buffer_mut(), cell, index == app.loc.index);
        output.placement.row(index, cell);
        output.targets.push((cell, Hit::Open(index)));
    }
}

const WAIT_LABEL: &str = "await: ";

/// Fewest columns of a wait key, ellipsis included, worth showing before its label gives way.
pub(super) const MIN_WAIT_KEY_COLUMNS: u16 = 5;

/// `await: <key>` cut with an ellipsis to `width`; the label is dropped when it would leave the key unreadable.
pub(super) fn wait_text(key: &str, width: u16) -> String {
    if width >= WAIT_LABEL.width() as u16 + MIN_WAIT_KEY_COLUMNS
        || key.width() as u16 + WAIT_LABEL.width() as u16 <= width
    {
        widgets::summary_line(&format!("{WAIT_LABEL}{key}"), width)
    } else {
        widgets::summary_line(key, width)
    }
}

/// Columns of the flow badge, `● Running`.
const FLOW_BADGE_WIDTH: u16 = 9;

/// Width of the flow count of a project row, `99 flows`.
const FLOWS_WIDTH: usize = 8;
const COUNT_WIDTH: usize = 2;

pub(super) fn projects(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &DrawContext<'_>,
    _now: Timestamp,
) {
    let list = below(area, 1);
    if app.rows.is_empty() {
        text(
            frame,
            row_within(list, 0),
            " No projects with open work.",
            p.style(Role::Muted),
        );
        return;
    }
    let counts = |row: &Value| {
        (
            row["open_tasks"].as_u64().unwrap_or(0),
            row["open_decisions"].as_u64().unwrap_or(0),
            crate::presentation::counted(FlowSegment::Active.count(row), "flow"),
        )
    };
    let mut name_width = 0;
    let mut open_width = COUNT_WIDTH;
    let mut decision_width = COUNT_WIDTH;
    let mut flow_width = FLOWS_WIDTH;
    for row in app
        .rows
        .iter()
        .filter(|row| row[REGISTER_ROW_FIELD] != true)
    {
        let path = row
            .as_str()
            .or(row["project"].as_str())
            .expect("project path");
        let key = app.project_keys.get(path).map_or("", String::as_str);
        name_width = name_width.max((key.width() + app.label(path).width() + 3) as u16);
        if !row["error"].is_object() {
            let (open, decisions, flows) = counts(row);
            open_width = open_width.max(open.to_string().len());
            decision_width = decision_width.max(decisions.to_string().len());
            flow_width = flow_width.max(flows.len());
        }
    }
    let name_width = name_width.min(list.width / 3);
    let extra = open_width - COUNT_WIDTH + decision_width - COUNT_WIDTH + flow_width - FLOWS_WIDTH;
    let right_width = (28 + extra as u16).min(list.width / 2);
    for (index, y) in paged_window(frame, app, list, |_| 1, p) {
        let Some(row) = app.rows.get(index) else {
            load_more_row(frame, app, row_within(list, y), 2, output, p);
            continue;
        };
        if row[REGISTER_ROW_FIELD] == true {
            let cell = row_within(list, y);
            text(
                frame,
                columns(cell, 2, cell.width.saturating_sub(2)),
                REGISTER_ROW_LABEL,
                p.style(Role::Muted),
            );
            p.select(frame.buffer_mut(), cell, index == app.loc.index);
            output.placement.row(index, cell);
            output.targets.push((cell, Hit::Open(index)));
            continue;
        }
        let project = row
            .as_str()
            .or(row["project"].as_str())
            .expect("project row path");
        let error = row["error"].is_object();
        let right = if error {
            widgets::summary_line(error_headline(&row["error"]), right_width)
        } else {
            let (open, decisions, flows) = counts(row);
            format!(
                "{open:>open_width$} open · {decisions:>decision_width$} dec · {flows:>flow_width$}"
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
            &widgets::middle(project, path_cell.width),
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
        output.placement.row(index, cell);
        output.targets.push((cell, Hit::Open(index)));
    }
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

    #[test]
    fn continuation_and_tail_use_separate_lines() {
        for height in [1, 2] {
            for heading in [false, true] {
                let capacity = height * 3 + u16::from(heading) + 1;
                let visible = |len, selected| {
                    super::list(
                        len,
                        super::ListAnchor { first: 0, selected },
                        capacity,
                        |i| if i == 3 { 1 } else { height },
                        |i| heading.then_some(u16::from(i == 0)),
                        |i| i == 3,
                        true,
                    )
                    .rows
                };
                for selected in 0..=3 {
                    let rows = visible(4, selected);
                    assert_eq!(rows.len(), 4);
                    assert_eq!(rows.last().unwrap().1 + 1, capacity);
                }
                for selected in [2, 3] {
                    let rows = visible(8, selected);
                    assert!(rows.iter().any(|&(i, _)| i == 3));
                    assert!(rows.last().unwrap().1 + 1 < capacity, "{rows:?}");
                }
            }
        }
    }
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
