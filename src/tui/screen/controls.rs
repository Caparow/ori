use super::*;
use crate::tui::form::Form;
use crate::tui::theme::SELECTION_BAR;
use ratatui::{text::Text, widgets::Padding};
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
        widget.wrap(Wrap { trim: false })
    } else {
        widget
    };
    frame.render_widget(widget.scroll((scroll, 0)), area);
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
