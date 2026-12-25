use super::View;
use crate::tui::service::{Reply, TaskList};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

pub(in crate::tui) fn validate_reply(reply: Reply) -> Result<Reply> {
    match &reply {
        Reply::Overview(overview) => {
            ensure!(
                overview.status["counts"]["open_decisions"].is_u64(),
                "Missing or invalid counts.open_decisions in workspace overview"
            );
            ensure!(
                overview.status["counts"]["blocked"].is_u64(),
                "Missing or invalid counts.blocked in workspace overview"
            );
            ensure!(
                overview.status["counts"]["attention"].is_u64(),
                "Missing or invalid counts.attention in workspace overview"
            );
            for row in overview.status["projects"]
                .as_array()
                .context("Missing workspace projects")?
            {
                ensure!(row["project"].is_string(), "Invalid workspace project");
                let error = &row["error"];
                ensure!(
                    error.is_null() || error["message"].is_string() && error["fix"].is_string(),
                    "Invalid project error"
                );
                if error.is_null() {
                    for field in ["open_tasks", "open_decisions", "blocked", "attention"] {
                        ensure!(
                            row[field].is_u64(),
                            "Missing or invalid {field} in a workspace project"
                        );
                    }
                }
            }
            for flow in &overview.flows {
                validate_flow(flow)?;
            }
            for field in ["blocked", "in_progress_roots", "decisions_open", "recent"] {
                if !overview.status[field].is_null() {
                    ensure!(
                        overview.status[field]
                            .as_array()
                            .is_some_and(|rows| rows.iter().all(Value::is_object)),
                        "Invalid workspace {field}"
                    );
                }
            }
        }
        Reply::TaskWriteDetails(details) => {
            validate_row(&details.record)?;
            ensure!(details.record["id"].is_string(), "Missing task ID");
            for row in &details.links {
                validate_link(row)?;
            }
            for row in details.candidates.iter().chain(&details.branch) {
                ensure!(row["id"].is_string(), "Invalid task ID");
            }
        }
        Reply::EditLatest(latest) => ensure!(latest.record["id"].is_string(), "Missing edit ID"),
        Reply::Settings(settings) => ensure!(
            settings.semantic_search || settings.semantic_fix.is_some(),
            "Missing search fix"
        ),
        Reply::Data(_) => {}
    }
    Ok(reply)
}

fn validate_flow(flow: &Value) -> Result<()> {
    ensure!(flow["state"].is_string(), "Invalid flow state");
    let budget = &flow["budget"];
    ensure!(
        budget.is_null()
            || budget["used"].is_u64()
                && budget["open"].is_u64()
                && (budget["cap"].is_null() || budget["cap"].is_u64()),
        "Invalid flow budget"
    );
    Ok(())
}

fn validate_link(row: &Value) -> Result<()> {
    ensure!(
        row["source"].is_string() && row["target"].is_string() && row["relation"].is_string(),
        "Invalid link"
    );
    Ok(())
}

fn validate_row(row: &Value) -> Result<()> {
    ensure!(row.is_object(), "Invalid page row");
    for field in [
        "project",
        "title",
        "status",
        "type",
        "resolution",
        "answered_at",
        "created_at",
        "task_id",
        "event_id",
    ] {
        ensure!(
            row[field].is_null() || row[field].is_string(),
            "Invalid {field}"
        );
    }
    ensure!(
        row["revision"].is_null() || row["revision"].is_u64(),
        "Invalid revision"
    );
    if let Some(answered) = row["answered_at"].as_str() {
        ensure!(
            answered.parse::<jiff::Timestamp>().is_ok(),
            "Invalid answer timestamp"
        );
    }
    Ok(())
}

pub(super) fn validate_page(data: &Value, list: TaskList) -> Result<()> {
    let cursor = &data["next_cursor"];
    ensure!(
        cursor.is_null() || cursor.is_object() || cursor.is_string(),
        "Invalid page cursor"
    );
    let items = &data[list.rows()];
    let rows = items.as_array().context("Missing page rows")?;
    for row in rows {
        validate_row(row)?;
        match list {
            TaskList::Children | TaskList::Decisions | TaskList::OpenDecisions => {
                ensure!(row["id"].is_string(), "Invalid task ID")
            }
            TaskList::Files => ensure!(row["name"].is_string(), "Invalid file name"),
            TaskList::Links => validate_link(row)?,
            TaskList::History => ensure!(
                row["id"].is_null() || row["id"].is_u64(),
                "Invalid history ID"
            ),
            _ => {}
        }
    }
    if matches!(list, TaskList::Timeline | TaskList::Log) {
        validate_events(items)?;
    }
    Ok(())
}

pub(super) fn validate_task(data: &Value, list: TaskList) -> Result<()> {
    validate_row(&data["record"])?;
    ensure!(data["record"]["id"].is_string(), "Invalid task record");
    ensure!(
        data["work"].is_null() || data["work"].is_object(),
        "Invalid task work"
    );
    if !data["flow"].is_null() {
        validate_flow(&data["flow"])?;
    }
    if !data["page"].is_null() || list != TaskList::OpenDecisions {
        validate_page(&data["page"], list)?;
    }
    for (key, list) in [
        ("children", TaskList::Children),
        ("links", TaskList::Links),
        ("history", TaskList::History),
    ] {
        if !data["work"][key].is_null() {
            validate_page(&data["work"][key], list)?;
        }
    }
    Ok(())
}

pub(super) fn validate_list(data: &Value, view: &View) -> Result<()> {
    match view {
        View::Timeline => validate_page(data, TaskList::Timeline),
        View::ProjectFiles => validate_page(data, TaskList::Files),
        View::Inbox(_) => validate_page(data, TaskList::Decisions),
        View::AllTasks(_) => {
            validate_page(data, TaskList::Children)?;
            for row in data["items"].as_array().context("Missing tasks")? {
                ensure!(row["project"].is_string(), "Missing workspace task project");
            }
            Ok(())
        }
        View::History if data["items"].is_array() => validate_events(&data["items"]),
        View::History => validate_page(data, TaskList::History),
        View::Decision => {
            ensure!(data["id"].is_string(), "Invalid decision ID");
            Ok(())
        }
        _ => Ok(()),
    }
}

pub(super) fn validate_events(items: &Value) -> Result<()> {
    for row in items.as_array().context("Missing timeline items")? {
        ensure!(
            row["type"].as_str().is_some_and(|s| !s.is_empty()),
            "Missing timeline event type"
        );
        ensure!(
            row["event_id"].as_str().is_some_and(|s| !s.is_empty()),
            "Missing timeline event ID"
        );
        for (value, fields) in [
            (
                row,
                &[
                    "task_id",
                    "task_type",
                    "title",
                    "task_title",
                    "question",
                    "project",
                    "recorded_at",
                    "recorded_date",
                    "previous_status",
                    "new_status",
                    "key",
                    "wait_key",
                    "reason",
                    "source_project",
                    "source_id",
                    "answer",
                    "text",
                    "outcome",
                    "checkpoint",
                    "assignment",
                    "result",
                    "next",
                    "description",
                    "desc",
                    "deadline",
                ][..],
            ),
            (&row["author"], &["kind", "agent", "session"]),
            (&row["artifact_change"], &["name"]),
            (&row["wait"], &["key"]),
        ] {
            for &field in fields {
                ensure!(
                    value[field].is_null() || value[field].is_string(),
                    "Invalid timeline {field}"
                );
            }
        }
        for field in ["recorded_at", "deadline"] {
            if let Some(value) = row[field].as_str() {
                ensure!(
                    value.parse::<jiff::Timestamp>().is_ok(),
                    "Invalid timeline {field}"
                );
            }
        }
        if let Some(date) = row["recorded_date"].as_str() {
            ensure!(
                date.parse::<jiff::civil::Date>().is_ok(),
                "Invalid timeline recorded_date"
            );
        }
        for field in ["author", "wait", "artifact_change"] {
            ensure!(
                row[field].is_null() || row[field].is_object(),
                "Invalid timeline {field}"
            );
        }
        for (value, field) in [(row, "revision"), (row, "cap")] {
            ensure!(
                value[field].is_null() || value[field].is_u64(),
                "Invalid timeline {field}"
            );
        }
        if matches!(row["type"].as_str(), Some("task_link" | "task_unlink")) {
            for field in ["source", "target", "relation"] {
                ensure!(
                    row["link"][field].is_string(),
                    "Invalid timeline link {field}"
                );
            }
        }
    }
    Ok(())
}
