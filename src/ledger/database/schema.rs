use anyhow::Result;
use rusqlite::{Connection, OptionalExtension};

const PARTICIPANT: &str = "CREATE TABLE subtree_move(slot INTEGER PRIMARY KEY CHECK(slot=1),job TEXT NOT NULL,phase TEXT NOT NULL,result TEXT)";
pub(in crate::ledger) const JOURNAL: &str = "CREATE TABLE subtree_moves(id TEXT PRIMARY KEY,source TEXT NOT NULL,destination TEXT NOT NULL,arguments TEXT NOT NULL,request_key TEXT,committed INTEGER NOT NULL DEFAULT 0,source_generation INTEGER,dest_generation INTEGER,done INTEGER NOT NULL DEFAULT 0,UNIQUE(source,request_key))";

pub(in crate::ledger) fn init_moves(db: &Connection) -> Result<()> {
    db.execute_batch(PARTICIPANT)?;
    db.execute_batch(
        "CREATE TABLE subtree_move_receipts(job TEXT PRIMARY KEY,result TEXT NOT NULL)",
    )?;
    Ok(())
}
#[derive(Debug)]
pub(in crate::ledger) struct PendingMove(pub(in crate::ledger) String);

impl std::fmt::Display for PendingMove {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "move_in_progress: {}", self.0)
    }
}

impl std::error::Error for PendingMove {}

pub(in crate::ledger) fn available(db: &Connection) -> Result<()> {
    let id: Option<String> = db
        .query_row("SELECT job FROM subtree_move WHERE slot=1", [], |r| {
            r.get(0)
        })
        .optional()?;
    if let Some(id) = id {
        return Err(PendingMove(id).into());
    }
    Ok(())
}

const SCHEMA: &str = "CREATE TABLE task_tags(
    owner INTEGER NOT NULL REFERENCES work_nodes(id) ON DELETE CASCADE,
    tag TEXT NOT NULL CHECK(length(tag) BETWEEN 1 AND 48),
    PRIMARY KEY(owner, tag)) WITHOUT ROWID;
    CREATE INDEX task_tags_tag ON task_tags(tag, owner);";

pub(in crate::ledger) fn init_tags(db: &Connection) -> Result<()> {
    db.execute_batch(SCHEMA)?;
    Ok(())
}

pub(in crate::ledger) struct Family {
    pub name: &'static str,
    pub table: &'static str,
    pub(in crate::ledger) key: &'static str,
}

pub(in crate::ledger) fn install_tag_triggers(db: &Connection) -> Result<()> {
    install_triggers(
        db,
        "tag",
        &Family {
            name: "entry",
            table: "task_tags",
            key: "CAST(@owner AS TEXT)",
        },
    )
}

pub(in crate::ledger) fn install_triggers(
    db: &Connection,
    trigger: &str,
    family: &Family,
) -> Result<()> {
    for (op, refs) in [
        ("INSERT", &["NEW"][..]),
        ("UPDATE", &["OLD", "NEW"][..]),
        ("DELETE", &["OLD"][..]),
    ] {
        let mut body = String::new();
        for reference in refs {
            let key = family.key.replace('@', &format!("{reference}."));
            let changed = if op == "UPDATE" && *reference == "OLD" {
                format!(" WHERE {key} IS NOT {}", family.key.replace('@', "NEW."))
            } else {
                String::new()
            };
            body.push_str(&format!("INSERT INTO corpus_changes(family,source_key) SELECT '{}',{key}{changed}
                 ON CONFLICT(family,source_key) DO UPDATE SET seq=(SELECT coalesce(max(seq),0)+1 FROM corpus_changes);",family.name));
        }
        db.execute_batch(&format!(
            "CREATE TRIGGER corpus_{}_{} AFTER {} ON {} BEGIN {} END;",
            trigger, op, op, family.table, body
        ))?;
    }
    Ok(())
}
