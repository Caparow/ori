use super::{connection, updates::Updates};
use crate::search::{Identity, Position, Record, Source, SourceReader, StaleSource, TaskSummary};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    borrow::Cow,
    fs::{File, Metadata},
    io::{Read, Seek, SeekFrom},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};

fn source_error(error: anyhow::Error) -> anyhow::Error {
    if error
        .downcast_ref::<crate::error::OriError>()
        .is_some_and(|e| e.code == crate::error::ErrorCode::ProjectUnavailable)
    {
        error.context(StaleSource("conflict: search project became unavailable"))
    } else {
        error
    }
}

pub(super) const LOG_BLOCK: usize = 16 * 1024;
pub(super) struct Indexed {
    pub id: i64,
    pub project: String,
    pub identity: Identity,
    pub position: Position,
    pub length: usize,
    pub fingerprint: String,
    pub spool: String,
    pub snapshot_stamp: String,
    pub indexed: usize,
    pub state: String,
}

impl Indexed {
    pub fn load(db: &Connection, id: i64) -> Result<Self> {
        db.prepare_cached("SELECT s.project,s.family,s.source_key,s.part,s.owner,s.revision,s.digest,s.disk_path,s.expected_hash,
            p.epoch,p.generation,p.stamp,p.seq,s.byte_len,s.fingerprint,s.spool,s.snapshot_stamp,s.indexed_bytes,s.state
            FROM sources s JOIN projects p USING(project) WHERE s.id=?")?
            .query_row([id],|r|Ok(Self {
                id, project:r.get(0)?,
                identity:Identity{family:r.get(1)?,key:r.get(2)?,part:r.get(3)?,owner:r.get(4)?,revision:r.get(5)?,digest:r.get(6)?,file:r.get(7)?,expected_hash:r.get(8)?},
                position:Position{epoch:r.get(9)?,generation:r.get(10)?,stamp:r.get(11)?,seq:r.get(12)?},
                length:r.get(13)?,fingerprint:r.get(14)?,spool:r.get(15)?,snapshot_stamp:r.get(16)?,indexed:r.get(17)?,state:r.get(18)?,
            })).optional()?.context(StaleSource("not_found: search source removed"))
    }

    pub fn current(&self, db: &Connection) -> Result<bool> {
        Ok(db.prepare_cached("SELECT EXISTS(SELECT 1 FROM sources s JOIN projects p USING(project)
        WHERE s.id=? AND s.revision=? AND s.digest=? AND s.spool=? AND s.fingerprint=? AND s.byte_len=?
        AND p.epoch=? AND p.generation=? AND p.stamp=? AND p.seq=? AND s.state IN ('ready','indexing_text'))")?
        .query_row(params![self.id,self.identity.revision,self.identity.digest,self.spool,self.fingerprint,self.length,self.position.epoch,self.position.generation,self.position.stamp,self.position.seq], |r|r.get(0))?)
    }
}

pub(super) struct Projection {
    source_id: i64,
    project: String,
    position: Position,
    verified: Option<Identity>,
    family: String,
    key: String,
    record: Record,
}

pub(super) struct Reader<'a> {
    source: &'a dyn SourceReader,
    folder: &'a Path,
    last: Option<Projection>,
    resume: Option<Projection>,
    updates: Option<&'a Updates>,
    pub stale: std::collections::HashSet<String>,
}

pub(super) struct Resolved<'a> {
    pub task: Option<&'a TaskSummary>,
    pub part: &'a Source,
}

impl<'a> Reader<'a> {
    pub fn new(source: &'a dyn SourceReader, folder: &'a Path) -> Self {
        Self {
            source,
            folder,
            last: None,
            resume: None,
            updates: None,
            stale: Default::default(),
        }
    }

    pub fn with_updates(mut self, updates: &'a Updates) -> Self {
        self.updates = Some(updates);
        self
    }

    pub fn process(
        source: &'a dyn SourceReader,
        folder: &'a Path,
        previous: &mut Option<Projection>,
        work: impl FnOnce(&mut Self) -> Result<bool>,
    ) -> Result<bool> {
        let mut reader = Self::new(source, folder);
        reader.resume = previous.take();
        let more = work(&mut reader)?;
        if more {
            *previous = reader.last.filter(|p| {
                p.verified
                    .as_ref()
                    .is_some_and(|v| p.record.parts[&v.part].text.len() > LOG_BLOCK)
            });
        }
        Ok(more)
    }

    pub fn continuation(&self) -> Option<i64> {
        self.resume.as_ref().map(|projection| projection.source_id)
    }

    pub fn resolve(&mut self, row: &Indexed) -> Result<Resolved<'_>> {
        if self.continuation() == Some(row.id) {
            self.last = self.resume.take();
        }
        let identity = &row.identity;
        if !self.last.as_ref().is_some_and(|last| {
            last.project == row.project
                && last.position == row.position
                && last.family == identity.family
                && last.key == identity.key
        }) {
            self.last = None;
            let record = self
                .source
                .record(&row.project, &row.position, &identity.family, &identity.key)
                .map_err(source_error)?;
            self.last = Some(Projection {
                source_id: row.id,
                project: row.project.clone(),
                position: row.position.clone(),
                verified: None,
                family: identity.family.clone(),
                key: identity.key.clone(),
                record,
            });
        }
        let last = self.last.as_mut().unwrap();
        last.source_id = row.id;
        if last.verified.as_ref() != Some(identity) {
            last.record.resolve(identity)?;
            last.verified = Some(identity.clone());
        }
        Ok(Resolved {
            task: last.record.task.as_ref(),
            part: &last.record.parts[&identity.part],
        })
    }

    pub fn log_window(
        &self,
        db: &Connection,
        row: &Indexed,
        start: usize,
        count: usize,
    ) -> Result<Option<crate::search::LogWindow>> {
        if row.identity.family != "event" || row.identity.part != "log" || row.length <= LOG_BLOCK {
            return Ok(None);
        }
        ensure!(
            start <= row.length,
            StaleSource("conflict: invalid log offset")
        );
        let base = start / LOG_BLOCK * LOG_BLOCK;
        let end = start.saturating_add(count).min(row.length);
        let stop = end.next_multiple_of(LOG_BLOCK).min(row.length);
        let Some(mut window) = self
            .source
            .log_window(
                &row.project,
                &row.position,
                &row.identity,
                row.length,
                base..stop,
            )
            .map_err(source_error)?
        else {
            return Ok(None);
        };
        ensure!(
            window.bytes.len() == stop - base,
            StaleSource("conflict: log truncated")
        );
        let mut lookup =
            db.prepare_cached("SELECT digest FROM log_blocks WHERE source_id=? AND start_byte=?")?;
        for (index, bytes) in window.bytes.chunks(LOG_BLOCK).enumerate() {
            let digest: Option<String> = lookup
                .query_row(params![row.id, base + index * LOG_BLOCK], |r| r.get(0))
                .optional()?;
            ensure!(
                digest.as_deref() == Some(crate::records::digest(bytes).as_str()),
                StaleSource("conflict: log bytes changed")
            );
        }
        window.bytes.truncate(end - base);
        window.bytes.drain(..start - base);
        Ok(Some(window))
    }

    pub fn range(
        &mut self,
        db: &Connection,
        row: &Indexed,
        start: usize,
        count: usize,
    ) -> Result<Cow<'_, [u8]>> {
        if let Some(window) = self.log_window(db, row, start, count)? {
            return Ok(Cow::Owned(window.bytes));
        }
        self.bytes(row, start, count)
    }

    pub fn bytes(&mut self, row: &Indexed, start: usize, count: usize) -> Result<Cow<'_, [u8]>> {
        let updates = self.updates;
        let source = self.source;
        let folder = self.folder;
        let resolved = self.resolve(row)?;
        let part = resolved.part;
        ensure!(
            start <= row.length,
            StaleSource("conflict: invalid source offset")
        );
        let end = start.saturating_add(count).min(row.length);
        if part.disk.is_empty() {
            ensure!(
                part.text.len() == row.length,
                StaleSource("conflict: source length changed")
            );
            return Ok(Cow::Borrowed(&part.text.as_bytes()[start..end]));
        }
        let result = (|| -> Result<Vec<u8>> {
            let input = verify_snapshot(
                source,
                &row.project,
                &part.disk,
                &part.expected_hash,
                &row.fingerprint,
            )
            .context(StaleSource("conflict: indexed file is no longer readable"))?;
            ensure!(
                part.expected_hash.is_empty() || row.identity.digest == part.expected_hash,
                StaleSource("conflict: managed digest changed")
            );
            let (mut file, expected_stamp, digest) = if row.spool.is_empty() {
                ensure!(
                    !part.expected_hash.is_empty(),
                    StaleSource("conflict: linked snapshot missing")
                );
                (input, &row.fingerprint, row.identity.digest.as_str())
            } else {
                let file = open_snapshot(folder, &row.spool)
                    .context(StaleSource("conflict: indexed text revision unavailable"))?;
                (
                    file,
                    &row.snapshot_stamp,
                    row.spool.strip_suffix(".txt").unwrap(),
                )
            };
            let before = file.metadata()?;
            ensure!(
                before.len() == row.length as u64 && stamp(&before) == *expected_stamp,
                StaleSource("conflict: source file changed since indexing")
            );
            file.seek(SeekFrom::Start(start as u64))?;
            let mut bytes = vec![0; end - start];
            file.read_exact(&mut bytes)
                .context(StaleSource("conflict: source truncated"))?;
            ensure!(
                stamp(&file.metadata()?) == *expected_stamp
                    && (start != 0
                        || end != row.length
                        || crate::records::digest(&bytes) == digest),
                StaleSource("conflict: indexed bytes changed")
            );
            Ok(bytes)
        })();
        if result.is_err()
            && let Some(listener) = updates
        {
            listener.recheck(row.id);
        }
        result.map(Cow::Owned)
    }

    pub fn text(&mut self, row: &Indexed) -> Result<Cow<'_, str>> {
        Ok(match self.bytes(row, 0, row.length)? {
            Cow::Borrowed(data) => Cow::Borrowed(std::str::from_utf8(data)?),
            Cow::Owned(data) => Cow::Owned(String::from_utf8(data)?),
        })
    }
}

pub(super) fn stamp(m: &Metadata) -> String {
    format!(
        "{}:{}:{}:{}:{}:{}:{}",
        m.dev(),
        m.ino(),
        m.size(),
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec()
    )
}
pub(super) fn verify_snapshot(
    source: &dyn crate::search::SourceReader,
    project: &str,
    path: &str,
    hash: &str,
    expected: &str,
) -> Result<File> {
    let file = source.open(project, path, hash).map_err(|error| {
        let message = "conflict: source file removed or replaced";
        if error.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::NOENT)
            || error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            error.context(StaleSource(message))
        } else {
            error.context(message)
        }
    })?;
    anyhow::ensure!(
        stamp(&file.metadata()?) == expected,
        StaleSource("conflict: source file changed since indexing")
    );
    Ok(file)
}

pub(super) fn open_snapshot(folder: &Path, name: &str) -> Result<File> {
    ensure!(connection::spool(name), "invalid snapshot name");
    let dir = File::options()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(folder)?;
    use rustix::fs::{Mode, OFlags, openat};
    let file: File = openat(
        &dir,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )?
    .into();
    let stat = file.metadata()?;
    ensure!(
        stat.is_file() && stat.nlink() == 1,
        "expected regular snapshot"
    );
    Ok(file)
}
