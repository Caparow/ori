mod binding;
pub(in crate::ledger) mod cleanup;
mod arguments {
    use anyhow::{Context, Result};
    use serde_json::Value;
    pub(super) fn string<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
        v[k].as_str()
            .with_context(|| format!("invalid_argument: missing {k}"))
    }
    pub(super) fn number(v: &Value, k: &str) -> Result<u64> {
        v[k].as_u64()
            .with_context(|| format!("invalid_argument: invalid {k}"))
    }
}
use arguments::{number, string};
use binding::{Binding, bind, guard, record_change};
pub(in crate::ledger) use binding::{bound_pin, pin, pin_value};
pub(super) mod files;
pub(super) mod import;
#[cfg(test)]
pub(super) mod tests;
mod upload;
pub(super) mod uploads;
use super::{Ledger, owners, paging, receipts};
use crate::filesystem::{open_file, walk_directory};
use crate::vocabulary::Author;
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use files::{CHUNK, Files, ManagedKey, label};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs::File,
    io::{Seek, Write},
    os::unix::fs::MetadataExt,
};
use std::{io::Read, path::Path};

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
    from: &Path,
    to: &Path,
    objects: &[(String, u64, String)],
) -> Result<Option<import::ImportFiles>> {
    if objects.is_empty() {
        return Ok(None);
    }
    let files = Files::open(from, false)?;
    let into = import::ImportFiles::open(to)?;
    for (key, size, sha) in objects {
        let object = ManagedKey::parse(key, sha).context("invalid artifact key")?;
        let mut source = object.open(&files)?;
        let prepared = into.prepare(
            &crate::records::random_token(),
            object.filename,
            *size,
            sha,
            &mut source,
            to,
        )?;
        ensure!(
            prepared.matches(key, sha),
            "integrity_error: source managed object changed"
        );
    }
    into.sync()?;
    Ok(Some(into))
}

pub(super) fn verify_object(base: &Path, key: &str, expected_size: u64, sha: &str) -> Result<()> {
    let object = ManagedKey::parse(key, sha).context("invalid stored artifact key")?;
    let files = Files::open(base, false)?;
    let mut file = object
        .open(&files)
        .with_context(|| format!("restore the managed artifact {key}"))?;
    let (size, digest) = files::scan(&mut file, |_, _| Ok(()))?;
    ensure!(
        digest == sha && expected_size == size,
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
            row.get(1)?,
            row.get_ref(2)?.as_str()?,
        )?;
    }
    Ok(())
}
pub(super) fn remember_addresses(db: &Connection, owners: &[i64]) -> Result<()> {
    for &owner in owners {
        let historical:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM artifact_versions WHERE owner=? AND json_type(origin_address)='array')",[owner],|r|r.get(0))?;
        if historical {
            let address = owners::owner_address(db, owner)?.to_string();
            db.execute("INSERT OR IGNORE INTO artifact_bindings SELECT revision,?1 FROM artifact_versions WHERE owner=?2 AND json_type(origin_address)='array'",params![address,owner])?;
        }
    }
    Ok(())
}
const LISTED_VERSIONS: u64 = 20;

/// Author and time of the event that published public revision `number`; null when absent.
pub(super) fn change_author(
    db: &Connection,
    owner: i64,
    name: &str,
    number: i64,
) -> Result<(Value, Value)> {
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

/// Up to `count` revisions of a name after the newest `offset`, each with its author and time.
fn versions(
    db: &Connection,
    owner: i64,
    name: &str,
    count: u64,
    offset: u64,
) -> Result<Vec<Value>> {
    let mut stmt = db.prepare_cached(
        "SELECT coalesce(m.number,v.revision),v.size,v.sha256,v.source FROM artifact_versions v
        LEFT JOIN artifact_move_ids m ON m.revision=v.revision
        WHERE v.owner=? AND v.name=? ORDER BY v.revision DESC LIMIT ? OFFSET ?",
    )?;
    let mut rows = stmt.query(params![owner, name, count, offset])?;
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
    Ok(listed)
}

fn artifact_name(args: &Value) -> Result<&str> {
    let name = args["name"]
        .as_str()
        .or_else(|| {
            args["location"]
                .as_str()
                .and_then(|l| l.trim_end_matches('/').rsplit('/').next())
        })
        .context("invalid_argument: missing artifact name")?;
    files::name(name)
}

struct StoredRange {
    path: Value,
    offset: u64,
    size: u64,
    sha: String,
    bytes: Vec<u8>,
}

fn read_range(db: &Connection, base: &Path, project: &str, args: &Value) -> Result<StoredRange> {
    let mut info = pin(
        db,
        project,
        args.get("task").unwrap_or(&json!([])),
        artifact_name(args)?,
        args["revision"].as_i64(),
    )?;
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
    Ok(StoredRange {
        sha: sha.to_owned(),
        path: info["path"].take(),
        offset,
        size,
        bytes,
    })
}

pub(super) fn call(
    db: &Connection,
    base: &Path,
    project: &str,
    tool: &str,
    args: &Value,
) -> Result<Value> {
    // ArtifactTransfer handles add, chunk and finish before this dispatch.
    if tool == "artifact_upload_begin" {
        return upload::begin(db, args);
    }
    if tool == "artifact_upload_status" {
        return upload::status(db, string(args, "upload")?);
    }
    if tool == "artifact_read" {
        return Ok(chunk(read_range(db, base, project, args)?));
    }
    let root = json!([]);
    let address = args.get("task").unwrap_or(&root);
    if tool == "artifact_list" {
        let owner = owners::resolve_owner(db, address)?;
        let page = paging::page(db, project, tool, args)?;
        let names = if args["retired"] == true {
            "SELECT max(a.revision),a.name,a.owner FROM owners o JOIN artifact_versions a ON a.owner=o.id
             WHERE NOT EXISTS(SELECT 1 FROM artifact_names n WHERE n.owner=a.owner AND n.name=a.name)
             GROUP BY a.owner,a.name"
        } else {
            "SELECT a.revision,a.name,a.owner FROM artifact_names a JOIN owners o ON o.id=a.owner"
        };
        let mut stmt = db.prepare(&format!(
            "WITH RECURSIVE owners(id) AS(SELECT ?1 UNION ALL
             SELECT n.id FROM work_nodes n JOIN owners o ON o.id=n.parent WHERE NOT ?2)
             {names} ORDER BY a.owner,a.name LIMIT ?3 OFFSET ?4"
        ))?;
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
            let key = if id == 0 {
                json!([])
            } else {
                owners::identifier(db, id)?.into()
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
        return paging::paged(db, project, tool, args, page, items, None);
    }
    let name = artifact_name(args)?;
    match tool {
        "artifact_show" => {
            let mut info = pin(db, project, address, name, args["revision"].as_i64())?;
            if let Some(revision) = args["revision"].as_i64() {
                let (author, recorded_at) =
                    change_author(db, owners::resolve_owner(db, address)?, name, revision)?;
                info["author"] = author;
                info["recorded_at"] = recorded_at;
            }
            if args["versions"] == true {
                let page = paging::Page {
                    limit: args["limit"].as_u64().unwrap_or(LISTED_VERSIONS),
                    ..paging::page(db, project, tool, args)?
                };
                let owner = owners::resolve_owner(db, address)?;
                let listed = versions(db, owner, name, page.limit + 1, page.offset)?;
                let mut listing = paging::paged(db, project, tool, args, page, listed, None)?;
                info["versions"] = listing["items"].take();
                info["more"] = listing["next_cursor"].is_object().into();
                info["next_cursor"] = listing["next_cursor"].take();
            }
            Ok(info)
        }
        "artifact_remove" | "artifact_link" => {
            let owner = owners::resolve_owner(db, address)?;
            owners::active(db, owner)?;
            guard(db, owner, name, args["if_revision"].as_i64())?;
            let author = Author::read(&args["author"])?;
            if tool == "artifact_remove" {
                let mut receipt = pin(db, project, address, name, None)?;
                record_change(db, owner, name, &author, None)?;
                db.execute(
                    "DELETE FROM artifact_names WHERE owner=? AND name=?",
                    params![owner, name],
                )?;
                receipt["retired_revision"] = json!(receipts::revision(db)?);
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

fn chunk(range: StoredRange) -> Value {
    let next = range.offset + range.bytes.len() as u64;
    let mut chunk = json!({"path":range.path,"offset":range.offset,"size":range.size,
        "next_offset":next,"eof":next==range.size,"sha256":range.sha,"bytes_base64":null});
    chunk["bytes_base64"] = Value::String(STANDARD.encode(range.bytes));
    chunk
}

impl Ledger {
    pub(crate) fn with_artifact_roots(mut self, roots: Vec<std::path::PathBuf>) -> Result<Self> {
        for root in roots {
            let path = root
                .canonicalize()
                .with_context(|| format!("invalid artifact root: {}", root.display()))?;
            ensure!(path.is_dir(), "invalid artifact root: {}", path.display());
            self.artifact_roots.push(path);
        }
        Ok(self)
    }

    pub(super) fn artifact_source<'a>(&self, project: &str, file: &'a str) -> Result<&'a Path> {
        let path = Path::new(file);
        ensure!(
            path.is_absolute()
                && !file.chars().any(char::is_control)
                && !path
                    .components()
                    .any(|c| matches!(c, std::path::Component::ParentDir)
                        || c.as_os_str().eq_ignore_ascii_case(".ori"))
                && (path.starts_with(project)
                    || self
                        .artifact_roots
                        .iter()
                        .any(|root| path.starts_with(root)))
                && !path.starts_with(&self.cache),
            "invalid_argument: artifact source must be under an allowed root outside ledger data"
        );
        Ok(path)
    }

    pub(super) fn open_artifact_source(&self, path: &Path) -> Result<File> {
        let home = self.cache.metadata()?;
        let mut excluded = HashSet::from([(home.dev(), home.ino())]);
        self.read_registry(|db| {
            // registration_identity records directory dev:ino before the database pair.
            let mut stmt = db.prepare_cached("SELECT identity FROM project_files")?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let mut parts = row.get_ref(0)?.as_str()?.split(':');
                let mut number = || -> Result<u64> {
                    Ok(parts
                        .next()
                        .context("invalid project directory identity")?
                        .parse()?)
                };
                excluded.insert((number()?, number()?));
            }
            Ok(())
        })?;
        let file = walk_directory(path.parent().context("missing file directory")?, |dir| {
            let md = dir.metadata()?;
            ensure!(
                !excluded.contains(&(md.dev(), md.ino())),
                crate::error::OriError::new(
                    crate::error::ErrorCode::InvalidArgument,
                    "artifact source is inside ledger data"
                )
            );
            Ok(())
        })
        .and_then(|dir| open_file(dir, path))
        .map_err(|error| {
            use rustix::io::Errno;
            match error.downcast_ref::<Errno>().copied() {
                Some(Errno::NOENT) => error.context("not_found: regular artifact source unavailable"),
                Some(Errno::LOOP | Errno::NOTDIR) => error.context(
                    "invalid_argument: artifact source contains a symlink or non-directory component",
                ),
                Some(Errno::ACCESS | Errno::PERM) => {
                    error.context("invalid_argument: artifact source permission denied")
                }
                Some(Errno::NXIO | Errno::OPNOTSUPP) => {
                    error.context("invalid_argument: artifact source is not a regular file")
                }
                Some(Errno::NAMETOOLONG) => {
                    error.context("invalid_argument: artifact source path is too long")
                }
                _ => error,
            }
        })?;
        ensure!(
            file.metadata()?.is_file(),
            "invalid_argument: artifact source is not a regular file"
        );
        Ok(file)
    }

    pub(super) fn retire_replaced_uploads(&self, project: &str, name: &str) {
        let base = super::project_data(Path::new(project));
        if let Err(error) = self.stage_native(project, |db| {
            uploads::retire_superseded(db, &base, Some(name))
        }) {
            eprintln!("Failed to release superseded artifact uploads: {error}");
        }
    }

    pub(crate) fn discard_unfinished_upload(&self, project: &str, handle: &str) -> Result<()> {
        let project = &self.resolve_project(project)?;
        let base = self.base(project)?;
        self.stage_native(project, |db| {
            if db.query_row(
                "SELECT EXISTS(SELECT 1 FROM artifact_uploads WHERE upload=? AND finished IS NULL)",
                [handle],
                |r| r.get::<_, bool>(0),
            )? {
                uploads::discard_data(db, &base, handle)?;
                db.execute("DELETE FROM artifact_uploads WHERE upload=?", [handle])?;
            }
            Ok(())
        })
    }
}

fn freeze_and_index(
    ledger: &Ledger,
    project: &str,
    files: &Files,
    id: &str,
    filename: &str,
    size: u64,
    sha: &str,
) -> Result<String> {
    let hash_id = crate::records::random_token();
    let mut hashes = files.stage(&hash_id, true)?;
    files.discard(&hash_id)?;
    let location = files.freeze(id, filename, size, sha, |_, d| {
        hashes.write_all(d)?;
        Ok(())
    })?;
    hashes.rewind()?;
    let parts = size.div_ceil(CHUNK as u64);
    let mut part = 0;
    while part < parts {
        let n = (parts - part).min(128);
        let mut buf = vec![0; (n * 32) as usize];
        hashes.read_exact(&mut buf)?;
        ledger.stage_native(project, |db| {
            let mut insert =
                db.prepare_cached("INSERT OR IGNORE INTO artifact_hashes VALUES(?,?,?)")?;
            for (j, raw) in buf.as_chunks::<32>().0.iter().enumerate() {
                let hash = crate::records::hex(raw);
                insert.execute(params![sha, part + j as u64, hash])?;
            }
            Ok(())
        })?;
        part += n;
    }
    Ok(location)
}

fn receive_chunk(
    ledger: &Ledger,
    base: &Path,
    project: &str,
    id: &str,
    offset: u64,
    data: &[u8],
    expected: Option<&str>,
) -> Result<Value> {
    ensure!(
        data.len() <= CHUNK,
        "invalid_argument: chunk exceeds {CHUNK} bytes"
    );
    let digest = crate::records::digest(data);
    ensure!(
        !data.is_empty() && expected.is_none_or(|sha| sha == digest),
        "integrity_error: empty or invalid chunk"
    );
    write_chunk(ledger, base, project, id, offset, data, &digest)
}

impl Ledger {
    pub(in crate::ledger) fn transfer_base(&self, project: &str) -> Result<std::path::PathBuf> {
        self.known(project)?;
        self.base(project)
    }

    pub(crate) fn upload_chunk(
        &self,
        project: &str,
        handle: &str,
        offset: u64,
        data: &[u8],
    ) -> Result<()> {
        let project = self.resolve_project(project)?;
        let base = self.transfer_base(&project)?;
        receive_chunk(self, &base, &project, handle, offset, data, None)?;
        Ok(())
    }

    pub(crate) fn download_chunk(
        &self,
        project: &str,
        args: &Value,
        size: u64,
        digest: &str,
    ) -> Result<Vec<u8>> {
        let base = super::project_data(Path::new(project));
        self.read_native(project, |db| {
            let range = read_range(db, &base, project, args)?;
            ensure!(
                range.size == size && range.sha == digest,
                "conflict: artifact content changed"
            );
            Ok(range.bytes)
        })
    }
}

fn write_chunk(
    ledger: &Ledger,
    base: &Path,
    project: &str,
    id: &str,
    offset: u64,
    data: &[u8],
    sha: &str,
) -> Result<Value> {
    let end = offset
        .checked_add(data.len() as u64)
        .filter(|n| *n <= i64::MAX as u64)
        .context("invalid_argument: upload range exceeds supported size")?;
    let status = || ledger.read_native(project, |db| upload::status(db, id));
    let ack = |db: &Connection| -> Result<Value> {
        let len = data.len();
        let ok:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM artifact_upload_chunks WHERE upload=? AND offset=? AND size=? AND sha256=?)",params![id,offset,len,sha],|r|r.get(0))?;
        ensure!(ok, "conflict: different acknowledged chunk");
        Ok(json!({"upload":id,"next_offset":end,"max_chunk_bytes":CHUNK}))
    };
    let next = number(&status()?, "next_offset")?;
    if offset < next {
        return ledger.read_native(project, ack);
    }
    let files = Files::open(base, next == 0)?;
    files.root.lock_shared()?;
    if next == 0 {
        status()?;
    }
    let mut file = files.upload_stage(id, next == 0)?;
    file.lock()?;
    let state = status()?;
    let next = number(&state, "next_offset")?;
    if offset < next {
        return ledger.read_native(project, ack);
    }
    ensure!(
        offset == next && state["revision"].is_null(),
        "conflict: expected offset {next}"
    );
    files::append(&mut file, offset, data)?;
    ledger.stage_native(project, |db| {
        upload::status(db, id)?;
        db.execute(
            "INSERT INTO artifact_upload_chunks VALUES(?,?,?,?)",
            params![id, offset, data.len(), sha],
        )?;
        db.execute(
            "UPDATE artifact_uploads SET next_offset=? WHERE upload=?",
            params![end, id],
        )?;
        ack(db)
    })
}

fn stage_upload(ledger: &Ledger, project: &str, args: &Value) -> Result<Value> {
    ledger.stage_native(project, |db| {
        receipts::receipt(db, project, "artifact_upload_begin", args, || {
            upload::begin(db, args)
        })
    })
}

fn one_shot(
    ledger: &Ledger,
    project: &str,
    id: &str,
    request_key: Option<&str>,
    publish: impl FnOnce() -> Result<Value>,
) -> Result<Value> {
    let result = publish();
    if result.is_err() && request_key.is_none() {
        ledger.discard_unfinished_upload(project, id)?;
    }
    result
}

fn add_file(ledger: &Ledger, base: &Path, project: &str, a: &Value, file: &str) -> Result<Value> {
    let path = ledger.artifact_source(project, file)?;
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .context("invalid_argument: missing filename")?;
    let mut begin = a.clone();
    let fields = begin.as_object_mut().unwrap();
    fields.remove("file");
    fields.remove("author");
    fields.entry("filename").or_insert(json!(filename));
    fields.entry("name").or_insert(json!(filename));
    let key = receipts::check_request_key(a["request_key"].as_str())?;
    // A completed receipt can replace the scan only when the caller pins the digest.
    let completed = if let Some(key) = key {
        ledger.read_native(project, |db| {
            Ok(db
                .query_row(
                    "SELECT result FROM native_receipts WHERE key=?",
                    [key],
                    |row| row.get::<_, String>(0),
                )
                .optional()?)
        })?
    } else {
        None
    };
    let mut source = None;
    let mut hashes = Vec::new();
    let (size, sha) = if let (Some(saved), Some(sha)) = (&completed, a["sha256"].as_str()) {
        let result: Value = serde_json::from_str(saved)?;
        ensure!(
            result["sha256"] == sha,
            "conflict: request key reused with different digest"
        );
        (number(&result, "size")?, sha.to_owned())
    } else {
        let mut input = ledger.open_artifact_source(path)?;
        #[cfg(test)]
        tests::change_source(ledger, tests::SourceStep::Opened, &input);
        let size = input.metadata()?.len();
        #[cfg(test)]
        tests::change_source(ledger, tests::SourceStep::Sized, &input);
        let scanned = files::scan_sized(&mut input, size, |_, bytes| {
            hashes.push(Sha256::digest(bytes));
            Ok(())
        })?;
        input.rewind()?;
        source = Some(input);
        scanned
    };
    ensure!(
        a["size"].as_u64().is_none_or(|n| n == size)
            && a["sha256"].as_str().is_none_or(|s| s == sha),
        "conflict: size or digest differs"
    );
    begin["size"] = json!(size);
    begin["sha256"] = json!(sha);
    if let Some(key) = key {
        begin["request_key"] = json!(format!(
            "file-{}-{}",
            crate::records::digest(key.as_bytes()),
            sha
        ));
    }
    let mut finish = json!({"author":a["author"],"size":size,"sha256":sha});
    if let Some(key) = key {
        finish["request_key"] = json!(key);
    }
    if completed.is_some() {
        // Match both signatures, including owner/name and author, without staging a new upload.
        return ledger.read_native(project, |db| {
            let conflict = || bail!("conflict: request key reused with different arguments");
            let start = receipts::receipt(db, project, "artifact_upload_begin", &begin, conflict)?;
            finish["upload"] = start["upload"].clone();
            receipts::receipt(db, project, "artifact_upload_finish", &finish, conflict)
        });
    }
    let start = stage_upload(ledger, project, &begin)?;
    let id = string(&start, "upload")?;
    finish["upload"] = json!(id);
    one_shot(ledger, project, id, key, || {
        let mut input = source.context("missing artifact source")?;
        let streamed = files::scan(&mut input, |part, bytes| {
            // Acknowledgments survive retries. Never stage a chunk that differs from the scan.
            let digest = Sha256::digest(bytes);
            ensure!(
                hashes.get(part as usize) == Some(&digest),
                "conflict: artifact source changed during upload"
            );
            write_chunk(
                ledger,
                base,
                project,
                id,
                part * CHUNK as u64,
                bytes,
                &crate::records::hex(&digest),
            )?;
            Ok(())
        })?;
        ensure!(
            streamed == (size, sha),
            "conflict: artifact source changed during upload"
        );
        transfer(ledger, base, project, "artifact_upload_finish", &finish)
    })
}

pub(in crate::ledger) fn transfer(
    ledger: &Ledger,
    base: &Path,
    project: &str,
    tool: &str,
    a: &Value,
) -> Result<Value> {
    if tool == "artifact_add" {
        if let Some(file) = a["file"].as_str() {
            ensure!(
                a.get("bytes_base64").is_none(),
                "invalid_argument: choose file or bytes_base64"
            );
            return add_file(ledger, base, project, a, file);
        }
        let bytes = upload::decode(a)?;
        let sha = crate::records::digest(&bytes);
        ensure!(
            a["size"]
                .as_u64()
                .is_none_or(|size| size == bytes.len() as u64)
                && a["sha256"].as_str().is_none_or(|digest| digest == sha),
            "conflict: size or digest differs"
        );
        let mut begin = Value::Object(
            a.as_object()
                .unwrap()
                .iter()
                .filter(|(key, _)| *key != "bytes_base64" && *key != "author")
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        );
        if begin.get("name").is_none() {
            begin["name"] = begin["filename"]
                .as_str()
                .context("invalid_argument: inline addition requires name or filename")?
                .into();
        }
        if let Some(key) = a["request_key"].as_str() {
            begin["request_key"] = json!(format!(
                "inline-{}-{}",
                crate::records::digest(key.as_bytes()),
                sha
            ))
        }
        let start = stage_upload(ledger, project, &begin)?;
        let mut finish = json!({"upload":start["upload"],"size":bytes.len(),"sha256":sha});
        finish["author"] = a["author"].clone();
        if let Some(key) = a.get("request_key") {
            finish["request_key"] = key.clone()
        }
        let id = string(&start, "upload")?;
        return one_shot(ledger, project, id, a["request_key"].as_str(), || {
            if !bytes.is_empty() {
                write_chunk(ledger, base, project, id, 0, &bytes, &sha)?;
            }
            transfer(ledger, base, project, "artifact_upload_finish", &finish)
        });
    }
    let id = string(a, "upload")?;
    if tool == "artifact_upload_chunk" {
        let data = upload::decode(a)?;
        let offset = number(a, "offset")?;
        let sha = string(a, "sha256")?;
        return receive_chunk(ledger, base, project, id, offset, &data, Some(sha));
    }
    let size = number(a, "size")?;
    let sha = string(a, "sha256")?;
    struct Upload {
        owner: i64,
        name: String,
        filename: String,
        address: Value,
        expected: Option<i64>,
        finished: Option<i64>,
    }
    let binding = |db: &Connection| -> Result<Upload> {
        let mut query = db.prepare_cached(
            "SELECT owner,name,filename,address,expected_revision,finished,next_offset,declared_size,declared_digest
             FROM artifact_uploads WHERE upload=?"
        )?;
        let mut rows = query.query([id])?;
        let row = rows.next()?.context("not_found: upload")?;
        let finished: Option<i64> = row.get(5)?;
        let expected: Option<i64> = row.get(4)?;
        if finished.is_none() && expected.is_some_and(|n| n > 0) {
            guard(db, row.get(0)?, row.get_ref(1)?.as_str()?, expected)?;
        }
        let next: u64 = row.get(6)?;
        let declared: Option<u64> = row.get(7)?;
        let digest: Option<String> = row.get(8)?;
        ensure!(
            next == size
                && declared.is_none_or(|v| v == size)
                && digest.as_deref().is_none_or(|v| v == sha),
            "conflict: size or digest differs"
        );
        Ok(Upload {
            owner: row.get(0)?,
            name: row.get(1)?,
            filename: row.get(2)?,
            address: serde_json::from_str(row.get_ref(3)?.as_str()?)?,
            expected,
            finished,
        })
    };
    let finish = |location: Option<&str>| {
        ledger.write_native(project, |db| {
            receipts::receipt(db, project, "artifact_upload_finish", a, || {
                let Upload {
                    owner,
                    name,
                    address: addr,
                    expected,
                    finished: rev,
                    ..
                } = binding(db)?;
                if let Some(revision) = rev {
                    let v = pin(db, project, &addr, &name, Some(revision))?;
                    ensure!(v["sha256"] == sha, "conflict: finished digest differs");
                    return Ok(v);
                }
                ensure!(
                    owners::resolve_owner(db, &addr)? == owner,
                    "conflict: owner changed"
                );
                owners::active(db, owner)?;
                guard(db, owner, &name, expected)?;
                let v = bind(
                    db,
                    project,
                    Binding {
                        owner,
                        address: &addr,
                        name: &name,
                        source: "stored",
                        location: location.context("not_found: managed file")?,
                        size: Some(size),
                        sha: Some(sha),
                        author: &Author::read(&a["author"])?,
                    },
                )?;
                db.execute(
                    "UPDATE artifact_uploads SET finished=? WHERE upload=?",
                    params![v["revision"].as_i64(), id],
                )?;
                Ok(v)
            })
        })
    };
    let Upload {
        filename,
        finished: rev,
        expected,
        name,
        ..
    } = ledger.read_native(project, binding)?;
    if rev.is_some() {
        return finish(None);
    }
    let files = Files::open(base, size == 0)?;
    // Protect the staged link and the hash index until the binding commits.
    files.root.lock_shared()?;
    if size == 0 && ledger.read_native(project, binding)?.finished.is_some() {
        return finish(None);
    }
    let file = match files.upload_stage(id, size == 0) {
        Ok(f) => f,
        Err(e) => {
            if ledger.read_native(project, binding)?.finished.is_some() {
                return finish(None);
            }
            return Err(e);
        }
    };
    file.lock()?;
    if ledger.read_native(project, binding)?.finished.is_some() {
        return finish(None);
    }
    let location = freeze_and_index(ledger, project, &files, id, &filename, size, sha)?;
    #[cfg(test)]
    tests::change_source(ledger, tests::SourceStep::Indexed, &file);
    let v = finish(Some(&location))?;
    if expected.is_some() {
        ledger.retire_replaced_uploads(project, &name);
    }
    files.discard(id)?;
    Ok(v)
}
