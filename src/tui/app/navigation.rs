use super::{App, View, owner_id};
use crate::vocabulary::{DECISION_EVENT_VERBS, EVENT_VERBS, OWNER_EVENT_VERBS};
use anyhow::{Context, Result};
use serde_json::{Value, json};

const DECISIONS_OPEN: &str = "decisions_open";
const IN_PROGRESS_ROOTS: &str = "in_progress_roots";

pub(in crate::tui) const NEEDS_SECTIONS: [(&str, &str); 4] = [
    (DECISIONS_OPEN, "Decisions"),
    ("blocked", "Blocked"),
    ("waiting", "Waiting on a reply"),
    (IN_PROGRESS_ROOTS, "In progress"),
];

pub(in crate::tui) fn artifact_summary(event: &Value) -> Option<String> {
    let change = &event["artifact_change"];
    let name = change["name"].as_str()?;
    let Some(revision) = event["revision"].as_u64() else {
        return Some(name.to_owned());
    };
    Some(format!("Revision {revision}  {name}"))
}

pub(in crate::tui) fn event_name(kind: &str) -> &str {
    crate::vocabulary::event_label(kind)
}

pub(in crate::tui) fn event_summary(e: &Value) -> String {
    if let Some(edit) = crate::human::tag_edit(e, e["task_id"].as_str().unwrap_or("")) {
        return edit.trim_end().into();
    }
    let kind = e["type"].as_str().unwrap_or("Event");
    let verb = if kind == "created" && e["task_type"] == "decision" {
        "Decision created"
    } else {
        event_name(kind)
    };
    describe_event(e, verb)
}
fn describe_event(e: &Value, verb: &str) -> String {
    let kind = e["type"].as_str().unwrap_or("Event");
    let status = e["new_status"]
        .as_str()
        .or(e["status"].as_str())
        .or_else(|| (kind == "created").then(|| e["state"].as_str()).flatten());
    let decision = e["task_type"] == "decision" || matches!(kind, "task_answer" | "task_reopen");
    let state_label = |value| {
        if decision {
            if value == "closed" || value == "answered" {
                "Answered"
            } else {
                "Open"
            }
        } else {
            crate::vocabulary::status_label(value)
        }
    };
    let mut label = match (e["previous_status"].as_str(), status) {
        (Some(old), Some(new)) if state_label(old) != state_label(new) => {
            format!("{} → {}", state_label(old), state_label(new))
        }
        (_, Some(new)) => format!("{verb}   {}", state_label(new)),
        _ => verb.replace('_', " "),
    };
    let mut parts = Vec::new();
    for key in [
        "question",
        "answer",
        "title",
        "desc",
        "description",
        "text",
        "outcome",
        "reason",
        "state",
    ] {
        if let Some(value) = e[key].as_str()
            && !value.is_empty()
            && Some(value) != status
            && !parts.contains(&value)
        {
            parts.push(value);
        }
    }
    let artifact = artifact_summary(e);
    if let Some(change) = artifact.as_deref() {
        parts.push(change);
    }
    for part in parts {
        label.push_str("   ");
        label.push_str(part);
    }
    label
}
pub(in crate::tui) fn timed_event(e: &Value, now: Option<jiff::Timestamp>) -> String {
    with_age(e, now, event_summary(e))
}
fn with_age(e: &Value, now: Option<jiff::Timestamp>, summary: String) -> String {
    let Some(now) = now else { return summary };
    let age = super::super::time::relative(e["recorded_at"].as_str().unwrap_or(""), now);
    format!("{age}  {summary}")
}
pub(in crate::tui) fn event_author(event: &Value) -> &Value {
    if event["type"] == "note" && !event["note"]["author"].is_null() {
        &event["note"]["author"]
    } else {
        &event["author"]
    }
}
pub(in crate::tui) fn status_event_target<'a>(status: &'a str, disposition: &Value) -> &'a str {
    let row = serde_json::json!({"status": status, "disposition": disposition});
    if crate::vocabulary::display_status(&row) == Some("rejected") {
        "rejected"
    } else {
        status
    }
}
pub(in crate::tui) fn timeline_action(item: &Value) -> String {
    // The timeline draws its own target with a separate style.
    if let Some(edit) = crate::human::tag_edit(item, "") {
        return edit.trim_end().into();
    }
    let kind = item["type"].as_str().unwrap_or_default();
    let key = item["key"]
        .as_str()
        .or(item["wait_key"].as_str())
        .or(item["wait"]["key"].as_str())
        .filter(|s| !s.is_empty());
    if kind == "status"
        && let Some(new) = item["new_status"].as_str()
    {
        let new = crate::vocabulary::status_label(status_event_target(
            new,
            &item["patch"]["disposition"],
        ));
        return match item["previous_status"].as_str() {
            Some(old) => format!(
                "changed status from {} to {new} on",
                crate::vocabulary::status_label(status_event_target(
                    old,
                    &item["previous_disposition"]
                ))
            ),
            None => format!("changed status to {new} on"),
        };
    }
    let lookup = |table: &'static [(&str, &str)]| {
        table
            .iter()
            .find_map(|&(key, verb)| (key == kind).then_some(verb))
    };
    let Some(verb) = lookup(OWNER_EVENT_VERBS)
        .filter(|_| event_author(item)["kind"] == "owner")
        .or_else(|| lookup(DECISION_EVENT_VERBS).filter(|_| item["task_type"] == "decision"))
        .or_else(|| lookup(EVENT_VERBS))
    else {
        return crate::vocabulary::event_label(kind).replace('_', " ");
    };
    match (kind, item["artifact_change"]["name"].as_str()) {
        ("artifact_add" | "artifact_replace" | "artifact_link", Some(name)) => {
            format!("{verb} {name} on")
        }
        ("artifact_remove", Some(name)) => format!("{verb} {name} from"),
        ("flow_pass_reserve" | "flow_pass_finish", _) => {
            format!("{verb} {} on", key.unwrap_or("—"))
        }
        _ => verb.to_owned(),
    }
}
pub(in crate::tui) fn event_target(event: &Value, id: &str) -> String {
    if !matches!(event["type"].as_str(), Some("task_link" | "task_unlink")) {
        return id.into();
    }
    let edge = &event["link"];
    let (Some(source), Some(target), Some(_)) = (
        edge["source"].as_str(),
        edge["target"].as_str(),
        edge["relation"].as_str(),
    ) else {
        return "Invalid task link".into();
    };
    let id = event["original_owner"].as_str().unwrap_or(id);
    let owner = if id == target {
        &edge["target"]
    } else if id == source {
        &edge["source"]
    } else {
        return format!("{id} (direction unknown: {source}, {target})");
    };
    let label = crate::tui::form::link_relation(edge, owner).to_lowercase();
    let peer = if id == target { source } else { target };
    format!("{id} {label} {peer}")
}
pub(in crate::tui) struct HistoryRow<'a> {
    pub transition: Option<(Option<&'a str>, &'a str)>,
    pub actor: String,
    pub age: String,
    pub action: String,
    pub suffix: String,
}
impl std::fmt::Display for HistoryRow<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {}  {}{}",
            self.actor, self.age, self.action, self.suffix
        )
    }
}

pub(in crate::tui) fn history_row<'a>(
    row: &'a Value,
    owner: &Value,
    now: jiff::Timestamp,
) -> HistoryRow<'a> {
    let event = row.get("event").filter(|e| e.is_object()).unwrap_or(row);
    let who = super::author_label(event_author(event));
    let at = event["recorded_at"]
        .as_str()
        .or(row["recorded_at"].as_str())
        .unwrap_or("");
    let age = crate::tui::time::relative(at, now);
    let transition = match event["type"].as_str() {
        Some("updated" | "status") if event["previous_status"] != event["new_status"] => {
            event["new_status"]
                .as_str()
                .map(|new| (event["previous_status"].as_str(), new))
        }
        _ => None,
    };
    let action = history_action(event, owner, transition);
    let mut suffix = String::new();
    if event["link"].is_object() {
        let id = event["task_id"]
            .as_str()
            .or(row["task_id"].as_str())
            .or(super::owner_id(owner).as_str())
            .unwrap_or_default();
        suffix = format!(" {}", event_target(event, id));
    }
    if event["type"] == "flow_await"
        && let Some(key) = event["wait_key"]
            .as_str()
            .or(event["wait"]["key"].as_str())
            .or(event["key"].as_str())
    {
        let reason = event["reason"]
            .as_str()
            .or(event["wait"]["reason"].as_str())
            .unwrap_or("");
        suffix = format!("  {key}: {reason}");
    }
    let field = match event["type"].as_str() {
        Some("import") => "desc",
        Some("task_answer") => "answer",
        _ => "text",
    };
    if let Some(text) = event[field].as_str() {
        suffix.push_str("  ");
        suffix.push_str(text);
    }
    HistoryRow {
        transition,
        actor: who,
        age,
        action,
        suffix,
    }
}

fn history_action(
    event: &Value,
    owner: &Value,
    transition: Option<(Option<&str>, &str)>,
) -> String {
    if let Some((old, new)) = transition {
        let chip = |state: &str| {
            format!(
                "{} {}",
                crate::vocabulary::status_glyph(state),
                crate::vocabulary::status_label(state)
            )
        };
        let new = chip(new);
        return match old {
            Some(old) => format!("{} → {new}", chip(old)),
            None => new,
        };
    }
    let phrase = if event["type"] == "created" && owner["type"] == "decision" {
        timeline_action(&json!({"type":"created","task_type":"decision"}))
    } else {
        timeline_action(event)
    };
    let verb = phrase
        .strip_suffix(" on")
        .or_else(|| phrase.strip_suffix(" from"))
        .or_else(|| phrase.strip_suffix(" to"))
        .unwrap_or(&phrase);
    if event["type"] == "status"
        && let Some(state) = event["new_status"].as_str().or(event["status"].as_str())
    {
        return format!(
            "changed status to {}",
            crate::vocabulary::status_label(state)
        );
    }
    verb.to_owned()
}

pub(in crate::tui) fn event_detail(e: &Value, now: Option<jiff::Timestamp>) -> String {
    let summary = if e["type"] == "created" && e["task_type"] == "decision" {
        with_age(e, now, describe_event(e, "asked"))
    } else {
        timed_event(e, now)
    };
    let mut lines = vec![summary];
    if let Some(fields) = e.as_object() {
        for (key, value) in fields {
            if matches!(
                key.as_str(),
                "type"
                    | "status"
                    | "previous_status"
                    | "new_status"
                    | "recorded_date"
                    | "recorded_at"
            ) || value.is_null()
                || (matches!(key.as_str(), "state" | "description" | "text")
                    && (value == &e["status"]
                        || value == &e["new_status"]
                        || key == "state" && e["type"] == "created"))
            {
                continue;
            }
            let text = match value {
                Value::Array(_) if matches!(key.as_str(), "tags_added" | "tags_removed") => {
                    super::tag_text(value)
                }
                Value::String(s) => s.clone(),
                Value::Object(_) | Value::Array(_) => format!("{value:#}"),
                Value::Number(n) if key == "revision" => format!("r{n}"),
                other => other.to_string(),
            };
            if !text.is_empty() {
                let key = match key.as_str() {
                    "artifact_change" => "file change",
                    "tags_added" => "Tags added",
                    "tags_removed" => "Tags removed",
                    _ => key,
                };
                lines.push(format!("{}    {text}", key.replace('_', " ")))
            }
        }
    }
    lines.join("\n\n")
}
impl App {
    pub(super) fn read_overview(&mut self, d: &Value) -> Result<()> {
        self.next = Value::Null;
        let projects = d["projects"]
            .as_array()
            .context("Missing workspace projects")?;
        self.loc.owner = json!({"projects":projects,"counts":d["counts"]});
        let unavailable: Vec<_> = projects
            .iter()
            .filter(|p| p["error"]["code"].is_string())
            .collect();
        if !unavailable.is_empty() {
            for row in &unavailable {
                if let Some(path) = row["project"].as_str() {
                    self.loc.owner["unavailable_projects"][path] = true.into();
                }
            }
            let names = unavailable
                .iter()
                .take(3)
                .filter_map(|p| p["project"].as_str())
                .map(|p| self.label(p))
                .collect::<Vec<_>>()
                .join(", ");
            let and_more = if unavailable.len() > 3 { ", …" } else { "" };
            let total = projects.len();
            let projects = crate::vocabulary::counted(total as u64, "project");
            let mut message = format!(
                "{} of {projects} unavailable: {names}{and_more}.",
                unavailable.len()
            );
            for row in &unavailable {
                let name = self.label(row["project"].as_str().context("Missing project path")?);
                let message_text = row["error"]["message"]
                    .as_str()
                    .context("Missing read error message")?;
                let fix = row["error"]["fix"]
                    .as_str()
                    .context("Missing read error fix")?;
                message.push_str(&format!("\n{name}: {message_text}\n{fix}"));
            }
            message.push_str("  r retry");
            if total == unavailable.len() {
                if !self.rows.is_empty() {
                    message.push_str(" Showing previously loaded work.");
                }
                self.loc.owner["unavailable_notice"] = message.into();
                return Ok(());
            }
            self.loc.owner["unavailable_notice"] = message.into();
        }
        self.rows.clear();
        self.needs_you(d)?;
        self.loc.index = self.loc.index.min(self.rows.len().saturating_sub(1));
        Ok(())
    }
    fn needs_you(&mut self, data: &Value) -> Result<()> {
        let open_decisions = data["counts"]["open_decisions"]
            .as_u64()
            .context("Missing or invalid counts.open_decisions in workspace overview")?;
        data["counts"]["blocked"]
            .as_u64()
            .context("Missing or invalid counts.blocked in workspace overview")?;
        let mut seen = std::collections::HashSet::new();
        let mut counts = [0; NEEDS_SECTIONS.len()];
        for (group, (key, title)) in NEEDS_SECTIONS.into_iter().enumerate() {
            let decisions = key == DECISIONS_OPEN;
            let roots = key == IN_PROGRESS_ROOTS;
            let first = self.rows.len();
            for value in data[key].as_array().into_iter().flatten() {
                if roots && value["type"] == "decision" {
                    continue;
                }
                let project = &value["project"];
                let id = owner_id(value);
                if !seen.insert((project, id)) {
                    continue;
                }
                counts[group] += 1;
                if decisions && counts[group] > self.decision_limit {
                    continue;
                }
                let mut row = value.clone();
                row["queue"] = if roots { "in_progress" } else { key }.into();
                self.rows.push(row);
            }
            let count = counts[group];
            if decisions {
                counts[group] = open_decisions as usize;
            }
            if first == self.rows.len() {
                continue;
            }
            self.rows[first]["section"] = title.into();
            if decisions && open_decisions > count.min(self.decision_limit) as u64 {
                let more = open_decisions - count.min(self.decision_limit) as u64;
                self.rows
                    .push(json!({"title":format!("{more} more in {title}"),"more_decisions":true}));
            }
        }
        self.loc.owner["needs_counts"] = json!(counts);
        Ok(())
    }

    pub(super) fn open_navigation(&mut self, row: &Value) -> Result<bool> {
        if row["type"] == "decision" && matches!(self.loc.view, View::Inbox(_) | View::Workspace) {
            self.location(View::Decision, self.item_project(row), row.clone());
            return Ok(true);
        }
        if self.loc.view == View::Decision {
            self.choose_decision(row)?;
            return Ok(true);
        }
        if self.loc.view == View::Workspace && row["more_decisions"] == true {
            self.location(
                View::Inbox(crate::tui::app::DecisionFilter::Open),
                self.loc.project.clone(),
                Value::Null,
            );
            return Ok(true);
        }
        if self.loc.view == View::History {
            let mut event = row
                .get("event")
                .filter(|e| e.is_object())
                .unwrap_or(row)
                .clone();
            if event["type"] == "created" && self.loc.owner["type"] == "decision" {
                event["task_type"] = json!("decision");
            }
            self.location(View::HistoryEvent, self.loc.project.clone(), event);
            return Ok(true);
        }
        Ok(false)
    }
}
