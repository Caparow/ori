use crate::{ledger::receipts::revision, vocabulary::Author};
use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
pub(super) fn check_rev(args: &Value, rev: i64) -> Result<()> {
    if let Some(n) = args.get("if_revision").filter(|v| !v.is_null())
        && n.as_i64() != Some(rev)
    {
        return Err(crate::error::OriError::revision(rev, None).into());
    }
    Ok(())
}
pub(super) fn check_task_rev(
    db: &Connection,
    owner: i64,
    expected: Option<i64>,
    current: i64,
) -> Result<()> {
    let Some(expected) = expected.filter(|&rev| rev != current) else {
        return Ok(());
    };
    let mut fields = std::collections::BTreeSet::new();
    let mut query = db.prepare_cached(
        "SELECT event FROM work_events WHERE owner=? AND json_extract(event,'$.revision')>?",
    )?;
    for row in query.query_map(params![owner, expected], |r| r.get::<_, String>(0))? {
        let event: Value = serde_json::from_str(&row?)?;
        let known: &[&str] = match event["type"].as_str() {
            Some("updated") => {
                if event.get("tags_added").is_some() || event.get("tags_removed").is_some() {
                    fields.insert("tags".to_owned());
                }
                if let Some(changed) = event["timeline_fields"].as_array() {
                    fields.extend(changed.iter().filter_map(Value::as_str).map(str::to_owned));
                } else if let Some(patch) = event["patch"].as_object() {
                    fields.extend(
                        patch
                            .keys()
                            .filter(|k| {
                                !matches!(
                                    k.as_str(),
                                    "id" | "task" | "request_key" | "if_revision" | "author"
                                )
                            })
                            .map(|k| match k.as_str() {
                                "tags" | "add_tags" | "remove_tags" => "tags".to_owned(),
                                _ => k.clone(),
                            }),
                    );
                }
                &[]
            }
            Some("note") => &["notes"],
            Some("task_answer" | "task_reopen") => &["answer", "status"],
            Some("branch_archive" | "branch_reopen") => &["archived"],
            Some("archive" | "reopen") => &["archived", "status", "disposition"],
            Some("task_link" | "task_unlink") => &["links"],
            Some("move") => &["parent"],
            Some("log") => &["log"],
            _ => &[],
        };
        fields.extend(known.iter().map(|s| s.to_string()));
    }
    let fields = (!fields.is_empty()).then(|| fields.into_iter().collect());
    Err(crate::error::OriError::revision(current, fields).into())
}
pub(super) fn new_data(title: &str, desc: &str, status: &str) -> Value {
    json!({"title":title,"desc":desc,"status":status,"next":null,"assignee":null,"disposition":null,
    "finding":null,"acceptance":null,"position":null,"working_revision":null,"notes":[],"references":[]})
}
pub(super) fn insert_generated_node(
    db: &Connection,
    parent: i64,
    kind: &str,
    public_id: &str,
    data: &Value,
) -> Result<i64> {
    let locator: String = db.query_row(
        "SELECT '@'||(coalesce(max(id),0)+1) FROM work_nodes",
        [],
        |r| r.get(0),
    )?;
    db.prepare_cached(
        "INSERT INTO work_nodes(parent,kind,label,ordinal,origin,revision,data)
        SELECT ?1,?2,?3,coalesce(max(ordinal),-1)+1,?4,?5,?6 FROM work_nodes WHERE parent=?1",
    )?
    .execute(params![
        parent,
        kind,
        locator,
        json!(public_id).to_string(),
        revision(db)?,
        data.to_string()
    ])?;
    Ok(db.last_insert_rowid())
}
pub(super) fn append_note(data: &mut Value, text: &str, author: &Author) -> Result<Value> {
    data["notes"]
        .as_array_mut()
        .context("invalid stored notes")?
        .push(json!({"text":text,"author":author}));
    Ok(json!({"type":"note","note":{"text":text}}))
}
pub(super) fn store(db: &Connection, id: i64, mut data: Value) -> Result<()> {
    let object = data.as_object_mut().context("invalid object")?;
    for key in ["project", "address", "revision", "origin", "archived"] {
        object.remove(key);
    }
    let encoded = data.to_string();
    let differs: bool = db.query_row(
        "SELECT data<>?1 FROM work_nodes WHERE id=?2",
        params![encoded, id],
        |r| r.get(0),
    )?;
    if differs {
        db.execute(
            "UPDATE work_nodes SET data=?,revision=? WHERE id=?",
            params![encoded, revision(db)?, id],
        )?;
    }
    Ok(())
}
pub(super) fn subtree(db: &Connection, id: i64) -> Result<Vec<i64>> {
    let mut stmt=db.prepare("WITH RECURSIVE t(id) AS (SELECT ? UNION ALL SELECT n.id FROM work_nodes n JOIN t ON n.parent=t.id) SELECT id FROM t")?;
    Ok(stmt
        .query_map([id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
