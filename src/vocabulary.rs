use crate::error::{ErrorCode, OriError};
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, FixedOffset, SecondsFormat};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

fn invalid(message: impl std::fmt::Display) -> anyhow::Error {
    let detail = format!("invalid_argument: {message}");
    anyhow::Error::new(OriError::new(ErrorCode::InvalidArgument, message)).context(detail)
}

pub(crate) fn utc_instant(value: &str) -> Result<String> {
    let time = DateTime::parse_from_rfc3339(value)
        .map_err(|_| invalid("expected an RFC3339 timestamp"))?
        .to_utc();
    Ok(time.to_rfc3339_opts(SecondsFormat::Nanos, true))
}

pub(crate) fn timeline_window(
    since: Option<&str>,
    until: Option<&str>,
) -> Result<(Option<String>, Option<String>)> {
    let since = since.map(utc_instant).transpose()?;
    let until = until.map(utc_instant).transpose()?;
    if let (Some(start), Some(end)) = (&since, &until) {
        ensure!(start < end, invalid("since must precede until"));
    }
    Ok((since, until))
}

pub(crate) fn timeline_scope(all: bool, task: bool, descendants: bool) -> Result<()> {
    ensure!(!all || !task, invalid("task requires a project"));
    ensure!(!descendants || task, invalid("descendants requires a task"));
    Ok(())
}

pub(crate) fn search_scope(
    owner_only: bool,
    task: bool,
    since: Option<&str>,
    until: Option<&str>,
) -> Result<[Option<DateTime<FixedOffset>>; 2]> {
    ensure!(!owner_only || task, invalid("owner_only requires task"));
    let bound = |value: Option<&str>| {
        value
            .map(DateTime::parse_from_rfc3339)
            .transpose()
            .map_err(|_| invalid("expected RFC3339 date and time"))
    };
    let (since, until) = (bound(since)?, bound(until)?);
    ensure!(
        since.zip(until).is_none_or(|(s, u)| s < u),
        invalid("since must precede until")
    );
    Ok([since, until])
}

pub(crate) fn task_filters(args: &Map<String, Value>) -> Result<()> {
    ensure!(
        ["task", "parent", "root"]
            .iter()
            .filter(|k| args.get(**k).is_some_and(|v| v != false))
            .count()
            <= 1,
        invalid("choose task, parent or root")
    );
    ensure!(
        args.get("attention").and_then(Value::as_str) != Some("in_progress_roots")
            || args.get("root") == Some(&Value::Bool(true)),
        invalid("in_progress_roots requires root=true")
    );
    if args.get("tree_context") == Some(&Value::Bool(true)) {
        ensure!(
            ["type", "status", "flow_state", "tag", "words", "text"]
                .iter()
                .any(|key| args.get(*key).is_some_and(|v| !v.is_null())),
            invalid("tree_context requires type, status, flow_state, tag, text or words")
        );
        ensure!(
            !args.contains_key("parent")
                && ["root", "children"]
                    .iter()
                    .all(|key| args.get(*key) != Some(&Value::Bool(true))),
            invalid("tree_context cannot be combined with root, children or parent")
        );
    }
    Ok(())
}

pub(crate) fn finding_fields(args: &Map<String, Value>, finding: bool) -> Result<()> {
    if !finding {
        for field in [
            "finding_status",
            "severity",
            "blocking",
            "evidence",
            "affected",
            "artifact",
            "artifact_owner",
            "artifact_revision",
        ] {
            ensure!(
                !args.contains_key(field),
                invalid(format!("{field} requires a finding"))
            );
        }
    }
    Ok(())
}

pub(crate) fn task_creation(args: &Map<String, Value>, kind: &str) -> Result<()> {
    ensure!(
        kind == "decision" || !args.contains_key("options"),
        invalid("options require a decision")
    );
    ensure!(
        kind != "decision" || args.get("status").is_none_or(|s| s != "closed"),
        invalid("use task_answer to close a question")
    );
    finding_fields(args, matches!(kind, "defect" | "backlog_item"))
}

pub(crate) const KINDS: [&str; 7] = [
    "task",
    "milestone",
    "pull_request",
    "sub_task",
    "defect",
    "backlog_item",
    "decision",
];

pub fn valid_address_label(label: &str) -> bool {
    label.len() <= 255 && valid_label(label)
}

fn valid_label(label: &str) -> bool {
    label
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

pub(crate) const RELATIONS: [&str; 3] = ["duplicate", "block", "relate"];
pub(crate) const STATUS_VALUES: &[&str] =
    &["planned", "in-progress", "blocked", "paused", "closed"];
pub(crate) const FLOW_STATES: &[&str] = &["running", "waiting", "paused", "closed"];
pub(crate) const FLOW_FILTERS: &[&str] = &["running", "waiting", "paused", "closed", "active"];

pub(crate) const TIMELINE_EVENTS: &[&str] = &[
    "created",
    "updated",
    "status",
    "note",
    "log",
    "task_answer",
    "task_reopen",
    "archive",
    "reopen",
    "branch_archive",
    "branch_reopen",
    "move",
    "task_link",
    "task_unlink",
    "import",
    "artifact_add",
    "artifact_replace",
    "artifact_link",
    "artifact_remove",
    "flow_start",
    "flow_pause",
    "flow_await",
    "flow_resume",
    "flow_close",
    "flow_retired",
    "flow_budget_adopt",
    "flow_pass_reserve",
    "flow_pass_finish",
];

pub(crate) struct TimelineGroup {
    pub key: &'static str,
    pub events: &'static [&'static str],
}

impl TimelineGroup {
    pub const STATUS: Self = Self {
        key: "status",
        events: &["status"],
    };
    pub const NOTES: Self = Self {
        key: "notes",
        events: &["note"],
    };
    pub const LOGS: Self = Self {
        key: "logs",
        events: &["log"],
    };
    pub const DECISIONS: Self = Self {
        key: "decisions",
        events: &["created", "task_answer", "task_reopen"],
    };
    pub const FILES: Self = Self {
        key: "files",
        events: &[
            "artifact_add",
            "artifact_replace",
            "artifact_link",
            "artifact_remove",
        ],
    };
    pub const FLOWS: Self = Self {
        key: "flows",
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
    };
    pub const LIFECYCLE: Self = Self {
        key: "lifecycle",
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
    };
}

pub(crate) const TIMELINE_GROUPS: &[TimelineGroup] = &[
    TimelineGroup::STATUS,
    TimelineGroup::NOTES,
    TimelineGroup::LOGS,
    TimelineGroup::DECISIONS,
    TimelineGroup::FILES,
    TimelineGroup::FLOWS,
    TimelineGroup::LIFECYCLE,
];

/// Group of a `created` event: a decision's creation is in Decisions, any other in Lifecycle.
pub(crate) struct CreatedGroups {
    pub decision: &'static str,
    pub otherwise: &'static str,
}

pub(crate) const CREATED_GROUPS: CreatedGroups = CreatedGroups {
    decision: TimelineGroup::DECISIONS.key,
    otherwise: TimelineGroup::LIFECYCLE.key,
};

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

pub(crate) fn normalize_tags(values: &[String]) -> Result<Vec<String>> {
    let mut tags = Vec::with_capacity(values.len());
    for value in values {
        let tag = value.trim().to_ascii_lowercase();
        ensure!(
            tag.len() <= 48 && valid_label(&tag),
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

pub(crate) const MAX_TAGS_PER_TASK: usize = 16;

pub(crate) fn check_limit(count: usize) -> Result<()> {
    ensure!(
        count <= MAX_TAGS_PER_TASK,
        invalid(format!("a task can have at most {MAX_TAGS_PER_TASK} tags"))
    );
    Ok(())
}

pub(crate) fn tag_argument(args: &Map<String, Value>, key: &str) -> Result<Option<Vec<String>>> {
    let Some(value) = args.get(key) else {
        return Ok(None);
    };
    let values: Vec<String> = serde::Deserialize::deserialize(value)
        .with_context(|| invalid(format!("expected {key} to be a list of strings")))?;
    ensure!(
        key == "tags" || !values.is_empty(),
        invalid(format!("{key} must not be empty"))
    );
    Ok(Some(normalize(
        &values,
        matches!(key, "tags" | "add_tags"),
    )?))
}

pub(crate) enum TagEdit {
    Replace(Vec<String>),
    Modify {
        add: Vec<String>,
        remove: Vec<String>,
    },
}

pub(crate) fn tag_edit(args: &Map<String, Value>) -> Result<Option<TagEdit>> {
    if args.contains_key("tags") {
        ensure!(
            !args.contains_key("add_tags") && !args.contains_key("remove_tags"),
            invalid("tags cannot be combined with add_tags or remove_tags")
        );
        return Ok(tag_argument(args, "tags")?.map(TagEdit::Replace));
    }
    let add = tag_argument(args, "add_tags")?.unwrap_or_default();
    let remove = tag_argument(args, "remove_tags")?.unwrap_or_default();
    if add.is_empty() && remove.is_empty() {
        return Ok(None);
    }
    ensure!(
        add.iter().all(|tag| remove.binary_search(tag).is_err()),
        invalid("add_tags and remove_tags must not overlap")
    );
    Ok(Some(TagEdit::Modify { add, remove }))
}

pub(crate) fn tag_scope(args: &Map<String, Value>) -> Result<()> {
    if let Some(view) = args.get("view") {
        ensure!(
            matches!(view.as_str(), Some("current" | "all" | "archived")),
            invalid("expected current, all or archived")
        );
        ensure!(
            !args.contains_key("active_only") && !args.contains_key("archived"),
            invalid("view cannot be combined with active_only or archived")
        );
    }
    Ok(())
}

pub(crate) fn normalize(values: &[String], enforce_limit: bool) -> Result<Vec<String>> {
    let tags = normalize_tags(values)?;
    if enforce_limit {
        check_limit(tags.len())?;
    }
    Ok(tags)
}

pub(crate) const REVIEW_VERDICTS: &[&str] = &["pass", "fail", "changes_requested", "blocked"];
pub(crate) const REVIEW_TEXT_CHARS: usize = 512;
pub(crate) const REVIEW_FIELDS: [&str; 3] = ["lens", "verdict", "revision_reviewed"];

pub(crate) const SEARCH_MODES: &[&str] = &["ranked", "words", "exact", "regex", "semantic"];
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
