use super::{
    Hit, Hits, clean, editor_window, row_within, styled, task, task_label, tree, workspace,
};
use crate::tui::{
    app::{
        App,
        search::{Focus, file_field, title_field},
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
use std::path::Path;
use unicode_width::UnicodeWidthStr;

fn highlighted(hit: &Value, width: usize, p: &Palette, role: Role) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    if width < 3 {
        return spans;
    }
    let text = hit["snippet"]
        .as_str()
        .unwrap_or("")
        .replace(['\n', '\r', '\t'], " ");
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
    let anchor = marks.first().map_or(0, |mark| mark.0);
    let title = title_field(hit);
    let mut left = if title && Span::raw(&text[..anchor]).width() < width {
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
    let markdown = if hit["artifact"].is_string() && text.starts_with("# ") {
        2
    } else {
        0
    };
    left = left.max(markdown);
    let leading = left > markdown || hit["snippet_truncated_start"] == true;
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
            spans.push(styled(text, p.style(Role::Accent)).bold());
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
const TASK_INDENT: usize = 11;
const FIELD_COLUMN: u16 = 13;

fn field_spans(hit: &Value, width: usize, p: &Palette) -> Vec<Span<'static>> {
    if !file_field(hit) {
        return highlighted(hit, width, p, Role::Text);
    }
    let name = hit["artifact"].as_str().expect("artifact name");
    let location = hit["location"].as_str().expect("artifact location");
    let filename = Path::new(location)
        .file_name()
        .and_then(|name| name.to_str());
    match (hit["field"].as_str(), filename) {
        (Some("name"), Some(file)) if file != name => {
            let mut spans = highlighted(hit, width, p, Role::Text);
            let remaining = width.saturating_sub(spans.iter().map(Span::width).sum::<usize>());
            if remaining > " · ".width() {
                spans.push(styled(
                    tree::summary_line(&format!(" · {file}"), remaining as u16),
                    p.style(Role::Text),
                ));
            }
            spans
        }
        (Some("filename" | "location"), _) if hit["snippet"] != name => {
            let prefix = tree::summary_line(&format!("{name} · "), (width / 2) as u16);
            let remaining = width.saturating_sub(prefix.width());
            let mut spans = vec![styled(prefix, p.style(Role::Text))];
            spans.extend(highlighted(hit, remaining, p, Role::Text));
            spans
        }
        _ => highlighted(hit, width, p, Role::Text),
    }
}
const SETTINGS_INSET: u16 = 2;
const SETTINGS_SEPARATORS: u16 = 6;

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
        app.project_keys.get(path).map_or_else(
            || tree::summary_line(app.label(path), 11),
            |label| tree::summary_line(label, 11),
        )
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
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(p.style(Role::Surface)),
        input,
    );
    hits.push((input, Hit::SearchFocus(Focus::Query)));

    let settings = row_within(area, 2);
    let scope_width = settings.width.saturating_sub(
        SETTINGS_INSET
            + SETTINGS_SEPARATORS
            + search.mode().width() as u16
            + search.closed().width() as u16,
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
            spans.push(styled(" · ", p.style(Role::Muted)));
            x += 3;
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
    frame.render_widget(Paragraph::new(Line::from(spans)), settings);

    let mut list = workspace::below(area, 4);
    list.height = list.height.saturating_sub(1);
    let message = search.message();
    if let Some((message, failure)) = message {
        let style = p.style(if failure { Role::Failure } else { Role::Muted });
        let message = Paragraph::new(clean(message))
            .style(style)
            .block(Block::new().padding(ratatui::widgets::Padding::left(2)))
            .wrap(Wrap { trim: false });
        let height = message.line_count(list.width).min(usize::from(list.height)) as u16;
        frame.render_widget(message, Rect::new(list.x, list.y, list.width, height));
        list = workspace::below(list, height + 1);
    }
    if list.is_empty() || search.results.len() == 0 {
        return;
    }

    let file_start = search.results.tasks.len();
    let count = search.results.len();
    let gap = usize::from(list.width >= 100);
    let height = |index: usize| {
        if let Some(task) = search.results.tasks.get(index) {
            1 + task.fields.len() + gap
        } else {
            1 + usize::from(index == file_start) * (2 - gap)
        }
    };
    let mut first = search.first.min(search.selected);
    let rows_to_selection = (first..=search.selected).map(height).sum::<usize>();
    let mut overflowing = rows_to_selection.saturating_sub(usize::from(list.height));
    while overflowing > 0 && first < search.selected {
        overflowing = overflowing.saturating_sub(height(first));
        first += 1;
    }
    let mut y = 0;
    let inset = LIST_INSET;
    let width = list.width.saturating_sub(inset + 2);
    let project_width = if all && width >= 50 { 12 } else { 0 };
    let chip_width = search
        .results
        .tasks
        .iter()
        .filter_map(|task| super::super::app::display_status(&task.record))
        .map(|status| task::status_chip(status).0.width())
        .max()
        .unwrap_or(0);
    for index in first..count {
        if y >= list.height {
            break;
        }
        let current = index == search.selected;
        if let Some(task) = search.results.tasks.get(index) {
            let status = super::super::app::display_status(&task.record).map(task::status_chip);
            let status_width = chip_width + 1;
            let id = task_label(&task.record);
            let prefix = format!(" {:<width$}", id, width = TASK_INDENT - 1);
            let title_width =
                usize::from(width).saturating_sub(prefix.width() + status_width + project_width);
            let mut spans = vec![styled(prefix, p.style(Role::Muted))];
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
                |hit| highlighted(hit, title_width, p, Role::Text),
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
                let label = if file_field(field) {
                    "file".into()
                } else {
                    field["source_label"]
                        .as_str()
                        .unwrap_or("match")
                        .to_lowercase()
                };
                let label = tree::summary_line(&label, FIELD_COLUMN - 2);
                let prefix = format!(
                    "{}{label}{}",
                    " ".repeat(TASK_INDENT),
                    " ".repeat(usize::from(FIELD_COLUMN) - label.width())
                );
                let available = usize::from(width).saturating_sub(prefix.width());
                let mut spans = vec![styled(prefix, p.style(Role::Muted))];
                spans.extend(field_spans(field, available, p));
                let row = Rect::new(row.x, list.y + y, row.width, 1);
                frame.render_widget(Paragraph::new(Line::from(spans)), row);
                hits.push((row, Hit::SearchResult(index)));
                y += 1;
            }
            y = y.saturating_add(gap as u16);
        } else {
            if index == file_start && list.height > 1 {
                if index != first && gap == 0 {
                    y += 1;
                }
                if y + 1 >= list.height {
                    break;
                }
                frame.render_widget(
                    Paragraph::new(styled(" Project files", p.style(Role::Text)).bold()),
                    workspace::columns(row_within(list, y), inset, width),
                );
                y += 1;
            }
            let hit = &search.results.files[index - file_start];
            let name = tree::summary_line(
                hit["artifact"].as_str().expect("project file name"),
                width / 2,
            );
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
                spans.extend(highlighted(hit, available - 2, p, Role::Muted));
                spans.push(styled("”", p.style(Role::Muted)));
            }
            let row = Rect::new(list.x + inset, list.y + y, width, 1);
            draw_result(frame, hits, row, spans, index, current, p);
            y += 1;
        }
    }
    app.search.as_mut().expect("search layer").first = first;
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
    let selection = Rect {
        width: frame.area().right().saturating_sub(row.x),
        ..row
    };
    p.select(frame.buffer_mut(), selection, current);
    hits.push((row, Hit::SearchResult(index)));
}
