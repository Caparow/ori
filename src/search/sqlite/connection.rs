use anyhow::Result;
use rusqlite::{Connection, OpenFlags};
use std::path::Path;

pub(super) const DATABASE: &str = "corpus.db";

pub(super) fn reader(folder: &Path) -> Result<Connection> {
    open(folder, OpenFlags::SQLITE_OPEN_READ_ONLY)
}

pub(super) fn writer(folder: &Path) -> Result<Connection> {
    let db = open(folder, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    db.execute_batch("PRAGMA foreign_keys=ON")?;
    Ok(db)
}

pub(super) fn spool(name: &str) -> bool {
    name.strip_suffix(".txt")
        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn open(folder: &Path, flags: OpenFlags) -> Result<Connection> {
    let db = Connection::open_with_flags(
        folder.join(DATABASE),
        flags | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    const STATEMENTS: usize = 16;
    db.set_prepared_statement_cache_capacity(STATEMENTS);
    db.execute_batch("PRAGMA cache_size=-1024; PRAGMA temp.cache_size=-256; PRAGMA mmap_size=0;")?;
    Ok(db)
}
