use super::super::theme::{actor_role, id_role};
use super::widgets::{status_chip, tag_spans};
use super::workspace::{file_location, file_size};
use super::*;
use crate::tui::app::{
    ColumnAnchor, Inspector, InspectorAction, InspectorDetail, RevisionPosition, TaskTab,
    author_label, history_row, task_rows, task_text as text,
};
use crate::tui::bindings::{DETAILS, SAVE_COPY};
use crate::tui::service::TaskList;
use ratatui::layout::Margin;
use serde_json::Value;

const TWO_COLUMNS: u16 = 140;
const HORIZONTAL_MARGIN: u16 = 2;

const FLOW_NOTICE: &str = "Read-only here. Agents run flows over MCP or the CLI.";
const FILES_NOTICE: &str = "Read-only here. Agents store and link files over MCP or the CLI.";

/// Splits `value` into parts, painting every record identifier such as `BCN-T-3` as an Ident.
fn parts_with_ids(value: &str, role: Role) -> Vec<Part> {
    let is_id = |word: &str| {
        let mut pieces = word.trim_end_matches([',', '.', ':']).split('-');
        matches!(
            (pieces.next(), pieces.next(), pieces.next(), pieces.next()),
            (Some(project), Some(kind), Some(number), None)
                if !project.is_empty()
                    && project.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                    && !kind.is_empty()
                    && kind.chars().all(|c| c.is_ascii_uppercase())
                    && !number.is_empty()
                    && number.chars().all(|c| c.is_ascii_digit())
        )
    };
    let mut parts: Vec<Part> = Vec::new();
    for (index, word) in value.split(' ').enumerate() {
        let (word_role, word) = if is_id(word) {
            (Role::Ident, word.to_owned())
        } else {
            (role, word.to_owned())
        };
        let word = if index == 0 { word } else { format!(" {word}") };
        match parts.last_mut() {
            Some(Part(text, last, false)) if *last == word_role => text.push_str(&word),
            _ => parts.push(part(word, word_role)),
        }
    }
    parts
}
fn part(value: impl Into<String>, role: Role) -> Part {
    Part(value.into(), role, false)
}
fn bold(value: impl Into<String>) -> Part {
    Part(value.into(), Role::Text, true)
}
fn actor_part(who: impl Into<String>, author: &Value) -> Part {
    let (role, bold) = actor_role(author);
    Part(who.into(), role, bold)
}
fn id_part(value: impl Into<String>, record_type: &str) -> Part {
    let (role, bold) = id_role(record_type);
    Part(value.into(), role, bold)
}
struct Row {
    parts: Vec<Part>,
    section: Option<String>,
    index: Option<usize>,
    selection_limit: Option<u16>,
    wrap: bool,
    indent: u16,
    chip: Vec<Span<'static>>,
    continuation: bool,
    boxed: bool,
    mark: Option<Style>,
    /// Tag text drawn after the label; continuation lines start under it.
    hanging: Option<String>,
}

impl Row {
    fn parts(parts: Vec<Part>) -> Self {
        Self {
            parts,
            section: None,
            index: None,
            selection_limit: None,
            wrap: true,
            indent: 0,
            chip: Vec::new(),
            continuation: false,
            boxed: false,
            mark: None,
            hanging: None,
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

    fn tags(label: &str, tags: String) -> Self {
        let mut row = Self::parts(vec![part(format!("{label:<12} "), Role::Muted)]);
        row.hanging = Some(tags);
        row
    }

    fn work_entry(label: Part, metadata: String, body: &str, width: u16) -> Self {
        let indent = 1 + widgets::record_indent(width);
        let body_width = width.saturating_sub(indent).max(1);
        let body = clean(body).replace('\t', " ");
        let mut lines = String::new();
        if !body.is_empty() {
            let prefix = format!("\n{}", " ".repeat(usize::from(indent)));
            for range in crate::tui::form::visual_lines(&body, body_width) {
                lines.push_str(&prefix);
                lines.push_str(&body[range]);
            }
        }
        Self::parts(vec![
            label,
            part(metadata, Role::Muted),
            part(lines, Role::Text),
        ])
    }

    fn note(note: &Value, now: Timestamp, width: u16) -> Self {
        let narrow = widgets::record_indent(width) == 1;
        let age = crate::tui::time::relative_age(text(&note["recorded_at"]), now, narrow);
        let author = &note["author"];
        let room = width.saturating_sub(age.width() as u16 + 4);
        let name = widgets::summary_line(&author_label(author), room);
        let gap = if narrow {
            widgets::SEPARATOR.to_owned()
        } else {
            " ".repeat(usize::from(width).saturating_sub(1 + name.width() + age.width()))
        };
        let mut body = text(note["note"].get("text").unwrap_or(&note["text"]));
        let preview;
        if note["truncated"] == true {
            let prefix = body
                .rsplit_once(char::is_whitespace)
                .map(|(prefix, _)| prefix.trim_end())
                .filter(|prefix| !prefix.is_empty())
                .unwrap_or(body);
            preview = format!("{}…", prefix.trim_end_matches('…'));
            body = &preview;
        }
        Self::work_entry(
            actor_part(format!(" {name}"), author),
            format!("{gap}{age}"),
            body,
            width,
        )
    }

    fn link(link: &Value, owner: &Value, width: u16) -> Self {
        let peer = &link["peer"];
        let id = peer["id"].as_str().expect("link peer");
        let relation = crate::tui::form::link_relation(&link["edge"], owner);
        let separator = if 1 + id.width() + widgets::SEPARATOR.width() + relation.width()
            <= usize::from(width)
        {
            widgets::SEPARATOR
        } else {
            "\n "
        };
        Self::work_entry(
            Part(format!(" {id}"), id_role(text(&peer["type"])).0, true),
            format!("{separator}{relation}"),
            peer["title"].as_str().expect("link peer title"),
            width,
        )
    }

    fn hanging_field(&self, value: &str, width: u16, p: &DrawContext<'_>) -> Paragraph<'static> {
        let [Part(label, label_role, _)] = self.parts.as_slice() else {
            unreachable!("a hanging row's only part is its label")
        };
        let indent = label.width();
        let value_width = usize::from(width).saturating_sub(indent).max(1);
        let lines = super::help_label_lines(&clean(value), value_width)
            .into_iter()
            .enumerate()
            .map(|(index, text)| {
                let lead = if index == 0 {
                    label.clone()
                } else {
                    " ".repeat(indent)
                };
                let mut spans = vec![styled(lead, p.style(*label_role))];
                spans.extend(tag_spans(&text, p));
                Line::from(spans)
            })
            .collect::<Vec<_>>();
        Paragraph::new(lines)
    }

    fn more(index: usize, loading: bool) -> Self {
        Self {
            index: Some(index),
            continuation: true,
            ..Self::parts(vec![part(
                crate::tui::picker::ListPage::continuation_label(loading),
                Role::Accent,
            )])
        }
    }

    fn decision(task: &Value, work: Option<(&Value, Timestamp)>, p: &Palette) -> Self {
        let mut row = Self::parts(vec![
            part(format!("{:<9} ", task_label(task)), Role::Needs),
            part(text(&task["title"]), Role::Text),
        ]);
        let (label, role) = if let Some((owner, now)) = work {
            if task["parent"] != owner["id"] {
                let parent = task["parent_title"]
                    .as_str()
                    .unwrap_or(text(&task["parent"]));
                row.parts.push(part(format!(" for {parent}"), Role::Muted));
            }
            (age(&task["created_at"], now), Role::Muted)
        } else if task["resolution"] == "answered" {
            ("✓ Answered".into(), Role::Success)
        } else {
            ("? Open".into(), Role::Needs)
        };
        row.chip.push(styled(label, p.style(role)));
        row.wrap = false;
        row
    }

    fn subtask(task: &Value, app: &App, animated: &mut bool, p: &Palette) -> Self {
        let (mark, style) =
            workspace::flow_mark(app, animated, p, crate::presentation::flow_state(task));
        let mut row = Self::parts(vec![
            id_part(format!("{:<9} ", task_label(task)), text(&task["type"])),
            part(format!("{mark} "), Role::Muted),
            part(
                text(&task["title"]),
                if task["status"] == "closed" {
                    Role::Muted
                } else {
                    Role::Text
                },
            ),
        ]);
        row.mark = Some(style);
        if let Some(status) = crate::presentation::display_status(task) {
            row.chip = workspace::status_spans(app, animated, p, status, false, false);
        }
        row.wrap = false;
        row
    }

    fn paragraph(&self, width: u16, p: &DrawContext<'_>) -> Paragraph<'static> {
        if let Some(value) = &self.hanging {
            return self.hanging_field(value, width, p);
        }
        let mut lines = vec![Line::default()];
        let limit = if !self.chip.is_empty() {
            width.saturating_sub(if self.chip.len() > 1 { 16 } else { 14 })
        } else {
            width
        };
        for (index, Part(value, role, strong)) in self.parts.iter().enumerate() {
            let base = if index == 1 {
                self.mark.unwrap_or_else(|| p.style(*role))
            } else {
                p.style(*role)
            };
            let style = if *strong { base.bold() } else { base };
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
                    widgets::summary_line(s, limit.saturating_sub(line.width() as u16))
                };
                line.push_span(styled(value, style));
            }
        }
        if !self.chip.is_empty()
            && let Some(line) = lines.first_mut()
        {
            line.push_span(Span::raw(
                " ".repeat(usize::from(limit + 1).saturating_sub(line.width())),
            ));
            line.spans.extend_from_slice(&self.chip);
        }
        let paragraph = Paragraph::new(lines);
        if self.wrap {
            paragraph.wrap(Wrap { trim: false })
        } else {
            paragraph
        }
    }
}

fn age(value: &Value, now: Timestamp) -> String {
    super::super::time::relative(text(value), now)
}

fn section(rows: &mut Vec<Row>, label: impl Into<String>) -> &mut Row {
    if !rows.is_empty() {
        rows.push(Row::plain(""));
    }
    let label = label.into();
    let (name, caption) = label.split_once("  ").unwrap_or((&label, ""));
    let mut row = Row::heading(name);
    row.wrap = false;
    row.section = Some(name.into());
    if !caption.is_empty() {
        row.parts.push(part(format!("  {caption}"), Role::Muted));
    }
    rows.push(row);
    rows.last_mut().unwrap()
}

fn path(record: &Value, project: &str, tail: Option<&str>, width: u16) -> String {
    let mut ancestors = task_rows(&record["ancestors"])
        .iter()
        .map(|row| text(&row["title"]))
        .collect::<Vec<_>>();
    ancestors.extend(tail);
    overview::fit_path(record, Some(project), &ancestors, width)
}

fn write(frame: &mut Frame, area: Rect, row: Row, p: &DrawContext<'_>) {
    if !area.is_empty() {
        frame.render_widget(row.paragraph(area.width, p), area);
    }
}

#[derive(Default)]
struct Summary {
    next: bool,
    description: bool,
    assignee: bool,
}

fn head(
    frame: &mut Frame,
    area: &mut Rect,
    task: &Inspector,
    project: &str,
    p: &DrawContext<'_>,
    now: Timestamp,
) -> Summary {
    let record = &task.record;
    let mut summary = Summary::default();
    let compact = area.height <= MIN_ROWS;
    if !compact {
        let breadcrumb = path(record, project, None, area.width);
        write(
            frame,
            take_rows(area, 1),
            Row::parts(vec![part(breadcrumb, Role::Ident)]),
            p,
        );
    }
    let status = crate::presentation::display_status(record).unwrap_or("");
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
    if compact {
        return summary;
    }
    let record_type = text(&record["type"]);
    let mut segments: Vec<Vec<Part>> = Vec::new();
    if is_short(frame.area()) || task_label(record).width() > 18 {
        segments.push(vec![part(task_label(record), Role::Muted)]);
    }
    let kind = crate::presentation::kind_label(record_type);
    if !kind.is_empty() {
        segments.push(vec![id_part(kind, record_type)]);
    }
    if record["needs_input"] == true {
        segments.push(vec![part("• Needs input", Role::Needs)]);
    }
    let source = if let Some(disposition) = record["disposition"].as_str() {
        let label = if record["archived"] == true {
            "Archived as"
        } else {
            "Closed as"
        };
        segments.push(vec![part(format!("{label} {disposition}"), Role::Muted)]);
        if record["archived"] == true {
            let archive = &record["archive"];
            archive["author"]
                .is_object()
                .then_some((&archive["author"], &archive["recorded_at"]))
        } else {
            task_rows(&task.work["history"]["events"])
                .iter()
                .find(|event| event["new_status"] == "closed")
                .map(|event| (crate::tui::app::event_author(event), &event["recorded_at"]))
        }
    } else if record["archived"] == true {
        segments.push(vec![part("Archived", Role::Muted)]);
        None
    } else if record["created_at"].is_string() {
        Some((&record["author"], &record["created_at"]))
    } else {
        None
    };
    if let Some((author, at)) = source {
        let verb = if record["disposition"].is_null() && frame.area().width >= WIDE_ROW_WIDTH {
            "created by "
        } else {
            "by "
        };
        segments.push(vec![
            part(verb, Role::Muted),
            actor_part(author_label(author), author),
            part(
                at.as_str()
                    .map_or_else(String::new, |_| format!(" {}", age(at, now))),
                Role::Muted,
            ),
        ]);
    }
    if let Some(assignee) = record["assignee"].as_str() {
        segments.push(vec![part(format!("Assignee {assignee}"), Role::Muted)]);
        summary.assignee = true;
    }
    let mut metadata = Vec::new();
    for (index, segment) in segments.into_iter().enumerate() {
        if index > 0 {
            metadata.push(part(SEPARATOR, Role::Muted));
        }
        metadata.extend(segment);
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
    summary.assignee &= row.height == identity_height;
    if task.tab == TaskTab::Work || area.height >= 24 {
        for (field, label, shown) in [
            ("next", "Next step", &mut summary.next),
            ("desc", "Description", &mut summary.description),
        ] {
            if let Some(value) = record[field].as_str().filter(|text| !text.is_empty()) {
                let widget =
                    Row::field(label, format!(" {value}"), Role::Text).paragraph(area.width, p);
                let height = widget.line_count(area.width) as u16;
                if height <= 2 && area.height >= height + 5 {
                    frame.render_widget(widget, take_rows(area, height));
                    *shown = true;
                }
            }
        }
    }
    summary
}

fn work(task: &Inspector, summary: &Summary) -> Vec<Row> {
    let record = &task.record;
    let mut rows = Vec::new();
    for (field, label, shown) in [
        ("next", "Next step", summary.next),
        ("desc", "Description", summary.description),
    ] {
        if shown {
            continue;
        }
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
        ("tags", "Tags"),
        ("acceptance", "Acceptance"),
        ("severity", "Severity"),
        ("reason", "Reason"),
        ("evidence", "Evidence"),
        ("observed", "Observed"),
        ("expected", "Expected"),
        ("reproduction", "Reproduction"),
        ("location", "Location"),
    ]
    .into_iter()
    .filter_map(|(key, label)| {
        if key == "tags" {
            let tags = crate::tui::app::tag_text(&record[key]);
            return (!tags.is_empty()).then(|| Row::tags(label, tags));
        }
        if key == "assignee" && summary.assignee {
            return None;
        }
        record[key]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(|value| {
                let value = if key == "severity" {
                    crate::tui::model::severity_label(value)
                } else {
                    value.to_owned()
                };
                Row::field(label, format!(" {value}"), Role::Text)
            })
    })
    .collect::<Vec<_>>();
    if !details.is_empty() || record["blocking"] == true {
        section(
            &mut rows,
            if record["severity"].is_string() || record["blocking"] == true {
                "Finding"
            } else {
                "Details"
            },
        );
        if let Some(blocking) = record["blocking"].as_bool() {
            rows.push(Row::field(
                "Blocking",
                if blocking { " Yes" } else { " No" }.to_owned(),
                Role::Attention,
            ));
        }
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
        "Technical details ({})\n{}{}\n{detail}",
        time.zone_name(now),
        time.exact_with_utc(event_time),
        super::timeline::status_keys(event)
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
        let actor = widgets::summary_line(&history.actor, width as u16);
        let gap = " ".repeat(width.saturating_sub(actor.width()) + 1);
        let mut parts = vec![
            actor_part(actor, crate::tui::app::event_author(event)),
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
                    part(before, status_role(old)),
                    part(" → ", Role::Muted),
                    part(after, status_role(new)),
                ]);
            } else {
                parts.push(part(history.action, status_role(new)));
            }
        } else {
            parts.extend(parts_with_ids(&history.action, Role::Muted));
        }
        parts.extend(parts_with_ids(
            &history.suffix.replace(['\n', '\t'], " "),
            Role::Muted,
        ));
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
    (left_width, width): (u16, u16),
    app: &App,
    p: &Palette,
    animated: &mut bool,
    summary: &Summary,
) -> (Vec<Row>, Vec<Row>) {
    let loading = app.task_page_list();
    let history = History::measure(
        task_rows(&task.work["history"]["events"]),
        &task.record,
        now,
    );
    use crate::tui::app::WorkSection;
    let mut left = work(task, summary);
    let mut right = Vec::new();
    let mut index = 0;
    for (kind, entries) in task.work_sections() {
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
            .filter(|entry| !matches!(entry, InspectorAction::More(..) | InspectorAction::Tab(_)))
            .count();
        let title = match kind {
            WorkSection::OpenDecisions => {
                let total = task.open_decisions();
                format!("Open decisions  {total} in this branch")
            }
            WorkSection::Subtasks
                if task.record["counts"]["child_total"]
                    .as_u64()
                    .is_some_and(|n| n > 0) =>
            {
                "Subtasks".into()
            }
            WorkSection::Subtasks if count > 0 => format!("Subtasks  {count}"),
            WorkSection::Subtasks => "Subtasks".into(),
            WorkSection::Links if count > 0 => format!(
                "Links  {}",
                task.record["counts"]["links"]
                    .as_u64()
                    .unwrap_or(count as u64)
            ),
            WorkSection::Links => "Links".into(),
            WorkSection::History => "History".into(),
            WorkSection::Notes => {
                if entries.is_empty() {
                    continue;
                }
                format!(
                    "Notes  {}",
                    task.record["counts"]["notes"]
                        .as_u64()
                        .unwrap_or(count as u64)
                )
            }
        };
        let heading = section(rows, title);
        if matches!(kind, WorkSection::Subtasks) {
            let progress = child_progress(&task.record["counts"]);
            if !progress.is_empty() {
                heading.parts.push(part("  ", Role::Muted));
                heading.parts.extend(progress);
            }
        }
        for (position, entry) in entries.into_iter().enumerate() {
            if position > 0 && matches!(entry, InspectorAction::Note(_) | InspectorAction::Link(_))
            {
                rows.push(Row::plain(""));
            }
            let mut row = match entry {
                InspectorAction::History(event) => history.row(&event, &task.record, now, width),
                InspectorAction::OpenPeer(child) => Row::subtask(&child, app, animated, p),
                InspectorAction::Decision(question) => {
                    Row::decision(&question, Some((&task.record, now)), p)
                }
                InspectorAction::Tab(TaskTab::Decisions) => Row::parts(vec![part(
                    format!("{} more in Decisions", task.open_decisions() - count as u64),
                    Role::Accent,
                )]),
                InspectorAction::More(list, _) => Row::more(index, loading == Some(list)),
                InspectorAction::Note(note) => Row::note(&note, now, left_width),
                InspectorAction::Link(edge) => Row::link(&edge, &task.record["id"], left_width),
                _ => unreachable!("work section"),
            };
            row.index = Some(index);
            index += 1;
            rows.push(row);
        }
    }
    if let Some(heading) = right.first_mut() {
        heading.parts.push(part("  ", Role::Muted));
        heading.parts.extend(technical_details_hint().parts);
        heading.parts.push(part(
            format!("  {}", app.time.label(now, width)),
            Role::Muted,
        ));
    }
    (left, right)
}

fn technical_details_hint() -> Row {
    Row::parts(vec![
        bold(DETAILS.chord()),
        part(format!(" {}", DETAILS.label()), Role::Muted),
    ])
}

const FLOW_TIMELINE_HEADING: &str = "Flow timeline";
const ROUND_COLUMN_WIDTH: usize = 4;
const CLOCK_COLUMNS: usize = 5;
const MAX_TAG_COLUMNS: usize = 15;

/// Packs `facts` into rows joined by ` · `, breaking only between facts; a fact wider than a row wraps by word.
fn break_between_facts(facts: &[String], width: usize) -> Vec<Row> {
    let mut lines: Vec<String> = Vec::new();
    for fact in facts {
        match lines.last_mut() {
            Some(line) if line.width() + SEPARATOR.width() + fact.width() <= width => {
                line.push_str(SEPARATOR);
                line.push_str(fact);
            }
            _ => lines.push(fact.clone()),
        }
    }
    lines.into_iter().map(Row::muted).collect()
}

fn flow(
    app: &App,
    (p, animated_on_screen): (&Palette, &mut bool),
    task: &Inspector,
    now: Timestamp,
    width: u16,
    loading: Option<TaskList>,
) -> Vec<Row> {
    let time = &app.time;
    let status = &task.flow;
    let flow_state = text(&status["state"]);
    let (state, role) = workspace::flow_badge(flow_state);
    if state.is_empty() {
        return vec![];
    }
    let (_, word) = state.split_once(' ').expect("flow badge glyph and word");
    let (glyph, style) = workspace::flow_mark(app, animated_on_screen, p, flow_state);
    let budget = &status["budget"];
    let progress = task_rows(&status["open_passes"]);
    let mut title = vec![
        part("STATE: ", Role::Muted),
        part(glyph, role),
        part(format!(" {word}"), role),
        part(
            format!(" ({})", chrome::revision_label(&status["revision"])),
            Role::Muted,
        ),
    ];
    if let Some(rounds) = BudgetRounds::of(budget) {
        if rounds.has_meter() {
            let [done, open, empty] = meter(budget, BUDGET_METER_CELLS);
            title.extend([
                part(" [", Role::Muted),
                part(done, Role::Success),
                part(open, Role::Progress),
                part(empty, Role::Guide),
                part("]", Role::Muted),
            ]);
        }
        let used = rounds.used.to_string();
        let suffix = match rounds.cap {
            Some(cap) => format!("/{cap} rounds"),
            None => crate::presentation::counted(rounds.used, "round").split_off(used.len()),
        };
        title.extend([
            part(" ", Role::Muted),
            Part(used, Role::Text, true),
            part(suffix, Role::Muted),
        ]);
    }
    let mut rows = vec![Row {
        mark: Some(style),
        ..Row::parts(title)
    }];
    if let Some(reason) = status["wait"]["reason"].as_str() {
        let key = text(&status["wait"]["key"]);
        let wait = if key.is_empty() {
            format!("WAIT: {reason}")
        } else {
            format!("WAIT [{key}]: {reason}")
        };
        rows.push(Row::parts(vec![part(wait, Role::Needs)]));
    }
    for (field, label) in [
        ("checkpoint", "CHECKPOINT"),
        ("next", "NEXT"),
        ("outcome", "OUTCOME"),
    ] {
        if let Some(value) = status[field].as_str() {
            rows.push(Row::muted(format!("{label}: {value}")));
        }
    }
    let mut facts = vec![format!("{} open passes", progress.len())];
    if let Some(root) = task.budget_root() {
        facts.push(format!("Budget shared with {root}"));
    }
    if budget["used"].is_u64() {
        facts.push(format!("shared budget: {}", budget_summary(budget)));
        if let Some(deadline) = budget["deadline"].as_str() {
            facts.push(format!("Deadline {}", time.deadline(deadline)));
        }
        let below = budget["open"]
            .as_u64()
            .unwrap_or(0)
            .saturating_sub(progress.len() as u64);
        if below > 0 && task.budget_root().is_none() {
            facts.push(format!(
                "{} below this task",
                crate::presentation::counted(below, "pass")
            ));
        }
    }
    rows.extend(break_between_facts(
        &facts,
        usize::from(width.saturating_sub(2)),
    ));
    for row in &mut rows {
        row.boxed = true;
    }
    let border = "─".repeat(usize::from(width.saturating_sub(2)));
    rows.insert(
        0,
        Row::parts(vec![part(format!("┌{border}┐"), Role::Faint)]),
    );
    rows.push(Row::parts(vec![part(format!("└{border}┘"), Role::Faint)]));
    let events = &task.questions;
    let suffix = if task.next.is_null() { "" } else { "+" };
    section(
        &mut rows,
        format!(
            "{FLOW_TIMELINE_HEADING}  {}{suffix}  ·  {}",
            events.len(),
            time.label(now, width)
        ),
    );
    let latest_wait = events
        .iter()
        .position(|event| event["type"] == "flow_await");
    let tags = events
        .iter()
        .enumerate()
        .map(|(index, event)| {
            let kind = text(&event["type"]);
            let key = event["key"]
                .as_str()
                .or(event["wait_key"].as_str())
                .unwrap_or("");
            let live = kind == "flow_pass_reserve"
                && progress
                    .iter()
                    .any(|pass| pass["key"] == key && pass["round"] == event["round"]);
            let wait = Some(index) == latest_wait
                && status["state"] == "waiting"
                && event["wait_key"] == status["wait"]["key"];
            if live {
                "[LIVE]"
            } else if wait {
                "[WAIT]"
            } else if event["checkpoint"].is_string() {
                "[CHECKPOINT]"
            } else {
                match kind {
                    "flow_start" => "[STARTED]",
                    "flow_pass_reserve" => crate::tui::theme::FLOW_TAG_PASS_STARTED,
                    "flow_pass_finish" => crate::tui::theme::FLOW_TAG_PASS_FINISHED,
                    "flow_await" => "[WAITED]",
                    "flow_resume" => "[RESUMED]",
                    "flow_pause" => "[PAUSED]",
                    "flow_close" => "[CLOSED]",
                    _ => "[EVENT]",
                }
            }
        })
        .collect::<Vec<_>>();
    let tag_width = tags
        .iter()
        .map(|tag| tag.width())
        .max()
        .unwrap_or(0)
        .min(MAX_TAG_COLUMNS);
    let round_width = if events.iter().any(|event| event["round"].is_u64()) {
        ROUND_COLUMN_WIDTH
    } else {
        0
    };
    for (index, event) in events.iter().enumerate().rev() {
        let kind = text(&event["type"]);
        let key = event["key"]
            .as_str()
            .or(event["wait_key"].as_str())
            .unwrap_or("");
        let tag = tags[index];
        let round = event["round"]
            .as_u64()
            .map_or_else(String::new, |r| format!("R{r}"));
        let clock = event["recorded_at"]
            .as_str()
            .map_or_else(String::new, |at| time.clock(at));
        let value = [
            "assignment",
            "reason",
            "result",
            "checkpoint",
            "outcome",
            "next",
        ]
        .iter()
        .find_map(|field| event[*field].as_str())
        .unwrap_or_else(|| crate::presentation::event_label(kind));
        let lead = format!("{round:<round_width$}");
        let clock = format!("{clock:<CLOCK_COLUMNS$} ");
        let tag = format!("{tag:<tag_width$} ");
        let prefix_width = lead.width() + clock.width() + tag.width();
        let key_width = (key.width() as u16).min(width / 3);
        let title_width = width.saturating_sub(prefix_width as u16 + key_width + 1);
        let label = widgets::summary_line(value, title_width);
        let gap = usize::from(width)
            .saturating_sub(prefix_width + label.width() + usize::from(key_width));
        let mut row = Row::parts(vec![
            part(lead, Role::Ident),
            part(clock, Role::Muted),
            part(tag.clone(), flow_tag_role(tags[index])),
            part(label, Role::Text),
            part(
                format!(
                    "{}{}",
                    " ".repeat(gap),
                    widgets::summary_line(key, key_width)
                ),
                Role::Muted,
            ),
        ]);
        row.wrap = false;
        row.index = Some(events.len() - 1 - index);
        rows.push(row);
    }
    for pass in progress.iter().filter(|pass| {
        !events.iter().any(|e| {
            e["type"] == "flow_pass_reserve"
                && e["key"] == pass["key"]
                && e["round"] == pass["round"]
        })
    }) {
        rows.push(Row::plain(format!(
            "[LIVE] {}  {}",
            text(&pass["key"]),
            text(&pass["assignment"])
        )));
    }
    if let Some(InspectorAction::More(list, _)) = task.page_entry() {
        rows.push(Row::more(events.len(), loading == Some(list)));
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

const DIGEST_HEX_DIGITS: usize = 8;
const MIN_FILE_NAME_COLUMNS: usize = 12;
const MAX_FILE_NAME_COLUMNS: usize = 28;

fn digest_label(digest: &str) -> String {
    format!(
        "sha256:{}",
        digest.chars().take(DIGEST_HEX_DIGITS).collect::<String>()
    )
}

fn file_owner(file: &Value) -> &str {
    file["task_id"].as_str().unwrap_or(PROJECT_OWNER)
}

pub(super) fn file_kind_label(file: &Value) -> &'static str {
    match file_kind(file) {
        "stored" => "stored",
        _ => "linked",
    }
}

/// Kind, revision, age and size of a file row, each as its own column.
type FileFacts = [String; 4];

fn fact_parts(file: &Value, now: Timestamp) -> FileFacts {
    [
        file_kind_label(file).to_owned(),
        super::chrome::revision_label(&file["revision"]),
        age(&file["recorded_at"], now),
        file_size(file),
    ]
}

/// Column widths of the file facts over all rows, so the columns align when a size is missing.
fn fact_widths(files: &[Value], now: Timestamp) -> [usize; 4] {
    let mut widths = [0; 4];
    for file in files {
        for (width, part) in widths.iter_mut().zip(fact_parts(file, now)) {
            *width = (*width).max(part.width());
        }
    }
    widths
}

fn file_facts(file: &Value, now: Timestamp, widths: [usize; 4]) -> String {
    let [kind, revision, age, size] = fact_parts(file, now);
    let mut facts = format!(
        "{kind:<kw$}  {revision:<rw$}  {age:<aw$}",
        kw = widths[0],
        rw = widths[1],
        aw = widths[2]
    );
    if widths[3] > 0 {
        facts.push_str(&format!("  {size:>sw$}", sw = widths[3]));
    }
    facts
}

/// The line under a file's name: the author in full, then the hash or the address, cut with an ellipsis.
fn file_detail_line(file: &Value, width: usize, facts: &str) -> String {
    let author = author_label(&file["author"]);
    let tail = match file["sha256"].as_str() {
        Some(digest) if file["source"] == "stored" => digest_label(digest),
        _ => file_location(file).to_owned(),
    };
    let mut line = String::new();
    if !facts.is_empty() {
        let room = width.saturating_sub(author.width() + usize::from(!tail.is_empty()) * 2);
        if facts.width() + 3 <= room {
            line = format!("{facts} · ");
        } else if room > 1 {
            let compact = facts.split_whitespace().collect::<Vec<_>>().join(" ");
            line = format!("{} ", widgets::summary_line(&compact, (room - 1) as u16));
        }
    }
    line.push_str(&author);
    let room = width.saturating_sub(line.width());
    if !tail.is_empty() && room > 0 {
        let separator = if room >= 4 {
            " · "
        } else if room >= 2 {
            " "
        } else {
            ""
        };
        line.push_str(separator);
        line.push_str(&widgets::summary_line(
            &tail,
            (room - separator.width()) as u16,
        ));
    }
    line
}

/// First-line columns of a file row: name width and whether the facts fit beside the owner.
fn file_name_room(width: usize, owner: &str, facts: &str) -> Option<usize> {
    let used = owner.width() + facts.width() + 6;
    let room = width.saturating_sub(used);
    (room >= MIN_FILE_NAME_COLUMNS).then_some(room.min(MAX_FILE_NAME_COLUMNS))
}

fn file_rows(files: &[Value], selected: usize, width: u16, now: Timestamp) -> Vec<Row> {
    let mut rows = Vec::new();
    let inner = usize::from(width).saturating_sub(4);
    let widths = fact_widths(files, now);
    let owner_width = files
        .iter()
        .map(|row| file_owner(row).width())
        .max()
        .unwrap_or(0);
    let name_column = files
        .iter()
        .map(|row| text(&row["name"]).width())
        .max()
        .unwrap_or(0)
        .min(MAX_FILE_NAME_COLUMNS);
    for (index, file) in files.iter().enumerate() {
        let owner = file_owner(file);
        let kind = file_kind(file);
        let facts = file_facts(file, now, widths);
        let wide = file_name_room(inner, &" ".repeat(owner_width), &facts);
        let name_width = wide.map_or(name_column, |room| name_column.min(room));
        let name = widgets::summary_line(text(&file["name"]), name_width as u16);
        let name = format!(
            "{name}{}",
            " ".repeat(name_width.saturating_sub(name.width()))
        );
        let (first, second) = if wide.is_some() {
            (
                format!("{name}  {owner:<owner_width$}  {facts}"),
                file_detail_line(file, inner, ""),
            )
        } else {
            (
                format!("{name}  {owner}"),
                file_detail_line(file, inner, &facts),
            )
        };
        rows.push(Row {
            index: Some(index),
            selection_limit: Some(FILE_ROW_HEIGHT),
            wrap: false,
            indent: 2,
            ..Row::parts(vec![
                part(first, Role::Text),
                part(format!("\n{second}"), Role::Muted),
            ])
        });
        if index == selected {
            let parts = &mut rows.last_mut().unwrap().parts;
            if kind == "stored" {
                let count = file["version_count"].as_u64().unwrap_or(1);
                parts.extend([
                    part(
                        format!("\n  {}", crate::presentation::counted(count, "revision")),
                        Role::Accent,
                    ),
                    part(SEPARATOR, Role::Muted),
                    bold(SAVE_COPY.chord()),
                    part(format!(" {}", SAVE_COPY.label()), Role::Muted),
                ]);
            }
        }
    }
    if rows.is_empty() {
        rows.push(Row::muted("No files yet."));
    }
    rows
}

pub(super) const FILE_ROW_HEIGHT: u16 = 2;

pub(super) fn project_files(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &DrawContext<'_>,
    now: Timestamp,
) {
    let widths = fact_widths(&app.rows, now);
    let height = |index| {
        if index == app.rows.len() {
            1
        } else {
            FILE_ROW_HEIGHT
        }
    };
    for (index, y) in widgets::paged_window(frame, app, area, height, p) {
        let Some(row) = app.rows.get(index) else {
            widgets::load_more_row(frame, app, row_within(area, y), 2, output, p);
            continue;
        };
        let cell = Rect {
            height: FILE_ROW_HEIGHT.min(area.height - y),
            ..row_within(area, y)
        };
        let inner = usize::from(cell.width).saturating_sub(4);
        let owner = file_owner(row);
        let facts = file_facts(row, now, widths);
        let name = text(&row["name"]);
        let first = row_within(cell, 0);
        let second = row_within(cell, 1);
        let detail_width = inner;
        if let Some(room) = file_name_room(inner, owner, &facts) {
            let name_width = name.width().min(room);
            widgets::text(
                frame,
                widgets::columns(first, 2, name_width as u16),
                &widgets::summary_line(name, name_width as u16),
                p.style(Role::Text),
            );
            let right = format!("{owner}  {facts}");
            let right_width = right.width() as u16;
            widgets::text(
                frame,
                widgets::columns(
                    first,
                    first.width.saturating_sub(right_width + 2),
                    right_width,
                ),
                &right,
                p.style(Role::Muted),
            );
            widgets::text(
                frame,
                widgets::columns(second, 2, detail_width as u16),
                &file_detail_line(row, detail_width, ""),
                p.style(Role::Muted),
            );
        } else {
            let owner_width = owner.width() as u16;
            widgets::text(
                frame,
                widgets::columns(first, 2, first.width.saturating_sub(owner_width + 5)),
                &widgets::summary_line(name, first.width.saturating_sub(owner_width + 5)),
                p.style(Role::Text),
            );
            widgets::text(
                frame,
                widgets::columns(
                    first,
                    first.width.saturating_sub(owner_width + 2),
                    owner_width,
                ),
                owner,
                p.style(Role::Muted),
            );
            widgets::text(
                frame,
                widgets::columns(second, 2, detail_width as u16),
                &file_detail_line(row, detail_width, &facts),
                p.style(Role::Muted),
            );
        }
        p.select(frame.buffer_mut(), cell, index == app.loc.index);
        output.placement.row(index, cell);
        output.targets.push((cell, Hit::Open(index)));
    }
}

fn file_details(
    time: &crate::tui::time::LocalTime,
    row: &Value,
    details: bool,
    more_label: &str,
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
            "{kind}{} · updated by {} {} · {}",
            if row["size"].is_u64() {
                format!(" · {}", file_size(row))
            } else {
                String::new()
            },
            author_label(&published["author"]),
            age(&published["recorded_at"], now),
            time.zone_name(now)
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
    if row["revision"].is_u64() {
        rows.push(Row::field(
            "Revision",
            chrome::revision_label(&row["revision"]),
            Role::Text,
        ));
    }
    if let Some(digest) = published["sha256"].as_str().or(row["sha256"].as_str()) {
        rows.push(Row::field("SHA-256", digest, Role::Text));
    }
    rows.push(Row::plain(""));
    rows.push(technical_details_hint());
    if details {
        if versions.is_empty() {
            rows.push(Row::muted(
                time.exact_with_utc(text(&published["recorded_at"])),
            ));
        }
        for (i, version) in versions.iter().enumerate() {
            let number = &version["revision"];
            let digest = version["sha256"]
                .as_str()
                .map(|value| format!(" · {}", digest_label(value)))
                .unwrap_or_default();
            rows.push(Row::muted(format!(
                "  r{number}{digest} · {} · {}",
                time.exact_with_utc(text(&version["recorded_at"])),
                author_label(&version["author"])
            )));
            rows.last_mut().unwrap().index = Some(i);
        }
        if !row["next_cursor"].is_null() {
            let mut more = Row::parts(vec![part(more_label, Role::Accent)]);
            more.index = Some(versions.len());
            more.continuation = true;
            rows.push(more);
        }
    }
    rows
}

fn log(
    task: &Inspector,
    loading: Option<TaskList>,
    time: &super::super::time::LocalTime,
    now: Timestamp,
    width: u16,
) -> Vec<Row> {
    let mut rows = Vec::new();
    if !task.questions.is_empty() {
        rows.push(Row::muted(time.label(now, width)));
    }
    for (index, event) in task.questions.iter().enumerate() {
        if index != 0 {
            rows.push(Row::plain(""));
        }
        let instant = event["recorded_at"]
            .as_str()
            .unwrap_or(text(&event["recorded_date"]));
        let mut parts = vec![
            bold(format!(
                "{}  {}",
                time.clock(instant),
                author_label(crate::tui::app::event_author(event))
            )),
            part(format!("\n{}", text(&event["text"])), Role::Text),
        ];
        if let Some(name) = event["artifact"]["name"].as_str() {
            parts.push(part(format!("\nPinned file  {name}"), Role::Muted));
        }
        rows.push(Row {
            index: Some(index),
            ..Row::parts(parts)
        });
    }
    if rows.is_empty() {
        rows.push(Row::muted("No log entries yet."));
    }
    if let Some(InspectorAction::More(list, _)) = task.page_entry() {
        rows.push(Row::plain(""));
        rows.push(Row::more(task.questions.len(), loading == Some(list)));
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
    boxed: bool,
}

impl Column<'_> {
    fn layout(&self, p: &DrawContext<'_>) -> Vec<LaidOutRow> {
        let mut start = 0;
        self.rows
            .iter()
            .map(|row| {
                let inset = row.indent;
                let width = self
                    .area
                    .width
                    .saturating_sub(inset + 2 * u16::from(row.boxed))
                    .max(1);
                let paragraph = row.paragraph(width, p);
                let height = paragraph.line_count(width).max(1);
                let laid_out = LaidOutRow {
                    paragraph,
                    start,
                    height,
                    index: row.index,
                    inset,
                    boxed: row.boxed,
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
        output: &mut Output,
        rows: Vec<LaidOutRow>,
        top: usize,
        selected: Option<usize>,
    ) {
        for (source, row) in self.rows.iter().zip(rows) {
            let first = row.start.max(top);
            let last = (row.start + row.height).min(top + usize::from(self.area.height));
            if first >= last {
                continue;
            }
            let rect = row_within(self.area, (first - top) as u16);
            let mut text = Rect::new(
                rect.x + row.inset,
                rect.y,
                rect.width.saturating_sub(row.inset),
                (last - first) as u16,
            );
            if row.boxed {
                frame.buffer_mut().set_style(text, p.box_fill());
                let border = Block::default()
                    .borders(Borders::LEFT | Borders::RIGHT)
                    .border_style(p.style(Role::Faint));
                let inner = border.inner(text);
                frame.render_widget(border, text);
                text = inner;
            }
            frame.render_widget(row.paragraph.scroll(((first - row.start) as u16, 0)), text);
            if let Some(index) = row.index {
                let rect = Rect::new(text.x - 1, text.y, text.width + 1, text.height);
                let end = source
                    .selection_limit
                    .map_or(last, |limit| last.min(row.start + usize::from(limit)));
                p.select(
                    frame.buffer_mut(),
                    Rect {
                        height: end.saturating_sub(first) as u16,
                        ..rect
                    },
                    Some(index) == selected,
                );
                output.placement.row(index, rect);
                if selected == Some(index) {
                    output.placement.selected = Some(rect);
                }
                output.targets.push((rect, Hit::InspectorIndex(index)));
            }
        }
    }
}

fn draw_scrolling(
    frame: &mut Frame,
    columns: &[Column<'_>],
    task: &Inspector,
    reveal: bool,
    output: &mut Output,
    p: &DrawContext<'_>,
) -> Option<Vec<String>> {
    let layouts = columns
        .iter()
        .map(|column| column.layout(p))
        .collect::<Vec<_>>();
    let selected = Some(task.index);
    let mut scroll = task.scroll;
    let mut anchor = task.anchor;
    if matches!(task.tab, TaskTab::Work | TaskTab::Log)
        && let Some((row, height)) = columns.iter().zip(&layouts).find_map(|(column, rows)| {
            let height = usize::from(column.area.height);
            rows.iter()
                .find(|row| row.index == selected && row.height > height)
                .map(|row| (row, height))
        })
    {
        let first = row.start.min(u16::MAX as usize) as u16;
        let last = (row.start + row.height - height).min(u16::MAX as usize) as u16;
        scroll = task.record_top(first, last, reveal, &mut anchor);
        output.outcome.record_scroll = Some(first..=last);
    }
    let tall = output.outcome.record_scroll.is_some();
    let restore = anchor.restored().is_some();
    let max_scroll = scroll_columns(
        columns,
        &layouts,
        &mut scroll,
        &mut anchor,
        selected.filter(|_| reveal && (!tall || restore)),
        |row, restored_visible| match task.tab {
            _ if tall => (!restored_visible).then_some(1),
            TaskTab::Log => (!restored_visible).then_some(row.height),
            TaskTab::Work => Some(row.height.max(2)),
            _ => Some(1),
        },
    );
    output.outcome.task_scroll = Some((scroll, anchor));
    let top = usize::from(scroll);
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
        column.draw(frame, p, output, rows, top, selected);
    }
    hidden
}

fn scroll_columns(
    columns: &[Column<'_>],
    layouts: &[Vec<LaidOutRow>],
    scroll: &mut u16,
    anchor: &mut ColumnAnchor,
    selected: Option<usize>,
    reveal_height: impl Fn(&LaidOutRow, bool) -> Option<usize>,
) -> usize {
    let column_max = |column: &Column<'_>, rows: &[LaidOutRow]| {
        rows.last().map_or(0, |row| {
            (row.start + row.height).saturating_sub(usize::from(column.area.height))
        })
    };
    let max_scroll = columns
        .iter()
        .zip(layouts)
        .map(|(column, rows)| column_max(column, rows))
        .max()
        .unwrap_or(0);
    let mut top = usize::from(*scroll).min(max_scroll);
    let restored = anchor.restored();
    if let Some((index, offset)) = restored
        && *scroll > 0
        && let Some(row) = layouts.iter().flatten().find(|r| r.index == Some(index))
    {
        top = row.start.saturating_add_signed(offset).min(max_scroll);
    }
    if let Some(index) = selected
        && let Some((column, rows, position)) =
            columns.iter().zip(layouts).find_map(|(column, rows)| {
                let position = rows.iter().position(|row| row.index == Some(index))?;
                Some((column, rows, position))
            })
    {
        let height = usize::from(column.area.height);
        let row = &rows[position];
        let continuation = rows
            .iter()
            .enumerate()
            .skip(position + 1)
            .find(|(_, r)| r.index.is_some())
            .filter(|(i, _)| column.rows[*i].continuation);
        let restored_visible =
            restored.is_some() && row.start < top + height && row.start + row.height > top;
        let visible = continuation
            .map(|(_, next)| next.start + next.height - row.start)
            .filter(|&need| restored.is_none() && need <= height)
            .or_else(|| reveal_height(row, restored_visible));
        if let Some(visible) = visible {
            let limit = column_max(column, rows);
            top = top
                .min(row.start)
                .min(limit)
                .max((row.start + visible).saturating_sub(height).min(limit));
        }
    }
    let first = layouts
        .iter()
        .zip(columns)
        .flat_map(|(rows, column)| {
            let bottom = top + usize::from(column.area.height);
            rows.iter().take_while(move |row| row.start < bottom)
        })
        .filter(|row| top > 0 && row.index.is_some() && row.start + row.height > top)
        .min_by_key(|row| row.start)
        .and_then(|row| {
            row.index
                .map(|index| (index, top as isize - row.start as isize))
        });
    anchor.remember(first);
    *scroll = top.min(u16::MAX as usize) as u16;
    max_scroll
}

fn footer_row(area: &mut Rect, required: u16) -> Rect {
    if area.height <= required {
        return Rect::default();
    }
    let y = area.height.saturating_sub(1);
    let row = row_within(*area, y);
    area.height = y;
    row
}

pub(super) const MIN_ROWS: u16 = 5; // Gap, title, section, selection and more.

pub(super) fn render(
    frame: &mut Frame,
    app: &App,
    (outer, body): (Rect, Rect),
    output: &mut Output,
    p: &DrawContext<'_>,
    now: Timestamp,
    background: bool,
) {
    p.fill(frame.buffer_mut(), outer);
    let inline_remove = app.top_layer() == Layer::RemoveLink
        && !app.has_layer(Layer::Actions)
        && !fits_modal(outer);
    let loading = app.task_page_list();
    let revision_label = app.revision_label();
    let discarding = app.top_layer() == super::Layer::Discard;
    let panel_focused = app.top_layer() == super::Layer::Form;
    let task = app.inspector.as_ref().expect("task layer");
    let project = app.label(&task.project);
    let mut area = body.inner(Margin::new(HORIZONTAL_MARGIN, 0));
    let wide = outer.width >= TWO_COLUMNS;

    if area.is_empty() {
        return;
    }
    if let Some(file) = &task.file {
        let rows = file_details(
            &app.time,
            &file.row,
            file.details,
            revision_label,
            project,
            now,
            area.width,
        );
        draw_file(
            frame,
            Column { area, rows: &rows },
            file.scroll,
            &file.position,
            p,
            output,
        );
        return;
    }
    let status = match &app.mode {
        super::Mode::Form(form) if form.is_write(super::TaskWrite::Status) && !background => {
            Some(form)
        }
        _ => None,
    };
    let compact = area.height < 12 && status.is_some();
    let summary = if compact {
        Summary::default()
    } else if area.height >= 12 && outer.width >= 60 {
        let outer = area;
        let mut inner = widgets::columns(below(outer, 1), 1, outer.width.saturating_sub(2));
        inner.height = inner.height.saturating_sub(1);
        let summary = head(frame, &mut inner, task, project, p, now);
        let used = inner.y - outer.y + 1;
        let rect = Rect::new(outer.x, outer.y, outer.width, used.min(outer.height));
        outline(frame, rect, Role::Faint, p);
        take_rows(&mut area, rect.height);
        summary
    } else {
        head(frame, &mut area, task, project, p, now)
    };
    let status_panel = if let Some(form) = status {
        if discarding {
            write(
                frame,
                row_within(area, 0),
                Row::parts(vec![part("Discard changes?", Role::Attention)]),
                p,
            );
        }
        let height = super::task_write::status_panel(frame, form, area, output, p, panel_focused);
        if compact {
            return;
        }
        take_rows(&mut area, height);
        true
    } else {
        false
    };
    // Reserve the entry and its heading. Error detail takes priority over
    // notices, counts and the trailing scroll indicator.
    let required = if !task.loaded {
        0
    } else {
        match task.tab {
            TaskTab::Timeline => super::timeline::task_minimum_rows(task),
            TaskTab::Work => 2,
            _ => 1,
        }
    };
    if let Some(error) = task.visible_error(app) {
        let text = format!("{error} Press {} to retry.", HintId::Retry.chord());
        let row = Row::parts(vec![part(text, Role::Failure)]);
        let lines = row
            .paragraph(area.width.max(1), p)
            .line_count(area.width.max(1)) as u16;
        let lines = optional_rows(area.height, required, lines);
        write(frame, take_rows(&mut area, lines), row, p);
    }
    if task.tab != TaskTab::Flow && area.height > 3 && area.height > required + 1 {
        take_rows(&mut area, 1);
    }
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
        let scroll = task.detail_scroll.min(max as u16);
        output.outcome.detail_scroll = Some(scroll);
        frame.render_widget(body.scroll((scroll, 0)), area);
        return;
    }
    if !task.loaded {
        if task.error.is_empty() {
            let message = if task.awaiting_retry() {
                "Task not loaded."
            } else {
                "Loading task…"
            };
            write(frame, row_within(area, 0), Row::muted(message), p);
        }
        return;
    }
    if task.tab == TaskTab::Work {
        let mut ignored_output = Output::default();
        let work_output = if status_panel {
            &mut ignored_output
        } else {
            &mut *output
        };
        let width = if wide {
            (u32::from(area.width) * 58 / 100) as u16
        } else {
            area.width
        };
        let left_width = if wide {
            area.width.saturating_sub(width + 4)
        } else {
            width
        };
        let (mut left, mut right) = work_columns(
            task,
            now,
            (left_width, width),
            app,
            p,
            &mut work_output.outcome.animated,
            &summary,
        );
        if inline_remove
            && let Some(pos) = left.iter().position(|row| row.index == Some(task.index))
        {
            left.insert(pos + 1, Row::plain(""));
        }
        let reveal = task.reveal || inline_remove;
        let mut last = footer_row(&mut area, required);
        let more = if wide {
            let split = left_width + 2;
            let rule = Rect::new(area.x + split, area.y - 1, 1, area.height + 2);
            let mut side = widgets::columns(area, split + 2, width);
            if !right.is_empty() && side.height > 1 {
                let heading = right.remove(0);
                if let Some(first) = right.first_mut() {
                    first.section.clone_from(&heading.section);
                }
                write(frame, take_rows(&mut side, 1), heading, p);
            }
            let left_column = Column {
                area: Rect::new(area.x, area.y, left_width, area.height),
                rows: &left,
            };
            if left_column
                .layout(p)
                .iter()
                .map(|r| r.height)
                .sum::<usize>()
                <= usize::from(area.height)
            {
                last = widgets::columns(last, split + 2, last.width);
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
                reveal,
                work_output,
                p,
            )
        } else {
            if !left.is_empty() {
                left.push(Row::plain(""));
            }
            left.extend(right);
            draw_scrolling(
                frame,
                &[Column { area, rows: &left }],
                task,
                reveal,
                work_output,
                p,
            )
        };
        if status_panel {
            output.outcome.task_scroll = ignored_output.outcome.task_scroll;
            output.outcome.record_scroll = ignored_output.outcome.record_scroll;
        }
        continuation_message(frame, last, loading, more, p);
        return;
    }
    match task.tab {
        TaskTab::Files => {
            write(
                frame,
                footer_row(&mut area, required),
                Row::muted(FILES_NOTICE),
                p,
            );
            if let Some(total) = task.tab_count(TaskTab::Files)
                && let Some(direct) = task.record["counts"]["artifacts"].as_u64()
                && total != direct
                && area.height > required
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
            write(
                frame,
                footer_row(&mut area, required),
                Row::muted(FLOW_NOTICE),
                p,
            );
        }
        _ => {}
    }
    if task.tab == TaskTab::Timeline {
        super::timeline::render_task(frame, app, area, output, p, now);
        return;
    }
    let rows = match task.tab {
        TaskTab::Files => {
            let mut rows = file_rows(
                &task.questions,
                task.index,
                area.width.saturating_sub(2),
                now,
            );
            if let Some(InspectorAction::More(list, _)) = task.page_entry() {
                rows.push(Row::more(task.questions.len(), loading == Some(list)));
            }
            rows
        }
        TaskTab::Flow => flow(
            app,
            (p, &mut output.outcome.animated),
            task,
            now,
            area.width,
            loading,
        ),
        TaskTab::Log => log(task, loading, &app.time, now, area.width),
        TaskTab::Decisions => {
            let mut rows = task
                .questions
                .iter()
                .enumerate()
                .map(|(index, question)| Row {
                    index: Some(index),
                    ..Row::decision(question, None, p)
                })
                .collect::<Vec<_>>();
            if rows.is_empty() {
                rows.push(Row::muted("No decisions yet."));
            }
            if let Some(InspectorAction::More(list, _)) = task.page_entry() {
                rows.push(Row::more(task.questions.len(), loading == Some(list)));
            }
            rows
        }
        TaskTab::Work | TaskTab::Timeline => unreachable!(),
    };
    let more = footer_row(&mut area, required);
    let hidden = draw_scrolling(
        frame,
        &[Column { area, rows: &rows }],
        task,
        task.reveal,
        output,
        p,
    );
    continuation_message(frame, more, loading, hidden, p);
}

fn continuation_message(
    frame: &mut Frame,
    area: Rect,
    loading: Option<TaskList>,
    hidden: Option<Vec<String>>,
    p: &DrawContext<'_>,
) {
    if loading.is_some() {
        write(frame, area, Row::muted("Loading…"), p);
    } else if let Some(titles) = hidden {
        let message = if titles.is_empty() {
            "↓ more".into()
        } else {
            format!("↓ more: {}", titles.join(", "))
        };
        write(
            frame,
            area,
            Row {
                wrap: false,
                ..Row::muted(message)
            },
            p,
        );
    }
}

fn draw_file(
    frame: &mut Frame,
    column: Column<'_>,
    mut scroll: u16,
    position: &RevisionPosition,
    p: &DrawContext<'_>,
    output: &mut Output,
) {
    let layout = column.layout(p);
    let selected = position.selected;
    let mut anchor = position.anchor;
    scroll_columns(
        std::slice::from_ref(&column),
        std::slice::from_ref(&layout),
        &mut scroll,
        &mut anchor,
        selected,
        |row, _| Some(row.height),
    );
    output.outcome.file_scroll = Some((scroll, anchor));
    let mut targets = Output::default();
    column.draw(
        frame,
        p,
        &mut targets,
        layout,
        usize::from(scroll),
        selected,
    );
    for (rect, hit) in targets.targets {
        if let Hit::InspectorIndex(i) = hit {
            output.targets.push((rect, Hit::Revision(i)));
        }
    }
}

pub(super) const FILE_MIN_ROWS: u16 = 4; // Vertical margins, path and file name.

pub(super) fn project_file(
    frame: &mut Frame,
    output: &mut Output,
    app: &App,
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
        app.revision_label(),
        project,
        now,
        area.width,
    );
    draw_file(
        frame,
        Column { area, rows: &rows },
        app.scroll,
        &app.file_position,
        p,
        output,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn section_captions_fit_one_display_line() {
        let palette = crate::tui::theme::Theme::Terminal.palette();
        let p = DrawContext::new(&palette, false);
        let mut rows = Vec::new();
        let heading = section(&mut rows, "History  燈籠の記録");
        let paragraph = heading.paragraph(14, &p);
        assert_eq!(paragraph.line_count(14), 1);
        let area = Rect::new(0, 0, 14, 1);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        ratatui::widgets::Widget::render(paragraph, area, &mut buffer);
        assert!(buffer.content.iter().any(|c| c.symbol() == "…"));
    }

    #[test]
    fn flow_timeline_heading_fits_one_display_line() {
        let mut app = crate::tui::tests::ready();
        app.open().unwrap();
        let task = app.inspector.as_mut().unwrap();
        task.flow = serde_json::json!({"state":"running","revision":3,"open_passes":[]});
        task.questions = vec![serde_json::json!({"type":"flow_start"}); 16];
        task.next = "more".into();
        let width = 22;
        let palette = crate::tui::theme::Theme::Terminal.palette();
        let rows = flow(
            &app,
            (&palette, &mut false),
            app.inspector.as_ref().unwrap(),
            Timestamp::UNIX_EPOCH,
            width,
            None,
        );
        let heading = rows
            .iter()
            .find(|row| row.section.as_deref() == Some(FLOW_TIMELINE_HEADING))
            .unwrap();
        let p = DrawContext::new(&palette, false);
        assert_eq!(heading.paragraph(width, &p).line_count(width), 1);
        assert!(heading.parts[1].0.contains("16+  ·  UTC"));
    }

    fn packed(facts: &[&str], width: usize) -> Vec<String> {
        let facts: Vec<String> = facts.iter().map(|fact| (*fact).into()).collect();
        break_between_facts(&facts, width)
            .iter()
            .map(|row| {
                row.parts
                    .iter()
                    .map(|Part(text, ..)| text.as_str())
                    .collect()
            })
            .collect()
    }

    #[test]
    fn facts_share_a_row_while_they_fit_and_break_only_between_facts() {
        assert_eq!(packed(&["aa", "bb", "cc"], 80), ["aa · bb · cc"]);
        assert_eq!(packed(&["aa", "bb", "cc"], 7), ["aa · bb", "cc"]);
        assert_eq!(packed(&["aa", "bb", "cc"], 6), ["aa", "bb", "cc"]);
    }
}
