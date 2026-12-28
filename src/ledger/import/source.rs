use super::*;
use crate::error::{ErrorCode, OriError};
use artifacts::{files, import::ImportFiles};
use rustix::fs::{self as at, AtFlags, Dir, FileType, Mode, OFlags, Stat};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader},
    os::unix::fs::MetadataExt,
    path::{Component, PathBuf},
    sync::mpsc,
};

const MANIFEST: &str = "snapshot.jsonl";

#[derive(PartialEq, Eq)]
struct Stamp {
    dev: u64,
    ino: u64,
    size: i64,
    modified: (i64, i64),
    changed: (i64, i64),
}

#[allow(clippy::unnecessary_cast, reason = "stat field widths differ on Unix")]
impl From<Stat> for Stamp {
    fn from(s: Stat) -> Self {
        Self {
            dev: s.st_dev as u64,
            ino: s.st_ino as u64,
            size: s.st_size,
            modified: (s.st_mtime, s.st_mtime_nsec as i64),
            changed: (s.st_ctime, s.st_ctime_nsec as i64),
        }
    }
}

fn inventory(dir: &File, prefix: &str, out: &mut BTreeMap<String, Stamp>) -> Result<()> {
    for item in Dir::read_from(dir)? {
        let item = item?;
        let name = item.file_name().to_str()?;
        if matches!(name, "." | "..") {
            continue;
        }
        files::label(name)?;
        let path = format!("{prefix}{name}");
        let stat = at::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
        match FileType::from_raw_mode(stat.st_mode) {
            FileType::RegularFile if path == MANIFEST || path.starts_with("files/") => {
                ensure!(stat.st_nlink == 1, "hard-linked input {path}");
                out.insert(path, stat.into());
            }
            FileType::Directory if path == "files" || path.starts_with("files/") => {
                inventory(
                    &files::directory(dir, name, false)?,
                    &format!("{path}/"),
                    out,
                )?;
            }
            _ => anyhow::bail!("unexpected snapshot entry {path}"),
        }
    }
    Ok(())
}

pub(super) struct Source {
    path: PathBuf,
    root: File,
    items: BTreeMap<String, Stamp>,
}

impl Source {
    pub(super) fn open(path: &Path, base: &Path, cache: &Path) -> Result<Self> {
        ensure!(path.is_absolute(), "snapshot must be an absolute directory");
        let mut resolved = PathBuf::new();
        for part in path.components() {
            match part {
                Component::ParentDir => {
                    resolved.pop();
                }
                _ => {
                    resolved.push(part);
                    ensure!(
                        resolved.symlink_metadata()?.is_dir(),
                        "expected physical directory: {}",
                        resolved.display()
                    );
                }
            }
        }
        let path = resolved.canonicalize()?;
        for live in [base, cache] {
            ensure!(
                !path.starts_with(live) && !live.starts_with(&path),
                "snapshot overlaps project data or registry"
            );
        }
        let root = crate::filesystem::physical_directory(&path)?;
        let mut items = BTreeMap::new();
        inventory(&root, "", &mut items)?;
        Ok(Self { path, root, items })
    }

    pub(super) fn verify(&self) -> Result<()> {
        let mut items = BTreeMap::new();
        let now = crate::filesystem::physical_directory(&self.path)?;
        let stat = now.metadata()?;
        let orig = self.root.metadata()?;
        inventory(&now, "", &mut items)?;
        ensure!(
            (stat.dev(), stat.ino()) == (orig.dev(), orig.ino()) && items == self.items,
            OriError::new(ErrorCode::Conflict, "snapshot changed during import")
        );
        Ok(())
    }

    fn file(&self, path: &str) -> Result<File> {
        let expected = self
            .items
            .get(path)
            .with_context(|| format!("missing file {path}"))?;
        let mut dir = self.root.try_clone()?;
        let mut parts = path.split('/').peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() {
                let file = File::from(at::openat(
                    &dir,
                    part,
                    OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
                    Mode::empty(),
                )?);
                ensure!(
                    Stamp::from(at::fstat(&file)?) == *expected,
                    OriError::new(ErrorCode::Conflict, format!("input changed: {path}"))
                );
                return Ok(file);
            }
            dir = files::directory(&dir, part, false)?;
        }
        anyhow::bail!("missing path")
    }

    pub(super) fn manifest(&self, db: &Connection) -> Result<String> {
        db.execute_batch("CREATE TABLE snapshot_rows(line INTEGER PRIMARY KEY,phase INTEGER,raw TEXT,local TEXT UNIQUE,owner INTEGER,pin TEXT,path TEXT);
            CREATE INDEX snapshot_order ON snapshot_rows(phase,line)")?;
        let mut reader = BufReader::new(self.file(MANIFEST)?);
        let mut sha = Sha256::new();
        let mut raw = String::new();
        let mut line = 0;
        loop {
            raw.clear();
            if reader.read_line(&mut raw)? == 0 {
                break;
            }
            sha.update(raw.as_bytes());
            line += 1;
            self.row(db, line, &raw)
                .with_context(|| format!("line {line}"))?;
        }
        ensure!(
            line >= 2,
            "expected version header and at least one entry or artifact"
        );
        let listed: usize =
            db.query_row("SELECT count(DISTINCT path) FROM snapshot_rows", [], |r| {
                r.get(0)
            })?;
        ensure!(listed + 1 == self.items.len(), "unlisted files in snapshot");
        Ok(crate::records::hex(&sha.finalize()))
    }

    fn row(&self, db: &Connection, line: i64, raw: &str) -> Result<()> {
        if line == 1 {
            let header: schema::Header = serde_json::from_str(raw)?;
            ensure!(header.version == 1, "unsupported snapshot version");
            return Ok(());
        }
        let record: Record = serde_json::from_str(raw)?;
        let (phase, local, path) = match &record {
            Record::Entry(e) => (2, Some(&e.id), None),
            Record::Artifact(a) => {
                files::name(&a.name)?;
                files::name(&a.path)?;
                ensure!(
                    a.path.starts_with("files/") && self.items.contains_key(&a.path),
                    "invalid or missing artifact path {}",
                    a.path
                );
                ensure!(
                    a.size == u64::try_from(self.items[&a.path].size)?,
                    "artifact size mismatch"
                );
                ensure!(
                    a.sha256.len() == 64
                        && a.sha256
                            .bytes()
                            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                    "expected lowercase SHA-256"
                );
                (1, Some(&a.id), Some(&a.path))
            }
            Record::Flow { .. } | Record::Budget { .. } => (3, None, None),
            _ => (4, None, None),
        };
        ensure!(local.is_none_or(|s| !s.trim().is_empty()), "empty local id");
        db.prepare_cached(
            "INSERT INTO snapshot_rows(line,phase,raw,local,path) VALUES(?,?,?,?,?)",
        )?
        .execute(params![line, phase, raw, local, path])
        .context("duplicate snapshot id")?;
        if let Record::Entry(e) = record {
            snapshot::entry(db, &e)?;
        }
        Ok(())
    }

    fn artifacts(
        db: &Connection,
        mut each: impl FnMut(i64, schema::Artifact) -> Result<()>,
    ) -> Result<()> {
        let mut stmt =
            db.prepare("SELECT line,raw FROM snapshot_rows WHERE phase=1 ORDER BY line")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let Record::Artifact(a) = serde_json::from_str(row.get_ref(1)?.as_str()?)? else {
                unreachable!()
            };
            each(row.get(0)?, a)?;
        }
        Ok(())
    }

    pub(super) fn verify_files(&self, db: &Connection) -> Result<()> {
        Self::artifacts(db, |line, a| {
            let (size, digest) =
                files::scan_declared(&mut self.file(&a.path)?, a.size, |_, _| Ok(()))?;
            ensure!(
                size == a.size && digest == a.sha256,
                "line {line}: artifact size or digest mismatch"
            );
            Ok(())
        })
    }

    fn clear_stage(stage: &File) -> Result<()> {
        for entry in Dir::read_from(stage)? {
            let entry = entry?;
            let file = entry.file_name().to_str()?;
            if matches!(file, "." | "..") {
                continue;
            }
            let stat = at::statat(stage, file, AtFlags::SYMLINK_NOFOLLOW)?;
            ensure!(
                file.strip_prefix("object-")
                    .is_some_and(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                    && FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile,
                "unexpected staging entry {file}"
            );
            at::unlinkat(stage, file, AtFlags::empty())?;
        }
        Ok(())
    }

    pub(super) fn prepare(
        &self,
        db: &Connection,
        base: &Path,
        token: &str,
        workers: usize,
        validate: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        if self.items.len() == 1 {
            return validate();
        }
        ensure!(
            token.len() == 32 && token.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid project token"
        );
        let storage = files::Files::open(base, true)?.root;
        let name = format!(".import-{token}");
        let stage = files::directory(&storage, &name, true)?;
        stage.lock()?;
        let scratch = base.join("storage").join(&name);
        Self::clear_stage(&stage)?;
        let objects = ImportFiles::snapshot(base, &stage)?;
        let prepare = |line: i64, a: &schema::Artifact| {
            let mut file = self.file(&a.path)?;
            objects.stage(
                &format!("object-{line:016x}"),
                a.path.rsplit('/').next().unwrap(),
                a.size,
                &a.sha256,
                &mut file,
                &scratch,
            )
        };
        let batch = |items: &[(i64, schema::Artifact)]| {
            let lanes = workers.min(items.len());
            std::thread::scope(|scope| -> Result<()> {
                let mut receivers = Vec::new();
                for lane in 0..lanes {
                    let (send, recv) = mpsc::sync_channel(0);
                    receivers.push(recv);

                    let prepare = &prepare;
                    scope.spawn(move || {
                        for (line, a) in items.iter().skip(lane).step_by(lanes) {
                            if send.send(prepare(*line, a)).is_err() {
                                break;
                            }
                        }
                    });
                }
                for (i, (line, a)) in items.iter().enumerate() {
                    let object = receivers[i % lanes]
                        .recv()?
                        .with_context(|| format!("line {line}, {}", a.path))?;
                    let owner = a
                        .owner
                        .as_deref()
                        .map(|id| snapshot::lookup(db, id))
                        .transpose()
                        .with_context(|| format!("line {line}, artifact.owner"))?
                        .unwrap_or(0);
                    let pin = object.record(db, owner, &a.name, &a.author)?;
                    db.execute(
                        "UPDATE snapshot_rows SET pin=? WHERE line=?",
                        params![pin.to_string(), line],
                    )?;
                }
                Ok(())
            })
        };
        let result = (|| {
            const FILES_PER_WORKER: usize = 16;
            let mut items = Vec::with_capacity(workers * FILES_PER_WORKER);
            Self::artifacts(db, |line, a| {
                items.push((line, a));
                if items.len() == workers * FILES_PER_WORKER {
                    batch(&items)?;
                    items.clear();
                }
                Ok(())
            })?;
            batch(&items)?;
            validate()?;
            Self::artifacts(db, |line, a| {
                objects.install(
                    &format!("object-{line:016x}"),
                    a.path.rsplit('/').next().unwrap(),
                    a.size,
                    &a.sha256,
                )
            })?;
            objects.sync()
        })();
        Self::clear_stage(&stage)?;
        result
    }
}
