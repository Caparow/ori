use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub(crate) const FINDING_SEVERITIES: &[&str] = &["low", "medium", "high", "critical"];
pub(crate) const FINDING_STATUSES: &[&str] = &["Open", "Closed"];

#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", try_from = "Unchecked")]
pub(crate) enum Author {
    Owner {},
    Agent { agent: String, session: String },
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    deny_unknown_fields,
    expecting = r#"an author object: {"kind":"owner"} or {"kind":"agent","agent":"…","session":"…"}"#
)]
enum Unchecked {
    Owner {},
    Agent { agent: String, session: String },
}

impl TryFrom<Unchecked> for Author {
    type Error = anyhow::Error;

    fn try_from(value: Unchecked) -> Result<Self> {
        match value {
            Unchecked::Owner {} => Ok(Self::Owner {}),
            Unchecked::Agent { agent, session } => {
                ensure!(
                    !agent.trim().is_empty() && !session.trim().is_empty(),
                    "agent and session must both be nonblank"
                );
                Ok(Self::Agent { agent, session })
            }
        }
    }
}

impl Author {
    pub(crate) fn read(value: &Value) -> Result<Self> {
        serde_json::from_value(value.clone())
            .context("invalid_argument: expected an owner or an agent with agent and session")
    }
}

pub(crate) fn author_label(author: &Value) -> String {
    if author["kind"] == "owner" {
        "Owner".into()
    } else if let (Some(agent), Some(session)) =
        (author["agent"].as_str(), author["session"].as_str())
    {
        format!("{agent} (session {session})")
    } else {
        "Unknown".into()
    }
}

pub(crate) fn display_status(row: &Value) -> Option<&str> {
    let status = row["status"].as_str()?;
    if row["type"] == "decision" {
        Some(row["resolution"].as_str().unwrap_or(if status == "closed" {
            "answered"
        } else {
            "open"
        }))
    } else if status == "closed" && row["disposition"] == "rejected" {
        Some("rejected")
    } else {
        Some(status)
    }
}

pub(crate) const SEARCH_FIELDS: &[&str] = &[
    "id",
    "title",
    "question",
    "description",
    "requirements",
    "note",
    "next",
    "acceptance",
    "position",
    "assignee",
    "working_revision",
    "pr_url",
    "reference",
    "author",
    "agent",
    "session",
    "type",
    "status",
    "previous_status",
    "status_description",
    "finding_kind",
    "finding_status",
    "severity",
    "affected",
    "evidence",
    "disposition",
    "option",
    "answer",
    "reason",
    "log",
    "relation",
    "target",
    "origin",
    "destination",
    "checkpoint",
    "wait_key",
    "wait_reason",
    "result",
    "state",
    "pass_key",
    "assignment",
    "deadline",
    "outcome",
    "name",
    "filename",
    "location",
    "file",
];

pub(crate) const CLOSE_DISPOSITIONS: &[&str] = &["completed", "rejected"];
pub(crate) const ARCHIVE_DISPOSITIONS: &[&str] = &["completed", "cancelled", "superseded"];

pub(crate) fn counted(count: u64, singular: &str) -> String {
    format!("{count} {singular}{}", if count == 1 { "" } else { "s" })
}

const STATUS: &[(&str, &str, &str)] = &[
    ("planned", "Planned", "○"),
    ("in-progress", "In progress", "◐"),
    ("blocked", "Blocked", "■"),
    ("paused", "Paused", "‖"),
    ("closed", "Closed", "✓"),
];
const DECISION_STATES: &[(&str, &str, &str)] =
    &[("open", "Open", "?"), ("answered", "Answered", "✓")];

// Shown in place of "closed" for the matching close disposition; not a status.
const CLOSURE_STATES: &[(&str, &str, &str)] = &[("rejected", "Rejected", "✕")];

pub(crate) fn status_label(status: &str) -> &str {
    STATUS
        .iter()
        .chain(DECISION_STATES)
        .chain(CLOSURE_STATES)
        .find(|(key, _, _)| *key == status)
        .map_or(status, |(_, label, _)| label)
}

pub(crate) fn status_glyph(status: &str) -> &str {
    STATUS
        .iter()
        .chain(DECISION_STATES)
        .chain(CLOSURE_STATES)
        .find(|(key, _, _)| *key == status)
        .map_or("", |(_, _, glyph)| glyph)
}
const EVENTS: &[(&str, &str)] = &[
    ("created", "Task created"),
    ("updated", "Task updated"),
    ("note", "Note added"),
    ("log", "Log entry"),
    ("status", "Status changed"),
    ("move", "Task moved"),
    ("link", "Tasks linked"),
    ("unlink", "Tasks unlinked"),
    ("import", "Imported"),
    ("task_answer", "Decision answered"),
    ("task_reopen", "Decision reopened"),
    ("flow_start", "Flow started"),
    ("flow_pause", "Flow paused"),
    ("flow_await", "Flow awaiting input"),
    ("flow_resume", "Flow resumed"),
    ("flow_close", "Flow closed"),
    ("flow_budget_adopt", "Round budget set"),
    ("flow_pass_reserve", "Pass reserved"),
    ("flow_pass_finish", "Pass finished"),
    ("artifact_add", "Artifact added"),
    ("artifact_link", "Artifact linked"),
    ("artifact_replace", "Artifact replaced"),
    ("artifact_remove", "Artifact removed"),
    ("task_link", "Tasks linked"),
    ("task_unlink", "Tasks unlinked"),
    ("flow_retired", "Flow retired"),
    ("branch_archive", "Branch archived"),
    ("branch_reopen", "Branch reopened"),
    ("archive", "Task archived"),
    ("reopen", "Task reopened"),
];

const KINDS: &[(&str, &str)] = &[
    ("task", "Task"),
    ("milestone", "Milestone"),
    ("pull_request", "Pull request"),
    ("sub_task", "Subtask"),
    ("defect", "Defect"),
    ("backlog_item", "Backlog item"),
    ("decision", "Decision"),
];

pub(crate) fn kind_label(key: &str) -> &str {
    KINDS
        .iter()
        .find(|(kind, _)| *kind == key)
        .map_or(key, |(_, label)| label)
}

const RELATIONS: &[(&str, &str)] = &[
    ("block", "Blocks"),
    ("duplicate", "Duplicates"),
    ("relate", "Relates to"),
];
const FLOWS: &[(&str, &str)] = &[
    ("absent", "No flow"),
    ("running", "Running"),
    ("paused", "Paused"),
    ("waiting", "Awaiting input"),
    ("closed", "Closed"),
];
pub(crate) const ATTENTION_SECTIONS: [(&str, &str, &str); 4] = [
    ("decisions_open", "open_decisions", "Decisions waiting"),
    ("needs_input", "needs_input", "Needs input"),
    ("blocked", "blocked", "Blocked"),
    ("in_progress", "in_progress", "In progress"),
];

const COUNTS: &[(&str, &str)] = &[
    ("open_tasks", "Open top-level tasks"),
    ("open_decisions", "Open decisions"),
    ("blocked", "Blocked work at any depth"),
    ("in_progress", "Work in progress at any depth"),
    ("needs_input", "Work with an open decision"),
];

#[derive(Serialize)]
pub(crate) struct TaskViewSpec {
    pub tabs: &'static [&'static str],
}

pub(crate) const TASK_VIEW: TaskViewSpec = TaskViewSpec {
    tabs: &[
        "Description",
        "Children",
        "Decisions",
        "Notes",
        "Timeline",
        "Artifacts",
        "Links",
        "History",
        "More",
    ],
};

const ACTIONS: &[(&str, &str)] = &[
    ("task_update", "Edit"),
    ("status", "Change status"),
    ("task_add", "Add subtask"),
    ("add_root", "Add root task"),
    ("task_note", "Add note"),
    ("task_log", "Add log entry"),
    ("task_answer", "Answer"),
    ("task_reopen", "Reopen"),
    ("task_archive", "Archive"),
    ("task_move", "Move"),
];

pub(crate) fn timestamp(value: &str, now: std::time::SystemTime) -> String {
    let Ok(at) = chrono::DateTime::parse_from_rfc3339(value) else {
        return value.into();
    };
    let now: chrono::DateTime<chrono::Utc> = now.into();
    let seconds = (now.timestamp() - at.timestamp()).max(0);
    let age = match seconds {
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", seconds / 60),
        3600..86400 => format!("{} h ago", seconds / 3600),
        _ => format!("{} d ago", seconds / 86400),
    };
    format!(
        "{} ({age})",
        at.with_timezone(&chrono::Utc).format("%-d %b %Y %H:%M")
    )
}

pub(crate) fn event_time(event: &Value) -> String {
    let value = event["recorded_at"]
        .as_str()
        .or_else(|| event["recorded_date"].as_str())
        .unwrap_or("Undated");
    timestamp(value, std::time::SystemTime::now())
}

pub(crate) fn event_label(kind: &str) -> &str {
    EVENTS
        .iter()
        .find(|(key, _)| *key == kind)
        .map_or(kind, |(_, label)| label)
}

pub(crate) fn module() -> String {
    fn labels(items: &[(&str, &str)]) -> Value {
        Value::Object(
            items
                .iter()
                .map(|(key, label)| (key.to_string(), json!(label)))
                .collect(),
        )
    }
    let states: Vec<_> = STATUS.iter().map(|&(key, label, _)| (key, label)).collect();
    let decisions: Vec<_> = DECISION_STATES
        .iter()
        .map(|&(key, label, _)| (key, label))
        .collect();
    let closures: Vec<_> = CLOSURE_STATES
        .iter()
        .map(|&(key, label, _)| (key, label))
        .collect();
    let glyphs: Vec<_> = STATUS
        .iter()
        .chain(DECISION_STATES)
        .chain(CLOSURE_STATES)
        .map(|&(key, _, glyph)| (key, glyph))
        .collect();
    let mut module = String::new();
    let op = crate::operations::lookup("timeline").expect("registered timeline");
    let crate::operations::Kind::EnumList(types) = op.field("event").expect("event filter").kind
    else {
        unreachable!("timeline event types")
    };
    module.push_str(&format!("export const timelineTypes = {};\n", json!(types)));
    for (name, values) in [
        ("status", states.as_slice()),
        ("statusGlyphs", glyphs.as_slice()),
        ("events", EVENTS),
        ("decisions", decisions.as_slice()),
        ("closures", closures.as_slice()),
        ("kinds", KINDS),
        ("relations", RELATIONS),
        ("flows", FLOWS),
        ("counts", COUNTS),
        ("actions", ACTIONS),
    ] {
        module.push_str(&format!("export const {name} = {};\n", labels(values)));
    }
    module.push_str(&format!(
        "export const attentionSections = {};\n",
        json!(ATTENTION_SECTIONS)
    ));
    module.push_str(&format!(
        "export const closeDispositions = {};\nexport const archiveDispositions = {};\n",
        json!(CLOSE_DISPOSITIONS),
        json!(ARCHIVE_DISPOSITIONS)
    ));
    module.push_str(&format!("export const taskView = {};\n", json!(TASK_VIEW)));
    module.push_str(r#"export function authorLabel(value) {
  if (!value) return "Unknown";
  if (value.kind === "owner") return "Owner";
  if (typeof value.agent === "string" && typeof value.session === "string") return value.agent + " (session " + value.session + ")";
  return "Unknown";
}
export function timestamp(value, now = Date.now()) {
  if (!value) return "Undated";
  const instant = new Date(value);
  if (!value.includes("T") || Number.isNaN(instant.getTime())) return value;
  const exact = new Intl.DateTimeFormat("en-GB", {timeZone:"UTC",day:"numeric",month:"short",year:"numeric",
    hour:"2-digit",minute:"2-digit",hourCycle:"h23"}).formatToParts(instant).map(part => part.type === "month" ? part.value.slice(0, 3)
      : part.type === "literal" ? part.value.replace(",","") : part.value).join("");
  const seconds = Math.max(0, Math.floor((now - instant.getTime()) / 1000));
  const ago = seconds < 60 ? "just now" : seconds < 3600 ? Math.floor(seconds / 60) + " min ago"
    : seconds < 86400 ? Math.floor(seconds / 3600) + " h ago" : Math.floor(seconds / 86400) + " d ago";
  return exact + " (" + ago + ")";
}
"#);
    module
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_object_authors_explain_the_expected_shape() {
        for value in [Value::Null, json!("owner")] {
            let error = serde_json::from_value::<Author>(value).err().unwrap();
            assert!(
                error.to_string().contains("expected an author object"),
                "{error}"
            );
        }
    }

    #[test]
    fn rejected_closure_displays_as_rejected() {
        let rejected = json!({"type":"task","status":"closed","disposition":"rejected"});
        assert_eq!(display_status(&rejected), Some("rejected"));
        assert_eq!(status_label("rejected"), "Rejected");
        assert!(!status_glyph("rejected").is_empty());
        assert_ne!(status_glyph("rejected"), status_glyph("closed"));
        for row in [
            json!({"type":"task","status":"closed","disposition":"completed"}),
            json!({"type":"task","status":"closed","disposition":null}),
            json!({"type":"task","status":"closed"}),
        ] {
            assert_eq!(display_status(&row), Some("closed"));
        }
        let reopened = json!({"type":"task","status":"planned","disposition":"rejected"});
        assert_eq!(display_status(&reopened), Some("planned"));
        let decision = json!({"type":"decision","status":"closed","disposition":"rejected"});
        assert_eq!(display_status(&decision), Some("answered"));
        assert!(STATUS.iter().all(|(key, _, _)| *key != "rejected"));
    }

    #[test]
    fn vocabulary_covers_native_kinds_and_relations() {
        for kind in crate::operations::KINDS {
            assert!(KINDS.iter().any(|(k, _)| *k == kind));
        }
        for relation in crate::operations::RELATIONS {
            assert!(RELATIONS.iter().any(|(k, _)| *k == relation));
        }
        assert_ne!(event_label("note"), event_label("log"));
        assert_eq!(
            timestamp(
                "2026-12-14T20:15:00Z",
                chrono::DateTime::parse_from_rfc3339("2026-12-14T22:15:03Z")
                    .unwrap()
                    .into()
            ),
            "14 Dec 2026 20:15 (2 h ago)"
        );
    }
}
