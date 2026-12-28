use super::snapshot_schema as schema;
mod source;
use super::{Ledger, artifacts, database, work::snapshot};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};
use schema::Record;
use serde_json::{Value, json};
use std::path::Path;

#[derive(PartialEq)]
struct Target {
    identity: String,
    key: String,
    token: String,
    generation: i64,
    stamp: String,
}

impl Target {
    fn capture(db: &Connection, base: &Path) -> Result<Self> {
        let (key, token, generation) = db.query_row(
            "SELECT key,token,generation FROM task_project,project_state",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        Ok(Self {
            identity: Ledger::registration_identity(base)?,
            key,
            token,
            generation,
            stamp: database::commit_stamp(db)?,
        })
    }

    fn check(&self, db: &Connection, base: &Path, digest: &str) -> Result<Option<Value>> {
        let current = Self::capture(db, base)?;
        ensure!(
            current.identity == self.identity
                && current.token == self.token
                && current.key == self.key,
            "conflict: project identity changed during import"
        );
        if let Some(raw) = db
            .query_row(
                "SELECT result FROM project_import WHERE digest=?",
                [digest],
                |r| r.get::<_, String>(0),
            )
            .optional()?
        {
            let mut result: Value = serde_json::from_str(&raw)?;
            result["project"] =
                Value::String(db.query_row("SELECT project FROM project_state", [], |r| r.get(0))?);
            return Ok(Some(result));
        }
        let unused: bool = db.query_row(
            "SELECT high_water=0 AND counter=0
            AND NOT EXISTS(SELECT 1 FROM work_nodes)
            AND NOT EXISTS(SELECT 1 FROM artifact_versions)
            AND NOT EXISTS(SELECT 1 FROM artifact_uploads)
            AND NOT EXISTS(SELECT 1 FROM native_receipts)
            AND NOT EXISTS(SELECT 1 FROM subtree_move)
            FROM task_project,native_clock",
            [],
            |r| r.get(0),
        )?;
        ensure!(
            current == *self && unused && current.generation == 1,
            "conflict: import requires an unchanged empty project"
        );
        Ok(None)
    }
}

impl Ledger {
    pub(crate) fn import_project(
        &self,
        project: &str,
        path: &Path,
        workers: usize,
    ) -> Result<Value> {
        let project = Self::canonical_project(project)?;
        self.known(&project)?;
        let base = self.base(&project)?;
        let monitor = database::open(&base, database::Role::Project, false, false)?;
        let data_version =
            || monitor.pragma_query_value(None, "data_version", |r| r.get::<_, i64>(0));
        let initial = data_version()?;
        let target = self.read_native(&project, |db| Target::capture(db, &base))?;
        let mut stage = Connection::open("")?;
        database::project_functions(&stage)?;
        stage.execute_batch("PRAGMA foreign_keys=ON")?;
        stage.execute_batch(database::PROJECT)?;
        let tx = stage.transaction()?;
        super::init_project(&tx, &project, Some(&target.key))?;
        let input_error = |err: anyhow::Error| {
            if let Some(error) = err.downcast_ref::<crate::error::OriError>()
                && matches!(
                    error.code,
                    crate::error::ErrorCode::IntegrityError | crate::error::ErrorCode::Conflict
                )
            {
                return error.clone();
            }
            crate::error::OriError::invalid_input(
                format!("Invalid snapshot {}: {err:#}", path.display()),
                "Check the snapshot against ori project import --help.",
            )
        };
        let source = source::Source::open(path, &base, &self.cache).map_err(input_error)?;
        let digest = source.manifest(&tx).map_err(input_error)?;
        if let Some(result) = self.read_native(&project, |db| target.check(db, &base, &digest))? {
            source.verify_files(&tx).map_err(input_error)?;
            source.verify()?;
            return Ok(result);
        }
        source
            .prepare(&tx, &base, &target.token, workers, || {
                apply_records(&tx)?;
                source.verify()
            })
            .map_err(input_error)?;
        tx.commit()?;
        let (entries, artifacts): (i64, i64) = stage.query_row(
            "SELECT (SELECT count(*) FROM work_nodes),(SELECT count(*) FROM artifact_versions)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let result =
            json!({"project":project,"entries":entries,"artifacts":artifacts,"sha256":digest});
        source.verify()?;
        self.write_native(&project, |db| {
            if let Some(previous) = target.check(db, &base, &digest)? {
                return Ok(previous);
            }
            ensure!(
                data_version()? == initial,
                "conflict: project changed during import"
            );
            publish(&stage, db)?;
            db.execute(
                "INSERT INTO project_import VALUES(?,?)",
                params![digest, result.to_string()],
            )?;
            Ok(result)
        })
    }
}

fn apply_records(db: &Connection) -> Result<()> {
    let mut stmt =
        db.prepare("SELECT line,raw FROM snapshot_rows WHERE phase<>1 ORDER BY phase,line")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let line: i64 = row.get(0)?;
        let record: Record = serde_json::from_str(row.get_ref(1)?.as_str()?)?;
        snapshot::apply(db, record).with_context(|| format!("line {line}"))?;
    }
    snapshot::validate(db)
}

// Only fixed, application-owned tables cross the boundary. Target triggers generate IDs and index changes.
fn copy(
    stage: &Connection,
    db: &Connection,
    table: &str,
    columns: &str,
    order: &str,
) -> Result<()> {
    let mut read = stage.prepare(&format!("SELECT {columns} FROM {table} ORDER BY {order}"))?;
    let count = read.column_count();
    let bind = vec!["?"; count].join(",");
    let mut write = db.prepare(&format!("INSERT INTO {table}({columns}) VALUES({bind})"))?;
    let mut rows = read.query([])?;
    while let Some(row) = rows.next()? {
        write.execute(params_from_iter((0..count).map(|i| {
            rusqlite::types::ToSqlOutput::Borrowed(row.get_ref_unwrap(i))
        })))?;
    }
    Ok(())
}

fn publish(stage: &Connection, db: &Connection) -> Result<()> {
    copy(
        stage,
        db,
        "work_nodes",
        "id,parent,kind,label,ordinal,origin,revision,archived,data",
        "rowid",
    )?;
    db.execute_batch("DELETE FROM entry_status_history; DELETE FROM work_flow_periods;")?;
    copy(stage, db, "task_tags", "owner,tag", "owner,tag")?;
    for (table, columns) in [
        ("task_affected", "owner,target"),
        ("task_questions", "owner,options,answer"),
        ("work_events", "id,owner,address,event,source"),
        (
            "entry_status_history",
            "id,entry_id,previous_status,new_status,description,recorded_at,source_event",
        ),
        ("work_flows", "id,owner,current,state,rev,data"),
        ("work_flow_periods", "owner,revision"),
        ("work_wait_keys", "key,flow"),
        ("work_budgets", "owner,initial,used,cap,deadline,rev"),
        (
            "work_passes",
            "budget,owner,flow,key,round,assignment,outcome,active",
        ),
        ("task_log_messages", "event,text"),
        (
            "artifact_versions",
            "revision,owner,name,origin_address,source,location,size,sha256",
        ),
        ("artifact_names", "owner,name,revision"),
        ("artifact_bindings", "revision,address"),
        ("artifact_hashes", "digest,part,sha256"),
        ("event_artifacts", "event,version"),
        ("finding_artifacts", "owner,version"),
    ] {
        copy(stage, db, table, columns, "rowid")?;
    }
    copy(stage, db, "project_events", "id,event", "rowid")?;
    let clock: i64 = stage.query_row("SELECT counter FROM native_clock", [], |r| r.get(0))?;
    db.execute("UPDATE native_clock SET counter=?", [clock])?;
    Ok(())
}
