use super::*;
use crate::limits::LISTED_STATUS_CHANGES;

pub(in crate::ledger) fn history_columns(include: bool) -> String {
    if !include {
        return String::new();
    }
    format!(
        ",n.id IN (SELECT id FROM active_work_entries) AS history_current,
        (SELECT json_group_array(json_object('status',new_status,'recorded_at',recorded_at))
         FROM (SELECT new_status,recorded_at FROM entry_status_history
               WHERE entry_id=n.id ORDER BY id DESC LIMIT {})) AS history_changes",
        LISTED_STATUS_CHANGES + 1
    )
}

pub(in crate::ledger) fn read_history(row: &rusqlite::Row<'_>) -> Result<Value> {
    let mut changes: Vec<Value> = serde_json::from_str(row.get_ref("history_changes")?.as_str()?)?;
    let truncated = changes.len() > LISTED_STATUS_CHANGES;
    changes.truncate(LISTED_STATUS_CHANGES);
    changes.reverse();
    let current: bool = row.get("history_current")?;
    Ok(json!({"changes":changes,"current":current,"truncated":truncated}))
}

pub(super) fn check(status: &str) -> Result<()> {
    ensure!(
        crate::vocabulary::STATUS_VALUES.contains(&status),
        crate::error::Refusal::TASK_STATUS
    );
    Ok(())
}

pub(super) fn init(db: &Connection) -> Result<()> {
    db.execute_batch("
        CREATE TABLE entry_status_history(
            id INTEGER PRIMARY KEY, entry_id INTEGER NOT NULL REFERENCES work_nodes(id),
            previous_status TEXT, new_status TEXT NOT NULL CHECK(new_status IN ('planned','in-progress','blocked','paused','closed')),
            description TEXT, recorded_at TEXT,source_event INTEGER REFERENCES work_events(id));
        CREATE INDEX entry_status_latest ON entry_status_history(entry_id,id DESC);
        CREATE VIEW entry_status AS SELECT id entry_id,current_status status FROM work_nodes;
        CREATE VIEW active_work_entries AS WITH RECURSIVE active(id) AS (
            SELECT n.id FROM work_nodes n JOIN entry_status s ON s.entry_id=n.id WHERE n.parent=0 AND n.archived=0 AND s.status<>'closed'
            UNION ALL SELECT n.id FROM active a JOIN work_nodes n ON n.parent=a.id JOIN entry_status s ON s.entry_id=n.id
            WHERE n.archived=0 AND s.status<>'closed') SELECT id FROM active;
        CREATE VIRTUAL TABLE entry_text USING fts5(title,description, tokenize='unicode61');
        INSERT INTO entry_text(rowid,title,description) SELECT id,json_extract(data,'$.title'),json_extract(data,'$.desc') FROM work_nodes;")?;
    install_questions(db)?;
    db.execute_batch("
        CREATE TRIGGER entry_initial AFTER INSERT ON work_nodes BEGIN
            INSERT INTO entry_status_history(entry_id,new_status,recorded_at) VALUES(NEW.id,NEW.current_status,strftime('%Y-%m-%dT%H:%M:%fZ','now'));
            INSERT INTO entry_text(rowid,title,description) VALUES(NEW.id,json_extract(NEW.data,'$.title'),json_extract(NEW.data,'$.desc'));
        END;
        CREATE TRIGGER entry_status_change AFTER UPDATE OF data ON work_nodes WHEN NEW.current_status IS NOT OLD.current_status
        BEGIN INSERT INTO entry_status_history(entry_id,previous_status,new_status,recorded_at)
            VALUES(NEW.id,OLD.current_status,NEW.current_status,strftime('%Y-%m-%dT%H:%M:%fZ','now')); END;
        CREATE TRIGGER entry_text_change AFTER UPDATE OF data ON work_nodes
        WHEN json_extract(NEW.data,'$.title') IS NOT json_extract(OLD.data,'$.title') OR json_extract(NEW.data,'$.desc') IS NOT json_extract(OLD.data,'$.desc')
        BEGIN UPDATE entry_text SET title=json_extract(NEW.data,'$.title'),description=json_extract(NEW.data,'$.desc') WHERE rowid=NEW.id; END;
        CREATE TRIGGER entry_text_remove AFTER DELETE ON work_nodes BEGIN DELETE FROM entry_text WHERE rowid=OLD.id; END;")?;
    Ok(())
}

pub(super) fn install_questions(db: &Connection) -> Result<()> {
    db.execute_batch("
        CREATE VIEW entries_needing_input AS WITH RECURSIVE pending(id) AS (
            SELECT d.owner FROM task_questions d WHERE d.answer IS NULL AND d.owner IN (SELECT id FROM active_work_entries)
            UNION SELECT n.parent FROM pending p JOIN work_nodes n ON n.id=p.id WHERE n.parent<>0)
            SELECT id FROM pending;
        CREATE TRIGGER entry_require_answer BEFORE UPDATE OF data ON work_nodes
        WHEN NEW.current_status='closed'
          AND (OLD.current_status<>'closed' OR json_extract(OLD.data,'$.disposition')='rejected')
          AND NEW.archived=0 AND json_extract(NEW.data,'$.disposition') IS NOT 'rejected'
        BEGIN SELECT RAISE(ABORT,'conflict: an open decision in the active subtree requires an answer')
        WHERE EXISTS(WITH RECURSIVE branch(id) AS (SELECT NEW.id UNION ALL SELECT n.id FROM branch b
          JOIN work_nodes n ON n.parent=b.id JOIN entry_status s ON s.entry_id=n.id WHERE n.archived=0 AND s.status<>'closed')
          SELECT 1 FROM branch JOIN task_questions d ON d.owner=branch.id WHERE d.answer IS NULL); END;
")?;
    Ok(())
}

pub(super) fn ensure_completable(db: &Connection, id: i64) -> Result<()> {
    let pending:bool = db.query_row("WITH RECURSIVE branch(id) AS (
        SELECT ?1 UNION ALL SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id JOIN entry_status s ON n.id=s.entry_id
        WHERE n.archived=0 AND s.status<>'closed')
        SELECT EXISTS(SELECT 1 FROM branch JOIN task_questions d ON d.owner=branch.id WHERE d.answer IS NULL)",[id],|r|r.get(0))?;
    ensure!(!pending, crate::error::Refusal::OPEN_DECISION);
    Ok(())
}
