use crate::operations::{Kind, Operation};
use crate::services::camel;
use serde_json::{Map, Value, json};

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

pub(super) fn arguments(op: &Operation, mut input: Value) -> Map<String, Value> {
    let mut args = Map::new();
    for field in op.fields {
        let mut value = input[camel(field.name)].take();
        if value.is_null() {
            continue;
        }
        match field.kind {
            Kind::Range(_, _) => value = number(&value),
            Kind::Nullable | Kind::NullableEnum(_) => value = value["value"].take(),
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
        for field in [
            "assignee",
            "next",
            "position",
            "pr_url",
            "lens",
            "verdict",
            "revision_reviewed",
        ] {
            if let Some(change) = patch.get_mut(field) {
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
        "artifact_add"
        | "artifact_link"
        | "artifact_upload_finish"
        | "artifact_remove"
        | "artifact_show" => value = json!({"artifact":value}),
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
