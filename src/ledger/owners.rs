use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

pub(super) fn req<'a>(args: &'a Value, name: &str) -> Result<&'a str> {
    args[name]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .with_context(|| format!("invalid_argument: missing {name}"))
}
pub(super) fn array(value: &Value) -> Result<&Vec<Value>> {
    value
        .as_array()
        .context("invalid_argument: address must be an array")
}
pub(super) fn segment(s: &Value) -> Result<(&str, &str)> {
    let kind = req(s, "kind")?;
    let label = req(s, "id")?;
    ensure!(
        crate::vocabulary::KINDS.contains(&kind),
        "invalid_argument: unknown address kind"
    );
    ensure!(
        crate::vocabulary::valid_address_label(label)
            || label
                .strip_prefix('@')
                .is_some_and(|n| n.parse::<i64>().is_ok_and(|n| n > 0)),
        "invalid_argument: invalid identifier"
    );
    Ok((kind, label))
}
pub(super) fn child(db: &Connection, owner: i64, kind: &str, label: &str) -> Result<Option<i64>> {
    Ok(db
        .query_row(
            "SELECT id FROM work_nodes WHERE parent=? AND kind=? AND label=?",
            params![owner, kind, label],
            |r| r.get(0),
        )
        .optional()?)
}
pub(super) fn resolve_owner(db: &Connection, address: &Value) -> Result<i64> {
    if let Some(id) = address.as_str() {
        return resolve(db, id);
    }
    let mut parent = 0;
    for s in array(address)? {
        let (kind, id) = segment(s)?;
        parent = child(db, parent, kind, id)?.with_context(|| format!("not_found: {kind} {id}"))?;
    }
    Ok(parent)
}
pub(super) fn owner_address(db: &Connection, id: i64) -> Result<Value> {
    let mut stmt=db.prepare("WITH RECURSIVE a(id,parent,kind,label,depth) AS (SELECT id,parent,kind,label,1 FROM work_nodes WHERE id=? UNION ALL SELECT n.id,n.parent,n.kind,n.label,a.depth+1 FROM work_nodes n JOIN a ON n.id=a.parent) SELECT kind,label FROM a ORDER BY depth DESC")?;
    let rows = stmt
        .query_map([id], |r| {
            Ok(json!({"kind":r.get::<_,String>(0)?,"id":r.get::<_,String>(1)?}))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    ensure!(id == 0 || !rows.is_empty(), "not_found: task");
    Ok(Value::Array(rows))
}
pub(super) fn row_data(db: &Connection, id: i64) -> Result<Value> {
    let (rev, origin, data, archived): (i64, String, String, bool) = db
        .prepare_cached(
            "SELECT n.revision,n.origin,n.data,n.archived FROM work_nodes n WHERE n.id=?",
        )?
        .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .optional()?
        .context("not_found: task")?;
    let mut value: Value = serde_json::from_str(&data)?;
    value["origin"] = serde_json::from_str(&origin)?;
    value["revision"] = rev.into();
    value["archived"] = archived.into();
    Ok(value)
}
/// Id of the top-level task above the task selected by the SQL expression `owner`.
pub(in crate::ledger) fn top_sql(owner: &str) -> String {
    format!(
        "WITH RECURSIVE a(id,parent) AS (SELECT id,parent FROM work_nodes WHERE id={owner}
            UNION ALL SELECT w.id,w.parent FROM a JOIN work_nodes w ON w.id=a.parent)
         SELECT id FROM a WHERE parent=0"
    )
}
pub(super) fn top(db: &Connection, id: i64) -> Result<i64> {
    if id == 0 {
        return Ok(0);
    }
    Ok(db
        .prepare_cached(&top_sql("?"))?
        .query_row([id], |r| r.get(0))?)
}
pub(super) fn historical(db: &Connection, owner: i64) -> Result<bool> {
    Ok(db.prepare_cached("WITH RECURSIVE ancestry(id,parent,archived) AS (
        SELECT id,parent,archived FROM work_nodes WHERE id=? UNION ALL
        SELECT n.id,n.parent,n.archived FROM ancestry a JOIN work_nodes n ON n.id=a.parent)
        SELECT EXISTS(SELECT 1 FROM ancestry a JOIN entry_status s ON s.entry_id=a.id WHERE a.archived OR s.status='closed')")?
        .query_row([owner],|r|r.get(0))?)
}

pub(super) fn active(db: &Connection, id: i64) -> Result<()> {
    if id != 0 {
        let archived: bool = db.query_row(
            "SELECT archived FROM work_nodes WHERE id=?",
            [top(db, id)?],
            |r| r.get(0),
        )?;
        ensure!(!archived, crate::error::Refusal::TASK_ARCHIVED);
    }
    Ok(())
}

pub(in crate::ledger) fn resolve(db: &Connection, public_id: &str) -> Result<i64> {
    db.query_row(
        "SELECT owner FROM task_ids WHERE public_id=?",
        [public_id],
        |r| r.get(0),
    )
    .optional()?
    .with_context(|| format!("not_found: task {public_id}"))
}
pub(in crate::ledger) fn identifier(db: &Connection, owner: i64) -> Result<String> {
    db.query_row(
        "SELECT public_id FROM task_ids WHERE owner=?",
        [owner],
        |r| r.get(0),
    )
    .optional()?
    .context("not_found: task")
}

pub(super) fn affected_sql(owner: &str) -> String {
    format!(
        "SELECT t.public_id FROM task_affected a JOIN task_ids t ON t.owner=a.target WHERE a.owner={owner}"
    )
}

pub(super) fn bind_affected(db: &Connection, owner: i64, value: &Value) -> Result<bool> {
    let target = resolve(
        db,
        value
            .as_str()
            .context("invalid_argument: expected affected task ID")?,
    )?;
    Ok(db.execute("INSERT INTO task_affected VALUES(?,?) ON CONFLICT(owner) DO UPDATE SET target=excluded.target WHERE target<>excluded.target",params![owner,target])? != 0)
}
