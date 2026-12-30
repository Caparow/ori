use crate::{
    operations::{Operation, Output},
    presentation::{self, project_name, tag_edit, tag_list},
};
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use std::io::Write;

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or("")
}

fn review(row: &Value) -> String {
    if !crate::vocabulary::REVIEW_FIELDS
        .iter()
        .any(|key| row[key].is_string())
    {
        return String::new();
    }
    let lens = row["lens"].as_str().unwrap_or("review");
    let verdict = row["verdict"].as_str().unwrap_or("pending");
    let revision = row["revision_reviewed"]
        .as_str()
        .map(|rev| format!(" @ {rev}"))
        .unwrap_or_default();
    format!("  [{lens}: {verdict}{revision}]")
}

fn task(out: &mut impl Write, row: &Value) -> Result<()> {
    write!(
        out,
        "{}  {}  [{}]",
        text(row, "id"),
        text(row, "title"),
        presentation::status_label(presentation::display_status(row).unwrap_or(""))
    )?;
    write!(out, "{}", review(row))?;
    if let Some(project) = row["project"].as_str() {
        write!(out, "  {project}")?;
    }
    if let Some(parent) = row["parent_title"].as_str() {
        write!(out, "  for {parent}")?;
    }
    if let Some(root) = row["root"]["title"]
        .as_str()
        .filter(|r| *r != text(row, "title") && *r != text(row, "parent_title"))
    {
        write!(out, "  in {root}")?;
    }
    if row["type"] == "decision"
        && let Some(date) = row["created_at"].as_str()
    {
        let author = row.get("asker").unwrap_or(&row["author"]);
        write!(
            out,
            "  Asked by {} on {}",
            presentation::author_label(author),
            presentation::timestamp(date, std::time::SystemTime::now())
        )?;
    }
    writeln!(out)?;
    Ok(())
}

fn event(out: &mut impl Write, row: &Value) -> Result<()> {
    let kind = text(row, "type");
    let event = row.get("event").unwrap_or(row);
    let kind = if kind.is_empty() {
        text(event, "type")
    } else {
        kind
    };
    writeln!(
        out,
        "{}  {}  {}  {}{}",
        text(row, "task_id"),
        presentation::event_time(event),
        presentation::event_label(kind),
        event["note"]["text"]
            .as_str()
            .or_else(|| ["text", "reason", "description", "new_status", "title"]
                .iter()
                .find_map(|k| event[*k].as_str()))
            .unwrap_or(""),
        review(event)
    )?;
    tag_details(out, event)
}

fn tag_details(out: &mut impl Write, row: &Value) -> Result<()> {
    for (key, label) in [
        ("tags", "Tags"),
        ("tags_added", "Tags added"),
        ("tags_removed", "Tags removed"),
    ] {
        let tags = tag_list(row, key);
        if !tags.is_empty() {
            writeln!(out, "  {label}  {}", tags.join(" "))?;
        }
    }
    Ok(())
}

pub(crate) fn timeline_edits(row: &Value) -> impl Iterator<Item = String> + '_ {
    row["patch"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(key, value)| {
            if row.get(key) == Some(value)
                || key == "status" && row["new_status"] == *value
                || key == "reason" && row["description"] == *value
            {
                return None;
            }
            let mut label = match key.as_str() {
                "desc" => "Description".to_owned(),
                "pr_url" => "PR URL".to_owned(),
                _ => key.replace('_', " "),
            };
            if let Some(first) = label.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            let displayed = match value {
                Value::String(s) if !s.is_empty() => s.clone(),
                Value::String(_) | Value::Null => "(cleared)".into(),
                _ => value.to_string(),
            };
            Some(format!("{label}  {displayed}"))
        })
}

pub(crate) fn timeline(out: &mut impl Write, page: &Value) -> Result<()> {
    render_timeline(out, page, false)
}

pub(crate) fn timeline_verb(event_type: &str) -> std::borrow::Cow<'_, str> {
    let verb = match event_type {
        "created" => "created",
        "note" => "added a note to",
        "log" => "logged progress on",
        "task_answer" => "answered",
        "task_reopen" => "reopened the decision",
        "archive" | "branch_archive" => "archived",
        "reopen" | "branch_reopen" => "restored",
        "move" => "moved",
        "status" => "changed status of",
        "artifact_add" => "added artifact",
        "artifact_replace" => "replaced artifact",
        "artifact_link" => "linked artifact",
        "artifact_remove" => "removed artifact",
        other => presentation::event_label(other),
    };
    if verb.contains('_') {
        verb.replace('_', " ").into()
    } else {
        verb.into()
    }
}

fn project_labels(rows: &[Value]) -> std::collections::HashMap<String, String> {
    let mut paths = rows
        .iter()
        .filter_map(|row| row["project"].as_str())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    paths.sort_unstable();
    paths.dedup();
    crate::records::project_labels(&paths)
}

pub(crate) fn render_timeline(out: &mut impl Write, page: &Value, structured: bool) -> Result<()> {
    let mut previous = String::new();
    let items = page["items"]
        .as_array()
        .context("missing timeline events")?;
    let labels = structured.then(|| project_labels(items));
    for row in items {
        let at = row["recorded_at"]
            .as_str()
            .or(row["recorded_date"].as_str())
            .unwrap_or("Undated");
        let actor = if row["author"].is_null() {
            "Unknown actor".to_owned()
        } else {
            presentation::author_label(&row["author"])
        };
        let edit = tag_edit(row, text(row, "task_id"));
        let action = edit
            .as_deref()
            .map(std::borrow::Cow::Borrowed)
            .unwrap_or_else(|| timeline_verb(text(row, "type")));
        if let Some(labels) = &labels {
            let (day, time) = at.split_once('T').unwrap_or((at, ""));
            let project = labels.get(text(row, "project")).map_or("", String::as_str);
            let kind = text(row, "task_type");
            let heading = if edit.is_some() {
                format!("{project}  {kind}  {day} UTC  {actor}  {action}")
            } else {
                format!(
                    "{project}  {kind} {}  {day} UTC  {actor}  {action}",
                    text(row, "task_id")
                )
            };
            if previous != heading {
                writeln!(out, "{heading}")?;
                previous = heading;
            }
            let id = text(row, "event_id");
            let short = (6..=id.len())
                .find_map(|n| {
                    let prefix = id.get(..n)?;
                    (items
                        .iter()
                        .filter(|r| text(r, "event_id").starts_with(prefix))
                        .count()
                        == 1)
                        .then_some(prefix)
                })
                .unwrap_or(id);
            write!(out, "{} {short}", time.get(..8).unwrap_or(time))?;
            if let Some(title) = row["title"].as_str() {
                write!(out, " {title}")?;
            }
            if matches!(text(row, "type"), "note" | "log") {
                writeln!(out, " {}", text(row, "text"))?;
            } else {
                writeln!(out)?;
            }
        } else {
            write!(out, "{at}  {actor}  {action}")?;
            for field in ["project", "task_type", "task_id", "title", "event_id"] {
                if field == "task_id" && edit.is_some() {
                    continue;
                }
                if let Some(value) = row[field].as_str().filter(|s| !s.trim().is_empty()) {
                    write!(out, "  {value}")?;
                }
            }
            writeln!(out)?;
        }
        let badge = review(row);
        if !badge.is_empty() {
            writeln!(out, "{badge}")?;
        }
        for key in ["artifact_change", "artifact"] {
            let pin = &row[key];
            if let Some(name) = pin["name"].as_str() {
                write!(out, "  {name}")?;
                if let Some(previous) = pin["previous_revision"].as_i64() {
                    write!(out, "  previous revision {previous}")?;
                }
                if let Some(revision) = pin["revision"].as_i64() {
                    write!(out, "  revision {revision}")?;
                }
                writeln!(out)?;
            }
        }
        let before = row["previous_status"]
            .as_str()
            .or(row["previous_state"].as_str());
        let after = row["new_status"]
            .as_str()
            .or(row["status"].as_str())
            .or(row["state"].as_str());
        if let Some(after) = after {
            if let Some(before) = before {
                writeln!(out, "  {before} → {after}")?;
            } else {
                writeln!(out, "  {after}")?;
            }
        }
        tag_details(out, row)?;
        for edit in timeline_edits(row) {
            writeln!(out, "  {edit}")?;
        }
        let mut shown = vec![text(row, "title")];
        if structured && matches!(text(row, "type"), "note" | "log") {
            shown.push(text(row, "text"));
        }
        for field in [
            "desc",
            "question",
            "answer",
            "reason",
            "description",
            "text",
            "disposition",
            "checkpoint",
            "assignment",
            "result",
            "outcome",
            "next",
            "evidence",
            "source_project",
            "source_id",
            "source_parent",
            "destination_parent",
            "key",
            "round",
            "adopted",
            "cap",
            "deadline",
            "parent",
            "working_revision",
            "root",
            "original_owner",
            "retired_instance",
            "instance",
            "link",
            "options",
            "notes",
            "cursor",
        ] {
            if structured && field == "cursor" && row[field].is_string() {
                writeln!(out, "  Read more")?;
                continue;
            }
            let value = &row[field];
            if value.is_null() {
                continue;
            }
            if let Some(s) = value.as_str() {
                if !s.trim().is_empty() && !shown.contains(&s) {
                    writeln!(out, "  {field}  {s}")?;
                    shown.push(s);
                }
            } else {
                writeln!(out, "  {field}  {value}")?;
            }
        }
    }
    for row in page["unavailable"]
        .as_array()
        .context("missing project coverage")?
    {
        unavailable_project(out, row)?;
    }
    if items.is_empty() {
        writeln!(out, "No matching events.")?;
    }
    if let Some(cursor) = page["next_cursor"].as_str() {
        if structured {
            writeln!(out, "More events")?;
        } else {
            writeln!(out, "Next page  --cursor {cursor}")?;
        }
    }
    Ok(())
}

#[test]
fn reviews_report_more_available() -> Result<()> {
    let mut out = Vec::new();
    dashboard(
        &mut out,
        &serde_json::json!({
            "counts":{"projects":1,"open_tasks":2,"open_decisions":0},"projects":[{}],
            "decisions_open":[],"blocked":[],"in_progress":[],"needs_input":[],
            "reviews":[{"task_id":"T1","title":"Review","lens":"tests","open_blocking_findings":0,"project":"example"}],
            "more":{"reviews":true}
        }),
    )?;
    let text = String::from_utf8(out)?;
    assert!(
        text.starts_with("Needs you\n1 project, 2 open tasks, 0 open decisions\nNo tasks currently need attention.\n\nReviews\n"),
        "{text}"
    );
    assert!(
        text.contains("open blocking findings  example\nMore available\n"),
        "{text}"
    );
    Ok(())
}

fn dashboard(out: &mut impl Write, result: &Value) -> Result<()> {
    let counts = &result["counts"];
    writeln!(out, "Needs you")?;
    let projects = result["projects"]
        .as_array()
        .context("missing project summaries")?;
    let unavailable = projects
        .iter()
        .filter(|row| row["error"].is_object())
        .count();
    if unavailable > 0 {
        writeln!(
            out,
            "{unavailable} of {} unavailable.",
            presentation::counted(projects.len() as u64, "project")
        )?;
        for row in projects.iter().filter(|row| row["error"].is_object()) {
            unavailable_project(out, row)?;
        }
        if unavailable == projects.len() {
            return Ok(());
        }
        writeln!(out, "Attention in readable projects")?;
    }
    let count = |key: &str, noun| -> Result<String> {
        Ok(presentation::counted(
            counts[key].as_u64().context("missing dashboard count")?,
            noun,
        ))
    };
    writeln!(
        out,
        "{}, {}, {}",
        count("projects", "project")?,
        count("open_tasks", "open task")?,
        count("open_decisions", "open decision")?
    )?;
    if counts["projects"] == 0 {
        writeln!(out, "Register a project with ori project add PATH.")?;
        return Ok(());
    }
    let mut any = false;
    if let Some(waiting) = counts["waiting_flows"].as_u64().filter(|n| *n > 0) {
        writeln!(out, "{}", presentation::counted(waiting, "waiting flow"))?;
        any = true;
    }
    for (key, label) in crate::presentation::ATTENTION_SECTIONS {
        let rows = result[key].as_array().context("missing attention queue")?;
        if rows.is_empty() {
            continue;
        }
        any = true;
        writeln!(out, "\n{label}")?;
        for row in rows {
            task(out, row)?;
        }
        if result["more"][key] == true {
            writeln!(out, "More available")?;
        }
    }
    if !any {
        if unavailable == 0 {
            writeln!(out, "No tasks currently need attention.")?;
        } else {
            writeln!(out, "No tasks need attention in the readable projects.")?;
        }
    }
    if let Some(rows) = result["reviews"].as_array().filter(|r| !r.is_empty()) {
        writeln!(out, "\nReviews")?;
        for row in rows {
            writeln!(
                out,
                "{}  {}{}  {} open blocking findings  {}",
                text(row, "task_id"),
                text(row, "title"),
                review(row),
                row["open_blocking_findings"],
                text(row, "project")
            )?;
        }
        if result["more"]["reviews"] == true {
            writeln!(out, "More available")?;
        }
    }
    if let Some(rows) = result["recent"].as_array().filter(|r| !r.is_empty()) {
        writeln!(out, "\nRecent changes")?;
        for row in rows {
            timeline(out, &serde_json::json!({"items":[row],"unavailable":[]}))?;
        }
    }
    Ok(())
}

fn unavailable_project(out: &mut impl Write, row: &Value) -> Result<()> {
    let error = &row["error"];
    writeln!(
        out,
        "Unavailable  {}  {}  {}",
        text(row, "project"),
        text(error, "message"),
        text(error, "fix")
    )?;
    Ok(())
}

fn details(out: &mut impl Write, row: &Value) -> Result<()> {
    task(out, row)?;
    let tags = tag_list(row, "tags");
    if !tags.is_empty() {
        writeln!(out, "Tags: {}", tags.join(" "))?;
    }
    for (key, label) in [
        ("desc", "Description"),
        ("flow_start_event", "Flow start event"),
        ("assignee", "Assignee"),
        ("next", "Next"),
        ("disposition", "Disposition"),
        ("finding_status", "Finding status"),
        ("severity", "Severity"),
        ("evidence", "Evidence"),
    ] {
        if let Some(value) = row[key].as_str().filter(|s| !s.is_empty()) {
            writeln!(out, "{label}: {value}")?;
        }
    }
    if let Some(requirements) = row["requirements"].as_array() {
        for requirement in requirements {
            writeln!(
                out,
                "Requirement: {}",
                requirement.as_str().context("invalid requirement")?
            )?;
        }
    }
    if let Some(options) = row["options"].as_array() {
        for (i, option) in options.iter().enumerate() {
            writeln!(
                out,
                "  {}. {}{}",
                i + 1,
                option.as_str().context("invalid decision option")?,
                if row["resolution"] == "open" && i == 0 {
                    " (recommended)"
                } else if row["chosen_option"] == i + 1 {
                    " (chosen)"
                } else {
                    ""
                }
            )?;
        }
    }
    if let Some(answer) = row["answer"].as_str() {
        writeln!(
            out,
            "Answer: {answer}\nAnswered by: {}",
            presentation::author_label(&row["answerer"])
        )?;
        if let Some(reason) = row["reason"].as_str() {
            writeln!(out, "Reason: {reason}")?;
        }
    }
    if let Some(notes) = row["notes_preview"]["items"].as_array() {
        for note in notes {
            writeln!(
                out,
                "Note from {}: {}",
                presentation::author_label(&note["author"]),
                text(note, "text")
            )?;
        }
    }
    Ok(())
}

fn continuations(
    out: &mut impl Write,
    envelope: &Value,
    row: &Value,
    port: Option<u16>,
) -> Result<()> {
    let Some(parts) = row["continuations"]
        .as_array()
        .filter(|parts| !parts.is_empty())
    else {
        return Ok(());
    };
    let task = envelope["task_id"]
        .as_str()
        .or_else(|| envelope["id"].as_str())
        .or_else(|| envelope["task"]["id"].as_str())
        .context("missing continuation task")?;
    let project = envelope["project"]
        .as_str()
        .context("missing continuation project")?;
    for part in parts {
        let field = text(part, "field");
        let cursor = part["cursor"]
            .as_str()
            .context("missing continuation cursor")?;
        if let Some(port) = port {
            let path = project.replace('\'', "'\\''");
            writeln!(
                out,
                "Continue {field} with ori --port {port} --project '{path}' task read {task} --cursor {cursor}"
            )?;
        } else {
            writeln!(
                out,
                "Continue {field} with task_read project={project} task={task} cursor={cursor}"
            )?;
        }
    }
    Ok(())
}

fn fields(out: &mut impl Write, value: &Value, labels: &[(&str, &str)]) -> Result<()> {
    for &(field, label) in labels {
        let val = &value[field];
        if let Some(s) = val.as_str().filter(|s| !s.is_empty()) {
            writeln!(out, "{label}: {s}")?;
        } else if val.is_number() || val.is_boolean() {
            writeln!(out, "{label}: {val}")?;
        }
    }
    Ok(())
}

fn flow(out: &mut impl Write, row: &Value) -> Result<()> {
    fields(
        out,
        row,
        &[
            ("task_id", "Task"),
            ("state", "Flow"),
            ("flow_start_event", "Flow start event"),
            ("revision", "Revision"),
            ("used", "Used"),
            ("cap", "Cap"),
            ("deadline", "Deadline"),
            ("key", "Pass"),
            ("assignment", "Assignment"),
            ("checkpoint", "Checkpoint"),
            ("next", "Next"),
            ("outcome", "Outcome"),
            ("idle", "Idle"),
            ("budget_root", "Budget root"),
        ],
    )?;
    fields(
        out,
        &row["wait"],
        &[("reason", "Waiting for"), ("key", "Wait key")],
    )?;
    if let Some(budget) = row.get("budget") {
        if budget.is_null() {
            writeln!(out, "Budget: not adopted")?;
        } else {
            fields(out, row, &[("budget_revision", "Budget revision")])?;
            fields(
                out,
                budget,
                &[
                    ("adopted", "Adopted"),
                    ("used", "Used"),
                    ("cap", "Cap"),
                    ("deadline", "Deadline"),
                ],
            )?;
            if budget["cap"].is_null() {
                writeln!(out, "Cap: unlimited")?;
            }
        }
    }
    if let Some(passes) = row["open_passes"].as_array() {
        for pass in passes {
            fields(
                out,
                pass,
                &[("key", "Open pass"), ("assignment", "Assignment")],
            )?;
        }
    }
    Ok(())
}

fn task_context(out: &mut impl Write, page: &Value, port: Option<u16>) -> Result<()> {
    let row = &page["task"];
    details(out, row)?;
    if row["type"] != "decision" {
        writeln!(
            out,
            "Current task verdict: {}",
            row["verdict"].as_str().unwrap_or("none")
        )?;
    }
    fields(
        out,
        row,
        &[
            ("revision", "Task revision"),
            ("root_id", "Root"),
            ("parent", "Parent"),
            ("acceptance", "Acceptance"),
            ("working_revision", "Working revision"),
            ("reason", "Blocked"),
            ("recorded_at", "Blocked since"),
        ],
    )?;
    if row["historical"] == true || row["archived"] == true {
        fields(
            out,
            row,
            &[("historical", "Historical"), ("archived", "Archived")],
        )?;
    }
    if row["reason_truncated"] == true {
        writeln!(out, "Blocked reason truncated; see task history.")?;
    }
    continuations(out, page, row, port)?;
    let state = &page["flow"];
    flow(out, state)?;
    fields(out, state, &[("since", "Flow state since")])?;
    fields(out, &state["budget"], &[("open", "Open across budget")])?;
    continuations(out, page, state, port)?;
    for (key, title) in [
        ("decisions", "Decisions"),
        ("blockers", "Blocked by"),
        ("findings", "Findings"),
        ("open_passes", "Open passes"),
        ("evidence", "Recent evidence (historical)"),
    ] {
        let items = page[key].as_array().context("missing context section")?;
        if items.is_empty() {
            continue;
        }
        writeln!(out, "\n{title}")?;
        for item in items {
            match key {
                "decisions" => {
                    writeln!(
                        out,
                        "{}  {}  {}  [{}{}{}]",
                        text(item, "id"),
                        text(item, "title"),
                        text(item, "resolution"),
                        presentation::status_label(text(item, "status")),
                        if item["archived"] == true {
                            ", archived"
                        } else {
                            ""
                        },
                        if item["ancestor_historical"] == true {
                            ", historical ancestor"
                        } else {
                            ""
                        }
                    )?;
                    fields(out, item, &[("answer", "  Answer")])?;
                }
                "blockers" => task(out, &item["link"]["peer"])?,
                "findings" => {
                    task(out, item)?;
                    fields(
                        out,
                        item,
                        &[
                            ("affected", "  Affects"),
                            ("severity", "  Severity"),
                            ("blocking", "  Blocking"),
                        ],
                    )?;
                }
                "open_passes" => writeln!(
                    out,
                    "Round {}  {}  {}",
                    item["round"],
                    text(item, "key"),
                    text(item, "assignment")
                )?,
                "evidence" => {
                    event(out, item)?;
                    fields(
                        out,
                        item,
                        &[
                            ("evidence", "  Evidence"),
                            ("artifact_name", "  Artifact"),
                            ("event_id", "  Event"),
                        ],
                    )?;
                }
                _ => unreachable!(),
            }
            if item
                .as_object()
                .context("invalid context row")?
                .iter()
                .any(|(field, value)| field.ends_with("truncated") && *value == true)
            {
                writeln!(out, "  Truncated preview")?;
            }
        }
    }
    fields(
        out,
        page,
        &[
            ("generation", "Generation"),
            ("history_cursor", "Task history cursor"),
        ],
    )
}

fn list(out: &mut impl Write, value: &Value, tool: &str) -> Result<()> {
    let rows = value["items"].as_array().context("missing result items")?;
    if rows.is_empty() {
        writeln!(out, "No matching items.")?;
    }
    for row in rows {
        match tool {
            "task_links" => writeln!(
                out,
                "{}  {}  {}  {}",
                text(&row["edge"], "source"),
                text(&row["edge"], "relation"),
                text(&row["edge"], "target"),
                text(&row["peer"], "title")
            )?,
            "task_link" | "task_unlink" => writeln!(
                out,
                "{}  {}  {}",
                text(row, "source"),
                text(row, "relation"),
                text(row, "target")
            )?,
            "artifact_list" => writeln!(
                out,
                "{}  {}  revision {}",
                text(row, "task_id"),
                text(row, "name"),
                row["revision"]
            )?,
            "flow_list" => {
                if let Some(project) = row["project"].as_str() {
                    write!(out, "{project}  ")?;
                }
                writeln!(
                    out,
                    "{}  [{}]  {}",
                    text(row, "task_id"),
                    text(row, "state"),
                    text(row, "title")
                )?;
            }
            _ => task(out, row)?,
        }
    }
    if let Some(rows) = value["unavailable"].as_array() {
        for row in rows {
            unavailable_project(out, row)?;
        }
    }
    Ok(())
}

pub(crate) fn empty_search_feedback(
    page: &Value,
    request: &Map<String, Value>,
    port: u16,
) -> Result<Option<String>> {
    if !page["items"]
        .as_array()
        .context("missing search matches")?
        .is_empty()
    {
        return Ok(None);
    }
    if !page["next_cursor"].is_null() {
        return Ok(Some("No matches on this page.".into()));
    }
    let coverage = page["coverage"]
        .as_array()
        .context("missing search coverage")?;
    let unavailable = coverage
        .iter()
        .filter(|row| row["state"] == "unavailable")
        .count();
    if unavailable > 0 {
        return Ok(
            (unavailable < coverage.len()).then(|| "No matches in readable projects.".into())
        );
    }
    if request.get("project").is_none() {
        return Ok(Some("No matches in registered projects.".into()));
    }
    let project = project_name(
        coverage
            .first()
            .and_then(|row| row["project"].as_str())
            .context("missing search coverage project")?,
    );
    let scope = match request.get("task").and_then(Value::as_str) {
        Some(task) if request.get("owner_only") == Some(&Value::Bool(true)) => {
            format!("{task} in {project}")
        }
        Some(task) => format!("{task} and its descendants in {project}"),
        None => project.to_owned(),
    };
    if request.keys().any(|key| {
        !matches!(
            key.as_str(),
            "project" | "task" | "mode" | "active_only" | "verbose" | "limit" | "text"
        )
    }) {
        return Ok(Some(format!("No matches in {scope}.")));
    }
    let query = request["text"]
        .as_str()
        .context("missing search text")?
        .replace('\'', "'\\''");
    let mode = request
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or("ranked");
    let mut command = format!("ori --port {port} search query --all --mode {mode}");
    for (field, flag) in [("active_only", " --active-only"), ("verbose", " --verbose")] {
        if request.get(field) == Some(&Value::Bool(true)) {
            command.push_str(flag);
        }
    }
    if let Some(limit) = request.get("limit").and_then(Value::as_u64) {
        command.push_str(&format!(" --limit {limit}"));
    }
    Ok(Some(format!(
        "No matches in {scope}.\nSearch all projects with {command} -- '{query}'"
    )))
}

pub(crate) fn render(
    out: &mut impl Write,
    value: &Value,
    op: &Operation,
    port: Option<u16>,
) -> Result<()> {
    match op.result {
        Output::Resolution => match value["root"].as_str() {
            Some(root) if value["registered"] == true => writeln!(out, "Registered {root}")?,
            Some(root) => writeln!(out, "Unregistered {root}")?,
            None => writeln!(out, "Outside any project")?,
        },
        Output::RemovedProject => writeln!(out, "Unregistered {}", text(value, "project"))?,
        Output::Project => {
            writeln!(
                out,
                "Registered {} ({})",
                text(value, "project"),
                text(value, "key")
            )?;
            writeln!(
                out,
                "View work with ori project status. Create a task with ori task add --type task --title TITLE."
            )?;
        }
        Output::Projects => {
            let projects = value["projects"].as_array().context("missing projects")?;
            if op.name == "task_projects" {
                for row in value["unavailable"]
                    .as_array()
                    .context("missing unavailable projects")?
                {
                    unavailable_project(out, row)?;
                }
                if projects.is_empty() {
                    writeln!(out, "No matching projects.")?;
                }
            } else if projects.is_empty() {
                writeln!(out, "No projects registered. Use ori project add PATH.")?;
            }
            for project in projects {
                writeln!(out, "{}", project.as_str().context("invalid project path")?)?;
            }
        }
        Output::Dashboard => dashboard(out, value)?,
        Output::Item => task(out, value)?,
        Output::Updated => fields(
            out,
            value,
            &[("project", "Project"), ("updated", "Updated")],
        )?,
        Output::Deletion => fields(
            out,
            value,
            &[
                ("project", "Project"),
                ("dry_run", "Dry run"),
                ("tasks", "Tasks"),
                ("artifacts", "Artifacts"),
                ("versions", "Versions"),
                ("snapshot", "Snapshot"),
                ("cleanup_pending", "Cleanup pending"),
            ],
        )?,
        Output::Detail => {
            details(out, value)?;
            continuations(out, value, value, port)?;
        }
        Output::Items => list(out, value, op.name)?,
        Output::Tags => {
            let items = value["items"].as_array().context("missing tag counts")?;
            if items.is_empty() {
                writeln!(out, "No matching tags.")?;
            }
            for row in items {
                writeln!(out, "#{}  {}", text(row, "tag"), row["count"])?;
            }
            for row in value["unavailable"]
                .as_array()
                .context("missing project coverage")?
            {
                unavailable_project(out, row)?;
            }
        }
        Output::Timeline => timeline(out, value)?,
        Output::Events => {
            let rows = value["events"]
                .as_array()
                .context("missing history events")?;
            if rows.is_empty() {
                writeln!(out, "No history.")?;
            }
            for row in rows {
                event(out, row)?;
                continuations(out, value, row, port)?;
            }
        }
        Output::Log => {
            event(out, value)?;
            continuations(out, value, &value["event"], port)?;
        }
        Output::TaskContext => task_context(out, value, port)?,
        Output::Flow => {
            flow(out, value)?;
            continuations(out, value, value, port)?;
        }
        Output::PassTransition => {
            flow(out, &value["flow"])?;
            continuations(out, &value["flow"], &value["flow"], port)?;
            fields(
                out,
                &value["receipt"],
                &[("receipt", "Receipt"), ("task_revision", "Task revision")],
            )?;
        }
        Output::Upload => fields(
            out,
            value,
            &[
                ("upload", "Upload"),
                ("next_offset", "Acknowledged bytes"),
                ("revision", "Revision"),
            ],
        )?,
        Output::Artifact => {
            fields(
                out,
                value,
                &[
                    ("name", "Artifact"),
                    ("path", "Saved"),
                    ("revision", "Revision"),
                    ("location", "Location"),
                    ("size", "Bytes"),
                    ("sha256", "SHA-256"),
                    ("removed", "Removed"),
                ],
            )?;
            for row in value["versions"].as_array().into_iter().flatten() {
                writeln!(
                    out,
                    "Revision {}  {}  {}",
                    row["revision"],
                    presentation::event_time(row),
                    presentation::author_label(&row["author"])
                )?;
            }
        }
        Output::Bytes => fields(
            out,
            value,
            &[
                ("offset", "Offset"),
                ("size", "Total bytes"),
                ("sha256", "SHA-256"),
                ("bytes_base64", "Base64"),
            ],
        )?,
        Output::TextPage => write!(out, "{}", text(value, "text"))?,
        Output::Matches => {
            let rows = value["items"]
                .as_array()
                .context("missing search matches")?;
            let coverage = value["coverage"].as_array().map_or(&[][..], Vec::as_slice);
            let labels = project_labels(if coverage.is_empty() { rows } else { coverage });
            for row in coverage.iter().filter(|row| row["state"] == "unavailable") {
                unavailable_project(out, row)?;
            }
            for hit in rows {
                for key in ["project", "task", "artifact"] {
                    if let Some(label) = hit[key].as_str() {
                        write!(
                            out,
                            "{}  ",
                            if key == "project" {
                                labels.get(label).map_or(label, String::as_str)
                            } else {
                                label
                            }
                        )?;
                    }
                }
                write!(
                    out,
                    "{}",
                    hit["source_label"]
                        .as_str()
                        .unwrap_or_else(|| text(hit, "field"))
                )?;
                if let Some(line) = hit["line"].as_u64() {
                    write!(out, ":{line}")?;
                }
                if hit["semantic_only"] == true {
                    write!(out, "  (semantic)")?;
                }
                writeln!(out, "\n  {}", text(hit, "text"))?;
            }
            if let Some(n) = value["lexical_matches"].as_u64() {
                writeln!(out, "Lexical matches: {n}")?;
            }
            if coverage
                .iter()
                .any(|row| row["partial"] == true && row["state"] != "unavailable")
            {
                writeln!(out, "Indexing is incomplete.")?;
            }
            if let Some(n) = value["unavailable_count"].as_u64().filter(|n| *n > 0) {
                writeln!(out, "Unavailable sources: {n}")?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::{Kind, lookup};
    use serde_json::json;

    #[test]
    fn list_rendering_depends_on_the_operation() -> Result<()> {
        for (name, value, expected) in [
            (
                "task_projects",
                json!({"projects":[],"unavailable":[]}),
                "No matching projects.\n",
            ),
            (
                "project_list",
                json!({"projects":[]}),
                "No projects registered. Use ori project add PATH.\n",
            ),
            (
                "task_links",
                json!({"items":[{"edge":{"source":"A","relation":"blocks","target":"B"},"peer":{"title":"Build"}}]}),
                "A  blocks  B  Build\n",
            ),
            (
                "artifact_list",
                json!({"items":[{"task_id":"A","name":"proof","revision":3}]}),
                "A  proof  revision 3\n",
            ),
            (
                "flow_list",
                json!({"items":[{"task_id":"A","state":"paused","title":"Publish"}]}),
                "A  [paused]  Publish\n",
            ),
        ] {
            let mut out = Vec::new();
            let op = lookup(name)?;
            render(&mut out, &value, op, None)?;
            assert_eq!(String::from_utf8(out)?, expected, "{name}");
        }
        Ok(())
    }

    #[test]
    fn timeline_text_preserves_every_event_verb() {
        let Kind::EnumList(types) = lookup("timeline").unwrap().field("event").unwrap().kind else {
            panic!("timeline event field must be an enum list");
        };
        let items: Vec<_> = types
            .iter()
            .copied()
            .map(|kind| (kind, "task"))
            .chain([("created", "decision"), ("unknown_type", "task")])
            .enumerate()
            .map(|(index, (kind, task_type))| {
                json!({
                    "type": kind, "task_type": task_type, "task_id": format!("T{}", index + 1),
                    "project": "/work/beacon", "event_id": format!("{index:06}"),
                    "recorded_at": "2026-12-07T20:23:40.045Z",
                })
            })
            .collect();
        let page = json!({"items": items, "unavailable": []});
        let cli = concat!(
            "2026-12-07T20:23:40.045Z  Unknown actor  created  /work/beacon  task  T1  000000\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Task updated  /work/beacon  task  T2  000001\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  changed status of  /work/beacon  task  T3  000002\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  added a note to  /work/beacon  task  T4  000003\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  logged progress on  /work/beacon  task  T5  000004\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  answered  /work/beacon  task  T6  000005\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  reopened the decision  /work/beacon  task  T7  000006\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  archived  /work/beacon  task  T8  000007\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  restored  /work/beacon  task  T9  000008\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  archived  /work/beacon  task  T10  000009\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  restored  /work/beacon  task  T11  000010\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  moved  /work/beacon  task  T12  000011\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Tasks linked  /work/beacon  task  T13  000012\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Tasks unlinked  /work/beacon  task  T14  000013\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Imported  /work/beacon  task  T15  000014\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  added artifact  /work/beacon  task  T16  000015\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  replaced artifact  /work/beacon  task  T17  000016\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  linked artifact  /work/beacon  task  T18  000017\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  removed artifact  /work/beacon  task  T19  000018\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Flow started  /work/beacon  task  T20  000019\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Flow paused  /work/beacon  task  T21  000020\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Flow awaiting input  /work/beacon  task  T22  000021\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Flow resumed  /work/beacon  task  T23  000022\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Flow closed  /work/beacon  task  T24  000023\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Flow retired  /work/beacon  task  T25  000024\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Round budget set  /work/beacon  task  T26  000025\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Pass reserved  /work/beacon  task  T27  000026\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  Pass finished  /work/beacon  task  T28  000027\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  created  /work/beacon  decision  T29  000028\n",
            "2026-12-07T20:23:40.045Z  Unknown actor  unknown type  /work/beacon  task  T30  000029\n",
        );
        let mcp = concat!(
            "beacon  task T1  2026-12-07 UTC  Unknown actor  created\n",
            "20:23:40 000000\n",
            "beacon  task T2  2026-12-07 UTC  Unknown actor  Task updated\n",
            "20:23:40 000001\n",
            "beacon  task T3  2026-12-07 UTC  Unknown actor  changed status of\n",
            "20:23:40 000002\n",
            "beacon  task T4  2026-12-07 UTC  Unknown actor  added a note to\n",
            "20:23:40 000003\x20\n",
            "beacon  task T5  2026-12-07 UTC  Unknown actor  logged progress on\n",
            "20:23:40 000004\x20\n",
            "beacon  task T6  2026-12-07 UTC  Unknown actor  answered\n",
            "20:23:40 000005\n",
            "beacon  task T7  2026-12-07 UTC  Unknown actor  reopened the decision\n",
            "20:23:40 000006\n",
            "beacon  task T8  2026-12-07 UTC  Unknown actor  archived\n",
            "20:23:40 000007\n",
            "beacon  task T9  2026-12-07 UTC  Unknown actor  restored\n",
            "20:23:40 000008\n",
            "beacon  task T10  2026-12-07 UTC  Unknown actor  archived\n",
            "20:23:40 000009\n",
            "beacon  task T11  2026-12-07 UTC  Unknown actor  restored\n",
            "20:23:40 000010\n",
            "beacon  task T12  2026-12-07 UTC  Unknown actor  moved\n",
            "20:23:40 000011\n",
            "beacon  task T13  2026-12-07 UTC  Unknown actor  Tasks linked\n",
            "20:23:40 000012\n",
            "beacon  task T14  2026-12-07 UTC  Unknown actor  Tasks unlinked\n",
            "20:23:40 000013\n",
            "beacon  task T15  2026-12-07 UTC  Unknown actor  Imported\n",
            "20:23:40 000014\n",
            "beacon  task T16  2026-12-07 UTC  Unknown actor  added artifact\n",
            "20:23:40 000015\n",
            "beacon  task T17  2026-12-07 UTC  Unknown actor  replaced artifact\n",
            "20:23:40 000016\n",
            "beacon  task T18  2026-12-07 UTC  Unknown actor  linked artifact\n",
            "20:23:40 000017\n",
            "beacon  task T19  2026-12-07 UTC  Unknown actor  removed artifact\n",
            "20:23:40 000018\n",
            "beacon  task T20  2026-12-07 UTC  Unknown actor  Flow started\n",
            "20:23:40 000019\n",
            "beacon  task T21  2026-12-07 UTC  Unknown actor  Flow paused\n",
            "20:23:40 000020\n",
            "beacon  task T22  2026-12-07 UTC  Unknown actor  Flow awaiting input\n",
            "20:23:40 000021\n",
            "beacon  task T23  2026-12-07 UTC  Unknown actor  Flow resumed\n",
            "20:23:40 000022\n",
            "beacon  task T24  2026-12-07 UTC  Unknown actor  Flow closed\n",
            "20:23:40 000023\n",
            "beacon  task T25  2026-12-07 UTC  Unknown actor  Flow retired\n",
            "20:23:40 000024\n",
            "beacon  task T26  2026-12-07 UTC  Unknown actor  Round budget set\n",
            "20:23:40 000025\n",
            "beacon  task T27  2026-12-07 UTC  Unknown actor  Pass reserved\n",
            "20:23:40 000026\n",
            "beacon  task T28  2026-12-07 UTC  Unknown actor  Pass finished\n",
            "20:23:40 000027\n",
            "beacon  decision T29  2026-12-07 UTC  Unknown actor  created\n",
            "20:23:40 000028\n",
            "beacon  task T30  2026-12-07 UTC  Unknown actor  unknown type\n",
            "20:23:40 000029\n",
        );
        for (structured, expected) in [(false, cli), (true, mcp)] {
            let mut out = Vec::new();
            render_timeline(&mut out, &page, structured).unwrap();
            assert_eq!(String::from_utf8(out).unwrap(), expected);
        }
    }
}

#[test]
fn tag_changes_use_short_sentences_and_full_details() -> Result<()> {
    let mut out = Vec::new();
    let page = serde_json::json!({"items":[
        {"type":"updated","task_id":"T1","tags_added":["a","b","c","d"],"patch":{}},
        {"type":"updated","task_id":"T2","tags_added":["a","b","c"],"tags_removed":["z"],"patch":{}},
        {"type":"updated","task_id":"T3","tags_removed":["x"],"patch":{"title":"Edited"}}
    ],"unavailable":[]});
    timeline(&mut out, &page)?;
    let rendered = String::from_utf8(out)?;
    for expected in [
        "added tags #a, #b, #c +1 more on T1",
        "Tags added  #a #b #c #d",
        "updated tags (+#a, +#b +1 more, -#z) on T2",
        "edited T3",
        "Tags removed  #x",
    ] {
        assert!(rendered.contains(expected), "{rendered}");
    }
    Ok(())
}

#[test]
fn structured_tag_edit_heading_names_task_once() -> Result<()> {
    let page = serde_json::json!({"items":[{"type":"updated","task_type":"task","task_id":"T-42","tags_added":["api"],"patch":{}}],"unavailable":[]});
    let mut out = Vec::new();
    render_timeline(&mut out, &page, true)?;
    let rendered = String::from_utf8(out)?;
    assert!(rendered.contains("added tag #api on T-42"));
    assert_eq!(rendered.matches("T-42").count(), 1, "{rendered}");
    Ok(())
}
