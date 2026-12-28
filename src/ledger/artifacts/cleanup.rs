use super::{Binding, bind, files, owners, record_change, string, uploads};
use crate::vocabulary::Author;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

mod reclaim;
pub(in crate::ledger) use reclaim::drain;

struct Target<'a> {
    owner: i64,
    name: &'a str,
    item: &'a Value,
    revision: i64,
}

fn select<'a>(db: &Connection, args: &'a Value, current: bool) -> Result<Vec<Target<'a>>> {
    let items = args["items"]
        .as_array()
        .filter(|items| !items.is_empty())
        .context("invalid_argument: supply at least one file")?;
    db.execute_batch(
        "CREATE TEMP TABLE selected_artifacts(owner INTEGER,name TEXT,PRIMARY KEY(owner,name))",
    )?;
    let mut insert = db.prepare("INSERT OR IGNORE INTO selected_artifacts VALUES(?,?)")?;
    let mut latest = db.prepare(
        "SELECT v.revision,coalesce(m.number,v.revision),n.revision IS v.revision
         FROM artifact_versions v LEFT JOIN artifact_move_ids m USING(revision)
         LEFT JOIN artifact_names n ON n.owner=v.owner AND n.name=v.name
         WHERE v.owner=? AND v.name=? ORDER BY v.revision DESC LIMIT 1",
    )?;
    let mut targets = Vec::with_capacity(items.len());
    for item in items {
        let owner = match item.get("task") {
            Some(_) => owners::resolve(db, string(item, "task")?)?,
            None => 0,
        };
        let name = files::name(string(item, "name")?)?;
        ensure!(
            insert.execute(params![owner, name])? == 1,
            "invalid_argument: duplicate file {name}"
        );
        let expected = item["if_revision"]
            .as_i64()
            .context("invalid_argument: missing if_revision")?;
        let (revision, number, active): (i64, i64, bool) = latest
            .query_row(params![owner, name], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .optional()?
            .with_context(|| format!("not_found: file {name}"))?;
        ensure!(
            number == expected,
            "conflict: file {name} changed, refresh the file list"
        );
        ensure!(
            !current || active,
            "conflict: file {name} is retired, choose a current file"
        );
        targets.push(Target {
            owner,
            name,
            item,
            revision,
        });
    }
    Ok(targets)
}

fn guard_uploads(db: &Connection) -> Result<()> {
    let pending: bool = db.query_row(
        &format!(
            "SELECT EXISTS(SELECT 1 FROM artifact_uploads WHERE (owner,name) IN selected_artifacts
         AND finished IS NULL AND upload NOT IN ({}))",
            uploads::SUPERSEDED
        ),
        [],
        |r| r.get(0),
    )?;
    ensure!(
        !pending,
        "conflict: finish or cancel pending file uploads first"
    );
    Ok(())
}

pub(in crate::ledger) fn rename(db: &Connection, project: &str, args: &Value) -> Result<i64> {
    let author = Author::read(&args["author"])?;
    let targets = select(db, args, true)?;
    let mut renames = Vec::with_capacity(targets.len());
    for target in targets {
        owners::active(db, target.owner)?;
        let destination = files::name(string(target.item, "new_name")?)?;
        let unused: bool = db
            .prepare_cached(
                "SELECT NOT EXISTS(SELECT 1 FROM artifact_versions WHERE owner=? AND name=?)",
            )?
            .query_row(params![target.owner, destination], |r| r.get(0))?;
        ensure!(
            unused
                && db.execute(
                    "INSERT OR IGNORE INTO selected_artifacts VALUES(?,?)",
                    params![target.owner, destination]
                )? == 1,
            "conflict: choose an unused file name instead of {destination}"
        );
        renames.push((target, destination));
    }
    guard_uploads(db)?;
    let count = renames.len().try_into()?;
    let mut content =
        db.prepare("SELECT source,location,size,sha256 FROM artifact_versions WHERE revision=?")?;
    let root = json!([]);
    for (target, destination) in renames {
        let owner = target.owner;
        let mut rows = content.query([target.revision])?;
        let row = rows.next()?.context("missing selected artifact")?;
        bind(
            db,
            project,
            Binding {
                owner,
                address: target.item.get("task").unwrap_or(&root),
                name: destination,
                source: row.get_ref(0)?.as_str()?,
                location: row.get_ref(1)?.as_str()?,
                size: row.get(2)?,
                sha: row.get_ref(3)?.as_str_or_null()?,
                author: &author,
            },
        )?;
        record_change(db, owner, target.name, &author, None)?;
        db.execute(
            "DELETE FROM artifact_names WHERE owner=? AND name=?",
            params![owner, target.name],
        )?;
    }
    drop(content);
    db.execute("DROP TABLE temp.selected_artifacts", [])?;
    Ok(count)
}

pub(in crate::ledger) fn files(db: &Connection, args: &Value, apply: bool) -> Result<(i64, i64)> {
    let keep_current = args["keep_current"] == true;
    select(db, args, keep_current)?;
    guard_uploads(db)?;
    db.execute_batch(
        "CREATE TEMP TABLE deleting_versions(revision INTEGER PRIMARY KEY);
         CREATE TEMP TABLE deleting_uploads(upload TEXT PRIMARY KEY);",
    )?;
    db.execute(
        "INSERT INTO deleting_versions SELECT v.revision FROM artifact_versions v
         WHERE (v.owner,v.name) IN selected_artifacts AND (NOT ? OR (
           NOT EXISTS(SELECT 1 FROM artifact_names n WHERE n.owner=v.owner AND n.name=v.name AND n.revision=v.revision)
           AND NOT EXISTS(SELECT 1 FROM event_artifacts p WHERE p.version=v.revision)
           AND NOT EXISTS(SELECT 1 FROM finding_artifacts p WHERE p.version=v.revision)))",
        [keep_current]
    )?;
    db.execute(
        "INSERT INTO deleting_uploads SELECT upload FROM artifact_uploads
         WHERE (owner,name) IN selected_artifacts AND (NOT ? OR (owner,name,finished) IN (
             SELECT v.owner,v.name,coalesce(m.number,v.revision)
             FROM deleting_versions d JOIN artifact_versions v USING(revision) LEFT JOIN artifact_move_ids m USING(revision)))",
        [keep_current]
    )?;
    let counts = check_and_queue(db, apply, false)?;
    if apply {
        ensure!(
            counts.1 > 0,
            "conflict: no unpinned older versions to delete, refresh the file list"
        );
        db.execute_batch(
            "INSERT OR REPLACE INTO corpus_changes(family,source_key)
                SELECT DISTINCT 'artifact',json_array(owner,name) FROM artifact_versions WHERE revision IN deleting_versions;
             DELETE FROM artifact_names WHERE revision IN deleting_versions;
             DELETE FROM artifact_bindings WHERE revision IN deleting_versions;
             DELETE FROM artifact_move_ids WHERE revision IN deleting_versions;
             DELETE FROM artifact_pending_hash WHERE upload IN deleting_uploads;
             DELETE FROM artifact_upload_chunks WHERE upload IN deleting_uploads;
             DELETE FROM artifact_uploads WHERE upload IN deleting_uploads;
             DELETE FROM artifact_versions WHERE revision IN deleting_versions;"
        )?;
    }
    db.execute_batch("DROP TABLE temp.selected_artifacts; DROP TABLE temp.deleting_versions; DROP TABLE temp.deleting_uploads;")?;
    Ok(counts)
}

pub(in crate::ledger) fn branch(db: &Connection, apply: bool) -> Result<(i64, i64)> {
    ensure!(
        !uploads::pending_in_subtree(db)?,
        "conflict: finish or cancel pending file uploads first"
    );
    db.execute_batch(
        "CREATE TEMP TABLE deleting_versions(revision INTEGER PRIMARY KEY);
         INSERT INTO deleting_versions SELECT revision FROM artifact_versions WHERE owner IN moving_nodes;
         CREATE TEMP TABLE deleting_uploads(upload TEXT PRIMARY KEY);
         INSERT INTO deleting_uploads SELECT upload FROM artifact_uploads WHERE owner IN moving_nodes;"
    )?;
    let counts = check_and_queue(db, apply, true)?;
    db.execute_batch("DROP TABLE temp.deleting_versions; DROP TABLE temp.deleting_uploads;")?;
    Ok(counts)
}

fn check_and_queue(db: &Connection, apply: bool, branch: bool) -> Result<(i64, i64)> {
    let survives = if branch {
        "WHERE owner NOT IN moving_nodes"
    } else {
        ""
    };
    let holder: Option<String> = db.query_row(&format!(
        "SELECT public_id FROM task_ids WHERE owner IN (
             SELECT e.owner FROM deleting_versions d JOIN event_artifacts p ON p.version=d.revision
               JOIN work_events e ON e.id=p.event {survives}
             UNION ALL SELECT owner FROM deleting_versions d JOIN finding_artifacts p ON p.version=d.revision {survives}
         ) LIMIT 1"), [], |r|r.get(0)).optional()?;
    if let Some(id) = holder {
        anyhow::bail!("conflict: {id} retains pinned evidence, exclude its files from deletion");
    }
    let counts = db.query_row(
        "SELECT count(*),coalesce(sum(versions),0) FROM (
           SELECT count(*) AS versions FROM artifact_versions WHERE revision IN deleting_versions GROUP BY owner,name
         )",[],|r|Ok((r.get(0)?,r.get(1)?)))?;
    if apply {
        db.execute_batch(
            "INSERT OR IGNORE INTO artifact_reclamation
                SELECT location,sha256 FROM artifact_versions WHERE revision IN deleting_versions AND source='stored';
             INSERT OR IGNORE INTO artifact_reclamation SELECT upload,NULL FROM deleting_uploads;"
        )?;
    }
    Ok(counts)
}
