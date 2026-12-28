use super::controls::{error_block, line, refusal, render_focus_bar, render_input};
use super::{
    Hit, Output, Palette, Paragraph, Rect, Role, SELECTION_BAR_WIDTH, SEPARATOR, Stylize,
    TaskWrite, Wrap, clean, cursor_line, editor_window, range, row_within, styled,
};
use crate::presentation::kind_label;
use crate::tui::bindings::{SAVE_MINE, USE_SAVED};
use crate::tui::form::FormKind;
use crate::tui::form::{FieldKind, Focus, Form};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    text::{Line, Text},
};
use unicode_width::UnicodeWidthStr;

const FORM_BODY_COLUMNS: u16 = 78;
const ERROR_WRAP_COLUMNS: usize = 58;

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

pub(super) const MIN_ROWS: u16 = 5; // Title, spacing and focused field with its label.
const FIELD_ROWS: u16 = 2; // Label and input.
const SUBTITLE_ROWS: u16 = 1;
const TYPE_ROWS: u16 = 3; // Label, task type and gap.

pub(super) fn form_view(
    frame: &mut Frame,
    form: &Form,
    area: Rect,
    output: &mut Output,
    p: &Palette,
    focused: bool,
) {
    let area = super::below(area, 1);
    let area =
        super::widgets::columns(area, 1, area.width.saturating_sub(2).min(FORM_BODY_COLUMNS));
    let title = format!(" {}", clean(&form.title));
    frame.render_widget(
        Paragraph::new(styled(title, p.style(Role::Text)).bold()),
        row_within(area, 0),
    );
    if form.is_write(TaskWrite::Status) {
        super::task_write::status_panel(frame, form, area, output, p, focused);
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
                styled(format!(" {}", SAVE_MINE.chord()), key),
                styled(format!(" {}   ", SAVE_MINE.label()), label),
                styled(USE_SAVED.chord(), key),
                styled(format!(" {}", USE_SAVED.label()), label),
            ])),
            row_within(area, end),
        );
        return;
    }

    let mut top =
        if area.height < MIN_ROWS || form.kind == FormKind::TimelineFilter && area.height < 32 {
            1
        } else {
            2
        };
    if let Some(subtitle) = &form.subtitle
        && area.height >= top + SUBTITLE_ROWS + FIELD_ROWS
    {
        line(
            frame,
            row_within(area, 1),
            &format!(" {subtitle}"),
            Role::Muted,
            p,
        );
        top += SUBTITLE_ROWS;
    }
    if let Some(task) = &form.task
        && task.write == TaskWrite::Edit
        && area.height >= top + TYPE_ROWS + FIELD_ROWS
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
        top += TYPE_ROWS;
    }

    if form.blocked()
        && let Some(task) = form.task.as_ref().filter(|t| t.write == TaskWrite::Archive)
    {
        let message = format!(
            "Archive is not available yet:\n{}",
            task.blockers.join("\n")
        );
        let body = super::below(area, top);
        frame.render_widget(
            error_block(&message, p),
            super::widgets::columns(body, 1, body.width.saturating_sub(2)),
        );
        return;
    }
    fields(frame, form, area, output, p, top, focused);
}

pub(super) const ANSWER_ROWS: u16 = 4;

pub(super) fn fields(
    frame: &mut Frame,
    form: &Form,
    area: Rect,
    output: &mut Output,
    p: &Palette,
    mut top: u16,
    focused: bool,
) {
    let error = refusal(form);
    let error_widget = error_block(&error, p);
    let inset = area.width.saturating_sub(2);
    let written_answer =
        form.kind == FormKind::Answer && form.fields.first().is_some_and(|f| f.multiline());
    let minimum = if written_answer {
        ANSWER_ROWS
    } else {
        FIELD_ROWS
    };
    let mut optional = area.height.saturating_sub(top + minimum);
    let error_height = if error.is_empty() {
        0
    } else {
        super::grant(&mut optional, error_widget.line_count(inset) as u16)
    };
    let extra = super::grant(
        &mut optional,
        match form.task.as_ref().map(|task| task.write) {
            Some(TaskWrite::Move | TaskWrite::Archive) => 6,
            Some(TaskWrite::Link) => 2,
            _ => 0,
        },
    );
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
                super::widgets::columns(row, (i as u16 % 2) * (row.width / 2), row.width / 2);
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
            output.targets.push((cell, Hit::Field(i)));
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
    let field_height = if written_answer && available >= ANSWER_ROWS {
        count as u16
    } else {
        (available.saturating_sub(u16::from(!compact)) / (2 + gap)).max(1)
    };
    let mut y = area.y + top;
    let mut visible = range(
        focused_index.saturating_sub(skip),
        count - skip,
        field_height,
    );
    let hidden = visible.end + skip < count && available >= 4;
    let input_rows = |index: usize| {
        let field = &form.fields[index];
        if field.key == "desc"
            || (form.focus == Focus::Field(index) || written_answer) && field.multiline()
        {
            multiline_rows
        } else {
            1
        }
    };
    let fields_bottom = bottom - u16::from(hidden);
    if form.is_write(TaskWrite::Edit) {
        let mut room = available - u16::from(hidden);
        for index in (visible.start..visible.end).rev() {
            let height = if form.fields[index].kind == FieldKind::Disclosure {
                1
            } else {
                1 + input_rows(index)
            };
            if height > room && index < focused_index {
                visible.start = index + 1;
                break;
            }
            room = room.saturating_sub(height + gap);
        }
    }
    for index in visible {
        let index = index + skip;
        let field = &form.fields[index];
        let focus = form.focus == Focus::Field(index);
        if y >= fields_bottom {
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
            output.targets.push((row, Hit::ToggleMore));
            y += 1;
            continue;
        }
        let label = format!(" {}", field.label);
        frame.render_widget(
            Paragraph::new(styled(label.clone(), p.style(Role::Muted))),
            row,
        );
        if let Some(hint) = field.hint.as_deref() {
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
        let input_height = input_rows(index).min(fields_bottom.saturating_sub(y + 1));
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
        if focus && field.multiline() {
            output.outcome.wrap_width = Some(input.width.saturating_sub(SELECTION_BAR_WIDTH + 1));
        }
        let mut scroll = 0;
        let value = if field.kind == FieldKind::Choice {
            let display = form.field_display(field);
            let display = super::widgets::middle(
                &display,
                input.width.saturating_sub(SELECTION_BAR_WIDTH + 4),
            );
            Text::from(Line::from(vec![
                styled("‹ ", cursor_style),
                styled(display, p.style(Role::Text)),
                styled(" ›", cursor_style),
            ]))
        } else if focus && input_height > 1 {
            let value = &field.input.value;
            let cursor = field.input.cursor;
            let lines = crate::tui::form::visual_lines(
                value,
                output.outcome.wrap_width.unwrap_or(form.wrap_width),
            );
            let active = lines.partition_point(|line| line.start <= cursor) - 1;
            scroll = (active + 1)
                .saturating_sub(usize::from(input_height))
                .min(usize::from(u16::MAX)) as u16;
            let slice = |range| clean(&value[range]).replace('\t', " ");
            Text::from(
                lines
                    .into_iter()
                    .enumerate()
                    .map(|(i, line)| {
                        if i == active {
                            cursor_line(
                                slice(line.start..cursor),
                                slice(cursor..line.end),
                                cursor_style,
                            )
                        } else {
                            Line::raw(slice(line))
                        }
                    })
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
            input_height > 1 && !focus,
            if field.kind == FieldKind::Choice {
                &choice
            } else {
                p
            },
        );
        if focused && focus {
            render_focus_bar(frame, row_within(area, y - area.y + 1), p);
        }
        output.targets.push((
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
                let count = task.branch_tasks();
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
                    const PARENT_ROWS: u16 = 4;
                    let page = task.picker.page(selected, form.parent_matches().count());
                    let visible = super::widgets::picker_window(
                        &page,
                        task.picker.viewport.anchor(selected),
                        PARENT_ROWS.min(tail.height.saturating_sub(first)),
                    );
                    let start = visible.start;
                    let remaining = page.loaded.saturating_sub(visible.end);
                    let selection = crate::tui::theme::DrawContext::new(p, focused);
                    if page.more() && visible.contains(&page.loaded) {
                        let cell = row_within(tail, first + (page.loaded - start) as u16);
                        super::widgets::more_row(
                            frame,
                            cell,
                            1,
                            (page.label(), selected == page.loaded, Hit::MoreParents),
                            output,
                            &selection,
                        );
                    }
                    if task.picker.first_page_pending() && !page.more() && page.loaded == 0 {
                        line(frame, row_within(tail, first), " Loading…", Role::Accent, p);
                    }
                    if let Some(error) = &task.picker.error {
                        line(
                            frame,
                            row_within(tail, first + PARENT_ROWS),
                            error,
                            Role::Failure,
                            p,
                        );
                    } else if remaining > 0 {
                        line(
                            frame,
                            row_within(tail, first + PARENT_ROWS),
                            &format!(" ↓ {remaining} more"),
                            Role::Muted,
                            p,
                        );
                    }
                    for (index, row) in form
                        .parent_matches()
                        .enumerate()
                        .skip(start)
                        .take(visible.len())
                    {
                        let id = row["id"].as_str().expect("parent ID");
                        let cell = row_within(tail, first + (index - start) as u16);
                        line(
                            frame,
                            cell,
                            &format!(" {id} {}", row["title"].as_str().unwrap_or("")),
                            Role::Muted,
                            p,
                        );
                        selection.select(frame.buffer_mut(), cell, index == selected);
                        if !cell.is_empty() {
                            output.targets.push((cell, Hit::MoveParent(id.into())));
                        }
                    }
                    output.outcome.parent = Some(start);
                }
            }
            TaskWrite::Archive => {
                frame.render_widget(
                    Paragraph::new("No passes in progress and no open flows in this branch.")
                        .style(p.style(Role::Muted))
                        .wrap(Wrap { trim: true }),
                    super::widgets::columns(tail, 1, tail.width.saturating_sub(2)),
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
                if let Some(error) = &task.picker.error {
                    line(frame, row_within(tail, 1), error, Role::Failure, p);
                }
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
