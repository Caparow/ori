use crate::error::{ErrorCode, OriError};

/// How a project's storage was being used when it could not be reached.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    Read,
    Write,
}

impl OriError {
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
}
