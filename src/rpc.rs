mod projection;

use crate::{
    error::{ErrorCode, OriError},
    operations,
    transport::{self, Invoke, Payload},
};
use axum::http::StatusCode;
use ori_api::{
    baboon_runtime::{BaboonBinDecode, BaboonBinEncode, BaboonCodecContext, BaboonGenerated},
    ori::api::{
        self, Failure,
        statusservice::{getversioninfo, settings, streams},
    },
};
use serde::{Deserialize, de::value::StrDeserializer};
use serde_json::{Value, json};

pub(crate) trait Executor: Clone + Send + Sync + 'static {
    fn call_operation(
        &self,
        op: &'static operations::Operation,
        args: serde_json::Map<String, Value>,
    ) -> impl Future<Output = Result<Value, OriError>> + Send;
}

#[derive(Clone)]
pub(crate) struct Services<S> {
    store: S,
    status: StatusService,
}

impl<S: Executor> Services<S> {
    pub(crate) fn new(store: S, semantic_fix: Option<&'static str>) -> Self {
        Self {
            store,
            status: StatusService { semantic_fix },
        }
    }
}

#[derive(Clone)]
struct StatusService {
    semantic_fix: Option<&'static str>,
}

fn invalid(message: impl ToString) -> transport::Failure {
    refusal(OriError::new(ErrorCode::InvalidArgument, message).into())
}

fn internal(message: impl ToString) -> OriError {
    OriError::new(ErrorCode::Internal, message)
}

impl From<OriError> for Failure {
    fn from(error: OriError) -> Self {
        Self::from_json_value(projection::camel_keys(json!(error)))
            .expect("Ori failure must match the service contract")
    }
}

fn refusal(failure: Failure) -> transport::Failure {
    let code = ErrorCode::deserialize(StrDeserializer::<serde::de::value::Error>::new(
        &failure.code,
    ))
    .expect("Ori error code");
    transport::Failure::json(code.status(), failure.to_json().expect("generated failure"))
}

impl api::StatusService for StatusService {
    async fn get_version_info(
        &self,
        _: getversioninfo::input::In,
    ) -> Result<getversioninfo::out::Out, getversioninfo::err::Err> {
        let version = getversioninfo::out::Out::baboon_domain_version();
        Ok(getversioninfo::out::Out {
            current: version.into(),
            minimum: version.into(),
        })
    }

    async fn settings(
        &self,
        _: settings::input::In,
    ) -> Result<settings::out::Out, settings::err::Err> {
        Ok(settings::out::Out {
            semantic_search: self.semantic_fix.is_none(),
            semantic_fix: self.semantic_fix.map(str::to_owned),
        })
    }

    async fn streams(&self, _: streams::input::In) -> Result<streams::out::Out, streams::err::Err> {
        Ok(streams::out::Out {
            upload: crate::daemon::UPLOAD.into(),
            download: crate::daemon::DOWNLOAD.into(),
            events: crate::daemon::EVENTS.into(),
        })
    }
}

async fn execute(store: &impl Executor, name: &str, input: Value) -> Result<Value, OriError> {
    let op = operations::lookup(name).expect("service method must have an operation");
    let args = projection::arguments(op, input);
    let result = store.call_operation(op, args).await?;
    Ok(projection::response(name, result))
}

fn decode_binary<T: BaboonBinDecode>(mut bytes: &[u8]) -> Result<T, transport::Failure> {
    let input = T::decode_ueba(&BaboonCodecContext::Compact, &mut bytes).map_err(invalid)?;
    if !bytes.is_empty() {
        return Err(invalid("Trailing UEBA request bytes"));
    }
    Ok(input)
}

fn encode_binary(value: impl BaboonBinEncode) -> Result<Vec<u8>, transport::Failure> {
    let mut bytes = Vec::new();
    value
        .encode_ueba(&BaboonCodecContext::Compact, &mut bytes)
        .map_err(|e| refusal(internal(e).into()))?;
    Ok(bytes)
}

macro_rules! implementation {
    (StatusService $domain:ident { $($methods:tt)* }) => {
        impl<S: Executor> Services<S> {
            fn $domain(&self) -> &StatusService {
                &self.status
            }
        }
    };
    ($service:ident $domain:ident { $( $op:ident $module:ident, )+ }) => {
        struct $service<'a, S>(&'a S);

        impl<S: Executor> Services<S> {
            fn $domain(&self) -> $service<'_, S> {
                $service(&self.store)
            }
        }

        impl<S: Executor> api::$service for $service<'_, S> {
            $(
                async fn $op(
                    &self,
                    input: api::$domain::$module::input::In,
                ) -> Result<api::$domain::$module::out::Out, api::$domain::$module::err::Err> {
                    use api::$domain::$module::{err, out};
                    let args = input.to_json_value().expect("generated input");
                    execute(self.0, stringify!($op), args).await
                        .and_then(|value| out::Out::from_json_value(value).map_err(internal))
                        .map_err(|error| err::Err { error: error.into() })
                }
            )+
        }
    };
}

// Baboon's boxed dispatcher holds non-Send errors across awaits. Invoke the generated
// traits directly and convert their failures before handing the response back to Axum.
macro_rules! serve {
    ($( $service:ident { $( $method:ident ),+ } )+) => { pastey::paste! {
        $(implementation!($service [<$service:lower>] {
            $( [<$method:snake>] [<$method:lower>], )+
        });)+

        impl<S: Executor> Invoke for Services<S> {
            async fn invoke(
                &self,
                service: &str,
                method: &str,
                payload: Payload<'_>,
            ) -> Result<Vec<u8>, transport::Failure> {
                match service {
                    $(stringify!($service) => {
                        use api::$service as _;
                        let handler = self.[<$service:lower>]();
                        match method {
                            $(stringify!($method) => {
                                use api::[<$service:lower>]::[<$method:lower>]::input::In;
                                let input = match payload {
                                    Payload::Json(bytes) if matches!(method,
                                        "taskUpdateBulk" | "taskDelete" | "artifactUpdate" | "artifactDelete"
                                        | "flowStartPass" | "flowPassAdvance" | "flowPassReserve" | "flowPassFinish"
                                    ) => {
                                        let op = operations::lookup(stringify!([<$method:snake>])).expect("write operation");
                                        let raw = serde_json::from_slice(bytes).map_err(invalid)?;
                                        projection::check_fields(op.fields, &raw, method).map_err(|e| refusal(e.into()))?;
                                        In::from_json_value(raw).map_err(invalid)?
                                    }
                                    Payload::Json(bytes) => In::from_json(std::str::from_utf8(bytes).map_err(invalid)?).map_err(invalid)?,
                                    Payload::Ueba(bytes) => decode_binary(bytes)?,
                                };
                                let output = Box::pin(handler.[<$method:snake>](input)).await.map_err(|e| refusal(e.error))?;
                                match payload {
                                    Payload::Json(_) => Ok(output.to_json().expect("generated output").into_bytes()),
                                    Payload::Ueba(_) => encode_binary(output),
                                }
                            },)+
                            _ => Err(transport::Failure::protocol(StatusCode::NOT_FOUND, "Unknown method")),
                        }
                    },)+
                    _ => Err(transport::Failure::protocol(StatusCode::NOT_FOUND, "Unknown service")),
                }
            }
        }
    }};
}

crate::services::declare!(serve);

#[cfg(test)]
#[derive(Clone)]
struct TestExecutor {
    ledger: std::sync::Arc<crate::ledger::Ledger>,
    calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

#[cfg(test)]
impl Executor for TestExecutor {
    async fn call_operation(
        &self,
        op: &'static operations::Operation,
        args: serde_json::Map<String, Value>,
    ) -> Result<Value, OriError> {
        self.calls
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        op.validate(&args).map_err(OriError::classify)?;
        let search = crate::search::memory_tests::Memory::new(
            std::sync::Weak::<crate::ledger::Ledger>::new(),
            String::new(),
        );
        self.ledger
            .execute_operation(op, args, &search)
            .map_err(OriError::classify)
    }
}

#[tokio::test]
async fn unknown_write_fields_never_reach_the_executor() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let store = TestExecutor {
        ledger: std::sync::Arc::new(crate::ledger::Ledger::open(temp.path().join("registry"))?),
        calls: Default::default(),
    };
    let services = Services::new(store.clone(), None);
    let task = json!({"task":"APP-T-1","ifRevision":"7"});
    let file = json!({"taskId":"APP-T-1","name":"proof","ifRevision":"7"});
    for (service, method, mut request) in [
        (
            "FlowService",
            "flowPassReserve",
            json!({"task":"APP-T-1","key":"a","assignment":"Draft","if_flow_start_event":"start"}),
        ),
        (
            "FlowService",
            "flowPassFinish",
            json!({"task":"APP-T-1","key":"a","outcome":"Done","flowStartEvent":"start"}),
        ),
        (
            "FlowService",
            "flowStartPass",
            json!({"task":"APP-T-1","key":"a","used":"0","assignment":"Draft","ifRevision":"1"}),
        ),
        (
            "FlowService",
            "flowStartPass",
            json!({"task":"APP-T-1","key":"a","used":"0","assignment":"Draft","deadline":{"date":"tomorrow"}}),
        ),
        (
            "FlowService",
            "flowPassAdvance",
            json!({"task":"APP-T-1","key":"a","nextKey":"b","outcome":"Done","assignment":"Review","next":{"text":"Ship"}}),
        ),
        (
            "FlowService",
            "flowPassAdvance",
            json!({"task":"APP-T-1","key":"a","nextKey":"b","outcome":"Done","assignment":"Review","author":{"kind":"owner","name":"Pat"}}),
        ),
        (
            "ArtifactService",
            "artifactDelete",
            json!({"items":[file],"dryRun":false,"keepCurrent":false}),
        ),
        (
            "ArtifactService",
            "artifactUpdate",
            json!({"items":[{"name":"a","newName":"b","ifRevision":"7","taskId":"APP-T-1"}]}),
        ),
        (
            "TaskService",
            "taskUpdateBulk",
            json!({"items":[task],"assignee":{"text":"Pat"}}),
        ),
        (
            "TaskService",
            "taskDelete",
            json!({"items":[task],"dryRun":false,"author":{"kind":"owner","sessionId":"s"}}),
        ),
        (
            "TaskService",
            "taskDelete",
            json!({"items":[task],"dryRun":false,"dry_run":true}),
        ),
    ] {
        request["project"] = json!(temp.path());
        if request["author"].is_null() {
            request["author"] = json!({"kind":"owner"});
        }
        let body = serde_json::to_vec(&request)?;
        let reply = services.invoke(service, method, Payload::Json(&body)).await;
        assert_eq!(
            store.calls.load(std::sync::atomic::Ordering::Relaxed),
            0,
            "{request}"
        );
        assert!(reply.is_err(), "{request}");
    }
    Ok(())
}

#[tokio::test]
async fn one_operation_per_project_lookup_and_hydrated_page() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().canonicalize()?.join("work");
    std::fs::create_dir(&path)?;
    let ledger = crate::ledger::Ledger::open(temp.path().join("registry"))?;
    let project = ledger.register(path.to_str().unwrap())?;
    let owner = json!({"kind":"owner"});
    let root = ledger.native_call(
        &project,
        "task_add",
        &json!({"type":"task","title":"Root","author":owner}),
    )?["id"]
        .take();
    let child = ledger.native_call(
        &project,
        "task_add",
        &json!({"type":"decision","parent":root,"title":"Choose","options":["A"],"author":owner}),
    )?["id"]
        .take();
    ledger.native_call(
        &project,
        "task_link",
        &json!({"task":root,"targets":[child],"relation":"block","author":owner}),
    )?;
    let store = TestExecutor {
        ledger: std::sync::Arc::new(ledger),
        calls: Default::default(),
    };
    let services = Services::new(store.clone(), None);
    let args = api::taskservice::tasklist::input::In::from_json_value(
        json!({"all":true,"projectOrder":[],"limit":"1"}),
    )
    .unwrap();
    let input = encode_binary(args).unwrap_or_else(|_| panic!("encode taskList"));
    let output = services
        .invoke("TaskService", "taskList", Payload::Ueba(&input))
        .await
        .unwrap_or_else(|_| panic!("taskList failed"));
    let page: api::taskservice::tasklist::out::Out =
        decode_binary(&output).unwrap_or_else(|_| panic!("decode taskList"));
    assert_eq!(page.next_project.as_ref(), Some(&project));
    assert!(page.unavailable.is_empty() && !page.items[0].context);
    assert_eq!(store.calls.swap(0, std::sync::atomic::Ordering::Relaxed), 1);
    for (service, method, args, pointer, expected) in [
        (
            "ProjectService",
            "projectResolve",
            json!({"directory":project}),
            "/root",
            json!(project),
        ),
        (
            "ProjectService",
            "projectStatus",
            json!({"project":project}),
            "/items/0/context",
            json!(false),
        ),
        (
            "TaskService",
            "taskProjects",
            json!({"all":true,"task":root}),
            "/projects",
            json!([project]),
        ),
        (
            "TaskService",
            "taskList",
            json!({"all":true,"projectOrder":[],"text":"Choose","treeContext":true}),
            "/items/0/context",
            json!(true),
        ),
        (
            "TaskService",
            "taskLinks",
            json!({"project":project,"task":root}),
            "/items/0/peer/id",
            child.clone(),
        ),
        (
            "TaskService",
            "taskShow",
            json!({"project":project,"task":child}),
            "/task/optionsTotal",
            json!("1"),
        ),
        (
            "TaskService",
            "taskContext",
            json!({"project":project,"task":root}),
            "/decisions/0/id",
            child.clone(),
        ),
        (
            "DecisionService",
            "taskDecisions",
            json!({"all":true,"projectOrder":[project]}),
            "/items/0/optionPreviews/0/label",
            json!("A"),
        ),
        (
            "ActivityService",
            "timeline",
            json!({"project":project,"groups":["decisions"]}),
            "/items/0/taskId",
            child,
        ),
    ] {
        let bytes = serde_json::to_vec(&args)?;
        let result = services
            .invoke(service, method, Payload::Json(&bytes))
            .await
            .unwrap_or_else(|_| panic!("{method} failed"));
        let row: Value = serde_json::from_slice(&result)?;
        assert_eq!(row.pointer(pointer), Some(&expected), "{method}: {row}");
        assert_eq!(
            store.calls.swap(0, std::sync::atomic::Ordering::Relaxed),
            1,
            "{method}"
        );
    }
    Ok(())
}

#[tokio::test]
async fn flow_pass_finish_clears_next_for_mcp_and_rpc() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let project = temp.path().canonicalize()?.join("work");
    std::fs::create_dir(&project)?;
    let ledger = crate::ledger::Ledger::open(temp.path().join("registry"))?;
    let project = ledger.register(project.to_str().unwrap())?;
    let store = TestExecutor {
        ledger: std::sync::Arc::new(ledger),
        calls: Default::default(),
    };
    let call = |name: &'static str, args: Value| {
        store.call_operation(
            operations::lookup(name).unwrap(),
            args.as_object().unwrap().clone(),
        )
    };
    let owner = json!({"kind":"owner"});
    for rpc in [false, true] {
        let added = call("task_add", json!({"project":project,"author":owner,"type":"task","title":"Review","next":"Inspect"})).await?;
        let task = &added["id"];
        let scope = json!({"project":project,"task":task});
        let adopt = call(
            "flow_budget_adopt",
            json!({"project":project,"task":task,"author":owner,"used":0}),
        )
        .await?;
        call(
            "flow_start",
            json!({"project":project,"task":task,"author":owner}),
        )
        .await?;
        let reserve = call("flow_pass_reserve", json!({"project":project,"task":task,"author":owner,"key":"review","assignment":"Inspect"})).await?;
        for (name, result) in [("flow_budget_adopt", adopt), ("flow_pass_reserve", reserve)] {
            let mut response = projection::response(name, result);
            let receipt = api::BudgetReceipt::from_json_value(response["receipt"].take()).unwrap();
            assert_eq!(receipt.task_revision, None);
        }
        let before = call("task_show", scope.clone()).await?;
        assert_eq!(before["next"], "Inspect");
        let mut finish = json!({"project":project,"task":task,"author":owner,"key":"review","outcome":"Reviewed","next":null,"if_task_revision":0});
        assert!(call("flow_pass_finish", finish.clone()).await.is_err());
        assert_eq!(call("task_show", scope.clone()).await?["next"], "Inspect");
        assert!(call("flow_pass_assert_idle", scope.clone()).await.is_err());
        finish.as_object_mut().unwrap().remove("if_task_revision");
        let revision = if rpc {
            finish["next"] = api::TextChange { value: None }.to_json_value().unwrap();
            let response = execute(&store, "flow_pass_finish", finish).await?;
            api::flowservice::flowpassfinish::out::Out::from_json_value(response)
                .unwrap()
                .receipt
                .task_revision
        } else {
            call("flow_pass_finish", finish).await?["task_revision"].as_i64()
        };
        call("flow_pass_assert_idle", scope.clone()).await?;
        let after = call("task_show", scope).await?;
        assert_eq!(after.get("next"), Some(&Value::Null));
        assert_ne!(after["revision"], before["revision"]);
        assert_eq!(after["revision"].as_i64(), revision);
    }
    Ok(())
}
