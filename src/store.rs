use crate::{
    error::{ErrorCode, OriError},
    export::ExportRequest,
    ledger::Ledger,
    operations::{self, Operation},
    search::{SearchEngine, SearchSource},
};
use anyhow::Result;
use serde_json::{Map, Value};
use std::sync::Arc;
#[cfg(test)]
mod search_tests;

/// A refusal from argument validation: a typed refusal keeps its code and fix; any other error is invalid_argument.
fn validation_error(error: anyhow::Error) -> OriError {
    error
        .downcast::<OriError>()
        .unwrap_or_else(|error| OriError::new(ErrorCode::InvalidArgument, error))
}

#[cfg(test)]
mod validation_tests;
#[derive(Clone)]
pub(crate) struct Store(Arc<Services>);

struct Services {
    // Drain search writers before dropping the owner of daemon.lock.
    engine: Arc<dyn SearchEngine>,
    ledger: Arc<Ledger>,
}

impl Store {
    #[cfg(test)]
    pub(crate) fn for_test(home: std::path::PathBuf) -> Result<Self> {
        Ok(Self::with_search(
            Ledger::open(home)?,
            crate::search::SearchOptions::default().factory(),
        ))
    }

    pub(crate) fn with_search(
        ledger: Ledger,
        factory: impl FnOnce(
            std::sync::Weak<dyn SearchSource>,
            std::path::PathBuf,
        ) -> Arc<dyn SearchEngine>,
    ) -> Self {
        let ledger = Arc::new(ledger);
        let source: Arc<dyn SearchSource> = ledger.clone();
        let engine = factory(Arc::downgrade(&source), ledger.cache.clone());
        Self(Arc::new(Services { engine, ledger }))
    }

    pub(crate) fn subscribe(&self) -> tokio::sync::broadcast::Receiver<crate::ledger::Change> {
        self.0.ledger.subscribe()
    }

    pub(crate) async fn initial_snapshot(
        &self,
        project: Option<String>,
    ) -> Result<(Option<String>, Value), OriError> {
        self.run(move |ledger| {
            let project = project
                .as_deref()
                .map(|path| ledger.resolve_project(path))
                .transpose()?;
            let initial = ledger.generation_snapshot(project.as_deref())?;
            Ok((project, initial))
        })
        .await
    }

    pub(crate) async fn generation_snapshot(
        &self,
        project: Option<String>,
    ) -> Result<Value, OriError> {
        self.run(move |ledger| ledger.generation_snapshot(project.as_deref()))
            .await
    }

    pub(crate) async fn upload_chunk(
        &self,
        project: String,
        handle: String,
        offset: u64,
        bytes: Vec<u8>,
    ) -> Result<(), OriError> {
        self.run(move |ledger| ledger.upload_chunk(&project, &handle, offset, &bytes))
            .await
    }

    pub(crate) async fn download_chunk(
        &self,
        mut args: Map<String, Value>,
        offset: u64,
        length: u64,
        size: u64,
        digest: String,
    ) -> Result<Vec<u8>, OriError> {
        args.insert("offset".into(), offset.into());
        args.insert("length".into(), length.into());
        operations::lookup("artifact_read")
            .expect("artifact_read is registered")
            .validate(&args)
            .map_err(validation_error)?;
        self.run(move |ledger| {
            let args = Value::Object(args);
            let project = args["project"].as_str().expect("validated project path");
            ledger.download_chunk(project, &args, size, &digest)
        })
        .await
    }

    pub(crate) async fn discard_unfinished_upload(
        &self,
        project: String,
        handle: String,
    ) -> Result<(), OriError> {
        self.run(move |ledger| ledger.discard_unfinished_upload(&project, &handle))
            .await
    }

    pub(crate) fn start_search(&self) -> Result<()> {
        self.0.engine.start()?;
        Ok(())
    }

    pub(crate) async fn import_project(
        &self,
        project: String,
        snapshot: std::path::PathBuf,
    ) -> Result<Value, OriError> {
        let lease = self.0.ledger.workers.acquire().await;
        self.run(move |ledger| ledger.import_project(&project, &snapshot, lease.count()))
            .await
    }

    pub(crate) async fn export_tasks(
        &self,
        request: ExportRequest,
        cancelled: tokio::sync::oneshot::Sender<()>,
        stopping: tokio::sync::watch::Receiver<bool>,
    ) -> Result<std::fs::File, OriError> {
        self.run(move |ledger| {
            // Dropping the HTTP future detaches the blocking worker. Drain it on shutdown.
            let _drain = stopping;
            ledger.export_tasks(&request, || cancelled.is_closed())
        })
        .await
    }

    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Ledger) -> Result<T> + Send + 'static,
    ) -> Result<T, OriError> {
        let store = self.0.clone();
        tokio::task::spawn_blocking(move || work(&store.ledger))
            .await
            .map_err(|e| OriError::classify(e.into()))?
            .map_err(OriError::classify)
    }

    pub(crate) async fn call(
        &self,
        name: &str,
        args: Map<String, Value>,
    ) -> Result<Value, OriError> {
        let op = operations::lookup(name).map_err(|_| OriError::unknown(name))?;
        self.call_operation(op, args).await
    }

    pub(crate) async fn call_operation(
        &self,
        op: &'static Operation,
        args: Map<String, Value>,
    ) -> Result<Value, OriError> {
        op.validate(&args).map_err(validation_error)?;
        let services = self.0.clone();
        self.run(move |ledger| ledger.execute_operation(op, args, services.engine.as_ref()))
            .await
    }
}
