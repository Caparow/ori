use crate::{
    error::{ErrorCode, OriError},
    ledger::Ledger,
    operations::{self, Handler, Operation},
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
mod validation_tests {
    use super::validation_error;
    use crate::error::{ErrorCode, OriError};
    use serde_json::json;

    #[test]
    fn typed_refusal_keeps_its_fix() {
        let refused =
            validation_error(OriError::invalid_input("bad path", "Give an absolute path.").into());
        assert_eq!(refused.code, ErrorCode::InvalidArgument);
        assert_eq!(refused.message, "bad path");
        assert_eq!(refused.fix, "Give an absolute path.");
    }

    #[test]
    fn untyped_error_becomes_invalid_argument() {
        let refused = validation_error(anyhow::anyhow!("choose root or parent"));
        assert_eq!(refused.code, ErrorCode::InvalidArgument);
        assert_eq!(refused.message, "choose root or parent");
        assert_eq!(
            refused.fix,
            OriError::new(ErrorCode::InvalidArgument, "").fix
        );
    }

    #[test]
    fn relative_registration_path_carries_the_path_fix() {
        let args = json!({"project": "relative/project"});
        let op = crate::operations::lookup("project_add").unwrap();
        let refused = validation_error(op.validate(args.as_object().unwrap()).unwrap_err());
        assert_eq!(refused.code, ErrorCode::InvalidArgument);
        assert_eq!(refused.message, "invalid project: Absolute path.");
        assert_eq!(refused.fix, "Give an absolute path.");
    }
}
#[derive(Clone)]
pub(crate) struct Store(Arc<Services>);

struct Services {
    // Drain search writers before dropping the owner of daemon.lock.
    engine: Arc<dyn SearchEngine>,
    ledger: Arc<Ledger>,
}

impl Store {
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

    pub(crate) async fn register(
        &self,
        project: String,
        key: Option<String>,
    ) -> Result<String, OriError> {
        self.run(move |l| l.register_project(&project, key.as_deref()))
            .await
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
        if op.handler == Handler::Register {
            let project = self
                .register(
                    args["project"].as_str().unwrap().to_owned(),
                    args.get("key").and_then(Value::as_str).map(str::to_owned),
                )
                .await?;
            return self
                .run(move |ledger| ledger.registration_details(&project))
                .await;
        }
        let services = self.0.clone();
        self.run(move |ledger| ledger.execute_operation(op, args, services.engine.as_ref()))
            .await
    }
}
