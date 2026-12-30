pub(super) mod output;

use crate::vocabulary::REVIEW_TEXT_CHARS;
use anyhow::{Result, ensure};
use serde_json::{Value, json};

pub(super) const EXCERPT: usize = 4096;
pub(super) fn excerpt(text: &str, start: usize, limit: usize) -> Result<(&str, usize)> {
    ensure!(
        start <= text.len() && text.is_char_boundary(start),
        "invalid_argument: UTF-8 offset"
    );
    let mut end = start.saturating_add(limit).min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1
    }
    ensure!(
        end > start || start == text.len(),
        "invalid_argument: limit must fit the next UTF-8 character"
    );
    Ok((&text[start..end], end))
}
pub(super) fn bounded(project: &str, owner: i64, data: Value) -> Result<Value> {
    let rev = data["revision"].as_i64().unwrap_or(0);
    bounded_as(project, owner, data, "task", rev)
}
pub(super) fn bounded_as(
    project: &str,
    owner: i64,
    mut data: Value,
    source: &str,
    revision: i64,
) -> Result<Value> {
    let mut parts = Vec::new();
    trim(&mut data, "", source, revision, EXCERPT, &mut parts)?;
    attach(project, owner, &mut data, parts);
    Ok(data)
}

pub(super) fn compact_header(
    project: &str,
    owner: i64,
    data: &mut Value,
    source: &str,
    fields: &[&str],
    limit: usize,
) -> Result<()> {
    let revision = data["revision"].as_i64().expect("header revision");
    let mut parts = match data.as_object_mut().unwrap().remove("continuations") {
        Some(Value::Array(parts)) => parts,
        _ => Vec::new(),
    };
    for &field in fields {
        let Some(value) = data.pointer_mut(field) else {
            continue;
        };
        if let Some(cursor) = parts.iter_mut().find(|c| c["field"] == field) {
            // The original digest and total still describe the uncut field.
            if let Value::String(text) = value {
                text.truncate(text.floor_char_boundary(limit));
                cursor["offset"] = text.len().into();
            }
        } else {
            trim(value, field, source, revision, limit, &mut parts)?;
        }
    }
    attach(project, owner, data, parts);
    Ok(())
}

fn trim(
    value: &mut Value,
    path: &str,
    source: &str,
    revision: i64,
    limit: usize,
    out: &mut Vec<Value>,
) -> Result<()> {
    match value {
        Value::Object(fields) => {
            for (key, v) in fields {
                if matches!(
                    key.as_str(),
                    "address"
                        | "origin"
                        | "id"
                        | "project"
                        | "task_id"
                        | "parent"
                        | "affected"
                        | "budget_root"
                        | "source_parent"
                        | "destination_parent"
                        | "source_project"
                        | "destination_project"
                        | "source_id"
                        | "destination_id"
                ) || (key == "root" && v.is_string())
                {
                    continue;
                }
                let field = format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"));
                trim(v, &field, source, revision, limit, out)?;
            }
        }
        Value::String(text) if text.len() > limit => {
            let (part, offset) = excerpt(text, 0, limit)?;
            out.push(json!({"source":source,"field":path,"revision":revision,"offset":offset,"total":text.len(),"digest":crate::records::digest(text)}));
            *value = part.into();
        }
        Value::Array(items) if !items.is_empty() => {
            let raw = serde_json::to_string(items)?;
            if raw.len() > limit {
                out.push(json!({"source":source,"field":path,"revision":revision,"offset":0,"total":raw.len(),"encoding":"json","digest":crate::records::digest(&raw)}));
                items.clear();
            }
        }
        _ => {}
    }
    Ok(())
}

fn attach(project: &str, owner: i64, data: &mut Value, mut parts: Vec<Value>) {
    for cursor in &mut parts {
        cursor["scope"] = field_scope(project, owner, cursor).into();
    }
    if !parts.is_empty() {
        data["continuations"] = parts.into();
    }
}
pub(super) fn field_scope(project: &str, owner: i64, cursor: &Value) -> String {
    crate::records::digest(
        &json!([
            project,
            "task_read",
            owner,
            cursor["source"],
            cursor["revision"],
            cursor["field"],
            cursor["encoding"],
            cursor["digest"],
            cursor["total"]
        ])
        .to_string(),
    )
}
pub(super) fn task_fields(item: &mut Value) {
    if !item["id"].is_string() || !item["status"].is_string() || !item["type"].is_string() {
        return;
    }
    flatten_review(item);
    let fields = item.as_object_mut().unwrap();
    if let Some(Value::Object(finding)) = fields.remove("finding") {
        for (field, value) in finding {
            let name = match field.as_str() {
                "status" => "finding_status",
                "kind" => "finding_kind",
                other => other,
            };
            fields.insert(name.into(), value);
        }
    }
}

pub(in crate::ledger) fn flatten_review(item: &mut Value) {
    let fields = item.as_object_mut().unwrap();
    if let Some(Value::Object(review)) = fields.remove("review") {
        fields.extend(review);
    }
}

pub(in crate::ledger) fn flatten_review_summary(item: &mut Value) {
    if let Some(review) = item["review"].as_object_mut() {
        for value in review.values_mut() {
            if let Value::String(text) = value
                && let Some((end, _)) = text.char_indices().nth(REVIEW_TEXT_CHARS)
            {
                text.truncate(end);
            }
        }
    }
    flatten_review(item);
}
