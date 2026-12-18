use super::*;
use serde_json::Value;

const FULL_COLUMNS: u16 = 90;

const ID_WIDTH: u16 = 10;
const PROJECT_WIDTH: u16 = 16;
const COLUMN_GAP: u16 = 2;

fn line(frame: &mut Frame, rect: Rect, text: &str, style: Style) {
    frame.render_widget(
        Paragraph::new(styled(tree::summary_line(text, rect.width), style)),
        rect,
    );
}

fn heading(frame: &mut Frame, rect: Rect, title: &str, p: &Palette) {
    let (title, detail) = title.split_once("  ").unwrap_or((title, ""));
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            styled(
                format!("{}{title}", " ".repeat(browse_indent(rect).into())),
                p.style(Role::Text),
            )
            .bold(),
            styled(format!("  {detail}"), p.style(Role::Muted)),
        ])),
        rect,
    );
}

pub(super) fn context_path(app: &App, row: &Value, project: bool, width: u16) -> String {
    let mut parts = Vec::new();
    if project && let Some(path) = row["project"].as_str().or(app.loc.project.as_deref()) {
        parts.push(app.label(path));
    }
    let project_parts = parts.len();
    if row["ancestors_omitted"].as_u64().unwrap_or(0) > 0 {
        parts.push("…");
    }
    if let Some(ancestors) = row["ancestors"].as_array() {
        parts.extend(
            ancestors
                .iter()
                .filter_map(|ancestor| ancestor["title"].as_str()),
        );
    } else {
        if row["root"]["id"]
            .as_str()
            .is_some_and(|id| super::super::app::owner_id(row) != id && row["parent"] != id)
            && let Some(title) = row["root"]["title"].as_str()
        {
            parts.push(title);
        }
        if let Some(title) = row["parent_title"].as_str() {
            parts.push(title);
        }
    }
    let full = parts.join(" / ");
    if full.width() <= usize::from(width) || parts.len() <= project_parts + 1 {
        return tree::summary_line(&full, width);
    }
    let prefix = if project_parts == 1 {
        format!("{} / … / ", parts[0])
    } else {
        "… / ".into()
    };
    if prefix.width() >= usize::from(width) {
        return tree::summary_line(&full, width);
    }
    format!(
        "{prefix}{}",
        tree::summary_line(
            parts.last().expect("path end"),
            width - prefix.width() as u16
        )
    )
}

pub(super) fn answer_kind(row: &Value) -> String {
    row["chosen_option"]
        .as_u64()
        .filter(|n| *n > 0)
        .map_or_else(
            || "written answer".into(),
            |n| format!("option {n} of {}", option_count(row)),
        )
}

pub(super) fn option_count(row: &Value) -> usize {
    row["options_total"]
        .as_u64()
        .map(|count| count as usize)
        .unwrap_or_else(|| row["options"].as_array().map_or(0, Vec::len))
}

fn selected_line(app: &App, row: &Value, inbox: bool, width: u16) -> String {
    if row["resolution"] == "answered" {
        let reason = row["reason"].as_str().filter(|reason| !reason.is_empty());
        return format!(
            "{} · {}{}",
            row["answer"].as_str().unwrap_or(""),
            answer_kind(row),
            reason.map_or_else(String::new, |reason| format!("  “{reason}”")),
        );
    }
    let project = !inbox;
    let path = |width| context_path(app, row, project, width);
    if row["type"] == "decision" {
        let count = option_count(row);
        let options = if count == 0 {
            "written answer".into()
        } else {
            crate::vocabulary::counted(count as u64, "option")
        };
        let context = path(width.saturating_sub(options.width() as u16 + 3));
        return if context.is_empty() {
            options
        } else {
            format!("{context} · {options}")
        };
    }
    let reason = match row["queue"].as_str() {
        Some("in_progress") => row["next"].as_str().map(|value| format!("Next: {value}")),
        Some("blocked") => row["reason"].as_str().map(|value| format!("“{value}”")),
        Some("waiting") => row["wait"]["reason"]
            .as_str()
            .map(|value| format!("“{value}”")),
        _ => None,
    };
    let Some(reason) = reason else {
        return path(width);
    };
    let project_width = row["project"]
        .as_str()
        .map_or(0, |project| app.label(project).width() as u16);
    let reason = tree::summary_line(&reason, width.saturating_sub(project_width + 3));
    let context = path(width.saturating_sub(reason.width() as u16 + 3));
    if context.is_empty() {
        reason
    } else {
        format!("{context} · {reason}")
    }
}

fn age(row: &Value, key: &str, now: Timestamp) -> String {
    row[key]
        .as_str()
        .map_or_else(String::new, |at| super::super::time::relative(at, now))
}

fn right_column(row: &Value, wide: bool, now: Timestamp) -> (String, Role) {
    let decision = row["type"] == "decision";
    if decision {
        if row["resolution"] == "answered" {
            return (
                format!("{} ✓ Answered", age(row, "answered_at", now)),
                Role::Muted,
            );
        }
        let age = age(row, "created_at", now);
        let asker = row["asker"]["agent"]
            .as_str()
            .or(row["author"]["agent"].as_str());
        return (
            match asker.filter(|_| wide && !age.is_empty()) {
                Some(asker) => format!("{asker} · {age}"),
                None => age,
            },
            Role::Muted,
        );
    }
    match row["queue"].as_str() {
        Some("blocked") => (
            format!("blocked {}", age(row, "recorded_at", now))
                .trim_end()
                .into(),
            Role::Failure,
        ),
        Some("waiting") => (
            row["wait"]["key"]
                .as_str()
                .filter(|key| !key.is_empty())
                .map_or_else(
                    || "waiting on a reply".into(),
                    |key| format!("waiting on {key}"),
                ),
            Role::Needs,
        ),
        Some("in_progress") => match row["flow_state"].as_str() {
            Some("running") => ("● Flow running".into(), Role::Success),
            Some("paused") => ("‖ Flow paused".into(), Role::Attention),
            _ => (String::new(), Role::Muted),
        },
        _ => (String::new(), Role::Muted),
    }
}

fn project_and_status(
    app: &App,
    row: &Value,
    width: u16,
    now: Timestamp,
) -> (String, String, Role) {
    let name = row["project"].as_str().map_or("", |path| app.label(path));
    let (status, role) = right_column(row, true, now);
    (
        tree::summary_line(name, PROJECT_WIDTH),
        tree::summary_line(&status, width / 2),
        role,
    )
}

struct Group {
    heading: String,
    rows: Vec<usize>,
}

fn groups(app: &App, inbox: bool) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    if inbox {
        let noun = match app.loc.view {
            View::Inbox(crate::tui::app::DecisionFilter::Open) => "open",
            View::Inbox(crate::tui::app::DecisionFilter::Answered) => "answered",
            _ => "decisions",
        };
        groups.extend(
            app.grouped_decisions(&app.rows)
                .into_iter()
                .map(|(project, rows)| Group {
                    heading: format!("{}  {} {noun}", app.label(project), rows.len()),
                    rows,
                }),
        );
    } else {
        for (index, row) in app.rows.iter().enumerate() {
            if groups.is_empty() || row["section"].is_string() {
                groups.push(Group {
                    heading: row["section"].as_str().unwrap_or("").into(),
                    rows: Vec::new(),
                });
            }
            groups.last_mut().expect("attention group").rows.push(index);
        }
    }
    groups
}

struct QueueRow<'a> {
    index: usize,
    heading: &'a str,
    group_start: bool,
}

pub(super) fn render(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let inbox = matches!(app.loc.view, View::Inbox(_));
    let area = if inbox {
        Rect {
            width: area.width.min(116),
            ..area
        }
    } else {
        area
    };
    if let View::Inbox(state) = app.loc.view {
        let rect = row_within(area, 1);
        line(
            frame,
            rect,
            if rect.x == 0 {
                " Decisions"
            } else {
                "  Decisions"
            },
            p.style(Role::Text).bold(),
        );
        let x = browse_indent(rect) + 11;
        let tabs = crate::tui::app::DECISION_SEGMENTS;
        let segments = tabs.map(|(label, f)| {
            (
                label,
                Hit::Cmd(Command::Navigate(Navigation::Decisions(f))),
                state == f,
            )
        });
        tab_buttons(
            2,
            frame,
            Rect::new(
                rect.x + x,
                rect.y,
                rect.width.saturating_sub(x),
                rect.height,
            ),
            &segments,
            hits,
            p,
        );
        let hint = match state {
            crate::tui::app::DecisionFilter::Open => "oldest first",
            crate::tui::app::DecisionFilter::Answered if app.list_complete() => {
                "newest answer first"
            }
            crate::tui::app::DecisionFilter::Answered if !app.next.is_null() => {
                "more pages available"
            }
            _ => "",
        };
        let x = x
            + 2
            + tabs
                .iter()
                .map(|(tab, _)| tab.width() as u16 + 3)
                .sum::<u16>();
        line(
            frame,
            Rect::new(
                rect.x + x.min(rect.width),
                rect.y,
                rect.width.saturating_sub(x),
                rect.height,
            ),
            hint,
            p.style(Role::Muted),
        );
    }
    let mut y = if inbox { 3 } else { 1 };
    if !inbox && (!app.rows.is_empty() || app.loc.owner["unavailable_notice"].is_string()) {
        let count = |i: usize| app.loc.owner["needs_counts"][i].as_u64().unwrap_or(0);
        let header = format!(
            "Needs you  {} · {} waiting on a reply · {} blocked",
            crate::vocabulary::counted(count(0), "decision"),
            count(2),
            count(1),
        );
        heading(frame, row_within(area, y), &header, p);
        y += 2;
        if let Some(notice) = app.loc.owner["unavailable_notice"].as_str() {
            for project in app.loc.owner["projects"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|r| r["error"].is_object())
            {
                let path = project["project"].as_str().unwrap();
                let key = app.distinct_key(path);
                let name = app.label(path);
                let project_name = if key.is_empty() {
                    name.to_owned()
                } else {
                    format!("{key}  {name}")
                };
                let error = &project["error"];
                let message = error["message"]
                    .as_str()
                    .unwrap()
                    .split(": ")
                    .next()
                    .unwrap()
                    .trim_end_matches('.');
                let title = Paragraph::new(styled(
                    clean(&format!("! {project_name} — {message}.")),
                    p.style(Role::Failure).bold(),
                ))
                .wrap(Wrap { trim: true });
                let mut block =
                    super::workspace::columns(super::workspace::below(area, y), 2, area.width);
                block.height = block.height.min(title.line_count(block.width) as u16);
                frame.render_widget(title, block);
                y += block.height;
                let fix = error["fix"].as_str().unwrap();
                let body = Paragraph::new(styled(clean(fix), p.style(Role::Text)))
                    .wrap(Wrap { trim: true });
                let mut block =
                    super::workspace::columns(super::workspace::below(area, y), 2, area.width);
                block.height = block.height.min(body.line_count(block.width) as u16);
                frame.render_widget(body, block);
                y += block.height;
            }
            if notice.contains("previously loaded work") {
                line(
                    frame,
                    row_within(area, y),
                    "  Showing previously loaded work.",
                    p.style(Role::Muted),
                );
                y += 1;
            }
            y += 1;
            if app.rows.is_empty() {
                return;
            }
        }
    }
    if app.rows.is_empty() {
        if app.busy()
            || (!inbox
                && app
                    .overview
                    .as_ref()
                    .is_some_and(|overview| !overview.status["in_progress_roots"].is_array()))
        {
            line(
                frame,
                row_within(area, y),
                " Loading…",
                p.style(Role::Accent),
            );
        } else if !app.error {
            let (heading, detail): (&str, &[&str]) = if inbox {
                (" No decisions", &[])
            } else if app.projects.is_empty() {
                (
                    "  No projects yet",
                    &[
                        " Register a directory to start tracking its work.",
                        " R registers this directory, or run ori project add in it.",
                    ],
                )
            } else {
                (
                    "  Nothing needs you right now",
                    &[
                        " No open decisions, no blocked tasks and no flows waiting on a reply.",
                        " Agents ask here when they need you.",
                    ],
                )
            };
            let indent = if inbox { browse_indent(area) } else { 2 };
            line(
                frame,
                row_within(area, y),
                &format!("{}{}", " ".repeat(indent.into()), heading.trim_start()),
                p.style(Role::Text).bold(),
            );
            let detail = detail
                .iter()
                .map(|text| {
                    Line::raw(format!(
                        "{}{}",
                        " ".repeat(indent.into()),
                        text.trim_start()
                    ))
                })
                .collect::<Vec<_>>();
            let rect = row_within(area, y + 2);
            frame.render_widget(
                Paragraph::new(detail)
                    .style(p.style(Role::Muted))
                    .wrap(Wrap { trim: false }),
                Rect::new(
                    rect.x,
                    rect.y,
                    rect.width,
                    area.bottom().saturating_sub(rect.y),
                ),
            );
        }
        return;
    }

    let height = usize::from(area.height.saturating_sub(y));
    if height < 3 {
        return;
    }
    let groups = groups(app, inbox);
    let rows = groups
        .iter()
        .flat_map(|group| {
            group.rows.iter().enumerate().map(|(i, &index)| QueueRow {
                index,
                heading: group.heading.as_str(),
                group_start: i == 0,
            })
        })
        .collect::<Vec<_>>();
    let selected = rows
        .iter()
        .position(|row| row.index == app.loc.index)
        .unwrap_or(0);
    let context = selected_line(
        app,
        &app.rows[app.loc.index],
        inbox,
        area.width
            .saturating_sub(ID_WIDTH + (browse_indent(area) + 2)),
    );
    let detail = usize::from(!context.is_empty() && owner_id_present(&app.rows[app.loc.index]));
    let right_columns_width = (area.width >= FULL_COLUMNS && !inbox).then(|| {
        rows.iter()
            .map(|row| &app.rows[row.index])
            .filter(|data| owner_id_present(data))
            .map(|data| {
                let (project, status, _) = project_and_status(app, data, area.width, now);
                (project.width() + status.width()) as u16 + COLUMN_GAP
            })
            .max()
            .unwrap_or(0)
    });
    let show_more = area.width >= 80;
    let mut used = 1
        + detail
        + usize::from(!rows[selected].heading.is_empty())
        + usize::from(show_more && selected + 1 < rows.len());
    let mut start = selected;
    while start > 0 {
        let extra = 1 + 2 * usize::from(rows[start].group_start && !rows[start].heading.is_empty());
        if used + extra > height {
            break;
        }
        start -= 1;
        used += extra;
    }
    let mut end = start;
    for (offset, row) in rows.iter().enumerate().skip(start) {
        let heading_rows = if offset == start && !row.heading.is_empty() {
            1
        } else if row.group_start && !row.heading.is_empty() {
            2
        } else {
            0
        };
        let needed = heading_rows + 1 + if offset == selected { detail } else { 0 };
        if needed + usize::from(show_more && offset + 1 < rows.len())
            > usize::from(area.height.saturating_sub(y))
        {
            break;
        }
        if heading_rows > 0 {
            y += heading_rows as u16 - 1;
            heading(frame, row_within(area, y), row.heading, p);
            y += 1;
        }
        let rect = row_within(area, y);
        let data = &app.rows[row.index];
        let current = offset == selected;
        if owner_id_present(data) {
            draw_row(frame, app, rect, data, right_columns_width, p, now);
        } else {
            line(
                frame,
                rect,
                &format!(
                    "{}{}",
                    " ".repeat(usize::from((browse_indent(area) + 2) + ID_WIDTH)),
                    row_title(data, Some(now))
                ),
                p.style(if data["more_decisions"] == true {
                    Role::Accent
                } else {
                    Role::Muted
                }),
            );
        }
        let rect = super::workspace::columns(rect, (browse_indent(area) + 2) - 1, rect.width);
        p.select(frame.buffer_mut(), rect, current);
        hits.push((rect, Hit::Open(row.index)));
        y += 1;
        if current && detail > 0 {
            let rect = row_within(area, y);
            let value = format!(
                "{}{context}",
                " ".repeat(usize::from((browse_indent(area) + 2) + ID_WIDTH))
            );
            line(frame, rect, &value, p.style(Role::Muted));
            hits.push((rect, Hit::Open(row.index)));
            y += 1;
        }
        end = offset + 1;
    }
    if show_more && end < rows.len() {
        let rest = &rows[end..];
        let labels = rest
            .iter()
            .filter(|row| row.group_start && !row.heading.is_empty())
            .map(|row| row.heading.split("  ").next().expect("section title"))
            .collect::<Vec<_>>();
        let count = rest
            .iter()
            .filter(|row| owner_id_present(&app.rows[row.index]))
            .count();
        let tail = if labels.is_empty() {
            String::new()
        } else {
            format!(": {}", labels.join(", "))
        };
        let noun = if count == 1 { "row" } else { "rows" };
        line(
            frame,
            row_within(area, area.height - 1),
            &format!("   ↓ {count} more {noun}{tail}"),
            p.style(Role::Muted),
        );
    }
}

fn owner_id_present(row: &Value) -> bool {
    super::super::app::owner_id(row).is_string()
}

fn draw_row(
    frame: &mut Frame,
    app: &App,
    rect: Rect,
    data: &Value,
    right_columns_width: Option<u16>,
    p: &Palette,
    now: Timestamp,
) {
    let (project, right, role) = if right_columns_width.is_some() {
        project_and_status(app, data, rect.width, now)
    } else {
        let (right, role) = right_column(
            data,
            rect.width
                >= if matches!(app.loc.view, View::Inbox(_)) {
                    72
                } else {
                    FULL_COLUMNS
                },
            now,
        );
        (String::new(), right, role)
    };
    let id = task_label(data);
    let row_width = rect.width.saturating_sub(browse_indent(rect) + 2);
    let id_limit =
        right_columns_width.map_or(row_width, |width| row_width.saturating_sub(width + 3));
    let id_width = ID_WIDTH.max(id.width() as u16 + 2).min(id_limit);
    let available = row_width.saturating_sub(id_width + 3);
    let right_width = right.width().min(usize::from(available)) as u16;
    let title_width = available.saturating_sub(
        right_width + project.width() as u16 + if project.is_empty() { 0 } else { COLUMN_GAP },
    );
    let title = tree::summary_line(&row_title(data, Some(now)), title_width);
    let span = |s: String, width: u16, role| {
        let pad = usize::from(width).saturating_sub(s.width());
        styled(s + &" ".repeat(pad), p.style(role))
    };
    let spans = vec![
        Span::raw(" ".repeat((browse_indent(rect) + 2).into())),
        span(tree::summary_line(&id, id_width), id_width, Role::Muted),
        styled(format!("{title}  "), p.style(Role::Text)),
        span(
            project,
            available.saturating_sub(right_width + title.width() as u16),
            Role::Muted,
        ),
        styled(tree::summary_line(&right, right_width), p.style(role)),
    ];
    frame.render_widget(Paragraph::new(Line::from(spans)), rect);
}
