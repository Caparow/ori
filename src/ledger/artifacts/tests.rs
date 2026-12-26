use super::*;
use crate::ledger::Ledger;
use std::{fs, os::unix::fs::symlink};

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
    verify_object(&base, &key, Some(6), &digest)?;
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
    assert!(verify_object(&base, &key, Some(size), &digest).is_err());
    fs::write(&path, &data[..CHUNK])?;
    assert_eq!(
        read(1).unwrap_err().to_string(),
        "integrity_error: managed length changed"
    );
    Ok(())
}

#[test]
fn cancellation_preserves_receipts_and_completed_uploads() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let project = root.join("project");
    fs::create_dir(&project)?;
    let ledger = Ledger::open(root.join("home"))?;
    let project = ledger.register(project.to_str().unwrap())?;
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
fn an_aborted_upload_from_a_subdirectory_is_discarded() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let project = root.join("project");
    let sub = project.join("src/deep");
    fs::create_dir_all(&sub)?;
    let ledger = Ledger::open(root.join("home"))?;
    let project = ledger.register(project.to_str().unwrap())?;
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
    let f = tempfile::tempdir()?;
    let path = f.path().join("p");
    std::fs::create_dir(&path)?;
    let l = Ledger::open(f.path().join("home"))?;
    let p = l.register(path.canonicalize()?.to_str().unwrap())?;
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
fn artifact_file_input_streams_and_replays_pinned_digest() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let project = root.join("project");
    fs::create_dir(&project)?;
    let ledger = Ledger::open(root.join("home"))?;
    let id = ledger.register(project.to_str().unwrap())?;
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
    assert!(
        add(relocated.join("ledger.meta")).is_err(),
        "renamed registered data directory was readable"
    );
    Ok(())
}

#[test]
fn artifact_file_input_changed_chunk_does_not_poison_keyed_retry() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let project = root.join("project");
    fs::create_dir(&project)?;
    let ledger = Ledger::open(root.join("home"))?;
    let id = ledger.register(project.to_str().unwrap())?;
    let file = project.join("proof");
    let bytes = vec![7; CHUNK + 1];
    fs::write(&file, &bytes)?;
    // Change the last byte of the pinned file between scan and streaming.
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
                    .write_all_at(&[8], CHUNK as u64)
                    .unwrap();
                Ok(0)
            },
        )?;
        db.execute_batch("CREATE TEMP TRIGGER change_source AFTER INSERT ON artifact_uploads BEGIN SELECT change_source(); END;")?;
    }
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
