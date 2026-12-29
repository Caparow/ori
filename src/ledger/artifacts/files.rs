use crate::filesystem::physical_directory;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use rustix::fs::{self, AtFlags, Mode, OFlags};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

pub(in crate::ledger) const CHUNK: usize = crate::limits::ARTIFACT_CHUNK;
pub(in crate::ledger) const MAX_LABEL_BYTES: usize = 255;
const DIR_MODE: Mode = Mode::RWXU;

pub(in crate::ledger) fn label(s: &str) -> Result<&str> {
    ensure!(
        !s.is_empty()
            && s.len() <= MAX_LABEL_BYTES
            && s != "."
            && s != ".."
            && !s.contains(['/', '\\'])
            && !s.chars().any(char::is_control),
        "invalid_argument: invalid filename or artifact name"
    );
    Ok(s)
}

pub(in crate::ledger) fn name(s: &str) -> Result<&str> {
    for part in s.split('/') {
        label(part)?;
    }
    Ok(s)
}

pub(in crate::ledger) fn directory(parent: &File, name: &str, create: bool) -> Result<File> {
    label(name)?;
    if create {
        match fs::mkdirat(parent, name, DIR_MODE) {
            Ok(()) => parent.sync_all()?,
            Err(e) if e == rustix::io::Errno::EXIST => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(fs::openat(
        parent,
        name,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?
    .into())
}

pub(super) struct ManagedKey<'a> {
    digest: &'a str,
    pub(super) filename: &'a str,
}

impl<'a> ManagedKey<'a> {
    pub(super) fn parse(key: &'a str, digest: &'a str) -> Option<Self> {
        let filename = key.strip_prefix(&format!("storage/{digest}/"))?;
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return None;
        }
        label(filename).ok()?;
        Some(Self { digest, filename })
    }

    pub(super) fn open(&self, files: &Files) -> Result<File> {
        files.content(self.digest, self.filename)
    }

    pub(super) fn remove(
        &self,
        files: &Files,
        live: &std::collections::HashSet<(u64, u64)>,
    ) -> Result<()> {
        let dir = files.object_dir(self.digest, false)?;
        match Files::open_content(&dir, self.filename) {
            Ok(file) => {
                let metadata = file.metadata()?;
                if !live.contains(&(metadata.dev(), metadata.ino())) {
                    unlink(&dir, self.filename)?;
                }
            }
            Err(error)
                if error.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::NOENT) =>
            {
                dir.sync_all()?;
            }
            Err(error) => return Err(error),
        }
        Ok(())
    }
}

fn unlink(dir: &File, name: &str) -> Result<()> {
    match fs::unlinkat(dir, name, AtFlags::empty()) {
        Ok(()) | Err(rustix::io::Errno::NOENT) => (),
        Err(error) => return Err(error.into()),
    }
    // A previous unlink may have succeeded before directory sync failed.
    dir.sync_all()?;
    Ok(())
}

pub(in crate::ledger) struct Files {
    pub(in crate::ledger) root: File,
}

impl Files {
    pub(in crate::ledger) fn open(base: &Path, create: bool) -> Result<Self> {
        let base = physical_directory(base)?;
        let root = directory(&base, "storage", create)?;
        Ok(Self { root })
    }
    fn validate_handle(id: &str) -> Result<()> {
        ensure!(
            id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid_argument: invalid upload handle"
        );
        Ok(())
    }
    pub(in crate::ledger) fn stage(&self, id: &str, create: bool) -> Result<File> {
        Self::validate_handle(id)?;
        let mut flags = OFlags::RDWR | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        if create {
            flags |= OFlags::CREATE | OFlags::EXCL;
        }
        let stage = directory(&self.root, ".staging", create)?;
        let file: File = fs::openat(&stage, id, flags, Mode::RUSR | Mode::WUSR)?.into();
        ensure!(
            file.metadata()?.is_file(),
            "invalid_argument: invalid staging entry"
        );
        if create {
            stage.sync_all()?;
        }
        Ok(file)
    }
    pub(in crate::ledger) fn upload_stage(&self, id: &str, allow_creation: bool) -> Result<File> {
        if !allow_creation {
            return self
                .stage(id, false)
                .context("integrity_error: acknowledged staging file unavailable");
        }
        match self.stage(id, true) {
            Ok(file) => Ok(file),
            Err(e) if e.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::EXIST) => {
                self.stage(id, false)
            }
            Err(e) => Err(e),
        }
    }
    pub(in crate::ledger) fn stage_size(base: &Path, id: &str) -> Result<Option<u64>> {
        match Self::open(base, false).and_then(|files| files.stage(id, false)) {
            Ok(file) => Ok(Some(file.metadata()?.len())),
            Err(e) if e.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::NOENT) => {
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }
    pub(in crate::ledger) fn staged(base: &Path) -> Result<Vec<String>> {
        let open = || -> Result<File> {
            let files = Self::open(base, false)?;
            directory(&files.root, ".staging", false)
        };
        let dir = match open() {
            Ok(dir) => dir,
            Err(error)
                if error.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::NOENT) =>
            {
                return Ok(Vec::new());
            }
            Err(error) => return Err(error),
        };
        let mut ids = Vec::new();
        for entry in rustix::fs::Dir::read_from(&dir)? {
            let entry = entry?;
            if let Ok(id) = entry.file_name().to_str()
                && id.len() == 32
                && id.bytes().all(|c| c.is_ascii_hexdigit())
            {
                ids.push(id.to_owned());
            }
        }
        Ok(ids)
    }
    pub(in crate::ledger) fn discard_if_present(base: &Path, id: &str) -> Result<()> {
        match Self::open(base, false).and_then(|files| files.discard(id)) {
            Err(error)
                if error.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::NOENT) =>
            {
                Ok(())
            }
            result => result,
        }
    }
    pub(in crate::ledger) fn discard(&self, id: &str) -> Result<()> {
        Self::validate_handle(id)?;
        let stage = directory(&self.root, ".staging", false)?;
        unlink(&stage, id)
    }
    fn object_dir(&self, digest: &str, create: bool) -> Result<File> {
        ensure!(
            digest.len() == 64 && digest.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid_argument: invalid storage digest"
        );
        directory(&self.root, digest, create)
    }
    pub(super) fn content(&self, digest: &str, filename: &str) -> Result<File> {
        let dir = self.object_dir(digest, false)?;
        Self::open_content(&dir, filename)
    }
    fn open_content(dir: &File, filename: &str) -> Result<File> {
        let file: File = fs::openat(
            dir,
            label(filename)?,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
        )?
        .into();
        ensure!(
            file.metadata()?.is_file(),
            "integrity_error: managed object is not a regular file"
        );
        Ok(file)
    }
    pub(in crate::ledger) fn freeze(
        &self,
        id: &str,
        filename: &str,
        expected_size: u64,
        expected_digest: &str,
        mut save: impl FnMut(u64, &[u8]) -> Result<()>,
    ) -> Result<String> {
        let mut file = self.stage(id, false)?;
        ensure!(
            file.metadata()?.len() == expected_size,
            "conflict: staged size differs from declared size"
        );
        let (size, digest) = scan(&mut file, |n, chunk| save(n, &Sha256::digest(chunk)))?;
        ensure!(
            size == expected_size && expected_digest == digest,
            "integrity_error: file digest or size differs"
        );
        file.sync_all()?;
        let dir = self.object_dir(&digest, true)?;
        match fs::linkat(
            directory(&self.root, ".staging", false)?,
            id,
            &dir,
            label(filename)?,
            AtFlags::empty(),
        ) {
            Ok(()) => dir.sync_all()?,
            Err(e) if e == rustix::io::Errno::EXIST => {
                let (n, existing) = scan(&mut self.content(&digest, filename)?, |_, _| Ok(()))?;
                ensure!(
                    n == size && existing == digest,
                    "integrity_error: existing managed file differs"
                );
            }
            Err(e) => return Err(e.into()),
        }
        Ok(format!("storage/{digest}/{filename}"))
    }

    pub(in crate::ledger) fn read_range(
        &self,
        db: &Connection,
        key: &str,
        total: u64,
        digest: &str,
        offset: u64,
        count: usize,
    ) -> Result<Vec<u8>> {
        ensure!(
            offset <= total && count <= CHUNK,
            "invalid_argument: bad byte range (maximum {CHUNK} bytes)"
        );
        let key = ManagedKey::parse(key, digest).context("integrity_error: invalid storage key")?;
        let mut f = key
            .open(self)
            .context("integrity_error: managed object unavailable")?;
        ensure!(
            f.metadata()?.len() == total,
            "integrity_error: managed length changed"
        );
        let end = offset.saturating_add(count as u64).min(total);
        let mut out = Vec::with_capacity((end - offset) as usize);
        let mut pos = offset;
        while pos < end {
            let part = pos / CHUNK as u64;
            let start = part * CHUNK as u64;
            f.seek(SeekFrom::Start(start))?;
            let mut buf = vec![0; (total - start).min(CHUNK as u64) as usize];
            f.read_exact(&mut buf)?;
            let expect: String = db.query_row(
                "SELECT sha256 FROM artifact_hashes WHERE digest=?1 AND part=?2",
                params![digest, part],
                |r| r.get(0),
            )?;
            ensure!(
                crate::records::digest(&buf) == expect,
                "integrity_error: managed content changed"
            );
            let last = (start + buf.len() as u64).min(end);
            out.extend_from_slice(&buf[(pos - start) as usize..(last - start) as usize]);
            pos = last;
        }
        Ok(out)
    }
}

pub(in crate::ledger) fn scan_sized(
    f: &mut dyn Read,
    size: u64,
    chunk: impl FnMut(u64, &[u8]) -> Result<()>,
) -> Result<(u64, String)> {
    let scanned = scan_declared(f, size, chunk)?;
    ensure!(
        scanned.0 == size,
        "conflict: artifact source changed during upload"
    );
    Ok(scanned)
}

/// Reads at most one byte past `size`, enough to detect a longer source.
pub(in crate::ledger) fn scan_declared(
    f: &mut dyn Read,
    size: u64,
    chunk: impl FnMut(u64, &[u8]) -> Result<()>,
) -> Result<(u64, String)> {
    scan(&mut f.take(size.saturating_add(1)), chunk)
}

pub(in crate::ledger) fn scan(
    f: &mut dyn Read,
    mut chunk: impl FnMut(u64, &[u8]) -> Result<()>,
) -> Result<(u64, String)> {
    let mut total = 0u64;
    let mut part = 0;
    let mut digest = Sha256::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        let mut n = 0;
        while n < buf.len() {
            match f.read(&mut buf[n..]) {
                Ok(0) => break,
                Ok(got) => n += got,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            }
        }
        if n == 0 {
            break;
        }
        chunk(part, &buf[..n])?;
        digest.update(&buf[..n]);
        total += n as u64;
        part += 1;
    }
    Ok((total, crate::records::hex(&digest.finalize())))
}

pub(in crate::ledger) fn absolute(project: &Path, location: &str, stored: bool) -> String {
    if stored {
        return crate::filesystem::project_data(project)
            .join(location)
            .display()
            .to_string();
    }
    if Path::new(location).is_absolute() || url::Url::parse(location).is_ok() {
        return location.into();
    }
    project.join(location).display().to_string()
}
pub(in crate::ledger) fn append(file: &mut File, offset: u64, bytes: &[u8]) -> Result<()> {
    ensure!(
        file.metadata()?.len() >= offset,
        "integrity_error: missing acknowledged upload bytes"
    );
    ensure!(
        file.metadata()?.nlink() == 1,
        "conflict: upload is already published"
    );
    file.set_len(offset)?;
    file.seek(SeekFrom::Start(offset))?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}
