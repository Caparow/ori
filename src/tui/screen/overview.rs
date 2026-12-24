use super::*;
use serde_json::Value;

fn line(frame: &mut Frame, rect: Rect, text: &str, style: Style) {
    frame.render_widget(
        Paragraph::new(styled(tree::summary_line(text, rect.width), style)),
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

/// The parts cut to `width` columns: the part that overflows ends in an ellipsis, later parts are dropped.
fn fit_parts(parts: Vec<(String, Role)>, width: u16) -> Vec<(String, Role)> {
    let mut left = width;
    let mut fitted = Vec::new();
    for (text, role) in parts {
        let columns = text.width() as u16;
        if columns <= left {
            left -= columns;
            fitted.push((text, role));
        } else {
            fitted.push((tree::summary_line(&text, left), role));
            break;
        }
    }
    fitted
}

fn age(row: &Value, key: &str, now: Timestamp) -> String {
    row[key]
        .as_str()
        .map_or_else(String::new, |at| super::super::time::relative(at, now))
}

fn right_column(
    app: &App,
    row: &Value,
    now: Timestamp,
    wait_key_columns: u16,
) -> Vec<(String, Role)> {
    let project = row["project"]
        .as_str()
        .map(|path| app.label(path))
        .unwrap_or("");
    match row["queue"].as_str() {
        Some("blocked") => with_project(
            app,
            project,
            (
                severity_label(row["severity"].as_str().unwrap_or("blocked")),
                Role::Failure,
            ),
        ),
        Some("waiting") => with_project(
            app,
            project,
            (
                format!(
                    "await: {}",
                    tree::summary_line(row["wait"]["key"].as_str().unwrap_or(""), wait_key_columns)
                ),
                Role::Needs,
            ),
        ),
        Some("in_progress") => {
            let assignee = row["assignee"].as_str().unwrap_or(UNASSIGNED);
            let mut parts = vec![(assignee.to_owned(), Role::Muted)];
            if app.loc.project.is_none() {
                parts.push((" · ".to_owned(), Role::Muted));
                parts.push((project.to_owned(), Role::Ident));
            }
            parts
        }
        _ if row["type"] == "decision" => {
            if matches!(app.loc.view, View::Inbox(_)) {
                let status = crate::vocabulary::display_status(row).unwrap_or("");
                let mut parts = vec![(
                    crate::vocabulary::status_label(status).to_owned(),
                    status_role(status),
                )];
                if app.loc.project.is_none() {
                    parts.push((" · ".to_owned(), Role::Muted));
                    parts.push((project.to_owned(), Role::Ident));
                }
                parts
            } else if app.loc.project.is_some() {
                vec![(age(row, "created_at", now), Role::Muted)]
            } else {
                vec![(project.to_owned(), Role::Ident)]
            }
        }
        _ => Vec::new(),
    }
}

const WAIT_KEY_COLUMNS: u16 = 10;
const UNASSIGNED: &str = "unassigned";

pub(super) fn severity_label(severity: &str) -> String {
    let mut chars = severity.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// In All Projects a row also names its project.
fn with_project(app: &App, project: &str, part: (String, Role)) -> Vec<(String, Role)> {
    let mut parts = vec![part];
    if app.loc.project.is_none() {
        parts.push((" · ".to_owned(), Role::Muted));
        parts.push((project.to_owned(), Role::Ident));
    }
    parts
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
            _ => "decision",
        };
        groups.extend(
            app.grouped_decisions(&app.rows)
                .into_iter()
                .map(|(project, rows)| Group {
                    heading: format!(
                        "{} · {} {noun}{}{}",
                        app.label(project),
                        rows.len(),
                        if rows.len() == 1 || noun != "decision" {
                            ""
                        } else {
                            "s"
                        },
                        match app.loc.view {
                            View::Inbox(crate::tui::app::DecisionFilter::Open) => " · oldest first",
                            View::Inbox(crate::tui::app::DecisionFilter::Answered)
                                if app.list_complete() =>
                                " · newest answer first",
                            View::Inbox(crate::tui::app::DecisionFilter::Answered)
                                if !app.next.is_null() =>
                                " · more pages available",
                            _ => "",
                        }
                    ),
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

const UNAVAILABLE_LAYER_COLUMNS: u16 = 100;
const UNAVAILABLE_LAYER_KEYS: &str = "↑↓ select · r retry · esc or backspace back";
const UNAVAILABLE_LAYER_CHROME_ROWS: u16 = 2;

/// The first selectable row of a view over several projects with two or more unreadable ones.
pub(super) fn unavailable_line(
    frame: &mut Frame,
    app: &App,
    rect: Rect,
    selected: bool,
    hits: &mut Hits,
    p: &DrawContext<'_>,
) {
    let projects = app.unavailable_rows();
    let names = projects
        .iter()
        .map(|row| app.label(row["project"].as_str().expect("project path")))
        .collect::<Vec<_>>()
        .join(", ");
    line(
        frame,
        rect,
        &format!(" ! {} · {names}", unavailable_title(projects.len())),
        p.style(Role::Failure),
    );
    p.select(frame.buffer_mut(), rect, selected);
    hits.push((
        rect,
        Hit::Cmd(Command::Navigate(Navigation::UnavailableProjects)),
    ));
}

/// The layer over the list that gives each unreadable project its cause and fix.
pub(super) fn unavailable_layer(frame: &mut Frame, app: &App, area: Rect, p: &DrawContext<'_>) {
    let projects = app.unavailable_rows();
    if projects.is_empty() {
        return;
    }
    let width = area.width.min(UNAVAILABLE_LAYER_COLUMNS);
    let inner = super::shell::modal(
        frame,
        area,
        width,
        area.height,
        &unavailable_title(projects.len()),
        p,
    );
    let text_width = inner.width.saturating_sub(2);
    let blocks = projects
        .iter()
        .map(|row| {
            let name = app.label(row["project"].as_str().expect("project path"));
            let error = &row["error"];
            let cause = super::workspace::error_headline(error);
            let fix = error["fix"].as_str().expect("project read error fix");
            let heading = Paragraph::new(Line::from(vec![
                styled(clean(name), p.style(Role::Text).bold()),
                styled(format!("  {}.", clean(cause)), p.style(Role::Failure)),
            ]))
            .wrap(Wrap { trim: true });
            let detail =
                Paragraph::new(styled(clean(fix), p.style(Role::Muted))).wrap(Wrap { trim: true });
            let heights = (
                heading.line_count(text_width) as u16,
                detail.line_count(text_width) as u16,
            );
            (heading, detail, heights)
        })
        .collect::<Vec<_>>();
    let available = inner.height.saturating_sub(UNAVAILABLE_LAYER_CHROME_ROWS);
    let cursor = app.unavailable_cursor.min(blocks.len() - 1);
    let height_of = |index: usize| blocks[index].2.0 + blocks[index].2.1;
    let mut start = cursor;
    let mut used = height_of(cursor);
    while start > 0 && used + height_of(start - 1) <= available {
        start -= 1;
        used += height_of(start);
    }
    let mut y = 0;
    for (index, (heading, detail, (heading_rows, detail_rows))) in
        blocks.into_iter().enumerate().skip(start)
    {
        if y + heading_rows + detail_rows > available {
            break;
        }
        let head = Rect::new(inner.x + 1, inner.y + y, text_width, heading_rows);
        let body = Rect::new(
            inner.x + 1,
            inner.y + y + heading_rows,
            text_width,
            detail_rows,
        );
        frame.render_widget(heading, head);
        frame.render_widget(detail, body);
        let block = Rect::new(
            inner.x,
            inner.y + y,
            inner.width,
            heading_rows + detail_rows,
        );
        p.select(frame.buffer_mut(), block, index == cursor);
        y += heading_rows + detail_rows;
    }
    line(
        frame,
        Rect::new(inner.x + 1, inner.bottom() - 1, text_width, 1),
        UNAVAILABLE_LAYER_KEYS,
        p.style(Role::Muted),
    );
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
    if let View::Inbox(state) = app.loc.view
        && is_short(frame.area())
    {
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
    let collapsed = app.unavailable_line_applies();
    let mut y = if inbox && is_short(frame.area()) {
        3
    } else {
        1
    };
    let unreadable: Vec<&Value> = app
        .overview
        .as_ref()
        .map(|overview| overview.projects())
        .into_iter()
        .flatten()
        .filter(|row| row["error"].is_object() && app.in_scope(row))
        .collect();
    if !unreadable.is_empty() {
        let notice = app.loc.owner["unavailable_notice"].as_str().unwrap_or("");
        for project in unreadable.into_iter().filter(|_| !collapsed) {
            let path = project["project"].as_str().expect("project path");
            let key = app.distinct_key(path);
            let name = app.label(path);
            let project_name = if key.is_empty() {
                name.to_owned()
            } else {
                format!("{key}  {name}")
            };
            let error = &project["error"];
            let message = super::workspace::error_headline(error);
            let title = Paragraph::new(styled(
                clean(&format!("! {project_name} could not be read: {message}.")),
                p.style(Role::Failure).bold(),
            ))
            .wrap(Wrap { trim: true });
            let mut block =
                super::workspace::columns(super::workspace::below(area, y), 2, area.width);
            block.height = block.height.min(title.line_count(block.width) as u16);
            frame.render_widget(title, block);
            y += block.height;
            let fix = error["fix"].as_str().expect("project read error fix");
            let body =
                Paragraph::new(styled(clean(fix), p.style(Role::Text))).wrap(Wrap { trim: true });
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
        y += u16::from(!collapsed);
        if app.rows.is_empty() && !inbox {
            return;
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
            if !inbox
                && !app.projects.is_empty()
                && area.width >= 40
                && area.height.saturating_sub(y) >= 6
            {
                let body = Paragraph::new(vec![
                    Line::from(styled(heading.trim(), p.style(Role::Text)).bold()),
                    Line::from(styled(detail[0].trim(), p.style(Role::Muted))),
                    Line::from(styled(detail[1].trim(), p.style(Role::Muted))),
                ])
                .wrap(Wrap { trim: true });
                let width = area.width - 4;
                let height = (body.line_count(width - 2) as u16 + 2).min(area.height - y);
                let rect = Rect::new(area.x + 2, area.y + y, width, height);
                p.fill(frame.buffer_mut(), rect);
                let box_widget = Block::default()
                    .borders(Borders::ALL)
                    .border_style(p.style(Role::Faint));
                let inner = box_widget.inner(rect);
                frame.render_widget(box_widget, rect);
                frame.render_widget(body, inner);
                return;
            }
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
    let show_more = area.width >= 80;
    let id_column = workspace::id_column_width(&app.rows);
    let terminal_width = frame.area().width;
    let height_of = |row: &QueueRow| {
        1 + usize::from(stacked(
            app,
            &app.rows[row.index],
            (terminal_width, area.width),
            now,
        ))
    };
    let mut used = height_of(&rows[selected])
        + usize::from(!rows[selected].heading.is_empty())
        + usize::from(show_more && selected + 1 < rows.len());
    let mut start = selected;
    while start > 0 {
        let extra = height_of(&rows[start - 1])
            + usize::from(rows[start].group_start && !rows[start].heading.is_empty());
        if used + extra > height {
            break;
        }
        start -= 1;
        used += extra;
    }
    let mut end = start;
    for (offset, row) in rows.iter().enumerate().skip(start) {
        let heading_rows = if (offset == start || row.group_start) && !row.heading.is_empty() {
            1
        } else {
            0
        };
        let row_height = height_of(row);
        let needed = heading_rows + row_height;
        if needed + usize::from(show_more && offset + 1 < rows.len())
            > usize::from(area.height.saturating_sub(y))
        {
            break;
        }
        if heading_rows > 0 {
            y += heading_rows as u16 - 1;
            let label = if inbox {
                row.heading.to_owned()
            } else {
                let title = row.heading.split("  ").next().unwrap_or("");
                if matches!(
                    title,
                    "Decisions" | "Blocked" | "Waiting on a reply" | "In progress"
                ) {
                    title.to_uppercase()
                } else {
                    title.to_owned()
                }
            };
            super::workspace::section_heading(frame, row_within(area, y), &label, p);
            y += 1;
        }
        let rect = row_within(area, y);
        let data = &app.rows[row.index];
        let current = offset == selected;
        if owner_id_present(data) {
            let second = (row_height > 1).then(|| row_within(area, y + 1));
            draw_row(frame, app, rect, (data, id_column), second, p, now);
        } else {
            line(
                frame,
                rect,
                &format!(
                    "{}{}",
                    " ".repeat(usize::from((browse_indent(area) + 2) + id_column)),
                    row_title(data, Some(now))
                ),
                p.style(if data["more_decisions"] == true {
                    Role::Accent
                } else {
                    Role::Muted
                }),
            );
        }
        let mut rect = super::workspace::columns(rect, 1, rect.width.saturating_sub(2));
        rect.height = row_height as u16;
        p.select(frame.buffer_mut(), rect, current);
        hits.push((rect, Hit::Open(row.index)));
        y += row_height as u16;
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

const OPEN_DECISION_GLYPH: &str = "?";

fn owner_id_present(row: &Value) -> bool {
    super::super::app::owner_id(row).is_string()
}

/// Where a row's first glyph sits; a row without one starts its ID here.
const GLYPH_COLUMN: u16 = 2;
/// Where the ID starts after a first glyph and its space; titles of all groups start after it.
const ID_AFTER_GLYPH_COLUMN: u16 = 4;

/// Blocked and in-progress rows are task rows and carry the flow mark; decision rows and the
/// rows about waiting flows do not (book S8).
fn task_flow_mark(app: &App, p: &Palette, data: &Value) -> Option<(&'static str, Style)> {
    if !matches!(data["queue"].as_str(), Some("blocked" | "in_progress")) {
        return None;
    }
    let state = crate::vocabulary::flow_state(data);
    Some(workspace::flow_mark(app, p, state))
}

fn draw_row(
    frame: &mut Frame,
    app: &App,
    rect: Rect,
    (data, id_column): (&Value, u16),
    second: Option<Rect>,
    p: &Palette,
    now: Timestamp,
) {
    let right = right_column(
        app,
        data,
        now,
        if second.is_some() {
            u16::MAX
        } else {
            WAIT_KEY_COLUMNS
        },
    );
    let (glyph, role) = match data["queue"].as_str() {
        Some("blocked") => (None, Role::Failure),
        Some("waiting") => (Some(workspace::flow_mark(app, p, "waiting")), Role::Needs),
        Some("in_progress") => (None, Role::Progress),
        _ if data["type"] == "decision" && data["resolution"] != "answered" => (
            Some((OPEN_DECISION_GLYPH, p.style(Role::Needs))),
            Role::Needs,
        ),
        _ => {
            let status = crate::vocabulary::display_status(data).unwrap_or("");
            (
                Some((
                    crate::vocabulary::status_glyph(status),
                    p.style(status_role(status)),
                )),
                status_role(status),
            )
        }
    };
    let id = task_label(data);
    let right_text_width = right.iter().map(|(text, _)| text.width()).sum::<usize>() as u16;
    let right_width = if second.is_some() {
        right_text_width
    } else {
        right_text_width.min(rect.width / 3)
    };
    let right = fit_parts(right, right_width);
    let spans = Line::from(
        right
            .into_iter()
            .enumerate()
            .map(|(at, (text, role))| {
                let style = if at == 0 && data["queue"] == "blocked" {
                    workspace::status_style(app, p, "blocked")
                } else {
                    p.style(role)
                };
                styled(text, style)
            })
            .collect::<Vec<_>>(),
    );
    let has_glyph = glyph.is_some();
    if let Some((glyph, style)) = glyph {
        workspace::text(
            frame,
            workspace::columns(rect, GLYPH_COLUMN, 1),
            glyph,
            style,
        );
    }
    let mark = task_flow_mark(app, p, data);
    let id_x = if has_glyph {
        ID_AFTER_GLYPH_COLUMN
    } else {
        GLYPH_COLUMN
    };
    let title_x = |id_width: u16| ID_AFTER_GLYPH_COLUMN + id_width + 1;
    let draw_mark = |frame: &mut Frame, id_width: u16| {
        if let Some((glyph, style)) = mark {
            workspace::text(
                frame,
                workspace::columns(rect, id_x + id_width + 1, 1),
                glyph,
                style,
            );
        }
    };
    if let Some(second) = second {
        let id_width = id_column.min(rect.width.saturating_sub(12));
        workspace::text(
            frame,
            workspace::columns(rect, id_x, id_width),
            &id,
            p.style(role),
        );
        draw_mark(frame, id_width);
        workspace::text(
            frame,
            workspace::columns(
                rect,
                title_x(id_width),
                rect.width.saturating_sub(title_x(id_width) + 1),
            ),
            &row_title(data, Some(now)),
            p.style(role),
        );
        frame.render_widget(
            Paragraph::new(spans),
            workspace::columns(second, title_x(id_width), right_text_width),
        );
        return;
    }
    let right_x = rect.width.saturating_sub(right_width + 1);
    let id_width = id_column.min(right_x.saturating_sub(12));
    workspace::text(
        frame,
        workspace::columns(rect, id_x, id_width),
        &id,
        p.style(role),
    );
    draw_mark(frame, id_width);
    workspace::text(
        frame,
        workspace::columns(
            rect,
            title_x(id_width),
            right_x.saturating_sub(title_x(id_width) + 1),
        ),
        &row_title(data, Some(now)),
        p.style(role),
    );
    frame.render_widget(
        Paragraph::new(spans),
        workspace::columns(rect, right_x, right_width),
    );
}

/// Whether a row's right-hand fields move to a second line (book T20).
fn stacked(app: &App, data: &Value, (terminal, width): (u16, u16), now: Timestamp) -> bool {
    owner_id_present(data)
        && terminal < super::WIDE_ROW_WIDTH
        && right_column(app, data, now, u16::MAX)
            .iter()
            .map(|(text, _)| text.width())
            .sum::<usize>() as u16
            > width / 3
}
