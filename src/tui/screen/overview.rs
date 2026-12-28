use super::*;
use serde_json::Value;

pub(super) fn register_help() -> String {
    format!(
        "{} registers this directory, or run ori project add in it.",
        HintId::Register.chord()
    )
}

pub(super) fn context_path(app: &App, row: &Value, project: bool, width: u16) -> String {
    let project = if project {
        row["project"]
            .as_str()
            .or(app.loc.project.as_deref())
            .map(|path| app.label(path))
    } else {
        None
    };
    let mut parts = Vec::new();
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
    widgets::summary_line(&fit_path(row, project, &parts, width), width)
}

pub(super) fn fit_path(
    row: &Value,
    project: Option<&str>,
    mut parts: &[&str],
    width: u16,
) -> String {
    let mut omitted = row["ancestors_omitted"].as_u64().unwrap_or(0) > 0;
    loop {
        let path = project
            .into_iter()
            .chain(omitted.then_some("…"))
            .chain(parts.iter().copied())
            .collect::<Vec<_>>()
            .join(" / ");
        if path.width() <= usize::from(width) {
            return path;
        }
        if parts.len() <= 1 {
            return widgets::middle(&path, width);
        }
        parts = &parts[1..];
        omitted = true;
    }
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
        .expect("decision option count") as usize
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
            fitted.push((widgets::summary_line(&text, left), role));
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

fn right_column(app: &App, row: &Value, now: Timestamp, width: u16) -> Vec<(String, Role)> {
    let project = row["project"]
        .as_str()
        .map(|path| app.label(path))
        .unwrap_or("");
    let field_space = |minimum: u16| {
        let suffix = SEPARATOR.width() + project.width();
        if app.loc.project.is_none()
            && !project.is_empty()
            && suffix <= usize::from(width.saturating_sub(minimum))
        {
            (width - suffix as u16, project)
        } else {
            (width, "")
        }
    };
    let status_with_project = |status: String, role| {
        if app.loc.project.is_some() || project.is_empty() || project.width() > usize::from(width) {
            vec![(status, role)]
        } else if status.is_empty()
            || status.width() + SEPARATOR.width() + project.width() > usize::from(width)
        {
            vec![(project.to_owned(), Role::Ident)]
        } else {
            with_project(app, project, (status, role))
        }
    };
    match row["queue"].as_str() {
        Some("blocked") => status_with_project(
            crate::tui::model::severity_label(row["severity"].as_str().unwrap_or("blocked")),
            Role::Failure,
        ),
        Some("waiting") => {
            const WAITING: &str = " Waiting · ";
            let prefix_width = 1 + WAITING.width() as u16;
            let key = row["wait"]["key"].as_str().unwrap_or("");
            if key.is_empty() {
                let (_, project) = field_space("◐ Waiting".width() as u16);
                let mut parts = vec![("◐".into(), Role::Needs)];
                parts.extend(with_project(app, project, (" Waiting".into(), Role::Needs)));
                return parts;
            }
            let minimum = (key.width() as u16).min(workspace::MIN_WAIT_KEY_COLUMNS);
            let (mut available, project) = field_space(minimum);
            let mut parts = Vec::new();
            if available >= prefix_width + minimum {
                parts.push(("◐".into(), Role::Needs));
                parts.push((WAITING.into(), Role::Needs));
                available -= prefix_width;
            }
            parts.extend(with_project(
                app,
                project,
                (workspace::wait_text(key, available), Role::Needs),
            ));
            parts
        }
        Some("in_progress") => {
            let assignee = row["assignee"].as_str().unwrap_or(UNASSIGNED);
            let (available, project) = field_space(1);
            with_project(
                app,
                project,
                (widgets::summary_line(assignee, available), Role::Muted),
            )
        }
        _ if row["type"] == "decision" => {
            if matches!(app.loc.view, View::Inbox(_)) {
                let status = crate::presentation::display_status(row).unwrap_or("");
                status_with_project(
                    crate::presentation::status_label(status).to_owned(),
                    status_role(status),
                )
            } else if app.loc.project.is_some() {
                vec![(age(row, "created_at", now), Role::Muted)]
            } else {
                status_with_project(String::new(), Role::Muted)
            }
        }
        _ => Vec::new(),
    }
}

const UNASSIGNED: &str = "unassigned";
const CALM: &str = "Nothing needs you right now";

/// In All Projects a row also names its project.
fn with_project(app: &App, project: &str, part: (String, Role)) -> Vec<(String, Role)> {
    let mut parts = vec![part];
    if app.loc.project.is_none() && !project.is_empty() {
        parts.push((SEPARATOR.to_owned(), Role::Muted));
        parts.push((project.to_owned(), Role::Ident));
    }
    parts
}

struct Group {
    heading: String,
    rows: Vec<usize>,
}

fn groups(app: &App) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    if let View::Inbox(filter) = app.loc.view {
        let hint = filter.order_hint(app);
        let separator = if hint.is_empty() { "" } else { SEPARATOR };
        let counts = app
            .loc
            .project
            .is_none()
            .then(|| app.project_counts(filter.count_field()));
        let mut start = 0;
        for group in app.rows.chunk_by(|a, b| a["project"] == b["project"]) {
            let project = group[0]["project"]
                .as_str()
                .or(app.loc.project.as_deref())
                .unwrap_or("");
            let end = start + group.len();
            let count = match &counts {
                Some(counts) => counts(project),
                None => app.project_count(project, filter.count_field()),
            };
            groups.push(Group {
                heading: format!(
                    "{}{SEPARATOR}{}{separator}{hint}",
                    app.label(project),
                    filter.count_label(count as usize),
                ),
                rows: (start..end).collect(),
            });
            start = end;
        }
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

/// The first selectable row of a view over several projects with two or more unreadable ones.
pub(super) fn unavailable_line(
    frame: &mut Frame,
    app: &App,
    rect: Rect,
    selected: bool,
    output: &mut Output,
    p: &DrawContext<'_>,
) {
    let projects = app.unavailable_rows();
    let names = projects
        .iter()
        .map(|row| app.label(row["project"].as_str().expect("project path")))
        .collect::<Vec<_>>()
        .join(", ");
    widgets::text(
        frame,
        rect,
        &format!(" ! {} · {names}", unavailable_title(projects.len())),
        p.style(Role::Failure),
    );
    p.select(frame.buffer_mut(), rect, selected);
    output.targets.push((
        rect,
        Hit::Cmd(Command::Navigate(Navigation::UnavailableProjects)),
    ));
}

/// The layer over the list that gives each unreadable project its cause and fix.
pub(super) fn unavailable_layer(
    frame: &mut Frame,
    output: &mut Output,
    app: &App,
    area: Rect,
    p: &DrawContext<'_>,
) {
    let projects = app.unavailable_rows();
    if projects.is_empty() {
        return;
    }
    let width = area.width.min(UNAVAILABLE_LAYER_COLUMNS);
    let inner = super::chrome::modal(
        frame,
        area,
        width,
        area.height,
        &unavailable_title(projects.len()),
        None,
        p,
    );
    let text_width = inner.width.saturating_sub(2);
    let blocks = projects
        .iter()
        .map(|row| {
            let name = app.label(row["project"].as_str().expect("project path"));
            let error = &row["error"];
            let cause = super::widgets::error_headline(error);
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
    let cursor = app.unavailable_cursor.min(blocks.len() - 1);
    let height_of = |index: usize| blocks[index].2.0 + blocks[index].2.1;
    let shown = widgets::list(
        blocks.len(),
        app.unavailable_viewport.anchor(cursor),
        inner.height,
        height_of,
        |_| None,
        |_| false,
        false,
    );
    output.outcome.unavailable = Some(shown.rows.first().map_or(0, |&(i, _)| i));
    for (index, y) in shown.rows {
        let (heading, detail, (heading_rows, detail_rows)) = &blocks[index];
        let available = inner.height - y;
        let heading_rows = (*heading_rows).min(available);
        let detail_rows = (*detail_rows).min(available - heading_rows);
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
    }
}

const SECTION_MIN_ROWS: u16 = 3; // Heading and a two-line record.

pub(super) fn minimum_rows(app: &App) -> u16 {
    1 + SECTION_MIN_ROWS + u16::from(app.loc.owner["stale_work"] == true)
}

pub(super) fn render(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &DrawContext<'_>,
    now: Timestamp,
    calm: bool,
) {
    let inbox = matches!(app.loc.view, View::Inbox(_));
    let mut y = 1;
    if app.availability().any {
        if app.loc.owner["stale_work"] == true {
            widgets::text(
                frame,
                row_within(area, y),
                "  Showing previously loaded work.",
                p.style(Role::Muted),
            );
            y += 1;
        }
        if app.rows.is_empty() && !inbox {
            return;
        }
    } else if calm {
        widgets::text(
            frame,
            widgets::columns(row_within(area, y), 2, area.width),
            CALM,
            p.style(Role::Text).bold(),
        );
        y += 1;
    }
    if app.rows.is_empty() {
        if app.has_load_more_row() {
            let line = row_within(area, y);
            let cell = widgets::columns(line, 1, line.width.saturating_sub(2));
            widgets::load_more_row(frame, app, cell, GLYPH_COLUMN - 1, output, p);
        } else if app.browse_error().is_none() {
            let (heading, detail): (&str, &[&str]) = if inbox {
                (" No decisions", &[])
            } else if app.projects.is_empty() {
                (
                    "  No projects yet",
                    &[
                        " Register a directory to start tracking its work.",
                        &format!(" {}", register_help()),
                    ],
                )
            } else {
                (
                    CALM,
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
            widgets::text(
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
    if height < usize::from(SECTION_MIN_ROWS) {
        return;
    }
    let groups = groups(app);
    let mut rows = groups
        .iter()
        .flat_map(|group| {
            group.rows.iter().enumerate().map(|(i, &index)| QueueRow {
                index,
                heading: group.heading.as_str(),
                group_start: i == 0,
            })
        })
        .collect::<Vec<_>>();
    if app.has_load_more_row() {
        rows.push(QueueRow {
            index: app.rows.len(),
            heading: rows.last().expect("decision row").heading,
            group_start: false,
        });
    }
    let terminal_width = frame.area().width;
    let show_more = terminal_width >= MORE_ROWS_MIN_TERMINAL_WIDTH;
    let id_column = widgets::id_column_width(&app.rows);
    let height_of = |row: &QueueRow| {
        1 + usize::from(
            app.rows
                .get(row.index)
                .is_some_and(|data| stacked(app, data, (terminal_width, area.width), now)),
        )
    };
    let shown = widgets::list(
        rows.len(),
        app.viewport.anchor(app.loc.index),
        height as u16,
        |i| height_of(&rows[i]) as u16,
        |i| (!rows[i].heading.is_empty()).then_some(u16::from(rows[i].group_start)),
        |i| {
            rows[i].index == app.rows.len()
                || app
                    .rows
                    .get(rows[i].index)
                    .is_some_and(crate::tui::picker::page_row)
        },
        show_more,
    );
    let origin = y;
    for (offset, top) in shown.rows {
        let row = &rows[offset];
        y = origin + top;
        let heading_rows = usize::from((top == 0 || row.group_start) && !row.heading.is_empty());
        if heading_rows > 0 {
            y += heading_rows as u16 - 1;
            let section = crate::tui::app::NEEDS_SECTIONS.iter().find(|section| {
                !inbox
                    && app
                        .rows
                        .get(row.index)
                        .is_some_and(|data| data["queue"] == section.queue)
            });
            let count = section
                .and_then(|section| section.count)
                .and_then(|field| app.loc.owner["counts"][field].as_u64());
            let label = if section.is_some() {
                row.heading.to_uppercase()
            } else {
                row.heading.to_owned()
            };
            let line = row_within(area, y);
            if let Some(total) = count {
                widgets::text(
                    frame,
                    line,
                    &format!(" ── {label} ── {total}"),
                    p.style(Role::Accent).bold(),
                );
            } else {
                widgets::section_heading(frame, line, &label, p);
            }
            y += 1;
        }
        let rect = row_within(area, y);
        let row_height = height_of(row).min(usize::from(area.height.saturating_sub(y)));
        let Some(data) = app.rows.get(row.index) else {
            let cell = widgets::columns(rect, 1, rect.width.saturating_sub(2));
            widgets::load_more_row(frame, app, cell, GLYPH_COLUMN - 1, output, p);
            continue;
        };
        let current = offset == app.loc.index;
        output.placement.row(
            row.index,
            Rect {
                height: row_height as u16,
                ..rect
            },
        );
        if let Some(i) = data["needs_more"].as_u64() {
            let cell = widgets::columns(rect, 1, rect.width.saturating_sub(2));
            let label =
                crate::tui::picker::ListPage::continuation_label(app.loading_section(i as usize));
            widgets::more_row(
                frame,
                cell,
                GLYPH_COLUMN - 1,
                (label, current, Hit::Preview(row.index)),
                output,
                p,
            );
            continue;
        } else if owner_id_present(data) {
            let second = (row_height > 1).then(|| row_within(area, y + 1));
            draw_row(
                frame,
                (app, &mut output.outcome.animated),
                rect,
                (data, id_column),
                second,
                p,
                now,
            );
        } else {
            widgets::text(
                frame,
                rect,
                &format!(
                    "{}{}",
                    " ".repeat(usize::from((browse_indent(area) + 2) + id_column)),
                    row_title(data, Some(now))
                ),
                p.style(Role::Muted),
            );
        }
        let mut rect = super::widgets::columns(rect, 1, rect.width.saturating_sub(2));
        rect.height = row_height as u16;
        p.select(frame.buffer_mut(), rect, current);
        output.targets.push((rect, Hit::Open(row.index)));
    }
    if let Some(end) = shown.tail_start {
        let rest = &rows[end..];
        let labels = rest
            .iter()
            .filter(|row| row.group_start && !row.heading.is_empty())
            .map(|row| {
                if inbox {
                    row.heading
                        .split_once("  ")
                        .map_or(row.heading, |(prefix, _)| prefix)
                } else {
                    row.heading
                }
            })
            .collect::<Vec<_>>();
        let count = rest
            .iter()
            .filter(|row| app.rows.get(row.index).is_some_and(owner_id_present))
            .count();
        let tail = if labels.is_empty() {
            String::new()
        } else {
            format!(": {}", labels.join(", "))
        };
        let rows = crate::presentation::counted(count as u64, "more row");
        widgets::text(
            frame,
            row_within(area, area.height - 1),
            &format!("   ↓ {rows}{tail}"),
            p.style(Role::Muted),
        );
    }
}

/// The narrowest terminal that spends a list line on the count of the rows below.
const MORE_ROWS_MIN_TERMINAL_WIDTH: u16 = 80;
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
fn task_flow_mark(
    app: &App,
    animated: &mut bool,
    p: &Palette,
    data: &Value,
) -> Option<(&'static str, Style)> {
    if !matches!(data["queue"].as_str(), Some("blocked" | "in_progress")) {
        return None;
    }
    let state = crate::presentation::flow_state(data);
    Some(workspace::flow_mark(app, animated, p, state))
}

fn draw_row(
    frame: &mut Frame,
    (app, animated): (&App, &mut bool),
    rect: Rect,
    (data, id_column): (&Value, u16),
    second: Option<Rect>,
    p: &Palette,
    now: Timestamp,
) {
    let waiting = data["queue"] == "waiting";
    let id_width = id_column.min(rect.width.saturating_sub(12));
    let title_x = ID_AFTER_GLYPH_COLUMN + id_width + 1;
    let title = row_title(data, Some(now));
    let (glyph, role) = match data["queue"].as_str() {
        Some("blocked") => (None, Role::Failure),
        Some("waiting") => (
            Some(workspace::flow_mark(app, animated, p, "waiting")),
            Role::Needs,
        ),
        Some("in_progress") => (None, Role::Progress),
        _ if data["type"] == "decision" && data["resolution"] != "answered" => (
            Some((OPEN_DECISION_GLYPH, p.style(Role::Needs))),
            Role::Needs,
        ),
        _ => {
            let status = crate::presentation::display_status(data).unwrap_or("");
            (
                Some((
                    crate::presentation::status_glyph(status),
                    p.style(status_role(status)),
                )),
                status_role(status),
            )
        }
    };
    let id = task_label(data);
    let measurable =
        |parts: &[(String, Role)]| parts.iter().map(|(text, _)| text.width()).sum::<usize>() as u16;
    let max_right = if let Some(second) = second {
        second.width.saturating_sub(title_x + 1)
    } else if waiting || (data["queue"] == "in_progress" && app.loc.project.is_none()) {
        let title_keep = title.width().min(24) as u16;
        rect.width.saturating_sub(title_x + title_keep + 2 + 1)
    } else if app.loc.project.is_none() {
        let title_keep = title.width().min(MIN_TASK_TITLE_CELLS) as u16;
        rect.width.saturating_sub(title_x + title_keep + 2)
    } else {
        rect.width / 3
    };
    let right = fit_parts(right_column(app, data, now, max_right), max_right);
    let right_width = measurable(&right);
    let spans = Line::from(
        right
            .into_iter()
            .enumerate()
            .map(|(at, (text, role))| {
                let style = if waiting && at == 0 && text == "◐" {
                    workspace::flow_mark(app, animated, p, "waiting").1
                } else {
                    p.style(role)
                };
                styled(text, style)
            })
            .collect::<Vec<_>>(),
    );
    let has_glyph = glyph.is_some();
    if let Some((glyph, style)) = glyph {
        widgets::text(frame, widgets::columns(rect, GLYPH_COLUMN, 1), glyph, style);
    }
    let mark = task_flow_mark(app, animated, p, data);
    let id_x = if has_glyph {
        ID_AFTER_GLYPH_COLUMN
    } else {
        GLYPH_COLUMN
    };
    let draw_mark = |frame: &mut Frame| {
        if let Some((glyph, style)) = mark {
            widgets::text(
                frame,
                widgets::columns(rect, id_x + id_width + 1, 1),
                glyph,
                style,
            );
        }
    };
    if let Some(second) = second {
        widgets::text(
            frame,
            widgets::columns(rect, id_x, id_width),
            &id,
            p.style(role),
        );
        draw_mark(frame);
        widgets::text(
            frame,
            widgets::columns(rect, title_x, rect.width.saturating_sub(title_x + 1)),
            &title,
            p.style(role),
        );
        frame.render_widget(
            Paragraph::new(spans),
            widgets::columns(second, title_x, right_width),
        );
        return;
    }
    let right_x = rect.width.saturating_sub(right_width + 1);
    widgets::text(
        frame,
        widgets::columns(rect, id_x, id_width),
        &id,
        p.style(role),
    );
    draw_mark(frame);
    widgets::text(
        frame,
        widgets::columns(rect, title_x, right_x.saturating_sub(title_x + 1)),
        &title,
        p.style(role),
    );
    frame.render_widget(
        Paragraph::new(spans),
        widgets::columns(rect, right_x, right_width),
    );
}

/// Whether a row's right-hand fields move to a second line (book T20).
fn stacked(app: &App, data: &Value, (terminal, width): (u16, u16), now: Timestamp) -> bool {
    owner_id_present(data)
        && terminal < super::WIDE_ROW_WIDTH
        && (data["queue"] == "waiting"
            || right_column(app, data, now, width)
                .iter()
                .map(|(text, _)| text.width())
                .sum::<usize>() as u16
                > width / 3)
}
