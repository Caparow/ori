use super::reader::Indexed;
use anyhow::Result;
use rusqlite::{Connection, params};

pub(super) fn publish(
    db: &Connection,
    id: i64,
    vectors: bool,
    state: &str,
    text: &str,
) -> Result<()> {
    db.prepare_cached("DELETE FROM passages WHERE source_id=?")?
        .execute([id])?;
    db.prepare_cached("DELETE FROM substring_chunks WHERE source_id=?")?
        .execute([id])?;
    db.prepare_cached("DELETE FROM substring_jobs WHERE source_id=?")?
        .execute([id])?;
    if vectors {
        publish_vectors(db, id)?;
    }
    if state == "indexing_text" {
        db.prepare_cached("INSERT INTO substring_jobs(source_id) VALUES(?)")?
            .execute([id])?;
    } else if state == "ready" && !text.is_empty() {
        passage(db, id, 0, text)?;
        db.prepare_cached("INSERT INTO substring_chunks(source_id,start_byte) VALUES(?,0)")?
            .execute([id])?;
        db.prepare_cached("INSERT INTO substrings(rowid,text) VALUES(last_insert_rowid(),?)")?
            .execute([text])?;
    }
    Ok(())
}

pub(super) fn invalidate(db: &mut Connection, row: &Indexed) -> Result<bool> {
    if row.identity.file.is_empty() {
        return Ok(false);
    }
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if !row.current(&tx)? {
        return Ok(false);
    }
    tx.execute("UPDATE sources SET state='pending',spool='',fingerprint='',snapshot_stamp='',byte_len=0,indexed_bytes=0,next_check=0 WHERE id=?",[row.id])?;
    publish(
        &tx,
        row.id,
        tx.table_exists(None, "semantic_jobs")?,
        "pending",
        "",
    )?;
    tx.commit()?;
    Ok(true)
}

pub(super) fn passage(db: &Connection, id: i64, start: usize, text: &str) -> Result<()> {
    db.prepare_cached("INSERT INTO passages(source_id,start_byte) VALUES(?,?)")?
        .execute(params![id, start])?;
    db.prepare_cached("INSERT INTO words(rowid,text) VALUES(last_insert_rowid(),?)")?
        .execute([text])?;
    Ok(())
}

pub(super) fn publish_vectors(db: &Connection, id: i64) -> Result<()> {
    db.prepare_cached("DELETE FROM embeddings WHERE source_id=?")?
        .execute([id])?;
    db.prepare_cached("DELETE FROM semantic_jobs WHERE source_id=?")?
        .execute([id])?;
    db.prepare_cached(
        "INSERT INTO semantic_jobs(source_id) SELECT id FROM semantic_sources WHERE id=?",
    )?
    .execute([id])?;
    Ok(())
}
