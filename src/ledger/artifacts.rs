pub(super) mod files;
pub(super) mod import;
#[cfg(test)]
mod tests;
mod transfer;
mod upload;
pub(super) mod uploads;
use super::{native, work};
use crate::vocabulary::Author;
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use files::{CHUNK, Files, ManagedKey, absolute, hex, label};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::{io::Read, path::Path};
pub(super) use transfer::transfer;

pub(super) fn init(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE artifact_versions(revision INTEGER PRIMARY KEY,owner INTEGER NOT NULL,name TEXT NOT NULL,origin_address TEXT NOT NULL,source TEXT NOT NULL,location TEXT NOT NULL,size INTEGER,sha256 TEXT);
      CREATE INDEX artifact_versions_owner ON artifact_versions(owner,name);
      CREATE TABLE artifact_move_ids(revision INTEGER PRIMARY KEY,number INTEGER NOT NULL);
      CREATE INDEX artifact_move_number ON artifact_move_ids(number);
      CREATE TABLE artifact_names(owner INTEGER,name TEXT,revision INTEGER NOT NULL REFERENCES artifact_versions,PRIMARY KEY(owner,name));
      CREATE TABLE artifact_bindings(revision INTEGER,address TEXT,PRIMARY KEY(revision,address));
      CREATE TABLE artifact_uploads(upload TEXT PRIMARY KEY,owner INTEGER,name TEXT,filename TEXT,address TEXT,expected_revision INTEGER,next_offset INTEGER NOT NULL DEFAULT 0,finished INTEGER,declared_size INTEGER,declared_digest TEXT);
      CREATE TABLE artifact_upload_chunks(upload TEXT,offset INTEGER,size INTEGER,sha256 TEXT,PRIMARY KEY(upload,offset));
      CREATE TABLE artifact_pending_hash(upload TEXT,part INTEGER,sha256 TEXT,PRIMARY KEY(upload,part));
      CREATE TABLE artifact_hashes(digest TEXT,part INTEGER,sha256 TEXT,PRIMARY KEY(digest,part));")?;
    Ok(())
}
pub(super) fn open_object(base: &Path, key: &str, sha: &str) -> Result<std::fs::File> {
    let object = ManagedKey::parse(key, sha).context("invalid stored artifact key")?;
    object.open(&Files::open(base, false)?)
}

pub(super) fn copy_objects(
    db: &Connection,
    from: &Path,
    to: &Path,
    objects: &[(String, u64, String)],
) -> Result<()> {
    if objects.is_empty() {
        return Ok(());
    }
    let files = Files::open(from, false)?;
    let into = import::ImportFiles::open(to)?;
    for (key, size, sha) in objects {
        let object = ManagedKey::parse(key, sha).context("invalid artifact key")?;
        let mut source = object.open(&files)?;
        let prepared = into.prepare(&handle(db)?, object.filename, *size, sha, &mut source, to)?;
        ensure!(
            prepared.matches(key, sha),
            "integrity_error: source managed object changed"
        );
    }
    into.sync()
}

pub(super) fn verify_object(
    base: &Path,
    key: &str,
    expected_size: Option<u64>,
    sha: &str,
) -> Result<()> {
    let object = ManagedKey::parse(key, sha).context("invalid stored artifact key")?;
    let files = Files::open(base, false)?;
    let mut file = object
        .open(&files)
        .with_context(|| format!("restore the managed artifact {key}"))?;
    let (size, digest) = files::scan(&mut file, |_, _| Ok(()))?;
    ensure!(
        digest == sha && expected_size.is_none_or(|n| n == size),
        "integrity_error: restore the managed artifact {key}"
    );
    Ok(())
}
pub(super) fn verify_objects(db: &Connection, base: &Path) -> Result<()> {
    let mut objects = db.prepare(
        "SELECT DISTINCT location,size,sha256 FROM artifact_versions WHERE source='stored'",
    )?;
    let mut rows = objects.query([])?;
    while let Some(row) = rows.next()? {
        verify_object(
            base,
            row.get_ref(0)?.as_str()?,
            Some(row.get(1)?),
            row.get_ref(2)?.as_str()?,
        )?;
    }
    Ok(())
}
fn handle(db: &Connection) -> Result<String> {
    Ok(db.query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))?)
}
fn string<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str()
        .with_context(|| format!("invalid_argument: missing {k}"))
}
fn number(v: &Value, k: &str) -> Result<u64> {
    v[k].as_u64()
        .with_context(|| format!("invalid_argument: invalid {k}"))
}
fn active(db: &Connection, owner: i64, name: &str) -> Result<Option<i64>> {
    Ok(db
        .query_row(
            "SELECT revision FROM artifact_names WHERE owner=? AND name=?",
            params![owner, name],
            |r| r.get(0),
        )
        .optional()?)
}
fn public_revision(db: &Connection, revision: i64) -> Result<i64> {
    Ok(db
        .query_row(
            "SELECT number FROM artifact_move_ids WHERE revision=?",
            [revision],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(revision))
}
fn guard(db: &Connection, owner: i64, name: &str, expected: Option<i64>) -> Result<()> {
    ensure!(
        active(db, owner, name)?
            .map(|r| public_revision(db, r))
            .transpose()?
            == expected,
        "conflict: artifact destination revision changed"
    );
    Ok(())
}
pub(super) fn remember_addresses(db: &Connection, owners: &[i64]) -> Result<()> {
    for &owner in owners {
        let historical:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM artifact_versions WHERE owner=? AND json_type(origin_address)='array')",[owner],|r|r.get(0))?;
        if historical {
            let address = work::owner_address(db, owner)?.to_string();
            db.execute("INSERT OR IGNORE INTO artifact_bindings SELECT revision,?1 FROM artifact_versions WHERE owner=?2 AND json_type(origin_address)='array'",params![address,owner])?;
        }
    }
    Ok(())
}
pub(super) fn pin(
    db: &Connection,
    project: &str,
    address: &Value,
    name: &str,
    revision: Option<i64>,
) -> Result<Value> {
    Ok(bound_pin(db, project, address, name, revision)?.1)
}
pub(super) fn bound_pin(
    db: &Connection,
    project: &str,
    address: &Value,
    name: &str,
    revision: Option<i64>,
) -> Result<(i64, Value)> {
    let rev = if let (Some(public_id), Some(r)) = (address.as_str(), revision) {
        let owner = work::tasks::resolve(db, public_id)?;
        db.query_row("SELECT v.revision FROM artifact_versions v LEFT JOIN artifact_move_ids m ON m.revision=v.revision WHERE v.owner=? AND v.name=? AND coalesce(m.number,v.revision)=?",params![owner,name,r],|row|row.get(0)).optional()?.context("not_found: artifact revision for task")?
    } else if let Some(r) = revision {
        let sql = "SELECT b.revision FROM artifact_bindings b JOIN artifact_versions v ON v.revision=b.revision
            LEFT JOIN artifact_move_ids m ON m.revision=b.revision WHERE b.address=? AND v.name=? AND coalesce(m.number,b.revision)=?";
        db.query_row(sql, params![address.to_string(), name, r], |row| row.get(0))
            .optional()?
            .context("not_found: artifact binding")?
    } else {
        active(db, work::resolve_owner(db, address)?, name)?.context("not_found: artifact name")?
    };
    Ok((rev, pin_value(db, project, address, name, rev)?))
}
pub(super) fn pin_value(
    db: &Connection,
    project: &str,
    address: &Value,
    name: &str,
    rev: i64,
) -> Result<Value> {
    let (source, location, size, sha): (String, String, Option<u64>, Option<String>) = db
        .query_row(
            "SELECT source,location,size,sha256 FROM artifact_versions WHERE revision=? AND name=?",
            params![rev, name],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?
        .context("not_found: artifact revision")?;
    let stored = source == "stored";
    let path = absolute(Path::new(project), &location, stored);
    let owner_key = if address.is_string() {
        "task_id"
    } else {
        "address"
    };
    let mut v = json!({"project":project,"name":name,"revision":public_revision(db,rev)?,"source":source,"location":location,"size":size,"sha256":sha,"path":path});
    if !address.as_array().is_some_and(Vec::is_empty) {
        v[owner_key] = address.clone();
    }
    if stored {
        v["storage_key"] = json!(location)
    } else if url::Url::parse(&location).is_ok() {
        v["url"] = json!(location)
    }
    Ok(v)
}
const LISTED_VERSIONS: usize = 20;

/// Author and time of the event that published public revision `number`; null when absent.
fn change_author(db: &Connection, owner: i64, name: &str, number: i64) -> Result<(Value, Value)> {
    let sql = if owner == 0 {
        "SELECT json_extract(event,'$.author'),json_extract(event,'$.recorded_at') FROM project_events
        WHERE ?1=0 AND json_extract(event,'$.artifact_change.name')=?2
        AND json_extract(event,'$.artifact_change.revision')=?3 ORDER BY id DESC LIMIT 1"
    } else {
        "SELECT json_extract(event,'$.author'),json_extract(event,'$.recorded_at') FROM work_events
        WHERE owner=?1 AND json_extract(event,'$.artifact_change.name')=?2
        AND json_extract(event,'$.artifact_change.revision')=?3 ORDER BY id DESC LIMIT 1"
    };
    let found = db
        .prepare_cached(sql)?
        .query_row(params![owner, name, number], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, Option<String>>(1)?,
            ))
        })
        .optional()?;
    let Some((author, recorded_at)) = found else {
        return Ok((Value::Null, Value::Null));
    };
    let author = author
        .map(|raw| serde_json::from_str(&raw))
        .transpose()?
        .unwrap_or(Value::Null);
    Ok((author, recorded_at.into()))
}

/// Newest revisions of a name, each with its author and time, and whether older ones exist.
fn versions(db: &Connection, owner: i64, name: &str) -> Result<(Vec<Value>, bool)> {
    let mut stmt = db.prepare_cached(
        "SELECT coalesce(m.number,v.revision),v.size,v.sha256,v.source FROM artifact_versions v
        LEFT JOIN artifact_move_ids m ON m.revision=v.revision
        WHERE v.owner=? AND v.name=? ORDER BY v.revision DESC LIMIT ?",
    )?;
    let mut rows = stmt.query(params![owner, name, LISTED_VERSIONS + 1])?;
    let mut listed = Vec::new();
    while let Some(row) = rows.next()? {
        let number: i64 = row.get(0)?;
        let (author, recorded_at) = change_author(db, owner, name, number)?;
        listed.push(
            json!({"revision":number,"size":row.get::<_,Option<u64>>(1)?,
            "sha256":row.get::<_,Option<String>>(2)?,"source":row.get::<_,String>(3)?,
            "author":author,"recorded_at":recorded_at}),
        );
    }
    let more = listed.len() > LISTED_VERSIONS;
    listed.truncate(LISTED_VERSIONS);
    Ok((listed, more))
}

struct Binding<'a> {
    owner: i64,
    address: &'a Value,
    name: &'a str,
    source: &'a str,
    location: &'a str,
    size: Option<u64>,
    sha: Option<&'a str>,
    author: &'a Author,
}

fn record_change(
    db: &Connection,
    owner: i64,
    name: &str,
    author: &Author,
    next: Option<(i64, &str)>,
) -> Result<()> {
    let previous = active(db, owner, name)?
        .map(|id| public_revision(db, id))
        .transpose()?;
    let kind = match next {
        None => "artifact_remove",
        Some((_, "linked")) => "artifact_link",
        Some(_) if previous.is_some() => "artifact_replace",
        Some(_) => "artifact_add",
    };
    let change = json!({"type":kind, "artifact_change":{
        "name":name, "previous_revision":previous, "revision":next.map(|(id,_)| id)}});
    if owner == 0 {
        db.execute(
            "INSERT INTO project_events(event) VALUES(json_set(?,'$.author',json(?),'$.recorded_at',
            strftime('%Y-%m-%dT%H:%M:%fZ','now'),'$.timeline_id',lower(hex(randomblob(16)))))",
            [change.to_string(),serde_json::to_string(author)?],
        )?;
    } else {
        work::event(db, owner, author, &change, None)?;
    }
    Ok(())
}
fn bind(db: &Connection, project: &str, b: Binding) -> Result<Value> {
    let revision = native::revision(db)?;
    db.execute(
        "INSERT INTO artifact_versions VALUES(?,?,?,?,?,?,?,?)",
        params![
            revision,
            b.owner,
            b.name,
            b.address.to_string(),
            b.source,
            b.location,
            b.size,
            b.sha
        ],
    )?;
    db.execute(
        "INSERT INTO artifact_bindings VALUES(?,?)",
        params![revision, b.address.to_string()],
    )?;
    record_change(db, b.owner, b.name, b.author, Some((revision, b.source)))?;
    db.execute("INSERT INTO artifact_names VALUES(?,?,?) ON CONFLICT(owner,name) DO UPDATE SET revision=excluded.revision",params![b.owner,b.name,revision])?;
    pin(db, project, b.address, b.name, Some(revision))
}
pub(super) fn call(
    db: &Connection,
    base: &Path,
    project: &str,
    tool: &str,
    args: &Value,
) -> Result<Value> {
    if matches!(
        tool,
        "artifact_upload_begin"
            | "artifact_upload_chunk"
            | "artifact_upload_finish"
            | "artifact_add"
            | "artifact_upload_status"
    ) {
        return upload::call(db, base, project, tool, args);
    }
    let root = json!([]);
    let address = args.get("task").unwrap_or(&root);
    if tool == "artifact_list" {
        let owner = work::resolve_owner(db, address)?;
        let page = native::page(db, project, tool, args)?;
        let mut stmt=db.prepare("WITH RECURSIVE owners(id) AS(SELECT ?1 UNION ALL SELECT n.id FROM work_nodes n JOIN owners o ON o.id=n.parent WHERE NOT ?2) SELECT a.revision,a.name,a.owner FROM artifact_names a JOIN owners o ON o.id=a.owner ORDER BY a.owner,a.name LIMIT ?3 OFFSET ?4")?;
        let mut items = Vec::new();
        let mut rows = stmt.query(params![
            owner,
            args["direct"].as_bool().unwrap_or(false),
            page.limit + 1,
            page.offset
        ])?;
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(2)?;
            let name: String = row.get(1)?;
            let key = if args.get("task").is_some() && id != 0 {
                work::tasks::identifier(db, id)?.into()
            } else {
                let key = work::owner_address(db, id)?;
                work::resolve_owner(db, &key)?;
                key
            };
            let mut item = pin_value(db, project, &key, &name, row.get(0)?)?;
            let number = item["revision"]
                .as_i64()
                .context("artifact revision missing")?;
            let (author, recorded_at) = change_author(db, id, &name, number)?;
            item["version_count"] = db
                .prepare_cached("SELECT count(*) FROM artifact_versions WHERE owner=? AND name=?")?
                .query_row(params![id, name], |r| r.get::<_, i64>(0))?
                .into();
            item["author"] = author;
            item["recorded_at"] = recorded_at;
            items.push(item)
        }
        return native::paged(db, project, tool, args, page, items, None);
    }
    let name = args["name"]
        .as_str()
        .or_else(|| {
            args["location"]
                .as_str()
                .and_then(|l| l.trim_end_matches('/').rsplit('/').next())
        })
        .context("invalid_argument: missing artifact name")?;
    let name = files::name(name)?;
    match tool {
        "artifact_show" => {
            let mut info = pin(db, project, address, name, args["revision"].as_i64())?;
            if args["versions"] == true {
                let (listed, more) = versions(db, work::resolve_owner(db, address)?, name)?;
                info["versions"] = listed.into();
                info["more"] = more.into();
            }
            Ok(info)
        }
        "artifact_read" => {
            let info = pin(db, project, address, name, args["revision"].as_i64())?;
            ensure!(
                info["source"] == "stored",
                "external_reference: {}",
                info["path"]
            );
            let offset = args["offset"].as_u64().unwrap_or(0);
            let size = number(&info, "size")?;
            let sha = string(&info, "sha256")?;
            let bytes = Files::open(base, false)?.read_range(
                db,
                string(&info, "storage_key")?,
                size,
                sha,
                offset,
                args["length"].as_u64().unwrap_or(CHUNK as u64).try_into()?,
            )?;
            Ok(native::chunk(
                info["path"].clone(),
                offset,
                size,
                sha,
                &bytes,
            ))
        }
        "artifact_remove" | "artifact_link" => {
            let owner = work::resolve_owner(db, address)?;
            work::active(db, owner)?;
            guard(db, owner, name, args["if_revision"].as_i64())?;
            let author = Author::read(&args["author"])?;
            if tool == "artifact_remove" {
                let mut receipt = pin(db, project, address, name, None)?;
                record_change(db, owner, name, &author, None)?;
                db.execute(
                    "DELETE FROM artifact_names WHERE owner=? AND name=?",
                    params![owner, name],
                )?;
                receipt["retired_revision"] = json!(native::revision(db)?);
                Ok(receipt)
            } else {
                let location = string(args, "location")?;
                ensure!(
                    !location.is_empty() && !location.contains('\0'),
                    "invalid_argument: empty or invalid location"
                );
                bind(
                    db,
                    project,
                    Binding {
                        owner,
                        address,
                        name,
                        source: "linked",
                        author: &author,
                        location,
                        size: None,
                        sha: None,
                    },
                )
            }
        }
        _ => bail!("unknown artifact operation"),
    }
}
