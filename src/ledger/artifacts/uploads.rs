use super::Files;
use crate::ledger::Ledger;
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
impl Ledger {
    pub(crate) fn discard_unfinished_upload(&self, project: &str, handle: &str) -> Result<()> {
        let project = &self.resolve_project(project)?;
        let base = self.base(project)?;
        let pending = self.stage_native(project, |db| {
            let removed = db.execute(
                "DELETE FROM artifact_uploads WHERE upload=? AND finished IS NULL",
                [handle],
            )?;
            if removed > 0 {
                db.execute(
                    "DELETE FROM artifact_upload_chunks WHERE upload=?",
                    [handle],
                )?;
                db.execute("DELETE FROM artifact_pending_hash WHERE upload=?", [handle])?;
            }
            Ok(removed > 0)
        })?;
        if pending && base.join("storage").join(".staging").try_exists()? {
            Files::open(&base, false)?.discard(handle)?;
        }
        Ok(())
    }
}
