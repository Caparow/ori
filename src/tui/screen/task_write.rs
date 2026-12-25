use super::form::{line, refusal, render_focus_bar, render_input};
use super::{
    App, Hit, Hits, Layer, Palette, Paragraph, Rect, Role, Stylize, Wrap, clean, clear,
    editor_window, fits_modal, row_within, styled,
};
use crate::tui::form::{FieldKind, Focus, Form, status_choice};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin},
    text::{Line, Span},
};

const REASON_INPUT_WIDTH: u16 = 60;

pub(super) fn status_panel(
    frame: &mut Frame,
    form: &Form,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
    focused: bool,
) -> u16 {
    let mut y = 1;
    let original = form.task.as_ref().expect("status form").record["status"]
        .as_str()
        .expect("original status");
    for (index, field) in form
        .fields
        .iter()
        .enumerate()
        .filter(|(index, _)| form.visible_field(*index))
    {
        let row = row_within(area, y);
        if row.is_empty() {
            break;
        }
        let cell = Rect::new(row.x - 1, row.y, row.width + 1, 1);
        let focus = form.focus == Focus::Field(index);
        let label_width = 11.min(cell.width);
        line(frame, cell, &format!(" {}", field.label), Role::Muted, p);
        if focused && focus {
            render_focus_bar(frame, cell, p);
        }
        let input_width = cell.width - label_width;
        let input_start = cell.x + label_width;
        if field.kind == FieldKind::Choice {
            let chevrons = p.style(Role::Accent);
            let value = Line::from(vec![
                styled("‹ ", chevrons),
                styled(
                    clean(&form.field_display(field)),
                    p.style(if field.key == "status" && field.input.value == "closed" {
                        Role::Success
                    } else {
                        Role::Text
                    }),
                ),
                styled(" ›", chevrons),
                Span::raw(" "),
            ]);
            let width = input_width.min(value.width() as u16 + 1);
            render_input(
                frame,
                Rect::new(input_start, cell.y, width, 1),
                value,
                0,
                false,
                &p.choice(),
            );
            if index == 0 {
                let was = format!("   was {}", status_choice(original));
                line(
                    frame,
                    Rect::new(input_start + width, cell.y, input_width - width, 1),
                    &was,
                    Role::Muted,
                    p,
                );
            }
        } else {
            let width = input_width.min(REASON_INPUT_WIDTH);
            let reason = if focused && focus {
                editor_window(&field.input, width, p.style(Role::Accent))
            } else {
                if field.input.value.is_empty() {
                    Line::from(styled("(optional)", p.style(Role::Muted)))
                } else {
                    Line::raw(clean(&field.input.value))
                }
            };
            render_input(
                frame,
                Rect::new(input_start, cell.y, width, 1),
                reason,
                0,
                false,
                p,
            );
        }
        hits.push((cell, Hit::Field(index)));
        y += 1;
    }
    let error = refusal(form);
    y += 1;
    if error.is_empty() {
        y += 1;
    } else if y + 1 < area.height {
        let widget = super::form::error_block(&error, p);
        let height = (widget.line_count(area.width) as u16).min(area.height - y - 1);
        frame.render_widget(widget, Rect::new(area.x, area.y + y, area.width, height));
        y += height;
    }
    line(
        frame,
        row_within(area, y),
        &"─".repeat(area.width.into()),
        Role::Faint,
        p,
    );
    (y + 1).min(area.height)
}

pub(super) fn move_result(frame: &mut Frame, app: &mut App, area: Rect, p: &Palette) {
    let result = app.move_result.as_ref().expect("move result");
    let area = area.inner(Margin::new(2, 1));
    let count = result.mapping.len();
    let tasks = crate::vocabulary::counted(count as u64, "task");
    let title = format!("Moved {tasks} to {}", app.label(&result.project));
    frame.render_widget(
        Paragraph::new(styled(title, p.style(Role::Text)).bold()),
        row_within(area, 0),
    );
    let count = usize::from(area.height.saturating_sub(4));
    let start = usize::from(result.scroll).min(result.mapping.len().saturating_sub(count));
    for (index, (from, to, title)) in result.mapping.iter().skip(start).take(count).enumerate() {
        let cells: [Rect; 4] = Layout::horizontal([
            Constraint::Length(10),
            Constraint::Length(2),
            Constraint::Length(10),
            Constraint::Min(1),
        ])
        .areas(row_within(area, index as u16 + 2));
        line(frame, cells[0], from, Role::Muted, p);
        line(frame, cells[1], "→", Role::Muted, p);
        frame.render_widget(
            Paragraph::new(styled(to.clone(), p.style(Role::Text)).bold()),
            cells[2],
        );
        line(frame, cells[3], title, Role::Text, p);
    }
    let last = result.mapping.len().min(count) as u16 + 3;
    let text = format!(
        "IDs changed because the task left {}. Links and history moved with it.",
        app.label(&result.source)
    );
    frame.render_widget(
        Paragraph::new(styled(text, p.style(Role::Muted))).wrap(Wrap { trim: true }),
        row_within(area, last),
    );
}

pub(super) fn remove_confirmation(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &Palette,
) {
    let confirmation = app.link_confirmation();
    if fits_modal(area) {
        let width = 70.min(area.width);
        let error = confirmation.refusal.as_ref().map(|refusal| {
            super::form::error_block(&refusal.text("remove the link", confirmation.show_code), p)
        });
        let lines = error
            .as_ref()
            .map_or(0, |widget| widget.line_count(width - 4) as u16);
        let panel = super::shell::modal(frame, area, width, 6 + lines, "Remove link", None, p);
        let prompt = super::workspace::columns(panel, 1, panel.width.saturating_sub(2));
        line(
            frame,
            row_within(prompt, 0),
            "Remove this link?",
            Role::Failure,
            p,
        );
        let target = crate::tui::form::link_text(&confirmation.link, &confirmation.owner);
        line(
            frame,
            row_within(prompt, 2),
            &format!(
                "{}  {target}",
                confirmation.owner.as_str().expect("link owner")
            ),
            Role::Text,
            p,
        );
        if let Some(error) = error {
            frame.render_widget(error, super::workspace::below(prompt, 3));
        }
        hits.clear();
        return;
    }
    let selected = app.inspector.as_ref().and_then(|task| {
        let choices = app.link_choices();
        if let Some(choices) = choices {
            return hits.iter().find_map(|(cell, hit)| matches!(hit, Hit::LinkChoice(i) if *i == choices.selected).then_some(*cell));
        }
        if !matches!(task.selected_action(), Some(crate::tui::app::InspectorAction::Link(edge)) if edge == confirmation.link) {
            return None;
        }
        let index = task.index;
        hits.iter().find_map(|(cell, hit)| matches!(hit, Hit::InspectorIndex(i) if *i == index).then_some(*cell))
    });
    let last = area.height.saturating_sub(1);
    let prompt = if app.content_layer() == Layer::Task {
        selected
            .map(|cell| {
                let y = if cell.bottom() < area.bottom() {
                    cell.bottom()
                } else {
                    cell.y.saturating_sub(1).max(area.y)
                };
                Rect::new(cell.x, y, cell.width, 1)
            })
            .unwrap_or_else(|| row_within(area, last))
    } else {
        row_within(area, last)
    };
    hits.clear();
    clear(frame, prompt, p);
    frame.render_widget(
        Paragraph::new(styled(" Remove this link?", p.style(Role::Failure)).bold()),
        prompt,
    );

    if let Some(refusal) = &confirmation.refusal {
        let text = refusal.text("remove the link", confirmation.show_code);
        let widget = super::form::error_block(&text, p);
        let width = area.width.saturating_sub(4);
        let above = prompt.y - area.y;
        let below = area.bottom() - prompt.bottom();
        let height = (widget.line_count(width) as u16).min(above.max(below));
        let y = if height <= below {
            prompt.bottom()
        } else {
            prompt.y - height
        };
        let block = Rect::new(area.x + 2, y, width, height);
        clear(frame, block, p);
        frame.render_widget(widget, block);
    }
}
