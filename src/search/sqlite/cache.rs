use super::{SearchOptions, Vectors, semantic};
use crate::search::factory::Backend;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OpenFlags, params};
use rustix::fs::{CWD, RenameFlags, renameat_with};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};

#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;

const FORMAT: u32 = 3;
const MIN_RETIRED_FORMAT: u32 = 2;
const APPLICATION: u32 = 0x4f525331;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const MARKER: &str = "search.meta";
const INACTIVE: &str = ".ori-search-";
const DATABASE: &str = "corpus.db";

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Metadata {
    meta_version: u32,
    ori_version: String,
    engine: Backend,
    vectors: Vectors,
    format: u32,
    generation: String,
}

fn token(name: &str) -> bool {
    name.len() == 32 && name.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(super) fn spool(name: &str) -> bool {
    name.strip_suffix(".txt")
        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn regular(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(stat) => {
            ensure!(
                stat.is_file() && stat.nlink() == 1,
                "unsafe search file: {}",
                path.display()
            );
            Ok(true)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

impl Metadata {
    fn current(options: SearchOptions, generation: String) -> Self {
        Self {
            meta_version: 1,
            ori_version: VERSION.to_owned(),
            engine: options.engine,
            vectors: options.vectors,
            format: FORMAT,
            generation,
        }
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            self.meta_version == 1
                && (MIN_RETIRED_FORMAT..=FORMAT).contains(&self.format)
                && token(&self.generation),
            "unsupported search metadata"
        );
        Ok(())
    }

    fn read(path: &Path) -> Result<Option<Self>> {
        if !regular(path)? {
            return Ok(None);
        }
        let file = File::options()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)?;
        const MAX_BYTES: u64 = 4096;
        ensure!(file.metadata()?.len() <= MAX_BYTES, "oversized search.meta");
        let meta: Self =
            serde_json::from_reader(file.take(MAX_BYTES)).context("invalid search.meta")?;
        meta.validate()?;
        Ok(Some(meta))
    }

    fn publish(&self, home: &Path, previous: &Option<Self>) -> Result<()> {
        let mut temp = tempfile::Builder::new()
            .prefix(".search-meta-")
            .tempfile_in(home)?;
        serde_json::to_writer(&mut temp, self)?;
        temp.write_all(b"\n")?;
        temp.as_file().sync_all()?;
        let path = home.join(MARKER);
        ensure!(
            &Self::read(&path)? == previous,
            "search.meta changed during startup"
        );
        if previous.is_none() {
            temp.persist_noclobber(path)?;
        } else {
            temp.persist(path)?;
        }
        File::open(home)?.sync_all()?;
        Ok(())
    }
}

fn temporary(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix).is_some_and(|suffix| {
        suffix.len() == 6 && suffix.bytes().all(|b| b.is_ascii_alphanumeric())
    })
}

fn validate_files(dir: &Path) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .context("invalid search filename")?;
        if name == "text" {
            crate::directory(&path, false)?;
            for file in fs::read_dir(&path)? {
                let file = file?;
                let name = file.file_name();
                let name = name.to_str().context("invalid spool filename")?;
                ensure!(
                    (spool(name) || temporary(name, ".extract-")) && regular(&file.path())?,
                    "unexpected search spool: {}",
                    file.path().display()
                );
            }
        } else {
            ensure!(
                (matches!(
                    name,
                    DATABASE
                        | "corpus.db-shm"
                        | "corpus.db-wal"
                        | "corpus.db-journal"
                        | "semantic.usearch"
                ) || temporary(name, ".graph-"))
                    && regular(&path)?,
                "unexpected search file: {}",
                path.display()
            );
        }
    }
    Ok(())
}

fn inspect(dir: &Path, active: bool) -> Result<Option<Metadata>> {
    validate_files(dir)?;
    let path = dir.join(DATABASE);
    if !regular(&path)? {
        return Ok(None);
    }
    let mut uri =
        url::Url::from_file_path(&path).map_err(|_| anyhow::anyhow!("invalid cache path"))?;
    let wal = dir.join("corpus.db-wal");
    uri.set_query(Some(if regular(&wal)? && wal.metadata()?.len() > 0 {
        "mode=ro&readonly_shm=1"
    } else {
        "immutable=1"
    }));
    let db = Connection::open_with_flags(
        uri.as_str(),
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    let (app, format): (u32, u32) = db.query_row(
        "SELECT application_id,user_version FROM pragma_application_id,pragma_user_version",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    if !active && app == 0 && format == 0 {
        // An unpublished stage may lack its final identity transaction.
        return Ok(None);
    }
    ensure!(
        app == APPLICATION && (MIN_RETIRED_FORMAT..=FORMAT).contains(&format),
        "unsupported search database role or format"
    );
    let (generation, encoded): (String, String) = db.query_row(
        "SELECT generation,metadata FROM cache_identity WHERE singleton=1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let meta: Metadata = serde_json::from_str(&encoded)?;
    meta.validate()?;
    ensure!(
        meta.format == format,
        "search database format does not match its identity"
    );
    let expected = Connection::open_in_memory()?;
    create_schema(&expected, meta.vectors)?;
    if format == 2 {
        // Only retire verified v2 databases. Its schema is v3 without the tag index.
        ensure!(
            meta.generation == generation,
            "search database generation does not match its identity"
        );
        expected.execute_batch("DROP TABLE search_owner_tags")?;
    }
    ensure!(
        schema(&db)? == schema(&expected)?,
        "unsupported search schema"
    );
    if meta.generation != generation {
        return Ok(None);
    }
    Ok(Some(meta))
}

fn schema(db: &Connection) -> Result<Vec<String>> {
    Ok(db.prepare("SELECT sql FROM main.sqlite_schema WHERE name NOT GLOB 'sqlite_*' AND sql IS NOT NULL ORDER BY type,name")?
        .query_map([],|r|r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

fn create_schema(db: &Connection, vectors: Vectors) -> Result<()> {
    db.execute_batch(include_str!("schema.sql"))?;
    if vectors == Vectors::Usearch {
        semantic::install(db)?;
    }
    db.execute_batch(include_str!("substrings.sql"))?;
    Ok(())
}

fn initialize(dir: &Path, metadata: &Metadata) -> Result<()> {
    fs::create_dir(dir)?;
    fs::create_dir(dir.join("text"))?;
    let path = dir.join(DATABASE);
    let mut db = Connection::open(&path)?;
    create_schema(&db, metadata.vectors)?;
    let tx = db.transaction()?;
    tx.pragma_update(None, "application_id", APPLICATION)?;
    tx.pragma_update(None, "user_version", FORMAT)?;
    tx.execute(
        "INSERT INTO cache_identity VALUES(1,?,?)",
        params![metadata.generation, serde_json::to_string(metadata)?],
    )?;
    tx.commit()?;
    db.close().map_err(|(_, e)| e)?;
    File::open(path)?.sync_all()?;
    File::open(dir)?.sync_all()?;
    Ok(())
}

fn cleanup(home: &Path) -> Result<()> {
    for entry in fs::read_dir(home)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(id) = name
            .to_str()
            .and_then(|s| s.strip_prefix(INACTIVE))
            .filter(|s| token(s))
        else {
            continue;
        };
        let path = entry.path();
        crate::directory(&path, false)?;
        if inspect(&path, false)?.is_some_and(|meta| meta.generation == id) {
            fs::remove_dir_all(path)?;
        }
    }
    Ok(())
}

fn move_directory(from: &Path, to: &Path) -> Result<()> {
    renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE)?;
    File::open(to.parent().unwrap())?.sync_all()?;
    Ok(())
}

pub(super) fn prepare(dir: &Path, options: SearchOptions) -> Result<(Connection, String)> {
    let home = dir.parent().context("missing daemon home")?;
    let previous = Metadata::read(&home.join(MARKER))?;
    crate::directory(dir, true)?;
    let existing = if dir.try_exists()? {
        inspect(dir, true)?
    } else {
        None
    };
    let reuse = existing.as_ref().filter(|meta| {
        meta.format == FORMAT
            && previous.as_ref() == Some(*meta)
            && meta.engine == options.engine
            && meta.vectors == options.vectors
    });
    let generation = if let Some(meta) = reuse {
        crate::directory(&dir.join("text"), false)?;
        meta.generation.clone()
    } else {
        let generation = crate::records::random_token();
        let metadata = Metadata::current(options, generation.clone());
        let stage = home.join(format!("{INACTIVE}{generation}"));
        initialize(&stage, &metadata)?;
        if dir.try_exists()? {
            // Unknown generations must never match the identity check in cleanup.
            let id = match existing {
                Some(meta) => meta.generation,
                None => crate::records::random_token(),
            };
            move_directory(dir, &home.join(format!("{INACTIVE}{id}")))?;
        }
        move_directory(&stage, dir)?;
        metadata.publish(home, &previous)?;
        generation
    };
    cleanup(home)?;
    let db = Connection::open_with_flags(
        dir.join(DATABASE),
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    db.execute_batch("PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON;")?;
    configure(&db)?;
    Ok((db, generation))
}

pub(super) fn configure(db: &Connection) -> Result<()> {
    const STATEMENTS: usize = 16;
    db.set_prepared_statement_cache_capacity(STATEMENTS);
    db.execute_batch("PRAGMA cache_size=-1024; PRAGMA temp.cache_size=-256; PRAGMA mmap_size=0;")?;
    Ok(())
}
