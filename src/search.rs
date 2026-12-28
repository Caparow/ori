#[cfg(test)]
pub(crate) mod conformance_tests;
#[cfg(test)]
mod dependency_tests;
mod factory;
#[cfg(test)]
pub(crate) mod memory_tests;
mod options;
mod source;
mod sqlite;
pub(crate) use options::SearchOptions;
pub use source::*;

use crate::error::OriError;
use crate::limits::{CONTEXT_MAX, DASH_LIMIT_MAX};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub trait SearchEngine: Send + Sync {
    fn start(&self) -> Result<(), OriError>;
    fn query(&self, request: SearchQuery) -> Result<Page, OriError>;
    fn read(&self, request: SourceRequest) -> Result<SourcePage, OriError>;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchMode {
    Exact,
    Regex,
    Words,
    #[default]
    Ranked,
    Semantic,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SearchQuery {
    pub text: String,
    pub project: Option<String>,
    #[serde(default)]
    pub all: bool,
    #[serde(default)]
    pub mode: SearchMode,
    #[serde(default)]
    pub task: Option<String>,
    #[serde(default)]
    pub active_only: bool,
    #[serde(default)]
    pub owner_only: bool,
    pub context: Option<usize>,
    pub r#type: Option<Vec<String>>,
    pub status: Option<Vec<String>>,
    pub severity: Option<Vec<String>>,
    pub finding_status: Option<Vec<String>>,
    pub flow_state: Option<Vec<String>>,
    pub decision_state: Option<Vec<String>>,
    pub source_kind: Option<Vec<String>>,
    pub storage: Option<Vec<String>>,
    pub field: Option<Vec<String>>,
    pub tag: Option<Vec<String>>,
    pub assignee: Option<Vec<String>>,
    pub agent: Option<Vec<String>>,
    pub session: Option<Vec<String>>,
    pub artifact: Option<Vec<String>>,
    pub archived: Option<bool>,
    pub blocking: Option<bool>,
    pub history: Option<bool>,
    pub since: Option<String>,
    pub until: Option<String>,
    #[serde(default)]
    pub verbose: bool,
    pub limit: Option<usize>,
    pub cursor: Option<String>,
}

impl SearchQuery {
    fn validate_and_take_limit(&mut self) -> anyhow::Result<usize> {
        anyhow::ensure!(
            self.project.is_some() != self.all,
            "invalid_argument: specify one project or all=true"
        );
        anyhow::ensure!(
            !self.text.is_empty() && self.text.len() <= 4096,
            "invalid_argument: text must contain 1–4096 bytes"
        );
        let limit = self.limit.take().unwrap_or(10);
        anyhow::ensure!(
            *self.context.get_or_insert(32) <= CONTEXT_MAX as usize,
            "invalid_argument: context must be 0–{CONTEXT_MAX}"
        );
        anyhow::ensure!(
            (1..=DASH_LIMIT_MAX as usize).contains(&limit),
            "invalid_argument: limit must be 1–{DASH_LIMIT_MAX}"
        );
        Ok(limit)
    }
}

#[derive(Deserialize)]
pub struct SourceRequest {
    pub project: String,
    pub hit: String,
    pub offset: Option<u64>,
    pub limit: Option<usize>,
}

#[derive(Serialize)]
pub struct Page {
    pub partial: bool,
    pub unavailable_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<Vec<Coverage>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lexical_matches: Option<usize>,
    pub items: Vec<Hit>,
    pub next_cursor: Option<String>,
}

#[derive(Serialize)]
pub struct Coverage {
    pub project: String,
    pub state: String,
    pub partial: bool,
    pub unavailable_count: i64,
    pub pending_files: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<OriError>,
    #[serde(flatten)]
    pub semantic: Option<SemanticCoverage>,
    #[serde(flatten)]
    pub details: Option<CoverageDetails>,
}

#[derive(Serialize)]
pub struct SemanticCoverage {
    pub semantic_pending: i64,
    pub semantic_ready: bool,
    pub semantic_error: Option<String>,
}
#[derive(Serialize)]
pub struct CoverageDetails {
    pub generation: i64,
    pub indexed_generation: i64,
    pub seq: i64,
    pub target: i64,
    pub states: BTreeMap<String, i64>,
    pub unavailable_sources: Vec<Unavailable>,
}
#[derive(Serialize)]
pub struct Unavailable {
    pub source_id: i64,
    pub state: String,
    pub label: String,
    pub location: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Hit {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<&'static str>,
    pub flow_state: Option<String>,
    pub wait_key: Option<String>,
    pub r#type: String,
    pub field: String,
    pub text: String,
    pub hit: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artifact: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub semantic_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<Option<usize>>,
    #[serde(flatten)]
    pub details: Option<HitDetails>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct HitDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ancestors: Option<Vec<TaskRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ancestors_omitted: Option<usize>,
    pub task_id: Option<String>,
    pub task_title: Option<String>,
    pub task_status: Option<String>,
    pub task_disposition: Option<String>,
    pub task_archived: Option<bool>,
    pub task_type: Option<String>,
    pub source_id: i64,
    pub source_key: String,
    pub source_family: String,
    pub source_kind: String,
    pub source_label: String,
    pub snippet_truncated_start: bool,
    pub snippet_truncated_end: bool,
    pub label: String,
    pub location: String,
    pub revision: String,
    pub digest: String,
    pub snippet: String,
    pub snippet_start_byte: usize,
    pub start_byte: usize,
    pub end_byte: usize,
    pub score: f32,
    pub matched_by: Vec<String>,
    pub highlights: Vec<Highlight>,
}
#[derive(Debug, PartialEq, Serialize)]
pub struct Highlight {
    pub start_byte: usize,
    pub end_byte: usize,
}

#[derive(Serialize)]
pub struct SourcePage {
    pub project: String,
    pub source_id: i64,
    pub source_family: String,
    pub source_kind: String,
    pub task_id: Option<String>,
    pub label: String,
    pub location: String,
    pub revision: String,
    pub digest: String,
    pub offset: usize,
    pub next_offset: Option<usize>,
    pub total_bytes: usize,
    pub text: String,
}
