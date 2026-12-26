use super::{
    Hit, Hits, SEPARATOR, WIDE_ROW_WIDTH, clean, editor_window, row_within, styled, task,
    task_label, tree, workspace,
};
use crate::tui::{
    app::{
        App,
        search::{Focus, title_field},
    },
    theme::{DrawContext, Palette, Role},
};
use ratatui::{
    Frame,
    layout::Rect,
    prelude::Stylize,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
};
use serde_json::Value;
use unicode_width::UnicodeWidthStr;

fn plain_markdown(gap: &str, starts_line: bool) -> String {
    let mut result = String::new();
    for (i, line) in gap.split_inclusive('\n').enumerate() {
        let content = line.trim_start_matches('#');
        let heading = (starts_line || i > 0)
            && (1..=6).contains(&(line.len() - content.len()))
            && content.starts_with(char::is_whitespace);
        let text = if heading { content.trim_start() } else { line };
        result.push_str(&text.replace("**", "").replace('`', ""));
    }
    result
}

fn highlighted(
    hit: &Value,
    width: usize,
    p: &Palette,
    role: Role,
    ranked: bool,
) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    if width < 3 {
        return spans;
    }
    let text = hit["snippet"].as_str().unwrap_or("");
    let marks: Vec<_> = hit["highlights"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|mark| {
            let a = usize::try_from(mark["start_byte"].as_u64()?).ok()?;
            let b = usize::try_from(mark["end_byte"].as_u64()?).ok()?;
            text.get(a..b).filter(|v| !v.is_empty()).map(|_| (a, b))
        })
        .collect();
    // Decode byte ranges in the original snippet before removing markup around matches.
    let (text, marks) = if ranked {
        let mut plain = String::new();
        let mut remapped = Vec::new();
        let mut from = 0;
        for (a, b) in marks {
            if a < from {
                continue;
            }
            plain.push_str(&plain_markdown(
                &text[from..a],
                from == 0 || text[..from].ends_with('\n'),
            ));
            let start = plain.len();
            plain.push_str(&text[a..b]);
            remapped.push((start, plain.len()));
            from = b;
        }
        plain.push_str(&plain_markdown(
            &text[from..],
            from == 0 || text[..from].ends_with('\n'),
        ));
        (plain, remapped)
    } else {
        (text.to_owned(), marks)
    };
    let text = text.replace(['\n', '\r', '\t'], " ");
    let anchor = marks.first().map_or(0, |mark| mark.0);
    let title = title_field(hit);
    let flags = usize::from(hit["snippet_truncated_start"] == true)
        + usize::from(hit["snippet_truncated_end"] == true);
    let fits = Span::raw(&text).width() + flags <= width;
    let mut left = if fits || title && Span::raw(&text[..anchor]).width() < width {
        0
    } else {
        anchor
    };
    // Retain whole leading words, leaving most of the line for the match.
    while left > 0 {
        let preceding = text[..left].trim_end();
        let start = preceding
            .rfind(char::is_whitespace)
            .map_or(0, |i| i + preceding[i..].chars().next().unwrap().len_utf8());
        if Span::raw(&text[start..anchor]).width() > width / 3 {
            break;
        }
        left = start;
    }
    let leading = left > 0 || hit["snippet_truncated_start"] == true;
    let available = width - usize::from(leading);
    let tail = &text[left..];
    let mut right = text.len();
    let source_continues = hit["snippet_truncated_end"] == true;
    if Span::raw(tail).width() + usize::from(source_continues) > available {
        let mut remaining = available.saturating_sub(1);
        right = left;
        for grapheme in Span::raw(tail).styled_graphemes(Style::default()) {
            let Some(rest) = remaining.checked_sub(Span::raw(grapheme.symbol).width()) else {
                break;
            };
            remaining = rest;
            right += grapheme.symbol.len();
        }
        if !title
            && !text[right..].starts_with(char::is_whitespace)
            && let Some(at) = text[left..right].rfind(char::is_whitespace)
            && left + at > anchor
        {
            right = left + at;
        }
    }
    let style = p.style(role);
    if leading {
        spans.push(styled("…", style));
    }
    let mut offset = left;
    for (a, b) in marks {
        let start = a.max(offset);
        let end = b.min(right);
        if start < end {
            spans.push(styled(clean(&text[offset..start]), style));
            let text = clean(&text[start..end]);
            spans.push(styled(text, p.style(Role::Attention)).bold());
            offset = end;
        }
    }
    spans.push(styled(clean(text[offset..right].trim_end()), style));
    if right < text.len() || source_continues {
        spans.push(styled("…", style));
    }
    spans
}

const LIST_INSET: u16 = 3;
const FIELD_COLUMN: u16 = 13;

const SETTINGS_INSET: u16 = 2;
const SETTINGS_SEPARATOR_COUNT: u16 = 2;
const SEARCH_PROJECT_COLUMNS: u16 = 12;
const SEARCH_PROJECT_MIN_WIDTH: u16 = 50;

pub(super) fn render(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
) {
    let scope = app
        .search
        .as_ref()
        .expect("search layer")
        .project()
        .map_or_else(
            || "All projects".to_owned(),
            |project| format!("In {}", app.label(project)),
        );
    let search = app.search.as_ref().expect("search layer");
    let all = search.project().is_none();
    let project_label = |row: &serde_json::Value| {
        let path = row["project"].as_str().expect("search result project");
        tree::summary_line(app.label(path), SEARCH_PROJECT_COLUMNS - 1)
    };
    let input = row_within(area, 1);
    let input = Rect::new(
        input.x + 2,
        input.y,
        input.width.saturating_sub(4),
        input.height,
    );
    let text = if search.focus == Focus::Query {
        editor_window(
            &search.editor,
            input.width.saturating_sub(1),
            Style::default(),
        )
    } else {
        Line::raw(clean(&search.editor.value).replace(['\n', '\t'], " "))
    };
    let mut spans = vec![styled("/ ", p.style(Role::Accent)).bold()];
    spans.extend(text.spans);
    frame.render_widget(Paragraph::new(Line::from(spans)).style(p.input()), input);
    hits.push((input, Hit::SearchFocus(Focus::Query)));

    let settings = row_within(area, 2);
    let unavailable = (search.unavailable_sources > 0)
        .then(|| crate::tui::app::unavailable_sources(search.unavailable_sources));
    let unavailable_width = unavailable
        .as_ref()
        .map_or(0, |text| text.width() as u16 + SEPARATOR.width() as u16);
    let scope_width = settings.width.saturating_sub(
        SETTINGS_INSET
            + SETTINGS_SEPARATOR_COUNT * SEPARATOR.width() as u16
            + search.mode().width() as u16
            + search.closed().width() as u16
            + unavailable_width,
    );
    let split = scope_width < 8;
    let scope = tree::summary_line(
        &scope,
        if split {
            settings.width.saturating_sub(SETTINGS_INSET)
        } else {
            scope_width
        },
    );
    let mut settings = settings;
    let mut x = settings.x + SETTINGS_INSET;
    let mut spans = vec![Span::raw("  ")];
    for (index, (focus, label)) in [
        (Focus::Scope, scope.as_str()),
        (Focus::Mode, search.mode()),
        (Focus::Closed, search.closed()),
    ]
    .into_iter()
    .enumerate()
    {
        if split && index == 1 {
            frame.render_widget(Paragraph::new(Line::from(spans)), settings);
            settings = row_within(area, 3);
            x = settings.x + SETTINGS_INSET;
            spans = vec![Span::raw("  ")];
        } else if index != 0 {
            spans.push(styled(SEPARATOR, p.style(Role::Muted)));
            x += SEPARATOR.width() as u16;
        }
        let width = (label.width() as u16).min(settings.right().saturating_sub(x));
        let span = if search.focus == focus && search.can_change_setting() {
            styled(label, p.style(Role::Accent)).bold().underlined()
        } else {
            styled(label, p.style(Role::Muted))
        };
        spans.push(span);
        if width > 0 && settings.height > 0 {
            hits.push((Rect::new(x, settings.y, width, 1), Hit::SearchFocus(focus)));
        }
        x += width;
    }
    if let Some(text) = unavailable {
        spans.push(styled(SEPARATOR, p.style(Role::Muted)));
        spans.push(styled(text, p.style(Role::Attention)));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), settings);

    let mut line = if split { 4 } else { 3 };
    let mut x = SETTINGS_INSET;
    for (focus, label) in search.facets() {
        if x + label.width() as u16 > area.width {
            x = SETTINGS_INSET;
            line += 1;
        }
        if line >= area.height.saturating_sub(1) {
            break;
        }
        let rect = workspace::columns(row_within(area, line), x, label.width() as u16);
        let style = if focus == search.focus {
            p.style(Role::Accent).bold().underlined()
        } else {
            p.style(Role::Muted)
        };
        workspace::text(frame, rect, &label, style);
        hits.push((rect, Hit::SearchFocus(focus)));
        x += rect.width + 3;
    }
    let mut list = workspace::below(area, line + 1);
    list.height = list.height.saturating_sub(1);
    let engine = search.engine_label();
    frame.render_widget(
        Paragraph::new(styled(engine, p.style(Role::Muted))).right_aligned(),
        row_within(area, area.height.saturating_sub(1)),
    );
    if search.tag_unavailable > 0 && list.height > 0 {
        workspace::text(
            frame,
            row_within(list, 0),
            &format!(
                "  Partial tag counts · Unavailable projects: {}",
                search.tag_unavailable
            ),
            p.style(Role::Attention),
        );
        list = workspace::below(list, 1);
    }
    let message = search.message();
    if let Some((message, failure)) = &message {
        let style = p.style(if *failure { Role::Failure } else { Role::Muted });
        let message = Paragraph::new(clean(message))
            .style(style)
            .block(Block::new().padding(ratatui::widgets::Padding::left(2)))
            .wrap(Wrap { trim: false });
        let height = message.line_count(list.width).min(usize::from(list.height)) as u16;
        frame.render_widget(message, Rect::new(list.x, list.y, list.width, height));
        list = workspace::below(list, height + 1);
    }
    if search.editor.value.trim().is_empty() && message.is_none() {
        let hint = Paragraph::new(vec![
            Line::from(styled(
                "Search task titles, descriptions, notes, logs, decisions and file contents.",
                p.style(Role::Muted),
            )),
            Line::from(styled(
                "Try a task ID, title words or a file name.",
                p.style(Role::Accent),
            )),
        ])
        .wrap(Wrap { trim: true });
        frame.render_widget(
            hint,
            workspace::columns(list, 2, list.width.saturating_sub(4)),
        );
    }
    if list.is_empty() || search.results.len() == 0 {
        return;
    }

    let file_start = search.results.tasks.len();
    let count = search.results.len();
    let gap = usize::from(list.width >= WIDE_ROW_WIDTH);
    let height = |index: usize| {
        if let Some(task) = search.results.tasks.get(index) {
            1 + task.fields.len() + gap
        } else {
            1 + usize::from(index == file_start) * (2 - gap)
        }
    };
    let mut first = search.first.min(search.selected);
    let rows_to_selection = (first..=search.selected).map(height).sum::<usize>();
    let mut overflowing =
        rows_to_selection.saturating_sub(usize::from(list.height.saturating_sub(1)));
    while overflowing > 0 && first < search.selected {
        overflowing = overflowing.saturating_sub(height(first));
        first += 1;
    }
    let inset = LIST_INSET;
    let width = list.width.saturating_sub(inset + 2);
    let mut y = 0;
    if first < file_start {
        workspace::text(
            frame,
            workspace::columns(row_within(list, y), inset, width),
            &format!("── Tasks & decisions ({file_start}) ──"),
            p.style(Role::Accent).bold(),
        );
        y += 1;
    }
    let project_width = if all && width >= SEARCH_PROJECT_MIN_WIDTH {
        usize::from(SEARCH_PROJECT_COLUMNS)
    } else {
        0
    };
    let task_indent = 1
        + search
            .results
            .tasks
            .iter()
            .map(|task| task_label(&task.record).width())
            .max()
            .unwrap_or(0)
        + 1;
    let chip_width = search
        .results
        .tasks
        .iter()
        .filter_map(|task| result_status(&task.record))
        .map(|(status, _)| status.width())
        .max()
        .unwrap_or(0);
    for index in first..count {
        if y >= list.height {
            break;
        }
        let current = index == search.selected;
        if let Some(task) = search.results.tasks.get(index) {
            let status = result_status(&task.record);
            let status_width = chip_width + 1;
            let id = task_label(&task.record);
            let prefix = format!(" {:<width$}", id, width = task_indent - 1);
            let mut spans = vec![styled(prefix, p.style(Role::Muted))];
            if task.record["type"] != "decision" {
                let state = crate::vocabulary::flow_state(&task.record);
                let (glyph, style) = workspace::flow_mark(app, p, state);
                spans.push(styled(glyph, style));
                spans.push(Span::raw(" "));
            } else {
                spans.push(Span::raw("  "));
            }
            let title_indent = spans.iter().map(Span::width).sum::<usize>();
            let title_width =
                usize::from(width).saturating_sub(title_indent + status_width + project_width);
            spans.extend(task.title.as_ref().map_or_else(
                || {
                    vec![styled(
                        tree::summary_line(
                            task.record["title"].as_str().unwrap_or(""),
                            title_width as u16,
                        ),
                        p.style(Role::Text),
                    )]
                },
                |hit| highlighted(hit, title_width, p, Role::Text, search.ranked()),
            ));
            if project_width > 0 {
                let used = spans.iter().map(Span::width).sum::<usize>();
                let label = project_label(&task.record);
                spans.push(Span::raw(" ".repeat(
                    usize::from(width).saturating_sub(used + status_width + project_width),
                )));
                spans.push(styled(label, p.style(Role::Muted)));
            }
            if let Some((status, role)) = status {
                let used = spans.iter().map(Span::width).sum::<usize>();
                spans.push(Span::raw(
                    " ".repeat(usize::from(width).saturating_sub(used + chip_width)),
                ));
                spans.push(styled(
                    status,
                    p.style(
                        if task.record["type"] == "decision" && task.record["status"] != "closed" {
                            Role::Needs
                        } else {
                            role
                        },
                    ),
                ));
            }
            let row = Rect::new(list.x + inset, list.y + y, width, 1);
            draw_result(frame, hits, row, spans, index, current, p);
            y += 1;
            for field in &task.fields {
                if y >= list.height {
                    break;
                }
                let label = if field["field"] == "tag" {
                    "Tags".into()
                } else {
                    field["source_label"]
                        .as_str()
                        .unwrap_or("match")
                        .to_lowercase()
                };
                let label = tree::summary_line(&label, FIELD_COLUMN - 2);
                let prefix = format!(
                    "{}{label}{}",
                    " ".repeat(title_indent),
                    " ".repeat(usize::from(FIELD_COLUMN) - label.width())
                );
                let available = usize::from(width).saturating_sub(prefix.width());
                let mut spans = vec![styled(prefix, p.style(Role::Muted))];
                spans.extend(highlighted(
                    field,
                    available,
                    p,
                    Role::Text,
                    search.ranked(),
                ));
                let row = Rect::new(row.x, list.y + y, row.width, 1);
                frame.render_widget(Paragraph::new(Line::from(spans)), row);
                hits.push((row, Hit::SearchResult(index)));
                y += 1;
            }
            y = y.saturating_add(gap as u16);
        } else {
            if (index == file_start || index == first) && list.height > 1 {
                if index != first && gap == 0 {
                    y += 1;
                }
                if y + 1 >= list.height {
                    break;
                }
                workspace::text(
                    frame,
                    workspace::columns(row_within(list, y), inset, width),
                    &format!(
                        "── Stored & linked files ({}) ──",
                        search.results.files.len()
                    ),
                    p.style(Role::Accent).bold(),
                );
                y += 1;
            }
            let hit = &search.results.files[index - file_start];
            let name = tree::summary_line(
                hit["artifact"].as_str().expect("project file name"),
                width / 2,
            );
            let name = match hit["task_id"].as_str() {
                Some(owner) => format!("{owner} · {name}"),
                None => name,
            };
            let prefix = if project_width > 0 {
                format!("{name} · {}  ", project_label(hit))
            } else {
                format!("{name}  ")
            };
            let group = " ";
            let available = usize::from(width).saturating_sub(prefix.width() + group.width());
            let mut spans = vec![
                styled(group, p.style(Role::Text)).bold(),
                styled(prefix, p.style(Role::Text)),
            ];
            if available >= 2 {
                spans.push(styled("“", p.style(Role::Muted)));
                spans.extend(highlighted(
                    hit,
                    available - 2,
                    p,
                    Role::Muted,
                    search.ranked(),
                ));
                spans.push(styled("”", p.style(Role::Muted)));
            }
            let row = Rect::new(list.x + inset, list.y + y, width, 1);
            draw_result(frame, hits, row, spans, index, current, p);
            y += 1;
        }
    }
    app.search.as_mut().expect("search layer").first = first;
}

const ARCHIVED_LABEL: &str = "Archived";

/// The status word of a result row; an archived task shows `Archived` without a glyph.
fn result_status(record: &serde_json::Value) -> Option<(String, Role)> {
    if record["archived"] == true {
        return Some((ARCHIVED_LABEL.into(), Role::Muted));
    }
    super::super::app::display_status(record).map(task::status_chip)
}

fn draw_result(
    frame: &mut Frame,
    hits: &mut Hits,
    row: Rect,
    spans: Vec<Span<'static>>,
    index: usize,
    current: bool,
    p: &DrawContext<'_>,
) {
    frame.render_widget(Paragraph::new(Line::from(spans)), row);
    p.select(frame.buffer_mut(), row, current);
    hits.push((row, Hit::SearchResult(index)));
}
