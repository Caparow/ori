use super::super::files::{Files, ManagedKey};
use crate::ledger::database;
use anyhow::{Context, Result, ensure};
use rusqlite::Connection;
use std::{
    collections::{BTreeMap, HashSet},
    fs::TryLockError,
    os::unix::fs::MetadataExt,
    path::Path,
};

pub(in crate::ledger) fn drain(db: &Connection, base: &Path) -> Result<bool> {
    if !database::pending_reclamation(db)? {
        return Ok(false);
    }
    let files = Files::open(base, true)?;
    // A publisher may be waiting for this writer to bind its newly linked object.
    match files.root.try_lock() {
        Ok(()) => (),
        Err(TryLockError::WouldBlock) => return Ok(true),
        Err(error) => return Err(error.into()),
    }
    reclaim(db, &files)?;
    database::pending_reclamation(db)
}

fn live_objects(db: &Connection, files: &Files, digest: &str) -> Result<HashSet<(u64, u64)>> {
    let mut live = HashSet::new();
    let mut stmt = db.prepare_cached(
        "SELECT DISTINCT location FROM artifact_versions WHERE source='stored' AND sha256=?",
    )?;
    let mut rows = stmt.query([digest])?;
    while let Some(row) = rows.next()? {
        let key = ManagedKey::parse(row.get_ref(0)?.as_str()?, digest)
            .context("invalid stored artifact key")?;
        let metadata = key.open(files)?.metadata()?;
        live.insert((metadata.dev(), metadata.ino()));
    }
    Ok(live)
}

fn reclaim(db: &Connection, files: &Files) -> Result<()> {
    let mut grouped = BTreeMap::<Option<String>, Vec<String>>::new();
    let mut query = db.prepare("SELECT digest,location FROM artifact_reclamation")?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        grouped.entry(row.get(0)?).or_default().push(row.get(1)?);
    }
    let mut done = db.prepare("DELETE FROM artifact_reclamation WHERE location=?")?;
    for (digest, keys) in grouped {
        let mut live = HashSet::new();
        if let Some(digest) = &digest {
            match live_objects(db, files, digest) {
                Ok(identities) => live = identities,
                Err(error) => {
                    eprintln!("Cannot verify live references for {digest}: {error:#}");
                    continue;
                }
            }
            if live.is_empty() {
                db.execute("DELETE FROM artifact_hashes WHERE digest=?", [digest])?;
            }
        }
        for key in keys {
            let removed = if let Some(digest) = &digest {
                ManagedKey::parse(&key, digest)
                    .context("invalid stored artifact key")
                    .and_then(|object| object.remove(files, &live))
            } else {
                remove_stage(db, files, &key)
            };
            if let Err(error) = removed {
                if error.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::NOENT) {
                    files.root.sync_all()?;
                } else {
                    eprintln!("Cannot release {key}: {error:#}");
                    continue;
                }
            }
            done.execute([key])?;
        }
    }
    Ok(())
}

fn remove_stage(db: &Connection, files: &Files, id: &str) -> Result<()> {
    ensure!(
        !id.bytes().any(|c| c.is_ascii_uppercase()),
        "invalid stored upload handle"
    );
    let retained: bool = db
        .prepare_cached("SELECT EXISTS(SELECT 1 FROM artifact_uploads WHERE upload=?)")?
        .query_row([id], |r| r.get(0))?;
    if !retained {
        files.discard(id)?;
    }
    Ok(())
}
