use super::database::{MIN_PROJECT_FORMAT, PROJECT_FORMAT, PROJECT_ID};
use anyhow::{Context, Result, ensure};
use rusqlite::Connection;
use rustix::fs::{CWD, RenameFlags, renameat_with};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

pub(super) const NAME: &str = "ledger.meta";
const STAGING_PREFIX: &str = ".ori-ledger-meta-";
const IGNORE: &str = ".gitignore";
const IGNORE_CONTENT: &[u8] = b"*\n";

pub(super) fn ignore_present(base: &Path) -> Result<bool> {
    let path = base.join(IGNORE);
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    ensure!(
        meta.is_file() && meta.nlink() == 1 && meta.len() == IGNORE_CONTENT.len() as u64,
        "conflict: unsafe or incompatible {}",
        path.display()
    );
    let mut bytes = Vec::new();
    super::physical_file(&path)?
        .take(meta.len() + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes == IGNORE_CONTENT,
        "conflict: incompatible {}",
        path.display()
    );
    Ok(true)
}

pub(super) fn install_ignore(base: &Path) -> Result<()> {
    if !ignore_present(base)? {
        let mut staged = tempfile::NamedTempFile::new_in(base)?;
        staged.write_all(IGNORE_CONTENT)?;
        staged.as_file().sync_all()?;
        staged.persist_noclobber(base.join(IGNORE)).map_err(|e| {
            anyhow::anyhow!(
                "conflict: cannot publish {}: {}",
                base.join(IGNORE).display(),
                e.error
            )
        })?;
        File::open(base)?.sync_all()?;
    }
    Ok(())
}

fn valid_token(token: &str) -> bool {
    token.len() == 32 && token.bytes().all(|b| b.is_ascii_hexdigit())
}

// A key fits in a single MCP registration POST (4 MiB). Allow for every JSON field.
const MAX_KEY_BYTES: usize = 4 * 1024 * 1024;
const MAX_BYTES: u64 = (MAX_KEY_BYTES + 256 + env!("CARGO_PKG_VERSION").len()) as u64;

pub(super) fn check_key_size(key: &str) -> Result<()> {
    ensure!(
        key.len() <= MAX_KEY_BYTES,
        "invalid_argument: project key exceeds 4 MiB"
    );
    Ok(())
}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Metadata {
    meta_version: u32,
    ori_version: String,
    application_id: i64,
    database_format: i64,
    project_key: String,
}

impl Metadata {
    fn committed(db: &Connection) -> Result<(Self, String)> {
        Self::for_format(db, PROJECT_FORMAT)
    }

    fn for_format(db: &Connection, expected_format: i64) -> Result<(Self, String)> {
        let (application_id, database_format, project_key, token): (i64, i64, String, String) = db.query_row(
            "SELECT application_id,user_version,key,token FROM pragma_application_id,pragma_user_version,task_project,project_state WHERE slot=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;
        check_key_size(&project_key)?;
        ensure!(
            application_id == PROJECT_ID && database_format == expected_format,
            "expected an Ori project database in format {expected_format}"
        );
        ensure!(valid_token(&token), "invalid metadata token");
        Ok((
            Self {
                meta_version: 1,
                ori_version: env!("CARGO_PKG_VERSION").into(),
                application_id,
                database_format,
                project_key,
            },
            token,
        ))
    }
}

struct Observed {
    // Keep the observed inode alive until publication, including across unlink/recreate.
    file: File,
    bytes: Vec<u8>,
}

impl Observed {
    fn read(path: &Path) -> Result<Option<Self>> {
        let stat = match fs::symlink_metadata(path) {
            Ok(stat) => stat,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        ensure!(
            stat.is_file() && stat.nlink() == 1,
            "expected a regular single-link file"
        );
        ensure!(
            stat.len() <= MAX_BYTES,
            "project metadata exceeds {MAX_BYTES} bytes"
        );
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)?;
        let opened = file.metadata()?;
        ensure!(
            (opened.dev(), opened.ino()) == (stat.dev(), stat.ino()),
            "file changed"
        );
        let mut bytes = Vec::new();
        (&file).take(stat.len() + 1).read_to_end(&mut bytes)?;
        let after = file.metadata()?;
        ensure!(
            bytes.len() as u64 == stat.len()
                && after.nlink() == 1
                && (after.ctime(), after.ctime_nsec()) == (stat.ctime(), stat.ctime_nsec()),
            "file changed"
        );
        Ok(Some(Self { file, bytes }))
    }

    fn fingerprint(&self) -> Result<String> {
        let stat = self.file.metadata()?;
        Ok(format!(
            "{}-{}-{}",
            stat.dev(),
            stat.ino(),
            crate::records::digest(&self.bytes)
        ))
    }

    fn metadata(&self) -> Result<Metadata> {
        let metadata: Metadata = serde_json::from_slice(&self.bytes)?;
        ensure!(
            metadata.meta_version == 1
                && metadata.application_id == PROJECT_ID
                && (MIN_PROJECT_FORMAT..=PROJECT_FORMAT).contains(&metadata.database_format)
                && release_version(&metadata.ori_version)
                && !metadata.project_key.is_empty()
                && metadata.project_key.len() <= MAX_KEY_BYTES
                && metadata
                    .project_key
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()),
            "unrecognized Ori project metadata"
        );
        Ok(metadata)
    }
}

fn release_version(value: &str) -> bool {
    use std::sync::LazyLock;
    // Cargo versions use SemVer. Check the common current release without compiling the regex.
    static VERSION: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
        r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-([0-9A-Za-z-]+\.)*[0-9A-Za-z-]+)?(\+([0-9A-Za-z-]+\.)*[0-9A-Za-z-]+)?$"
    ).unwrap()
    });
    value == env!("CARGO_PKG_VERSION") || VERSION.is_match(value)
}

fn tag(file: Option<&Observed>) -> Result<String> {
    file.map_or_else(|| Ok("missing".into()), Observed::fingerprint)
}

fn valid_tag(name: &str) -> bool {
    let mut fields = name.split('-');
    name == "missing"
        || (fields.next().is_some_and(|s| s.parse::<u64>().is_ok())
            && fields.next().is_some_and(|s| s.parse::<u64>().is_ok())
            && fields
                .next()
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            && fields.next().is_none())
}

struct Location {
    path: PathBuf,
    observed: Option<Observed>,
    metadata: Option<Metadata>,
}

impl Location {
    fn inspect(dir: &Path) -> Result<Self> {
        super::directory(dir, true)?;
        let path = dir.join(NAME);
        let inspect = || -> Result<_> {
            let observed = Observed::read(&path)?;
            let metadata = observed.as_ref().map(Observed::metadata).transpose()?;
            Ok((observed, metadata))
        };
        let (observed, metadata) = inspect()
            .with_context(|| format!("conflict: inspect project metadata {}", path.display()))?;
        Ok(Self {
            path,
            observed,
            metadata,
        })
    }

    fn check(&self, path: &Path) -> Result<()> {
        ensure!(
            tag(Observed::read(path)?.as_ref())? == tag(self.observed.as_ref())?,
            "metadata changed at {}",
            self.path.display()
        );
        Ok(())
    }

    fn stage(&self, token: &str) -> PathBuf {
        self.path.with_file_name(format!("{STAGING_PREFIX}{token}"))
    }

    fn pending_file(dir: &Path) -> Result<Option<PathBuf>> {
        // The committed token identifies this directory. Its one filename identifies the
        // exact previous target, even if a process dies just after exchanging the files.
        let mut entries = fs::read_dir(dir)?;
        let previous = entries.next().transpose()?.map(|entry| entry.path());
        ensure!(
            entries.next().is_none(),
            "unexpected metadata working files in {}",
            dir.display()
        );
        Ok(previous)
    }

    // A v1 publisher may have stopped just before or after exchanging ledger.meta.
    // Discard only its verified staging file; leave the observed destination pinned
    // for the v2 publication, and never commit the upgrade on an ambiguous stage.
    fn reconcile_v1(&self, expected: &Metadata, token: &str) -> Result<()> {
        let dir = self.stage(token);
        match fs::symlink_metadata(&dir) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.into()),
            Ok(stat) => ensure!(
                stat.is_dir(),
                "occupied metadata working directory {}",
                dir.display()
            ),
        }
        self.check(&self.path)?;
        if let Some(path) = Self::pending_file(&dir)? {
            let file = Observed::read(&path)?.context("metadata working file disappeared")?;
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            // The v1 daemon can be a different release. Observed::metadata validates
            // the application, release and key syntax before this identity check.
            let matches = |m: &Metadata| {
                m.database_format == expected.database_format
                    && m.project_key == expected.project_key
            };
            let staged = file.metadata();
            let prepared = name == tag(self.observed.as_ref())?
                && (staged.as_ref().is_ok_and(matches)
                    || serde_json::to_vec(expected)?.starts_with(&file.bytes));
            let displaced = self.metadata.as_ref().is_some_and(matches)
                && file.fingerprint()? == name
                && staged.is_ok();
            ensure!(
                prepared || displaced,
                "preserved changed metadata working file {}",
                path.display()
            );
            fs::remove_file(path)?;
        }
        File::open(&dir)?.sync_all()?;
        fs::remove_dir(&dir)?;
        File::open(self.path.parent().unwrap())?.sync_all()?;
        Ok(())
    }

    fn install(&self, desired: Option<&Metadata>, token: &str) -> Result<()> {
        self.check(&self.path)?;
        let dir = self.stage(token);
        let parent = self.path.parent().unwrap();
        let complete = self.metadata.as_ref() == desired;
        match fs::symlink_metadata(&dir) {
            Ok(stat) => ensure!(
                stat.is_dir(),
                "occupied metadata working directory {}",
                dir.display()
            ),
            Err(e) if e.kind() == ErrorKind::NotFound && complete => return Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => {
                fs::DirBuilder::new().mode(0o700).create(&dir)?;
                File::open(parent)?.sync_all()?;
            }
            Err(e) => return Err(e.into()),
        }
        let previous = Self::pending_file(&dir)?;
        let stage = dir.join(tag(self.observed.as_ref())?);
        let data = desired
            .map(serde_json::to_vec)
            .transpose()?
            .map(|mut bytes| {
                bytes.push(b'\n');
                bytes
            });
        if let Some(previous) = previous {
            let file = Observed::read(&previous)?.context("metadata working file disappeared")?;
            let name = previous.file_name().and_then(|v| v.to_str()).unwrap_or("");
            let prepared = valid_tag(name)
                && data
                    .as_ref()
                    .is_some_and(|wanted| wanted.starts_with(&file.bytes));
            let displaced = complete && file.fingerprint()? == name;
            ensure!(
                prepared || displaced,
                "preserved changed metadata working file {}",
                previous.display()
            );
            fs::remove_file(previous)?;
        }
        if !complete {
            if let Some(data) = data {
                let mut file = OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .mode(0o600)
                    .open(&stage)?;
                file.write_all(&data)?;
                file.sync_all()?;
                File::open(&dir)?.sync_all()?;
                self.check(&self.path)?;
                if self.observed.is_none() {
                    renameat_with(CWD, &stage, CWD, &self.path, RenameFlags::NOREPLACE)?;
                } else {
                    renameat_with(CWD, &stage, CWD, &self.path, RenameFlags::EXCHANGE)?;
                    if let Err(changed) = self.check(&stage) {
                        renameat_with(CWD, &stage, CWD, &self.path, RenameFlags::EXCHANGE)?;
                        return Err(changed).with_context(|| {
                            format!("metadata changed at {}", self.path.display())
                        });
                    }
                    fs::remove_file(&stage)?;
                }
            } else {
                renameat_with(CWD, &self.path, CWD, &stage, RenameFlags::NOREPLACE)?;
                if let Err(changed) = self.check(&stage) {
                    renameat_with(CWD, &stage, CWD, &self.path, RenameFlags::NOREPLACE)?;
                    return Err(changed);
                }
                fs::remove_file(&stage)?;
            }
        }
        File::open(&dir)?.sync_all()?;
        fs::remove_dir(&dir)?;
        File::open(parent)?.sync_all()?;
        Ok(())
    }
}

pub(super) struct Preflight {
    destination: Location,
}

impl Preflight {
    pub(super) fn inspect(base: &Path) -> Result<Self> {
        Ok(Self {
            destination: Location::inspect(base)?,
        })
    }

    pub(super) fn reconcile_v1(&self, db: &Connection) -> Result<()> {
        let (expected, token) = Metadata::for_format(db, 1)?;
        self.destination
            .reconcile_v1(&expected, &token)
            .context("conflict: resolve pending v1 metadata before upgrading the project")
    }

    pub(super) fn current(&self, db: &Connection) -> Result<bool> {
        let (expected, token) = Metadata::committed(db)?;
        let pending = self.destination.stage(&token).symlink_metadata();
        Ok(self.destination.metadata.as_ref() == Some(&expected)
            && pending.is_err_and(|e| e.kind() == ErrorKind::NotFound))
    }

    pub(super) fn publish(&self, db: &Connection) -> Result<()> {
        let publish = || -> Result<()> {
            let (expected, token) = Metadata::committed(db)?;
            self.destination.install(Some(&expected), &token)?;
            Ok(())
        };
        publish().with_context(|| format!(
            "conflict: project database committed; resolve metadata at {} and retry registration to resume",
            self.destination.path.display()))
    }
}
