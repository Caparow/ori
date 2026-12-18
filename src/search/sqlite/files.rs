#[path = "pdf.rs"]
mod pdf;
use super::*;
use crate::search::StaleSource;
use std::{
    fs::{self, File, Metadata},
    io::{Read, Seek, SeekFrom, Write},
    os::unix::fs::MetadataExt,
    path::Path,
};

pub(super) struct Job {
    pub id: i64,
    pub project: String,
    pub identity: crate::search::Identity,
    pub position: Position,
    pub fingerprint: String,

    pub state: String,
    pub spool: String,
    pub snapshot_stamp: String,
}
impl From<reader::Indexed> for Job {
    fn from(row: reader::Indexed) -> Self {
        Self {
            id: row.id,
            project: row.project,
            fingerprint: row.fingerprint,
            state: row.state,
            spool: row.spool,
            snapshot_stamp: row.snapshot_stamp,
            identity: row.identity,
            position: row.position,
        }
    }
}

pub(super) struct Output {
    pub job: Job,
    pub fingerprint: String,
    pub state: &'static str,
    pub length: usize,
    pub pages: Vec<usize>,
    pub digest: String,
    pub spool: String,
    pub staged: Option<File>,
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

pub(super) const INLINE: usize = 1024 * 1024;
const BLOCK: usize = 64 * 1024;

#[derive(Default)]
struct Extracted {
    fingerprint: String,
    state: &'static str,
    length: usize,
    pages: Vec<usize>,
    digest: String,
    spool: String,
    staged: Option<File>,
}
fn utf8(input: &[u8]) -> Option<(&str, &[u8])> {
    if input.contains(&0) {
        return None;
    }
    match std::str::from_utf8(input) {
        Ok(s) => Some((s, &[])),
        Err(e) if e.error_len().is_none() => Some((
            std::str::from_utf8(&input[..e.valid_up_to()]).ok()?,
            &input[e.valid_up_to()..],
        )),
        Err(_) => None,
    }
}
pub(super) fn save(mut staged: File, folder: &Path, name: &str) -> Result<String> {
    let mut file = tempfile::Builder::new()
        .prefix(".extract-")
        .tempfile_in(folder)?;
    staged.rewind()?;
    std::io::copy(&mut staged, &mut file)?;
    file.as_file().sync_all()?;
    if let Ok(current) = reader::open_snapshot(folder, name)
        && snapshot_digest(&current)? == name.strip_suffix(".txt").unwrap()
    {
        return Ok(stamp(&current.metadata()?));
    }
    file.persist(folder.join(name))?;
    File::open(folder)?.sync_all()?;
    let saved = reader::open_snapshot(folder, name)?;
    anyhow::ensure!(
        snapshot_digest(&saved)? == name.strip_suffix(".txt").unwrap(),
        "invalid saved snapshot"
    );
    Ok(stamp(&saved.metadata()?))
}
fn snapshot_digest(mut file: &File) -> Result<String> {
    let mut sha = Sha256::new();
    let mut block = [0; BLOCK];
    loop {
        let count = file.read(&mut block)?;
        if count == 0 {
            break;
        }
        sha.update(&block[..count]);
    }
    Ok(crate::records::hex(&sha.finalize()))
}
fn read(source: &WorkerSource, job: &Job, folder: &Path) -> Result<Extracted> {
    source
        .upgrade()
        .context("search stopped")?
        .record(
            &job.project,
            &job.position,
            &job.identity.family,
            &job.identity.key,
        )?
        .resolve(&job.identity)?;
    let open = || {
        source.upgrade().context("search stopped")?.open(
            &job.project,
            &job.identity.file,
            &job.identity.expected_hash,
        )
    };
    let mut file = open()?;
    let meta = file.metadata()?;
    let before = stamp(&meta);
    let mut result = Extracted {
        fingerprint: before.clone(),
        state: "ready",
        ..Default::default()
    };
    if before == job.fingerprint
        && (job.spool.is_empty()
            || reader::open_snapshot(folder, &job.spool)
                .and_then(|file| Ok(file.metadata()?))
                .is_ok_and(|m| stamp(&m) == job.snapshot_stamp))
    {
        result.state = "unchanged";
        return Ok(result);
    }
    let mut head = [0; 5];
    let n = file.read(&mut head)?;
    file.seek(SeekFrom::Start(0))?;
    let pdf = &head[..n] == b"%PDF-"
        || Path::new(&job.identity.file)
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("pdf"));
    if pdf {
        let mut private = tempfile::tempfile()?;
        let mut hash = Sha256::new();
        let mut buffer = [0; BLOCK];
        let mut input = Read::by_ref(&mut file).take(meta.len());
        loop {
            let n = input.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            hash.update(&buffer[..n]);
            private.write_all(&buffer[..n])?;
        }
        result.digest = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if before != stamp(&file.metadata()?) || before != stamp(&open()?.metadata()?) {
            return Ok(Extracted {
                state: "pending",
                ..Default::default()
            });
        }
        let parsed = std::panic::catch_unwind(|| pdf::extract(&private));
        match parsed {
            Ok(Ok(text)) => {
                result.state = if text.has_text { "ready" } else { "no_text" };
                result.length = text.length;
                result.pages = text.pages;
                result.spool = text.spool;
                result.staged = text.staged;
            }
            _ => result.state = "extraction_error",
        }
    } else {
        let mut digest = Sha256::new();
        let mut spool = job
            .identity
            .expected_hash
            .is_empty()
            .then(tempfile::tempfile)
            .transpose()?;
        let mut bytes = vec![0; BLOCK + 4];
        let mut carry = 0;
        let mut nonempty = false;
        loop {
            let n = file.read(&mut bytes[carry..carry + BLOCK])?;
            if n == 0 {
                if carry != 0 {
                    result.state = "unsupported";
                }
                break;
            }
            digest.update(&bytes[carry..carry + n]);
            let Some((text, rest)) = utf8(&bytes[..carry + n]) else {
                result.state = "unsupported";
                break;
            };
            nonempty |= !text.trim().is_empty();
            if let Some(ref mut temp) = spool {
                temp.write_all(text.as_bytes())?;
            }
            result.length += text.len();
            let end = carry + n;
            carry = rest.len();
            bytes.copy_within(end - carry..end, 0);
        }
        if result.state == "unsupported" {
            result.length = 0;
        } else {
            result.digest = digest
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if let Some(temp) = spool {
                result.spool = format!("{}.txt", result.digest);
                result.staged = Some(temp);
            }
            if !nonempty {
                result.state = "no_text";
            }
        }
    }
    if !result.digest.is_empty()
        && !job.identity.expected_hash.is_empty()
        && result.digest != job.identity.expected_hash
    {
        result = Extracted {
            fingerprint: before.clone(),
            state: "integrity_error",
            ..Default::default()
        };
    }
    if before != stamp(&file.metadata()?) || before != stamp(&open()?.metadata()?) {
        result = Extracted {
            state: "pending",
            ..Default::default()
        };
    }
    Ok(result)
}
pub(super) fn extract(source: &WorkerSource, job: Job, folder: &Path) -> Output {
    let r = read(source, &job, folder).unwrap_or_else(|error| {
        if error.is::<StaleSource>() {
            return Extracted {
                state: "pending",
                ..Default::default()
            };
        }
        let state = match fs::metadata(&job.identity.file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => "missing",
            Ok(md) if !md.is_file() => "unsupported",
            _ if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied) =>
            {
                "unreadable"
            }
            _ => "extraction_error",
        };
        Extracted {
            state: if job.state == state && job.fingerprint.is_empty() {
                "unchanged"
            } else {
                state
            },
            ..Default::default()
        }
    });
    Output {
        job,
        fingerprint: r.fingerprint,
        state: r.state,
        length: r.length,
        pages: r.pages,
        digest: r.digest,
        spool: r.spool,
        staged: r.staged,
    }
}

pub(super) fn index_passage(db: &mut Connection, reader: &mut reader::Reader<'_>) -> Result<bool> {
    let Some(id) = db
        .prepare_cached(
            "SELECT coalesce(
            (SELECT s.id FROM sources s JOIN projects p USING(project)
             WHERE s.id=? AND s.state='indexing_text' AND p.state<>'unavailable'),
            (SELECT s.id FROM sources s JOIN projects p USING(project)
             WHERE s.state='indexing_text' AND p.state<>'unavailable'
             ORDER BY s.indexed_bytes,s.id LIMIT 1))",
        )?
        .query_row([reader.continuation()], |r| r.get::<_, Option<i64>>(0))?
    else {
        return Ok(false);
    };
    let row = reader::Indexed::load(db, id)?;
    let start = row.indexed;
    let bytes = match reader.range(db, &row, start, INLINE) {
        Ok(bytes) => bytes,
        Err(error) if error.is::<StaleSource>() => return invalidate(db, &row),
        Err(error) => return Err(error),
    };
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(e) if e.error_len().is_none() => std::str::from_utf8(&bytes[..e.valid_up_to()])?,
        Err(e) => return Err(e.into()),
    };
    let done = start + text.len() == row.length;
    let end = passage_end(text, done);
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if !row.current(&tx)? || tx.execute(
        "UPDATE sources SET indexed_bytes=?,state=? WHERE id=? AND indexed_bytes=? AND state='indexing_text'",
        params![start+end,if done{"ready"}else{"indexing_text"},id,start])? == 0 {
        return Ok(false);
    }
    passage(&tx, id, start, &text[..end])?;
    tx.commit()?;
    Ok(true)
}

pub(super) fn passage(db: &Connection, id: i64, start: usize, text: &str) -> Result<()> {
    db.prepare_cached("INSERT INTO passages(source_id,start_byte) VALUES(?,?)")?
        .execute(params![id, start])?;
    db.prepare_cached("INSERT INTO words(rowid,text) VALUES(last_insert_rowid(),?)")?
        .execute([text])?;
    Ok(())
}

pub(super) fn passage_end(text: &str, done: bool) -> usize {
    if done {
        text.len()
    } else {
        text.char_indices()
            .rev()
            .take(4096)
            .find_map(|(i, c)| c.is_whitespace().then_some(i + c.len_utf8()))
            .filter(|i| *i > 0)
            .unwrap_or(text.len())
    }
}
