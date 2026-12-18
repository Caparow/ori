use super::*;
use crate::tui::app::{FlowSegment, TASK_SEGMENTS, TaskFilter, active_filters};
use serde_json::Value;

pub(super) fn below(area: Rect, rows: u16) -> Rect {
    let rows = rows.min(area.height);
    Rect::new(area.x, area.y + rows, area.width, area.height - rows)
}

pub(super) fn columns(row: Rect, x: u16, width: u16) -> Rect {
    let x = x.min(row.width);
    Rect::new(row.x + x, row.y, width.min(row.width - x), row.height)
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

pub(super) fn more_rows(frame: &mut Frame, area: Rect, remaining: usize, p: &Palette) {
    if remaining > 0 {
        let rows = if remaining == 1 { "row" } else { "rows" };
        text(
            frame,
            row_within(area, area.height.saturating_sub(1)),
            &format!(" ↓ {remaining} more {rows}"),
            p.style(Role::Muted),
        );
    }
}

pub(super) fn project_head(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    now: Timestamp,
) -> Rect {
    let project = app.loc.project.as_deref().expect("project page path");
    let name = app.label(project);
    let meta = app.project_status();
    let summary = app
        .overview
        .as_ref()
        .and_then(|o| o.projects().iter().find(|row| row["project"] == project));
    let key = app.distinct_key(project);
    let head = row_within(area, 1);
    let pad = " ".repeat(browse_indent(area).into());
    let prefix = if key.is_empty() {
        pad.clone()
    } else {
        format!("{pad}{key}  ")
    };
    text(frame, head, &prefix, p.style(Role::Muted));
    text(
        frame,
        columns(head, prefix.width() as u16, head.width),
        name,
        p.style(Role::Text).bold(),
    );
    let first = format!("{prefix}{name}  ");
    text(
        frame,
        columns(head, first.width() as u16, head.width),
        project,
        p.style(Role::Muted),
    );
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
    if let Some(summary) = summary {
        let counts = state_counts(&summary["states"]);
        let change = changed(summary, now);
        let segments = counts.into_iter().chain(std::iter::once(change));
        complete_parts(
            frame,
            row_within(area, 2),
            &pad,
            segments,
            p.style(Role::Muted),
        );
    }
    let count_label = |label: &str, count: Option<u64>| {
        count
            .filter(|count| *count > 0)
            .map_or_else(|| label.to_owned(), |count| format!("{label} {count}"))
    };
    let labels = [
        "Tasks".into(),
        count_label(
            "Decisions",
            summary.and_then(|row| row["open_decisions"].as_u64()),
        ),
        "Timeline".into(),
        count_label(
            "Files",
            meta.and_then(|row| row["counts"]["artifacts"].as_u64()),
        ),
    ];
    let active = app.project_tab().expect("project tab");
    let tabs = crate::tui::project_tabs(app)
        .into_iter()
        .enumerate()
        .map(|(index, cmd)| (labels[index].as_str(), Hit::Cmd(cmd), index == active))
        .collect::<Vec<_>>();
    tab_buttons(
        3,
        frame,
        columns(row_within(area, 4), browse_indent(area), area.width),
        &tabs,
        hits,
        p,
    );
    below(area, 6)
}

fn changed(row: &Value, now: Timestamp) -> String {
    row["last_activity_at"].as_str().map_or_else(
        || "No changes yet".into(),
        |at| {
            let age = at.parse::<jiff::civil::Date>().map_or_else(
                |_| super::super::time::relative(at, now),
                crate::tui::time::LocalTime::activity_date,
            );
            format!("last change {age}")
        },
    )
}

fn state_counts(states: &Value) -> Vec<String> {
    ["planned", "in-progress", "blocked", "paused", "closed"]
        .iter()
        .filter_map(|state| {
            states[*state].as_u64().filter(|n| *n > 0).map(|n| {
                format!(
                    "{n} {}",
                    crate::vocabulary::status_label(state).to_lowercase()
                )
            })
        })
        .collect()
}

fn complete_parts(
    frame: &mut Frame,
    row: Rect,
    prefix: &str,
    parts: impl IntoIterator<Item = String>,
    style: Style,
) {
    let parts: Vec<_> = parts.into_iter().collect();
    let mut kept = parts.len();
    while kept > 0 {
        let omitted = parts.len() - kept;
        let extra = if omitted == 0 {
            String::new()
        } else {
            format!(" · +{omitted}")
        };
        let value = format!("{prefix}{}{extra}", parts[..kept].join(" · "));
        if value.width() <= usize::from(row.width) {
            text(frame, row, &value, style);
            return;
        }
        kept -= 1;
    }
    if !parts.is_empty() {
        text(frame, row, &format!("{prefix}+{}", parts.len()), style);
    }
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
    let (description, cmd) = if workspace {
        let filters = active_filters(&app.loc.owner);
        let desc = if filters.is_empty() {
            "f filter".into()
        } else {
            format!("Filters {}  f change · x clear", filters.join(", "))
        };
        (desc, Command::Navigate(Navigation::WorkspaceFilters))
    } else if let Mode::Filter(input) = &app.mode {
        let label = "Filter ";
        text(frame, filter_rect, label, p.style(Role::Muted));
        let input_rect = columns(filter_rect, label.width() as u16, filter_rect.width);
        frame.render_widget(
            Paragraph::new(editor_window(
                input,
                input_rect.width,
                p.style(Role::Accent),
            ))
            .style(p.style(Role::Surface)),
            input_rect,
        );
        return;
    } else if app.tree.query.is_empty() {
        ("f filter".into(), Command::Navigate(Navigation::FilterTree))
    } else {
        (
            format!("Filter {}  f change · x clear", app.tree.query),
            Command::Navigate(Navigation::FilterTree),
        )
    };
    text(frame, filter_rect, &description, p.style(Role::Muted));
    if !filter_rect.is_empty() {
        hits.push((filter_rect, Hit::Cmd(cmd)));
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

pub(super) fn flow_badge(state: &str) -> (&'static str, Role) {
    match state {
        "running" => ("● Flow running", Role::Success),
        "waiting" => ("◆ Waiting", Role::Needs),
        "paused" => ("‖ Flow paused", Role::Attention),
        "closed" => ("✓ Flow closed", Role::Muted),
        _ => ("", Role::Text),
    }
}

pub(super) fn flow_age(row: &Value, now: Timestamp) -> String {
    row["since"].as_str().map_or_else(String::new, |at| {
        format!("since {}", super::super::time::relative(at, now))
    })
}

fn flow_note(row: &Value) -> String {
    match row["state"].as_str() {
        Some("waiting") => {
            let key = row["wait"]["key"].as_str().unwrap_or("");
            row["wait"]["reason"]
                .as_str()
                .map_or_else(|| key.to_owned(), |reason| format!("{key} · “{reason}”"))
        }
        Some("paused") => row["checkpoint"]
            .as_str()
            .map_or_else(String::new, |note| format!("“{note}”")),
        Some("closed") => row["outcome"]
            .as_str()
            .map_or_else(String::new, |note| format!("“{note}”")),
        _ => String::new(),
    }
}

fn flow_context(app: &App, row: &Value, height: Rect) -> String {
    let project = app.label(row["project"].as_str().unwrap_or(""));
    let reserved = row["budget_root"]
        .as_str()
        .map_or_else(String::new, |root| {
            if height.width < 100 {
                format!("  Budget: {root}")
            } else {
                format!("  Counts against the budget of {root}")
            }
        });
    let remaining = height.width.saturating_sub(reserved.width() as u16);
    let mut titles = row["ancestors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["title"].as_str())
        .collect::<Vec<_>>();
    let mut omitted = row["ancestors_omitted"].as_u64().unwrap_or(0) > 0;
    loop {
        let context = if omitted {
            format!("{project} / … / {}", titles.join(" / "))
        } else if titles.is_empty() {
            project.to_owned()
        } else {
            format!("{project} / {}", titles.join(" / "))
        };
        if context.width() <= usize::from(remaining) || titles.len() <= 1 {
            if remaining < (project.width() as u16).saturating_add(4) {
                return tree::summary_line(&format!("{context}{reserved}"), height.width);
            }
            return format!("{}{reserved}", tree::summary_line(&context, remaining));
        }
        titles.remove(0);
        omitted = true;
    }
}

pub(super) fn budget(frame: &mut Frame, row: Rect, value: &Value, app: &App, p: &Palette) {
    const METER: usize = 12;
    let cap = value["cap"].as_u64();
    let mut parts = vec![budget_summary(value, BudgetFormat::AllFlows)];
    if let Some(day) = value["deadline"].as_str().and_then(|at| app.time.day(at)) {
        parts.push(format!(
            "due {}",
            crate::tui::time::LocalTime::due_date(day)
        ));
    }
    if cap.is_some_and(|cap| cap > 0) && usize::from(row.width) > METER + parts[0].width() {
        let [done, open, empty] = meter(value, METER);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(done, p.style(Role::Accent)),
                styled(open, p.style(Role::Accent)),
                styled(empty, p.style(Role::Faint)),
            ])),
            columns(row, 0, METER as u16),
        );
        complete_parts(
            frame,
            columns(row, METER as u16, row.width),
            " ",
            parts,
            p.style(Role::Muted),
        );
    } else {
        complete_parts(frame, row, "", parts, p.style(Role::Muted));
    }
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
    let labels = FlowSegment::ALL.map(|state| {
        format!(
            "{} {}",
            state.label(),
            app.overview.as_ref().map_or(0, |data| data
                .flows
                .iter()
                .filter(|row| state.matches(row))
                .count())
        )
    });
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
    segment_header(frame, area, "All flows", &tabs, hits, p);
    let list = below(area, 3);
    if app.rows.is_empty() {
        text(
            frame,
            row_within(list, 0),
            " No flows in this state.",
            p.style(Role::Muted),
        );
        return;
    }
    let row_height = |index: usize| {
        let row = &app.rows[index];
        2 + u16::from(row["budget"].is_object() || !flow_note(row).is_empty())
            + u16::from(index == app.loc.index)
    };
    let full = window(app.rows.len(), app.loc.index, list.height, row_height);
    let shown = if full
        .last()
        .is_some_and(|(last, _)| last + 1 < app.rows.len())
    {
        window(
            app.rows.len(),
            app.loc.index,
            list.height.saturating_sub(1),
            row_height,
        )
    } else {
        full
    };
    let widest = app
        .rows
        .iter()
        .map(|row| {
            let (badge, _) = flow_badge(row["state"].as_str().unwrap_or(""));
            badge.width() + flow_age(row, now).width() + 3
        })
        .max()
        .unwrap_or(0) as u16;
    for &(index, y) in &shown {
        let row = &app.rows[index];
        let cell = row_within(list, y);
        let id = task_label(row);
        let id_width = (id.width() as u16 + 6).max(14);
        let age = flow_age(row, now);
        let age_width = age.width() as u16 + 1;
        let (status, role) = flow_badge(row["state"].as_str().unwrap_or(""));
        let status_x = cell
            .width
            .saturating_sub(status.width() as u16 + 2 + age_width);
        if status_x <= id_width + 1 {
            text(
                frame,
                columns(cell, 4, cell.width),
                &format!("{id} {}", row_title(row, Some(now))),
                p.style(Role::Text),
            );
        } else {
            text(
                frame,
                columns(cell, 4, status_x.saturating_sub(4)),
                &id,
                p.style(Role::Muted),
            );
            let project_width = if cell.width >= 90 { 15 } else { 0 };
            let project_x = if project_width == 0 {
                status_x
            } else {
                cell.width.saturating_sub(project_width + widest)
            };
            text(
                frame,
                columns(cell, id_width, project_x.saturating_sub(id_width + 1)),
                &row_title(row, Some(now)),
                p.style(Role::Text),
            );
            if project_width > 0 {
                let path = row["project"].as_str().unwrap_or("");
                let project = app
                    .project_keys
                    .get(path)
                    .map_or_else(|| app.label(path), String::as_str);
                text(
                    frame,
                    columns(cell, project_x, project_width - 1),
                    project,
                    p.style(Role::Muted),
                );
            }
            text(
                frame,
                columns(cell, status_x, status.width() as u16),
                status,
                p.style(role),
            );
            text(
                frame,
                columns(cell, cell.width.saturating_sub(age_width), age_width),
                &age,
                p.style(Role::Muted),
            );
        }
        let mut detail = y + 1;
        let note = flow_note(row);
        if row["budget"].is_object() || !note.is_empty() {
            let line = columns(row_within(list, detail), id_width, list.width);
            if row["budget"].is_object() {
                budget(frame, line, &row["budget"], app, p);
            } else {
                text(frame, line, &note, p.style(Role::Muted));
            }
            detail += 1;
        }
        if index == app.loc.index {
            let line = columns(row_within(list, detail), id_width, list.width);
            text(
                frame,
                line,
                &flow_context(app, row, line),
                p.style(Role::Muted),
            );
        }
        let cell = columns(cell, 3, cell.width);
        p.select(frame.buffer_mut(), cell, index == app.loc.index);
        hits.push((
            Rect {
                height: (row_height(index) - 1).min(list.bottom() - cell.y),
                ..cell
            },
            Hit::Open(index),
        ));
    }
    if let Some(&(last, _)) = shown.last() {
        more_rows(frame, list, app.rows.len() - last - 1, p);
    }
}

pub(super) fn projects(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let open = app.loc.view == View::ActiveProjects;
    let tabs = [
        (
            "With open work",
            Hit::Cmd(Command::Navigate(Navigation::ActiveProjects)),
            open,
        ),
        (
            "All registered",
            Hit::Cmd(Command::Navigate(Navigation::Projects)),
            !open,
        ),
    ];
    segment_header(frame, area, "All projects", &tabs, hits, p);
    let list = below(area, 3);
    if app.rows.is_empty() {
        text(
            frame,
            row_within(list, 0),
            " No projects with open work.",
            p.style(Role::Muted),
        );
        return;
    }
    let preferred = app
        .rows
        .iter()
        .filter_map(|row| row.as_str().or(row["project"].as_str()))
        .map(|path| app.label(path).width() + 2)
        .max()
        .unwrap_or(0)
        .min(20) as u16;
    let activity = |row: &Value| {
        if row["error"].is_object() {
            "Could not read this project".to_owned()
        } else {
            changed(row, now)
        }
    };
    let activity_width = app
        .rows
        .iter()
        .map(|row| activity(row).width())
        .max()
        .unwrap_or(0);
    let change_x = list.width.saturating_sub(activity_width as u16 + 1);
    let capacity = list.height / 3;
    for (offset, index) in range(app.loc.index, app.rows.len(), capacity).enumerate() {
        let row = &app.rows[index];
        let project = row
            .as_str()
            .or(row["project"].as_str())
            .expect("project row path");
        let name = app.label(project);
        let key = app.distinct_key(project);
        let cell = row_within(list, offset as u16 * 3);
        let change = activity(row);
        let decisions = row["open_decisions"]
            .as_u64()
            .filter(|n| *n > 0)
            .map_or_else(String::new, |count| {
                crate::vocabulary::counted(count, "decision")
            });
        let decisions_x = change_x.saturating_sub(if cell.width < 60 && decisions.is_empty() {
            0
        } else {
            14
        });
        let name_width = preferred.min(decisions_x.saturating_sub(10));
        text(frame, columns(cell, 4, 5), key, p.style(Role::Muted));
        text(
            frame,
            columns(cell, 9, name_width.saturating_sub(1)),
            name,
            p.style(Role::Text),
        );
        let path_cell = columns(
            cell,
            9 + name_width,
            decisions_x.saturating_sub(11 + name_width),
        );
        text(
            frame,
            path_cell,
            &tree::middle(project, path_cell.width),
            p.style(Role::Muted),
        );
        text(
            frame,
            columns(cell, decisions_x, change_x - decisions_x),
            &decisions,
            p.style(Role::Needs),
        );
        text(
            frame,
            columns(cell, change_x, cell.width),
            &change,
            p.style(Role::Muted),
        );
        let mut counts = state_counts(&row["states"]);
        let active = app.overview.as_ref().map_or(0, |o| {
            o.flows
                .iter()
                .filter(|flow| flow["project"] == project && flow["state"] != "closed")
                .count()
        });
        if active > 0 {
            counts.push(crate::vocabulary::counted(active as u64, "flow"));
        }
        if counts.is_empty() && row["last_activity_at"].is_null() && !row["error"].is_object() {
            counts.push("No tasks yet".into());
        }
        complete_parts(
            frame,
            row_within(list, offset as u16 * 3 + 1),
            "       ",
            counts,
            p.style(Role::Muted),
        );
        let cell = columns(cell, 3, cell.width);
        p.select(frame.buffer_mut(), cell, index == app.loc.index);
        hits.push((
            Rect {
                height: 2.min(list.bottom() - cell.y),
                ..cell
            },
            Hit::Open(index),
        ));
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
        if size < 1024 {
            format!("{size} B")
        } else {
            format!("{:.1} KB", size as f64 / 1024.0)
        }
    })
}
