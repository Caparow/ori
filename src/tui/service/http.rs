use super::{ServiceError, Unreachable, response_error, validate_operation};
use crate::{native_client::OperationClient, rpc_client, services::camel};
use anyhow::{Context, Result, bail};
use ori_api::{
    baboon_runtime::BaboonCodecContext,
    ori::api::{self, Failure},
};
use serde_json::{Map, Value, json};
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct Http {
    transport: rpc_client::Http,
    schemas: Arc<Value>,
}

impl Http {
    pub(super) fn new(port: u16) -> Self {
        let mut spec: Value = serde_json::from_str(include_str!(
            "../../../api/openapi/ori_api/v1_0_0/openapi.json"
        ))
        .expect("Baboon OpenAPI");
        Self {
            transport: rpc_client::Http::new(port),
            schemas: Arc::new(spec["components"]["schemas"].take()),
        }
    }

    fn failure(&self, failure: Failure) -> Result<ServiceError> {
        let value = failure.to_json_value()?;
        Ok(serde_json::from_value(
            self.view(&self.schemas["ori_api_Failure"], value)?,
        )?)
    }

    // Baboon encodes i64 as strings. Follow the output schema so text IDs stay text.
    fn view(&self, schema: &Value, value: Value) -> Result<Value> {
        let schema = schema["oneOf"].get(0).unwrap_or(schema);
        let record = schema["$ref"].as_str().and_then(|r| r.rsplit('/').next());
        let schema = record.map_or(schema, |key| &self.schemas[key]);
        match value {
            Value::Array(items) => Ok(Value::Array(
                items
                    .into_iter()
                    .map(|v| self.view(&schema["items"], v))
                    .collect::<Result<_>>()?,
            )),
            Value::Object(fields) => {
                let mut row = Map::new();
                for (name, v) in fields {
                    if v.is_null() {
                        continue;
                    }
                    if record == Some("ori_api_EventData") {
                        return self.view(&self.schemas[format!("ori_api_EventData_{name}")], v);
                    }
                    let field = schema["properties"]
                        .get(&name)
                        .unwrap_or(&schema["additionalProperties"]);
                    let mut item = self.view(field, v)?;
                    if record == Some("ori_api_Event") && name == "payload" {
                        row.append(item.as_object_mut().context("Invalid event payload")?);
                    } else {
                        row.insert(snake(&name), item);
                    }
                }
                if record == Some("ori_api_TextChange") {
                    return Ok(row.remove("value").unwrap_or(Value::Null));
                }
                Ok(row.into())
            }
            Value::String(text) if schema["format"] == "int64" => Ok(text.parse::<i64>()?.into()),
            value => Ok(value),
        }
    }
}

fn snake(name: &str) -> String {
    let mut key = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() {
            key.push('_');
        }
        key.push(c.to_ascii_lowercase());
    }
    key
}

fn input(name: &str, args: Map<String, Value>) -> Value {
    let mut fields = Map::new();
    for (key, value) in args {
        let value = match (name, key.as_str()) {
            ("task_answer", "answer") if value.is_string() => json!({"Literal":{"text":value}}),
            ("task_answer", "answer") => json!({"Choice":{"option":value}}),
            (_, "next" | "deadline")
            | ("task_add" | "task_update", "assignee" | "position" | "pr_url") => {
                json!({"value":value})
            }
            _ => value,
        };
        fields.insert(camel(&key), value);
    }
    fields.into()
}

fn result(mut row: Value) -> Value {
    for key in ["task", "artifact", "upload", "flow", "receipt"] {
        if row[key].is_object() {
            let mut inner = row[key].take();
            if row["mapping"].is_array() {
                inner["mapping"] = row["mapping"].take();
            }
            return inner;
        }
    }
    row
}

fn client_error(error: Box<dyn std::error::Error>) -> anyhow::Error {
    if error.is::<Unreachable>() {
        return Unreachable.into();
    }
    match error.downcast::<ServiceError>() {
        Ok(error) => (*error).into(),
        Err(error) => anyhow::anyhow!("{error}"),
    }
}

macro_rules! clients {
    ($( $service:ident { $( $method:ident ),+ } )+) => { pastey::paste! {
        impl OperationClient for Http {
            async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
                let wire = input(name, args);
                let value = match name {
                    $($(stringify!([<$method:snake>]) => {
                        let client = api::[<$service:snake _client>]::[<$service Client>]::new(
                            rpc_client::json_only,
                            self.transport.json({
                                let http = self.clone();
                                move |status, envelope| response_error(status, envelope.and_then(|failure| http.failure(failure)))
                            }),
                            BaboonCodecContext::Compact,
                        );
                        let request = api::[<$service:lower>]::[<$method:lower>]::input::In::from_json_value(wire)?;
                        let response = Box::pin(client.[<$method:snake _json>](request)).await.map_err(client_error)?;
                        let record = concat!("ori_api_", stringify!($service), "_", stringify!($method), "_out");
                        self.view(&self.schemas[record], response.to_json_value()?)?
                    },)+)+
                    _ => bail!("Unknown service operation {name}"),
                };
                let data = result(value);
                validate_operation(name, &data)?;
                Ok(data)
            }
        }
    }}
}

crate::services::declare!(clients);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_projects_event_ids_and_sparse_changes() -> Result<()> {
        let http = Http::new(0);
        let history = api::taskservice::taskhistory::out::Out::from_json_value(json!({
            "project": "/work", "taskId": "A-T-2",
            "events": [
                {"type": "move", "id": "9007199254740993", "payload": {"Movement": {"sourceId": "A-T-1"}}},
                {"type": "updated", "payload": {"Update": {"patch": {"next": {"value": null}}}}}
            ]
        }))?;
        let page = http.view(
            &http.schemas["ori_api_TaskService_taskHistory_out"],
            history.to_json_value()?,
        )?;
        assert_eq!(page["events"][0]["id"], 9007199254740993i64);
        assert_eq!(page["events"][0]["source_id"], "A-T-1");
        assert_eq!(page["events"][1]["patch"], json!({"next": null}));
        Ok(())
    }

    #[test]
    fn conflict_preserves_error_type_through_generated_client() {
        let http = Http::new(0);
        let envelope=http.failure(Failure::from_json(r#"{"code":"conflict","message":"stale","fix":"refresh","detail":{"currentRevision":"9007199254740993","changedFields":["title"]}}"#).unwrap());
        let error = response_error(reqwest::StatusCode::CONFLICT, envelope);
        let refusal = client_error(error);
        let typed = refusal
            .downcast_ref::<ServiceError>()
            .expect("typed conflict");
        assert_eq!(typed.detail["current_revision"], 9007199254740993i64);
    }

    #[test]
    fn sparse_changes_include_flow_and_reopen() {
        for name in ["task_reopen", "flow_pause", "flow_await"] {
            let fields = crate::operations::into_arguments(json!({"next":null}));
            assert_eq!(input(name, fields), json!({"next":{"value":null}}));
        }
    }
}
