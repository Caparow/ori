use crate::error::OriError;
use crate::operations::{Field, Kind, Operation};
use crate::services::camel;
use ori_api::ori::api::{Author, TextChange};
use serde_json::{Map, Value, json};

// Baboon ignores unknown keys. A misspelled owner would select a project file.
pub(super) fn check_fields(fields: &[Field], input: &Value, path: &str) -> Result<(), OriError> {
    let Some(object) = input.as_object() else {
        return Ok(());
    };
    let unknown = |field: &str| {
        OriError::invalid_input(
            format!("unknown field {path}.{field}"),
            "Use the camelCase fields from the generated service input.",
        )
    };
    for (key, value) in object {
        let field = fields
            .iter()
            .find(|f| camel(f.name) == *key)
            .ok_or_else(|| unknown(key))?;
        let shape = match field.kind {
            Kind::Records(nested) => {
                if let Some(items) = value.as_array() {
                    for (i, item) in items.iter().enumerate() {
                        check_fields(nested, item, &format!("{path}.{key}[{i}]"))?;
                    }
                }
                continue;
            }
            Kind::Author => Author {
                kind: String::new(),
                agent: None,
                session: None,
            }
            .to_json_value(),
            _ if field.is_text_change() => TextChange { value: None }.to_json_value(),
            _ => continue,
        }
        .expect("generated record shape");
        if let Some(record) = value.as_object()
            && let Some(extra) = record.keys().find(|name| shape.get(name).is_none())
        {
            return Err(unknown(&format!("{key}.{extra}")));
        }
    }
    Ok(())
}

pub(super) fn camel_keys(value: Value) -> Value {
    match value {
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(key, v)| {
                    let value = if matches!(key.as_str(), "states" | "flow_states") {
                        v
                    } else {
                        camel_keys(v)
                    };
                    (camel(&key), value)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(camel_keys).collect()),
        other => other,
    }
}

fn number(v: &Value) -> Value {
    v.as_str()
        .expect("Baboon i64 string")
        .parse::<i64>()
        .unwrap()
        .into()
}

pub(super) fn arguments(op: &Operation, input: Value) -> Map<String, Value> {
    project_fields(op.fields, input)
}

fn project_fields(fields: &[Field], mut input: Value) -> Map<String, Value> {
    let mut args = Map::new();
    for field in fields {
        let mut value = input[camel(field.name)].take();
        if value.is_null() {
            continue;
        }
        match field.kind {
            Kind::Range(_, _) => value = number(&value),
            Kind::Records(fields) => {
                for item in value.as_array_mut().expect("Baboon record list") {
                    *item = Value::Object(project_fields(fields, item.take()));
                }
            }
            _ if field.is_text_change() => value = value["value"].take(),
            Kind::Author => value.as_object_mut().unwrap().retain(|_, v| !v.is_null()),
            Kind::Answer => {
                value = if let Some(choice) = value.get("Choice") {
                    number(&choice["option"])
                } else {
                    value["Literal"]["text"].take()
                };
            }
            _ => {}
        }
        args.insert(field.name.into(), value);
    }
    args
}

fn event(value: &mut Value) {
    let row = value.as_object_mut().expect("event record");
    if row
        .get("continuations")
        .and_then(Value::as_array)
        .is_some_and(|pins| pins.iter().any(|pin| pin["field"] == ""))
    {
        return;
    }
    let (branch, fields): (&str, &[&str]) = match row["type"].as_str().expect("event type") {
        "created" | "import" => (
            "Creation",
            &["desc", "parent", "options", "question", "patch", "tags"],
        ),
        "updated" => ("Update", &["patch", "tags_added", "tags_removed"]),
        "status" | "reopen" => ("Transition", &["patch", "tags_added", "tags_removed"]),
        "log" => ("Log", &["text"]),
        "note" => {
            if let Some(mut note) = row.remove("note") {
                row.insert("text".into(), note["text"].take());
            }
            ("Note", &["text"])
        }
        "task_answer" | "task_reopen" => ("Decision", &["question", "answer", "option"]),
        "archive" | "branch_archive" | "branch_reopen" => ("Archive", &["root", "disposition"]),
        "move" => (
            "Movement",
            &[
                "source_project",
                "source_id",
                "destination_project",
                "destination_id",
                "source_parent",
                "destination_parent",
            ],
        ),
        "task_link" | "task_unlink" => ("Relation", &["link"]),
        "artifact_add" | "artifact_link" | "artifact_replace" | "artifact_remove" => {
            ("File", &["artifact_change"])
        }
        "flow_retired" => ("Retirement", &["retired_instance", "root"]),
        "flow_budget_adopt" => ("Adoption", &["adopted", "cap", "deadline"]),
        "flow_pass_reserve" | "flow_pass_finish" => {
            ("Pass", &["key", "round", "assignment", "outcome"])
        }
        "flow_start" | "flow_pause" | "flow_await" | "flow_resume" | "flow_close" => (
            "FlowChange",
            &[
                "instance",
                "previous_state",
                "state",
                "previous",
                "result",
                "checkpoint",
                "outcome",
                "wait_key",
            ],
        ),
        other => panic!("unknown event {other}"),
    };
    if let Some(patch) = row.get_mut("patch").and_then(Value::as_object_mut) {
        let update = crate::operations::lookup("task_update").expect("task_update operation");
        for field in update.fields.iter().filter(|field| field.is_text_change()) {
            if let Some(change) = patch.get_mut(field.name) {
                *change = json!({"value":change.take()});
            }
        }
    }
    let mut payload = Map::new();
    // A local move includes the task ID in timeline views. History uses the numeric event ID.
    if branch == "Movement" && row.get("id").is_some_and(Value::is_string) {
        payload.insert("id".into(), row.remove("id").unwrap());
    }
    for field in fields {
        if let Some(value) = row.remove(*field) {
            payload.insert((*field).to_owned(), value);
        }
    }
    row.insert("payload".into(), json!({(branch):payload}));
}

pub(super) fn response(name: &str, mut value: Value) -> Value {
    match name {
        "timeline" | "recap" | "task_history" | "project_status" => {
            let key = match name {
                "task_history" => "events",
                "project_status" => "recent",
                _ => "items",
            };
            for row in value[key].as_array_mut().expect("event page") {
                event(row);
            }
        }
        "task_log" => event(&mut value["event"]),
        "task_move" => {
            let mapping = value.as_object_mut().unwrap().remove("mapping");
            value = json!({"task":value,"mapping":mapping});
        }
        "task_add" | "task_show" | "task_update" | "task_note" | "task_archive" | "task_reopen"
        | "task_answer" => value = json!({"task":value}),
        "artifact_add" | "artifact_link" | "artifact_upload_finish" | "artifact_remove" => {
            value = json!({"artifact":value})
        }
        "artifact_show" => {
            let cursor = value.as_object_mut().unwrap().remove("next_cursor");
            value = json!({"artifact":value,"next_cursor":cursor});
        }
        "artifact_upload_begin" | "artifact_upload_chunk" | "artifact_upload_status" => {
            value = json!({"upload":value})
        }
        "flow_status" | "flow_start" | "flow_pause" | "flow_await" | "flow_resume"
        | "flow_close" => value = json!({"flow":value}),
        "flow_budget_adopt" | "flow_pass_reserve" | "flow_pass_finish" => {
            value = json!({"receipt":value})
        }
        _ => {}
    }
    camel_keys(value)
}

#[test]
fn batch_targets_preserve_owners_and_integer_revisions() {
    let op = crate::operations::lookup("artifact_update").unwrap();
    let input = json!({"items":[
        {"task":null,"name":"a","newName":"b","ifRevision":"9223372036854775807"},
        {"task":"T","name":"a","newName":"b","ifRevision":"2"}
    ]});
    assert_eq!(
        arguments(op, input)["items"],
        json!([
            {"name":"a","new_name":"b","if_revision":i64::MAX},
            {"task":"T","name":"a","new_name":"b","if_revision":2}
        ])
    );
}

#[test]
fn event_patch_tracks_task_update_text_changes() {
    let op = crate::operations::lookup("task_update").unwrap();
    for field in op.fields {
        for value in [json!("set"), Value::Null] {
            let mut record = json!({"type":"updated","patch":{(field.name):value}});
            event(&mut record);
            let expected = if field.is_text_change() {
                json!({"value":value})
            } else {
                value
            };
            assert_eq!(
                record["payload"]["Update"]["patch"],
                json!({(field.name):expected}),
            );
        }
    }
}
