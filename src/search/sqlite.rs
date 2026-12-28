mod cache;
#[cfg(test)]
mod checkpoint_tests;
mod connection;
mod engine;
mod files;
#[cfg(test)]
#[path = "projection_tests.rs"]
mod projection_tests;
mod publication;
mod query;
mod reader;
mod schedule;
mod semantic;
mod source_read;
mod substrings;
mod tokenizer;
mod updates;
mod worker;
mod writer;
use super::options::{SearchOptions, Vectors};
use super::{Page, SearchEngine, SearchQuery, SearchSource, SourcePage, SourceRequest};
use crate::error::OriError;
use anyhow::Result;
use engine::{Engine, Running};
use std::{
    path::PathBuf,
    sync::{Arc, OnceLock, Weak, mpsc},
    thread,
};
use updates::Updates;
use worker::{FILE_WORKERS, WorkerSource};

pub(super) fn create(
    source: Weak<dyn SearchSource>,
    cache: PathBuf,
    options: SearchOptions,
) -> Arc<Engine> {
    Arc::new(Engine {
        source,
        directory: cache.join("search"),
        options,
        running: OnceLock::new(),
    })
}
impl SearchEngine for Engine {
    fn start(&self) -> Result<(), OriError> {
        self.start_workers().map_err(OriError::classify)
    }
    fn query(&self, q: SearchQuery) -> Result<Page, OriError> {
        self.search(q).map_err(OriError::classify)
    }
    fn read(&self, q: SourceRequest) -> Result<SourcePage, OriError> {
        self.source_read(q).map_err(OriError::classify)
    }
}
impl Engine {
    fn start_workers(&self) -> Result<()> {
        anyhow::ensure!(self.running.get().is_none(), "search already started");
        let (db, generation) = cache::prepare(&self.directory, self.options)?;
        let text = self.directory.join("text");
        let owner = Arc::new(());
        let weak = WorkerSource {
            owner: Arc::downgrade(&owner),
            source: self.source.clone(),
        };
        let (updates, wake) = Updates::new();
        let (finished, results) = mpsc::sync_channel(FILE_WORKERS);
        let mut running = Running {
            owner: Some(owner),
            semantic: None,
            updates: Arc::new(updates),
            #[cfg(test)]
            finished: finished.clone(),
            writers: Vec::new(),
            generation,
        };
        if self.options.vectors == Vectors::Usearch {
            let engine = Arc::new(semantic::Engine::new()?);
            let (signal, receiver) = mpsc::sync_channel(1);
            Arc::get_mut(&mut running.updates).unwrap().vectors = Some(signal);
            running.writers.push(semantic::start(
                &engine,
                self.directory.clone(),
                weak.clone(),
                receiver,
            )?);
            running.semantic = Some(engine);
        }
        let updates = running.updates.clone();
        let listener: Arc<dyn super::ChangeListener> = updates.clone();
        self.source()?.listen(Arc::downgrade(&listener));
        running.writers.push(
            thread::Builder::new()
                .name("ori-search-index".into())
                .spawn(move || schedule::run(weak, db, text, updates, wake, finished, results))?,
        );
        self.running
            .set(running)
            .map_err(|_| anyhow::anyhow!("search already started"))
    }
}
