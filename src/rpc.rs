mod projection;

use crate::{
    error::{ErrorCode, OriError},
    operations,
    store::Store,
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
use serde_json::{Value, json};

#[derive(Clone)]
pub(crate) struct Services {
    store: Store,
    status: StatusService,
}

impl Services {
    pub(crate) fn new(store: Store, semantic: bool) -> Self {
        Self {
            store,
            status: StatusService { semantic },
        }
    }
}

#[derive(Clone)]
struct StatusService {
    semantic: bool,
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
    let code = serde_json::from_value(json!(failure.code)).expect("Ori error code");
    let status = OriError::new(code, &failure.message).status();
    transport::Failure::json(status, failure.to_json().expect("generated failure"))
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
            semantic_search: self.semantic,
            semantic_fix: (!self.semantic)
                .then(|| crate::search::SearchOptions::SEMANTIC_FIX.into()),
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

async fn execute(store: &Store, name: &str, input: Value) -> Result<Value, OriError> {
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
        impl Services {
            fn $domain(&self) -> &StatusService {
                &self.status
            }
        }
    };
    ($service:ident $domain:ident { $( $op:ident $module:ident, )+ }) => {
        struct $service<'a>(&'a Store);

        impl Services {
            fn $domain(&self) -> $service<'_> {
                $service(&self.store)
            }
        }

        impl api::$service for $service<'_> {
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

        impl Invoke for Services {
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

#[tokio::test]
async fn flow_pass_finish_clears_next_for_mcp_and_rpc() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let project = temp.path().canonicalize()?.join("work");
    std::fs::create_dir(&project)?;
    let ledger = crate::ledger::Ledger::open(temp.path().join("registry"))?;
    let store = Store::with_search(ledger, crate::search::SearchOptions::default().factory());
    let project = store
        .register(project.to_str().unwrap().to_owned(), None)
        .await?;
    let call =
        |name: &'static str, args: Value| store.call(name, args.as_object().unwrap().clone());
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
