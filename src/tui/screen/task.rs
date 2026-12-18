use super::workspace::{file_location, file_size};
use super::*;
use crate::tui::app::{
    Entry, Inspector, InspectorAction, InspectorDetail, TaskTab, author_label, history_row,
    task_rows, task_text as text,
};
use crate::vocabulary::{status_glyph, status_label};
use ratatui::layout::Margin;
use serde_json::Value;

const TWO_COLUMNS: u16 = 140;
const HORIZONTAL_MARGIN: u16 = 2;

const SHORT_DIGEST_LENGTH: u16 = 12;
const FLOW_NOTICE: &str = "Read-only here. Agents run flows over MCP or the CLI.";
const FILES_NOTICE: &str = "Read-only here. Agents store and link files over MCP or the CLI.";

struct Part(String, Role, bool);
fn part(value: impl Into<String>, role: Role) -> Part {
    Part(value.into(), role, false)
}
fn bold(value: impl Into<String>) -> Part {
    Part(value.into(), Role::Text, true)
}
fn by(who: String) -> Part {
    if who == "You" {
        bold(who)
    } else {
        part(who, Role::Accent)
    }
}
struct Row {
    parts: Vec<Part>,
    section: Option<String>,
    index: Option<usize>,
    wrap: bool,
    indent: u16,
    chip: Option<(String, Role)>,
}

impl Row {
    fn parts(parts: Vec<Part>) -> Self {
        Self {
            parts,
            section: None,
            index: None,
            wrap: true,
            indent: 0,
            chip: None,
        }
    }

    fn plain(text: impl Into<String>) -> Self {
        Self::parts(vec![part(text, Role::Text)])
    }
    fn muted(text: impl Into<String>) -> Self {
        Self::parts(vec![part(text, Role::Muted)])
    }
    fn heading(text: impl Into<String>) -> Self {
        Self::parts(vec![bold(text)])
    }
    fn field(label: &str, value: impl Into<String>, role: Role) -> Self {
        Self::parts(vec![
            part(format!("{label:<12}"), Role::Muted),
            part(value, role),
        ])
    }

    fn entry(entry: Entry, index: &mut usize) -> Self {
        let mut row = match &entry.action {
            Some(InspectorAction::OpenPeer(task)) => {
                let mut row = Self::parts(vec![
                    part(format!("{:<10}", task_label(task)), Role::Muted),
                    part(text(&task["title"]), Role::Text),
                ]);
                row.chip = crate::vocabulary::display_status(task).map(status_chip);
                row.wrap = false;
                row
            }
            Some(InspectorAction::Decision(task)) => {
                if let Some((title, meta)) = entry.text.split_once('\n') {
                    Self::parts(vec![
                        part(title, Role::Text),
                        part(format!("\n{meta}"), Role::Muted),
                    ])
                } else {
                    Self::parts(vec![
                        part(task_label(task), Role::Muted),
                        part(
                            entry
                                .text
                                .strip_prefix(&task_label(task))
                                .unwrap_or(&entry.text),
                            Role::Text,
                        ),
                    ])
                }
            }
            Some(InspectorAction::OlderNotes) => Self::muted(entry.text),
            None => Self::parts(vec![part(entry.text, Role::Accent)]),
            _ => Self::plain(entry.text),
        };
        if entry.action.is_some() {
            row.index = Some(*index);
            *index += 1;
        }
        row
    }
    fn paragraph(&self, width: u16, p: &DrawContext<'_>) -> Paragraph<'static> {
        let mut lines = vec![Line::default()];
        let limit = if self.chip.is_some() {
            width.saturating_sub(14)
        } else {
            width
        };
        for Part(value, role, strong) in &self.parts {
            let style = if *strong {
                p.style(*role).bold()
            } else {
                p.style(*role)
            };
            for (i, s) in clean(value).split('\n').enumerate() {
                if i > 0 {
                    lines.push(Line::default());
                }
                let Some(line) = lines.last_mut() else {
                    continue;
                };
                let value = if self.wrap {
                    s.to_owned()
                } else {
                    tree::summary_line(s, limit.saturating_sub(line.width() as u16))
                };
                line.push_span(styled(value, style));
            }
        }
        if let Some((chip, role)) = &self.chip
            && let Some(line) = lines.first_mut()
        {
            line.push_span(Span::raw(
                " ".repeat(usize::from(limit + 1).saturating_sub(line.width())),
            ));
            line.push_span(styled(chip.clone(), p.style(*role)));
        }
        let paragraph = Paragraph::new(lines);
        if self.wrap {
            paragraph.wrap(Wrap { trim: false })
        } else {
            paragraph
        }
    }
}

pub(super) fn status_chip(status: &str) -> (String, Role) {
    let role = match status {
        "blocked" => Role::Failure,
        "closed" => Role::Success,
        "in-progress" => Role::Accent,
        _ => Role::Muted,
    };
    (
        format!("{} {}", status_glyph(status), status_label(status)),
        role,
    )
}

fn age(value: &Value, now: Timestamp) -> String {
    super::super::time::relative(text(value), now)
}

fn actor(value: &Value) -> String {
    author_label(value)
}

fn section(rows: &mut Vec<Row>, label: impl Into<String>) {
    if !rows.is_empty() {
        rows.push(Row::plain(""));
    }
    let label = label.into();
    let (name, caption) = label.split_once("  ").unwrap_or((&label, ""));
    let mut row = Row::heading(name);
    row.section = Some(name.into());
    if !caption.is_empty() {
        row.parts.push(part(format!("  {caption}"), Role::Muted));
    }
    rows.push(row);
}

fn path(record: &Value, project: &str, tail: Option<&str>, width: u16) -> String {
    let mut ancestors = task_rows(&record["ancestors"])
        .iter()
        .map(|row| text(&row["title"]))
        .collect::<Vec<_>>();
    ancestors.extend(tail);
    let mut omitted = record["ancestors_omitted"].as_u64().unwrap_or(0) > 0;
    loop {
        let trail: Vec<_> = [project]
            .into_iter()
            .chain(omitted.then_some("…"))
            .chain(ancestors.iter().copied())
            .collect();
        let value = trail.join(" / ");
        if value.width() <= usize::from(width) {
            return value;
        }
        if ancestors.len() <= 1 {
            return tree::middle(&value, width);
        }
        ancestors.remove(0);
        omitted = true;
    }
}

fn take_rows(area: &mut Rect, height: u16) -> Rect {
    let height = height.min(area.height);
    let slice = Rect::new(area.x, area.y, area.width, height);
    area.y += height;
    area.height -= height;
    slice
}

fn write(frame: &mut Frame, area: Rect, row: Row, p: &DrawContext<'_>) {
    if !area.is_empty() {
        frame.render_widget(row.paragraph(area.width, p), area);
    }
}

fn head(
    frame: &mut Frame,
    area: &mut Rect,
    task: &Inspector,
    project: &str,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let record = &task.record;
    let breadcrumb = path(record, project, None, area.width);
    write(frame, take_rows(area, 1), Row::muted(breadcrumb), p);
    let status = crate::vocabulary::display_status(record).unwrap_or("");
    let (chip, role) = status_chip(status);
    let chip_width = chip.width() as u16;
    let title = record["title"]
        .as_str()
        .or(record["task_title"].as_str())
        .unwrap_or("");
    let title_width = area.width.saturating_sub(chip_width + 2).max(1);
    let title = Row::heading(title).paragraph(title_width, p);
    let title_height = title.line_count(title_width).max(1) as u16;
    let header = take_rows(area, title_height.min(area.height.saturating_sub(4).max(1)));
    if !header.is_empty() {
        let columns = title_width.min(header.width);
        frame.render_widget(title, Rect::new(header.x, header.y, columns, header.height));
        if chip_width < header.width {
            write(
                frame,
                Rect::new(header.right() - chip_width, header.y, chip_width, 1),
                Row::parts(vec![part(chip, role)]),
                p,
            );
        }
    }
    let mut metadata = vec![part(task_label(record), Role::Muted)];
    let kind = crate::vocabulary::kind_label(text(&record["type"]));
    if !kind.is_empty() {
        metadata.push(part(format!(" · {kind}"), Role::Muted));
    }
    if record["needs_input"] == true {
        metadata.extend([part(" · ", Role::Muted), part("• Needs input", Role::Needs)]);
    }
    let source = if let Some(disposition) = record["disposition"].as_str() {
        let label = if record["archived"] == true {
            "Archived as"
        } else {
            "Closed as"
        };
        metadata.push(part(format!(" · {label} {disposition}"), Role::Muted));
        task_rows(&task.work["history"]["events"])
            .iter()
            .find(|event| event["type"] == "archive" || event["new_status"] == "closed")
            .map(|event| (crate::tui::app::event_author(event), &event["recorded_at"]))
    } else if record["archived"] == true {
        metadata.push(part(" · Archived", Role::Muted));
        None
    } else if record["created_at"].is_string() {
        metadata.push(part(" · created", Role::Muted));
        Some((&record["author"], &record["created_at"]))
    } else {
        None
    };
    if let Some((author, at)) = source {
        metadata.extend([
            part(" by ", Role::Muted),
            by(actor(author)),
            part(format!(" {}", age(at, now)), Role::Muted),
        ]);
    }
    let identity = Row::parts(metadata).paragraph(area.width.max(1), p);
    let identity_height = identity.line_count(area.width.max(1)) as u16;
    let row = take_rows(
        area,
        identity_height.min(area.height.saturating_sub(3).max(1)),
    );
    if !row.is_empty() {
        frame.render_widget(identity, row);
    }
}

fn work(task: &Inspector) -> Vec<Row> {
    let record = &task.record;
    let mut rows = Vec::new();
    for (field, label) in [("next", "Next step"), ("desc", "Description")] {
        if let Some(value) = record[field].as_str().filter(|value| !value.is_empty()) {
            section(&mut rows, label);
            rows.push(Row::plain(value));
        }
    }
    let requirements = task_rows(&record["requirements"]);
    if !requirements.is_empty() {
        section(&mut rows, format!("Requirements  {}", requirements.len()));
        for (index, requirement) in requirements.iter().enumerate() {
            rows.push(Row::plain(format!(
                " {:>2}  {}",
                index + 1,
                text(requirement)
            )));
        }
    }
    let details = [
        ("assignee", "Assignee"),
        ("acceptance", "Acceptance"),
        ("severity", "Severity"),
        ("reason", "Reason"),
        ("evidence", "Evidence"),
        ("observed", "Observed"),
        ("expected", "Expected"),
        ("reproduction", "Reproduction"),
        ("location", "Location"),
        ("working_revision", "Working revision"),
    ]
    .into_iter()
    .filter_map(|(key, label)| {
        record[key]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(|value| Row::field(label, format!(" {value}"), Role::Text))
    })
    .collect::<Vec<_>>();
    if !details.is_empty() {
        section(&mut rows, "Details");
        rows.extend(details);
    }
    rows
}

pub(super) fn history_details(
    event: &Value,
    time: &crate::tui::time::LocalTime,
    now: Timestamp,
) -> String {
    let event_time = text(&event["recorded_at"]);
    let mut detail = crate::tui::app::event_detail(event, Some(now));
    if let Some(body) = super::timeline::budget_body(event, time) {
        let end = detail.find('\n').unwrap_or(detail.len());
        detail.insert_str(end, &format!("\n{body}"));
    }
    format!(
        "Technical details\n{}\n{detail}",
        time.exact_with_utc(event_time)
    )
}

pub(super) struct History {
    actor_width: usize,
    event_width: usize,
    age_width: usize,
}

impl History {
    const MIN_ACTOR: usize = 9;
    const GAPS: usize = 3;

    pub(super) fn measure(events: &[Value], owner: &Value, now: Timestamp) -> Self {
        let mut actor_width = 16;
        let mut event_width = 0;
        let mut age_width = 8;
        for event in events {
            let row = history_row(event, owner, now);
            actor_width = actor_width.max(row.actor.width());
            age_width = age_width.max(row.age.width());
            event_width = event_width
                .max(Self::GAPS + row.action.width() + usize::from(!row.suffix.is_empty()));
        }
        Self {
            actor_width,
            event_width: event_width + age_width,
            age_width,
        }
    }

    fn row(&self, event: &Value, owner: &Value, now: Timestamp, width: u16) -> Row {
        let history = history_row(event, owner, now);
        let limit = usize::from(width)
            .saturating_sub(self.event_width)
            .max(Self::MIN_ACTOR);
        let width = self.actor_width.min(limit);
        let actor = tree::summary_line(&history.actor, width as u16);
        let gap = " ".repeat(width.saturating_sub(actor.width()) + 1);
        let mut parts = vec![
            bold(actor),
            part(
                format!("{gap}{:<width$}  ", history.age, width = self.age_width),
                Role::Muted,
            ),
        ];
        if let Some((old, new)) = history.transition {
            if let Some(old) = old
                && let Some((before, after)) = history.action.split_once(" → ")
            {
                parts.extend([
                    part(before, tree::status_role(old)),
                    part(" → ", Role::Muted),
                    part(after, tree::status_role(new)),
                ]);
            } else {
                parts.push(part(history.action, tree::status_role(new)));
            }
        } else {
            parts.push(part(history.action, Role::Muted));
        }
        parts.push(part(history.suffix.replace(['\n', '\t'], " "), Role::Muted));
        let mut row = Row::parts(parts);
        row.wrap = false;
        row
    }

    pub(super) fn paragraph(
        &self,
        event: &Value,
        owner: &Value,
        now: Timestamp,
        width: u16,
        p: &DrawContext<'_>,
    ) -> Paragraph<'static> {
        self.row(event, owner, now, width).paragraph(width, p)
    }
}

fn work_columns(
    task: &Inspector,
    now: Timestamp,
    width: u16,
    history: &History,
) -> (Vec<Row>, Vec<Row>) {
    use crate::tui::app::WorkSection;
    let mut left = work(task);
    let mut right = Vec::new();
    let mut index = 0;
    for (kind, entries) in task.work_sections(now) {
        let rows = if matches!(kind, WorkSection::History) {
            &mut right
        } else {
            &mut left
        };
        if entries.is_empty() && !matches!(kind, WorkSection::Notes) {
            continue;
        }
        let count = entries
            .iter()
            .filter(|entry| entry.action.is_some())
            .count();
        let title = match kind {
            WorkSection::OpenDecisions => task.record["branch_counts"]["open_decisions"]
                .as_u64()
                .map_or_else(
                    || "Open decisions".into(),
                    |total| format!("Open decisions  {total} in this branch"),
                ),
            WorkSection::Subtasks if count > 0 => format!("Subtasks  {count}"),
            WorkSection::Subtasks => "Subtasks".into(),
            WorkSection::Links if count > 0 => format!("Links  {count}"),
            WorkSection::Links => "Links".into(),
            WorkSection::History => "History".into(),
            WorkSection::Notes => {
                let notes = task_rows(&task.record["notes"]);
                if notes.is_empty() {
                    continue;
                }
                format!("Notes  {}", notes.len())
            }
        };
        section(rows, title);
        if matches!(kind, WorkSection::Notes) {
            let notes = task_rows(&task.record["notes"]);
            let shown = if task.show_older_notes {
                notes.len()
            } else {
                1
            };
            for note in notes.iter().rev().take(shown) {
                rows.push(Row::parts(vec![
                    by(actor(&note["author"])),
                    part(format!(" {}", age(&note["recorded_at"], now)), Role::Muted),
                ]));
                rows.push(Row::plain(text(&note["text"])));
            }
        }
        rows.extend(entries.into_iter().map(|entry| {
            let Some(InspectorAction::History(event)) = &entry.action else {
                return Row::entry(entry, &mut index);
            };
            let mut row = history.row(event, &task.record, now, width);
            row.index = Some(index);
            index += 1;
            row
        }));
    }
    if let Some(heading) = right.first_mut() {
        heading.parts.push(part("  ", Role::Muted));
        heading.parts.extend(technical_details_hint().parts);
    }
    (left, right)
}

fn technical_details_hint() -> Row {
    Row::parts(vec![bold("i"), part(" details", Role::Muted)])
}

fn flow(
    task: &Inspector,
    time: &super::super::time::LocalTime,
    now: Timestamp,
    width: u16,
) -> Vec<Row> {
    let status = &task.flow;
    let (state, role) = workspace::flow_badge(text(&status["state"]));
    if state.is_empty() {
        return vec![];
    }
    let mut rows = vec![Row::parts(vec![
        part(state, role),
        part(
            format!("  since {}", age(&status["since"], now)),
            Role::Muted,
        ),
    ])];
    let (field, label) = if status["state"] == "closed" {
        ("outcome", "Outcome")
    } else {
        ("checkpoint", "Handoff")
    };
    if let Some(value) = status[field].as_str() {
        section(&mut rows, label);
        rows.push(Row::plain(value));
    }
    if let Some(reason) = status["wait"]["reason"].as_str() {
        section(&mut rows, "Waiting on a reply");
        if let Some(key) = status["wait"]["key"].as_str() {
            rows.push(Row::plain(key));
        }
        rows.push(Row::plain(reason));
    }
    let budget = &status["budget"];
    let progress = task_rows(&status["open_passes"]);
    if budget["used"].is_u64() {
        let title = task.budget_root().map_or_else(
            || "Budget  shared by this task and everything under it".into(),
            |id| format!("Budget  shared with {id}"),
        );
        section(&mut rows, title);
        if budget["cap"].is_u64() {
            let [done, open, empty] = meter(budget, width.min(32).into());
            rows.push(Row::parts(vec![
                part(done, Role::Accent),
                part(open, Role::Accent),
                part(empty, Role::Faint),
            ]));
        }
        let deadline = budget["deadline"]
            .as_str()
            .map(|value| format!(" Deadline {}.", time.deadline(value)))
            .unwrap_or_default();
        rows.push(Row::plain(format!(
            "{}.{deadline}",
            budget_summary(budget, BudgetFormat::Task)
        )));
    }
    if let Some(root) = task.budget_root() {
        rows.push(Row::muted(format!(
            "Passes here count against the budget of {root}."
        )));
    }
    if !progress.is_empty() || !budget.is_null() {
        if !progress.is_empty() {
            section(&mut rows, "Passes in progress  on this task");
        }
        for pass in progress {
            let reservation = task
                .questions
                .iter()
                .find(|event| event["type"] == "flow_pass_reserve" && event["key"] == pass["key"]);
            let suffix = reservation
                .map(|event| {
                    format!(
                        "  {} · {}",
                        actor(crate::tui::app::event_author(event)),
                        age(&event["recorded_at"], now)
                    )
                })
                .unwrap_or_default();
            rows.push(Row::parts(vec![
                bold(text(&pass["key"])),
                part(format!("  {}", text(&pass["assignment"])), Role::Text),
                part(suffix, Role::Muted),
            ]));
        }
        if let Some(open) = budget["open"].as_u64() {
            let below = open.saturating_sub(progress.len() as u64);
            let lead = if progress.is_empty() {
                "No passes in progress on this task. "
            } else {
                ""
            };
            let hint = match (below, task.budget_root()) {
                (0, _) | (_, Some(_)) => String::new(),
                (1, None) => "1 pass below this task counts against the budget.".into(),
                (_, None) => format!("{below} passes below this task count against the budget."),
            };
            if !lead.is_empty() || !hint.is_empty() {
                rows.push(Row::muted(format!("{lead}{hint}").trim_end()));
            }
        }
    }

    let finished = task
        .questions
        .iter()
        .filter(|event| event["type"] == "flow_pass_finish")
        .collect::<Vec<_>>();
    if !finished.is_empty() || status["state"] == "closed" {
        section(&mut rows, "Finished passes  newest first");
        if finished.is_empty() {
            rows.push(Row::muted("No finished passes."));
        }
        for event in finished {
            let age = age(&event["recorded_at"], now);
            let key = text(&event["key"]);
            let offset = 10.max(key.width() + 2);
            let end = usize::from(width).min(98);
            let room = end.saturating_sub(offset + age.width() + 2);
            let assignment = tree::summary_line(text(&event["assignment"]), room as u16);
            rows.push(Row::parts(vec![
                bold(key),
                part(
                    format!(
                        "{}{assignment}{}",
                        " ".repeat(offset - key.width()),
                        " ".repeat(room - assignment.width() + 2)
                    ),
                    Role::Text,
                ),
                part(age, Role::Muted),
            ]));
            rows.push(Row::parts(vec![
                part(" ".repeat(offset), Role::Muted),
                by(actor(crate::tui::app::event_author(event))),
                part(format!(" {}", text(&event["outcome"])), Role::Muted),
            ]));
        }
    }
    if let Some(entry) = task.page_entry() {
        rows.push(Row::entry(entry, &mut 0));
    }
    rows
}

pub(super) fn file_kind(row: &Value) -> &'static str {
    if row["source"] == "stored" {
        "stored"
    } else if row["url"].is_string() {
        "link"
    } else {
        "path"
    }
}

fn file_rows(
    files: &[Value],
    selected: usize,
    width: u16,
    show_owner: bool,
    now: Timestamp,
) -> Vec<Row> {
    let mut rows = Vec::new();
    let owner_width = files
        .iter()
        .map(|row| row["task_id"].as_str().unwrap_or("project").width())
        .max()
        .unwrap_or(0);
    let name_width = usize::from(width).saturating_sub(48).min(28);
    for (index, file) in files.iter().enumerate() {
        let by = format!(
            "{} · {}",
            actor(&file["author"]),
            age(&file["recorded_at"], now)
        );
        let name = text(&file["name"]);
        let kind = file_kind(file);
        let size = file_size(file);
        let location = if size.is_empty() {
            file_location(file)
        } else {
            &size
        };
        let owner = file["task_id"].as_str().unwrap_or("project");
        let context = if show_owner {
            format!("{owner:owner_width$}  {kind:<6} ")
        } else {
            format!("{kind:<7}")
        };
        let available = usize::from(width).saturating_sub(by.width() + context.width() + 6);

        let name = tree::summary_line(name, name_width as u16);
        let room = available.saturating_sub(name_width);
        let location = tree::summary_line(location, room as u16);
        rows.push(Row {
            index: Some(index),
            wrap: false,
            indent: 2,
            ..Row::parts(vec![
                part(
                    format!(
                        "{name}{}  ",
                        " ".repeat(name_width.saturating_sub(name.width()))
                    ),
                    Role::Text,
                ),
                part(
                    format!(
                        "{context}{location}{}  {by}",
                        " ".repeat(room.saturating_sub(location.width()))
                    ),
                    Role::Muted,
                ),
            ])
        });
        if index == selected {
            let parts = &mut rows.last_mut().unwrap().parts;
            let prefix = if !show_owner && owner != "project" {
                format!("\n  on {owner} · ")
            } else {
                "\n  ".into()
            };
            if kind == "stored" {
                let count = file["version_count"].as_u64().unwrap_or(1);
                parts.extend([
                    part(
                        format!("{prefix}{}", crate::vocabulary::counted(count, "revision")),
                        Role::Accent,
                    ),
                    part(" · ", Role::Muted),
                    bold("s"),
                    part(" save a copy", Role::Muted),
                ]);
            } else {
                parts.push(part(
                    format!("{prefix}{}", file_location(file)),
                    Role::Muted,
                ));
            }
        }
    }
    if rows.is_empty() {
        rows.push(Row::muted("No files yet."));
    }
    rows
}

pub(super) fn project_files(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let selected = app.loc.index;
    let mut rows = file_rows(
        &app.rows,
        selected,
        area.width.saturating_sub(4),
        frame.area().width >= 100,
        now,
    );
    if let Some(row) = rows.get_mut(selected) {
        let preview = app.selected_preview();
        if let Some(error) = preview["error"].as_str() {
            row.parts.truncate(2);
            row.parts.push(part(format!("\n  {error}"), Role::Failure));
        } else if let Some(title) = preview["title"].as_str() {
            row.parts.push(part(format!(" · {title}"), Role::Muted));
        }
    }
    for (index, y) in workspace::window(rows.len(), selected, area.height, |i| {
        1 + u16::from(i == selected)
    }) {
        let mut cell = workspace::columns(workspace::below(area, y), 3, area.width);
        cell.height = cell.height.min(1 + u16::from(index == selected));
        let body = workspace::columns(cell, 1, cell.width);
        frame.render_widget(rows[index].paragraph(body.width, p), body);
        if !app.rows.is_empty() {
            p.select(frame.buffer_mut(), row_within(cell, 0), index == selected);
            hits.push((cell, Hit::Open(index)));
        }
    }
}

fn file_details(
    time: &crate::tui::time::LocalTime,
    row: &Value,
    details: bool,
    project: &str,
    now: Timestamp,
    width: u16,
) -> Vec<Row> {
    let versions = task_rows(&row["versions"]);
    let current = versions
        .iter()
        .find(|version| version["revision"] == row["revision"]);
    let published = current.unwrap_or(row);
    let kind = match file_kind(row) {
        "stored" => "Stored file",
        "link" => "Link",
        _ => "Path",
    };
    let owner_id = row["task_id"].as_str().unwrap_or("project");
    let title = row["task_title"].as_str().unwrap_or("");
    let mut rows = vec![
        Row::muted(path(
            row,
            project,
            (!title.is_empty()).then_some(title),
            width,
        )),
        Row::heading(text(&row["name"])),
        Row::muted(format!(
            "{kind}{} · updated by {} {}",
            if row["size"].is_u64() {
                format!(" · {}", file_size(row))
            } else {
                String::new()
            },
            actor(&published["author"]),
            age(&published["recorded_at"], now)
        )),
        Row::plain(""),
        Row::parts(vec![
            part(format!("Owner       {owner_id}"), Role::Muted),
            part(format!(" {title}"), Role::Text),
        ]),
        Row::field("Kind", kind, Role::Muted),
    ];
    if row["size"].is_u64() {
        rows.push(Row::field("Size", file_size(row), Role::Text));
    } else {
        rows.push(Row::field("Location", file_location(row), Role::Muted));
    }
    let count = row["version_count"]
        .as_u64()
        .unwrap_or(versions.len() as u64)
        .max(versions.len() as u64);
    rows.push(Row::field("Revisions", count.to_string(), Role::Text));
    rows.push(Row::plain(""));
    rows.push(technical_details_hint());
    if details {
        if versions.is_empty() {
            rows.push(Row::muted(
                time.exact_with_utc(text(&published["recorded_at"])),
            ));
        }
        for version in versions {
            let number = &version["revision"];
            let digest = version["sha256"]
                .as_str()
                .map(|value| {
                    let digest = tree::summary_line(value, SHORT_DIGEST_LENGTH + 1);
                    format!(" · sha256 {digest}")
                })
                .unwrap_or_default();
            rows.push(Row::muted(format!(
                "  revision {number}{digest} · {} · {}",
                time.exact_with_utc(text(&version["recorded_at"])),
                actor(&version["author"])
            )));
        }
        if row["more"] == true {
            rows.push(Row::muted(
                "Older revisions are available over MCP or the CLI.",
            ));
        }
    }
    rows
}

fn log(task: &Inspector, time: &super::super::time::LocalTime) -> Vec<Row> {
    let mut rows = Vec::new();
    for (index, event) in task.questions.iter().enumerate() {
        if index != 0 {
            rows.push(Row::plain(""));
        }
        let instant = event["recorded_at"]
            .as_str()
            .unwrap_or(text(&event["recorded_date"]));
        rows.push(Row {
            index: Some(index),
            ..Row::heading(format!(
                "{}  {}",
                time.clock(instant),
                actor(crate::tui::app::event_author(event))
            ))
        });
        rows.push(Row::plain(text(&event["text"])));
        if let Some(name) = event["artifact"]["name"].as_str() {
            rows.push(Row::muted(format!("Pinned file  {name}")));
        }
    }
    if rows.is_empty() {
        rows.push(Row::muted("No log entries yet."));
    }
    if let Some(entry) = task.page_entry() {
        rows.push(Row::entry(entry, &mut task.questions.len()));
    }
    rows
}

struct Column<'a> {
    area: Rect,
    rows: &'a [Row],
}

struct LaidOutRow {
    paragraph: Paragraph<'static>,
    start: usize,
    height: usize,
    index: Option<usize>,
    inset: u16,
}

impl Column<'_> {
    fn layout(&self, p: &DrawContext<'_>) -> Vec<LaidOutRow> {
        let mut start = 0;
        self.rows
            .iter()
            .map(|row| {
                let inset = row.indent;
                let width = self.area.width.saturating_sub(inset).max(1);
                let paragraph = row.paragraph(width, p);
                let height = paragraph.line_count(width).max(1);
                let laid_out = LaidOutRow {
                    paragraph,
                    start,
                    height,
                    index: row.index,
                    inset,
                };
                start += height;
                laid_out
            })
            .collect()
    }

    fn draw(
        &self,
        frame: &mut Frame,
        p: &DrawContext<'_>,
        hits: &mut Hits,
        rows: Vec<LaidOutRow>,
        top: usize,
        selected: Option<usize>,
    ) {
        for row in rows {
            let first = row.start.max(top);
            let last = (row.start + row.height).min(top + usize::from(self.area.height));
            if first >= last {
                continue;
            }
            let rect = row_within(self.area, (first - top) as u16);
            let text = Rect::new(
                rect.x + row.inset,
                rect.y,
                rect.width.saturating_sub(row.inset),
                (last - first) as u16,
            );
            frame.render_widget(row.paragraph.scroll(((first - row.start) as u16, 0)), text);
            if let Some(index) = row.index {
                let rect = Rect::new(text.x - 1, text.y, text.width + 1, 1);
                p.select(
                    frame.buffer_mut(),
                    rect,
                    Some(index) == selected && first == row.start,
                );
                hits.push((
                    Rect {
                        height: text.height,
                        ..rect
                    },
                    Hit::InspectorIndex(index),
                ));
            }
        }
    }
}

fn draw_scrolling(
    frame: &mut Frame,
    columns: &[Column<'_>],
    task: &mut Inspector,
    hits: &mut Hits,
    p: &DrawContext<'_>,
) -> Option<Vec<String>> {
    let layouts = columns
        .iter()
        .map(|column| column.layout(p))
        .collect::<Vec<_>>();
    let column_max = |column: &Column<'_>, rows: &[LaidOutRow]| {
        rows.last().map_or(0, |row| {
            (row.start + row.height).saturating_sub(usize::from(column.area.height))
        })
    };
    let max_scroll = columns
        .iter()
        .zip(&layouts)
        .map(|(column, rows)| column_max(column, rows))
        .max()
        .unwrap_or(0);
    let selected = (task.tab != TaskTab::Work || task.work_selected).then_some(task.index);
    let mut top = usize::from(task.scroll).min(max_scroll);
    if std::mem::take(&mut task.restore_scroll)
        && let Some((index, offset)) = task.scroll_row
        && let Some(row) = layouts.iter().flatten().find(|r| r.index == Some(index))
    {
        top = row.start.saturating_add_signed(offset).min(max_scroll);
    }
    if task.reveal {
        if let Some((column, row, limit)) =
            columns.iter().zip(&layouts).find_map(|(column, rows)| {
                let row = rows
                    .iter()
                    .find(|row| row.index.is_some() && row.index == selected)?;
                Some((column, row, column_max(column, rows)))
            })
        {
            let height = usize::from(column.area.height);
            top = top.min(row.start).min(limit).max(
                (row.start + 1 + usize::from(task.tab == TaskTab::Work))
                    .saturating_sub(height)
                    .min(limit),
            );
        }
        task.reveal = false;
    }
    task.scroll_row = layouts
        .iter()
        .zip(columns)
        .flat_map(|(rows, column)| {
            let bottom = top + usize::from(column.area.height);
            rows.iter().take_while(move |row| row.start < bottom)
        })
        .filter(|row| row.index.is_some() && row.start + row.height > top)
        .min_by_key(|row| (row.index != selected, row.start))
        .and_then(|row| {
            row.index
                .map(|index| (index, top as isize - row.start as isize))
        });
    task.scroll = top.min(u16::MAX as usize) as u16;
    let hidden = (top < max_scroll).then(|| {
        let mut titles = Vec::new();
        for (column, layout) in columns.iter().zip(&layouts) {
            let mut section = None;
            for (row, placed) in column.rows.iter().zip(layout) {
                if row.section.is_some() {
                    section = row.section.as_ref();
                }
                if placed.start + placed.height > top + usize::from(column.area.height)
                    && row.parts.iter().any(|part| !part.0.is_empty())
                    && let Some(name) = section
                    && titles.last() != Some(name)
                {
                    titles.push(name.clone());
                }
            }
        }
        titles
    });
    for (column, rows) in columns.iter().zip(layouts) {
        column.draw(frame, p, hits, rows, top, selected);
    }
    hidden
}

fn footer_row(area: &mut Rect) -> Rect {
    let y = area.height.saturating_sub(1);
    let row = row_within(*area, y);
    area.height = y;
    row
}

pub(super) fn render(
    frame: &mut Frame,
    app: &mut App,
    outer: Rect,
    hits: &mut Hits,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let inline_remove = app.top_layer() == Layer::RemoveLink && !app.has_layer(Layer::Actions);
    let paging = app.task_page_pending();
    let discarding = app.top_layer() == super::Layer::Discard;
    let panel_focused = app.top_layer() == super::Layer::Form;
    let project = app
        .inspector
        .as_ref()
        .map(|task| app.label(&task.project).to_owned())
        .expect("task layer");
    let Some(task) = &mut app.inspector else {
        return;
    };
    let mut area = workspace::below(outer.inner(Margin::new(HORIZONTAL_MARGIN, 0)), 1);
    let history = History::measure(
        task_rows(&task.work["history"]["events"]),
        &task.record,
        now,
    );
    let wide = outer.width >= TWO_COLUMNS;

    if area.is_empty() {
        return;
    }
    if let Some(file) = &mut task.file {
        let rows = file_details(
            &app.time,
            &file.row,
            file.details,
            &project,
            now,
            area.width,
        );
        draw_file(frame, area, &rows, &mut file.scroll, p);
        return;
    }
    if let super::Mode::Form(form) = &app.mode
        && form.is_write(super::TaskWrite::Status)
        && area.height < 12
    {
        hits.clear();
        super::task_write::status_panel(frame, form, area, hits, p, panel_focused);
        return;
    }
    head(frame, &mut area, task, &project, p, now);
    take_rows(&mut area, 1);
    let labels = task
        .tabs()
        .into_iter()
        .map(|tab| (tab, task.tab_label(tab)))
        .collect::<Vec<_>>();
    let mut tabs = Vec::new();
    let mut used = 0;
    for (tab, name) in &labels {
        let width = name.width() + 3;
        if used + width.saturating_sub(1) > usize::from(area.width) && !tabs.is_empty() {
            tab_buttons(3, frame, take_rows(&mut area, 1), &tabs, hits, p);
            tabs.clear();
            used = 0;
        }
        used += width;
        tabs.push((
            name.as_str(),
            Hit::Inspector(InspectorAction::Tab(*tab)),
            *tab == task.tab,
        ));
    }
    tab_buttons(3, frame, take_rows(&mut area, 1), &tabs, hits, p);
    let rule = "─".repeat(usize::from(area.width));
    write(
        frame,
        take_rows(&mut area, 1),
        Row::parts(vec![part(rule, Role::Faint)]),
        p,
    );
    let status_panel = if let super::Mode::Form(form) = &app.mode
        && form.is_write(super::TaskWrite::Status)
    {
        hits.clear();
        if discarding {
            write(
                frame,
                row_within(area, 0),
                Row::parts(vec![part("Discard changes?", Role::Attention)]),
                p,
            );
        }
        let height = super::task_write::status_panel(frame, form, area, hits, p, panel_focused);
        take_rows(&mut area, height);
        true
    } else {
        false
    };
    if !task.error.is_empty() {
        let text = format!("{} Press r to retry.", task.error);
        let row = Row::parts(vec![part(text, Role::Failure)]);
        let lines = row
            .paragraph(area.width.max(1), p)
            .line_count(area.width.max(1)) as u16;
        write(frame, take_rows(&mut area, lines), row, p);
    }
    take_rows(&mut area, 1);
    if area.is_empty() {
        return;
    }
    if let Some(details) = &task.event_detail {
        let value = match details {
            InspectorDetail::Text(text) => text.clone(),
            InspectorDetail::History(event) => history_details(event, &app.time, now),
        };
        let body = Paragraph::new(clean(&value)).wrap(Wrap { trim: false });
        let max = body
            .line_count(area.width)
            .saturating_sub(usize::from(area.height));
        task.detail_scroll = task.detail_scroll.min(max as u16);
        frame.render_widget(body.scroll((task.detail_scroll, 0)), area);
        return;
    }
    if !task.loaded {
        if task.error.is_empty() {
            write(frame, row_within(area, 0), Row::muted("Loading task…"), p);
        }
        return;
    }
    if task.tab == TaskTab::Work {
        let mut ignored_hits = Vec::new();
        let hits = if status_panel {
            &mut ignored_hits
        } else {
            hits
        };
        let width = if wide {
            (u32::from(area.width) * 58 / 100) as u16
        } else {
            area.width
        };
        let (mut left, mut right) = work_columns(task, now, width, &history);
        if inline_remove
            && let Some(pos) = left.iter().position(|row| row.index == Some(task.index))
        {
            left.insert(pos + 1, Row::plain(""));
            task.reveal = true;
        }
        let mut last = footer_row(&mut area);
        let more = if wide {
            let split = area.width.saturating_sub(width + 2);
            let rule = Rect::new(area.x + split, area.y - 1, 1, area.height + 2);
            let mut side = workspace::columns(area, split + 2, width);
            if !right.is_empty() && side.height > 1 {
                let heading = right.remove(0);
                if let Some(first) = right.first_mut() {
                    first.section.clone_from(&heading.section);
                }
                write(frame, take_rows(&mut side, 1), heading, p);
            }
            let left_column = Column {
                area: Rect::new(area.x, area.y, split.saturating_sub(2), area.height),
                rows: &left,
            };
            if left_column
                .layout(p)
                .iter()
                .map(|r| r.height)
                .sum::<usize>()
                <= usize::from(area.height)
            {
                last = workspace::columns(last, split + 2, last.width);
            }
            for y in 0..rule.height {
                write(
                    frame,
                    row_within(rule, y),
                    Row::parts(vec![part("│", Role::Faint)]),
                    p,
                );
            }
            draw_scrolling(
                frame,
                &[
                    left_column,
                    Column {
                        area: side,
                        rows: &right,
                    },
                ],
                task,
                hits,
                p,
            )
        } else {
            if !left.is_empty() {
                left.push(Row::plain(""));
            }
            left.extend(right);
            draw_scrolling(frame, &[Column { area, rows: &left }], task, hits, p)
        };
        if paging {
            write(frame, last, Row::muted("Loading…"), p);
        } else if let Some(titles) = more {
            let message = if titles.is_empty() {
                "↓ more".into()
            } else {
                format!("↓ more: {}", titles.join(", "))
            };
            write(
                frame,
                last,
                Row {
                    wrap: false,
                    ..Row::muted(message)
                },
                p,
            );
        }
        return;
    }
    match task.tab {
        TaskTab::Files => {
            write(frame, footer_row(&mut area), Row::muted(FILES_NOTICE), p);
            if let Some(total) = task.tab_count(TaskTab::Files)
                && let Some(direct) = task.record["counts"]["artifacts"].as_u64()
                && total != direct
            {
                write(
                    frame,
                    take_rows(&mut area, 1),
                    Row::muted(format!("{total} in this branch · {direct} on this task")),
                    p,
                );
            }
        }
        TaskTab::Flow => {
            write(frame, footer_row(&mut area), Row::muted(FLOW_NOTICE), p);
        }
        _ => {}
    }
    if task.tab == TaskTab::Timeline {
        super::timeline::render_task(frame, app, area, hits, p, now);
        return;
    }
    let rows = match task.tab {
        TaskTab::Files => {
            let mut rows = file_rows(
                &task.questions,
                task.index,
                area.width.saturating_sub(2),
                frame.area().width >= 100,
                now,
            );
            if let Some(entry) = task.page_entry() {
                rows.push(Row::entry(entry, &mut task.questions.len()));
            }
            rows
        }
        TaskTab::Flow => flow(task, &app.time, now, area.width),
        TaskTab::Log => log(task, &app.time),
        TaskTab::Decisions => {
            let mut index = 0;
            if task.questions.is_empty() {
                vec![Row::muted("No decisions yet.")]
            } else {
                task.entries(now)
                    .into_iter()
                    .map(|entry| Row::entry(entry, &mut index))
                    .collect()
            }
        }
        TaskTab::Work | TaskTab::Timeline => unreachable!(),
    };
    let more = footer_row(&mut area);
    let hidden = draw_scrolling(frame, &[Column { area, rows: &rows }], task, hits, p);
    if paging {
        write(frame, more, Row::muted("Loading…"), p);
    } else if let Some(titles) = hidden {
        let message = if titles.is_empty() {
            "↓ more".into()
        } else {
            format!("↓ more: {}", titles.join(", "))
        };
        write(
            frame,
            more,
            Row {
                wrap: false,
                ..Row::muted(message)
            },
            p,
        );
    }
}

fn draw_file(frame: &mut Frame, area: Rect, rows: &[Row], scroll: &mut u16, p: &DrawContext<'_>) {
    let column = Column { area, rows };
    let layout = column.layout(p);
    let max = layout
        .last()
        .map_or(0, |row| row.start + row.height)
        .saturating_sub(usize::from(area.height));
    *scroll = (*scroll).min(max as u16);
    column.draw(
        frame,
        p,
        &mut Vec::new(),
        layout,
        usize::from(*scroll),
        None,
    );
}

pub(super) fn project_file(
    frame: &mut Frame,
    app: &mut App,
    outer: Rect,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let area = outer.inner(Margin::new(HORIZONTAL_MARGIN, 1));
    let row = &app.loc.owner;
    let project = app
        .loc
        .project
        .as_deref()
        .map(|project| app.label(project))
        .unwrap_or("");
    let rows = file_details(
        &app.time,
        row,
        row["show_details"] == true,
        project,
        now,
        area.width,
    );
    draw_file(frame, area, &rows, &mut app.scroll, p);
}
