use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ErrorCode {
    InvalidArgument,
    NotFound,
    UnregisteredProject,
    ProjectUnavailable,
    Conflict,
    CursorInvalid,
    CursorStale,
    InvalidTransition,
    OpenPasses,
    ExternalReference,
    IntegrityError,
    BudgetExhausted,
    DeadlineReached,
    MoveInProgress,
    DaemonUnreachable,
    Internal,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct OriError {
    pub code: ErrorCode,
    pub message: String,
    pub fix: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// For an unreadable project: the reason after the message's lead-in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
}

impl fmt::Display for OriError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.message, self.fix)
    }
}

impl std::error::Error for OriError {}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Refusal(ErrorCode, &'static str, &'static str);

impl Refusal {
    pub(crate) const CONTINUATION_TOO_LONG: Self = Self(
        ErrorCode::CursorInvalid,
        "generated continuation exceeded the length limit",
        "Narrow the query scope.",
    );
    pub(crate) const OPEN_DECISION: Self = Self(
        ErrorCode::Conflict,
        "an open decision in the active subtree requires an answer",
        "Answer or close the open decision first.",
    );
    pub(crate) const TASK_ARCHIVED: Self = Self(
        ErrorCode::Conflict,
        "task archived",
        "Restore the task before changing it.",
    );
    pub(crate) const UNFINISHED_DESCENDANTS: Self = Self(
        ErrorCode::Conflict,
        "unfinished descendants",
        "Close the unfinished descendants first.",
    );
    pub(crate) const UNFINISHED_PASS: Self = Self(
        ErrorCode::OpenPasses,
        "unfinished pass",
        "Finish the active pass first.",
    );
    pub(crate) const NONTERMINAL_FLOW: Self = Self(
        ErrorCode::InvalidTransition,
        "nonterminal flow",
        "Close the open flow first.",
    );
    pub(crate) const DECISION_RESOLUTION: Self = Self(
        ErrorCode::InvalidArgument,
        "use task_answer or task_reopen to change question resolution",
        "Answer or reopen the decision, or archive its top-level task.",
    );
    pub(crate) const TOP_LEVEL_REQUIRED: Self = Self(
        ErrorCode::InvalidArgument,
        "archive and restore require a top-level task",
        "Select the top-level task.",
    );
    pub(crate) const ARCHIVE_DISPOSITION: Self = Self(
        ErrorCode::InvalidArgument,
        "choose a disposition of completed, cancelled, or superseded",
        "Choose an archive disposition of completed, cancelled, or superseded.",
    );
    pub(crate) const CLOSE_DISPOSITION: Self = Self(
        ErrorCode::InvalidArgument,
        "unknown close disposition",
        "Choose a listed close disposition.",
    );
    pub(crate) const TASK_STATUS: Self = Self(
        ErrorCode::InvalidArgument,
        "status must be planned, in-progress, blocked, paused or closed",
        "Choose a listed task status.",
    );
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = serde_json::to_value(self.0).expect("error code serializes");
        write!(f, "{}: {}", code.as_str().unwrap(), self.1)
    }
}

impl std::error::Error for Refusal {}

impl From<Refusal> for OriError {
    fn from(Refusal(code, message, fix): Refusal) -> Self {
        Self {
            code,
            message: message.into(),
            fix: fix.into(),
            detail: None,
            cause: None,
        }
    }
}

impl OriError {
    pub(crate) fn new(code: ErrorCode, message: impl ToString) -> Self {
        use ErrorCode::*;
        let message = message.to_string();
        let fix = match code {
            NotFound => "Check the identifier and project.",
            UnregisteredProject => "Register it with `ori project add PATH`.",
            ProjectUnavailable => "Check the project folder, restore access and refresh.",
            CursorInvalid | CursorStale => {
                "Start a fresh query and use the cursor returned by that query."
            }
            Conflict => "Reload the current data and compare it with your changes before retrying.",
            DaemonUnreachable => "Start the daemon with `ori serve` and check the selected port.",
            InvalidArgument => "Check the operation's arguments and allowed values.",
            Internal => "Inspect the daemon log for details.",
            _ => "Inspect the current project state before retrying.",
        };
        Self {
            code,
            message,
            fix: fix.into(),
            detail: None,
            cause: None,
        }
    }

    pub(crate) fn invalid_input(message: impl ToString, fix: &str) -> Self {
        Self {
            fix: fix.into(),
            ..Self::new(ErrorCode::InvalidArgument, message)
        }
    }

    pub(crate) fn unknown(name: &str) -> Self {
        Self {
            fix: "Call tools/list. Task operations are named task_*.".into(),
            ..Self::new(ErrorCode::NotFound, format!("Unknown operation {name}."))
        }
    }

    pub(crate) fn revision(current: i64, fields: Option<Vec<String>>) -> Self {
        Self {
            detail: Some(json!({"current_revision":current,"changed_fields":fields})),
            ..Self::new(ErrorCode::Conflict, "The revision changed.")
        }
    }

    pub(crate) fn open_passes(detail: Value) -> Self {
        Self {
            detail: Some(detail),
            ..Self::new(ErrorCode::OpenPasses, "unfinished passes")
        }
    }

    pub(crate) fn classify(error: anyhow::Error) -> Self {
        if let Some(typed) = Self::recognize(&error) {
            return typed;
        }
        eprintln!("Ori internal error: {error:#}");
        Self::new(
            ErrorCode::Internal,
            "The operation failed inside the daemon.",
        )
    }

    /// The typed error or `code: message` text the error carries, if any.
    pub(crate) fn recognize(error: &anyhow::Error) -> Option<Self> {
        error
            .downcast_ref::<Self>()
            .cloned()
            .or_else(|| error.downcast_ref::<Refusal>().copied().map(Self::from))
            .or_else(|| {
                error
                    .chain()
                    .find_map(|cause| Self::parse(&cause.to_string()))
            })
    }

    fn parse(text: &str) -> Option<Self> {
        use ErrorCode::*;
        let (prefix, message) = text.split_once(": ")?;
        let code = match prefix {
            "unregistered project" | "unregistered_project" => UnregisteredProject,
            "invalid_argument" => InvalidArgument,
            "not_found" => NotFound,
            "cursor_invalid" => CursorInvalid,
            "cursor_stale" => CursorStale,
            // SQLite's open-decision trigger raises an untyped conflict.
            "conflict" if message == Refusal::OPEN_DECISION.1 => {
                return Some(Refusal::OPEN_DECISION.into());
            }
            "conflict" => Conflict,
            "invalid_transition" => InvalidTransition,
            "open_passes" => OpenPasses,
            "external_reference" => ExternalReference,
            "integrity_error" => IntegrityError,
            "budget_exhausted" => BudgetExhausted,
            "deadline_reached" => DeadlineReached,
            "move_in_progress" => MoveInProgress,
            "daemon_unreachable" => DaemonUnreachable,
            _ => return None,
        };
        Some(Self::with_json_detail(code, message))
    }

    pub(crate) fn with_json_detail(code: ErrorCode, message: impl ToString) -> Self {
        let mut result = Self::new(code, message);
        result.detail = serde_json::from_str::<Value>(&result.message)
            .ok()
            .filter(Value::is_object);
        result
    }
}

#[test]
fn open_decision_trigger_preserves_refusal() {
    let error = OriError::classify(anyhow::anyhow!(
        "conflict: an open decision in the active subtree requires an answer"
    ));
    let expected = OriError::from(Refusal::OPEN_DECISION);
    assert_eq!(error.code, expected.code);
    assert_eq!(error.message, expected.message);
    assert_eq!(error.fix, expected.fix);
}
