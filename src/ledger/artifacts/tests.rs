use super::*;
use crate::ledger::{Ledger, tests::registered_project};
use std::{fs, io::Seek, os::unix::fs::symlink, sync::mpsc};

#[test]
fn discard_rejects_invalid_upload_handles() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let base = tmp.path().canonicalize()?;
    let files = Files::open(&base, true)?;
    files.stage(&crate::records::random_token(), true)?;
    let sentinel = base.join("storage/sentinel");
    fs::write(&sentinel, b"keep")?;
    assert!(files.discard("../sentinel").is_err());
    assert_eq!(fs::read(sentinel)?, b"keep");
    Ok(())
}

#[test]
fn retired_list_groups_versions_before_paging() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("project")?;
    let author = json!({"kind":"owner"});
    let mut revisions = Vec::new();
    for name in ["b", "a", "active"] {
        let mut args = json!({"name":name,"location":"file","author":author});
        let link = || ledger.native_call(&project, "artifact_link", &args);
        args["if_revision"] = link()?["revision"].take();
        if name == "active" {
            continue;
        }
        args["if_revision"] =
            ledger.native_call(&project, "artifact_link", &args)?["revision"].take();
        revisions.push(args["if_revision"].clone());
        ledger.native_call(&project, "artifact_remove", &args)?;
    }
    let list = |args: Value| {
        ledger.read_native(&project, |db| {
            call(db, Path::new(&project), &project, "artifact_list", &args)
        })
    };
    let page = list(json!({"retired":true,"limit":1}))?;
    let first = &page["items"][0];
    assert_eq!(first["name"], "a");
    assert_eq!(first["revision"], revisions[1]);
    assert_eq!(first["version_count"], 2);
    assert_eq!(first["author"], author);
    assert!(first["recorded_at"].is_string());
    let cursor = &page["next_cursor"];
    assert!(cursor.is_object());
    assert!(list(json!({"cursor":cursor})).is_err());
    let second = list(json!({"retired":true,"cursor":cursor}))?;
    assert_eq!(second["items"][0]["revision"], revisions[0]);
    assert!(second["next_cursor"].is_null());
    assert_eq!(
        list(json!({"retired":false}))?["items"][0]["name"],
        "active"
    );
    Ok(())
}

#[derive(PartialEq)]
pub(super) enum SourceStep {
    Opened,
    Sized,
    Indexed,
}

mod cleanup_tests;

pub(in crate::ledger) struct SourceChange {
    step: SourceStep,
    apply: Box<dyn FnOnce(&fs::File) + Send>,
}

pub(super) fn change_source(ledger: &Ledger, step: SourceStep, source: &fs::File) {
    let change = ledger
        .source_change
        .lock()
        .unwrap()
        .take_if(|change| change.step == step);
    if let Some(change) = change {
        (change.apply)(source);
    }
}

#[test]
fn managed_keys_reject_mismatched_digests_and_links() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let base = tmp.path().canonicalize()?;
    let digest = crate::records::digest(b"report");
    let key = format!("storage/{digest}/report");
    let path = base.join(&key);
    fs::create_dir_all(path.parent().unwrap())?;
    assert!(open_object(&base, &key, &digest).is_err());
    let target = base.join("data");
    fs::write(&target, b"report")?;
    symlink(&target, &path)?;
    assert!(open_object(&base, &key, &digest).is_err());
    fs::remove_file(&path)?;
    fs::rename(&target, &path)?;
    assert!(open_object(&base, &key, &crate::records::digest(b"other")).is_err());
    verify_object(&base, &key, 6, &digest)?;
    let directory = path.parent().unwrap();
    fs::rename(directory, &target)?;
    symlink(&target, directory)?;
    assert!(open_object(&base, &key, &digest).is_err());
    Ok(())
}

#[test]
fn range_verifies_length_and_only_the_chunks_it_touches() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let base = tmp.path().canonicalize()?;
    let files = Files::open(&base, true)?;
    let db = Connection::open_in_memory()?;
    init(&db)?;
    let mut data = vec![0; CHUNK + 1];
    let size = data.len() as u64;
    let digest = crate::records::digest(&data);
    let key = format!("storage/{digest}/data");
    let path = base.join(&key);
    fs::create_dir(path.parent().unwrap())?;
    for (part, chunk) in data.chunks(CHUNK).enumerate() {
        db.execute(
            "INSERT INTO artifact_hashes VALUES(?,?,?)",
            params![digest, part, crate::records::digest(chunk)],
        )?;
    }
    let read = |count| files.read_range(&db, &key, size, &digest, size - 2, count);
    fs::write(&path, &data)?;
    assert_eq!(read(2)?, [0, 0]);
    data[CHUNK] = 1;
    fs::write(&path, &data)?;
    assert_eq!(read(1)?, [0]);
    assert_eq!(
        read(2).unwrap_err().to_string(),
        "integrity_error: managed content changed"
    );
    assert!(verify_object(&base, &key, size, &digest).is_err());
    fs::write(&path, &data[..CHUNK])?;
    assert_eq!(
        read(1).unwrap_err().to_string(),
        "integrity_error: managed length changed"
    );
    Ok(())
}

#[test]
fn cancellation_preserves_receipts_and_completed_uploads() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("project")?;
    let project = project.trim();
    let call = |tool, args: &Value| ledger.native_call(project, tool, args);
    for name in ["pending", "completed"] {
        let begin = json!({"name":name,"filename":"file","request_key":name});
        let receipt = call("artifact_upload_begin", &begin)?;
        let id = string(&receipt, "upload")?;
        let sha = crate::records::digest(b"data");
        let chunk =
            json!({"upload":id,"offset":0,"sha256":sha,"bytes_base64":STANDARD.encode(b"data")});
        let ack = call("artifact_upload_chunk", &chunk)?;
        let finish = json!({"author":{"kind":"owner"},"upload":id,"size":4,"sha256":sha});
        let base = ledger.base(project)?;
        assert_eq!(Files::stage_size(&base, id)?, Some(4));
        let published = if name == "completed" {
            Some(call("artifact_upload_finish", &finish)?)
        } else {
            None
        };
        for _ in 0..2 {
            ledger.discard_unfinished_upload(project, id)?;
            assert_eq!(call("artifact_upload_begin", &begin)?, receipt);
            assert_eq!(Files::stage_size(&base, id)?, None);
            if let Some(expected) = &published {
                assert_eq!(call("artifact_upload_chunk", &chunk)?, ack);
                assert_eq!(&call("artifact_upload_finish", &finish)?, expected);
            } else {
                assert!(call("artifact_upload_status", &finish).is_err());
                ledger.read_native(project, |db| {
                    let count: i64 = db.query_row(
                        "SELECT count(*) FROM artifact_upload_chunks WHERE upload=?",
                        [id],
                        |r| r.get(0),
                    )?;
                    assert_eq!(count, 0);
                    Ok(())
                })?;
            }
        }
    }
    Ok(())
}

#[test]
fn discard_retries_after_an_unlink_failure() -> Result<()> {
    let (tmp, ledger, project) = registered_project("project")?;
    let start = ledger.native_call(&project, "artifact_upload_begin", &json!({"name":"retry"}))?;
    let handle = string(&start, "upload")?;
    ledger.upload_chunk(&project, handle, 0, b"staged")?;
    let path = ledger.base(&project)?.join("storage/.staging").join(handle);
    let saved = tmp.path().join("saved");
    fs::rename(&path, &saved)?;
    fs::create_dir(&path)?;
    assert!(ledger.discard_unfinished_upload(&project, handle).is_err());
    fs::remove_dir(&path)?;
    fs::rename(&saved, &path)?;
    ledger.discard_unfinished_upload(&project, handle)?;
    assert!(!path.exists());
    assert!(
        ledger
            .native_call(&project, "artifact_upload_status", &start)
            .is_err()
    );
    Ok(())
}

#[test]
fn an_aborted_upload_from_a_subdirectory_is_discarded() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("project")?;
    let sub = std::path::Path::new(&project).join("src/deep");
    fs::create_dir_all(&sub)?;
    let project = project.trim();
    let sub = sub.to_str().unwrap();
    let receipt = ledger.native_call(
        project,
        "artifact_upload_begin",
        &json!({"name":"partial","filename":"file"}),
    )?;
    let id = string(&receipt, "upload")?;
    ledger.upload_chunk(sub, id, 0, b"data")?;
    let base = ledger.base(project)?;
    assert_eq!(Files::stage_size(&base, id)?, Some(4));
    ledger.discard_unfinished_upload(sub, id)?;
    assert_eq!(Files::stage_size(&base, id)?, None);
    ledger.read_native(project, |db| {
        let rows: i64 = db.query_row(
            "SELECT count(*) FROM artifact_uploads WHERE upload=?",
            [id],
            |r| r.get(0),
        )?;
        assert_eq!(rows, 0);
        Ok(())
    })?;
    Ok(())
}

#[test]
fn archive_blocks_new_attachment_mutations_but_allows_final_receipt_replay() -> Result<()> {
    let (_tmp, l, p) = registered_project("p")?;
    let call = |tool: &str, args: Value| l.native_call(p.trim(), tool, &args);
    let task = call(
        "task_add",
        json!({"type":"task","title":"Test","desc":"Test scope","author":{"kind":"agent","agent":"review","session":"fixture"}}),
    )?;
    let owner = &task["id"];
    let initial = call(
        "artifact_link",
        json!({"author":{"kind":"owner"},"task":owner,"name":"source","location":"external"}),
    )?;
    let mut uploads = Vec::new();
    for name in ["done", "pending"] {
        uploads.push(call(
            "artifact_upload_begin",
            json!({"task":owner,"name":name,"filename":"proof"}),
        )?);
    }
    let finish = |n: usize| json!({"author":{"kind":"owner"},"upload":uploads[n]["upload"],"size":0,"sha256":crate::records::digest(b"")});
    let published = call("artifact_upload_finish", finish(0))?;
    call(
        "task_archive",
        json!({"task":owner,"archive_disposition":"completed","reason":"Verified acceptance","author":{"kind":"owner"}}),
    )?;
    for (tool, args) in [
        (
            "artifact_link",
            json!({"author":{"kind":"owner"},"task":owner,"name":"late","location":"other"}),
        ),
        (
            "artifact_upload_begin",
            json!({"task":owner,"name":"late","filename":"report"}),
        ),
        (
            "artifact_remove",
            json!({"author":{"kind":"owner"},"task":owner,"name":"source","if_revision":initial["revision"]}),
        ),
        ("artifact_upload_finish", finish(1)),
    ] {
        assert!(
            call(tool, args).is_err(),
            "{tool} changed an archived owner"
        );
    }
    assert_eq!(call("artifact_upload_finish", finish(0))?, published);
    Ok(())
}

#[test]
fn empty_inline_add_replays_once_and_rejects_changed_bytes() -> Result<()> {
    let (_tmp, ledger, id) = registered_project("project")?;
    let add = |data: &str| {
        ledger.native_call(
            id.trim(),
            "artifact_add",
            &json!({"name":"empty","bytes_base64":data,"request_key":"empty","author":{"kind":"owner"}}),
        )
    };
    let first = add("")?;
    assert_eq!(first["size"], 0);
    assert_eq!(add("")?, first);
    let error = crate::error::OriError::classify(add("YQ==").unwrap_err());
    assert_eq!(error.code, crate::error::ErrorCode::Conflict);
    let info = ledger.native_call(
        id.trim(),
        "artifact_show",
        &json!({"name":"empty","versions":true}),
    )?;
    assert_eq!(info["versions"].as_array().unwrap().len(), 1);
    Ok(())
}

#[test]
fn artifact_file_input_streams_and_replays_pinned_digest() -> Result<()> {
    let (tmp, ledger, id) = registered_project("project")?;
    let project = std::path::PathBuf::from(&id);
    let root = tmp.path().canonicalize()?;
    let add = |args: &Value| ledger.native_call(id.trim(), "artifact_add", args);
    let file = project.join("proof.bin");
    let bytes = vec![42; CHUNK + 1];
    fs::write(&file, &bytes)?;
    let mut args = json!({"file":file,"request_key":"proof", "author":{"kind":"owner"}});
    let result = add(&args)?;
    assert_eq!(result["name"], "proof.bin");
    assert_eq!(result["sha256"], crate::records::digest(&bytes));
    assert_eq!(add(&args)?, result);
    fs::write(&file, b"changed")?;
    assert!(add(&args).is_err());
    let info = ledger.native_call(
        id.trim(),
        "artifact_show",
        &json!({"name":"proof.bin","versions":true}),
    )?;
    assert_eq!(info["versions"].as_array().unwrap().len(), 1);
    fs::remove_file(&file)?;
    assert_eq!(
        crate::error::OriError::classify(add(&args).unwrap_err()).code,
        crate::error::ErrorCode::NotFound
    );
    args["sha256"] = result["sha256"].clone();
    assert_eq!(add(&args)?, result);
    args["name"] = json!("other");
    assert!(add(&args).is_err());
    let outside = root.join("outside");
    fs::write(&outside, b"x")?;
    symlink(&outside, &file)?;
    symlink(&root, project.join("alias"))?;
    for path in [
        outside,
        file,
        project.join("alias/outside"),
        project.join("../outside"),
        project.join(".ori/ledger.db"),
        project,
    ] {
        assert!(add(&json!({"file":path,"author":{"kind":"owner"}})).is_err());
    }
    Ok(())
}

#[test]
fn artifact_file_input_extra_roots_exclude_other_ledgers() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let ledger =
        Ledger::open(root.join("home"))?.with_artifact_roots(vec![tmp.path().to_owned()])?;
    let project = root.join("project");
    let other = root.join("other");
    fs::create_dir(&project)?;
    fs::create_dir(&other)?;
    let id = ledger.register(project.to_str().unwrap())?;
    ledger.register(other.to_str().unwrap())?;
    let add = |path| {
        ledger.native_call(
            &id,
            "artifact_add",
            &json!({"file":path,"author":{"kind":"owner"}}),
        )
    };
    assert!(add(other.join(".ori/ledger.db")).is_err());
    let empty = other.join("empty");
    fs::write(&empty, b"")?;
    assert_eq!(add(empty)?["size"], 0);
    Ok(())
}

#[test]
fn artifact_file_input_excludes_protected_directory_identities() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let ledger = Ledger::open(root.join("home"))?.with_artifact_roots(vec![root.clone()])?;
    let project = root.join("project");
    let other = root.join("other");
    fs::create_dir(&project)?;
    fs::create_dir(&other)?;
    let id = ledger.register(project.to_str().unwrap())?;
    ledger.register(other.to_str().unwrap())?;
    let add = |file| {
        ledger.native_call(
            &id,
            "artifact_add",
            &json!({"file":file,"author":{"kind":"owner"}}),
        )
    };
    let private = root.join("home/private");
    fs::write(&private, b"private")?;
    let alias = root.join("HOME/private");
    if alias.exists() {
        assert!(add(alias).is_err(), "case alias exposed the home directory");
    }
    let relocated = root.join("relocated");
    fs::rename(other.join(".ori"), &relocated)?;
    let error = crate::error::OriError::classify(add(relocated.join("ledger.meta")).unwrap_err());
    assert_eq!(error.code, crate::error::ErrorCode::InvalidArgument);
    assert_eq!(error.message, "artifact source is inside ledger data");
    Ok(())
}

#[test]
fn sized_scan_stops_when_the_source_grows() {
    let mut input = std::io::Cursor::new(vec![0; 4 * CHUNK]);
    let size = CHUNK as u64;
    let result = files::scan_sized(&mut input, size, |_, _| Ok(()));
    assert!(
        input.position() <= size + 1,
        "read {} bytes",
        input.position()
    );
    assert_eq!(
        result.unwrap_err().to_string(),
        "conflict: artifact source changed during upload"
    );
}

#[test]
fn sized_scan_rejects_a_shortened_source() {
    let mut input = std::io::Cursor::new(vec![0; CHUNK - 1]);
    let result = files::scan_sized(&mut input, CHUNK as u64, |_, _| Ok(()));
    assert_eq!(
        result.unwrap_err().to_string(),
        "conflict: artifact source changed during upload"
    );
}

struct ResizedAdd {
    result: Result<Value>,
    bytes_read: u64,
    revisions: u64,
    uploads: u64,
    storage_created: bool,
}

fn add_resized_source(step: SourceStep, size: u64, resized: u64) -> Result<ResizedAdd> {
    add_changed_source(step, size, move |path| {
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .unwrap()
            .set_len(resized)
            .unwrap();
    })
}

/// Adds a zero-filled file of `size` bytes, running `change` on its path at `step`.
fn add_changed_source(
    step: SourceStep,
    size: u64,
    change: impl FnOnce(&std::path::Path) + Send + 'static,
) -> Result<ResizedAdd> {
    let (_tmp, ledger, id) = registered_project("project")?;
    let project = std::path::Path::new(&id);
    let file = project.join("proof");
    fs::File::create(&file)?.set_len(size)?;
    let (opened, source) = mpsc::channel();
    let path = file.clone();
    *ledger.source_change.lock().unwrap() = Some(SourceChange {
        step,
        apply: Box::new(move |source| {
            // The duplicate shares the file offset, which counts the bytes the operation reads.
            opened.send(source.try_clone().unwrap()).unwrap();
            change(&path);
        }),
    });
    let args = json!({"file":file,"author":{"kind":"owner"}});
    let result = ledger.native_call(&id, "artifact_add", &args);
    let bytes_read = source.try_recv()?.stream_position()?;
    let (revisions, uploads) = ledger.read_native(&id, |db| {
        Ok(db.query_row(
            "SELECT (SELECT count(*) FROM artifact_versions),(SELECT count(*) FROM artifact_uploads)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?)
    })?;
    Ok(ResizedAdd {
        result,
        bytes_read,
        revisions,
        uploads,
        storage_created: project.join(".ori/storage").exists(),
    })
}

#[test]
fn artifact_file_input_scan_is_bounded_by_the_opened_size() -> Result<()> {
    const SIZE: u64 = CHUNK as u64;
    for (resized, expected_read) in [(4 * SIZE, SIZE + 1), (SIZE - 1, SIZE - 1)] {
        let add = add_resized_source(SourceStep::Sized, SIZE, resized)?;
        assert_eq!(add.bytes_read, expected_read, "resized to {resized}");
        assert_eq!(
            add.result.unwrap_err().to_string(),
            "conflict: artifact source changed during upload"
        );
        assert_eq!((add.revisions, add.uploads), (0, 0));
        assert!(!add.storage_created);
    }
    Ok(())
}

#[test]
fn artifact_file_input_takes_the_size_from_the_opened_file() -> Result<()> {
    const SIZE: u64 = CHUNK as u64;
    let add = add_resized_source(SourceStep::Opened, SIZE, 2 * SIZE)?;
    assert_eq!(add.result?["size"], 2 * SIZE);
    assert_eq!(add.revisions, 1);
    assert!(add.storage_created);
    Ok(())
}

#[test]
fn artifact_file_input_ignores_a_file_renamed_over_the_opened_one() -> Result<()> {
    const SIZE: u64 = CHUNK as u64;
    let add = add_changed_source(SourceStep::Opened, SIZE, |path| {
        let other = path.with_extension("other");
        fs::write(&other, vec![1; 2 * CHUNK]).unwrap();
        fs::rename(other, path).unwrap();
    })?;
    let stored = add.result?;
    assert_eq!(stored["size"], SIZE);
    assert_eq!(stored["sha256"], crate::records::digest(&[0; CHUNK]));
    assert_eq!(add.revisions, 1);
    assert!(add.storage_created);
    Ok(())
}

#[test]
fn import_stage_stops_past_the_declared_size() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let base = tmp.path().canonicalize()?;
    let objects = super::import::ImportFiles::open(&base)?;
    let mut input = std::io::Cursor::new(vec![0; 4 * CHUNK]);
    let size = CHUNK as u64;
    let digest = crate::records::digest(&[0; CHUNK]);
    let result = objects.stage("object", "proof", size, &digest, &mut input, &base);
    assert!(
        input.position() <= size + 1,
        "read {} bytes",
        input.position()
    );
    assert_eq!(
        result.err().unwrap().to_string(),
        "source size or digest mismatch: proof"
    );
    Ok(())
}

#[test]
fn artifact_file_input_changed_chunk_does_not_poison_keyed_retry() -> Result<()> {
    for offset in [CHUNK, CHUNK + 1] {
        retry_changed_source(offset)?;
    }
    Ok(())
}

fn retry_changed_source(offset: usize) -> Result<()> {
    let (_tmp, ledger, id) = registered_project("project")?;
    let project = std::path::Path::new(&id);
    let file = project.join("proof");
    let bytes = vec![7; CHUNK + 1];
    fs::write(&file, &bytes)?;
    // Overwrite the last byte or append one between scan and streaming.
    let base = project.join(".ori");
    let writer = ledger
        .writers
        .writer(&base, &ledger.writers.generation(&base))?;
    {
        let db = writer.lock().unwrap();
        let source = file.clone();
        db.create_scalar_function(
            "change_source",
            0,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8,
            move |_| {
                use std::os::unix::fs::FileExt;
                fs::OpenOptions::new()
                    .write(true)
                    .open(&source)
                    .unwrap()
                    .write_all_at(&[8], offset as u64)
                    .unwrap();
                Ok(0)
            },
        )?;
        db.execute_batch("CREATE TEMP TRIGGER change_source AFTER INSERT ON artifact_uploads BEGIN SELECT change_source(); END;")?;
    }
    let private = json!({"file":file,"author":{"kind":"owner"}});
    let error = ledger
        .native_call(&id, "artifact_add", &private)
        .unwrap_err();
    assert!(error.to_string().contains("source changed"));
    assert_eq!(
        writer
            .lock()
            .unwrap()
            .query_row("SELECT count(*) FROM artifact_uploads", [], |r| r
                .get::<_, usize>(0))?,
        0
    );
    assert!(Files::staged(&base)?.is_empty());
    fs::write(&file, &bytes)?;
    let args = json!({"file":file,"request_key":"proof", "author":{"kind":"owner"}});
    assert!(ledger.native_call(&id, "artifact_add", &args).is_err());
    writer
        .lock()
        .unwrap()
        .execute_batch("DROP TRIGGER change_source")?;
    fs::write(&file, &bytes)?;
    let result = ledger.native_call(&id, "artifact_add", &args)?;
    assert_eq!(result["sha256"], crate::records::digest(&bytes));
    Ok(())
}

fn artifact_source_error(
    source: &str,
    prepare: impl FnOnce(&std::path::Path) -> Result<()>,
) -> Result<crate::error::OriError> {
    let (_tmp, ledger, id) = registered_project("project")?;
    let project = std::path::Path::new(&id);
    prepare(project)?;
    let args = json!({"file":project.join(source),"author":{"kind":"owner"}});
    let error = ledger.native_call(&id, "artifact_add", &args).unwrap_err();
    Ok(crate::error::OriError::classify(error))
}

#[test]
fn artifact_source_missing() -> Result<()> {
    let error = artifact_source_error("missing", |_| Ok(()))?;
    assert_eq!(error.code, crate::error::ErrorCode::NotFound);
    Ok(())
}

#[test]
fn artifact_source_directory() -> Result<()> {
    let error = artifact_source_error("dir", |project| Ok(fs::create_dir(project.join("dir"))?))?;
    assert_eq!(
        error.code,
        crate::error::ErrorCode::InvalidArgument,
        "{}",
        error.message
    );
    assert!(error.message.contains("regular file"));
    Ok(())
}

#[test]
fn artifact_source_symlink_component() -> Result<()> {
    let error = artifact_source_error("alias/proof", |project| {
        fs::write(project.join("proof"), b"x")?;
        Ok(symlink(project, project.join("alias"))?)
    })?;
    assert_eq!(
        error.code,
        crate::error::ErrorCode::InvalidArgument,
        "{}",
        error.message
    );
    assert!(error.message.contains("symlink"));
    Ok(())
}

#[test]
fn artifact_source_fifo() -> Result<()> {
    use std::time::Duration;
    const TIMEOUT: Duration = Duration::from_secs(5);
    let (_tmp, ledger, project) = registered_project("project")?;
    let fifo = std::path::Path::new(&project).join("pipe");
    let path = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes())?;
    // SAFETY: path is a live, NUL-terminated pathname.
    if unsafe { libc::mkfifo(path.as_ptr(), libc::S_IRUSR | libc::S_IWUSR) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let args = json!({"file":fifo,"author":{"kind":"owner"}});
    let (send, recv) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        send.send(ledger.native_call(&project, "artifact_add", &args))
            .unwrap();
    });
    let result = recv.recv_timeout(TIMEOUT);
    let released = if result.is_err() {
        use std::os::unix::fs::OpenOptionsExt;
        // Release a blocking open before joining the reader on regression.
        fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&fifo)
            .map(drop)
    } else {
        Ok(())
    };
    worker.join().unwrap();
    released?;
    let error = crate::error::OriError::classify(result?.unwrap_err());
    assert_eq!(
        error.code,
        crate::error::ErrorCode::InvalidArgument,
        "{}",
        error.message
    );
    assert!(error.message.contains("regular file"));
    Ok(())
}

#[test]
fn artifact_source_permission_denied() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    // SAFETY: geteuid takes no arguments. Root can read files with mode 000.
    if unsafe { libc::geteuid() } == 0 {
        return Ok(());
    }
    let error = artifact_source_error("private", |project| {
        let path = project.join("private");
        fs::write(&path, b"x")?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000))?;
        Ok(())
    })?;
    assert_eq!(
        error.code,
        crate::error::ErrorCode::InvalidArgument,
        "{}",
        error.message
    );
    assert!(error.message.contains("permission denied"));
    Ok(())
}

#[test]
fn artifact_source_symlink_file() -> Result<()> {
    let error = artifact_source_error("alias", |project| {
        fs::write(project.join("proof"), b"x")?;
        Ok(symlink("proof", project.join("alias"))?)
    })?;
    assert_eq!(
        error.code,
        crate::error::ErrorCode::InvalidArgument,
        "{}",
        error.message
    );
    assert!(error.message.contains("symlink"));
    Ok(())
}

#[test]
fn artifact_source_name_too_long() -> Result<()> {
    const OVER_NAME_MAX: usize = 300;
    let error = artifact_source_error(&"n".repeat(OVER_NAME_MAX), |_| Ok(()))?;
    assert_eq!(
        error.code,
        crate::error::ErrorCode::InvalidArgument,
        "{}",
        error.message
    );
    assert!(error.message.contains("too long"), "{}", error.message);
    Ok(())
}
