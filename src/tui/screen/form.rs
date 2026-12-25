use super::{
    Hit, Hits, Palette, Paragraph, Rect, Role, SELECTION_BAR_WIDTH, SEPARATOR, Stylize, TaskWrite,
    Wrap, clean, cursor_line, editor_window, range, row_within, styled,
};
use crate::tui::form::FormKind;
use crate::tui::form::{FieldKind, Focus, Form};
use crate::tui::theme::SELECTION_BAR;
use crate::vocabulary::kind_label;
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Padding},
};
use unicode_width::UnicodeWidthStr;

const FORM_BODY_COLUMNS: u16 = 78;
const ERROR_WRAP_COLUMNS: usize = 58;

pub(super) fn line(frame: &mut Frame, area: Rect, text: &str, role: Role, p: &Palette) {
    frame.render_widget(Paragraph::new(styled(clean(text), p.style(role))), area);
}

pub(super) fn refusal(form: &Form) -> String {
    let action = match form.kind {
        FormKind::Task => {
            let task = form.task.as_ref().expect("task form");
            let id = task.record["id"].as_str().unwrap_or("");
            match task.write {
                TaskWrite::Status if form.fields[0].input.value == "closed" => {
                    format!("close {id}")
                }
                TaskWrite::Status => format!("change the status of {id}"),
                TaskWrite::Edit => format!("save changes to {id}"),
                TaskWrite::Move => format!("move {id}"),
                TaskWrite::Archive => format!("archive {id}"),
                TaskWrite::Restore => format!("restore {id}"),
                TaskWrite::Add => "create the task".into(),
                TaskWrite::Note => format!("add the note to {id}"),
                TaskWrite::Link => format!("link {id}"),
            }
        }
        FormKind::Register => format!("register {}", form.fields[0].input.value),
        FormKind::Reopen => "reopen the decision".into(),
        FormKind::Answer => "record the answer".into(),
        FormKind::TimelineFilter | FormKind::TaskFilters => "apply the filters".into(),
        FormKind::AppendLog => "append the log entry".into(),
        FormKind::SaveCopy => "save the file copy".into(),
    };
    if let Some(refusal) = &form.refusal {
        refusal.text(&action, form.show_code)
    } else {
        String::new()
    }
}

pub(super) fn error_block(error: &str, p: &Palette) -> Paragraph<'static> {
    Paragraph::new(
        clean(error)
            .lines()
            .enumerate()
            .map(|(index, line)| {
                if index == 0 {
                    Line::from(styled(line.to_owned(), p.style(Role::Failure)).bold())
                } else if line == "Agents close flows over MCP or the CLI." {
                    Line::from(styled(line.to_owned(), p.style(Role::Muted)))
                } else if let Some(fix) = line.strip_prefix("Fix: ") {
                    Line::from(vec![
                        styled("Fix: ", p.style(Role::Muted)),
                        styled(fix.to_owned(), p.style(Role::Text)),
                    ])
                } else {
                    Line::from(styled(line.to_owned(), p.style(Role::Text)))
                }
            })
            .collect::<Vec<_>>(),
    )
    .wrap(Wrap { trim: true })
}
pub(super) fn modal_height(form: &Form, available: u16) -> u16 {
    let fields = form
        .fields
        .iter()
        .enumerate()
        .filter(|(index, _)| form.visible_field(*index))
        .count() as u16;
    let extra = match form.task.as_ref().map(|task| task.write) {
        Some(TaskWrite::Move | TaskWrite::Archive) => 6,
        Some(TaskWrite::Edit) => 3,
        Some(TaskWrite::Link) => 2,
        _ => 0,
    };
    let content = if form.blocked() {
        form.task
            .as_ref()
            .map_or(0, |task| task.blockers.len() as u16 + 2)
    } else {
        3 * fields + extra + u16::from(form.subtitle.is_some())
    };
    let error = refusal(form);
    let error_rows = if error.is_empty() {
        0
    } else {
        error
            .lines()
            .map(|line| line.width().div_ceil(ERROR_WRAP_COLUMNS).max(1) as u16)
            .sum()
    };
    let total = if form.is_write(TaskWrite::Status) {
        fields + error_rows.max(1) + 7
    } else {
        content + error_rows + 7
    };
    total.min(available)
}

pub(super) fn form_view(
    frame: &mut Frame,
    form: &Form,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    focused: bool,
) {
    let area = super::workspace::below(area, 1);
    let area =
        super::workspace::columns(area, 1, area.width.saturating_sub(2).min(FORM_BODY_COLUMNS));
    let title = format!(" {}", clean(&form.title));
    frame.render_widget(
        Paragraph::new(styled(title, p.style(Role::Text)).bold()),
        row_within(area, 0),
    );
    if form.is_write(TaskWrite::Status) {
        super::task_write::status_panel(frame, form, area, hits, p, focused);
        return;
    }
    if let Some(conflict) = form.conflict() {
        frame.render_widget(
            Paragraph::new(styled(
                format!(
                    " {} changed this task while you were editing.",
                    clean(&conflict.actor)
                ),
                p.style(Role::Failure),
            ))
            .bold(),
            row_within(area, 2),
        );
        let field = conflict
            .fields
            .iter()
            .map(|(name, _, _)| name.width())
            .max()
            .unwrap_or(0)
            .max(7) as u16
            + 2;
        let mine = conflict
            .fields
            .iter()
            .map(|(_, value, _)| value.width())
            .max()
            .unwrap_or(0)
            .max(5) as u16
            + 1;
        let columns = [
            Constraint::Length(field.min(area.width / 3)),
            Constraint::Length(mine.min(area.width.saturating_sub(field) / 2)),
            Constraint::Min(1),
        ];
        for (y, cells) in std::iter::once(["Field", "Yours", "Now saved"])
            .chain(
                conflict
                    .fields
                    .iter()
                    .map(|(field, mine, saved)| [field.as_str(), mine.as_str(), saved.as_str()]),
            )
            .enumerate()
            .take(usize::from(area.height.saturating_sub(4)))
        {
            let cells_area: [Rect; 3] = Layout::horizontal(columns)
                .spacing(1)
                .areas(row_within(area, y as u16 + 3));
            for (cell, text) in cells_area.into_iter().zip(cells) {
                line(
                    frame,
                    cell,
                    &format!(" {}", text.replace('\n', " ↵ ")),
                    if y == 0 { Role::Muted } else { Role::Text },
                    p,
                );
            }
        }
        let end = (conflict.fields.len() as u16 + 5).min(area.height.saturating_sub(1));
        let key = p.style(Role::Text).bold();
        let label = p.style(Role::Muted);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(" ctrl-o", key),
                styled(" save mine over it   ", label),
                styled("ctrl-r", key),
                styled(" use the saved version", label),
            ])),
            row_within(area, end),
        );
        return;
    }

    let mut top = if form.kind == FormKind::TimelineFilter && area.height < 32 {
        1
    } else {
        2
    };
    if let Some(subtitle) = &form.subtitle {
        line(
            frame,
            row_within(area, 1),
            &format!(" {subtitle}"),
            Role::Muted,
            p,
        );
        top += 1;
    }
    if let Some(task) = &form.task
        && task.write == TaskWrite::Edit
    {
        frame.render_widget(
            Paragraph::new(styled(" Type", p.style(Role::Muted))),
            row_within(area, top),
        );
        let kind = kind_label(task.record["type"].as_str().unwrap_or("task"));
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                styled(format!(" {kind}"), p.style(Role::Text)),
                styled(" · set when the task was created", p.style(Role::Muted)),
            ])),
            row_within(area, top + 1),
        );
        top += 3;
    }

    if form.blocked()
        && let Some(task) = form.task.as_ref().filter(|t| t.write == TaskWrite::Archive)
    {
        let message = format!(
            "Archive is not available yet:\n{}",
            task.blockers.join("\n")
        );
        let body = super::workspace::below(area, top);
        frame.render_widget(
            error_block(&message, p),
            super::workspace::columns(body, 1, body.width.saturating_sub(2)),
        );
        return;
    }
    fields(frame, form, area, hits, p, top, focused);
}

pub(super) const ANSWER_ROWS: u16 = 4;

pub(super) fn fields(
    frame: &mut Frame,
    form: &Form,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    mut top: u16,
    focused: bool,
) {
    let error = refusal(form);
    let error_widget = error_block(&error, p);
    let inset = area.width.saturating_sub(2);
    let written_answer = form.kind == FormKind::Answer && form.plain_enter_newline();
    let minimum = if written_answer { ANSWER_ROWS } else { 2 };
    let error_height = if error.is_empty() {
        0
    } else {
        (error_widget.line_count(inset) as u16).min(area.height.saturating_sub(top + minimum))
    };
    let extra = match form.task.as_ref().map(|task| task.write) {
        Some(TaskWrite::Move | TaskWrite::Archive) => 6,
        Some(TaskWrite::Link) => 2,
        _ => 0,
    };
    let bottom = area.bottom().saturating_sub(error_height + extra);
    let count = form
        .fields
        .iter()
        .enumerate()
        .filter(|(index, _)| form.visible_field(*index))
        .count();
    let focused_index = match form.focus {
        Focus::Field(index) => index,
        Focus::Refusal => count.saturating_sub(1),
    };
    let available = bottom.saturating_sub(area.y + top);
    let toggles = form
        .fields
        .iter()
        .take_while(|field| field.kind == FieldKind::Choice)
        .count();
    let grid_rows = (toggles as u16).div_ceil(2);
    let skip = if form.kind == FormKind::TimelineFilter
        && available > grid_rows + 2 * (count - toggles) as u16
    {
        for (i, field) in form.fields[..toggles].iter().enumerate() {
            let row = row_within(area, top + i as u16 / 2);
            let cell =
                super::workspace::columns(row, (i as u16 % 2) * (row.width / 2), row.width / 2);
            let mark = if field.input.value == "On" { "x" } else { " " };
            line(
                frame,
                cell,
                &format!(" [{mark}] {}", field.label),
                Role::Text,
                p,
            );
            if focused && focused_index == i {
                render_focus_bar(frame, cell, p);
            }
            hits.push((cell, Hit::Field(i)));
        }
        top += grid_rows + 1;
        toggles
    } else {
        0
    };
    let available = bottom.saturating_sub(area.y + top);
    let compact = form.kind == FormKind::TimelineFilter && available < count as u16 * 3;
    let gap = u16::from(!compact && (!written_answer || available >= ANSWER_ROWS + 3));
    let multiline_rows = if written_answer {
        available.saturating_sub(ANSWER_ROWS - 1 + gap).clamp(1, 3)
    } else {
        2
    };
    let field_height = if written_answer {
        count as u16
    } else {
        (available.saturating_sub(u16::from(!compact)) / (2 + gap)).max(1)
    };
    let mut y = area.y + top;
    let visible = range(
        focused_index.saturating_sub(skip),
        count - skip,
        field_height,
    );
    let hidden = visible.end + skip < count && available >= 4;
    for index in visible {
        let index = index + skip;
        let field = &form.fields[index];
        let focus = form.focus == Focus::Field(index);
        if y >= bottom {
            break;
        }
        let row = row_within(area, y - area.y);
        if field.kind == FieldKind::Disclosure {
            let expanded = form.task.as_ref().expect("edit form").more;
            let heading = if expanded {
                " ▾ More fields"
            } else {
                " ▸ More fields"
            };
            let fields = [
                "severity",
                "evidence",
                "blocking",
                "PR URL",
                "position",
                "working revision",
            ];
            let preview = if expanded {
                String::new()
            } else {
                (0..=fields.len())
                    .rev()
                    .map(|n| {
                        let suffix = if n == fields.len() {
                            String::new()
                        } else {
                            format!(" +{}", fields.len() - n)
                        };
                        format!("  {}{suffix}", fields[..n].join(", "))
                    })
                    .find(|s| s.width() + heading.width() <= usize::from(area.width))
                    .unwrap_or_default()
            };
            let input = row;
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    styled(heading, p.style(Role::Accent)).bold(),
                    styled(preview, p.style(Role::Muted)),
                ])),
                input,
            );
            if focused && focus {
                render_focus_bar(frame, input, p);
            }
            hits.push((row, Hit::ToggleMore));
            y += 1;
            continue;
        }
        let label = format!(" {}", field.label);
        frame.render_widget(
            Paragraph::new(styled(label.clone(), p.style(Role::Muted))),
            row,
        );
        if let Some(hint) = field.hint {
            let width = hint.width() as u16;
            let right = area.width.min(FORM_BODY_COLUMNS);
            if right > width + label.width() as u16 + 3 {
                line(
                    frame,
                    Rect::new(area.x + right - width - 1, row.y, width, 1),
                    hint,
                    Role::Muted,
                    p,
                );
            }
        }
        let input_height = if field.key == "desc" || (focus || written_answer) && field.multiline()
        {
            multiline_rows
        } else {
            1
        };
        let input_height = input_height.min(bottom.saturating_sub(y + 1));
        if input_height == 0 {
            break;
        }
        let input = Rect::new(
            area.x + 1,
            y + 1,
            inset.min(FORM_BODY_COLUMNS),
            input_height,
        );
        let cursor_style = p.style(Role::Accent);
        let mut scroll = 0;
        let value = if field.kind == FieldKind::Choice {
            let display = form.field_display(field);
            let display = super::tree::middle(
                &display,
                input.width.saturating_sub(SELECTION_BAR_WIDTH + 4),
            );
            Text::from(Line::from(vec![
                styled("‹ ", cursor_style),
                styled(display, p.style(Role::Text)),
                styled(" ›", cursor_style),
            ]))
        } else if focus && input_height > 1 {
            let left = clean(&field.input.value[..field.input.cursor]);
            let right = clean(&field.input.value[field.input.cursor..]);
            // Wrapping can move the whole word containing the cursor to the next line.
            let width = input.width.saturating_sub(SELECTION_BAR_WIDTH);
            let mut prefix = format!("{left}▏");
            let mut room = usize::from(width.saturating_sub(1));
            for part in Span::raw(right.as_str()).styled_graphemes(Style::default()) {
                if part.symbol.trim().is_empty() || part.symbol.width() > room {
                    break;
                }
                room -= part.symbol.width();
                prefix.push_str(part.symbol);
            }
            scroll = Paragraph::new(prefix)
                .wrap(Wrap { trim: false })
                .line_count(width)
                .saturating_sub(usize::from(input_height))
                .min(usize::from(u16::MAX)) as u16;
            let mut before = left.rsplit('\n');
            let mut after = right.split('\n');
            let cursor = cursor_line(
                before.next().expect("line before cursor").into(),
                after.next().expect("line after cursor").into(),
                cursor_style,
            );
            Text::from(
                before
                    .rev()
                    .map(|line| Line::raw(line.to_owned()))
                    .chain([cursor])
                    .chain(after.map(|line| Line::raw(line.to_owned())))
                    .collect::<Vec<_>>(),
            )
        } else if focus {
            Text::from(editor_window(&field.input, input.width, cursor_style))
        } else {
            Text::raw(clean(&field.input.value).replace('\n', " ↵ "))
        };
        let choice = p.choice();
        render_input(
            frame,
            input,
            value,
            scroll,
            input_height > 1,
            if field.kind == FieldKind::Choice {
                &choice
            } else {
                p
            },
        );
        if focused && focus {
            render_focus_bar(frame, row_within(area, y - area.y + 1), p);
        }
        hits.push((
            Rect::new(area.x, y, input.width + 1, input_height + 1),
            Hit::Field(index),
        ));
        y += input_height + 1 + gap;
    }

    if hidden && bottom > area.y {
        line(
            frame,
            Rect::new(area.x, bottom - 1, area.width, 1),
            " ↓ more fields",
            Role::Muted,
            p,
        );
    }
    if let Some(task) = &form.task {
        let tail = Rect::new(
            area.x,
            y.min(area.bottom()),
            area.width,
            area.bottom().saturating_sub(y + error_height),
        );
        match task.write {
            TaskWrite::Move => {
                let count = task.branch.len().max(1);
                if task.projects.iter().any(|(project, _)| {
                    project == &form.fields[0].input.value
                        && *project != form.reload_scope()["project"]
                }) {
                    line(
                        frame,
                        row_within(tail, 0),
                        &if count == 1 {
                            " Moving to another project gives the task a new ID.".into()
                        } else {
                            format!(" Moving to another project gives the {count} tasks new IDs.")
                        },
                        Role::Attention,
                        p,
                    );
                }
                let first = u16::from(form.fields[0].input.value != form.reload_scope()["project"]);
                if form.choosing_parent() {
                    let selected = task.parent_index;
                    let start = selected.saturating_sub(3);
                    let remaining = form.parent_matches().count().saturating_sub(start + 4);
                    if remaining > 0 {
                        line(
                            frame,
                            row_within(tail, first + 4),
                            &format!(" ↓ {remaining} more"),
                            Role::Muted,
                            p,
                        );
                    }
                    for (index, row) in form.parent_matches().enumerate().skip(start).take(4) {
                        let id = row["id"].as_str().expect("parent ID");
                        let cell = row_within(tail, first + (index - start) as u16);
                        line(
                            frame,
                            cell,
                            &format!(
                                "{}{id} {}",
                                if index == selected {
                                    SELECTION_BAR
                                } else {
                                    " "
                                },
                                row["title"].as_str().unwrap_or("")
                            ),
                            if index == selected {
                                Role::Accent
                            } else {
                                Role::Muted
                            },
                            p,
                        );
                        if !cell.is_empty() {
                            hits.push((cell, Hit::MoveParent(id.into())));
                        }
                    }
                }
            }
            TaskWrite::Archive => {
                frame.render_widget(
                    Paragraph::new("No passes in progress and no open flows in this branch.")
                        .style(p.style(Role::Muted))
                        .wrap(Wrap { trim: true }),
                    super::workspace::columns(tail, 1, tail.width.saturating_sub(2)),
                );
            }
            TaskWrite::Link => {
                let titles = form
                    .link_targets()
                    .filter_map(|id| {
                        let row = task.candidates.iter().find(|row| row["id"] == id)?;
                        Some(format!("{id} {}", row["title"].as_str()?))
                    })
                    .collect::<Vec<_>>()
                    .join(SEPARATOR);
                line(
                    frame,
                    row_within(tail, 0),
                    &format!(" {titles}"),
                    Role::Muted,
                    p,
                );
            }
            _ => {}
        }
    }
    if error_height > 0 {
        let top = (y + extra).min(area.bottom() - error_height);
        frame.render_widget(
            error_widget,
            Rect::new(area.x + 1, top, inset, error_height),
        );
        if focused && form.focus == Focus::Refusal {
            render_focus_bar(frame, row_within(area, top - area.y), p);
        }
    }
}

pub(super) fn render_input<'a>(
    frame: &mut Frame,
    area: Rect,
    value: impl Into<Text<'a>>,
    scroll: u16,
    multiline: bool,
    p: &Palette,
) {
    let widget = Paragraph::new(value)
        .block(Block::new().padding(Padding::left(SELECTION_BAR_WIDTH)))
        .style(p.input());
    let widget = if multiline {
        widget.wrap(Wrap { trim: false }).scroll((scroll, 0))
    } else {
        widget
    };
    frame.render_widget(widget, area);
}

pub(super) fn render_focus_bar(frame: &mut Frame, area: Rect, p: &Palette) {
    if !area.is_empty() {
        frame.render_widget(
            Paragraph::new(styled(
                SELECTION_BAR,
                p.style(Role::Canvas)
                    .patch(p.style(Role::Accent))
                    .remove_modifier(Modifier::UNDERLINED),
            )),
            Rect::new(area.x, area.y, SELECTION_BAR_WIDTH, 1),
        );
    }
}
