use super::files::{CHUNK, Files, directory, label, scan, scan_declared};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use rustix::fs::{self, AtFlags, Mode, OFlags};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, Write},
    path::Path,
};

// Import never acknowledges a staging file. Only the verified object and its
// containing directories must reach disk before SQLite may refer to the object.
pub(in crate::ledger) struct ImportFiles {
    files: Files,
    stage: File,
}
pub(in crate::ledger) struct Imported {
    location: String,
    digest: String,
    size: u64,
    hashes: tempfile::SpooledTempFile,
}

impl ImportFiles {
    pub(in crate::ledger) fn open(base: &Path) -> Result<Self> {
        let files = Files::open(base, true)?;
        files.root.lock_shared()?;
        let stage = directory(&files.root, ".staging", true)?;
        Ok(Self { files, stage })
    }

    pub(in crate::ledger) fn snapshot(base: &Path, scratch: &File) -> Result<Self> {
        Ok(Self {
            files: Files::open(base, true)?,
            stage: scratch.try_clone()?,
        })
    }
    pub(in crate::ledger) fn prepare(
        &self,
        id: &str,
        filename: &str,
        expected: u64,
        expected_digest: &str,
        source: &mut dyn Read,
        private_dir: &Path,
    ) -> Result<Imported> {
        let item = self
            .stage(id, filename, expected, expected_digest, source, private_dir)
            .context("integrity_error: source managed object changed")?;
        let result = self.install(id, filename, expected, expected_digest);
        self.discard(id)?;
        result?;
        Ok(item)
    }

    pub(in crate::ledger) fn stage(
        &self,
        id: &str,
        filename: &str,
        expected: u64,
        expected_digest: &str,
        source: &mut dyn Read,
        private_dir: &Path,
    ) -> Result<Imported> {
        label(filename)?;
        let mut stage: File = fs::openat(
            &self.stage,
            id,
            OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::RUSR | Mode::WUSR,
        )?
        .into();
        let result = (|| {
            let mut hashes = tempfile::spooled_tempfile_in(4096, private_dir);
            let (size, digest) = scan_declared(source, expected, |_, chunk| {
                stage.write_all(chunk)?;
                if expected > CHUNK as u64 {
                    hashes.write_all(&Sha256::digest(chunk))?;
                }
                Ok(())
            })?;
            ensure!(
                size == expected && digest == expected_digest,
                "source size or digest mismatch: {filename}"
            );
            stage.sync_all()?;
            Ok(Imported {
                location: format!("storage/{digest}/{filename}"),
                digest,
                size,
                hashes,
            })
        })();
        if result.is_err() {
            self.discard(id)?;
        }
        result
    }

    pub(in crate::ledger) fn discard(&self, id: &str) -> Result<()> {
        fs::unlinkat(&self.stage, id, AtFlags::empty())?;
        Ok(())
    }

    pub(in crate::ledger) fn install(
        &self,
        id: &str,
        filename: &str,
        size: u64,
        digest: &str,
    ) -> Result<()> {
        match fs::mkdirat(&self.files.root, digest, Mode::RWXU) {
            Ok(()) | Err(rustix::io::Errno::EXIST) => (),
            Err(e) => return Err(e.into()),
        }
        let dir = directory(&self.files.root, digest, false)?;
        let existing = match fs::statat(&dir, filename, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(_) => true,
            Err(rustix::io::Errno::NOENT) => {
                match fs::linkat(&self.stage, id, &dir, filename, AtFlags::empty()) {
                    Ok(()) => false,
                    Err(rustix::io::Errno::EXIST) => true,
                    Err(e) => return Err(e.into()),
                }
            }
            Err(e) => return Err(e.into()),
        };
        if existing {
            let (n, sha) = scan(&mut self.files.content(digest, filename)?, |_, _| Ok(()))?;
            ensure!(
                n == size && sha == digest,
                crate::error::OriError::new(
                    crate::error::ErrorCode::IntegrityError,
                    "Existing managed file differs from its digest."
                )
            );
        }
        dir.sync_all()?;
        Ok(())
    }

    pub(in crate::ledger) fn sync(&self) -> Result<()> {
        self.files.root.sync_all()?;
        self.stage.sync_all()?;
        Ok(())
    }
}

impl Imported {
    pub(in crate::ledger) fn matches(&self, key: &str, sha: &str) -> bool {
        self.location == key && self.digest == sha
    }

    pub(in crate::ledger) fn record(
        mut self,
        db: &Connection,
        owner: i64,
        name: &str,
        author: &crate::vocabulary::Author,
    ) -> Result<serde_json::Value> {
        self.hashes.rewind()?;
        let mut insert = db.prepare_cached(
            "INSERT OR IGNORE INTO artifact_hashes(digest,part,sha256) VALUES(?1,?2,?3)",
        )?;
        let mut hash = [0; 32];
        for part in 0..self.size.div_ceil(CHUNK as u64) {
            let sha = if self.size <= CHUNK as u64 {
                self.digest.clone()
            } else {
                self.hashes.read_exact(&mut hash)?;
                crate::records::hex(&hash)
            };
            insert.execute(params![self.digest, part, sha])?;
        }
        bind_stored(
            db,
            owner,
            name,
            author,
            &self.location,
            self.size,
            &self.digest,
        )
    }
}

pub(in crate::ledger) fn bind_stored(
    db: &Connection,
    owner: i64,
    name: &str,
    author: &crate::vocabulary::Author,
    location: &str,
    size: u64,
    digest: &str,
) -> Result<serde_json::Value> {
    super::files::name(name)?;
    let address = if owner == 0 {
        serde_json::json!([])
    } else {
        serde_json::json!(crate::ledger::owners::identifier(db, owner)?)
    };
    let project: String = db.query_row("SELECT project FROM project_state", [], |r| r.get(0))?;
    super::bind(
        db,
        &project,
        super::Binding {
            owner,
            address: &address,
            name,
            source: "stored",
            location,
            size: Some(size),
            sha: Some(digest),
            author,
        },
    )
}
