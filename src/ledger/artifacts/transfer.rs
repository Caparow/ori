use super::super::Ledger;
use super::*;
use sha2::{Digest, Sha256};
use std::io::{Seek, Write};

pub(in crate::ledger) fn freeze_and_index(
    ledger: &Ledger,
    project: &str,
    files: &Files,
    id: &str,
    filename: &str,
    size: u64,
    sha: &str,
) -> Result<String> {
    let hash_id = ledger.read_native(project, |_| Ok(crate::records::random_token()))?;
    let mut hashes = files.stage(&hash_id, true)?;
    files.discard(&hash_id)?;
    let (location, _) = files.freeze(id, filename, size, Some(sha), |_, d| {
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
    let key = native::check_request_key(a["request_key"].as_str())?;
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
        super::tests::change_source(ledger, super::tests::SourceStep::Opened, &input);
        let size = input.metadata()?.len();
        #[cfg(test)]
        super::tests::change_source(ledger, super::tests::SourceStep::Sized, &input);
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
            let start = native::receipt(db, "artifact_upload_begin", &begin, conflict)?;
            finish["upload"] = start["upload"].clone();
            native::receipt(db, "artifact_upload_finish", &finish, conflict)
        });
    }
    let start = ledger.native_call(project, "artifact_upload_begin", &begin)?;
    let id = string(&start, "upload")?;
    finish["upload"] = json!(id);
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
        let start = ledger.native_call(project, "artifact_upload_begin", &begin)?;
        let mut finish = json!({"upload":start["upload"],"size":bytes.len(),"sha256":sha});
        finish["author"] = a["author"].clone();
        if let Some(key) = a.get("request_key") {
            finish["request_key"] = key.clone()
        }
        if !bytes.is_empty() {
            write_chunk(
                ledger,
                base,
                project,
                string(&start, "upload")?,
                0,
                &bytes,
                &sha,
            )?;
        }
        return transfer(ledger, base, project, "artifact_upload_finish", &finish);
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
            expected: row.get(4)?,
            finished: row.get(5)?,
        })
    };
    let finish = |location: Option<&str>| {
        ledger.write_native(project, |db| {
            native::receipt(db, "artifact_upload_finish", a, || {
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
                    work::resolve_owner(db, &addr)? == owner,
                    "conflict: owner changed"
                );
                work::active(db, owner)?;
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
        ..
    } = ledger.read_native(project, binding)?;
    if rev.is_some() {
        return finish(None);
    }
    let files = Files::open(base, size == 0)?;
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
    let v = finish(Some(&location))?;
    files.discard(id)?;
    Ok(v)
}
