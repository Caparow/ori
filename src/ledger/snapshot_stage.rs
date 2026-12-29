use super::{database, snapshot_schema::Record, work::snapshot};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};

pub(super) fn open() -> Result<Connection> {
    let stage = Connection::open("")?;
    database::project_functions(&stage)?;
    stage.execute_batch("PRAGMA foreign_keys=ON")?;
    stage.execute_batch(database::PROJECT)?;
    stage.execute_batch("CREATE TABLE snapshot_rows(line INTEGER PRIMARY KEY,phase INTEGER,raw TEXT,local TEXT UNIQUE,owner INTEGER,pin TEXT,path TEXT);
        CREATE INDEX snapshot_order ON snapshot_rows(phase,line)")?;
    Ok(stage)
}

pub(super) fn insert(db: &Connection, line: i64, raw: &str, record: &Record) -> Result<()> {
    let (phase, local, path) = match record {
        Record::Entry(e) => (2, Some(&e.id), None),
        Record::Artifact(a) => (1, Some(&a.id), Some(&a.path)),
        Record::Flow { .. } | Record::Budget { .. } => (3, None, None),
        _ => (4, None, None),
    };
    ensure!(local.is_none_or(|s| !s.trim().is_empty()), "empty local id");
    db.prepare_cached("INSERT INTO snapshot_rows(line,phase,raw,local,path) VALUES(?,?,?,?,?)")?
        .execute(params![line, phase, raw, local, path])
        .context("duplicate snapshot id")?;
    if let Record::Entry(e) = record {
        snapshot::entry(db, e)?;
    }
    Ok(())
}

pub(super) fn apply_records(db: &Connection, check: impl Fn() -> Result<()>) -> Result<()> {
    let mut stmt =
        db.prepare("SELECT line,raw FROM snapshot_rows WHERE phase<>1 ORDER BY phase,line")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        check()?;
        let line: i64 = row.get(0)?;
        let record: Record = serde_json::from_str(row.get_ref(1)?.as_str()?)?;
        snapshot::apply(db, record).with_context(|| format!("line {line}"))?;
    }
    snapshot::validate(db)
}
