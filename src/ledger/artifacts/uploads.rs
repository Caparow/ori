use super::Files;
use anyhow::Result;
use rusqlite::{Connection, Transaction, params};
use std::path::Path;

pub(in crate::ledger) fn sweep_completed(db: &Connection, base: &Path) -> Result<()> {
    let mut completed = db.prepare(
        "SELECT EXISTS(SELECT 1 FROM artifact_uploads WHERE upload=?1 AND finished IS NOT NULL)",
    )?;
    for id in Files::staged(base)? {
        if completed.query_row([&id], |r| r.get::<_, bool>(0))? {
            Files::discard_if_present(base, &id)?;
        }
    }
    Ok(())
}

pub(super) const SUPERSEDED: &str = "SELECT u.upload FROM artifact_uploads u
    LEFT JOIN artifact_names a ON a.owner=u.owner AND a.name=u.name
    LEFT JOIN artifact_move_ids m ON m.revision=a.revision
    WHERE u.finished IS NULL AND u.expected_revision>0
    AND u.expected_revision IS NOT coalesce(m.number,a.revision)";

pub(in crate::ledger) fn pending_in_subtree(db: &Connection) -> Result<bool> {
    Ok(db.query_row(
        &format!(
            "SELECT EXISTS(SELECT 1 FROM artifact_uploads WHERE owner IN moving_nodes
        AND finished IS NULL AND upload NOT IN ({SUPERSEDED}))"
        ),
        [],
        |r| r.get(0),
    )?)
}

// Only an upload that expected a positive revision can become permanently stale.
// Keep its binding until transfer so a late finish still reports the revision conflict.
pub(in crate::ledger) fn retire_superseded(
    db: &Connection,
    base: &Path,
    name: Option<&str>,
) -> Result<()> {
    let filter = match name {
        Some(_) => "u.name=?",
        None => "u.owner IN moving_nodes",
    };
    let mut query = db.prepare_cached(&format!("{SUPERSEDED} AND {filter}"))?;
    let mut rows = query.query(rusqlite::params_from_iter(name))?;
    while let Some(row) = rows.next()? {
        let id = row.get_ref(0)?.as_str()?;
        discard_data(db, base, id)?;
        db.execute(
            "UPDATE artifact_uploads SET next_offset=0 WHERE upload=? AND next_offset<>0",
            [id],
        )?;
    }
    Ok(())
}

pub(super) fn discard_data(db: &Connection, base: &Path, id: &str) -> Result<()> {
    Files::discard_if_present(base, id)?;
    db.execute("DELETE FROM artifact_upload_chunks WHERE upload=?", [id])?;
    db.execute("DELETE FROM artifact_pending_hash WHERE upload=?", [id])?;
    Ok(())
}

pub(in crate::ledger) fn reconcile(db: &mut Connection, base: &Path) -> Result<()> {
    let pending = {
        let mut rows = db.prepare("SELECT upload,next_offset FROM artifact_uploads WHERE finished IS NULL AND next_offset>0")?;
        rows.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u64>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    let mut lost = Vec::new();
    for (id, offset) in pending {
        if Files::stage_size(base, &id)?.is_none_or(|n| n < offset) {
            lost.push((id, offset));
        }
    }
    if lost.is_empty() {
        return Ok(());
    }
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    tx.execute(
        "CREATE TEMP TABLE lost_uploads(upload TEXT PRIMARY KEY)",
        [],
    )?;
    let mut discard = Vec::new();
    for (id, offset) in lost {
        if Files::stage_size(base, &id)?.is_some_and(|size| size >= offset) {
            continue;
        }
        if tx.execute("INSERT INTO lost_uploads SELECT upload FROM artifact_uploads WHERE upload=?1 AND finished IS NULL AND next_offset=?2", params![id,offset])? != 0 {
            discard.push(id);
        }
    }
    forget_uploads(&tx)?;
    tx.commit()?;
    for id in discard {
        Files::discard_if_present(base, &id)?;
    }
    Ok(())
}

pub(in crate::ledger) fn invalidate_relocated(db: &Transaction<'_>) -> Result<()> {
    db.execute_batch(
        "CREATE TEMP TABLE lost_uploads(upload TEXT PRIMARY KEY);
        INSERT INTO lost_uploads SELECT upload FROM artifact_uploads WHERE finished IS NULL;",
    )?;
    forget_uploads(db)
}
fn forget_uploads(db: &Transaction<'_>) -> Result<()> {
    db.execute_batch("DELETE FROM artifact_pending_hash WHERE upload IN lost_uploads;
        DELETE FROM artifact_upload_chunks WHERE upload IN lost_uploads;
        DELETE FROM artifact_uploads WHERE upload IN lost_uploads;
        DELETE FROM native_receipts WHERE json_type(result,'$.upload')='text'
          AND NOT EXISTS(SELECT 1 FROM artifact_uploads WHERE upload=json_extract(native_receipts.result,'$.upload'));
        DROP TABLE lost_uploads;")?;
    Ok(())
}
