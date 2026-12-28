use crate::search::SearchSource;
use std::{
    sync::{Arc, Weak},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub(super) const BATCH: usize = 48;

pub(super) const RETRY: Duration = Duration::from_millis(250);
pub(super) const RECONCILE: Duration = Duration::from_secs(10);
pub(super) const FILE_WORKERS: usize = 2;

pub(super) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[derive(Clone)]
pub(super) struct WorkerSource {
    pub(super) owner: Weak<()>,
    pub(super) source: Weak<dyn SearchSource>,
}

impl WorkerSource {
    pub(super) fn upgrade(&self) -> Option<Arc<dyn SearchSource>> {
        if self.owner.strong_count() == 0 {
            return None;
        }
        self.source.upgrade()
    }
}
