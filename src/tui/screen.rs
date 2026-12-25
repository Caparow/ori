use crate::tui::form::FormKind;
mod decision;
mod form;
mod overview;
mod search;
mod shell;
mod task;
mod task_write;
mod timeline;
mod tree;
pub(in crate::tui) mod workspace;
use super::app::{App, Layer, Mode, View, row_title, task_label, unavailable_title};
use super::form::TaskWrite;
use super::theme::{DrawContext, Palette, Role, flow_role, flow_tag_role, status_role};
use super::{Command, Navigation};
use form::render_input;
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

#[derive(Clone)]
pub(super) enum Hit {
    Scope(usize),
    Projects,
    CycleSegment,
    Label,
    Preview(usize),
    Cmd(Command),
    Binding(super::bindings::Binding),
    Command(usize),
    Menu(usize),
    TreeToggle(usize),
    FlowSegment(usize),
    Inspector(crate::tui::app::InspectorAction),
    InspectorIndex(usize),
    Open(usize),
    SearchResult(usize),
    SearchFocus(super::app::search::Focus),
    Project(String),
    Field(usize),
    MoveParent(String),
    LinkChoice(usize),
    ToggleMore,
}
pub(super) type Hits = Vec<(Rect, Hit)>;

const SELECTION_BAR_WIDTH: u16 = 1;
const MIN_TERMINAL_WIDTH: u16 = 28;
const MIN_TERMINAL_HEIGHT: u16 = 9;
const MIN_TASK_TITLE_CELLS: usize = 8;
/// Below this height the scope bar collapses.
const SHORT_TERMINAL_HEIGHT: u16 = 16;
/// Below this width the footer uses the short clear hint.
const NARROW_WIDTH: u16 = 90;
const PROJECT_OWNER: &str = "Project";
const SEPARATOR: &str = " · ";
const MIN_TERMINAL_WIDTH_FOR_ANSWER_MODAL: u16 = 80;
const MIN_TERMINAL_HEIGHT_FOR_MODAL: u16 = 18;
const MIN_TERMINAL_WIDTH_FOR_MODAL: u16 = 60;
/// From this width (book T20) rows keep their right-hand fields on the title line.
const WIDE_ROW_WIDTH: u16 = 100;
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
const MIN_MODAL_WIDTH: u16 = 60;
const MIN_MODAL_HEIGHT: u16 = 14;

fn is_short(area: Rect) -> bool {
    area.height < SHORT_TERMINAL_HEIGHT
}
fn fits_modal(area: Rect) -> bool {
    area.width >= MIN_MODAL_WIDTH && area.height >= MIN_MODAL_HEIGHT
}

fn row_within(area: Rect, y: u16) -> Rect {
    Rect::new(
        area.x,
        area.y.saturating_add(y.min(area.height)),
        area.width,
        u16::from(y < area.height),
    )
}
fn styled(s: impl Into<String>, style: Style) -> Span<'static> {
    Span::styled(s.into(), style)
}
fn clean(s: &str) -> String {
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
fn panel<'a>(title: &'a str, p: &Palette) -> Block<'a> {
    Block::default()
        .title(format!(" {title} "))
        .title_style(p.style(Role::Accent).bold())
        .borders(Borders::TOP)
        .border_style(p.style(Role::Faint))
}
fn outline(frame: &mut Frame, rect: Rect, role: Role, p: &Palette) {
    frame.buffer_mut().set_style(rect, p.box_fill());
    frame.render_widget(
        Block::default()
            .borders(Borders::ALL)
            .border_style(p.style(role)),
        rect,
    );
}
fn clear(frame: &mut Frame, area: Rect, p: &Palette) {
    frame.render_widget(ratatui::widgets::Clear, area);
    p.fill(frame.buffer_mut(), area);
}
fn range(index: usize, len: usize, height: u16) -> std::ops::Range<usize> {
    let height = usize::from(height);
    let start = index
        .saturating_sub(height.saturating_sub(1))
        .min(len.saturating_sub(height));
    start..(start + height).min(len)
}
fn cursor_line(left: String, right: String, style: Style) -> Line<'static> {
    Line::from(vec![Span::raw(left), styled("▏", style), Span::raw(right)])
}

fn budget_summary(budget: &serde_json::Value) -> String {
    let used = budget["used"].as_u64().expect("budget usage");
    let open = budget["open"].as_u64().expect("open passes");
    let finished = used.saturating_sub(open);
    let cap = budget["cap"].as_u64();
    let limit = cap.map(|cap| format!(" of {cap}")).unwrap_or_default();
    let mut summary = format!("{finished}{limit} rounds used");
    if open > 0 {
        summary.push_str(&format!(", {open} in progress"));
    }
    summary
}

/// `[done/total]` split in three so the finished count can be styled apart.
struct ChildProgress {
    pieces: [String; 3],
    complete: bool,
    untouched: bool,
}

impl ChildProgress {
    fn of(row: &serde_json::Value) -> Option<Self> {
        let (done, total) = (row["child_done"].as_u64()?, row["child_total"].as_u64()?);
        (total > 0).then(|| Self {
            pieces: ["[".to_string(), done.to_string(), format!("/{total}]")],
            complete: done == total,
            untouched: done == 0,
        })
    }
}

fn child_progress(row: &serde_json::Value) -> String {
    ChildProgress::of(row)
        .map(|progress| progress.pieces.concat())
        .unwrap_or_default()
}

fn meter(value: &serde_json::Value, width: usize) -> [String; 3] {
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
fn meter_spans(value: &serde_json::Value, width: usize, p: &Palette) -> Vec<Span<'static>> {
    let [done, open, rest] = meter(value, width);
    vec![
        styled("[", p.style(Role::Muted)),
        styled(done, p.style(Role::Success)),
        styled(open, p.style(Role::Progress)),
        styled(rest, p.style(Role::Guide)),
        styled("]", p.style(Role::Muted)),
    ]
}

fn browse_indent(area: Rect) -> u16 {
    if area.x == 0 { 1 } else { 2 }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TabStyle {
    ViewNav,
    Segment,
    Inspector,
}

fn tab_buttons(
    style: TabStyle,
    gap: u16,
    frame: &mut Frame,
    area: Rect,
    tabs: &[(&str, Hit, bool)],
    hits: &mut Hits,
    p: &Palette,
) {
    let row = row_within(area, 0);
    let mut x = row.x;
    for (label, hit, selected) in tabs {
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
        let badge = !*selected
            && style == TabStyle::ViewNav
            && matches!(hit, Hit::Cmd(Command::Navigate(Navigation::NeedsYou)));
        let line = if badge
            && let Some((name, count)) = label.rsplit_once(' ')
            && count.bytes().all(|c| c.is_ascii_digit())
        {
            Line::from(vec![
                styled(name, ink),
                styled(
                    format!(" {count}"),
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
            hits.push((Rect::new(left, cell.y, right - left, 1), hit.clone()));
        }
        x += width + gap;
    }
}
fn help_label_lines(label: &str, width: usize) -> Vec<String> {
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

pub(super) fn draw(
    frame: &mut Frame,
    app: &mut App,
    p: &Palette,
    now: Timestamp,
    instant: Instant,
) -> Hits {
    let area = frame.area();
    app.decision_context_hint = false;
    p.fill(frame.buffer_mut(), area);
    let mut hits = Vec::new();
    if area.width < MIN_TERMINAL_WIDTH || area.height < MIN_TERMINAL_HEIGHT {
        frame.render_widget(Paragraph::new("Enlarge the terminal\nCtrl-C exits"), area);
        return hits;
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
    app.resize_overview(decision::overview_limit(content.height));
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
    shell::top(frame, app, top, &mut hits, p, now);
    if let Some(bar) = record_bar {
        frame.render_widget(Block::default().style(p.style(Role::Bar)), bar);
        shell::record_header(frame, app, bar, &mut hits, p);
    }
    let keys_port = if layer == Layer::Keys {
        app.port.map(|port| format!("ori tui · :{port}"))
    } else {
        None
    };
    let error = if app.connection_notice().is_some() {
        let age = app.updated.map_or_else(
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
        Some(format!(
            "Ori daemon is not reachable.\n{age} Start it with ori serve; Ori reconnects on its own."
        ))
    } else if let Some(error) = &app.overview_error {
        Some(error.clone())
    } else if app.unregistered {
        let path = app.loc.project.as_deref().unwrap_or("");
        Some(if path.is_empty() {
            "This folder is not registered. Press R to register it.".into()
        } else {
            format!("This folder is not registered. Press R to register it.\n{path}")
        })
    } else if app.error
        && app.content_layer() != Layer::Search
        && !matches!(app.mode, Mode::Form(_))
    {
        Some(app.status.clone())
    } else {
        None
    };
    let mut tree_status = None;
    let overlay_area = content;
    let modal = matches!(app.content_layer(), Layer::Search | Layer::Commands)
        || layer == Layer::Keys
        || matches!(&app.mode, Mode::Form(form) if app.content_layer() == Layer::Form && (form.kind != FormKind::Answer || area.width >= MIN_TERMINAL_WIDTH_FOR_ANSWER_MODAL));
    let modal = modal
        && area.height >= MIN_TERMINAL_HEIGHT_FOR_MODAL
        && area.width >= MIN_TERMINAL_WIDTH_FOR_MODAL;
    if modal {
        let mut background_hits = Vec::new();
        let background = DrawContext::new(p, false);
        if app.inspector.is_some() {
            task::render(
                frame,
                app,
                content,
                &mut background_hits,
                &background,
                now,
                true,
            );
        } else if app.on_decision_card() {
            decision::render(
                frame,
                app,
                content,
                &mut background_hits,
                &background,
                now,
                true,
            );
        } else {
            let (list, pending) =
                shell::browse_area(frame, app, content, &mut background_hits, p, now);
            browse(frame, app, list, &mut background_hits, &background, now);
            if let Some(pane) = pending {
                shell::below_preview(frame, app, pane, list, &mut background_hits, p, now);
            }
        }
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
        content = shell::modal(
            frame,
            content,
            size.width,
            size.height,
            size.title,
            right_title.as_deref(),
            p,
        );
        hits.clear();
    }
    let mut below_preview = None;
    if !modal && matches!(app.content_layer(), Layer::Browse) {
        let (list, pending) = shell::browse_area(frame, app, content, &mut hits, p, now);
        content = list;
        below_preview = pending.map(|pane| (pane, list));
    }
    if app.connection_notice().is_some()
        && matches!(&app.mode, Mode::Form(form) if form.kind == FormKind::Answer && form.refusal.is_some())
        && content.height < form::ANSWER_ROWS + 6
    {
        frame.render_widget(
            Paragraph::new(styled(" Offline · answer not saved", p.style(Role::Failure)).bold()),
            row_within(content, 0),
        );
        content = workspace::below(content, 1);
    } else if let Some(error) = error {
        let mut block = workspace::below(content, 1);
        block = workspace::columns(block, 1, block.width);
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
        let body = Paragraph::new(lines).wrap(Wrap { trim: true });
        let reserve = if app.content_layer() == Layer::Search {
            5
        } else {
            2
        };
        block.height =
            (body.line_count(block.width) as u16).min(content.height.saturating_sub(reserve));
        frame.render_widget(body, block);
        content = workspace::below(content, block.height + 1);
    }

    let decision_card = !modal
        && app.loc.view == View::Decision
        && (matches!(app.content_layer(), Layer::Decision | Layer::Review)
            || matches!(&app.mode,Mode::Form(form) if form.kind==FormKind::Answer));
    if layer == Layer::Keys {
        let scroll = app.keys_scroll();
        let mut entries = if modal {
            Vec::new()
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
        let chord_width = super::bindings::KEYS_HELP
            .iter()
            .flat_map(|(_, keys)| keys.iter())
            .map(|(chord, _)| chord.width())
            .max()
            .unwrap()
            + LABEL_GAP;
        let mut groups = Vec::new();
        for (title, shortcuts) in super::bindings::KEYS_HELP {
            let label_column = CHORD_INDENT + chord_width;
            groups.push((entries.len(), *title));
            entries.push(Line::default());
            entries.push(
                styled(format!("  {title}"), p.style(Role::Text))
                    .bold()
                    .into(),
            );
            for &(chord, label) in *shortcuts {
                let padding = " ".repeat(chord_width - chord.width());
                let mut first = Some(
                    styled(
                        format!("{}{chord}{padding}", " ".repeat(CHORD_INDENT)),
                        p.style(Role::Text),
                    )
                    .bold(),
                );
                for label in help_label_lines(label, width - label_column - 1) {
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
        app.set_keys(Some(start));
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
            if columns == 1 && start == 0 && first_row <= last_row && last_row - first_row <= 2 {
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
            workspace::text(
                frame,
                workspace::columns(
                    row_within(content, 2),
                    content.width.saturating_sub(width + 1),
                    width,
                ),
                &port,
                p.style(Role::Muted),
            );
        }
    } else if decision_card {
        decision::render(frame, app, content, &mut hits, &page, now, false);
    } else {
        match app.content_layer() {
            Layer::Task => task::render(frame, app, content, &mut hits, &page, now, false),
            Layer::Detail if app.loc.view == View::File => {
                task::project_file(frame, app, content, &page, now);
            }
            Layer::Browse | Layer::Detail | Layer::Decision => {
                tree_status = browse(frame, app, content, &mut hits, &page, now);
            }
            Layer::Commands => shell::commands(frame, app, content, &mut hits, p),
            Layer::Search => search::render(frame, app, content, &mut hits, &page),
            Layer::Form => {
                let Mode::Form(form) = &app.mode else {
                    unreachable!("form layer")
                };
                if !modal && form.is_write(TaskWrite::Status) && app.inspector.is_some() {
                    task::render(frame, app, content, &mut hits, &page, now, false);
                } else {
                    form::form_view(frame, form, content, &mut hits, p, layer == Layer::Form);
                }
            }
            Layer::MoveResult => task_write::move_result(frame, app, content, p),
            _ => unreachable!("content layer"),
        }
    }
    if let Some((pane, list)) = below_preview {
        shell::below_preview(frame, app, pane, list, &mut hits, p, now);
    }
    if matches!(layer, Layer::Actions | Layer::RemoveLink) && app.has_layer(Layer::Actions) {
        shell::actions(frame, app, content, &mut hits, p);
    } else if layer == Layer::Unavailable {
        overview::unavailable_layer(
            frame,
            app,
            Rect::new(area.x, area.y, area.width, area.height - 1),
            &DrawContext::new(p, true),
        );
        hits.clear();
    } else if layer == Layer::Projects {
        p.scrim(
            frame.buffer_mut(),
            Rect::new(area.x, area.y, area.width, area.height - 1),
        );
        shell::popup(frame, app, overlay_area, &mut hits, p);
    }
    if layer == Layer::RemoveLink {
        task_write::remove_confirmation(frame, app, content, &mut hits, p);
    }
    if layer == Layer::Discard {
        hits.clear();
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
                format!(" {deferred}  ctrl-r reload"),
                p.style(Role::Attention),
            )),
            line,
        );
    }
    if layer == Layer::Browse
        && let Some(first) = hits.iter().find_map(|(_, hit)| match hit {
            Hit::Open(index) => Some(*index),
            _ => None,
        })
    {
        if matches!(app.loc.view, View::Tree(_)) {
            app.scroll = u16::try_from(first).unwrap_or(u16::MAX);
        }
        tree_status = app.viewport.marker(first).or(tree_status);
    } else if layer == Layer::Task
        && let Some(task) = app.inspector.as_mut()
        && let Some(first) = hits.iter().find_map(|(_, hit)| match hit {
            Hit::InspectorIndex(index) => Some(*index),
            _ => None,
        })
    {
        tree_status = task.list_marker(first);
    }
    shell::footer(
        frame,
        app,
        footer,
        &mut hits,
        p,
        (now, instant),
        tree_status.as_deref(),
    );
    hits
}

fn browse(
    frame: &mut Frame,
    app: &mut App,
    main: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    now: Timestamp,
) -> Option<String> {
    if app.overview.is_none() {
        let loading = app.connection_notice().is_none() && app.overview_error.is_none();
        let (heading, role) = if loading {
            ("  Loading…".to_owned(), Role::Accent)
        } else {
            (format!("  {}", app.loc.view.title()), Role::Text)
        };
        workspace::text(frame, row_within(main, 1), &heading, p.style(role).bold());
        return None;
    }
    if app.projects.is_empty()
        && matches!(
            app.loc.view,
            View::Workspace | View::AllTasks(_) | View::AllFlows(_) | View::Projects(_)
        )
    {
        if app.loc.view == View::Workspace {
            overview::render(frame, app, main, hits, p, now);
        } else {
            for (y, copy) in [
                (1, "  No projects yet"),
                (3, "  Register a directory to start tracking its work."),
                (
                    4,
                    "  R registers this directory, or run ori project add in it.",
                ),
            ] {
                workspace::text(
                    frame,
                    row_within(main, y),
                    copy,
                    p.style(if y == 1 { Role::Text } else { Role::Muted }),
                );
            }
        }
        return None;
    }
    let selection_hidden;
    let (main, p) = if app.unavailable_line_applies() && app.project_tab().is_none() {
        let selected = app.unavailable_line_selected();
        overview::unavailable_line(frame, app, row_within(main, 1), selected, hits, p);
        selection_hidden = DrawContext::new(p, !selected);
        (workspace::below(main, 1), &selection_hidden)
    } else {
        (main, p)
    };
    let overview_view = matches!(app.loc.view, View::Workspace | View::Inbox(_));
    let project_tab = app.project_tab();
    if overview_view && project_tab.is_none() {
        overview::render(frame, app, main, hits, p, now);
        return None;
    }
    let main = if project_tab.is_some() {
        workspace::project_head(frame, app, main, hits, p, now)
    } else {
        main
    };
    if main.is_empty() {
        return None;
    }
    match app.loc.view {
        View::Tree(_) => return tree::rows(frame, app, main, hits, p, now),
        View::AllTasks(_) => {
            return tree::rows(frame, app, workspace::below(main, 1), hits, p, now);
        }
        View::AllFlows(_) => {
            workspace::flows(frame, app, main, hits, p, now);
            return None;
        }
        View::Projects(_) if app.loc.project.is_none() => {
            workspace::projects(frame, app, main, hits, p, now);
            return None;
        }
        View::ProjectFiles => {
            task::project_files(frame, app, main, hits, p, now);
            return None;
        }
        _ => {}
    }
    if overview_view {
        overview::render(frame, app, main, hits, p, now);
        return None;
    }
    let label = app.loc.view.title();
    let list = if project_tab.is_some() || app.loc.view == View::Timeline {
        main
    } else if app.loc.view == View::History {
        let panel = workspace::columns(main, 2, main.width.saturating_sub(4));
        workspace::text(
            frame,
            row_within(panel, 1),
            &tree::summary_line(
                &format!(
                    "History · {}  ·  {}",
                    task_label(&app.loc.owner),
                    app.time.label(now, panel.width)
                ),
                panel.width,
            ),
            p.style(Role::Text).bold(),
        );
        workspace::text(
            frame,
            row_within(panel, 2),
            &tree::summary_line(app.loc.owner["title"].as_str().unwrap_or(""), panel.width),
            p.style(Role::Muted),
        );
        workspace::below(panel, 4)
    } else {
        let b = panel(label, p).border_style(p.style(Role::Accent));
        let list = b.inner(main);
        frame.render_widget(b, main);
        list
    };
    if app.loc.view == View::Timeline {
        timeline::render(frame, app, list, hits, p, now);
        return None;
    }
    if !app.rows.is_empty() {
        if app.loc.view == View::History {
            let history = task::History::measure(&app.rows, &app.loc.owner, now);
            let extras = workspace::columns(list, 3, list.width);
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
            let height = |i: usize| 1 + paragraphs[i].as_ref().map_or(0, |(_, h)| *h);
            for (index, y) in workspace::window(app.rows.len(), app.loc.index, list.height, height)
            {
                let Some(data) = app.rows.get(index) else {
                    continue;
                };
                let r = row_within(list, y);
                let body = workspace::columns(r, 1, r.width);
                frame.render_widget(
                    history.paragraph(data, &app.loc.owner, now, body.width, p),
                    body,
                );
                p.select(frame.buffer_mut(), r, index == app.loc.index);
                hits.push((r, Hit::Open(index)));
                if let Some((paragraph, height)) = &paragraphs[index]
                    && y + 1 < list.height
                {
                    let mut extra = workspace::below(extras, y + 1);
                    extra.height = extra.height.min(*height);
                    frame.render_widget(paragraph, extra);
                    hits.push((extra, Hit::Open(index)));
                }
            }
            return None;
        }
        for (y, index) in range(app.loc.index, app.rows.len(), list.height).enumerate() {
            let data = &app.rows[index];
            let current = index == app.loc.index;
            let r = row_within(list, y as u16);
            let row_project = data["project"].as_str();
            let id = task_label(data);
            let status = super::app::display_status(data).map(crate::vocabulary::status_label);
            let extra = status.map_or_else(String::new, |status| format!("   {status}"));
            let text_width = list.width.saturating_sub(3 + extra.width() as u16);
            let text = if let Some(path) = data.as_str() {
                tree::summary_line(&format!("{}  {path}", app.label(path)), text_width)
            } else {
                let title = row_title(data, Some(now));
                let title_reserve = title.width().min(MIN_TASK_TITLE_CELLS) as u16;
                let id = tree::summary_line(&id, text_width.saturating_sub(2 + title_reserve));
                let id = if id.is_empty() { id } else { format!("{id}  ") };
                let available = text_width.saturating_sub(id.width() as u16);
                let project_width = available / 3;
                let project = if project_width > 2
                    && app.loc.project.is_none()
                    && let Some(project) = row_project
                {
                    format!(
                        "{}  ",
                        tree::summary_line(app.label(project), project_width - 2)
                    )
                } else {
                    String::new()
                };
                let title =
                    tree::summary_line(&title, available.saturating_sub(project.width() as u16));
                format!("{project}{id}{title}")
            };
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::raw(if current { " › " } else { "   " }),
                    Span::raw(clean(&text)),
                    styled(extra, p.style(Role::Muted)),
                ])),
                r,
            );
            p.select(frame.buffer_mut(), r, current);
            hits.push((r, Hit::Open(index)));
        }
    } else {
        let text = if app.loc.view == View::HistoryEvent {
            clean(&task::history_details(&app.loc.owner, &app.time, now))
        } else if app.busy() {
            "  Loading…".into()
        } else if !app.connected() {
            "".into()
        } else if app.error {
            if super::bindings::can_retry(app) {
                format!("  {}\n\n  Press r to retry.", clean(&app.status))
            } else {
                format!("  {}", clean(&app.status))
            }
        } else if !app.next.is_null() {
            "  No matches on this page. Press ] to continue.".into()
        } else {
            match &app.loc.view {
                View::History => "No history for this task yet. Press Esc to return.".into(),
                view => format!("{} has no results. Press Esc to return.", view.title()),
            }
        };
        let paragraph = Paragraph::new(text).wrap(Wrap { trim: false });
        let max_scroll = paragraph
            .line_count(list.width)
            .saturating_sub(usize::from(list.height));
        app.scroll = app
            .scroll
            .min(u16::try_from(max_scroll).unwrap_or(u16::MAX));
        frame.render_widget(paragraph.scroll((app.scroll, 0)), list);
    }
    None
}

fn editor_window(input: &super::form::Editor, width: u16, style: Style) -> Line<'static> {
    let left = clean(&input.value[..input.cursor]).replace('\n', " ↵ ");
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
    let right = clean(&input.value[input.cursor..]).replace('\n', " ↵ ");
    cursor_line(left[bytes..].to_owned(), right, style)
}

#[cfg(test)]
mod budget_summary_tests {
    use super::*;
    use serde_json::json;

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
