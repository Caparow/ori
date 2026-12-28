use super::chrome::{RAIL_WIDTH, details_fit, divider, revision_label};
use super::footer::{hint_hits, hint_line};
use super::widgets::cut_spans;
use super::*;
use crate::tui::bindings::{self, Binding, Place};
const RAIL_MIN_COLUMNS: u16 = 38;
const RAIL_MAX_COLUMNS: u16 = 60;
const RAIL_SHARE: u16 = 3;
const RAIL_DIVIDER_COLUMNS: u16 = 1;
const RECOMMENDED: &str = "Recommended";
const PREVIEW_LABEL_COLUMNS: usize = 12;
const MIN_FREE_RAIL_ROWS_FOR_RECENT: u16 = 8;
/// Rows of the totals block under a below-list preview: heading and four counts.
const MIN_BELOW_TOTALS_ROWS: u16 = 5;
const MAX_BELOW_TOTALS_ROWS: u16 = 14;
/// Rows above the totals block that stay free for a filter prompt or the first list row.
const BELOW_TOTALS_LIST_ROWS_KEPT: u16 = 2;
const MAX_RECENT_PAIRS: u16 = 5;
/// Terminal height up to which a preview lists few options, and how many it lists there and above.
const COMPACT_PREVIEW_HEIGHT: u16 = 36;
const COMPACT_PREVIEW_OPTIONS: usize = 3;
const TALL_PREVIEW_OPTIONS: usize = 5;
/// Columns a preview option line leaves for its label, bracketed number and mark.
const OPTION_LINE_RESERVED_COLUMNS: u16 = 14;
/// Width of a totals label, so the counts line up.
const TOTALS_LABEL_COLUMNS: usize = 18;
/// Rows of the totals block that replaces an empty workspace list.
const EMPTY_WORKSPACE_TOTALS_ROWS: u16 = 5;
const DECISION_DESCRIPTION_RESERVED_COLUMNS: u16 = 14;
/// Terminal height from which the workspace preview column lists recent events.
const RECENT_EVENTS_MIN_HEIGHT: u16 = 20;
const RECENT_EVENTS_RESERVED_ROWS: u16 = 15;

/// One labelled line of a preview: a single span wraps, several spans are cut with `…`.
struct Fact {
    kind: FactKind,
    label: String,
    spans: Vec<Span<'static>>,
}

/// The facts a single-row preview can lead with; every other fact is `Other`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FactKind {
    Retry,
    Reason,
    Wait,
    Budget,
    Passes,
    Category,
    Time,
    Versions,
    Task,
    Next,
    Path,
    Other,
}

struct Facts<'a> {
    p: &'a Palette,
    rows: Vec<Fact>,
}

impl Facts<'_> {
    fn text(&mut self, label: &str, value: String, role: Role) {
        self.text_as(FactKind::Other, label, value, role);
    }

    fn text_as(&mut self, kind: FactKind, label: &str, value: String, role: Role) {
        if !value.is_empty() {
            let span = styled(value, self.p.style(role));
            self.parts_as(kind, label, vec![span]);
        }
    }

    fn parts(&mut self, label: &str, spans: Vec<Span<'static>>) {
        self.parts_as(FactKind::Other, label, spans);
    }

    fn parts_as(&mut self, kind: FactKind, label: &str, spans: Vec<Span<'static>>) {
        self.rows.push(Fact {
            kind,
            label: label.to_owned(),
            spans,
        });
    }
}

/// One part in `RAIL_SHARE` of the columns beside the divider, rounded, within the bounds (book T1).
fn rail_columns(inner: u16) -> u16 {
    ((inner + RAIL_SHARE / 2) / RAIL_SHARE).clamp(RAIL_MIN_COLUMNS, RAIL_MAX_COLUMNS)
}

pub(super) fn browse_area(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &Palette,
    now: Timestamp,
) -> (Rect, Option<Rect>) {
    if !app.details_visible || app.projects.is_empty() || !details_fit(area.width, area.height) {
        return (area, None);
    }
    if area.width < RAIL_WIDTH {
        if app.rows.is_empty() && app.loc.view == View::Workspace && app.overview.is_some() {
            let [list, status] = Layout::vertical([
                Constraint::Min(1),
                Constraint::Length(EMPTY_WORKSPACE_TOTALS_ROWS),
            ])
            .areas(area);
            p.fill(frame.buffer_mut(), status);
            scope_status(frame, app, status, p, false, 0);
            return (list, None);
        }
        if app.selected_record().is_some() {
            let [list, preview] = Layout::vertical([
                Constraint::Min(1),
                Constraint::Length(BELOW_PREVIEW_MIN_ROWS),
            ])
            .areas(area);
            return (list, Some(preview));
        }
        return (area, None);
    }
    let [main, rule, rail] = Layout::horizontal([
        Constraint::Min(1),
        Constraint::Length(RAIL_DIVIDER_COLUMNS),
        Constraint::Length(rail_columns(area.width - RAIL_DIVIDER_COLUMNS)),
    ])
    .areas(area);
    p.fill(frame.buffer_mut(), rail);
    divider(frame, rule, p);
    previews(frame, app, rail, output, p, now);
    (main, None)
}

/// Everything a preview shows, before layout.
struct PreviewContent {
    heading: String,
    title: String,
    facts: Vec<Fact>,
    hints: Vec<Binding>,
    options: Option<String>,
    flow: bool,
}

/// What one preview view contributes besides its facts.
struct ViewPreview {
    heading: String,
    title: String,
    hints: Vec<Binding>,
    options: Option<String>,
}

impl ViewPreview {
    fn new(heading: String, title: String) -> Self {
        Self {
            heading,
            title,
            hints: Vec::new(),
            options: None,
        }
    }
}

/// The selection and surroundings every preview view reads.
#[derive(Clone, Copy)]
struct PreviewInput<'a> {
    app: &'a App,
    overview: &'a crate::tui::service::Overview,
    width: u16,
    height: u16,
    value_width: u16,
    p: &'a Palette,
    now: Timestamp,
    row: &'a serde_json::Value,
    detail: &'a serde_json::Value,
    project: Option<&'a str>,
}

fn show(item: &serde_json::Value, field: &str) -> String {
    item[field].as_str().unwrap_or_default().to_owned()
}

fn preview_content(
    (app, animated): (&App, &mut bool),
    overview: &crate::tui::service::Overview,
    width: u16,
    height: u16,
    value_width: u16,
    p: &Palette,
    now: Timestamp,
) -> PreviewContent {
    let row = app.selected_record().expect("preview record");
    let detail = app.selected_preview();
    let input = PreviewInput {
        app,
        overview,
        width,
        height,
        value_width,
        p,
        now,
        row,
        detail,
        project: row["project"].as_str().or(app.loc.project.as_deref()),
    };
    let flow = row["state"].is_string()
        && row["task_id"].is_string()
        && (matches!(app.loc.view, View::AllFlows(_)) || row["queue"] == "waiting");
    let mut facts = Facts {
        p,
        rows: Vec::new(),
    };
    let view = if matches!(app.loc.view, View::Projects(_)) {
        project_preview(&input, &mut facts)
    } else if app.loc.view == View::ProjectFiles {
        file_preview(&input, &mut facts)
    } else if app.loc.view == View::Timeline {
        event_preview(&input, &mut facts)
    } else if flow {
        flow_preview(&input, &mut facts, animated)
    } else {
        task_preview(&input, &mut facts, animated)
    };
    if let Some(error) = detail["error"].as_str() {
        facts.rows.insert(
            0,
            Fact {
                kind: FactKind::Retry,
                label: "retry".into(),
                spans: vec![styled(
                    format!("{} · {error}", bindings::RETRY.caption()),
                    p.style(Role::Failure),
                )],
            },
        );
    }
    PreviewContent {
        heading: view.heading,
        title: view.title,
        facts: facts.rows,
        hints: view.hints,
        options: view.options,
        flow,
    }
}

fn project_preview(input: &PreviewInput, facts: &mut Facts) -> ViewPreview {
    let PreviewInput {
        app,
        overview,
        row,
        project,
        ..
    } = *input;
    let active_flows =
        |path: &str| overview.flow_count(Some(path), crate::tui::app::FlowSegment::Active);
    let path = project.unwrap_or_else(|| row.as_str().unwrap_or(""));
    let name = app.label(path);
    let key = app.project_keys.get(path).map_or("", String::as_str);
    if row["error"].is_object() {
        facts.text("error", show(&row["error"], "message"), Role::Failure);
        facts.text_as(
            FactKind::Retry,
            "retry",
            show(&row["error"], "fix"),
            Role::Muted,
        );
    } else {
        for (label, field, role) in [
            ("open roots", "open_tasks", Role::Text),
            ("decisions", "open_decisions", Role::Needs),
            ("blocked", "blocked", Role::Failure),
        ] {
            let count = row[field].as_u64().expect("project count");
            facts.text(label, count.to_string(), role);
        }
        if let Some(active) = active_flows(path) {
            facts.text("flows", active.to_string(), Role::Progress);
        }
    }
    facts.text("path", path.into(), Role::Muted);
    let title = if key.is_empty() {
        name.to_string()
    } else {
        format!("[{key}] {name}")
    };
    ViewPreview::new(format!("PROJECT · {name}"), title)
}

fn file_preview(input: &PreviewInput, facts: &mut Facts) -> ViewPreview {
    let PreviewInput { row, detail, .. } = *input;
    facts.text("storage", task::file_kind_label(row).into(), Role::Text);
    facts.text("revision", revision_label(&row["revision"]), Role::Text);
    if let Some(count) = row["version_count"].as_u64() {
        facts.text_as(
            FactKind::Versions,
            "versions",
            crate::presentation::counted(count, "revision"),
            Role::Muted,
        );
    }

    facts.text(
        "size",
        if row["size"].is_u64() {
            workspace::file_size(row)
        } else {
            "—".into()
        },
        Role::Text,
    );
    let owner = task_label(row);
    facts.text_as(
        FactKind::Task,
        "task",
        if owner.is_empty() {
            PROJECT_OWNER.into()
        } else {
            format!("{owner} {}", show(detail, "title"))
        },
        Role::Text,
    );
    if row["source"] != "stored" {
        facts.text("source", workspace::file_location(row).into(), Role::Muted);
    }
    ViewPreview {
        hints: bindings::layer_bindings(input.app, Place::FilePreview),
        ..ViewPreview::new(format!("FILE · {}", show(row, "name")), show(row, "name"))
    }
}

fn event_preview(input: &PreviewInput, facts: &mut Facts) -> ViewPreview {
    let PreviewInput {
        app,
        now,
        row,
        project,
        ..
    } = *input;
    if let Some(path) = project {
        facts.text("project", app.label(path).into(), Role::Ident);
    }
    facts.text_as(
        FactKind::Category,
        "category",
        crate::tui::app::event_name(row).into(),
        Role::Text,
    );
    facts.text_as(
        FactKind::Time,
        "time",
        format!(
            "{} ({})",
            app.time.clock(&show(row, "recorded_at")),
            super::super::time::relative(&show(row, "recorded_at"), now)
        ),
        Role::Muted,
    );
    if row["revision"].is_u64() {
        facts.text("revision", revision_label(&row["revision"]), Role::Muted);
    }
    facts.text(
        "",
        timeline::extra(row, app).unwrap_or_default(),
        Role::Text,
    );
    let owner = task_label(row);
    let action = crate::tui::app::timeline_action(row);
    ViewPreview::new(
        format!(
            "EVENT · {}",
            if owner.is_empty() {
                PROJECT_OWNER
            } else {
                &owner
            }
        ),
        format!(
            "{} {}",
            crate::tui::app::author_label(crate::tui::app::event_author(row)),
            action.strip_suffix(" on").unwrap_or(&action)
        ),
    )
}

fn flow_preview(input: &PreviewInput, facts: &mut Facts, animated: &mut bool) -> ViewPreview {
    let PreviewInput {
        app,
        p,
        now,
        row,
        detail,
        project,
        ..
    } = *input;
    let status = &detail["flow"];
    let mut state =
        workspace::flow_badge_spans(app, animated, p, row["state"].as_str().unwrap_or(""));
    state.push(styled(
        format!(" ({})", revision_label(&row["revision"])),
        p.style(Role::Muted),
    ));
    facts.parts("state", state);
    let budget = if status["budget"].is_object() {
        &status["budget"]
    } else {
        &row["budget"]
    };
    if let Some(rounds) = BudgetRounds::of(budget) {
        let mut spans = if rounds.has_meter() {
            let mut bar = meter_spans(budget, BUDGET_METER_CELLS, p);
            bar.push(styled(" ", p.style(Role::Text)));
            bar
        } else {
            Vec::new()
        };
        spans.extend(rounds.spans(p));
        facts.parts_as(FactKind::Budget, "budget", spans);
    } else if let Some(root) = row["budget_root"].as_str() {
        facts.text_as(
            FactKind::Budget,
            "budget",
            format!("shared with {root}"),
            Role::Muted,
        );
    }
    if let Some(deadline) = budget["deadline"].as_str().and_then(|at| app.time.day(at)) {
        facts.text(
            "deadline",
            crate::tui::time::LocalTime::due_date(deadline),
            Role::Muted,
        );
    }
    if let Some(passes) = status["open_passes"].as_array() {
        facts.text_as(
            FactKind::Passes,
            "passes",
            format!("{} open", passes.len()),
            Role::Text,
        );
    } else if detail.is_null() {
        let text = if app.connected() {
            "Loading…"
        } else {
            "Unavailable offline"
        };
        facts.text_as(FactKind::Passes, "passes", text.into(), Role::Muted);
    }
    let source = if status.is_object() { status } else { row };
    let wait = [source, row]
        .into_iter()
        .map(|item| &item["wait"])
        .find(|wait| {
            ["key", "reason"]
                .iter()
                .any(|field| wait[field].as_str().is_some_and(|value| !value.is_empty()))
        });
    if let Some(wait) = wait {
        let key = show(wait, "key");
        let reason = show(wait, "reason");
        let text = if key.is_empty() {
            reason
        } else if reason.is_empty() {
            format!("await: {key}")
        } else {
            format!("await: {key} — {reason}")
        };
        facts.text_as(FactKind::Wait, "wait", text, Role::Needs);
    }
    for (kind, field) in [
        (FactKind::Other, "checkpoint"),
        (FactKind::Next, "next"),
        (FactKind::Other, "outcome"),
    ] {
        facts.text_as(kind, field, show(source, field), Role::Muted);
    }
    if let Some(path) = project {
        facts.text("project", app.label(path).into(), Role::Ident);
    }
    ViewPreview {
        hints: bindings::layer_bindings(input.app, Place::WorkPreview),
        ..ViewPreview::new(
            format!("FLOW · {}", task_label(row)),
            row_title(row, Some(now)),
        )
    }
}

fn decision_text(mut text: String, truncated: &serde_json::Value) -> String {
    if truncated.as_bool().expect("decision truncation flag") {
        text.push('…');
    }
    text
}

fn task_preview(input: &PreviewInput, facts: &mut Facts, animated: &mut bool) -> ViewPreview {
    let PreviewInput {
        app,
        overview: _,
        width,
        height,
        value_width,
        p,
        now,
        row,
        detail,
        project,
    } = *input;
    let hints;
    let mut options_line = None;
    let field = |key: &str| {
        detail[key]
            .as_str()
            .or(row[key].as_str())
            .unwrap_or("")
            .to_owned()
    };
    let state = crate::presentation::display_status(row).unwrap_or("");
    let kind = crate::presentation::kind_label(row["type"].as_str().unwrap_or(""));
    let mut status = vec![styled(
        crate::presentation::status_label(state),
        p.style(status_role(state)),
    )];
    if !kind.is_empty() {
        status.push(styled(format!(" · {kind}"), p.style(Role::Muted)));
    }
    facts.parts("status", status);
    if let Some(path) = project {
        facts.text("project", app.label(path).into(), Role::Ident);
    }
    let path_record = if detail["ancestors"].is_array() {
        detail
    } else {
        row
    };
    let context = overview::context_path(app, path_record, false, value_width);
    facts.text_as(FactKind::Path, "path", context, Role::Muted);
    let author = if detail["type"] == "decision" {
        &detail["author"]
    } else {
        &row["asker"]
    };
    if let Some(asker) = author["agent"].as_str() {
        facts.parts(
            "asked by",
            vec![
                styled(asker.to_owned(), p.actor_style(author)),
                styled(
                    format!(
                        " · {}",
                        super::super::time::relative(row["created_at"].as_str().unwrap_or(""), now)
                    ),
                    p.style(Role::Muted),
                ),
            ],
        );
    }
    facts.text("assignee", field("assignee"), Role::Text);
    let tags = detail.get("tags").unwrap_or(&row["tags"]);
    facts.text("tags", crate::tui::app::tag_text(tags), Role::Ident);
    if detail["needs_input"] == true || row["needs_input"] == true {
        facts.text("needs input", "Yes".into(), Role::Needs);
    }
    let severity = field("severity");
    if !severity.is_empty() {
        facts.parts(
            "severity",
            vec![styled(
                crate::tui::model::severity_label(&severity),
                p.severity_style(&severity),
            )],
        );
    }
    if detail["blocking"] == true || row["blocking"] == true {
        facts.text("blocking", "Yes".into(), Role::Failure);
    }
    facts.text_as(FactKind::Reason, "reason", field("reason"), Role::Failure);
    let mut description = field("desc");
    let decision_summary = matches!(app.loc.view, View::Inbox(_))
        || app.loc.view == View::Workspace && row["queue"] == "decisions_open";
    let description = if decision_summary {
        if detail["type"] != "decision" {
            description = decision_text(description, &row["desc_truncated"]);
        }
        widgets::summary_line(
            &description,
            width.saturating_sub(DECISION_DESCRIPTION_RESERVED_COLUMNS),
        )
    } else {
        description
    };
    facts.text("description", description, Role::Text);
    facts.text_as(FactKind::Next, "next", field("next"), Role::Text);
    let progress = tree::progress_spans(row, p, false);
    if !progress.is_empty() {
        facts.parts("progress", progress);
    }
    if let Some(state) = row["flow_state"].as_str() {
        let mut flow = workspace::flow_badge_spans(app, animated, p, state);
        if let Some(rounds) = BudgetRounds::of(&detail["flow"]["budget"]) {
            flow.push(Span::raw(" "));
            flow.extend(rounds.spans(p));
        }
        facts.parts("flow", flow);
        if let Some(key) = row["wait_key"].as_str() {
            facts.text_as(FactKind::Wait, "wait", format!("await: {key}"), Role::Needs);
        }
    }
    if let Some(count) = detail["decisions"].as_u64().filter(|count| *count > 0) {
        facts.text(
            "decisions",
            format!("{count} open in this branch"),
            Role::Needs,
        );
    }
    if row["type"] == "decision" {
        let loaded = detail["type"] == "decision";
        let decision = if loaded { detail } else { row };
        if decision["resolution"] == "answered" {
            let mut answer = show(decision, "answer");
            if !loaded && decision_summary {
                answer = decision_text(answer, &row["answer_truncated"]);
            }
            facts.text("answer", answer, Role::Success);
            hints = bindings::layer_bindings(app, Place::AnsweredPreview);
        } else if !loaded && !decision_summary {
            hints = bindings::layer_bindings(app, Place::OptionsPreview);
        } else {
            let options = if loaded {
                crate::tui::app::task_rows(&detail["options"])
                    .iter()
                    .map(|option| option.as_str().expect("decision option").to_owned())
                    .collect()
            } else {
                row["option_previews"]
                    .as_array()
                    .expect("decision option previews")
                    .iter()
                    .map(|preview| {
                        decision_text(
                            preview["label"].as_str().expect("option label").to_owned(),
                            &preview["truncated"],
                        )
                    })
                    .collect::<Vec<_>>()
            };
            let total = overview::option_count(decision);
            let shown = options.len().min(if height <= COMPACT_PREVIEW_HEIGHT {
                COMPACT_PREVIEW_OPTIONS
            } else {
                TALL_PREVIEW_OPTIONS
            });
            options_line = (!options.is_empty()).then(|| {
                options
                    .iter()
                    .enumerate()
                    .map(|(index, opt)| format!("{} {opt}", index + 1))
                    .collect::<Vec<_>>()
                    .join(SEPARATOR)
            });
            for (index, text) in options.iter().take(shown).enumerate() {
                let mark = if index == 0 {
                    format!("  {RECOMMENDED}")
                } else {
                    String::new()
                };
                let room = width.saturating_sub(OPTION_LINE_RESERVED_COLUMNS + mark.width() as u16);
                facts.text(
                    &format!("[{}]", index + 1),
                    format!("{}{mark}", widgets::summary_line(text, room)),
                    Role::Text,
                );
            }
            if total > shown {
                facts.text(
                    "",
                    format!(
                        "{} more options · {}",
                        total - shown,
                        bindings::OPEN.caption()
                    ),
                    Role::Muted,
                );
            }
            hints = bindings::layer_bindings(app, Place::OptionsPreview);
        }
    } else {
        hints = bindings::layer_bindings(input.app, Place::WorkPreview);
    }
    if detail.is_null() && row["id"].is_string() {
        let text = if app.connected() {
            "Loading selected task…"
        } else {
            "Unavailable offline"
        };
        facts.text("", text.into(), Role::Muted);
    }
    ViewPreview {
        hints,
        options: options_line,
        ..ViewPreview::new(
            format!("PREVIEW · {}", task_label(row)),
            row_title(row, Some(now)),
        )
    }
}

fn limited_lines(mut lines: Vec<String>, width: usize, height: usize) -> Vec<String> {
    if lines.len() > height {
        lines.truncate(height);
        if let Some(last) = lines.last_mut() {
            last.push('…');
            *last = widgets::summary_line(last, width as u16);
        }
    }
    lines
}

fn previews(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    output: &mut Output,
    p: &Palette,
    now: Timestamp,
) {
    let Some(overview) = app.overview.as_ref() else {
        return;
    };
    let recent = app.loc.view == View::Workspace && area.height >= RECENT_EVENTS_MIN_HEIGHT;
    let recent_count = if recent {
        usize::from(area.height.saturating_sub(RECENT_EVENTS_RESERVED_ROWS) / 2)
            .min(usize::from(MAX_RECENT_PAIRS))
            .min(overview.status["recent"].as_array().map_or(0, Vec::len))
    } else {
        0
    };
    if app.selected_record().is_none() {
        scope_status(frame, app, area, p, recent, recent_count);
        return;
    }
    let body_width = area.width.saturating_sub(2);
    let left = (PREVIEW_LABEL_COLUMNS as u16).min(body_width / 2);
    let value_width = body_width.saturating_sub(left).max(1);
    let content = preview_content(
        (app, &mut output.outcome.animated),
        overview,
        area.width,
        area.height,
        value_width,
        p,
        now,
    );
    widgets::section_heading(frame, row_within(area, 0), &content.heading, p);
    let reserve = 5 + if recent_count > 0 {
        1 + (recent_count as u16) * 2
    } else {
        0
    };
    let mut preview_area = below(area, 1);
    preview_area.height = preview_area.height.saturating_sub(reserve);
    let box_widget = Block::default()
        .borders(Borders::ALL)
        .border_style(p.style(Role::Faint))
        .style(p.boxed());
    let body = box_widget.inner(preview_area);
    let width = usize::from(body.width.max(1));
    let title = help_label_lines(&clean(&content.title), width);
    let mut lines = limited_lines(title, width, 2)
        .into_iter()
        .map(|text| Line::from(styled(text, p.style(Role::Text).bold())))
        .collect::<Vec<_>>();
    let label_columns = PREVIEW_LABEL_COLUMNS.min(usize::from(body.width / 2));
    for fact in content.facts {
        let left = if fact.label.is_empty() {
            0
        } else {
            label_columns
        };
        let label = if fact.label.is_empty() {
            String::new()
        } else {
            format!("{} ", widgets::summary_line(&fact.label, (left - 1) as u16))
        };
        let label = format!("{label:<left$}");
        let value_width = usize::from(body.width).saturating_sub(left).max(1);
        if let [span] = fact.spans.as_slice() {
            let indent = " ".repeat(left);
            let wrapped = help_label_lines(&clean(&span.content), value_width);
            let available = usize::from(body.height).saturating_sub(lines.len());
            let limit = if fact.label == "tags" {
                available.min(2)
            } else {
                available
            };
            let wrapped = limited_lines(wrapped, value_width, limit);
            for (index, text) in wrapped.into_iter().enumerate() {
                let mut spans = vec![styled(
                    if index == 0 {
                        label.clone()
                    } else {
                        indent.clone()
                    },
                    p.style(Role::Muted),
                )];
                if fact.label == "tags" {
                    spans.extend(widgets::tag_spans(&text, p));
                } else {
                    spans.push(styled(text, span.style));
                }
                lines.push(Line::from(spans));
            }
        } else {
            let mut spans = vec![styled(label, p.style(Role::Muted))];
            spans.extend(cut_spans(fact.spans, value_width));
            lines.push(Line::from(spans));
        }
    }
    let hint_index = lines.len();
    let hints = content
        .hints
        .iter()
        .copied()
        .map(bindings::Shown::preview)
        .collect::<Vec<_>>();
    let (hint, targets) = hint_line(&hints, usize::from(body.width), p);
    if !targets.is_empty() {
        lines.push(hint);
    }
    preview_area.height = preview_area.height.min(lines.len() as u16 + 2);
    let body = box_widget.inner(preview_area);
    frame.render_widget(box_widget, preview_area);
    frame.render_widget(Paragraph::new(lines), body);
    scope_status(
        frame,
        app,
        below(area, preview_area.bottom() - area.y),
        p,
        recent,
        recent_count,
    );
    let height = if !targets.is_empty() && hint_index < usize::from(body.height) {
        let y = body.y + hint_index as u16;
        hint_hits(
            output,
            Rect::new(body.x, y, body.width + 1, 1),
            targets,
            Hit::Binding,
        );
        y - area.y
    } else {
        preview_area.height + 1
    };
    output.targets.push((
        Rect::new(area.x, area.y, area.width, height),
        Hit::Preview(app.loc.index),
    ));
}

/// Rows a preview shows below the list: a heading, the title and one row per fact.
pub(super) const BELOW_PREVIEW_MIN_ROWS: u16 = 3;

/// The fact that stands alone when the preview has a single fact row, by priority.
fn leading_fact(content: &PreviewContent, view: &View) -> Option<(String, Vec<Span<'static>>)> {
    let by_kind = |kind: FactKind| content.facts.iter().find(|fact| fact.kind == kind);
    let single = |fact: &Fact| (fact.label.clone(), fact.spans.clone());
    if let Some(fact) = by_kind(FactKind::Retry) {
        return Some(single(fact));
    }
    if let Some(options) = &content.options {
        return Some(("options".into(), vec![Span::raw(options.clone())]));
    }
    if let Some(fact) = by_kind(FactKind::Reason) {
        return Some(single(fact));
    }
    if content.flow {
        if let Some(fact) = by_kind(FactKind::Wait) {
            return Some(single(fact));
        }
        if let Some(fact) = by_kind(FactKind::Budget).or_else(|| by_kind(FactKind::Passes)) {
            return Some(single(fact));
        }
    }
    if *view == View::Timeline {
        let category = by_kind(FactKind::Category)?;
        let mut spans = category.spans.clone();
        if let Some(time) = by_kind(FactKind::Time) {
            spans.push(Span::raw(SEPARATOR));
            spans.extend(time.spans.clone());
        }
        return Some(("category".into(), spans));
    }
    if *view == View::ProjectFiles
        && let Some(fact) = by_kind(FactKind::Versions).or_else(|| by_kind(FactKind::Task))
    {
        return Some(single(fact));
    }
    by_kind(FactKind::Next)
        .or_else(|| by_kind(FactKind::Path))
        .or_else(|| content.facts.first())
        .map(single)
}

/// Draws the preview below a narrow list: three rows, growing into the rows the list leaves free.
pub(super) fn below_preview(
    frame: &mut Frame,
    app: &App,
    pane: Rect,
    list: Rect,
    output: &mut Output,
    p: &Palette,
    now: Timestamp,
) {
    let Some(overview) = app.overview.as_ref() else {
        return;
    };
    let value_width = pane
        .width
        .saturating_sub(1 + PREVIEW_LABEL_COLUMNS as u16 + 1)
        .max(1);
    let content = preview_content(
        (app, &mut output.outcome.animated),
        overview,
        pane.width,
        pane.height,
        value_width,
        p,
        now,
    );
    let painted = output.placement.bottom.max(list.y);
    let mut free = list.bottom().saturating_sub(painted);
    grant(&mut free, 1);
    let extra = grant(&mut free, content.facts.len().saturating_sub(1) as u16);
    let preview_height = BELOW_PREVIEW_MIN_ROWS + extra;
    grant(&mut free, BELOW_TOTALS_LIST_ROWS_KEPT);
    let spare = grant(&mut free, MAX_BELOW_TOTALS_ROWS);
    let totals_height = if spare >= MIN_BELOW_TOTALS_ROWS {
        spare
    } else {
        0
    };
    let height = preview_height + totals_height;
    let rect = Rect::new(pane.x, pane.bottom() - height, pane.width, height);
    let height = preview_height;
    frame.render_widget(ratatui::widgets::Clear, rect);
    p.fill(frame.buffer_mut(), rect);
    widgets::section_heading(frame, row_within(rect, 0), &content.heading, p);
    widgets::text(
        frame,
        row_within(rect, 1),
        &format!(" {}", content.title),
        p.style(Role::Text).bold(),
    );
    let width = usize::from(rect.width).saturating_sub(1);
    let lead = leading_fact(&content, &app.loc.view);
    let mut facts = Vec::new();
    if extra == 0 {
        facts.extend(lead);
    } else {
        let lead_label = lead.as_ref().map(|(label, _)| label.clone());
        facts.extend(lead);
        for fact in &content.facts {
            if lead_label.as_ref() != Some(&fact.label) {
                facts.push((fact.label.clone(), fact.spans.clone()));
            }
        }
    }
    for (offset, (label, mut spans)) in facts.into_iter().take(usize::from(height - 2)).enumerate()
    {
        if label == "tags" {
            spans = spans
                .iter()
                .flat_map(|span| widgets::tag_spans(&span.content, p))
                .collect();
        }
        let mut line = vec![styled(
            format!(
                " {:<width$}",
                widgets::summary_line(&label, (PREVIEW_LABEL_COLUMNS - 1) as u16),
                width = PREVIEW_LABEL_COLUMNS
            ),
            p.style(Role::Muted),
        )];
        let used = line[0].width();
        line.extend(cut_spans(spans, width.saturating_sub(used)));
        frame.render_widget(
            Paragraph::new(Line::from(line)),
            row_within(rect, 2 + offset as u16),
        );
    }
    if totals_height > 0 {
        let totals = Rect::new(rect.x, rect.y + preview_height, rect.width, totals_height);
        scope_status(frame, app, totals, p, false, 0);
    }
    if !app.selected().is_null() {
        output.targets.push((rect, Hit::Preview(app.loc.index)));
    }
}

fn scope_status(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    p: &Palette,
    recent: bool,
    recent_count: usize,
) {
    let overview = app.overview.as_ref().expect("overview status");
    let scope = app.loc.project.as_deref();
    let counts = scope
        .and_then(|path| {
            overview
                .projects()
                .iter()
                .find(|item| item["project"] == path)
        })
        .or_else(|| scope.is_none().then_some(&overview.status["counts"]));
    let mut y = 0;
    let scope_name = scope.map_or("WORKSPACE".into(), |path| app.label(path).to_uppercase());
    widgets::section_heading(
        frame,
        row_within(area, y),
        &format!("{scope_name} STATUS"),
        p,
    );
    y += 1;
    if let Some(counts) = counts.filter(|counts| counts["error"].is_null()) {
        for (glyph, name, count, role) in [
            (
                crate::presentation::status_glyph("open"),
                "Open decisions",
                counts["open_decisions"]
                    .as_u64()
                    .expect("open decision count"),
                Role::Needs,
            ),
            (
                crate::presentation::status_glyph("blocked"),
                "Blocked tasks",
                counts["blocked"].as_u64().expect("blocked count"),
                Role::Failure,
            ),
            (
                crate::presentation::flow_glyph("waiting"),
                "Flows waiting",
                overview
                    .flow_count(scope, crate::tui::app::FlowSegment::Waiting)
                    .expect("readable scope"),
                Role::Needs,
            ),
            (
                crate::presentation::flow_glyph("running"),
                "Active flows",
                overview
                    .flow_count(scope, crate::tui::app::FlowSegment::Active)
                    .expect("readable scope"),
                Role::Progress,
            ),
        ] {
            widgets::text(
                frame,
                row_within(area, y),
                &format!(
                    " {:<TOTALS_LABEL_COLUMNS$} {count}",
                    format!("{glyph} {name}")
                ),
                p.style(role),
            );
            y += 1;
        }
        if scope.is_none()
            && let Some(unavailable) = app.availability().count
        {
            widgets::text(
                frame,
                row_within(area, y),
                &format!(" ! {}", unavailable_title(unavailable)),
                p.style(Role::Failure),
            );
            y += 1;
        }
    }
    let free = area.bottom().saturating_sub(area.y + y);
    let recent_count = if recent {
        recent_count
    } else if app.loc.view != View::Timeline && free >= MIN_FREE_RAIL_ROWS_FOR_RECENT {
        usize::from(((free - 1) / 2).min(MAX_RECENT_PAIRS))
    } else {
        0
    };
    if recent_count > 0 {
        let status = if scope.is_some() {
            app.project_status()
        } else {
            Some(&overview.status)
        };
        if let Some(events) = status
            .and_then(|data| data["recent"].as_array())
            .filter(|events| !events.is_empty())
        {
            widgets::section_heading(frame, row_within(area, y), "RECENT EVENTS", p);
            y += 1;
            for event in events.iter().take(recent_count) {
                let [clock, activity] =
                    timeline::recent_pair(event, app, area.width, &DrawContext::new(p, false));
                frame.render_widget(Paragraph::new(clock), row_within(area, y));
                frame.render_widget(Paragraph::new(activity), row_within(area, y + 1));
                y += 2;
            }
        }
    }
}
