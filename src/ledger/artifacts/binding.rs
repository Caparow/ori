use super::files::absolute;
use crate::{
    ledger::{events, owners, receipts},
    vocabulary::Author,
};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::path::Path;
fn active(db: &Connection, owner: i64, name: &str) -> Result<Option<i64>> {
    Ok(db
        .query_row(
            "SELECT revision FROM artifact_names WHERE owner=? AND name=?",
            params![owner, name],
            |r| r.get(0),
        )
        .optional()?)
}
fn public_revision(db: &Connection, revision: i64) -> Result<i64> {
    Ok(db
        .query_row(
            "SELECT number FROM artifact_move_ids WHERE revision=?",
            [revision],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(revision))
}
pub(super) fn guard(db: &Connection, owner: i64, name: &str, expected: Option<i64>) -> Result<()> {
    ensure!(
        active(db, owner, name)?
            .map(|r| public_revision(db, r))
            .transpose()?
            == expected,
        "conflict: artifact destination revision changed"
    );
    Ok(())
}

pub(in crate::ledger) fn pin(
    db: &Connection,
    project: &str,
    address: &Value,
    name: &str,
    revision: Option<i64>,
) -> Result<Value> {
    Ok(bound_pin(db, project, address, name, revision)?.1)
}
pub(in crate::ledger) fn bound_pin(
    db: &Connection,
    project: &str,
    address: &Value,
    name: &str,
    revision: Option<i64>,
) -> Result<(i64, Value)> {
    let rev = if let (Some(public_id), Some(r)) = (address.as_str(), revision) {
        let owner = owners::resolve(db, public_id)?;
        db.query_row("SELECT v.revision FROM artifact_versions v LEFT JOIN artifact_move_ids m ON m.revision=v.revision WHERE v.owner=? AND v.name=? AND coalesce(m.number,v.revision)=?",params![owner,name,r],|row|row.get(0)).optional()?.context("not_found: artifact revision for task")?
    } else if let Some(r) = revision {
        let sql = "SELECT b.revision FROM artifact_bindings b JOIN artifact_versions v ON v.revision=b.revision
            LEFT JOIN artifact_move_ids m ON m.revision=b.revision WHERE b.address=? AND v.name=? AND coalesce(m.number,b.revision)=?";
        db.query_row(sql, params![address.to_string(), name, r], |row| row.get(0))
            .optional()?
            .context("not_found: artifact binding")?
    } else {
        active(db, owners::resolve_owner(db, address)?, name)?
            .context("not_found: artifact name")?
    };
    Ok((rev, pin_value(db, project, address, name, rev)?))
}
pub(in crate::ledger) fn pin_value(
    db: &Connection,
    project: &str,
    address: &Value,
    name: &str,
    rev: i64,
) -> Result<Value> {
    let (source, location, size, sha): (String, String, Option<u64>, Option<String>) = db
        .query_row(
            "SELECT source,location,size,sha256 FROM artifact_versions WHERE revision=? AND name=?",
            params![rev, name],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?
        .context("not_found: artifact revision")?;
    let stored = source == "stored";
    let path = absolute(Path::new(project), &location, stored);
    let owner_key = if address.is_string() {
        "task_id"
    } else {
        "address"
    };
    let mut v = json!({"project":project,"name":name,"revision":public_revision(db,rev)?,"source":source,"location":location,"size":size,"sha256":sha,"path":path});
    if !address.as_array().is_some_and(Vec::is_empty) {
        v[owner_key] = address.clone();
    }
    if stored {
        v["storage_key"] = json!(location)
    } else if url::Url::parse(&location).is_ok() {
        v["url"] = json!(location)
    }
    Ok(v)
}

pub(super) struct Binding<'a> {
    pub(super) owner: i64,
    pub(super) address: &'a Value,
    pub(super) name: &'a str,
    pub(super) source: &'a str,
    pub(super) location: &'a str,
    pub(super) size: Option<u64>,
    pub(super) sha: Option<&'a str>,
    pub(super) author: &'a Author,
}

pub(super) fn record_change(
    db: &Connection,
    owner: i64,
    name: &str,
    author: &Author,
    next: Option<(i64, &str)>,
) -> Result<()> {
    let previous = active(db, owner, name)?
        .map(|id| public_revision(db, id))
        .transpose()?;
    let kind = match next {
        None => "artifact_remove",
        Some((_, "linked")) => "artifact_link",
        Some(_) if previous.is_some() => "artifact_replace",
        Some(_) => "artifact_add",
    };
    let change = json!({"type":kind, "artifact_change":{
        "name":name, "previous_revision":previous, "revision":next.map(|(id,_)| id)}});
    if owner == 0 {
        db.execute(
            "INSERT INTO project_events(event) VALUES(json_set(?,'$.author',json(?),'$.recorded_at',
            strftime('%Y-%m-%dT%H:%M:%fZ','now'),'$.timeline_id',lower(hex(randomblob(16)))))",
            [change.to_string(),serde_json::to_string(author)?],
        )?;
    } else {
        events::event(db, owner, author, &change, None)?;
    }
    Ok(())
}
pub(super) fn bind(db: &Connection, project: &str, b: Binding) -> Result<Value> {
    let revision = receipts::revision(db)?;
    db.execute(
        "INSERT INTO artifact_versions VALUES(?,?,?,?,?,?,?,?)",
        params![
            revision,
            b.owner,
            b.name,
            b.address.to_string(),
            b.source,
            b.location,
            b.size,
            b.sha
        ],
    )?;
    db.execute(
        "INSERT INTO artifact_bindings VALUES(?,?)",
        params![revision, b.address.to_string()],
    )?;
    record_change(db, b.owner, b.name, b.author, Some((revision, b.source)))?;
    db.execute("INSERT INTO artifact_names VALUES(?,?,?) ON CONFLICT(owner,name) DO UPDATE SET revision=excluded.revision",params![b.owner,b.name,revision])?;
    pin(db, project, b.address, b.name, Some(revision))
}
