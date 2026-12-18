use anyhow::Result;
pub(super) fn advance_generation(db: &rusqlite::Connection) -> Result<()> {
    db.execute("UPDATE project_state SET generation=generation+1", [])?;
    Ok(())
}

pub(super) fn install_commits(db: &rusqlite::Connection) -> Result<()> {
    // A restored database can advance to the same generation on a different history.
    db.execute_batch(
        "CREATE TABLE search_commits(generation INTEGER PRIMARY KEY, stamp BLOB NOT NULL);
         CREATE TRIGGER search_commit AFTER UPDATE OF generation ON project_state
         WHEN OLD.generation != NEW.generation BEGIN
           DELETE FROM search_commits WHERE generation >= NEW.generation;
           INSERT INTO search_commits VALUES(NEW.generation,randomblob(16));
           DELETE FROM search_commits WHERE generation <= NEW.generation - 1024;
         END;
         INSERT OR IGNORE INTO search_commits SELECT generation,randomblob(16) FROM project_state",
    )?;
    Ok(())
}
