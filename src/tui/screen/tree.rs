use super::*;

pub(super) fn middle(text: &str, cells: u16) -> String {
    let normalized = clean(text).replace(['\n', '\t'], " ");
    let text = normalized.as_str();
    let width = usize::from(cells);
    let span = Span::raw(text);
    if span.width() <= width || width < 3 {
        return summary_line(text, cells);
    }
    let head = summary_line(text, cells / 2);
    let mut remaining = width - Span::raw(&head).width();
    let mut start = text.len();
    for g in span
        .styled_graphemes(Style::default())
        .collect::<Vec<_>>()
        .iter()
        .rev()
    {
        let Some(rest) = remaining.checked_sub(Span::raw(g.symbol).width()) else {
            break;
        };
        start -= g.symbol.len();
        remaining = rest;
    }
    head + &text[start..]
}

pub(super) fn summary_line(text: &str, cells: u16) -> String {
    let text = clean(text).replace(['\n', '\t'], " ");
    let span = Span::raw(text.as_str());
    if span.width() <= usize::from(cells) {
        return text;
    }
    let mut remaining = usize::from(cells.saturating_sub(1));
    let mut result = String::new();
    for grapheme in span.styled_graphemes(Style::default()) {
        let Some(rest) = remaining.checked_sub(Span::raw(grapheme.symbol).width()) else {
            break;
        };
        result.push_str(grapheme.symbol);
        remaining = rest;
    }
    if cells > 0 {
        result.push('…');
    }
    result
}

fn blocks(row: &serde_json::Value) -> String {
    const TARGET_LIMIT: usize = 3;
    if row["blocking"] != true {
        return String::new();
    }
    let total = row["blocks_count"].as_u64().unwrap_or(0);
    if total == 0 {
        return "Blocks parent".into();
    }
    let targets = row["blocks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .take(TARGET_LIMIT)
        .collect::<Vec<_>>();
    if targets.is_empty() {
        return "Blocks".into();
    }
    let mut mark = format!("Blocks {}", targets.join(", "));
    let extra = total.saturating_sub(targets.len() as u64);
    if extra > 0 {
        mark.push_str(&format!(" +{extra}"));
    }
    mark
}

fn task_context(app: &App, row: &serde_json::Value, now: Timestamp) -> String {
    let detail = app.selected_preview();
    if let Some(error) = detail["error"].as_str() {
        return error.to_owned();
    }
    let mut parts = Vec::new();
    let blocked = row["status"] == "blocked";
    if blocked && let Some(reason) = detail["reason"].as_str() {
        parts.push(format!("“{reason}”"));
        if let Some(at) = detail["blocked_at"].as_str() {
            parts.push(format!("blocked {}", super::super::time::relative(at, now)));
        }
        return parts.join("  ");
    }
    if let Some(next) = detail["next"].as_str() {
        parts.push(format!("Next: {next}"));
    }
    if parts.is_empty()
        && let Some(assignee) = detail["assignee"].as_str().or(row["assignee"].as_str())
    {
        parts.push(format!("Assignee: {assignee}"));
    }
    if let Some(count) = detail["decisions"].as_u64().filter(|count| *count > 0) {
        let decisions = crate::vocabulary::counted(count, "decision");
        parts.push(format!("{decisions} open in this branch"));
    }
    parts.join("  ")
}

pub(super) fn status_role(state: &str) -> Role {
    match state {
        "blocked" => Role::Failure,
        "open" => Role::Needs,
        "paused" => Role::Attention,
        "closed" => Role::Success,
        "answered" | "planned" | "rejected" => Role::Muted,
        "in-progress" => Role::Accent,
        _ => Role::Text,
    }
}

pub(super) fn rows(
    frame: &mut Frame,
    app: &App,
    list: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    now: Timestamp,
) -> Option<String> {
    use super::workspace::{columns, more_rows, text, window};
    if list.is_empty() {
        return None;
    }
    if app.rows.is_empty() {
        let label = if app.error || app.unregistered {
            ""
        } else if app.busy() {
            " Loading tasks…"
        } else if app.filters_active() {
            " No tasks match this filter."
        } else if app.loc.view == View::Tree(crate::tui::app::TaskFilter::Archived)
            || app.loc.view == View::AllTasks(crate::tui::app::TaskFilter::Archived)
        {
            " No archived tasks."
        } else {
            " No open tasks."
        };
        text(frame, row_within(list, 0), label, p.style(Role::Muted));
        return None;
    }

    let workspace = matches!(app.loc.view, View::AllTasks(_));
    let segment = match app.loc.view {
        View::Tree(filter) | View::AllTasks(filter) => match filter {
            crate::tui::app::TaskFilter::Current => "open",
            crate::tui::app::TaskFilter::All => "all",
            crate::tui::app::TaskFilter::Archived => "archived",
        },
        _ => unreachable!("tree view"),
    };
    let groups =
        |i: usize| workspace && (i == 0 || app.rows[i]["project"] != app.rows[i - 1]["project"]);
    const STATUS_WIDTH: u16 = 13;
    const STATUS_GAP: u16 = 1;
    const MARKER_GAP: u16 = 2;
    const MIN_TITLE_WIDTH: u16 = 3;
    const MIN_LIST_WIDTH_WITH_BLOCKS: u16 = 90;
    const NEEDS_INPUT: &str = "• Needs input";
    let screen = frame.area();
    let disclosure_x = 5 + u16::from(list.x > screen.x);
    let id_x = disclosure_x + 2;
    // Leave one cell next to the rail and two at the terminal edge.
    let status_padding = 1 + u16::from(list.right() == screen.right());
    let status_end = list.width.saturating_sub(status_padding);
    let preview = task_context(app, &app.selected(), now);
    let has_preview = |index| index == app.loc.index && !preview.is_empty();
    let row_height = |index: usize| 1 + u16::from(groups(index)) + u16::from(has_preview(index));
    let capacity = list.height.saturating_sub(u16::from(workspace));
    let start = if workspace {
        0
    } else {
        usize::from(app.scroll).min(app.loc.index)
    };
    let visible = |capacity| {
        window(
            app.rows.len() - start,
            app.loc.index - start,
            capacity,
            |i| row_height(i + start),
        )
    };
    let mut shown = visible(capacity);
    if shown
        .last()
        .is_some_and(|(index, _)| start + index + 1 < app.rows.len())
    {
        shown = visible(capacity.saturating_sub(1));
    }
    for (index, _) in &mut shown {
        *index += start;
    }
    let carry_group = shown
        .first()
        .is_some_and(|&(index, _)| workspace && !groups(index));
    let status = if app.busy()
        || app.error
        || app.connection_notice().is_some()
        || !app.status.is_empty() && !workspace
    {
        None
    } else if app.filters_active() {
        let matches = app
            .rows
            .iter()
            .filter(|r| r["id"].is_string() && r["context"] != true)
            .count();
        let suffix = if app.rows.iter().any(|r| r["context"] == true) {
            ", ancestors dimmed"
        } else {
            ""
        };
        Some(format!("{matches} match{suffix}"))
    } else {
        let count = app.rows.iter().filter(|r| r["id"].is_string()).count();
        Some(format!("{count} shown · {segment}"))
    };
    for &(index, mut y) in &shown {
        let first = y == 0;
        if carry_group && !first {
            y += 1;
        }
        let row = &app.rows[index];
        let current = index == app.loc.index;
        let project = row["project"]
            .as_str()
            .or(app.loc.project.as_deref())
            .unwrap_or("");
        if groups(index) || carry_group && first {
            let start = app.rows[..index]
                .iter()
                .rposition(|r| r["project"] != project)
                .map_or(0, |i| i + 1);
            let count = app.rows[start..]
                .iter()
                .take_while(|r| r["project"] == project)
                .filter(|r| r["id"].is_string() && r["context"] != true)
                .count();
            let key = app.distinct_key(project);
            let suffix = format!("  {key}  {count} shown · {segment}");
            let name = summary_line(
                app.label(project),
                list.width.saturating_sub(suffix.width() as u16 + 1),
            );
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    styled(format!("  {name}"), p.style(Role::Text).bold()),
                    styled(suffix, p.style(Role::Muted)),
                ])),
                row_within(list, y),
            );
            y += 1;
        }
        let cell = row_within(list, y);
        let Some(id) = row["id"].as_str() else {
            text(
                frame,
                columns(cell, disclosure_x - 2, cell.width),
                &row_title(row, Some(now)),
                p.style(Role::Accent),
            );
            let cell = columns(cell, disclosure_x - 3, cell.width);
            p.select(frame.buffer_mut(), cell, current);
            hits.push((cell, Hit::Open(index)));
            continue;
        };
        let muted = row["context"] == true;
        let style = |role| p.style(if muted { Role::Muted } else { role });
        let state = super::super::app::display_status(row).unwrap_or("");
        let chip = format!(
            "{} {}",
            crate::vocabulary::status_glyph(state),
            crate::vocabulary::status_label(state)
        );
        let status_width = STATUS_WIDTH.min(status_end);
        let status_x = status_end - status_width;
        let severity = match row["severity"].as_str().filter(|_| list.width >= 60) {
            Some("medium") => "Medium",
            Some("high") => "High",
            Some("critical") => "Critical",
            _ => "",
        };
        let blocks = if list.width >= MIN_LIST_WIDTH_WITH_BLOCKS {
            blocks(row)
        } else {
            String::new()
        };
        let needs_input =
            if list.width >= 60 && row["type"] != "decision" && row["needs_input"] == true {
                NEEDS_INPUT
            } else {
                ""
            };
        let severity_width = severity.width() as u16;
        let needs_width = needs_input.width() as u16;
        let other_markers_width = severity_width
            + needs_width
            + MARKER_GAP * (u16::from(severity_width > 0) + u16::from(needs_width > 0));
        let blocks_width = (blocks.width() as u16).min(status_x.saturating_sub(
            id_x + id.width() as u16 + 1 + MARKER_GAP + other_markers_width + STATUS_GAP,
        ));
        let mut content_end = status_x;
        let mut gap = STATUS_GAP;
        for (marker, width, role) in [
            (needs_input, needs_width, Role::Needs),
            (blocks.as_str(), blocks_width, Role::Muted),
            (
                severity,
                severity_width,
                if severity == "High" {
                    Role::Failure
                } else {
                    Role::Attention
                },
            ),
        ] {
            if width > 0 {
                content_end = content_end.saturating_sub(width + gap);
                text(
                    frame,
                    columns(cell, content_end, width),
                    marker,
                    style(role),
                );
                gap = MARKER_GAP;
            }
        }
        let prefix = if row["has_children"] != true {
            " "
        } else if row["expanded"] == true {
            "▾"
        } else {
            "▸"
        };
        let id_width = id
            .width()
            .min(usize::from(content_end.saturating_sub(id_x))) as u16;
        let depth = row["depth"].as_u64().unwrap_or(0).min(12) as u16;
        let indent = (depth * 2)
            .min(content_end.saturating_sub(id_x + id_width + 1 + MARKER_GAP + MIN_TITLE_WIDTH))
            & !1;
        let title_x = id_x + indent + id_width + 1;
        let title_end = content_end.saturating_sub(MARKER_GAP);
        let title_width = title_end.saturating_sub(title_x);
        let title = row_title(row, Some(now));
        let desc = row["desc"].as_str().unwrap_or("");
        let can_show_desc =
            !desc.is_empty() && list.width >= 90 && title.width() + 15 < usize::from(title_width);
        if let Some(flow) = app.overview.as_ref().and_then(|overview| {
            overview
                .flows
                .iter()
                .find(|flow| flow["project"] == project && flow["task_id"] == id)
        }) {
            let (badge, role) = super::workspace::flow_badge(flow["state"].as_str().unwrap_or(""));
            if flow["state"] != "closed" {
                text(
                    frame,
                    columns(cell, disclosure_x - 2, 1),
                    &badge.chars().take(1).collect::<String>(),
                    style(role),
                );
            }
        }
        text(
            frame,
            columns(cell, disclosure_x, indent),
            &"│ ".repeat(usize::from(indent / 2)),
            style(Role::Faint),
        );
        let disclosure = columns(cell, disclosure_x + indent, 2);
        text(frame, disclosure, prefix, style(Role::Muted));
        text(
            frame,
            columns(cell, id_x + indent, id_width),
            id,
            style(Role::Muted),
        );
        text(
            frame,
            columns(cell, title_x, title_width),
            &title,
            style(Role::Text),
        );
        if can_show_desc {
            let x = title_x + title.width() as u16 + 2;
            text(
                frame,
                columns(cell, x, title_end.saturating_sub(x)),
                desc,
                style(Role::Muted),
            );
        }
        text(
            frame,
            columns(cell, status_x, status_width),
            &chip,
            style(status_role(state)),
        );
        if has_preview(index) {
            let detail = columns(
                row_within(list, y + 1),
                title_x.min(if list.x == 0 { 12 } else { 18 }),
                status_end.saturating_sub(title_x.min(if list.x == 0 { 12 } else { 18 })),
            );
            let preview = preview.split_once("”  blocked ").map_or_else(
                || {
                    let mut parts = preview.split("  ").collect::<Vec<_>>();
                    while parts.len() > 1 && parts.join("  ").width() > usize::from(detail.width) {
                        parts.pop();
                    }
                    summary_line(&parts.join("  "), detail.width)
                },
                |(quote, age)| {
                    let suffix = format!("”  blocked {age}");
                    let width = detail.width.saturating_sub(suffix.width() as u16);
                    format!("{}{suffix}", summary_line(quote, width))
                },
            );
            text(frame, detail, &preview, p.style(Role::Muted));
        }
        let cell = columns(cell, disclosure_x - 3, cell.width);
        p.select(frame.buffer_mut(), cell, current);
        hits.push((
            Rect {
                height: 1 + u16::from(has_preview(index)),
                width: if workspace {
                    cell.width.saturating_sub(status_padding)
                } else {
                    cell.width
                },
                ..cell
            },
            Hit::Open(index),
        ));
        if row["has_children"] == true {
            hits.push((disclosure, Hit::TreeToggle(index)));
        }
    }
    if let Some(&(last, _)) = shown.last() {
        more_rows(frame, list, app.rows.len() - last - 1, p);
    }
    status
}
