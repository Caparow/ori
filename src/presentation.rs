use serde::Serialize;
use serde_json::Value;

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

pub(crate) fn tag_list(row: &Value, key: &str) -> Vec<String> {
    row[key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|tag| format!("#{tag}"))
        .collect()
}

pub(crate) fn tag_edit(row: &Value, task: &str) -> Option<String> {
    if row["type"] != "updated"
        || (row.get("tags_added").is_none() && row.get("tags_removed").is_none())
    {
        return None;
    }
    if row["patch"]
        .as_object()
        .is_some_and(|patch| !patch.is_empty())
    {
        return Some(format!("edited {task}"));
    }
    let added = tag_list(row, "tags_added");
    let removed = tag_list(row, "tags_removed");
    let preview = |tags: &[String], prefix: &str, limit: usize| {
        let mut shown = tags
            .iter()
            .take(limit)
            .map(|t| format!("{prefix}{t}"))
            .collect::<Vec<_>>()
            .join(", ");
        if tags.len() > limit {
            shown.push_str(&format!(" +{} more", tags.len() - limit));
        }
        shown
    };
    let noun = |tags: &[String]| if tags.len() == 1 { "tag" } else { "tags" };
    match (added.is_empty(), removed.is_empty()) {
        (false, true) => Some(format!(
            "added {} {} on {task}",
            noun(&added),
            preview(&added, "", 3)
        )),
        (true, false) => Some(format!(
            "removed {} {} from {task}",
            noun(&removed),
            preview(&removed, "", 3)
        )),
        (false, false) => Some(format!(
            "updated tags ({}, {}) on {task}",
            preview(&added, "+", 2),
            preview(&removed, "-", 2)
        )),
        (true, true) => None,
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

pub(crate) fn counted(count: u64, singular: &str) -> String {
    format!("{count} {singular}{}", if count == 1 { "" } else { "s" })
}

type StatusRow = (&'static str, &'static str, &'static str, Motion);

pub(crate) const STATUS: &[StatusRow] = &[
    ("planned", "Planned", "○", Motion::Still),
    ("in-progress", "In progress", "◐", Motion::Still),
    ("blocked", "Blocked", "■", Motion::Glow),
    ("paused", "Paused", "◇", Motion::Glow),
    ("closed", "Closed", "✓", Motion::Still),
];
pub(crate) const DECISION_STATES: &[StatusRow] = &[
    ("open", "Open", "?", Motion::Still),
    ("answered", "Answered", "✓", Motion::Still),
];

// Shown in place of "closed" for the matching close disposition; not a status.
pub(crate) const CLOSURE_STATES: &[StatusRow] = &[("rejected", "Rejected", "✕", Motion::Still)];

pub(crate) fn status_rows() -> impl Iterator<Item = &'static StatusRow> {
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

pub(crate) const FLOW_GLYPHS: &[(&str, &str, Motion)] = &[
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
pub(crate) const EVENTS: &[(&str, &str)] = &[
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

const fn timeline_group(
    group: crate::vocabulary::TimelineGroup,
    label: &'static str,
    default: bool,
) -> TimelineGroup {
    TimelineGroup {
        key: group.key,
        label,
        events: group.events,
        default,
    }
}

/// Timeline filter groups in the order of book S29.
pub(crate) const TIMELINE_GROUPS: &[TimelineGroup] = {
    use crate::vocabulary::TimelineGroup as Group;
    &[
        timeline_group(Group::STATUS, "Status", true),
        timeline_group(Group::NOTES, "Notes", true),
        timeline_group(Group::LOGS, "Logs", false),
        timeline_group(Group::DECISIONS, "Decisions", true),
        timeline_group(Group::FILES, "Files", true),
        timeline_group(Group::FLOWS, "Flows", true),
        timeline_group(Group::LIFECYCLE, "Lifecycle", true),
    ]
};

pub(crate) const KINDS: &[(&str, &str)] = &[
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

pub(crate) const RELATIONS: &[(&str, &str)] = &[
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
pub(crate) const ATTENTION_SECTIONS: [(&str, &str); 4] = [
    ("decisions_open", "Decisions waiting"),
    ("needs_input", "Needs input"),
    ("blocked", "Blocked"),
    ("in_progress", "In progress"),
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

pub(crate) const ACTIONS: &[(&str, &str)] = &[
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{browser::vocabulary::module, vocabulary::Author};
    use serde_json::json;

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
    fn timeline_types_match_the_registered_event_filter() {
        let timeline = crate::operations::lookup("timeline").unwrap();
        let crate::operations::Kind::EnumList(events) = timeline.field("event").unwrap().kind
        else {
            panic!("expected timeline event filter");
        };
        assert_eq!(exported("timelineTypes"), json!(events));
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
        use crate::vocabulary;
        for kind in vocabulary::KINDS {
            assert!(KINDS.iter().any(|(k, _)| *k == kind));
        }
        for relation in vocabulary::RELATIONS {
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
