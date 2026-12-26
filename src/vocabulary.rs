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

pub(crate) fn project_name(project: &str) -> &str {
    std::path::Path::new(project)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(project)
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

pub(crate) fn normalize_tags(values: &[String]) -> Result<Vec<String>> {
    let mut tags = Vec::with_capacity(values.len());
    for value in values {
        let tag = value.trim().to_ascii_lowercase();
        ensure!(
            tag.len() <= 48
                && tag
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_alphanumeric)
                && tag
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')),
            crate::error::OriError::invalid_input(
                "Invalid task tag.",
                "Use lowercase letters, digits, '.', '_' or '-' (1–48 chars), starting with a letter or digit."
            )
        );
        tags.push(tag);
    }
    tags.sort_unstable();
    tags.dedup();
    Ok(tags)
}

pub(crate) const REVIEW_VERDICTS: &[&str] = &["pass", "fail", "changes_requested", "blocked"];
pub(crate) const REVIEW_TEXT_CHARS: usize = 512;
pub(crate) const REVIEW_FIELDS: [&str; 3] = ["lens", "verdict", "revision_reviewed"];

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
    "tag",
    "working_revision",
    "lens",
    "verdict",
    "revision_reviewed",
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

type StatusRow = (&'static str, &'static str, &'static str, Motion);

const STATUS: &[StatusRow] = &[
    ("planned", "Planned", "○", Motion::Still),
    ("in-progress", "In progress", "◐", Motion::Still),
    ("blocked", "Blocked", "■", Motion::Glow),
    ("paused", "Paused", "◇", Motion::Glow),
    ("closed", "Closed", "✓", Motion::Still),
];
const DECISION_STATES: &[StatusRow] = &[
    ("open", "Open", "?", Motion::Still),
    ("answered", "Answered", "✓", Motion::Still),
];

// Shown in place of "closed" for the matching close disposition; not a status.
const CLOSURE_STATES: &[StatusRow] = &[("rejected", "Rejected", "✕", Motion::Still)];

fn status_rows() -> impl Iterator<Item = &'static StatusRow> {
    STATUS.iter().chain(DECISION_STATES).chain(CLOSURE_STATES)
}

fn status_entry(status: &str) -> Option<&'static StatusRow> {
    status_rows().find(|(key, _, _, _)| *key == status)
}

pub(crate) fn status_label(status: &str) -> &str {
    status_entry(status).map_or(status, |(_, label, _, _)| label)
}

pub(crate) fn status_glyph(status: &str) -> &str {
    status_entry(status).map_or("", |(_, _, glyph, _)| glyph)
}

/// How a state's glyph moves in a terminal: a stopped state that needs someone glows, the live
/// state spins, resting and ended states stay still.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Motion {
    Still,
    Spin,
    Glow,
}

/// The frames of the spinning glyph of a running flow; its still form is `●`.
pub(crate) const SPIN_FRAMES: [&str; 4] = ["◐", "◓", "◑", "◒"];

const FLOW_GLYPHS: &[(&str, &str, Motion)] = &[
    ("absent", "◌", Motion::Still),
    ("running", "●", Motion::Spin),
    ("waiting", "◐", Motion::Glow),
    ("paused", "◇", Motion::Glow),
    ("closed", "✓", Motion::Still),
];

pub(crate) fn status_motion(status: &str) -> Motion {
    status_entry(status).map_or(Motion::Still, |(_, _, _, motion)| *motion)
}

pub(crate) fn flow_state(row: &Value) -> &str {
    row["flow_state"].as_str().unwrap_or("absent")
}

fn flow_entry(state: &str) -> &'static (&'static str, &'static str, Motion) {
    FLOW_GLYPHS
        .iter()
        .find(|(key, _, _)| *key == state)
        .unwrap_or_else(|| panic!("unknown flow state {state:?}"))
}

/// The still glyph of a flow state; a task without a flow has the state `absent`.
pub(crate) fn flow_glyph(state: &str) -> &'static str {
    flow_entry(state).1
}

pub(crate) fn flow_motion(state: &str) -> Motion {
    flow_entry(state).2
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
    ("artifact_add", "File added"),
    ("artifact_link", "File linked"),
    ("artifact_replace", "File replaced"),
    ("artifact_remove", "File removed"),
    ("task_link", "Tasks linked"),
    ("task_unlink", "Tasks unlinked"),
    ("flow_retired", "Flow retired"),
    ("branch_archive", "Branch archived"),
    ("branch_reopen", "Branch restored"),
    ("archive", "Task archived"),
    ("reopen", "Task restored"),
];

/// Verb of a timeline sentence per event type (book S30). `status` is used only when the
/// event carries no `new_status`; otherwise the sentence is built from the status words.
pub(crate) const EVENT_VERBS: &[(&str, &str)] = &[
    ("created", "created"),
    ("updated", "edited"),
    ("note", "added a note to"),
    ("log", "logged progress on"),
    ("status", "changed status of"),
    ("task_answer", "answered"),
    ("task_reopen", "reopened the decision"),
    ("archive", "archived"),
    ("branch_archive", "archived"),
    ("reopen", "restored"),
    ("branch_reopen", "restored"),
    ("move", "moved"),
    ("import", "imported"),
    ("task_link", "linked"),
    ("task_unlink", "unlinked"),
    ("artifact_add", "stored"),
    ("artifact_replace", "replaced"),
    ("artifact_link", "linked"),
    ("artifact_remove", "removed"),
    ("flow_start", "started a flow on"),
    ("flow_pause", "paused the flow on"),
    ("flow_await", "is waiting for a reply on"),
    ("flow_resume", "resumed the flow on"),
    ("flow_close", "closed the flow on"),
    ("flow_retired", "retired the flow on"),
    ("flow_budget_adopt", "set a budget on"),
    ("flow_pass_reserve", "started pass"),
    ("flow_pass_finish", "finished pass"),
];

/// Overrides of `EVENT_VERBS` when the task of the event is a decision.
pub(crate) const DECISION_EVENT_VERBS: &[(&str, &str)] = &[("created", "asked")];

/// Overrides of `EVENT_VERBS` when the actor is the owner, who reads as "You" (book S10).
pub(crate) const OWNER_EVENT_VERBS: &[(&str, &str)] =
    &[("flow_await", "are waiting for a reply on")];

pub(crate) struct TimelineGroup {
    pub key: &'static str,
    pub label: &'static str,
    pub events: &'static [&'static str],
    pub default: bool,
}

/// Timeline filter groups in the order of book S29.
pub(crate) const TIMELINE_GROUPS: &[TimelineGroup] = &[
    TimelineGroup {
        key: "status",
        label: "Status",
        events: &["status"],
        default: true,
    },
    TimelineGroup {
        key: "notes",
        label: "Notes",
        events: &["note"],
        default: true,
    },
    TimelineGroup {
        key: "logs",
        label: "Logs",
        events: &["log"],
        default: false,
    },
    TimelineGroup {
        key: "decisions",
        label: "Decisions",
        events: &["created", "task_answer", "task_reopen"],
        default: true,
    },
    TimelineGroup {
        key: "files",
        label: "Files",
        events: &[
            "artifact_add",
            "artifact_replace",
            "artifact_link",
            "artifact_remove",
        ],
        default: true,
    },
    TimelineGroup {
        key: "flows",
        label: "Flows",
        events: &[
            "flow_start",
            "flow_pause",
            "flow_await",
            "flow_resume",
            "flow_close",
            "flow_retired",
            "flow_budget_adopt",
            "flow_pass_reserve",
            "flow_pass_finish",
        ],
        default: true,
    },
    TimelineGroup {
        key: "lifecycle",
        label: "Lifecycle",
        events: &[
            "created",
            "updated",
            "archive",
            "reopen",
            "branch_archive",
            "branch_reopen",
            "move",
            "task_link",
            "task_unlink",
            "import",
        ],
        default: true,
    },
];

/// Group of a `created` event: a decision's creation is in Decisions, any other in Lifecycle.
pub(crate) struct CreatedGroups {
    pub decision: &'static str,
    pub otherwise: &'static str,
}

pub(crate) const CREATED_GROUPS: CreatedGroups = CreatedGroups {
    decision: "decisions",
    otherwise: "lifecycle",
};

const KINDS: &[(&str, &str)] = &[
    ("task", "Task"),
    ("milestone", "Milestone"),
    ("pull_request", "Pull request"),
    ("sub_task", "Subtask"),
    ("defect", "Defect"),
    ("backlog_item", "Backlog item"),
    ("decision", "Decision"),
];

pub(crate) fn filter_value(field: &str, label: &str) -> &'static str {
    KINDS
        .iter()
        .map(|&(key, name)| ("type", key, name))
        .chain(
            STATUS
                .iter()
                .map(|&(key, name, _, _)| ("status", key, name)),
        )
        .chain(FLOWS.iter().map(|&(key, name)| ("flow_state", key, name)))
        .find_map(|(filter, key, name)| (filter == field && name == label).then_some(key))
        .unwrap_or_else(|| panic!("task filter label {field}={label}"))
}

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
pub(crate) const FLOWS: &[(&str, &str)] = &[
    ("absent", "No flow"),
    ("running", "Running"),
    ("paused", "Paused"),
    ("waiting", "Waiting"),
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
    let states: Vec<_> = STATUS
        .iter()
        .map(|&(key, label, _, _)| (key, label))
        .collect();
    let decisions: Vec<_> = DECISION_STATES
        .iter()
        .map(|&(key, label, _, _)| (key, label))
        .collect();
    let closures: Vec<_> = CLOSURE_STATES
        .iter()
        .map(|&(key, label, _, _)| (key, label))
        .collect();
    let glyphs: Vec<_> = status_rows()
        .map(|&(key, _, glyph, _)| (key, glyph))
        .collect();
    let flow_glyphs: Vec<_> = FLOW_GLYPHS
        .iter()
        .map(|&(key, glyph, _)| (key, glyph))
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
        ("flowGlyphs", flow_glyphs.as_slice()),
        ("events", EVENTS),
        ("eventVerbs", EVENT_VERBS),
        ("decisionEventVerbs", DECISION_EVENT_VERBS),
        ("ownerEventVerbs", OWNER_EVENT_VERBS),
        (
            "createdGroups",
            &[
                ("decision", CREATED_GROUPS.decision),
                ("other", CREATED_GROUPS.otherwise),
            ],
        ),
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
    module.push_str(&format!(
        "export const spinFrames = {};\n",
        json!(SPIN_FRAMES)
    ));
    let groups: Vec<_> = TIMELINE_GROUPS
        .iter()
        .map(|group| {
            json!({"key": group.key, "label": group.label, "events": group.events, "default": group.default})
        })
        .collect();
    module.push_str(&format!(
        "export const timelineGroups = {};\n",
        json!(groups)
    ));
    module.push_str(r#"export function displayStatus(row) {
  if (typeof row.status !== "string") return undefined;
  if (row.type === "decision") return row.resolution ?? (row.status === "closed" ? "answered" : "open");
  return row.status === "closed" && row.disposition === "rejected" ? "rejected" : row.status;
}
export function authorLabel(value) {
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
    fn status_lookups_match_each_row() {
        for &(key, label, glyph, motion) in [STATUS, DECISION_STATES, CLOSURE_STATES]
            .into_iter()
            .flatten()
        {
            assert_eq!(status_label(key), label, "{key}");
            assert_eq!(status_glyph(key), glyph, "{key}");
            assert_eq!(status_motion(key), motion, "{key}");
        }
        assert_eq!(status_label("x"), "x");
        assert_eq!(status_glyph("x"), "");
        assert_eq!(status_motion("x"), Motion::Still);
    }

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
        assert!(STATUS.iter().all(|(key, _, _, _)| *key != "rejected"));
    }

    fn exported(name: &str) -> Value {
        let module = module();
        let prefix = format!("export const {name} = ");
        let line = module
            .lines()
            .find_map(|line| line.strip_prefix(&prefix))
            .unwrap_or_else(|| panic!("module exports no {name}"));
        serde_json::from_str(line.strip_suffix(';').expect("terminated export")).unwrap()
    }

    #[test]
    fn module_exports_event_verbs_and_timeline_groups() {
        let verbs = exported("eventVerbs");
        assert_eq!(verbs["note"], "added a note to");
        assert_eq!(verbs["flow_await"], "is waiting for a reply on");
        assert_eq!(verbs["status"], "changed status of");
        assert_eq!(exported("decisionEventVerbs"), json!({"created": "asked"}));
        assert_eq!(
            exported("ownerEventVerbs"),
            json!({"flow_await": "are waiting for a reply on"})
        );
        assert_eq!(
            exported("createdGroups"),
            json!({"decision": "decisions", "other": "lifecycle"})
        );
        let groups = exported("timelineGroups");
        let groups = groups.as_array().unwrap();
        let keys: Vec<_> = groups.iter().map(|g| g["key"].as_str().unwrap()).collect();
        assert_eq!(
            keys,
            [
                "status",
                "notes",
                "logs",
                "decisions",
                "files",
                "flows",
                "lifecycle"
            ]
        );
        let defaults: Vec<_> = groups.iter().map(|g| g["default"] == true).collect();
        assert_eq!(defaults, [true, true, false, true, true, true, true]);
        let in_groups = |event: &str| {
            groups
                .iter()
                .filter(|g| g["events"].as_array().unwrap().iter().any(|e| e == event))
                .count()
        };
        for event in exported("timelineTypes").as_array().unwrap() {
            let event = event.as_str().unwrap();
            let expected = if event == "created" { 2 } else { 1 };
            assert_eq!(in_groups(event), expected, "{event}");
            assert!(verbs.get(event).is_some(), "{event} has no verb");
        }
    }

    #[test]
    fn rejected_fixture_reads_as_rejected() {
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/fixtures/rejected-task.json")).unwrap();
        let label = |row: Value| status_label(display_status(&row).unwrap()).to_owned();
        assert_eq!(label(fixture["task"].clone()), fixture["expected"]["task"]);
        for name in ["status_event", "reopen_event"] {
            let event = &fixture[name];
            let from = label(json!({
                "type": event["task_type"],
                "status": event["previous_status"],
                "disposition": event["previous_disposition"],
            }));
            let to = label(json!({
                "type": event["task_type"],
                "status": event["new_status"],
                "disposition": event["patch"]["disposition"],
            }));
            assert_eq!(
                format!("changed status from {from} to {to} on"),
                fixture["expected"][name]
            );
        }
    }

    #[test]
    fn module_exports_flow_glyphs_and_spin_frames() {
        let glyphs = exported("flowGlyphs");
        let expected: Value = FLOW_GLYPHS
            .iter()
            .map(|&(state, glyph, _)| (state, json!(glyph)))
            .collect();
        assert_eq!(glyphs, expected);
        for (state, _) in FLOWS {
            assert_eq!(glyphs[state], flow_glyph(state), "{state}");
        }
        assert_eq!(exported("spinFrames"), json!(SPIN_FRAMES));
    }

    #[test]
    fn flow_waiting_reads_waiting() {
        assert_eq!(exported("flows")["waiting"], "Waiting");
    }

    #[test]
    fn event_labels_follow_the_book_words() {
        for (event, label) in [
            ("artifact_add", "File added"),
            ("artifact_link", "File linked"),
            ("artifact_replace", "File replaced"),
            ("artifact_remove", "File removed"),
            ("reopen", "Task restored"),
            ("branch_reopen", "Branch restored"),
        ] {
            assert_eq!(event_label(event), label, "{event}");
            assert_eq!(exported("events")[event], label, "{event}");
        }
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
