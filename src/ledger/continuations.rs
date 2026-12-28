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
    fn trim(
        value: &mut Value,
        path: &str,
        source: &str,
        revision: i64,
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
                    trim(v, &field, source, revision, out)?;
                }
            }
            Value::String(text) if text.len() > EXCERPT => {
                let (part, offset) = excerpt(text, 0, EXCERPT)?;
                out.push(json!({"source":source,"field":path,"revision":revision,"offset":offset,"total":text.len(),"digest":crate::records::digest(text)}));
                *value = part.into();
            }
            Value::Array(items) if !items.is_empty() => {
                let raw = serde_json::to_string(items)?;
                if raw.len() > EXCERPT {
                    out.push(json!({"source":source,"field":path,"revision":revision,"offset":0,"total":raw.len(),"encoding":"json","digest":crate::records::digest(&raw)}));
                    items.clear();
                }
            }
            _ => {}
        }
        Ok(())
    }
    let mut parts = Vec::new();
    trim(&mut data, "", source, revision, &mut parts)?;
    for cursor in &mut parts {
        cursor["scope"] = field_scope(project, owner, cursor).into();
    }
    if !parts.is_empty() {
        data["continuations"] = parts.into();
    }
    Ok(data)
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
