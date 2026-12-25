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

/// `[done/total]` of the children: the count of finished children is Success, the rest Muted.
pub(super) fn progress_spans(
    row: &serde_json::Value,
    p: &Palette,
    muted: bool,
) -> Vec<Span<'static>> {
    let Some(progress) = ChildProgress::of(row) else {
        return Vec::new();
    };
    let role = |role| p.style(if muted { Role::Muted } else { role });
    let [open, done, close] = progress.pieces;
    if progress.complete {
        return vec![styled(format!("{open}{done}{close}"), role(Role::Success))];
    }
    if progress.untouched {
        return vec![styled(format!("{open}{done}{close}"), role(Role::Muted))];
    }
    vec![
        styled(open, role(Role::Muted)),
        styled(done, role(Role::Success).bold()),
        styled(close, role(Role::Muted)),
    ]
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

const MAX_TREE_INDENT_DEPTH: u16 = 10;

fn has_later_sibling(
    rows: &[serde_json::Value],
    index: usize,
    level: u16,
    workspace: bool,
) -> bool {
    for row in &rows[index + 1..] {
        if workspace && row["project"] != rows[index]["project"] {
            break;
        }
        let depth = row["depth"].as_u64().unwrap_or(0) as u16;
        if depth <= level {
            return depth == level;
        }
    }
    false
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
    /// The widest status word, `In progress`.
    const STATUS_WIDTH: u16 = 11;
    /// The status in square brackets, `[◐]`.
    const TIGHT_STATUS_WIDTH: u16 = 3;
    /// Below this list width the status is its glyph in brackets and the title keeps the room.
    const TIGHT_LIST_WIDTH: u16 = 50;
    const STATUS_GAP: u16 = 1;
    const MARKER_GAP: u16 = 2;
    const MIN_TITLE_WIDTH: u16 = 8;
    /// The flow mark and the cell after it.
    const FLOW_MARK_COLUMNS: u16 = 2;
    const MIN_LIST_WIDTH_WITH_BLOCKS: u16 = 90;
    let screen = frame.area();
    let disclosure_x = 4 + u16::from(list.x > screen.x);
    let id_x = disclosure_x + 2;
    // Leave one cell next to the rail and two at the terminal edge.
    let status_padding = 1 + u16::from(list.right() == screen.right());
    let status_end = list.width.saturating_sub(status_padding);
    let row_height = |index: usize| 1 + u16::from(groups(index));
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
                columns(cell, disclosure_x - 1, cell.width),
                &row_title(row, Some(now)),
                p.style(Role::Accent),
            );
            let cell = columns(cell, disclosure_x - 2, cell.width);
            p.select(frame.buffer_mut(), cell, current);
            hits.push((cell, Hit::Open(index)));
            continue;
        };
        let muted = row["context"] == true;
        let style = |role| p.style(if muted { Role::Muted } else { role });
        let emphasised = |style: Style| if muted { p.style(Role::Muted) } else { style };
        let state = super::super::app::display_status(row).unwrap_or("");
        let tight = list.width < TIGHT_LIST_WIDTH;
        let flow_state = crate::vocabulary::flow_state(row);
        let (flow_glyph, flow_style) = workspace::flow_mark(app, p, flow_state);
        let status_width = if tight {
            TIGHT_STATUS_WIDTH
        } else {
            STATUS_WIDTH
        }
        .min(status_end);
        let status_x = status_end - status_width;
        let right_capacity =
            status_x.saturating_sub(id_x + id.width() as u16 + MIN_TITLE_WIDTH + 3);
        let mut marker_end = status_x;
        let progress = progress_spans(row, p, muted);
        let progress_width = progress.iter().map(Span::width).sum::<usize>() as u16;
        if progress_width > 0
            && marker_end.saturating_sub(status_x.saturating_sub(right_capacity))
                > progress_width + 1
        {
            marker_end -= progress_width + 1;
            frame.render_widget(
                Paragraph::new(Line::from(progress)),
                columns(cell, marker_end, progress_width),
            );
        }
        let severity = match row["severity"].as_str().filter(|_| list.width >= 60) {
            Some("low") => "Low",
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
        let severity_width = severity.width() as u16;
        let other_markers_width = severity_width + MARKER_GAP * u16::from(severity_width > 0);
        let blocks_width = (blocks.width() as u16).min(marker_end.saturating_sub(
            id_x + id.width() as u16 + 1 + MARKER_GAP + other_markers_width + STATUS_GAP,
        ));
        let mut content_end = marker_end;
        let mut gap = STATUS_GAP;
        for (marker, width, marker_style) in [
            (blocks.as_str(), blocks_width, p.style(Role::Muted)),
            (
                severity,
                severity_width,
                emphasised(p.severity_style(severity)),
            ),
        ] {
            if width > 0
                && content_end.saturating_sub(id_x + id.width() as u16 + MIN_TITLE_WIDTH + 3)
                    >= width + gap
            {
                content_end = content_end.saturating_sub(width + gap);
                text(
                    frame,
                    columns(cell, content_end, width),
                    marker,
                    marker_style,
                );
                gap = MARKER_GAP;
            }
        }
        let prefix = if row["has_children"] != true {
            "·"
        } else if row["expanded"] == true {
            "▾"
        } else {
            "▸"
        };
        let id_width = id
            .width()
            .min(usize::from(content_end.saturating_sub(id_x))) as u16;
        let raw_depth = row["depth"].as_u64().unwrap_or(0) as u16;
        let max_indent =
            content_end.saturating_sub(id_x + id_width + 1 + MARKER_GAP + MIN_TITLE_WIDTH);
        let normal_cap = MAX_TREE_INDENT_DEPTH.min(max_indent / 2);
        let tagged = (raw_depth > normal_cap).then(|| format!("{raw_depth} "));
        let tag_width = tagged.as_ref().map_or(0, |tag| tag.width() as u16 + 1);
        let sibling = |level| has_later_sibling(&app.rows, index, level, workspace);
        let (outer, connector, tag) = if raw_depth == 0 {
            (0, "", None)
        } else if raw_depth <= normal_cap {
            (
                raw_depth - 1,
                if sibling(raw_depth) { "├ " } else { "└ " },
                None,
            )
        } else if max_indent < tag_width {
            (max_indent / 2, "", None)
        } else {
            (
                MAX_TREE_INDENT_DEPTH.min((max_indent - tag_width) / 2),
                if sibling(raw_depth) { "├" } else { "└" },
                tagged,
            )
        };
        let indent =
            outer * 2 + connector.width() as u16 + tag.as_ref().map_or(0, |tag| tag.width() as u16);
        if indent > 0 {
            let mut guide = String::with_capacity(usize::from(indent));
            for level in 1..=outer {
                guide.push_str(if sibling(level) { "│ " } else { "  " });
            }
            guide.push_str(connector);
            let mut spans = vec![styled(guide, style(Role::Guide))];
            if let Some(tag) = tag {
                spans.push(styled(tag, style(Role::Muted)));
            }
            frame.render_widget(
                Paragraph::new(Line::from(spans)),
                columns(cell, disclosure_x, indent),
            );
        }
        let flow_x = id_x + indent + id_width + 1;
        let title_x = flow_x + FLOW_MARK_COLUMNS;
        let title_end = content_end.saturating_sub(MARKER_GAP);
        let title_width = title_end.saturating_sub(title_x);
        let title = row_title(row, Some(now));
        text(
            frame,
            columns(cell, flow_x, 1),
            flow_glyph,
            emphasised(flow_style),
        );
        let disclosure = columns(cell, disclosure_x + indent, 2);
        text(frame, disclosure, prefix, style(Role::Muted));
        text(
            frame,
            columns(cell, id_x + indent, id_width),
            id,
            emphasised(p.id_style(row["type"].as_str().unwrap_or(""))),
        );
        text(
            frame,
            columns(cell, title_x, title_width),
            &title,
            style(Role::Text),
        );
        frame.render_widget(
            Paragraph::new(Line::from(workspace::status_spans(
                app, p, state, tight, muted,
            ))),
            columns(cell, status_x, status_width),
        );
        let cell = columns(cell, disclosure_x - 2, cell.width);
        p.select(frame.buffer_mut(), cell, current);
        hits.push((
            Rect {
                height: 1,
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
            hits.push((
                columns(
                    row_within(list, y),
                    (disclosure_x + indent).saturating_sub(1),
                    3,
                ),
                Hit::TreeToggle(index),
            ));
        }
    }
    if let Some(&(last, _)) = shown.last() {
        more_rows(frame, list, app.rows.len() - last - 1, p);
    }
    status
}
