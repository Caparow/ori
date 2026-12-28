use super::{semantic, updates::Updates};
use crate::search::{SearchSource, options::SearchOptions};
use anyhow::{Context, Result};
use std::{
    path::PathBuf,
    sync::{Arc, OnceLock, Weak},
    thread,
};

pub(in crate::search) struct Engine {
    pub(super) source: Weak<dyn SearchSource>,
    pub(super) directory: PathBuf,
    pub(super) options: SearchOptions,
    pub(super) running: OnceLock<Running>,
}

pub(super) struct Running {
    pub(super) owner: Option<Arc<()>>,
    pub(super) semantic: Option<Arc<semantic::Engine>>,
    pub(super) updates: Arc<Updates>,
    #[cfg(test)]
    pub(super) finished: std::sync::mpsc::SyncSender<super::files::Output>,
    pub(super) writers: Vec<thread::JoinHandle<()>>,
    pub(super) generation: String,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.owner.take();
        self.semantic.take();
        self.updates.stop();
        for writer in self.writers.drain(..) {
            if writer.join().is_err() {
                eprintln!("Ori search writer panicked");
            }
        }
    }
}

impl Engine {
    pub(super) fn source(&self) -> Result<Arc<dyn SearchSource>> {
        self.source.upgrade().context("search source stopped")
    }
    pub(super) fn running(&self) -> Result<&Running> {
        self.running.get().context("search has not started")
    }
}
