use crate::tui::bindings::{HintId, INTERRUPT};
mod layout;
use crate::tui::form::FormKind;
use layout::*;
pub(in crate::tui) use layout::{Hit, Hits};
use widgets::{
    BUDGET_METER_CELLS, BudgetRounds, COUNT_SEPARATOR, PROJECT_OWNER, Part, SEPARATOR, TabStyle,
    budget_summary, child_progress, clean, clear, count_mark, cursor_line, editor_window,
    help_label_lines, meter, meter_spans, outline, panel, styled, tab_buttons,
};
mod chrome;
mod controls;
mod decision;
mod footer;
mod form;
mod overview;
mod preview;
mod search;
mod shell;
mod task;
mod task_write;
mod timeline;
mod tree;
mod widgets;
pub(in crate::tui) mod workspace;
use super::app::{
    App, FrameOutcome, Layer, ListAnchor, Mode, View, row_title, task_label, unavailable_title,
};
use super::command::{Command, Navigation};
use super::form::TaskWrite;
use super::theme::{DrawContext, Palette, Role, flow_role, flow_tag_role, status_role};
use controls::render_input;
use jiff::Timestamp;
use ratatui::prelude::Stylize;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};
use std::time::Instant;
use unicode_width::UnicodeWidthStr;

const MIN_TERMINAL_WIDTH: u16 = 28;
const MIN_TERMINAL_HEIGHT: u16 = 9;
const MIN_TERMINAL_WIDTH_FOR_ANSWER_MODAL: u16 = 80;
const MIN_TERMINAL_HEIGHT_FOR_MODAL: u16 = 18;
const MIN_TERMINAL_WIDTH_FOR_MODAL: u16 = 60;
const KEYS_MODAL_COLUMNS: u16 = 160;
const SEARCH_MODAL_COLUMNS: u16 = 86;
const SEARCH_MODAL_MAX_ROWS: u16 = 38;
const COMMANDS_MODAL_COLUMNS: u16 = 84;
const COMMANDS_MODAL_ROWS: u16 = 15;
const FORM_MODAL_COLUMNS: u16 = 82;

#[derive(Clone, Copy)]
struct ModalSize {
    width: u16,
    height: u16,
    title: &'static str,
}

const KEYS_MIN_ROWS: u16 = 4; // Title, group, shortcut and remaining count.
const KEYS_SPACING_ROWS: u16 = 3; // Two above the title and one before the group.

pub(in crate::tui) fn draw(
    frame: &mut Frame,
    app: &App,
    p: &Palette,
    now: Timestamp,
    instant: Instant,
) -> (Hits, Option<FrameOutcome>) {
    let area = frame.area();
    p.fill(frame.buffer_mut(), area);
    let mut output = Output::default();
    if area.width < MIN_TERMINAL_WIDTH || area.height < MIN_TERMINAL_HEIGHT {
        frame.render_widget(
            Paragraph::new(format!("Enlarge the terminal\n{} exits", INTERRUPT.chord())),
            area,
        );
        return (output.targets, None);
    }
    let top_rows = if is_short(area) { 1 } else { 2 };
    let [top, content, footer] = Layout::vertical([
        Constraint::Length(top_rows),
        Constraint::Min(2),
        Constraint::Length(1),
    ])
    .areas(area);
    if !p.terminal_theme() {
        frame
            .buffer_mut()
            .set_style(content, p.style(Role::Surface));
    }

    let layer = app.top_layer();
    let page = DrawContext::new(
        p,
        matches!(
            layer,
            Layer::Browse
                | Layer::Detail
                | Layer::Decision
                | Layer::Task
                | Layer::Search
                | Layer::Review
        ) || (layer == Layer::RemoveLink && !app.has_layer(Layer::Actions) && !fits_modal(content)),
    );
    let (record_bar, mut content) =
        if (app.inspector.is_some() || app.on_decision_card()) && content.height > 2 {
            let [bar, rest] =
                Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(content);
            (Some(bar), rest)
        } else {
            (None, content)
        };
    if p.terminal_theme() {
        frame.render_widget(
            Paragraph::new(styled(
                "─".repeat(content.width.into()),
                p.style(Role::Faint),
            )),
            row_within(content, 0),
        );
    }
    let bar = chrome::band2_layout(app, top.width, now, timeline::view_bar_summary);
    shell::top(frame, app, top, &mut output, p, &bar);
    if let Some(bar) = record_bar {
        frame.render_widget(Block::default().style(p.style(Role::Bar)), bar);
        shell::record_header(frame, app, bar, &mut output, p);
    }
    if !super::bindings::chrome_active(app) {
        output.targets.clear();
    }
    let keys_port = if layer == Layer::Keys {
        app.port.map(|port| format!("ori tui · :{port}"))
    } else {
        None
    };
    let failed_page = matches!(app.prompt, Some(super::app::Prompt::LoadMoreFailed));
    let error = if failed_page || app.connection_notice().is_some() {
        let age = app
            .updated
            .filter(|_| match app.top_layer() {
                Layer::Task => app.inspector.as_ref().expect("task layer").loaded,
                _ => app.view_loaded(),
            })
            .map_or_else(
                || "No data loaded yet.".into(),
                |at| {
                    let last = now
                        .checked_sub(
                            jiff::SignedDuration::try_from(instant.saturating_duration_since(at))
                                .expect("snapshot age"),
                        )
                        .expect("snapshot timestamp");
                    format!("Showing data from {}.", super::time::age(last, now))
                },
            );
        let headline = if failed_page {
            "Load more failed · offline\nOri daemon unreachable."
        } else {
            "Ori daemon is not reachable."
        };
        Some(format!(
            "{headline}\n{age} Start it with ori serve; Ori reconnects on its own."
        ))
    } else if app.register_prompt && app.overview_error.is_none() {
        let path = app.loc.project.as_deref().unwrap_or("");
        let notice = format!(
            "This folder is not registered. Press {} to register it.",
            HintId::RegisterHere.chord()
        );
        Some(if path.is_empty() {
            notice
        } else {
            format!("{notice}\n{path}")
        })
    } else if app.shows_read_errors() {
        app.read_errors(app.overview_error.as_deref())
    } else {
        app.overview_error.clone()
    };
    let mut tree_status = None;
    let fit_footer = |marker: Option<&str>, hint: bool| {
        footer::fit_footer(
            app,
            area,
            p,
            (&bar, instant),
            hint,
            (marker, app.list_page()),
        )
    };
    let banner_footer = app.availability().banner.map(|_| fit_footer(None, false));
    let mut layout = BrowseLayout {
        restarted: app.timeline_restarted && error.is_none(),
        calm: false,
        banner: Banner::None,
    };
    let overlay_area = content;
    let modal = matches!(app.content_layer(), Layer::Search | Layer::Commands)
        || layer == Layer::Keys
        || matches!(&app.mode, Mode::Form(form) if app.content_layer() == Layer::Form && (form.kind != FormKind::Answer || area.width >= MIN_TERMINAL_WIDTH_FOR_ANSWER_MODAL));
    let modal = modal
        && area.height >= MIN_TERMINAL_HEIGHT_FOR_MODAL
        && area.width >= MIN_TERMINAL_WIDTH_FOR_MODAL;
    if modal {
        let mut backdrop = Output::default();
        let background = DrawContext::new(p, false);
        if app.inspector.is_some() {
            task::render(
                frame,
                app,
                (content, below(content, 1)),
                &mut backdrop,
                &background,
                now,
                true,
            );
        } else if app.on_decision_card() {
            decision::render(frame, app, content, &mut backdrop, &background, now, true);
        } else if app.loc.view == View::File {
            task::project_file(frame, &mut backdrop, app, content, &background, now);
        } else {
            let (list, pending) = preview::browse_area(frame, app, content, &mut backdrop, p, now);
            layout.fit(app, list, banner_footer.as_ref());
            browse(frame, app, list, &mut backdrop, &background, now, layout);
            if let Some(pane) = pending {
                preview::below_preview(frame, app, pane, list, &mut backdrop, p, now);
            }
        }
        // Keep the backdrop's scroll clamps and motion, but discard its list placement.
        output.outcome.animated = backdrop.outcome.animated;
        output.outcome.task_scroll = backdrop.outcome.task_scroll;
        output.outcome.record_scroll = backdrop.outcome.record_scroll;
        output.outcome.file_scroll = backdrop.outcome.file_scroll;
        output.outcome.detail_scroll = backdrop.outcome.detail_scroll;
        output.outcome.scroll = backdrop.outcome.scroll;
        let keys_modal = ModalSize {
            width: KEYS_MODAL_COLUMNS,
            height: content.height,
            title: "Keys",
        };
        let size = match app.content_layer() {
            Layer::Search => ModalSize {
                width: SEARCH_MODAL_COLUMNS,
                height: content.height.saturating_sub(2).min(SEARCH_MODAL_MAX_ROWS),
                title: "Search",
            },
            Layer::Commands => ModalSize {
                width: COMMANDS_MODAL_COLUMNS,
                height: COMMANDS_MODAL_ROWS,
                title: "Commands",
            },
            Layer::Form => {
                let Mode::Form(form) = &app.mode else {
                    unreachable!("form modal")
                };
                ModalSize {
                    width: if form.kind == FormKind::Answer || form.is_write(TaskWrite::Status) {
                        decision::PANEL_COLUMNS
                    } else {
                        FORM_MODAL_COLUMNS
                    },
                    height: form::modal_height(form, content.height.saturating_sub(2)),
                    title: "",
                }
            }
            _ => keys_modal,
        };
        let size = if layer == Layer::Keys {
            keys_modal
        } else {
            size
        };
        let right_title = keys_port.as_ref().map(|title| format!(" {title} "));
        content = chrome::modal(
            frame,
            content,
            size.width,
            size.height,
            size.title,
            right_title.as_deref(),
            p,
        );
    }
    let mut below_preview = None;
    if !modal && matches!(app.content_layer(), Layer::Browse) {
        let (list, pending) = preview::browse_area(frame, app, content, &mut output, p, now);
        content = list;
        below_preview = pending.map(|pane| (pane, list));
    }
    let mut shared_error_row = false;
    if app.connection_notice().is_some()
        && matches!(&app.mode, Mode::Form(form) if form.kind == FormKind::Answer && form.refusal.is_some())
        && content.height < form::ANSWER_ROWS + 6
    {
        frame.render_widget(
            Paragraph::new(styled(" Offline · answer not saved", p.style(Role::Failure)).bold()),
            row_within(content, 0),
        );
        content = below(content, 1);
    } else if let Some(error) = error {
        let mut block = below(content, 1);
        block = widgets::columns(block, 1, block.width);
        let lines = clean(&error)
            .lines()
            .enumerate()
            .map(|(i, line)| {
                if i == 0 {
                    Line::from(styled(line.to_owned(), p.style(Role::Failure)).bold())
                } else {
                    Line::from(styled(line.to_owned(), p.style(Role::Muted)))
                }
            })
            .collect::<Vec<_>>();
        let (minimum, starts_at_top) = layout.minimum(app);
        let minimum = minimum.max(1);
        // Share the leading blank line only when the renderer leaves it empty.
        let gap = u16::from(starts_at_top || content.height > minimum + 1);
        shared_error_row = gap == 0;
        let reserve = minimum + gap + u16::from(failed_page && app.trailing_more());
        let available = content.height.saturating_sub(reserve).max(1);
        let mut body = Paragraph::new(lines);
        if available > 1 {
            body = body.wrap(Wrap { trim: true });
        }
        block.height = (body.line_count(block.width) as u16).clamp(1, available);
        frame.render_widget(body, block);
        content = below(content, block.height + gap);
    }

    let decision_card = !modal
        && app.loc.view == View::Decision
        && (matches!(app.content_layer(), Layer::Decision | Layer::Review)
            || matches!(&app.mode,Mode::Form(form) if form.kind==FormKind::Answer));
    if layer == Layer::Keys {
        let scroll = app.keys_scroll();
        let compact = content.height < KEYS_MIN_ROWS + KEYS_SPACING_ROWS;
        let mut entries = if modal {
            Vec::new()
        } else if compact {
            vec![styled("  Keys", p.style(Role::Text)).bold().into()]
        } else {
            vec![
                Line::default(),
                Line::default(),
                styled("  Keys", p.style(Role::Text)).bold().into(),
            ]
        };
        let heading_rows = entries.len();
        const CHORD_INDENT: usize = 4;
        const LABEL_GAP: usize = 2;
        let columns = match content.width {
            140.. => 3,
            100.. => 2,
            _ => 1,
        };
        let width = usize::from(content.width) / columns;
        let help = super::bindings::keys_help();
        let mut groups = Vec::new();
        for (title, shortcuts) in &help {
            let chord_width = shortcuts
                .iter()
                .map(|(chord, _)| chord.width())
                .max()
                .unwrap()
                + LABEL_GAP;
            let label_column = CHORD_INDENT + chord_width;
            groups.push((entries.len(), *title));
            if !compact {
                entries.push(Line::default());
            }
            entries.push(
                styled(format!("  {title}"), p.style(Role::Text))
                    .bold()
                    .into(),
            );
            for &(chord, label) in shortcuts {
                let padding = " ".repeat(chord_width - chord.width());
                let mut first = Some(
                    styled(
                        format!("{}{chord}{padding}", " ".repeat(CHORD_INDENT)),
                        p.style(Role::Text),
                    )
                    .bold(),
                );
                for label in help_label_lines(label, width.saturating_sub(label_column + 1).max(1))
                {
                    let indent = first
                        .take()
                        .unwrap_or_else(|| Span::raw(" ".repeat(label_column)));
                    entries.push(Line::from(vec![
                        indent,
                        styled(label, p.style(Role::Muted)),
                    ]));
                }
            }
        }
        if columns > 1 {
            let mut merged = entries[..heading_rows].to_vec();
            for (column, chunk) in groups.chunks(groups.len().div_ceil(columns)).enumerate() {
                let end = groups
                    .iter()
                    .find(|(index, _)| *index > chunk.last().unwrap().0)
                    .map_or(entries.len(), |g| g.0);
                for (y, line) in entries[chunk[0].0..end].iter().enumerate() {
                    let i = y + heading_rows;
                    if merged.len() <= i {
                        merged.push(Line::default());
                    }
                    let pad = (column * width).saturating_sub(merged[i].width());
                    merged[i].push_span(Span::raw(" ".repeat(pad)));
                    merged[i].spans.extend(line.spans.iter().cloned());
                }
            }
            entries = merged;
        }
        let height = usize::from(content.height);
        let start = scroll.min(entries.len().saturating_sub(height));
        output.outcome.keys = Some(start);
        if start > 0 {
            clear(frame, row_within(content, 0), p);
        }
        if entries.len() > start + height {
            let last_row = start + height - 1;
            let remaining = entries.len() - last_row;
            let (first_row, _) = groups
                .iter()
                .rev()
                .copied()
                .find(|(index, _)| *index <= last_row)
                .unwrap_or(groups[0]);
            if !compact
                && columns == 1
                && start == 0
                && first_row <= last_row
                && last_row - first_row <= 2
            {
                entries.truncate(first_row);
                entries.resize_with(last_row, Line::default);
            } else {
                entries.truncate(last_row);
            }
            entries.push(styled(format!("  ↓ {remaining} more rows"), p.style(Role::Muted)).into());
        }
        frame.render_widget(
            Paragraph::new(entries.into_iter().skip(start).collect::<Vec<_>>()),
            content,
        );
        if !modal
            && start == 0
            && let Some(port) = keys_port
        {
            let width = port.width() as u16;
            widgets::text(
                frame,
                widgets::columns(
                    row_within(content, heading_rows as u16 - 1),
                    content.width.saturating_sub(width + 1),
                    width,
                ),
                &port,
                p.style(Role::Muted),
            );
        }
    } else if decision_card {
        decision::render(frame, app, content, &mut output, &page, now, false);
    } else {
        let task_area = (
            below(content, u16::from(shared_error_row)),
            below(content, 1),
        );
        match app.content_layer() {
            Layer::Task => task::render(frame, app, task_area, &mut output, &page, now, false),
            Layer::Detail if app.loc.view == View::File => {
                task::project_file(frame, &mut output, app, content, &page, now);
            }
            Layer::Browse | Layer::Detail | Layer::Decision => {
                layout.fit(app, content, banner_footer.as_ref());
                tree_status = browse(frame, app, content, &mut output, &page, now, layout);
            }
            Layer::Commands => shell::commands(frame, app, content, &mut output, p),
            Layer::Search => search::render(frame, app, content, &mut output, &page),
            Layer::Form => {
                let Mode::Form(form) = &app.mode else {
                    unreachable!("form layer")
                };
                if !modal && form.is_write(TaskWrite::Status) && app.inspector.is_some() {
                    task::render(frame, app, task_area, &mut output, &page, now, false);
                } else {
                    form::form_view(frame, form, content, &mut output, p, layer == Layer::Form);
                }
            }
            Layer::MoveResult => {
                output.outcome.move_scroll = Some(task_write::move_result(frame, app, content, p))
            }
            _ => unreachable!("content layer"),
        }
    }
    if let Some((pane, list)) = below_preview {
        preview::below_preview(frame, app, pane, list, &mut output, p, now);
    }
    if matches!(layer, Layer::Actions | Layer::RemoveLink | Layer::Projects) {
        output.targets.clear();
    }
    if matches!(layer, Layer::Actions | Layer::RemoveLink) && app.has_layer(Layer::Actions) {
        shell::actions(frame, app, content, &mut output, p);
    } else if layer == Layer::Unavailable {
        overview::unavailable_layer(
            frame,
            &mut output,
            app,
            Rect::new(area.x, area.y, area.width, area.height - 1),
            &DrawContext::new(p, true),
        );
        output.targets.clear();
    } else if layer == Layer::Projects {
        p.scrim(
            frame.buffer_mut(),
            Rect::new(area.x, area.y, area.width, area.height - 1),
        );
        shell::popup(frame, app, overlay_area, &mut output, p);
    }
    if layer == Layer::RemoveLink {
        task_write::remove_confirmation(frame, app, content, &mut output, p);
    }
    if matches!(layer, Layer::Discard | Layer::RemoveLink) {
        output.targets.clear();
    }
    if !decision_card
        && layer == Layer::Discard
        && (modal
            || !matches!(&app.mode, Mode::Form(form) if form.is_write(TaskWrite::Status) && app.inspector.is_some()))
    {
        let row =
            if modal && matches!(&app.mode, Mode::Form(form) if form.is_write(TaskWrite::Status)) {
                0
            } else {
                content.height - 1
            };
        clear(frame, row_within(content, row), p);
        frame.render_widget(
            Paragraph::new(styled(" Discard changes?", p.style(Role::Attention)).bold()),
            row_within(content, row),
        );
    } else if !decision_card
        && let Some(deferred) = &app.deferred
        && matches!(layer, Layer::Form | Layer::Review)
        && !matches!(&app.mode,Mode::Form(form) if form.conflict().is_some())
    {
        let line = row_within(content, content.height - 1);
        clear(frame, line, p);
        frame.render_widget(
            Paragraph::new(styled(
                format!(" {deferred}  {}", crate::tui::bindings::RELOAD.caption()),
                p.style(Role::Attention),
            )),
            line,
        );
    }
    tree_status = output
        .outcome
        .list_marker(app, output.placement.first)
        .or(tree_status);
    let fitted = if layer == Layer::Browse && matches!(layout.banner, Banner::Compact) {
        footer::compact_unreadable(p)
    } else {
        banner_footer
            .filter(|_| tree_status.is_none())
            .unwrap_or_else(|| {
                fit_footer(tree_status.as_deref(), output.outcome.decision_context_hint)
            })
    };
    footer::draw(frame, fitted, footer, &mut output, p);
    (output.targets, Some(output.outcome))
}

#[derive(Clone, Copy)]
enum Banner {
    None,
    Inline { area: Rect, retry: bool },
    Compact,
}

#[derive(Clone, Copy)]
struct BrowseLayout {
    restarted: bool,
    calm: bool,
    banner: Banner,
}

impl BrowseLayout {
    /// Required rows and whether the renderer uses the first row.
    fn minimum(&self, app: &App) -> (u16, bool) {
        if app.top_layer() == Layer::Keys {
            return (KEYS_MIN_ROWS, true);
        }
        let (rows, starts_at_top) = match app.content_layer() {
            Layer::Browse => (self.list_minimum(app), false),
            Layer::Search => (search::MIN_ROWS, true),
            Layer::Detail => match app.loc.view {
                View::History => (HISTORY_HEADER_ROWS + 1, false),
                View::HistoryEvent => (EVENT_MIN_ROWS, true),
                View::File => (task::FILE_MIN_ROWS, false),
                _ => unreachable!("detail view"),
            },
            Layer::Task => (task::MIN_ROWS, false),
            Layer::Decision | Layer::Review => (decision::MIN_ROWS, true),
            Layer::Commands => (shell::COMMAND_MIN_ROWS, true),
            Layer::Form => (form::MIN_ROWS, true),
            Layer::MoveResult => (task_write::MOVE_MIN_ROWS, false),
            _ => unreachable!("content layer"),
        };
        if app.has_layer(Layer::Actions) {
            (rows.max(shell::ACTION_MIN_ROWS), true)
        } else {
            (rows, starts_at_top)
        }
    }

    fn list_minimum(&self, app: &App) -> u16 {
        if app.rows.is_empty() && !app.has_load_more_row() {
            return 0;
        }
        let project_head = u16::from(app.project_tab().is_some());
        project_head
            + u16::from(app.unavailable_line_applies())
            + match app.loc.view {
                View::Workspace | View::Inbox(_) => overview::minimum_rows(app),
                View::Tree(_) => tree::MIN_ROWS,
                View::AllTasks(_) => 1 + tree::GROUP_MIN_ROWS,
                View::ProjectFiles => task::FILE_ROW_HEIGHT,
                View::Timeline => timeline::minimum_rows(app, self.restarted),
                View::Projects(_) | View::AllFlows(_) => workspace::LIST_MIN_ROWS,
                _ => 0,
            }
    }

    fn fit(&mut self, app: &App, main: Rect, footer: Option<&footer::Footer>) {
        let (minimum, _) = self.minimum(app);
        self.calm = main.height > minimum
            && app.loc.view == View::Workspace
            && app.browse_error().is_none()
            && app.view_loaded()
            && app
                .rows
                .first()
                .is_some_and(|row| row["queue"] == "in_progress")
            && !app.availability().any;
        let Some(footer) = footer else {
            return;
        };
        let optional = if app.loc.view == View::Timeline {
            2 * u16::from(app.selected_timeline_details()) + u16::from(app.trailing_more())
        } else {
            0
        };
        let mut area = widgets::columns(below(main, 1), 2, main.width);
        let room = area.height.saturating_sub(minimum);
        let needed = !footer.shows_unavailable || !footer.shows_retry;
        if room == 0 && needed {
            self.banner = Banner::Compact;
            return;
        }
        area.height = room.saturating_sub(optional).max(u16::from(needed));
        if area.height > 0 {
            self.banner = Banner::Inline {
                area,
                retry: !footer.shows_retry,
            };
        }
    }
}

fn draw_banner(
    frame: &mut Frame,
    app: &App,
    mut area: Rect,
    project: &serde_json::Value,
    retry: bool,
    output: &mut Output,
    p: &DrawContext<'_>,
) -> u16 {
    let path = project["project"].as_str().expect("project path");
    let key = app.distinct_key(path);
    let name = app.label(path);
    let name = if key.is_empty() {
        name.to_owned()
    } else {
        format!("{key}  {name}")
    };
    let error = &project["error"];
    let cause = widgets::error_headline(error);
    let fix = error["fix"].as_str().expect("project read error fix");
    let title = clean(&format!("! {name} could not be read: {cause}."));
    let style = p.style(Role::Failure).bold();
    let headline = Paragraph::new(title.as_str())
        .style(style)
        .wrap(Wrap { trim: true });
    let lines = headline.line_count(area.width);
    let room = usize::from(area.height);
    let suffix = if retry {
        SEPARATOR.width() as u16 + footer::retry_width()
    } else {
        0
    };
    let title_room = area.width.saturating_sub(suffix);
    let separate = retry && (lines > 1 || title.width() > usize::from(title_room));
    let truncated = lines + usize::from(separate) > room;
    let row = row_within(area, 0);
    let used = if truncated {
        widgets::text(frame, widgets::columns(row, 0, title_room), &title, style);
        1
    } else {
        area.height = lines as u16;
        frame.render_widget(headline, area);
        let fix = Paragraph::new(clean(fix))
            .style(p.style(Role::Text))
            .wrap(Wrap { trim: true });
        area.y += area.height;
        area.height = fix
            .line_count(area.width)
            .min(room - lines - usize::from(separate)) as u16;
        frame.render_widget(fix, area);
        lines as u16 + area.height + u16::from(separate)
    };
    if retry {
        let hint = if separate && !truncated {
            Rect::new(area.x, area.bottom(), area.width, 1)
        } else {
            let x = if truncated {
                title_room
            } else {
                title.width() as u16
            };
            widgets::text(
                frame,
                widgets::columns(row, x, area.width),
                SEPARATOR,
                p.style(Role::Faint),
            );
            widgets::columns(row, x + SEPARATOR.width() as u16, area.width)
        };
        footer::content_hints(
            frame,
            app,
            hint,
            crate::tui::bindings::Place::Retry,
            output,
            p,
        );
    }
    used
}

const HISTORY_HEADER_ROWS: u16 = 4;
const EVENT_MIN_ROWS: u16 = 2; // Panel border and first detail line.

fn browse(
    frame: &mut Frame,
    app: &App,
    main: Rect,
    output: &mut Output,
    p: &DrawContext<'_>,
    now: Timestamp,
    layout: BrowseLayout,
) -> Option<String> {
    let selection_hidden;
    let (main, p) = if app.unavailable_line_applies() && app.project_tab().is_none() {
        let selected = app.unavailable_line_selected();
        overview::unavailable_line(frame, app, row_within(main, 1), selected, output, p);
        selection_hidden = p.hide_selection(selected);
        (below(main, 1), &selection_hidden)
    } else if let Banner::Inline { area, retry } = layout.banner
        && let Some(project) = app.availability().banner
    {
        let used = draw_banner(frame, app, area, project, retry, output, p);
        (below(main, 1 + used), p)
    } else {
        (main, p)
    };
    if app.overview.is_none() || !app.view_loaded() && app.rows.is_empty() {
        let (heading, role) = if app.view_loading() {
            let label = match app.loc.view {
                View::Tree(_) | View::AllTasks(_) => "  Loading tasks…",
                _ => "  Loading…",
            };
            (label.to_owned(), Role::Accent)
        } else {
            (format!("  {}", app.loc.view.title()), Role::Text)
        };
        widgets::text(frame, row_within(main, 1), &heading, p.style(role).bold());
        return None;
    }
    if app.projects.is_empty()
        && matches!(
            app.loc.view,
            View::Workspace | View::AllTasks(_) | View::AllFlows(_) | View::Projects(_)
        )
    {
        if app.loc.view == View::Workspace {
            overview::render(frame, app, main, output, p, now, layout.calm);
        } else {
            for (y, copy) in [
                (1, "  No projects yet"),
                (3, "  Register a directory to start tracking its work."),
                (4, &format!("  {}", overview::register_help())),
            ] {
                widgets::text(
                    frame,
                    row_within(main, y),
                    copy,
                    p.style(if y == 1 { Role::Text } else { Role::Muted }),
                );
            }
        }
        return None;
    }
    let overview_view = matches!(app.loc.view, View::Workspace | View::Inbox(_));
    let project_tab = app.project_tab();
    if overview_view && project_tab.is_none() {
        overview::render(frame, app, main, output, p, now, layout.calm);
        return None;
    }
    let main = if project_tab.is_some() {
        workspace::project_head(frame, app, main, p, now)
    } else {
        main
    };
    if main.is_empty() {
        return None;
    }
    if app.rows.is_empty() && !app.has_load_more_row() {
        let empty = match app.loc.view {
            View::ProjectFiles => Some((0, "No files yet.")),
            View::AllFlows(_) => Some((1, " No flows in this state.")),
            View::Tree(filter) | View::AllTasks(filter) => {
                if app.browse_error().is_some() || app.register_prompt {
                    return None;
                }
                let label = if app.filters_active() {
                    " No tasks match this filter."
                } else if filter == crate::tui::app::TaskFilter::Archived {
                    " No archived tasks."
                } else {
                    " No open tasks."
                };
                Some((u16::from(matches!(app.loc.view, View::AllTasks(_))), label))
            }
            _ => None,
        };
        if let Some((offset, label)) = empty {
            widgets::text(frame, row_within(main, offset), label, p.style(Role::Muted));
            return None;
        }
    }
    match app.loc.view {
        View::Tree(_) => return tree::rows(frame, app, main, output, p, now),
        View::AllTasks(_) => {
            return tree::rows(frame, app, below(main, 1), output, p, now);
        }
        View::AllFlows(_) => {
            workspace::flows(frame, app, main, output, p, now);
            return None;
        }
        View::Projects(_) if app.loc.project.is_none() => {
            workspace::projects(frame, app, main, output, p, now);
            return None;
        }
        View::ProjectFiles => {
            task::project_files(frame, app, main, output, p, now);
            return None;
        }
        _ => {}
    }
    if overview_view {
        overview::render(frame, app, main, output, p, now, layout.calm);
        return None;
    }
    let label = app.loc.view.title();
    let list = if project_tab.is_some() || app.loc.view == View::Timeline {
        main
    } else if app.loc.view == View::History {
        let panel = widgets::columns(main, 2, main.width.saturating_sub(4));
        widgets::text(
            frame,
            row_within(panel, 1),
            &widgets::summary_line(
                &format!(
                    "History · {}  ·  {}",
                    task_label(&app.loc.owner),
                    app.time.label(now, panel.width)
                ),
                panel.width,
            ),
            p.style(Role::Text).bold(),
        );
        widgets::text(
            frame,
            row_within(panel, 2),
            &widgets::summary_line(app.loc.owner["title"].as_str().unwrap_or(""), panel.width),
            p.style(Role::Muted),
        );
        below(panel, HISTORY_HEADER_ROWS)
    } else {
        let b = panel(label, p).border_style(p.style(Role::Accent));
        let list = b.inner(main);
        frame.render_widget(b, main);
        list
    };
    if app.loc.view == View::Timeline {
        timeline::render(frame, app, list, output, p, now, layout.restarted);
        return None;
    }
    if !app.rows.is_empty() && app.loc.view == View::History {
        let history = task::History::measure(&app.rows, &app.loc.owner, now);
        let indent = SELECTION_BAR_WIDTH + widgets::record_indent(list.width);
        let extras = widgets::columns(list, indent, list.width);
        let extra_text = |index: usize| {
            let row = &app.rows[index];
            let event = row.get("event").unwrap_or(row);
            if app.loc.owner["show_details"] == true && index == app.loc.index {
                return Some(format!(
                    "Technical details\n{}",
                    timeline::event_metadata(app, event)
                ));
            }
            (event["type"] == "task_reopen")
                .then(|| event["reason"].as_str())
                .flatten()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        };
        let paragraphs: Vec<_> = (0..app.rows.len())
            .map(|index| {
                let paragraph = timeline::details(extra_text(index)?, extras.width);
                let height = paragraph
                    .line_count(extras.width)
                    .min(usize::from(list.height)) as u16;
                Some((paragraph, height))
            })
            .collect();
        let height = |i: usize| {
            1 + paragraphs
                .get(i)
                .and_then(Option::as_ref)
                .map_or(0, |(_, h)| *h)
        };
        for (index, y) in widgets::paged_window(frame, app, list, height, p) {
            let r = row_within(list, y);
            let Some(data) = app.rows.get(index) else {
                widgets::load_more_row(frame, app, r, 1, output, p);
                continue;
            };
            let body = widgets::columns(r, 1, r.width);
            frame.render_widget(
                history.paragraph(data, &app.loc.owner, now, body.width, p),
                body,
            );
            let mut record = r;
            if let Some((paragraph, height)) = &paragraphs[index]
                && y + 1 < list.height
            {
                let mut extra = below(extras, y + 1);
                extra.height = extra.height.min(*height);
                frame.render_widget(paragraph, extra);
                record.height += extra.height;
            }
            p.select(frame.buffer_mut(), record, index == app.loc.index);
            output.placement.row(index, record);
            output.targets.push((record, Hit::Open(index)));
        }
        return None;
    } else {
        let text = if app.loc.view == View::HistoryEvent {
            clean(&task::history_details(&app.loc.owner, &app.time, now))
        } else if app.busy() {
            "  Loading…".into()
        } else if !app.connected() {
            "".into()
        } else if app.browse_error().is_some() {
            if super::bindings::can_retry(app) {
                format!("  Press {} to retry.", HintId::Retry.chord())
            } else {
                String::new()
            }
        } else if !app.next.is_null() {
            format!(
                "  No matches on this page. Press {} to continue.",
                HintId::More.chord()
            )
        } else {
            let message = match &app.loc.view {
                View::History => "No history for this task yet.".into(),
                view => format!("{} has no results.", view.title()),
            };
            format!("{message} Press {} to return.", HintId::BackEsc.chord())
        };
        let paragraph = Paragraph::new(text).wrap(Wrap { trim: false });
        let max_scroll = paragraph
            .line_count(list.width)
            .saturating_sub(usize::from(list.height));
        let scroll = app
            .scroll
            .min(u16::try_from(max_scroll).unwrap_or(u16::MAX));
        output.outcome.scroll = Some(scroll);
        frame.render_widget(paragraph.scroll((scroll, 0)), list);
    }
    None
}

#[cfg(test)]
pub(in crate::tui) use footer::test_fit;
#[cfg(test)]
pub(in crate::tui) fn test_footer(frame: &mut Frame, app: &App, marker: &str) {
    let area = Rect::new(0, 39, frame.area().width, 1);
    let p = &crate::tui::theme::Theme::Terminal.palette();
    let fitted = footer::fit_footer(
        app,
        frame.area(),
        p,
        (
            &chrome::band2_layout(
                app,
                frame.area().width,
                Timestamp::UNIX_EPOCH,
                timeline::view_bar_summary,
            ),
            Instant::now(),
        ),
        app.decision_context_hint,
        (Some(marker), None),
    );
    footer::draw(frame, fitted, area, &mut Output::default(), p);
}
