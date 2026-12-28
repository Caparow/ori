pub use crate::records::TaskRef;
use anyhow::Result;
use std::fs::File;

#[derive(Debug)]
pub(crate) struct StaleSource(pub &'static str);

impl std::fmt::Display for StaleSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for StaleSource {}

pub struct TaskSummary {
    pub ancestors: Vec<TaskRef>,
    pub ancestors_omitted: usize,
    pub flow_state: Option<String>,
    pub wait_key: Option<String>,
    pub disposition: Option<String>,
    pub id: String,
    pub title: String,
    pub revision: String,
}

pub struct Record {
    pub task: Option<TaskSummary>,
    pub parts: std::collections::BTreeMap<String, Source>,
}

pub struct LogWindow {
    pub task_id: String,
    pub part: Source,
    pub bytes: Vec<u8>,
}

pub trait SourceReader {
    fn log_window(
        &self,
        _project: &str,
        _indexed: &Position,
        _identity: &Identity,
        _length: usize,
        _range: std::ops::Range<usize>,
    ) -> Result<Option<LogWindow>> {
        Ok(None)
    }
    fn record(&self, project: &str, indexed: &Position, family: &str, key: &str) -> Result<Record>;
    fn open(&self, project: &str, path: &str, hash: &str) -> Result<File>;
}

pub trait ChangeListener: Send + Sync {
    fn changed(&self, project: &str);
    fn registry_changed(&self);
}

pub trait SearchSource: SourceReader + Send + Sync {
    fn listen(&self, listener: std::sync::Weak<dyn ChangeListener>);
    fn projects(&self) -> Result<Vec<String>>;
    fn known(&self, project: &str) -> Result<()>;
    fn resolve(&self, project: &str, task: &str) -> Result<i64>;
    fn live(&self, project: &str, indexed: &Position) -> Result<Live>;
    fn collect(&self, project: &str, after: Checkpoint) -> Result<Batch>;
}

#[derive(Clone, Default, PartialEq)]
pub struct Position {
    pub epoch: String,
    pub generation: i64,
    pub stamp: String,
    pub seq: i64,
}
pub struct Live {
    pub position: Position,
    pub same_history: bool,
}
#[derive(Default)]
pub struct Checkpoint {
    pub position: Position,
    pub family: usize,
    pub row: i64,
}
pub struct Batch {
    pub next: Checkpoint,
    pub target: i64,
    pub reset: bool,
    pub changes: Vec<Change>,
    pub done: bool,
}
#[derive(Clone, PartialEq)]
pub struct Identity {
    pub family: String,
    pub key: String,
    pub part: String,
    pub owner: i64,
    pub revision: String,
    pub digest: String,
    pub file: String,
    pub expected_hash: String,
}
impl Record {
    pub fn resolve(&self, identity: &Identity) -> Result<&Source> {
        let part = self
            .parts
            .get(&identity.part)
            .ok_or(StaleSource("not_found: source removed"))?;
        anyhow::ensure!(
            part.owner == identity.owner
                && part.revision == identity.revision
                && part.disk == identity.file
                && part.expected_hash == identity.expected_hash
                && (!part.disk.is_empty() || crate::records::digest(&part.text) == identity.digest),
            StaleSource("conflict: search source changed before indexing")
        );
        Ok(part)
    }
}

pub struct Entry {
    pub tags: Vec<String>,
    pub title: String,
    pub status: String,
    pub disposition: Option<String>,
    pub parent: i64,
    pub kind: String,
    pub label: String,
    pub archived: bool,
    pub assignee: Option<String>,
    pub blocking: Option<bool>,
    pub severity: Option<String>,
    pub finding_status: Option<String>,
    pub decision_state: Option<&'static str>,
    pub flow_state: Option<String>,
    pub wait_key: Option<String>,
}

#[derive(Clone, Default)]
pub struct Source {
    pub part: String,
    pub field: &'static str,
    pub kind: &'static str,
    pub owner: i64,
    pub text: String,
    pub label: String,
    pub location: String,
    pub revision: String,
    pub disk: String,
    pub expected_hash: String,
    pub state: &'static str,
    pub agent: Option<String>,
    pub session: Option<String>,
    pub history: bool,
    pub artifact: Option<String>,
    pub storage: Option<&'static str>,
    pub recorded_at: Option<i64>,
}

impl Source {
    pub(crate) fn is_task_source(&self) -> bool {
        self.owner != 0 && self.storage.is_none()
    }
}

pub struct Change {
    pub family: String,
    pub key: String,
    pub entry: Option<Entry>,
    pub sources: Vec<Source>,
}
