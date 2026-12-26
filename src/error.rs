use axum::http::StatusCode;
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

/// How a project's storage was being used when it could not be reached.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    Read,
    Write,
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

impl OriError {
    pub(crate) fn unreachable(port: u16) -> Self {
        Self::new(
            ErrorCode::DaemonUnreachable,
            format!("Cannot connect to Ori at {}.", crate::daemon::address(port)),
        )
    }

    pub(crate) fn new(code: ErrorCode, message: impl ToString) -> Self {
        use ErrorCode::*;
        let message = message.to_string();
        let fix = match code {
            NotFound => "Check the identifier and project.",
            UnregisteredProject => "Register it with `ori project add PATH`.",
            ProjectUnavailable => "Check the project folder, restore access and refresh.",
            CursorInvalid if message == "generated continuation exceeded the length limit" => {
                "Narrow the query scope."
            }
            CursorInvalid | CursorStale => {
                "Start a fresh query and use the cursor returned by that query."
            }
            Conflict if message == "an open decision in the active subtree requires an answer" => {
                "Answer or close the open decision first."
            }
            Conflict if message == "task archived" => "Restore the task before changing it.",
            Conflict if message == "unfinished descendants" => {
                "Close the unfinished descendants first."
            }
            OpenPasses if message == "unfinished pass" => "Finish the active pass first.",
            InvalidTransition if message == "nonterminal flow" => "Close the open flow first.",
            InvalidArgument
                if message == "use task_answer or task_reopen to change question resolution" =>
            {
                "Answer or reopen the decision, or archive its top-level task."
            }
            InvalidArgument if message == "archive and restore require a top-level task" => {
                "Select the top-level task."
            }
            InvalidArgument
                if message == "choose a disposition of completed, cancelled, or superseded" =>
            {
                "Choose an archive disposition of completed, cancelled, or superseded."
            }
            InvalidArgument if message == "unknown close disposition" => {
                "Choose a listed close disposition."
            }
            InvalidArgument
                if message == "status must be planned, in-progress, blocked, paused or closed" =>
            {
                "Choose a listed task status."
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
        error.downcast_ref::<Self>().cloned().or_else(|| {
            error
                .chain()
                .find_map(|cause| Self::parse(&cause.to_string()))
        })
    }

    pub(crate) fn project_read(error: anyhow::Error) -> Self {
        if error.downcast_ref::<Self>().is_none() && Self::storage_unreachable(&error, Access::Read)
        {
            return Self::unreadable_project(format!("{error:#}"));
        }
        Self::classify(error)
    }

    fn unreadable_project(cause: String) -> Self {
        Self {
            cause: Some(cause.clone()),
            ..Self::new(
                ErrorCode::ProjectUnavailable,
                format!("Cannot read the project: {cause}"),
            )
        }
    }

    fn storage_unreachable(error: &anyhow::Error, access: Access) -> bool {
        use rusqlite::ErrorCode::{
            CannotOpen, DatabaseCorrupt, NotADatabase, PermissionDenied, ReadOnly,
        };
        error.chain().any(|cause| {
            cause
                .downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::PermissionDenied)
                || matches!(
                    cause.downcast_ref::<rusqlite::Error>(),
                    Some(rusqlite::Error::SqliteFailure(failure, _))
                        if matches!(failure.code, NotADatabase | DatabaseCorrupt | CannotOpen | PermissionDenied)
                            || (access == Access::Write && failure.code == ReadOnly)
                )
        })
    }

    pub(crate) fn project_storage(
        error: anyhow::Error,
        project: &str,
        access: Access,
    ) -> anyhow::Error {
        if error.downcast_ref::<Self>().is_some() || !Self::storage_unreachable(&error, access) {
            return error;
        }
        Self::project_missing(project, format!("{error:#}")).into()
    }

    pub(crate) fn project_missing(project: &str, cause: impl ToString) -> Self {
        Self {
            fix: "Check the project folder and restore access, or restore the .ori folder and its ledger from a consistent backup, then retry."
                .into(),
            ..Self::unreadable_project(format!("{} ({project})", cause.to_string()))
        }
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

    pub(crate) fn status(&self) -> StatusCode {
        use ErrorCode::*;
        match self.code {
            InvalidArgument | CursorInvalid => StatusCode::BAD_REQUEST,
            UnregisteredProject | NotFound => StatusCode::NOT_FOUND,
            Internal => StatusCode::INTERNAL_SERVER_ERROR,
            DaemonUnreachable | ProjectUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            _ => StatusCode::CONFLICT,
        }
    }
}
