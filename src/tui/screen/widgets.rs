use super::*;
use crate::presentation::status_label;
use crate::tui::picker::{LOAD_MORE, ListPage};
use serde_json::Value;

pub(super) const PROJECT_OWNER: &str = "Project";
pub(super) const SEPARATOR: &str = " · ";

pub(super) fn styled(s: impl Into<String>, style: Style) -> Span<'static> {
    Span::styled(s.into(), style)
}
pub(super) fn clean(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_control() && c != '\n' && c != '\t' {
                '�'
            } else {
                c
            }
        })
        .collect()
}
pub(super) fn panel<'a>(title: &'a str, p: &Palette) -> Block<'a> {
    Block::default()
        .title(format!(" {title} "))
        .title_style(p.style(Role::Accent).bold())
        .borders(Borders::TOP)
        .border_style(p.style(Role::Faint))
}
pub(super) fn outline(frame: &mut Frame, rect: Rect, role: Role, p: &Palette) {
    frame.buffer_mut().set_style(rect, p.box_fill());
    frame.render_widget(
        Block::default()
            .borders(Borders::ALL)
            .border_style(p.style(role)),
        rect,
    );
}
pub(super) fn clear(frame: &mut Frame, area: Rect, p: &Palette) {
    frame.render_widget(ratatui::widgets::Clear, area);
    p.fill(frame.buffer_mut(), area);
}

pub(super) fn cursor_line(left: String, right: String, style: Style) -> Line<'static> {
    Line::from(vec![Span::raw(left), styled("▏", style), Span::raw(right)])
}

/// Cells of the budget meter in the flow facts.
pub(super) const BUDGET_METER_CELLS: usize = 10;

pub(super) struct BudgetRounds {
    pub(super) used: u64,
    pub(super) cap: Option<u64>,
}

impl BudgetRounds {
    pub(super) fn of(budget: &serde_json::Value) -> Option<Self> {
        Some(Self {
            used: budget["used"].as_u64()?,
            cap: budget["cap"].as_u64(),
        })
    }

    pub(super) fn has_meter(&self) -> bool {
        self.cap.is_some_and(|cap| cap > 0)
    }

    pub(super) fn spans(&self, p: &Palette) -> Vec<Span<'static>> {
        let suffix = match self.cap {
            Some(cap) => format!("/{cap}r"),
            None => "r".to_owned(),
        };
        vec![
            styled(self.used.to_string(), p.style(Role::Text).bold()),
            styled(suffix, p.style(Role::Muted)),
        ]
    }
}

pub(super) fn budget_summary(budget: &serde_json::Value) -> String {
    let BudgetRounds { used, cap } = BudgetRounds::of(budget).expect("budget usage");
    let open = budget["open"].as_u64().expect("open passes");
    let finished = used.saturating_sub(open);
    let mut summary = match cap {
        Some(cap) => format!("{finished} of {cap} rounds used"),
        None => format!("{} used", crate::presentation::counted(finished, "round")),
    };
    if open > 0 {
        summary.push_str(&format!(", {open} in progress"));
    }
    summary
}

pub(super) struct Part(pub(super) String, pub(super) Role, pub(super) bool);

pub(super) fn child_progress(row: &serde_json::Value) -> Vec<Part> {
    let (Some(done), Some(total)) = (row["child_done"].as_u64(), row["child_total"].as_u64())
    else {
        return vec![];
    };
    if total == 0 {
        return vec![];
    }
    if done == total || done == 0 {
        let role = if done == total {
            Role::Success
        } else {
            Role::Muted
        };
        return vec![Part(format!("[{done}/{total}]"), role, false)];
    }
    vec![
        Part("[".into(), Role::Muted, false),
        Part(done.to_string(), Role::Success, true),
        Part(format!("/{total}]"), Role::Muted, false),
    ]
}

pub(super) fn meter(value: &serde_json::Value, width: usize) -> [String; 3] {
    let cap = value["cap"].as_u64().expect("budget cap");
    let used = value["used"].as_u64().expect("budget usage");
    let open = value["open"].as_u64().expect("open passes");
    let cells = |n: u64| (u128::from(n.min(cap)) * width as u128 / u128::from(cap.max(1))) as usize;
    let done = cells(used.saturating_sub(open));
    let spent = cells(used);
    [
        "█".repeat(done),
        "▒".repeat(spent - done),
        "░".repeat(width - spent),
    ]
}
/// `[███▒▒░░░░░]` as spans: finished rounds Success, open passes Progress, the rest Guide.
pub(super) fn meter_spans(
    value: &serde_json::Value,
    width: usize,
    p: &Palette,
) -> Vec<Span<'static>> {
    let [done, open, rest] = meter(value, width);
    vec![
        styled("[", p.style(Role::Muted)),
        styled(done, p.style(Role::Success)),
        styled(open, p.style(Role::Progress)),
        styled(rest, p.style(Role::Guide)),
        styled("]", p.style(Role::Muted)),
    ]
}

pub(super) const COUNT_SEPARATOR: char = ' ';

/// The ` (n)` a tab carries after its label; nothing for zero.
pub(super) fn count_mark(count: u64) -> String {
    if count == 0 {
        String::new()
    } else {
        format!("{COUNT_SEPARATOR}({count})")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TabStyle {
    ViewNav,
    Segment,
    Inspector,
}

pub(super) fn tab_buttons(
    style: TabStyle,
    gap: u16,
    frame: &mut Frame,
    area: Rect,
    tabs: &[(&str, Hit, bool)],
    output: &mut Output,
    p: &Palette,
) {
    let row = row_within(area, 0);
    let mut x = row.x;
    let mut start = 0;
    if let Some(active) = tabs.iter().position(|(_, _, selected)| *selected) {
        let mut used = tabs[active].0.width();
        start = active;
        while start > 0 {
            let cost = tabs[start - 1].0.width() + usize::from(gap);
            if used + cost > usize::from(row.width) {
                break;
            }
            used += cost;
            start -= 1;
        }
    }
    for (label, hit, selected) in &tabs[start..] {
        let width = label.width() as u16;
        if row.is_empty() || x + width > row.right() {
            break;
        }
        let cell = Rect::new(x, row.y, width, 1);
        let ink = match (style, selected) {
            (TabStyle::ViewNav, true) => p
                .style(Role::Selection)
                .patch(p.style(Role::SelectionText))
                .remove_modifier(Modifier::UNDERLINED),
            (_, true) => p.style(Role::Accent).bold().underlined(),
            (TabStyle::Inspector, false) => {
                p.style(Role::Text).remove_modifier(Modifier::UNDERLINED)
            }
            (_, false) => p.style(Role::Muted).remove_modifier(Modifier::UNDERLINED),
        };
        let line = if !*selected
            && style == TabStyle::ViewNav
            && let Some((name, count)) = label.rsplit_once(COUNT_SEPARATOR)
            && count.starts_with('(')
        {
            Line::from(vec![
                styled(name, ink),
                styled(
                    format!("{COUNT_SEPARATOR}{count}"),
                    p.style(Role::Needs)
                        .bold()
                        .remove_modifier(Modifier::UNDERLINED),
                ),
            ])
        } else {
            Line::from(styled(*label, ink))
        };
        frame.render_widget(Paragraph::new(line), cell);
        if !matches!(hit, Hit::Label) {
            let pad = gap / 2;
            let left = cell.x.saturating_sub(pad).max(frame.area().left());
            let right = (cell.right() + pad).min(frame.area().right());
            output
                .targets
                .push((Rect::new(left, cell.y, right - left, 1), hit.clone()));
        }
        x += width + gap;
    }
}
pub(super) fn help_label_lines(label: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in label.split_whitespace() {
        if word.width() > width {
            let span = Span::raw(word);
            if lines.last().is_some_and(|line| !line.is_empty()) {
                lines.push(String::new());
            }
            for grapheme in span.styled_graphemes(Style::default()) {
                let chunk = lines.last_mut().expect("help label line");
                if chunk.width() + grapheme.symbol.width() > width {
                    lines.push(String::new());
                }
                lines
                    .last_mut()
                    .expect("help label line")
                    .push_str(grapheme.symbol);
            }
            continue;
        }
        let word = word.to_owned();
        let line = lines.last_mut().expect("help label line");
        if line.is_empty() {
            *line = word;
        } else if line.width() + 1 + word.width() <= width {
            line.push(' ');
            line.push_str(&word);
        } else {
            lines.push(word);
        }
    }
    lines
}

pub(super) fn editor_window(
    input: &crate::tui::form::Editor,
    width: u16,
    style: Style,
) -> Line<'static> {
    let left = clean(&input.value[..input.cursor])
        .replace('\t', " ")
        .replace('\n', " ↵ ");
    let capacity = usize::from(width.saturating_sub(SELECTION_BAR_WIDTH));
    let skip = (left.width() + "▏".width()).saturating_sub(capacity);
    let mut cells = 0;
    let mut bytes = 0;
    for grapheme in Span::raw(left.as_str()).styled_graphemes(Style::default()) {
        if cells >= skip {
            break;
        }
        cells += grapheme.symbol.width();
        bytes += grapheme.symbol.len();
    }
    let right = clean(&input.value[input.cursor..])
        .replace('\t', " ")
        .replace('\n', " ↵ ");
    cursor_line(left[bytes..].to_owned(), right, style)
}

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

/// Cuts `spans` to `width` cells, ending in `…` when anything was dropped.
pub(super) fn cut_spans(spans: Vec<Span<'static>>, width: usize) -> Vec<Span<'static>> {
    if spans.iter().map(Span::width).sum::<usize>() <= width {
        return spans;
    }
    let mut remaining = width.saturating_sub(1);
    let mut cut = Vec::new();
    for span in spans {
        let used = span.width().min(remaining);
        if used < span.width() {
            let text = summary_line(&format!("{}…", span.content), (used + 1) as u16);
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

pub(super) fn record_indent(width: u16) -> u16 {
    const NARROW_RECORD_WIDTH: u16 = 48;
    if width < NARROW_RECORD_WIDTH { 1 } else { 2 }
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
            Paragraph::new(styled(summary_line(value, rect.width), style)),
            rect,
        );
    }
}

#[derive(Default)]
pub(super) struct ListLayout {
    pub(super) rows: Vec<(usize, u16)>,
    pub(super) tail_start: Option<usize>,
}

/// A heading occupies one line at the top, or the supplied number of lines between rows.
pub(super) fn list(
    len: usize,
    position: ListAnchor,
    capacity: u16,
    height: impl Fn(usize) -> u16,
    heading: impl Fn(usize) -> Option<u16>,
    more: impl Fn(usize) -> bool,
    tail: bool,
) -> ListLayout {
    let mut layout = ListLayout::default();
    if len == 0 || capacity == 0 {
        return layout;
    }
    let selected = position.selected.min(len - 1);
    let sticky = |i| u16::from(heading(i).is_some());
    let extra = |i| height(i) + heading(i).unwrap_or(0);
    let mut start = selected;
    let mut used = sticky(start) + height(start);
    let mut limit = capacity;
    if selected + 1 < len && more(selected + 1) {
        let next = extra(selected + 1) + u16::from(tail && selected + 2 < len);
        if used + next <= capacity {
            limit -= next;
        }
    } else if tail && more(selected) && selected + 1 < len {
        limit -= 1;
    }
    while start > 0 {
        // Move above the saved first row only if the entire suffix still fits.
        if start == position.first.min(selected) {
            limit = capacity;
            for i in selected + 1..len {
                used = used.saturating_add(extra(i));
                if used >= capacity {
                    break;
                }
            }
        }
        let added =
            height(start - 1) + sticky(start - 1) + heading(start).unwrap_or(0) - sticky(start);
        if used.saturating_add(added) > limit {
            break;
        }
        start -= 1;
        used += added;
    }
    let mut y = 0;
    for i in start..len {
        if y >= capacity {
            break;
        }
        let header = if i == start {
            sticky(i)
        } else {
            heading(i).unwrap_or(0)
        };
        let bottom = y + header + height(i);
        let available = capacity - u16::from(tail && i + 1 < len);
        // A selected record replacing Load more gets the last line before the count does.
        if bottom > available && i != selected {
            layout.tail_start = tail.then_some(i);
            break;
        }
        layout.rows.push((i, y));
        y = bottom;
    }
    layout
}

pub(super) fn picker_window(
    page: &ListPage,
    position: ListAnchor,
    height: u16,
) -> std::ops::Range<usize> {
    let rows = list(
        page.loaded + usize::from(page.more()),
        position,
        height,
        |_| 1,
        |_| None,
        |i| i == page.loaded,
        false,
    )
    .rows;
    let first = rows.first().map_or(0, |&(index, _)| index);
    first..first + rows.len()
}

pub(super) fn paged_window(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    height: impl Fn(usize) -> u16,
    p: &Palette,
) -> Vec<(usize, u16)> {
    let records = app.rows.len();
    let shown = list(
        records + usize::from(app.has_load_more_row()),
        app.viewport.anchor(app.loc.index),
        area.height,
        height,
        |_| None,
        |i| i == records,
        true,
    );
    if let Some(start) = shown.tail_start {
        more_rows(frame, area, records.saturating_sub(start), p);
    }
    shown.rows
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
        let rows = crate::presentation::counted(remaining as u64, "more row");
        text(
            frame,
            row_within(area, area.height.saturating_sub(1)),
            &format!(" ↓ {rows}"),
            p.style(Role::Muted),
        );
    }
}

/// The row after the last loaded one that reads the next page (book S59).
pub(super) fn load_more_row(
    frame: &mut Frame,
    app: &App,
    cell: Rect,
    indent: u16,
    output: &mut Output,
    p: &DrawContext<'_>,
) {
    output.placement.row(app.rows.len(), cell);
    more_row(
        frame,
        cell,
        indent,
        (
            app.browse_page().map_or(LOAD_MORE, |page| page.label()),
            app.load_more_selected(),
            Hit::Preview(app.rows.len()),
        ),
        output,
        p,
    );
}
pub(super) fn more_row(
    frame: &mut Frame,
    cell: Rect,
    indent: u16,
    (label, current, hit): (&str, bool, Hit),
    output: &mut Output,
    p: &DrawContext<'_>,
) {
    text(
        frame,
        columns(cell, indent, cell.width),
        label,
        p.style(Role::Accent),
    );
    p.select(frame.buffer_mut(), cell, current);
    output.targets.push((cell, hit));
}

/// Tag text as drawn: each `#` prefix muted, the names as identifiers. Tag names hold no `#`,
/// so an already wrapped or truncated line splits the same way.
pub(super) fn tag_spans(text: &str, p: &Palette) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    for (index, name) in text.split('#').enumerate() {
        if index > 0 {
            spans.push(styled("#", p.style(Role::Muted)));
        }
        if !name.is_empty() {
            spans.push(styled(name, p.style(Role::Ident)));
        }
    }
    spans
}

pub(super) fn status_chip(status: &str) -> (String, Role) {
    (status_label(status).to_owned(), status_role(status))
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

#[cfg(test)]
mod budget_summary_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn budget_text_keeps_a_zero_cap_in_the_shared_summary() {
        assert_eq!(
            budget_summary(&json!({"used":3,"open":0,"cap":0})),
            "3 of 0 rounds used"
        );
    }

    #[test]
    fn budget_summary_counts_one_finished_round() {
        assert_eq!(budget_summary(&json!({"used":1,"open":0})), "1 round used");
        assert_eq!(
            budget_summary(&json!({"used":2,"open":1})),
            "1 round used, 1 in progress"
        );
        assert_eq!(
            budget_summary(&json!({"used":2,"open":1,"cap":8})),
            "1 of 8 rounds used, 1 in progress"
        );
    }

    #[test]
    fn in_progress_part_appears_only_when_a_pass_is_open() {
        let summary = |budget| budget_summary(&budget);
        assert_eq!(
            summary(json!({"used":3,"open":1,"cap":8})),
            "2 of 8 rounds used, 1 in progress"
        );
        assert_eq!(
            summary(json!({"used":2,"open":0,"cap":8})),
            "2 of 8 rounds used"
        );
        assert_eq!(summary(json!({"used":2,"open":0})), "2 rounds used");
        assert_eq!(
            summary(json!({"used":3,"open":1})),
            "2 rounds used, 1 in progress"
        );
    }
}
