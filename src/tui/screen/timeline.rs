use super::{
    App, DrawContext, Frame, Hit, Hits, Line, PROJECT_OWNER, Palette, Paragraph, Rect, Role,
    SEPARATOR, Span, Stylize, Timestamp, Wrap, clean, row_within, styled,
    tree::{middle, summary_line},
};
use crate::tui::{
    app::{TimelineViewport, author_label, timeline_action},
    form::{timeline_categories, timeline_groups},
};
use crate::vocabulary::{status_glyph, status_label};
use jiff::civil::Date;
use serde_json::Value;
use unicode_width::UnicodeWidthStr;

const CATEGORY_MAX_SHARE: u16 = 4;
const EXTRA_COLUMN: u16 = 10;
const PROJECT_COLUMN_MIN_WIDTH: u16 = 80;

fn timestamp(item: &Value) -> &str {
    item["recorded_at"]
        .as_str()
        .or(item["recorded_date"].as_str())
        .unwrap_or("")
}

pub(super) struct TimelineControls {
    pub logs_on: bool,
    pub active_filters: Option<String>,
}

pub(super) fn view_bar_summary(app: &App) -> TimelineControls {
    let filter = &app.top_bar_location().owner;
    let groups = timeline_groups(filter);
    let mut summary = Vec::new();
    if crate::vocabulary::TIMELINE_GROUPS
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

fn category_label<'a>(item: &'a Value, app: &'a App, show_project: bool) -> &'a str {
    if show_project {
        item["project"].as_str().map_or("", |path| app.label(path))
    } else {
        crate::tui::app::event_name(item["type"].as_str().unwrap_or(""))
    }
}

fn put(frame: &mut Frame, row: Rect, text: &str, role: Role, p: &Palette) {
    frame.render_widget(
        Paragraph::new(styled(summary_line(text, row.width), p.style(role))),
        row,
    );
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

fn action(item: &Value, sentence: bool, p: &DrawContext<'_>) -> Vec<Span<'static>> {
    let kind = item["type"].as_str().unwrap_or_default();
    if kind == "status"
        && !sentence
        && let Some(new) = item["new_status"].as_str()
    {
        let mut spans = Vec::new();
        if let Some(old) = item["previous_status"].as_str() {
            spans.extend([
                status(
                    crate::tui::app::status_event_target(old, &item["previous_disposition"]),
                    p,
                ),
                styled(" → ", p.style(Role::Muted)),
            ]);
        }
        spans.extend([
            status(
                crate::tui::app::status_event_target(new, &item["patch"]["disposition"]),
                p,
            ),
            Span::raw(" "),
        ]);
        return spans;
    }
    if kind == "status"
        && let Some(new) = item["new_status"].as_str()
    {
        let muted = |text: &str| styled(text.to_owned(), p.style(Role::Muted));
        let new = crate::tui::app::status_event_target(new, &item["patch"]["disposition"]);
        let mut spans = Vec::new();
        match item["previous_status"].as_str() {
            Some(old) => spans.extend([
                muted("changed status from "),
                status(
                    crate::tui::app::status_event_target(old, &item["previous_disposition"]),
                    p,
                ),
                muted(" to "),
            ]),
            None => spans.push(muted("changed status to ")),
        }
        spans.extend([status(new, p), muted(" on")]);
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
    let mut action = action(item, false, p);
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

pub(super) fn heading(
    item: &Value,
    app: &App,
    show_project: bool,
    rail: bool,
    width: u16,
    p: &DrawContext<'_>,
) -> (Line<'static>, Option<Line<'static>>) {
    let actor = if item["author"].is_null() {
        styled("Unknown actor", p.actor_style(&item["author"]))
    } else {
        styled(
            author_label(&item["author"]),
            p.actor_style(&item["author"]),
        )
    };

    let time = app.time.clock(timestamp(item));
    let time = styled(
        if rail {
            format!(" {time:<6}")
        } else {
            format!(" {time:<7}")
        },
        p.style(Role::Muted),
    );
    let compact = action(item, false, p);
    let mut action = action(item, true, p);
    let width_after_time = width.saturating_sub(time.width() as u16);
    let link = matches!(item["type"].as_str(), Some("task_link" | "task_unlink"));
    let target = target(item);
    let limit = width_after_time.saturating_sub(2);
    let id = if rail && link && limit >= 3 && target.width() > usize::from(limit) {
        let short = summary_line(&target, limit - 2);
        format!("{}...", short.trim_end_matches('…'))
    } else {
        middle(&target, limit)
    };
    let title = item["title"]
        .as_str()
        .or(item["task_title"].as_str())
        .or(item["question"].as_str())
        .unwrap_or("");
    let after_id = if rail {
        width_after_time.saturating_sub(1)
    } else {
        width_after_time.saturating_sub(id.width() as u16 + 2)
    };
    let actor_width = (actor.width() as u16).min(after_id);
    let actor = styled(summary_line(&actor.content, actor_width), actor.style);
    let total = |spans: &[Span]| spans.iter().map(Span::width).sum::<usize>() as u16;
    if item["type"] == "status" && total(&action) > after_id - actor_width {
        let without_on = action.len() - 1;
        if total(&action[..without_on]) <= after_id - actor_width {
            action.truncate(without_on);
        } else {
            action = compact;
        }
    }
    let action_width = total(&action);
    let move_status = rail && item["type"] == "status" && action_width > after_id - actor_width;
    if !move_status && action_width > after_id - actor_width {
        // Status chips stay whole. At smaller widths a long verb or file name may be shortened.
        let mut remaining = after_id - actor_width;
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
    let mut spans = vec![time, actor, Span::raw(" ")];
    if !move_status {
        spans.append(&mut action);
    }
    let first = rail.then(|| Line::from(std::mem::take(&mut spans)));
    if move_status {
        let indent = width
            .saturating_sub(action_width + id.width() as u16)
            .min(3);
        spans.push(Span::raw(" ".repeat(usize::from(indent))));
        spans.extend(action);
    } else {
        spans.push(Span::raw(if rail { "   " } else { " " }));
    }
    spans.push(styled(id, p.style(Role::Muted)));
    let available = width.saturating_sub(spans.iter().map(Span::width).sum::<usize>() as u16);
    let project = item["project"]
        .as_str()
        .filter(|_| show_project && width >= PROJECT_COLUMN_MIN_WIDTH)
        .map(|path| summary_line(app.label(path), available.saturating_sub(2) / 2))
        .filter(|name| !name.is_empty());
    let project_width = project.as_ref().map_or(0, |name| name.width() as u16 + 2);
    if !link && !title.is_empty() && available > project_width + 1 {
        spans.push(Span::raw(" "));
        spans.push(Span::raw(summary_line(
            title,
            available - project_width - 1,
        )));
    }
    if let Some(project) = project {
        spans.push(styled(format!("  {project}"), p.style(Role::Muted)));
    }
    let target = Line::from(spans);
    match first {
        Some(activity) => (activity, Some(target)),
        None => (target, None),
    }
}

pub(super) fn budget_body(item: &Value, time: &crate::tui::time::LocalTime) -> Option<String> {
    if item["type"] == "flow_budget_adopt" {
        let due = item["deadline"]
            .as_str()
            .and_then(|s| time.day(s))
            .map(crate::tui::time::LocalTime::activity_date);
        return match (item["cap"].as_u64(), due) {
            (Some(n), Some(date)) => Some(format!("{n} rounds, due {date}")),
            (Some(n), None) => Some(format!("{n} rounds")),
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

const STATUS_KEYS: [&str; 3] = ["previous_status", "previous_disposition", "new_status"];

pub(super) fn event_metadata(app: &App, item: &Value) -> String {
    let revision = super::shell::revision_label(&item["revision"]);
    let label = item["event_id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .map_or_else(
            || format!("Revision {revision}"),
            |id| format!("Event {id} · {revision}"),
        );
    let recorded = app.time.exact_with_utc(timestamp(item));
    let session = item["author"]["session"].as_str().unwrap_or("none");
    let status_keys = STATUS_KEYS
        .iter()
        .filter_map(|key| item[key].as_str().map(|value| format!("{key} {value}")))
        .collect::<Vec<_>>()
        .join(SEPARATOR);
    let status_keys = if status_keys.is_empty() {
        String::new()
    } else {
        format!("\n{status_keys}")
    };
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

pub(super) fn render(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let mut first_row = 1;
    let filtered = app.filters_active();
    if filtered {
        put(
            frame,
            row_within(area, first_row),
            &crate::tui::bindings::timeline_filter_hint(),
            Role::Muted,
            p,
        );
        first_row += 1;
    }
    if app.timeline_restarted && !app.error {
        let notice = if app.busy() {
            " Timeline changed. Reloading from the newest events…"
        } else {
            " Timeline changed. Reloaded from the newest events."
        };
        put(
            frame,
            row_within(area, first_row - 1),
            notice,
            Role::Attention,
            p,
        );
        first_row += u16::from(filtered);
    }
    let rows = Events {
        app,
        task: None,
        items: &app.rows,
        index: app.loc.index,
        busy: app.busy(),
        more: !app.next.is_null(),
    };
    app.timeline_viewport = rows.render(
        frame,
        super::workspace::below(
            super::workspace::columns(area, u16::from(area.x > 0), area.width),
            first_row,
        ),
        hits,
        p,
        now,
    );
    app.scroll = app.scroll.min(app.timeline_viewport.max_scroll);
}

pub(super) fn render_task(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let Some(task) = app.inspector.as_ref() else {
        return;
    };
    let summary = "Branch activity · ";
    put(
        frame,
        row_within(area, 0),
        &format!(
            "{summary}logs hidden  ·  {}",
            app.time.label(now, area.width)
        ),
        Role::Muted,
        p,
    );
    hits.push((
        row_within(area, 0),
        Hit::Inspector(crate::tui::app::InspectorAction::BrowseTimeline(false)),
    ));
    hits.push((
        super::workspace::columns(row_within(area, 0), summary.width() as u16, 11),
        Hit::Inspector(crate::tui::app::InspectorAction::BrowseTimeline(true)),
    ));
    let rows = Events {
        app,
        task: Some(task),
        items: &task.questions,
        index: task.index,
        busy: app.task_page_pending(),
        more: !task.next.is_null(),
    };
    let viewport = rows.render(frame, super::workspace::below(area, 2), hits, p, now);
    let task = app.inspector.as_mut().expect("timeline inspector");
    task.detail_scroll = task.detail_scroll.min(viewport.max_scroll);
    task.timeline_viewport = viewport;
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
        hits: &mut Hits,
        p: &DrawContext<'_>,
        now: Timestamp,
    ) -> TimelineViewport {
        let mut viewport = TimelineViewport::default();
        let mut first_row = 0;
        let app = self.app;
        let end = area.height;
        if end == 0 {
            return viewport;
        }

        if self.items.is_empty() {
            if self.busy {
                put(
                    frame,
                    row_within(area, first_row),
                    " Loading…",
                    Role::Muted,
                    p,
                );
            } else if self.task.is_some_and(|task| task.error.is_empty()) {
                put(
                    frame,
                    row_within(area, first_row),
                    " No events yet.",
                    Role::Muted,
                    p,
                );
            } else if self.task.is_none() && !app.error {
                put(
                    frame,
                    row_within(area, first_row),
                    " No matching events.",
                    Role::Muted,
                    p,
                );
            }
            return viewport;
        }
        let width = area.width.saturating_sub(u16::from(self.task.is_none()));
        if first_row >= end || width <= EXTRA_COLUMN {
            return viewport;
        }
        let show_project = self.task.is_none() && app.loc.project.is_none();
        let category_columns = self
            .items
            .iter()
            .map(|item| category_label(item, app, show_project).width() as u16)
            .max()
            .unwrap_or(0)
            .min(width / CATEGORY_MAX_SHARE);
        let selected = self.index.min(self.items.len() - 1);
        let extra_width = if self.task.is_some() {
            (width - EXTRA_COLUMN).min(90)
        } else {
            width - EXTRA_COLUMN
        };
        let window = usize::from(end - first_row);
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
        let selected = selected - offset;
        let Some(current_row) = rows.get(selected) else {
            return viewport;
        };
        let mut technical = self
            .task
            .map_or_else(
                || app.timeline_details(current_row.item),
                |task| task.timeline_details,
            )
            .then(|| {
                details(event_metadata(app, current_row.item), extra_width)
                    .style(p.style(Role::Muted))
            });
        let detail_lines = technical
            .as_ref()
            .map_or(0, |paragraph| paragraph.line_count(extra_width));
        let detail_height = detail_lines.min(window) as u16;
        let mut start = selected;
        let mut occupied = 2 + current_row.extra_height + detail_height;
        let mut day = current_row.day;
        for previous in rows.iter().take(selected).rev() {
            let added = 1 + previous.extra_height + if previous.day != day { 2 } else { 0 };
            // Leave a line for the following event or the count of events below.
            if occupied + added >= end - first_row {
                break;
            }
            occupied += added;
            day = previous.day;
            start -= 1;
        }

        for (index, row) in rows.iter().enumerate().skip(start) {
            let new_day = index == start || day != row.day;
            day = row.day;
            let gap = u16::from(new_day && index != start);
            let height = gap + u16::from(new_day) + 1 + row.extra_height;
            let current = offset + index == self.index;
            let has_following = self.more || offset + index + 1 < self.items.len();
            let event_end = end - u16::from(has_following);
            if first_row + height > event_end && !current {
                let remaining = self.items.len() - offset - index;
                put(
                    frame,
                    row_within(area, end - 1),
                    &format!(
                        " ↓ {remaining} more events{}",
                        if self.more { " · ] load older" } else { "" }
                    ),
                    Role::Muted,
                    p,
                );
                break;
            }
            if new_day {
                first_row += gap;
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
            let category = if self.task.is_none() {
                summary_line(
                    category_label(row.item, app, show_project),
                    category_columns,
                )
            } else {
                String::new()
            };
            let category_width = category.width() as u16;
            let main_width = width.saturating_sub(category_width + u16::from(category_width > 0));
            frame.render_widget(
                Paragraph::new(heading(row.item, app, false, false, main_width, p).0),
                Rect {
                    width: main_width,
                    ..line
                },
            );
            if category_width > 0 {
                put(
                    frame,
                    super::workspace::columns(line, main_width + 1, category_width),
                    &category,
                    Role::Muted,
                    p,
                );
            }

            p.select(frame.buffer_mut(), line, current);
            hits.push((line, self.hit(offset + index)));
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
                hits.extend(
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
                    put(
                        frame,
                        row_within(area, first_row),
                        "          ↑↓ scroll details · Esc close",
                        Role::Muted,
                        p,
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
                hits.push((Rect { height, ..line }, self.hit(offset + index)));
                first_row += height;
            }
            if self.more && offset + index + 1 == self.items.len() {
                put(
                    frame,
                    row_within(area, end - 1),
                    " ↓ more events · ] load older",
                    Role::Muted,
                    p,
                );
            }
            if first_row >= end {
                break;
            }
        }
        viewport
    }
}
