use crate::{error::ErrorCode, rpc_client::Unreachable, tui::model::NEEDS_SECTIONS};
use anyhow::Result;
use serde_json::Value;
#[derive(serde::Deserialize)]
pub(in crate::tui) struct Resolution {
    pub root: Option<String>,
    pub registered: bool,
}

pub(in crate::tui) struct Overview {
    pub resolution: Option<Result<Resolution>>,
    pub status: Value,
    pub needs: Option<NeedsRequest>,
}

pub(in crate::tui) struct EditLatest {
    pub record: Value,
    pub author: Value,
}

#[derive(Default)]
pub(in crate::tui) struct TaskWriteDetails {
    pub record: Value,
    pub branch: Vec<Value>,
    pub passes: Vec<Value>,
    pub unlisted_passes: u64,
    pub links: Vec<Value>,
    pub next_cursor: Value,
}

#[derive(serde::Deserialize, PartialEq, Eq)]
pub(in crate::tui) struct Settings {
    pub semantic_search: bool,
    pub semantic_fix: Option<String>,
}

pub(in crate::tui) enum Reply {
    Settings(Settings),
    Overview(Overview),
    TaskWriteDetails(TaskWriteDetails),
    EditLatest(EditLatest),
    Data(Value),
}

#[derive(Clone)]
pub(in crate::tui) struct NeedsRequest {
    pub project: Option<String>,
    pub pages: [usize; NEEDS_SECTIONS.len()],
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub(in crate::tui) struct ServiceError {
    #[serde(deserialize_with = "service_code")]
    pub code: Option<ErrorCode>,
    pub message: String,
    pub fix: String,
    #[serde(default)]
    pub detail: Value,
}
fn service_code<'de, D: serde::Deserializer<'de>>(
    decoder: D,
) -> Result<Option<ErrorCode>, D::Error> {
    let code = <String as serde::Deserialize>::deserialize(decoder)?;
    Ok(serde_json::from_value(Value::String(code)).ok())
}
impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.message, self.fix)
    }
}
impl std::error::Error for ServiceError {}
pub(in crate::tui) fn response_error(
    status: reqwest::StatusCode,
    envelope: Result<ServiceError>,
) -> Box<dyn std::error::Error + Send + Sync> {
    match envelope {
        Ok(error) if error.code == Some(ErrorCode::DaemonUnreachable) => Unreachable.into(),
        Ok(error) => error.into(),
        Err(_) if status == reqwest::StatusCode::SERVICE_UNAVAILABLE => Unreachable.into(),
        Err(error) => error.into(),
    }
}
