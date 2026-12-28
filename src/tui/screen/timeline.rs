use super::chrome::TimelineControls;
use super::{
    App, DrawContext, Frame, Hit, Line, Output, PROJECT_OWNER, Paragraph, Rect, Role, SEPARATOR,
    Span, Stylize, Timestamp, Wrap, clean, row_within, styled,
    widgets::{middle, summary_line},
};
use crate::presentation::{status_glyph, status_label};
use crate::tui::bindings::{BACK, CLOSE, SCROLL_DETAILS};
use crate::tui::{
    app::{TextViewport, author_label, timeline_action},
    form::{timeline_categories, timeline_groups},
};
use jiff::civil::Date;
use serde_json::Value;
use unicode_width::UnicodeWidthStr;

const CATEGORY_MAX_SHARE: u16 = 4;
const EXTRA_COLUMN: u16 = 10;
const MIN_ACTOR_WIDTH: usize = 4;

fn timestamp(item: &Value) -> &str {
    item["recorded_at"]
        .as_str()
        .or(item["recorded_date"].as_str())
        .unwrap_or("")
}

pub(super) fn view_bar_summary(app: &App) -> TimelineControls {
    let filter = &app.top_bar_location().owner;
    let groups = timeline_groups(filter);
    let mut summary = Vec::new();
    if crate::presentation::TIMELINE_GROUPS
        .iter()
        .any(|group| group.key != "logs" && groups.contains(&group.key) != group.default)
    {
        let categories = timeline_categories(&groups);
        summary.push(if categories == "logs" {
            "no other categories".into()
        } else {
            categories
        });
    }
    if let Some(task) = filter["task"].as_str() {
        summary.push(task.to_owned());
    }
    for (key, label) in [("since", "from"), ("until", "before")] {
        if let Some(at) = filter[key].as_str() {
            summary.push(format!("{label} {}", app.time.period_input(at)));
        }
    }
    TimelineControls {
        logs_on: groups.contains(&"logs"),
        active_filters: (!summary.is_empty()).then(|| format!("· {}", summary.join(" · "))),
    }
}

fn target(item: &Value) -> String {
    crate::tui::app::event_target(item, item["task_id"].as_str().unwrap_or(PROJECT_OWNER))
}

fn status(value: &str, p: &DrawContext<'_>) -> Span<'static> {
    let label = status_label(value);
    let glyph = status_glyph(value);
    let text = if glyph.is_empty() {
        label.to_owned()
    } else {
        format!("{glyph} {label}")
    };
    styled(text, p.style(crate::tui::theme::status_role(value)))
}

enum ActionFormat {
    Sentence,
    Chips,
    Compact(u16),
}

fn action_spans(item: &Value, format: ActionFormat, p: &DrawContext<'_>) -> Vec<Span<'static>> {
    use crate::tui::app::status_event_target;

    let sentence = matches!(format, ActionFormat::Sentence);
    if item["type"] == "status"
        && let Some(new) = item["new_status"].as_str()
    {
        let muted = |text: &str| styled(text.to_owned(), p.style(Role::Muted));
        let chip = |value: &str| match format {
            ActionFormat::Compact(_) => styled(
                format!("[{}]", status_glyph(value)),
                p.style(crate::tui::theme::status_role(value)),
            ),
            _ => status(value, p),
        };
        let new = chip(status_event_target(new, &item["patch"]["disposition"]));
        let mut spans = Vec::new();
        if let Some(old) = item["previous_status"].as_str() {
            let old = chip(status_event_target(old, &item["previous_disposition"]));
            let separator = muted(if sentence { " to " } else { " → " });
            if sentence {
                spans.push(muted("changed status from "));
            }
            let width = old.width() + separator.width() + new.width();
            if !matches!(format, ActionFormat::Compact(room) if width > usize::from(room)) {
                spans.extend([old, separator]);
            }
        } else if sentence {
            spans.push(muted("changed status to "));
        }
        spans.push(new);
        match format {
            ActionFormat::Sentence => spans.push(muted(" on")),
            ActionFormat::Chips => spans.push(Span::raw(" ")),
            ActionFormat::Compact(_) => {}
        }
        return spans;
    }
    let label = timeline_action(item);
    let label = if sentence {
        label.as_str()
    } else {
        label
            .strip_suffix(" on")
            .or_else(|| label.strip_suffix(" from"))
            .unwrap_or(&label)
    };
    vec![styled(label.to_owned(), p.style(Role::Muted))]
}

/// Columns the actor line of a recent pair is indented past its margin: the actor starts under the task ID.
const RECENT_ACTOR_INDENT: usize = 6;

pub(super) fn recent_pair(
    item: &Value,
    app: &App,
    width: u16,
    p: &DrawContext<'_>,
) -> [Line<'static>; 2] {
    let clock = app.time.clock(timestamp(item));
    let target = target(item);
    let target = match (app.loc.project.as_ref(), item["project"].as_str()) {
        (None, Some(project)) => format!("{} {target}", app.label(project)),
        _ => target,
    };
    let title = item["title"]
        .as_str()
        .or(item["task_title"].as_str())
        .or(item["question"].as_str())
        .unwrap_or("");
    let target_width = width.saturating_sub(clock.width() as u16 + 3);
    let titled = !matches!(item["type"].as_str(), Some("task_link" | "task_unlink"));
    let shown = summary_line(
        &if titled {
            format!("{target} {title}")
        } else {
            target.clone()
        },
        target_width,
    );
    let mut first = vec![styled(format!(" {clock} "), p.style(Role::Muted))];
    match shown.strip_prefix(target.as_str()) {
        Some(rest) if titled => {
            first.push(styled(target, p.style(Role::Ident)));
            first.push(styled(rest.to_owned(), p.style(Role::Text)));
        }
        _ => first.push(styled(shown, p.style(Role::Ident))),
    }
    let first = Line::from(first);
    let mut action = action_spans(item, ActionFormat::Chips, p);
    let action_width = action.iter().map(Span::width).sum::<usize>();
    let actor = author_label(crate::tui::app::event_author(item));
    let indent = " ".repeat(RECENT_ACTOR_INDENT);
    let available = usize::from(width).saturating_sub(RECENT_ACTOR_INDENT);
    let actor_width = if item["type"] == "status" {
        available.saturating_sub(action_width + 2)
    } else {
        available / 2
    };
    let actor = summary_line(&actor, actor_width as u16);
    let mut remaining = (available as u16).saturating_sub(actor.width() as u16 + 2);
    action.retain_mut(|span| {
        span.content = summary_line(&span.content, remaining).into();
        remaining = remaining.saturating_sub(span.width() as u16);
        !span.content.is_empty()
    });
    let mut spans = vec![styled(
        format!(" {indent}{actor} "),
        p.actor_style(crate::tui::app::event_author(item)),
    )];
    spans.extend(action);
    [first, Line::from(spans)]
}

fn actor_label(item: &Value) -> String {
    if item["author"].is_null() {
        "Unknown actor".into()
    } else {
        author_label(&item["author"])
    }
}

fn heading(
    item: &Value,
    app: &App,
    actor_width: u16,
    width: u16,
    p: &DrawContext<'_>,
) -> Line<'static> {
    let time = app.time.clock(timestamp(item));
    let time = styled(format!(" {time:<7}"), p.style(Role::Muted));
    let target = target(item);
    let room = width.saturating_sub(EXTRA_COLUMN + target.width() as u16);
    let actor_width = actor_width.min(room.saturating_sub(1).max(1));
    let actor = summary_line(&actor_label(item), actor_width);
    let padding = usize::from(actor_width).saturating_sub(actor.width()) + 1;
    let actor = styled(actor, p.actor_style(&item["author"]));
    let mut action = action_spans(item, ActionFormat::Sentence, p);
    let link = matches!(item["type"].as_str(), Some("task_link" | "task_unlink"));
    let available = width.saturating_sub(EXTRA_COLUMN + actor_width);
    let id = middle(&target, available.saturating_sub(1));
    let title = item["title"]
        .as_str()
        .or(item["task_title"].as_str())
        .or(item["question"].as_str())
        .unwrap_or("");
    let action_room = available.saturating_sub(id.width() as u16);
    let total = |spans: &[Span]| spans.iter().map(Span::width).sum::<usize>() as u16;
    if item["type"] == "status" && total(&action) > action_room {
        let without_on = action.len() - 1;
        if total(&action[..without_on]) <= action_room {
            action.truncate(without_on);
        } else {
            action = action_spans(item, ActionFormat::Chips, p);
            if total(&action) > action_room {
                action = action_spans(item, ActionFormat::Compact(action_room), p);
            }
        }
    }
    let action_width = total(&action);
    if action_width > action_room {
        // Status chips stay whole. At smaller widths a long verb or file name may be shortened.
        let mut remaining = action_room;
        action.retain_mut(|span| {
            if span.width() as u16 > remaining {
                if item["type"] == "status" {
                    remaining = 0;
                    return false;
                }
                span.content = match span.content.strip_suffix(" on") {
                    Some(pass)
                        if matches!(
                            item["type"].as_str(),
                            Some("flow_pass_reserve" | "flow_pass_finish")
                        ) && remaining > 3 =>
                    {
                        format!("{} on", summary_line(pass, remaining - 3)).into()
                    }
                    _ => summary_line(&span.content, remaining).into(),
                };
            }
            remaining -= span.width() as u16;
            !span.content.is_empty()
        });
        if item["type"] == "status" {
            while action
                .last()
                .is_some_and(|span| span.content.starts_with("changed") || span.content == " to ")
            {
                action.pop();
            }
        }
    }
    let mut spans = vec![time, actor, Span::raw(" ".repeat(padding))];
    spans.append(&mut action);
    spans.push(Span::raw(" "));
    spans.push(styled(id, p.style(Role::Muted)));
    let available = width.saturating_sub(spans.iter().map(Span::width).sum::<usize>() as u16);
    if !link && !title.is_empty() && available > 1 {
        spans.push(Span::raw(" "));
        spans.push(Span::raw(summary_line(title, available - 1)));
    }
    Line::from(spans)
}

pub(super) fn budget_body(item: &Value, time: &crate::tui::time::LocalTime) -> Option<String> {
    if item["type"] == "flow_budget_adopt" {
        let due = item["deadline"]
            .as_str()
            .and_then(|s| time.day(s))
            .map(crate::tui::time::LocalTime::activity_date);
        let rounds = item["cap"]
            .as_u64()
            .map(|n| crate::presentation::counted(n, "round"));
        return match (rounds, due) {
            (Some(rounds), Some(date)) => Some(format!("{rounds}, due {date}")),
            (Some(rounds), None) => Some(rounds),
            (None, Some(date)) => Some(format!("Due {date}")),
            _ => None,
        };
    }
    None
}

pub(super) fn extra(item: &Value, app: &App) -> Option<String> {
    if let Some(body) = budget_body(item, &app.time) {
        return Some(body);
    }
    if item["type"] == "flow_await" {
        let reason = item["reason"].as_str().unwrap_or_default();
        return Some(match item["wait_key"].as_str().filter(|s| !s.is_empty()) {
            Some(key) => format!("{key}: {reason}"),
            None => reason.to_owned(),
        });
    }
    if item["type"] == "move"
        && let (Some(project), Some(id)) =
            (item["source_project"].as_str(), item["source_id"].as_str())
    {
        return Some(format!("from {}, was {id}", app.label(project)));
    }
    let answer = item["answer"].as_str().filter(|text| !text.is_empty());
    let quote = [
        "reason",
        "text",
        "outcome",
        "checkpoint",
        "assignment",
        "result",
        "next",
        "description",
        "desc",
    ]
    .into_iter()
    .filter_map(|field| item[field].as_str())
    .find(|text| {
        !text.is_empty()
            && !["title", "task_title", "question", "answer"]
                .iter()
                .any(|field| item[field] == *text)
    });
    match (answer, quote) {
        (Some(answer), Some(quote)) => Some(format!("{answer} · “{quote}”")),
        (Some(answer), None) => Some(answer.to_owned()),
        (None, Some(quote)) => Some(format!("“{quote}”")),
        (None, None) => None,
    }
}

pub(super) fn status_keys(item: &Value) -> String {
    let values = [
        "previous_status",
        "previous_disposition",
        "new_status",
        "status",
    ]
    .iter()
    .filter_map(|key| item[key].as_str().map(|value| format!("{key} {value}")))
    .collect::<Vec<_>>()
    .join(SEPARATOR);
    if values.is_empty() {
        values
    } else {
        format!("\n{values}")
    }
}

pub(super) fn event_metadata(app: &App, item: &Value) -> String {
    let revision = super::chrome::revision_label(&item["revision"]);
    let label = item["event_id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .map_or_else(
            || format!("Revision {revision}"),
            |id| format!("Event {id} · {revision}"),
        );
    let recorded = app.time.exact_with_utc(timestamp(item));
    let session = item["author"]["session"].as_str().unwrap_or("none");
    let status_keys = status_keys(item);
    let mut metadata = format!("{label}\nRecorded {recorded} · session {session}{status_keys}");
    for (key, label) in [
        ("tags_added", "Tags added"),
        ("tags_removed", "Tags removed"),
    ] {
        let tags = crate::tui::app::tag_text(&item[key]);
        if !tags.is_empty() {
            metadata.push_str(&format!("\n{label}  {tags}"));
        }
    }
    if let Some(payload) = item.get("payload").filter(|value| !value.is_null()) {
        metadata.push_str(&format!("\n{payload}"));
    }
    clean(&metadata)
}

pub(super) fn details(text: String, width: u16) -> Paragraph<'static> {
    let paragraph = Paragraph::new(text);
    if width == 0 {
        paragraph
    } else {
        paragraph.wrap(Wrap { trim: true })
    }
}

struct EventRow<'a> {
    item: &'a Value,
    day: Option<Date>,
    extra: Option<Paragraph<'static>>,
    extra_height: u16,
}

pub(super) fn minimum_rows(app: &App, restarted: bool) -> u16 {
    let notices = u16::from(app.filters_active()) + u16::from(restarted);
    1 + notices + event_rows(&app.rows, app.load_more_selected())
}

fn event_rows(items: &[Value], more_selected: bool) -> u16 {
    // Load more follows the last event and its day heading.
    2 * u16::from(!items.is_empty()) + u16::from(more_selected)
}

pub(super) fn render(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &DrawContext<'_>,
    now: Timestamp,
    restarted: bool,
) {
    let mut first_row = 1;
    let filtered = app.filters_active();
    if filtered {
        super::footer::content_hints(
            frame,
            app,
            super::widgets::columns(row_within(area, first_row), 1, area.width),
            crate::tui::bindings::Place::TimelineFilter,
            output,
            p,
        );
        first_row += 1;
    }
    if restarted {
        let notice = if app.busy() {
            " Timeline changed. Reloading from the newest events…"
        } else {
            " Timeline changed. Reloaded from the newest events."
        };
        super::widgets::text(
            frame,
            row_within(area, first_row),
            notice,
            p.style(Role::Attention),
        );
        first_row += 1;
    }
    let rows = Events {
        app,
        task: None,
        items: &app.rows,
        index: app.loc.index,
        busy: app.busy(),
        more: app.has_load_more_row(),
    };
    let viewport = rows.render(
        frame,
        super::below(
            super::widgets::columns(area, u16::from(area.x > 0), area.width),
            first_row,
        ),
        output,
        p,
        now,
    );
    output.outcome.timeline = Some(viewport);
}

pub(super) fn task_minimum_rows(task: &crate::tui::app::Inspector) -> u16 {
    event_rows(
        &task.questions,
        !task.next.is_null() && task.index == task.questions.len(),
    )
    .max(1)
}

pub(super) fn render_task(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let Some(task) = app.inspector.as_ref() else {
        return;
    };
    // The gap yields before the summary.
    let start = super::optional_rows(area.height, task_minimum_rows(task), 2);
    if start > 0 {
        let summary = "Branch activity · ";
        super::widgets::text(
            frame,
            row_within(area, 0),
            &format!(
                "{summary}logs hidden  ·  {}",
                app.time.label(now, area.width)
            ),
            p.style(Role::Muted),
        );
        output.targets.push((
            row_within(area, 0),
            Hit::Inspector(crate::tui::app::InspectorAction::BrowseTimeline(false)),
        ));
        output.targets.push((
            super::widgets::columns(row_within(area, 0), summary.width() as u16, 11),
            Hit::Inspector(crate::tui::app::InspectorAction::BrowseTimeline(true)),
        ));
    }
    let rows = Events {
        app,
        task: Some(task),
        items: &task.questions,
        index: task.index,
        busy: app.task_page_pending(),
        more: !task.next.is_null(),
    };
    let viewport = rows.render(frame, super::below(area, start), output, p, now);
    output.outcome.activity = Some(viewport);
}

struct Events<'a> {
    app: &'a App,
    task: Option<&'a crate::tui::app::Inspector>,
    items: &'a [Value],
    index: usize,
    busy: bool,
    more: bool,
}

impl Events<'_> {
    fn columns<'a>(&'a self, item: &'a Value, width: u16) -> (&'a str, u16, u16) {
        let (category, cells) = if self.task.is_some() {
            ("", 0)
        } else if self.app.loc.project.is_none() {
            let name = item["project"]
                .as_str()
                .map_or("", |path| self.app.label(path));
            let required = usize::from(EXTRA_COLUMN) + target(item).width() + 1;
            let cells = if required + name.width() <= usize::from(width) {
                name.width() as u16
            } else {
                0
            };
            (name, cells)
        } else {
            let name = crate::tui::app::event_name(item);
            (name, (name.width() as u16).min(width / CATEGORY_MAX_SHARE))
        };
        (
            category,
            cells,
            width.saturating_sub(cells + u16::from(cells > 0)),
        )
    }

    fn actor_width(&self, width: u16, p: &DrawContext<'_>) -> u16 {
        let mut longest = 0;
        let mut limit = usize::from(width);
        for item in self.items {
            let (_, _, main) = self.columns(item, width);
            let room =
                usize::from(main.saturating_sub(EXTRA_COLUMN)).saturating_sub(target(item).width());
            // Keep half for the action, and enough for both status chips when they fit.
            let mut actor = room / 2;
            if item["type"] == "status" {
                let chips = action_spans(item, ActionFormat::Chips, p)
                    .iter()
                    .map(Span::width)
                    .sum::<usize>();
                actor = actor.min(room.saturating_sub(chips));
            }
            limit = limit.min(actor.max(MIN_ACTOR_WIDTH));
            longest = longest.max(actor_label(item).width());
        }
        longest.min(limit) as u16
    }

    fn hit(&self, index: usize) -> Hit {
        if self.task.is_some() {
            Hit::InspectorIndex(index)
        } else {
            Hit::Open(index)
        }
    }

    fn render(
        &self,
        frame: &mut Frame,
        area: Rect,
        output: &mut Output,
        p: &DrawContext<'_>,
        now: Timestamp,
    ) -> TextViewport {
        let mut viewport = TextViewport::default();
        let app = self.app;
        let end = area.height;
        if end == 0 {
            return viewport;
        }

        if self.items.is_empty() {
            if self.more && self.task.is_none() {
                super::widgets::load_more_row(frame, app, row_within(area, 0), 1, output, p);
                return viewport;
            }
            if self.busy {
                super::widgets::text(
                    frame,
                    row_within(area, 0),
                    " Loading…",
                    p.style(Role::Muted),
                );
            } else if self.task.is_some_and(|task| task.error.is_empty()) {
                super::widgets::text(
                    frame,
                    row_within(area, 0),
                    " No events yet.",
                    p.style(Role::Muted),
                );
            } else if self.task.is_none() && app.browse_error().is_none() {
                super::widgets::text(
                    frame,
                    row_within(area, 0),
                    " No matching events.",
                    p.style(Role::Muted),
                );
            }
            return viewport;
        }
        let width = area.width.saturating_sub(u16::from(self.task.is_none()));
        if width <= EXTRA_COLUMN {
            return viewport;
        }
        let actor_width = self.actor_width(width, p);
        let first = self
            .task
            .map_or(app.viewport.first, |task| task.viewport.first);
        let extra_width = if self.task.is_some() {
            (width - EXTRA_COLUMN).min(90)
        } else {
            width - EXTRA_COLUMN
        };
        let window = usize::from(end);
        let selected = self.index.min(self.items.len() - 1);
        let offset = selected.saturating_sub(window);
        let rows = self
            .items
            .iter()
            .skip(offset)
            .take(window * 2 + 1)
            .map(|item| {
                let extra = (self.task.is_some() || app.timeline_details(item))
                    .then(|| extra(item, app))
                    .flatten()
                    .map(|text| {
                        if self.task.is_some() {
                            Paragraph::new(clean(&text))
                                .style(p.style(Role::Text))
                                .wrap(Wrap { trim: false })
                        } else {
                            Paragraph::new(summary_line(&text, extra_width))
                                .style(p.style(Role::Text))
                        }
                    });
                let extra_height = extra
                    .as_ref()
                    .map_or(0, |p| p.line_count(extra_width).min(window).min(2) as u16);
                EventRow {
                    item,
                    day: app.time.day(timestamp(item)),
                    extra,
                    extra_height,
                }
            })
            .collect::<Vec<_>>();
        let mut technical = self
            .items
            .get(self.index)
            .filter(|item| {
                self.task
                    .map_or_else(|| app.timeline_details(item), |task| task.timeline_details)
            })
            .map(|item| {
                let mut metadata = event_metadata(app, item);
                if let Some(text) = extra(item, app) {
                    let lines = Paragraph::new(clean(&text))
                        .wrap(Wrap { trim: false })
                        .line_count(extra_width);
                    if lines > usize::from(rows[self.index - offset].extra_height) {
                        metadata.push('\n');
                        metadata.push_str(&clean(&text));
                    }
                }
                details(metadata, extra_width).style(p.style(Role::Muted))
            });
        let detail_lines = technical
            .as_ref()
            .map_or(0, |paragraph| paragraph.line_count(extra_width));
        let detail_height = detail_lines.min(window) as u16;
        let continuation = |i: usize| u16::from(self.more && offset + i + 1 == self.items.len());
        let changes_day = |i: usize| i > 0 && rows[i - 1].day != rows[i].day;
        let layout = super::widgets::list(
            rows.len(),
            super::ListAnchor {
                first: first.saturating_sub(offset),
                selected: selected - offset,
            },
            end,
            |i| {
                let details = if offset + i == self.index {
                    detail_height
                } else {
                    0
                };
                1 + rows[i].extra_height + details + continuation(i)
            },
            |i| Some(2 * u16::from(changes_day(i))),
            |_| false,
            true,
        );
        for (index, mut first_row) in layout.rows {
            let row = &rows[index];
            let current = offset + index == self.index;
            let event_end = end - continuation(index);
            if first_row == 0 || changes_day(index) {
                first_row += u16::from(first_row != 0);
                let label = row
                    .day
                    .map_or_else(|| "Undated".into(), |day| app.time.day_header(day, now));
                frame.render_widget(
                    Paragraph::new(styled(format!(" {label}"), p.style(Role::Text)).bold()),
                    row_within(area, first_row),
                );
                first_row += 1;
            }
            let line = row_within(area, first_row);
            let (category, category_width, main_width) = self.columns(row.item, width);
            frame.render_widget(
                Paragraph::new(heading(row.item, app, actor_width, main_width, p)),
                Rect {
                    width: main_width,
                    ..line
                },
            );
            if category_width > 0 {
                super::widgets::text(
                    frame,
                    super::widgets::columns(line, main_width + 1, category_width),
                    category,
                    p.style(Role::Muted),
                );
            }

            p.select(frame.buffer_mut(), line, current);
            output.placement.row(offset + index, line);
            output.targets.push((line, self.hit(offset + index)));
            first_row += 1;
            if let Some(extra) = &row.extra
                && first_row < event_end
            {
                let line = row_within(area, first_row);
                let height = row.extra_height.min(event_end.saturating_sub(first_row));
                frame.render_widget(
                    extra,
                    Rect::new(line.x + EXTRA_COLUMN, line.y, extra_width, height),
                );
                if height > 0 && extra.line_count(extra_width) > usize::from(height) {
                    let y = line.y + height - 1;
                    let end = line.x + EXTRA_COLUMN + extra_width;
                    let right = (line.x + EXTRA_COLUMN..end)
                        .rev()
                        .find(|&x| frame.buffer_mut()[(x, y)].symbol() != " ")
                        .unwrap_or(line.x + EXTRA_COLUMN);
                    let x = (right + 1).min(end - 1);
                    frame.buffer_mut()[(x, y)]
                        .set_symbol("…")
                        .set_style(p.style(Role::Text));
                }
                output.placement.bottom = output.placement.bottom.max(line.y + height);
                output.targets.extend(
                    (0..height)
                        .map(|dy| (row_within(area, first_row + dy), self.hit(offset + index))),
                );
                first_row += height;
            }
            if current
                && first_row < event_end
                && let Some(technical) = technical.take()
            {
                let mut height = detail_height.min(event_end.saturating_sub(first_row));
                if detail_lines > usize::from(height) && height > 1 {
                    super::widgets::text(
                        frame,
                        row_within(area, first_row),
                        &format!(
                            "          {}{SEPARATOR}{}",
                            SCROLL_DETAILS.caption(),
                            if self.task.is_some() { CLOSE } else { BACK }.caption()
                        ),
                        p.style(Role::Muted),
                    );
                    first_row += 1;
                    height -= 1;
                }
                let line = row_within(area, first_row);
                viewport.height = height;
                viewport.max_scroll =
                    u16::try_from(detail_lines.saturating_sub(usize::from(height)))
                        .unwrap_or(u16::MAX);
                let scroll = self
                    .task
                    .map_or(app.scroll, |task| task.detail_scroll)
                    .min(viewport.max_scroll);
                frame.render_widget(
                    technical.scroll((scroll, 0)),
                    Rect::new(line.x + EXTRA_COLUMN, line.y, extra_width, height),
                );
                output
                    .placement
                    .row(offset + index, Rect { height, ..line });
                output
                    .targets
                    .push((Rect { height, ..line }, self.hit(offset + index)));
                first_row += height;
            }
            if self.more && offset + index + 1 == self.items.len() && first_row < end {
                let cell = row_within(area, first_row);
                if self.task.is_none() {
                    super::widgets::load_more_row(frame, app, cell, 1, output, p);
                } else {
                    super::widgets::more_row(
                        frame,
                        cell,
                        1,
                        (
                            crate::tui::picker::ListPage::continuation_label(self.busy),
                            self.index == self.items.len(),
                            self.hit(self.items.len()),
                        ),
                        output,
                        p,
                    );
                }
            }
        }
        if let Some(start) = layout.tail_start {
            let remaining = self.items.len() - offset - start;
            super::widgets::text(
                frame,
                row_within(area, end - 1),
                &format!(" ↓ {remaining} more events"),
                p.style(Role::Muted),
            );
        }
        viewport
    }
}
