use super::*;
use crate::tui::app::author_label;
use crate::tui::bindings::{DIFFERENT_ANSWER, WHOLE_CONTEXT};

const NARROW_CARD_LIMIT: u16 = 60;
const BY_PREFIX: &str = "by ";
pub(super) const PANEL_COLUMNS: u16 = 72;
const PANEL_CHROME_ROWS: u16 = 4;
const ANSWER_LABEL: &str = "Answer  ";

fn line(frame: &mut Frame, area: Rect, y: u16, value: &str, style: Style) {
    widgets::text(frame, row_within(area, y), value, style);
}

#[derive(Default)]
struct CardRows {
    top: u16,
    asker: u16,
    title: u16,
    path: u16,
    tags: u16,
    before_context: u16,
    context: u16,
    context_link: u16,
    after_context: u16,
    notice: u16,
    after_notice: u16,
    warning: u16,
    choice: u16,
    after_choice: u16,
    before_answer: u16,
    answer: u16,
    credit: u16,
    reason: u16,
    before_options: u16,
    heading: u16,
    options: u16,
    write: u16,
    panel: u16,
    fields: u16,
}

fn allocate_rows(height: u16, want: CardRows) -> CardRows {
    let mut left = height;
    let mut rows = CardRows {
        title: grant(&mut left, want.title.min(1)),
        panel: grant(&mut left, want.panel.min(2)),
        warning: grant(&mut left, want.warning),
        answer: grant(&mut left, want.answer.min(1)),
        choice: grant(&mut left, want.choice.min(1)),
        ..CardRows::default()
    };
    let option = want.options.min(1);
    let credit = if want.warning > 0 && want.credit + option + want.reason.min(1) > left {
        want.credit.min(2)
    } else {
        want.credit
    };
    rows.credit = grant(&mut left, credit);
    if left > option {
        rows.reason = grant(&mut left, want.reason.min(1));
    }
    if want.options > 0 {
        let group = grant(&mut left, want.heading + want.options.min(2));
        rows.heading = u16::from(group >= 2);
        rows.options = group - rows.heading;
    }
    rows.fields = grant(&mut left, want.fields);
    rows.notice = grant(&mut left, want.notice);
    rows.context = grant(&mut left, want.context.min(1));
    rows.context_link = grant(
        &mut left,
        u16::from(want.context > rows.context || want.context_link > 0),
    );
    let upgrade = want.choice - rows.choice;
    if upgrade <= left {
        rows.choice += grant(&mut left, upgrade);
    }
    rows.asker = grant(&mut left, want.asker);
    rows.path = grant(&mut left, want.path);
    rows.tags = grant(&mut left, want.tags);

    let context = want.context + want.context_link;
    let extra_context = context - rows.context - rows.context_link;
    // Keep the usual option viewport when the surrounding card fits.
    let frame = want.top
        + want.before_context
        + want.after_context
        + want.after_notice
        + (want.panel - rows.panel)
        + want.write
        + extra_context
        + (want.title - rows.title);
    let bottom = u16::from(want.panel == 0 && want.write > 0);
    // Allow room for both scroll markers regardless of the selected option.
    let markers = want.options.min(3) - rows.options;
    let viewport = if want.answer == 0 && left >= frame + bottom + markers {
        (left - frame - bottom).min(want.options - rows.options)
    } else {
        want.options - rows.options
    };
    // A deferred draft includes its original question and context.
    if want.notice > 0 && want.panel == 0 {
        rows.title += grant(&mut left, want.title - rows.title);
        rows.context += grant(&mut left, extra_context);
        rows.before_context = grant(&mut left, want.before_context);
        rows.after_context = grant(&mut left, want.after_context);
        rows.after_notice = grant(&mut left, want.after_notice);
        rows.top = grant(&mut left, want.top);
    }
    rows.reason += grant(&mut left, want.reason - rows.reason);
    rows.answer += grant(&mut left, want.answer - rows.answer);
    rows.options += grant(&mut left, viewport);
    rows.write = grant(&mut left, want.write);
    rows.context += grant(&mut left, context - rows.context - rows.context_link);
    if rows.context_link > want.context_link && rows.context + rows.context_link == context {
        rows.context_link = 0;
        rows.context = context;
    }
    rows.title += grant(&mut left, want.title - rows.title);
    rows.panel += grant(&mut left, want.panel.saturating_sub(1 + rows.panel));
    if want.panel > 0 {
        rows.options += grant(&mut left, want.options - rows.options);
    }
    rows.before_answer = grant(&mut left, want.before_answer);
    rows.before_options = grant(&mut left, want.before_options);
    rows.after_context += grant(&mut left, want.after_context - rows.after_context);
    rows.before_context += grant(&mut left, want.before_context - rows.before_context);
    rows.after_notice += grant(&mut left, want.after_notice - rows.after_notice);
    rows.after_choice = grant(&mut left, want.after_choice);
    rows.panel += grant(&mut left, want.panel - rows.panel);
    rows.top += grant(&mut left, want.top - rows.top);
    if want.fields > 0 {
        rows.fields += left;
    }
    rows
}

fn wrapped(value: &str, style: Style) -> Paragraph<'static> {
    Paragraph::new(clean(value))
        .style(style)
        .wrap(Wrap { trim: true })
}

const TAGS_LABEL: &str = "Tags        ";

fn tags_line(tags: &str, p: &Palette) -> Line<'static> {
    let mut spans = vec![styled(TAGS_LABEL, p.style(Role::Muted))];
    spans.extend(super::widgets::tag_spans(&clean(tags), p));
    Line::from(spans)
}

fn height(widget: &Paragraph<'_>, width: u16) -> u16 {
    widget.line_count(width).min(usize::from(u16::MAX)) as u16
}

fn draw_text(frame: &mut Frame, rect: Rect, widget: Paragraph<'_>, style: Style) {
    if rect.is_empty() {
        return;
    }
    let cut = height(&widget, rect.width) > rect.height;
    frame.render_widget(widget, rect);
    if cut {
        frame.render_widget(
            styled("…", style),
            Rect::new(rect.right() - 1, rect.bottom() - 1, 1, 1),
        );
    }
}

pub(super) const MIN_ROWS: u16 = 4; // Title, heading and two choices.

pub(super) fn render(
    frame: &mut Frame,
    app: &App,
    content: Rect,
    output: &mut Output,
    p: &DrawContext<'_>,
    now: Timestamp,
    background: bool,
) {
    p.fill(frame.buffer_mut(), content);
    let area = Rect::new(
        content.x + 2,
        content.y,
        content.width.saturating_sub(4),
        content.height,
    );
    let decision = &app.loc.owner;
    let text = p.style(Role::Text);
    let muted = p.style(Role::Muted);
    let title = decision["title"].as_str().unwrap_or("");
    let age = decision["created_at"]
        .as_str()
        .map_or_else(String::new, |at| super::super::time::relative(at, now));
    let loaded = app.view_loaded();
    let asker_value = if loaded {
        &decision["author"]
    } else {
        &decision["asker"]
    };
    let asker = author_label(asker_value);
    let title = wrapped(title, text.bold());
    let expanded = app.decision_expanded && loaded;
    let preview = loaded && !expanded;
    let editor = match &app.mode {
        Mode::Form(form) if !background => Some(form),
        _ => None,
    };
    let card = preview && editor.is_none();
    let reviewing = card && app.has_layer(Layer::Review);
    let writable = card && app.can_answer_decision();
    let answered = card && decision["resolution"] == "answered";
    let options = decision["options"]
        .as_array()
        .filter(|_| card)
        .map_or(&[][..], Vec::as_slice);
    let selected = app.loc.index.min(options.len().saturating_sub(1));
    let (desc, context_style) = decision["desc"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map_or(("No context.", muted), |desc| (desc, text));
    let context = wrapped(desc, context_style);
    let count = if answered && decision["desc"].as_str().is_none_or(str::is_empty) {
        0
    } else {
        height(&context, area.width)
    };
    let context_rows = if preview {
        count.min(if area.width < NARROW_WIDTH { 2 } else { 3 })
    } else {
        0
    };
    let continued = decision["continuations"]
        .as_array()
        .is_some_and(|parts| parts.iter().any(|part| part["field"] == "/desc"));
    let editing = !background && matches!(app.top_layer(), Layer::Review | Layer::Form);
    let notice_style = if app.top_layer() == Layer::Discard || (editing && app.deferred.is_some()) {
        p.style(Role::Attention)
    } else {
        p.style(Role::Failure)
    };
    let notice = if background {
        None
    } else if app.top_layer() == Layer::Discard {
        Some(("Discard changes?".into(), 1))
    } else if editing && app.deferred.is_some() {
        app.deferred.as_ref().map(|message| {
            (
                format!("{message}  {}", crate::tui::bindings::RELOAD.caption()),
                2,
            )
        })
    } else if reviewing && app.review().form.refusal.is_some() {
        Some((super::controls::refusal(&app.review().form), 3))
    } else if preview && !editing {
        app.deferred.clone().map(|draft| (draft, 2))
    } else {
        None
    }
    .map(|(message, max)| (wrapped(&message, notice_style), max));
    let notice_rows = notice
        .as_ref()
        .map_or(0, |(widget, max)| height(widget, area.width).min(*max));
    let who = author_label(&decision["answerer"]);
    let when = decision["answered_at"]
        .as_str()
        .map_or_else(String::new, |at| {
            let day = app.time.day(at);
            let day = if day == app.time.day(&now.to_string()) {
                "today".into()
            } else {
                day.map_or_else(String::new, super::super::time::LocalTime::long_date)
            };
            format!(" {day} {}", app.time.clock(at))
        });
    let answer = decision["answer"].as_str().unwrap_or("");
    let indent = (ANSWER_LABEL.width() as u16).min(area.width);
    let width = area.width - indent;
    let mut lines = clean(answer)
        .split('\n')
        .map(|line| Line::from(styled(line.to_owned(), text).bold()))
        .collect::<Vec<_>>();
    let kind = overview::answer_kind(decision);
    let name_style = p.actor_style(&decision["answerer"]);
    let attribution = Line::from(vec![
        styled(format!("{kind} · by "), muted),
        styled(&who, name_style),
        styled(&when, muted),
    ]);
    let inline =
        lines.len() == 1 && lines[0].width() + 2 + attribution.width() <= usize::from(width);
    let credit = Paragraph::new(attribution.clone()).wrap(Wrap { trim: true });

    let reason = decision["reason"]
        .as_str()
        .filter(|reason| !reason.is_empty())
        .map(|reason| {
            Paragraph::new(clean(&format!("“{reason}”")))
                .style(text)
                .wrap(Wrap { trim: true })
        });

    let body = if inline {
        lines[0].push_span("  ");
        lines[0].spans.extend(attribution.spans);
        Paragraph::new(lines)
    } else {
        Paragraph::new(lines).wrap(Wrap { trim: false })
    };
    let conflict = app
        .answer_conflict
        .as_ref()
        .filter(|_| answered)
        .map(|answer| {
            let choice = &answer.choice;
            let ago = decision["answered_at"]
                .as_str()
                .map_or_else(String::new, |at| super::super::time::relative(at, now));
            let mut message = format!(
                "{} answered this decision {ago}, before your answer arrived.\nYour choice: “{choice}”",
                author_label(&decision["answerer"])
            );
            if let Some(reason) = &answer.reason {
                message.push_str(&format!("\nYour reason: {reason}"));
            }
            (choice, wrapped(&message, text))
        });
    let tags = crate::tui::app::tag_text(&decision["tags"]);
    let tag_rows = (!expanded && !tags.is_empty()).then(|| {
        Paragraph::new(tags_line(&tags, p))
            .style(p.style(Role::Ident))
            .wrap(Wrap { trim: true })
    });
    let tag_height = tag_rows
        .as_ref()
        .map_or(0, |widget| height(widget, area.width));
    let more_context = continued || count > context_rows || tag_height > 2;
    let panel_width = area.width.min(PANEL_COLUMNS);
    let prompt = reviewing.then(|| {
        let message = format!(
            "Record “{}” for {}?",
            app.review().answer,
            task_label(decision)
        );
        let prompt = wrapped(&message, text.bold());
        let lines = height(&prompt, panel_width);
        (prompt, lines)
    });
    let rows = allocate_rows(
        area.height,
        CardRows {
            top: 1,
            asker: 1,
            title: height(&title, area.width).min(2),
            path: 1,
            tags: tag_height.min(2),
            before_context: 1,
            context: context_rows,
            context_link: u16::from(preview && !reviewing && more_context),
            after_context: u16::from(preview),
            notice: notice_rows,
            after_notice: u16::from(notice.is_some()),
            warning: u16::from(conflict.is_some()),
            choice: conflict
                .as_ref()
                .map_or(0, |(_, msg)| height(msg, area.width)),
            after_choice: u16::from(conflict.is_some()),
            before_answer: u16::from(answered),
            answer: if answered { height(&body, width) } else { 0 },
            credit: if answered && !inline {
                height(&credit, width)
            } else {
                0
            },
            reason: if answered {
                reason.as_ref().map_or(0, |r| height(r, width).min(3))
            } else {
                0
            },
            before_options: u16::from(answered),
            heading: u16::from(!options.is_empty()),
            options: options.len().min(usize::from(u16::MAX)) as u16,
            write: u16::from(writable && !reviewing),
            fields: if let Some(form) = editor {
                let error = controls::refusal(form);
                form::ANSWER_ROWS
                    + if error.is_empty() {
                        0
                    } else {
                        height(
                            &controls::error_block(&error, p),
                            area.width.saturating_sub(1).max(1),
                        )
                    }
            } else {
                0
            },
            panel: prompt.as_ref().map_or(0, |(_, lines)| {
                lines.saturating_add(PANEL_CHROME_ROWS).min(area.height)
            }),
        },
    );
    let mut y = 0;
    let mut section = |height: u16| {
        let rect = Rect::new(area.x, area.y + y, area.width, height);
        y += height;
        rect
    };
    if rows.top == 0 {
        super::clear(frame, super::row_within(content, 0), p);
    }
    let top = section(rows.top);
    let asker = Line::from(vec![
        styled(format!("{}  asked by ", task_label(decision)), muted),
        styled(asker, p.actor_style(asker_value)),
        styled(format!(" {age}"), muted),
    ]);
    let rect = section(rows.asker);
    if asker.width() > usize::from(rect.width) {
        line(frame, rect, 0, &asker.to_string(), muted);
    } else {
        frame.render_widget(asker, rect);
    }

    draw_text(frame, section(rows.title), title, text.bold());
    if rows.path > 0 {
        line(
            frame,
            section(rows.path),
            0,
            &overview::context_path(app, decision, true, area.width),
            muted,
        );
    }
    if let Some(widget) = tag_rows {
        if rows.tags < tag_height && !background {
            output.outcome.decision_context_hint = true;
        }
        draw_text(frame, section(rows.tags), widget, p.style(Role::Ident));
    }
    section(rows.before_context);
    if !loaded {
        if app.view_loading() {
            line(frame, area, y, "Loading…", muted);
        }
        return;
    }
    if app.decision_expanded {
        let section = below(area, y);
        let expanded = app.decision_context().unwrap_or(desc);
        let mut content = clean(expanded);
        if !tags.is_empty() {
            content.push_str("\n\n");
        }
        let mut content = ratatui::text::Text::from(content);
        if !tags.is_empty() {
            content.lines.push(tags_line(&tags, p));
        }
        let widget = Paragraph::new(content)
            .wrap(Wrap { trim: true })
            .style(text);
        let height = widget.line_count(section.width);
        let offset =
            usize::from(app.scroll).min(height.saturating_sub(usize::from(section.height)));
        let offset = offset as u16;
        if !background {
            output.outcome.scroll = Some(offset);
        }
        frame.render_widget(widget.scroll((offset, 0)), section);
        return;
    }

    let mut preview_area = section(rows.context);
    let mut cell = section(rows.context_link);
    if reviewing || !card {
        let context = if continued && count <= rows.context {
            wrapped(&format!("{desc}…"), context_style)
        } else {
            context
        };
        draw_text(frame, preview_area, context, context_style);
    } else {
        if rows.context_link == 0 && rows.context > 0 && (rows.context < count || more_context) {
            let width = format!("… {}", WHOLE_CONTEXT.caption()).width() as u16;
            preview_area.width = preview_area.width.saturating_sub(width);
            cell = Rect::new(preview_area.right(), preview_area.y, width, 1);
        }
        frame.render_widget(context, preview_area);
        if !cell.is_empty() {
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    styled("… ", muted),
                    styled(WHOLE_CONTEXT.chord(), text).bold(),
                    styled(format!(" {}", WHOLE_CONTEXT.label()), muted),
                ])),
                cell,
            );
            if !background {
                output.outcome.decision_context_hint = true;
            }
            output
                .targets
                .push((cell, Hit::Cmd(WHOLE_CONTEXT.command())));
        }
    }
    let bottom = section(rows.after_context);
    if !top.is_empty() && !bottom.is_empty() && !expanded {
        let rect = Rect::new(area.x - 1, top.y, area.width + 2, bottom.bottom() - top.y);
        outline(frame, rect, Role::Faint, p);
    }
    if let Some((widget, _)) = notice {
        draw_text(frame, section(rows.notice), widget, notice_style);
        section(rows.after_notice);
    }
    let focused = app.top_layer() == Layer::Form;
    if let Some(form) = editor {
        form::fields(
            frame,
            form,
            {
                let mut rect = section(rows.fields);
                rect.x -= 1;
                rect.width += 1;
                rect
            },
            output,
            p,
            0,
            focused,
        );
        return;
    }

    if let Some((choice, message)) = conflict {
        line(
            frame,
            section(rows.warning),
            0,
            "Your answer was not recorded.",
            p.style(Role::Failure).bold(),
        );
        let rect = section(rows.choice);
        if rows.choice == height(&message, area.width) {
            frame.render_widget(message, rect);
        } else if rows.choice > 0 {
            let prefix = "Your choice: “";
            let cells = area
                .width
                .saturating_sub((prefix.width() + "”.".width()) as u16);
            line(
                frame,
                rect,
                0,
                &format!("{prefix}{}”.", widgets::summary_line(choice, cells)),
                text,
            );
        }
        section(rows.after_choice);
    }
    let before_answer = section(rows.before_answer);
    if answered {
        let rect = section(rows.answer);
        frame.render_widget(
            styled(ANSWER_LABEL, p.style(Role::Success)).bold(),
            row_within(rect, 0),
        );
        let inset = |rect: Rect| Rect {
            x: rect.x + indent,
            width,
            ..rect
        };
        let rect = inset(rect);
        if height(&body, width) > rows.answer && rows.answer > 0 {
            if rows.answer == 1 {
                let first = answer
                    .lines()
                    .find(|line| !line.trim().is_empty())
                    .unwrap_or("");
                line(frame, rect, 0, &format!("{first}…"), text.bold());
            } else {
                frame.render_widget(
                    body,
                    Rect {
                        height: rows.answer - 1,
                        ..rect
                    },
                );
                line(frame, rect, rows.answer - 1, "…", text);
            }
        } else {
            frame.render_widget(body, rect);
        }
        let credit = if content.width < NARROW_CARD_LIMIT
            && rows.warning > 0
            && rows.credit < height(&credit, width)
        {
            Paragraph::new(vec![
                Line::from(vec![
                    styled(BY_PREFIX, muted),
                    styled(
                        widgets::summary_line(&who, width.saturating_sub(BY_PREFIX.width() as u16)),
                        name_style,
                    ),
                ]),
                Line::from(styled(format!("{kind}{when}"), muted)),
            ])
            .wrap(Wrap { trim: true })
        } else {
            credit
        };
        draw_text(frame, inset(section(rows.credit)), credit, muted);
        if let Some(reason) = reason {
            draw_text(frame, inset(section(rows.reason)), reason, text);
        }
    }
    let after_answer = section(rows.before_options);
    if answered && !before_answer.is_empty() && !after_answer.is_empty() {
        let rect = Rect::new(
            area.x - 1,
            before_answer.y,
            area.width + 2,
            after_answer.bottom() - before_answer.y,
        );
        outline(frame, rect, Role::Success, p);
    }
    let capacity = usize::from(rows.options);
    let mut visible_options = 0;
    let mut last_option_offset = 0;
    let mut scroll = app.scroll;
    let size = (content.width, content.height);
    let mut position_chosen = app.position_chosen || (answered && app.option_area != size);
    if capacity > 0 {
        let (start, end) = if answered {
            let last = option_window(options.len() - 1, options.len(), capacity).0;
            last_option_offset = u16::try_from(last).unwrap_or(u16::MAX);
            if position_chosen {
                let chosen = decision["chosen_option"]
                    .as_u64()
                    .unwrap_or(1)
                    .saturating_sub(1) as usize;
                let offset =
                    option_window(chosen.min(options.len() - 1), options.len(), capacity).0;
                scroll = u16::try_from(offset).unwrap_or(u16::MAX);
                position_chosen = false;
            }
            scroll = scroll.min(last_option_offset);
            let start = usize::from(scroll);
            let up = usize::from(start > 0 && capacity > 1);
            let down = usize::from(start < last && capacity > up + 1);
            (start, start + capacity - up - down)
        } else {
            option_window(selected, options.len(), capacity)
        };
        visible_options = end - start;
        let up = start > 0 && capacity > 1;
        let down = end < options.len() && end - start + usize::from(up) < capacity;
        let more = || {
            format!(
                "  ↓ {}",
                crate::presentation::counted((options.len() - end) as u64, "more option")
            )
        };
        if rows.heading > 0 {
            let mut count = if answered {
                String::new()
            } else {
                format!("  {}", options.len())
            };
            if start > 0 && !up {
                count.push_str(&format!("  ↑ {start} more"));
            }
            if end < options.len() && !down {
                count.push_str(&more());
            }
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    styled("Options", text).bold(),
                    styled(
                        widgets::summary_line(
                            &count,
                            area.width.saturating_sub("Options".width() as u16),
                        ),
                        muted,
                    ),
                ])),
                section(rows.heading),
            );
        }
        if up {
            line(frame, section(1), 0, &format!("  ↑ {start} more"), muted);
        }
        for (index, option) in options.iter().enumerate().take(end).skip(start) {
            let (suffix, style) = if reviewing && index == selected {
                ("   ✓ selected", p.style(Role::Accent).bold())
            } else if decision["chosen_option"].as_u64() == Some(index as u64 + 1) {
                ("   Chosen", p.style(Role::Success))
            } else if index == 0 && !answered {
                ("   Recommended", muted)
            } else {
                ("", muted)
            };
            let number = format!("  {:>2}  ", index + 1);
            let rect = section(1);
            let count = if rows.heading == 0 && options.len() > 1 {
                format!(" +{}", options.len() - 1)
            } else {
                String::new()
            };
            let title = widgets::summary_line(
                option.as_str().unwrap_or(""),
                rect.width
                    .saturating_sub((suffix.width() + number.width() + count.width()) as u16),
            );
            let option = Line::from(vec![
                styled(number, muted),
                styled(
                    title,
                    if reviewing && index == selected {
                        style
                    } else {
                        text
                    },
                ),
                styled(suffix, style),
                styled(count, muted),
            ]);
            frame.render_widget(Paragraph::new(option), rect);
            let rect = super::widgets::columns(rect, 1, rect.width - 1);
            p.select(
                frame.buffer_mut(),
                rect,
                writable && !reviewing && index == selected,
            );
            if writable && !reviewing {
                output.targets.push((rect, Hit::Open(index)));
            }
        }

        if down {
            line(frame, section(1), 0, &more(), muted);
        }
    }
    if !background {
        output.outcome.visible_options = visible_options;
        output.outcome.last_option_offset = last_option_offset;
        output.outcome.scroll = Some(scroll);
        output.outcome.position_chosen = position_chosen;
        output.outcome.option_area = Some(size);
    }
    if rows.write > 0 {
        let rect = section(rows.write);
        let key = styled(format!("   {}", DIFFERENT_ANSWER.chord()), text).bold();
        let label = widgets::summary_line(
            &format!("  {}", DIFFERENT_ANSWER.label()),
            rect.width.saturating_sub(key.width() as u16),
        );
        frame.render_widget(
            Paragraph::new(Line::from(vec![key, styled(label, p.style(Role::Accent))])),
            rect,
        );
        if !reviewing {
            output
                .targets
                .push((rect, Hit::Cmd(DIFFERENT_ANSWER.command())));
        }
    }
    if let Some((prompt, lines)) = prompt {
        let panel = Rect {
            width: panel_width,
            ..section(rows.panel)
        };
        let review = app.review();
        let reason = &review.form.fields[0];
        let end = rows
            .panel
            .saturating_sub(if rows.panel >= 3 { 2 } else { 1 });
        let visible = lines.min(end.saturating_sub(u16::from(rows.panel >= 4)));
        let start = end - visible;
        let max_scroll = lines - visible;
        if !background {
            output.outcome.review = Some(crate::tui::app::TextViewport {
                max_scroll,
                height: visible,
            });
        }
        if start > 0 {
            line(
                frame,
                panel,
                start - 1,
                &"─".repeat(usize::from(panel.width)),
                p.style(Role::Faint),
            );
            if max_scroll > 0 {
                line(
                    frame,
                    panel,
                    start - 1,
                    &format!(
                        " {} {} ",
                        HintId::Scroll.chord(),
                        HintId::Scroll.spec().label
                    ),
                    muted,
                );
            }
        }
        frame.render_widget(
            prompt.scroll((review.scroll.min(max_scroll), 0)),
            Rect::new(panel.x, panel.y + start, panel.width, visible),
        );
        if rows.panel >= 3 {
            line(frame, panel, rows.panel - 2, &reason.label, muted);
        }
        if rows.panel > 0 {
            let mut input = row_within(panel, rows.panel - 1);
            if rows.panel == 2 {
                let label = "Reason  ";
                line(frame, input, 0, label, muted);
                input = super::widgets::columns(input, label.width() as u16, input.width);
            }
            render_input(
                frame,
                input,
                if app.top_layer() == Layer::Discard {
                    Line::raw(clean(&reason.input.value))
                } else {
                    editor_window(&reason.input, input.width, p.style(Role::Accent))
                },
                0,
                false,
                p,
            );
            if app.top_layer() != Layer::Discard {
                super::controls::render_focus_bar(frame, input, p);
                output.targets.push((input, Hit::Field(0)));
            }
        }
    }
}

fn option_window(selected: usize, len: usize, capacity: usize) -> (usize, usize) {
    if capacity == 1 {
        return (selected, selected + 1);
    }
    if len <= capacity {
        return (0, len);
    }
    if selected < capacity.saturating_sub(1) {
        return (0, capacity - 1);
    }
    let last_page = len - capacity + 1;
    let start = selected.saturating_sub(capacity / 2).max(1).min(last_page);
    let indicators = usize::from(capacity > 1) + usize::from(start < last_page && capacity > 2);
    let start = start.max(selected.saturating_sub(capacity.saturating_sub(indicators + 1)));
    (start, (start + (capacity - indicators)).min(len))
}
