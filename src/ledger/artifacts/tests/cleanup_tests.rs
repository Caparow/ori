use super::*;
use crate::ledger::{
    artifacts::cleanup::{branch, files, rename},
    database,
};
use std::sync::Arc;

#[test]
fn retry_after_unlink_preserves_another_upload_and_clears_the_queue() -> Result<()> {
    let (_tmp, l, p) = registered_project("project")?;
    let old = store(&l, &p, "old", "data")?;
    let start = l.native_call(
        &p,
        "artifact_upload_begin",
        &json!({"name":"fresh","filename":"data"}),
    )?;
    let handle = string(&start, "upload")?;
    l.write_native(&p, |db| files(db, &json!({"items":[item(&old)]}), true))?;
    fs::remove_file(old["path"].as_str().unwrap())?;
    let ready = std::sync::Barrier::new(3);
    std::thread::scope(|scope| -> Result<()> {
        let send = || {
            ready.wait();
            l.upload_chunk(&p, handle, 0, b"new")
        };
        let first = scope.spawn(send);
        let replay = scope.spawn(send);
        ready.wait();
        l.drain_artifacts(&p);
        first.join().unwrap()?;
        replay.join().unwrap()?;
        Ok(())
    })?;
    assert!(!l.drain_artifacts(&p));
    assert!(!l.read_native(&p, database::pending_reclamation)?);
    l.native_call(
        &p,
        "artifact_upload_finish",
        &json!({"upload":handle,"size":3,
        "sha256":crate::records::digest(b"new"),"author":{"kind":"owner"}}),
    )?;
    let read = l.native_call(&p, "artifact_read", &json!({"name":"fresh"}))?;
    assert_eq!(read["bytes_base64"], STANDARD.encode(b"new"));
    Ok(())
}

#[test]
fn startup_defers_cleanup_of_a_locked_project_until_registration() -> Result<()> {
    const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
    let (_tmp, ledger, project) = registered_project("project")?;
    let file = store(&ledger, &project, "file", "data")?;
    ledger.write_native(&project, |db| {
        files(db, &json!({"items":[item(&file)]}), true)
    })?;
    let cache = ledger.cache.clone();
    let directory = fs::File::open(ledger.base(&project)?)?;
    drop(ledger);
    directory.lock()?;
    let (send, recv) = mpsc::channel();
    let startup = std::thread::spawn(move || send.send(Ledger::open(cache)).unwrap());
    let result = recv.recv_timeout(TIMEOUT);
    drop(directory);
    startup.join().unwrap();
    let ledger = result.context("startup waited for a locked project")??;
    let object = Path::new(file["path"].as_str().unwrap());
    assert!(object.exists());
    ledger.register(&project)?;
    assert!(!object.exists());
    Ok(())
}

#[test]
fn restart_probes_a_same_root_replacement_before_admission() -> Result<()> {
    let (tmp, l, p) = registered_project("project")?;
    let file = store(&l, &p, "file", "data")?;
    l.write_native(&p, |db| files(db, &json!({"items":[item(&file)]}), true))?;
    let cache = l.cache.clone();
    let base = l.base(&p)?;
    drop(l);
    let db = base.join("ledger.db");
    let checkpoint = Connection::open(&db)?;
    checkpoint.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
        assert_eq!(r.get::<_, i64>(0)?, 0);
        Ok(())
    })?;
    drop(checkpoint);
    let previous = tmp.path().join("previous");
    fs::rename(&db, &previous)?;
    fs::copy(&previous, &db)?;
    assert_ne!(db.metadata()?.ino(), previous.metadata()?.ino());
    let object = Path::new(file["path"].as_str().unwrap());
    assert!(object.exists());
    let l = Ledger::open(cache)?;
    assert!(!object.exists());
    assert!(!l.read_native(&p, database::pending_reclamation)?);
    Ok(())
}

#[test]
fn registration_retries_contended_cleanup_after_name_reuse() -> Result<()> {
    let (_tmp, l, p) = registered_project("project")?;
    let old = store(&l, &p, "report", "data")?;
    let publication = Files::open(&l.base(&p)?, false)?;
    publication.root.lock_shared()?;
    l.write_native(&p, |db| files(db, &json!({"items":[item(&old)]}), true))?;
    assert!(l.drain_artifacts(&p));
    drop(publication);
    let new = store(&l, &p, "report", "data")?;
    assert_ne!(new["revision"], old["revision"]);
    assert_eq!(new["storage_key"], old["storage_key"]);
    assert!(l.read_native(&p, database::pending_reclamation)?);
    l.register(&p)?;
    assert!(!l.read_native(&p, database::pending_reclamation)?);
    let read = l.native_call(&p, "artifact_read", &json!({"name":"report"}))?;
    assert_eq!(read["bytes_base64"], "YQ==");
    Ok(())
}

#[test]
fn transfer_protects_a_destination_key_until_the_binding_commits() -> Result<()> {
    let (tmp, l, p) = registered_project("source")?;
    let path = tmp.path().join("destination");
    fs::create_dir(&path)?;
    let dest = l.register(path.to_str().unwrap())?;
    let old = store(&l, &dest, "old", "data")?;
    let author = json!({"kind":"owner"});
    let task = l.native_call(
        &p,
        "task_add",
        &json!({"type":"task","title":"Report","author":author}),
    )?["id"]
        .take();
    l.native_call(
        &p,
        "artifact_add",
        &json!({"name":"new","filename":"data","bytes_base64":"YQ==","task":task,"author":author}),
    )?;
    *l.after_copy.lock().unwrap() = Some(Box::new(move |l, dest| {
        l.write_native(dest, |db| files(db, &json!({"items":[item(&old)]}), true))?;
        assert!(l.drain_artifacts(dest));
        Ok(())
    }));
    let moved = l.native_call(
        &p,
        "task_move",
        &json!({"task":task,"to_project":dest,"author":author}),
    )?;
    assert!(l.after_copy.lock().unwrap().is_none());
    assert!(!l.drain_artifacts(&dest));
    let read = l.native_call(
        &dest,
        "artifact_read",
        &json!({"name":"new","task":moved["id"]}),
    )?;
    assert_eq!(read["bytes_base64"], "YQ==");
    Ok(())
}

#[test]
fn rename_batch_guards_each_destination_and_preserves_linked_pins() -> Result<()> {
    let (_tmp, l, p) = registered_project("project")?;
    let author = json!({"kind":"owner"});
    let task = l.native_call(
        &p,
        "task_add",
        &json!({"type":"task","title":"Test","author":author}),
    )?["id"]
        .take();
    let mut requests = vec![];
    let mut originals = vec![];
    for (name, location, new_name) in [
        ("notes", "notes.txt", "renamed"),
        ("website", "https://example.org/", "source"),
    ] {
        let file = l.native_call(
            &p,
            "artifact_link",
            &json!({"task":task,"name":name,"location":location,"author":author}),
        )?;
        let mut request = item(&file);
        request["new_name"] = new_name.into();
        requests.push(request);
        originals.push(file);
    }
    l.native_call(
        &p,
        "task_log",
        &json!({"task":task,"text":"Attachment","artifact":"notes","author":author}),
    )?;
    let replace = |batch: &[Value]| {
        l.write_native(&p, |db| {
            rename(db, &p, &json!({"items":batch,"author":author}))
        })
    };
    let generation = l.read_native(&p, database::project_generation)?;
    for (field, invalid) in [
        ("name", json!("notes")),
        ("new_name", json!("notes")),
        ("new_name", json!("renamed")),
        ("if_revision", json!(0)),
    ] {
        let mut batch = requests.clone();
        batch[1][field] = invalid;
        assert!(replace(&batch).is_err());
        assert_eq!(l.read_native(&p, database::project_generation)?, generation);
    }
    let upload = l.native_call(
        &p,
        "artifact_upload_begin",
        &json!({"task":task,"name":"source"}),
    )?;
    assert!(
        replace(&requests)
            .unwrap_err()
            .to_string()
            .contains("pending")
    );
    l.discard_unfinished_upload(&p, string(&upload, "upload")?)?;
    assert_eq!(replace(&requests)?, 2);
    for (request, original) in requests.iter().zip(&originals) {
        let show = l.native_call(
            &p,
            "artifact_show",
            &json!({"task":task,"name":request["new_name"]}),
        )?;
        assert_eq!(show["path"], original["path"]);
        assert_eq!(show["source"], "linked");
        let pinned = l.native_call(
            &p,
            "artifact_show",
            &json!({"task":task,"name":request["name"],"revision":request["if_revision"]}),
        )?;
        assert_eq!(pinned["location"], original["location"]);
    }
    let pinned = json!({"items":[item(&originals[0])]});
    assert!(
        l.read_native(&p, |db| files(db, &pinned, false))
            .unwrap_err()
            .to_string()
            .contains("pinned")
    );
    Ok(())
}

fn store(ledger: &Ledger, project: &str, name: &str, filename: &str) -> Result<Value> {
    ledger.native_call(
        project,
        "artifact_add",
        &json!({
            "name":name,"filename":filename,"bytes_base64":"YQ==","author":{"kind":"owner"}
        }),
    )
}

fn item(file: &Value) -> Value {
    let mut item = json!({"name":file["name"],"if_revision":file["revision"]});
    if let Some(task) = file.get("task_id") {
        item["task"] = task.clone();
    }
    item
}

#[test]
fn prune_preserves_current_and_pinned_versions_and_releases_multiple_chunks() -> Result<()> {
    let (_tmp, l, p) = registered_project("project")?;
    let author = json!({"kind":"owner"});
    let call = |tool, args: Value| l.native_call(&p, tool, &args);
    let task = call(
        "task_add",
        json!({"type":"task","title":"Test","author":author}),
    )?["id"]
        .take();
    let source = Path::new(&p).join("report");
    let mut versions = Vec::new();
    let mut args = json!({"name":"report","task":task,"file":source,"author":author});
    for byte in [1, 2, 3] {
        fs::write(&source, vec![byte; 2 * CHUNK + 1])?;
        let file = call("artifact_add", args.clone())?;
        args["if_revision"] = file["revision"].clone();
        versions.push(file);
    }
    call(
        "task_log",
        json!({"task":task,"text":"Initial result","artifact":"report","artifact_revision":versions[0]["revision"],"author":author}),
    )?;
    let other = store(&l, &p, "report", "other")?;
    let mut request = json!({"items":[item(&versions[2]),item(&other)]});
    let preview = |request: &Value| l.read_native(&p, |db| files(db, request, false));
    let apply = |request: &Value| l.write_native(&p, |db| files(db, request, true));
    assert!(
        preview(&request)
            .unwrap_err()
            .to_string()
            .contains("pinned")
    );
    assert!(apply(&request).is_err());
    request["keep_current"] = true.into();
    assert_eq!(preview(&request)?, (1, 1));
    assert_eq!(apply(&request)?, (1, 1));
    let generation = l.read_native(&p, database::project_generation)?;
    let path = |i: usize| Path::new(versions[i]["path"].as_str().unwrap());
    assert!(path(1).exists());
    assert!(!l.drain_artifacts(&p));
    assert!(!path(1).exists());
    assert!(source.exists());
    assert_eq!(preview(&request)?, (0, 0));
    assert!(apply(&request).is_err());
    assert_eq!(l.read_native(&p, database::project_generation)?, generation);
    let show = call(
        "artifact_show",
        json!({"name":"report","task":task,"versions":true}),
    )?;
    assert_eq!(show["versions"].as_array().unwrap().len(), 2);
    assert_eq!(show["revision"], versions[2]["revision"]);
    for i in [0, 2] {
        let read = call(
            "artifact_read",
            json!({"name":"report","task":task,
            "revision":versions[i]["revision"],"offset":2*CHUNK,"length":1}),
        )?;
        assert_eq!(read["bytes_base64"], STANDARD.encode([i as u8 + 1]));
    }
    l.read_native(&p, |db| {
        for (i, version) in versions.iter().enumerate() {
            let (chunks, uploads): (i64, i64) = db.query_row(
                "SELECT (SELECT count(*) FROM artifact_hashes WHERE digest=?),
                 (SELECT count(*) FROM artifact_uploads WHERE finished=?)",
                params![version["sha256"].as_str(), version["revision"].as_i64()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            assert_eq!((chunks, uploads), if i == 1 { (0, 0) } else { (3, 1) });
        }
        Ok(())
    })
}

#[test]
fn rename_retains_bytes_for_shared_keys_and_filesystem_aliases() -> Result<()> {
    let (_tmp, l, p) = registered_project("project")?;
    let original = store(&l, &p, "old", "Café")?;
    let alias = store(&l, &p, "alias", "cafe\u{301}")?;
    let same = store(&l, &p, "same", "Café")?;
    let other = store(&l, &p, "other", "other")?;
    let mut target = item(&original);
    let change = |target: &Value| {
        l.write_native(&p, |db| {
            rename(db, &p, &json!({"items":[target],"author":{"kind":"owner"}}))
        })
    };
    target["new_name"] = "alias".into();
    assert!(change(&target).is_err());
    target["new_name"] = "new".into();
    assert_eq!(change(&target)?, 1);
    let show = |name: &str| l.native_call(&p, "artifact_show", &json!({"name":name}));
    let renamed = show("new")?;
    assert_eq!(renamed["storage_key"], original["storage_key"]);
    assert!(show("old").is_err());
    let mut back = item(&renamed);
    back["new_name"] = "old".into();
    assert!(change(&back).is_err());
    for (deleted, retained) in [
        (&original, &renamed),
        (&same, &renamed),
        (&renamed, &alias),
        (&alias, &other),
        (&other, &Value::Null),
    ] {
        let args = json!({"items":[item(deleted)]});
        assert_eq!(l.write_native(&p, |db| files(db, &args, true))?, (1, 1));
        assert!(!l.drain_artifacts(&p));
        if !retained.is_null() {
            let read = l.native_call(&p, "artifact_read", &json!({"name":retained["name"]}))?;
            assert_eq!(read["bytes_base64"], "YQ==");
        }
    }
    for f in [original, alias, other] {
        assert!(!Path::new(f["path"].as_str().unwrap()).exists());
    }
    l.read_native(&p, |db| {
        assert_eq!(
            db.query_row("SELECT count(*) FROM artifact_hashes", [], |r| r
                .get::<_, i64>(0))?,
            0
        );
        Ok(())
    })
}

#[test]
fn interrupted_cleanup_retries_after_restart_without_following_symlinks() -> Result<()> {
    let (tmp, l, p) = registered_project("project")?;
    let original = store(&l, &p, "old", "file")?;
    let path = Path::new(original["path"].as_str().unwrap());
    let backup = tmp.path().join("backup");
    let args = json!({"items":[item(&original)]});
    let failed: Result<()> = l.write_native(&p, |db| {
        files(db, &args, true)?;
        bail!("rollback")
    });
    assert!(failed.is_err());
    assert!(!l.drain_artifacts(&p));
    assert!(path.exists());
    l.write_native(&p, |db| files(db, &args, true))?;
    let generation = l.read_native(&p, database::project_generation)?;
    fs::rename(path, &backup)?;
    symlink(&backup, path)?;
    assert!(l.drain_artifacts(&p));
    assert!(path.is_symlink());
    assert_eq!(fs::read(&backup)?, b"a");
    fs::remove_file(path)?;
    fs::copy(&backup, path)?;
    let cache = l.cache.clone();
    drop(l);
    let l = Ledger::open(cache)?;
    assert!(!path.exists());
    assert_eq!(fs::read(&backup)?, b"a");
    assert_eq!(l.read_native(&p, database::project_generation)?, generation);
    assert!(!l.drain_artifacts(&p));
    Ok(())
}

#[test]
fn freeze_protects_hashes_and_bytes_before_binding() -> Result<()> {
    let (_tmp, ledger, p) = registered_project("project")?;
    let l = Arc::new(ledger);
    let old = store(&l, &p, "old", "data")?;
    let project = p.clone();
    let writer = l.clone();
    *l.source_change.lock().unwrap() = Some(SourceChange {
        step: SourceStep::Indexed,
        apply: Box::new(move |_| {
            writer
                .write_native(&project, |db| {
                    files(db, &json!({"items":[item(&old)]}), true)
                })
                .unwrap();
            assert!(writer.drain_artifacts(&project));
        }),
    });
    store(&l, &p, "new", "data")?;
    assert!(l.source_change.lock().unwrap().is_none());
    assert!(!l.drain_artifacts(&p));
    let read = l.native_call(&p, "artifact_read", &json!({"name":"new"}))?;
    assert_eq!(read["bytes_base64"], "YQ==");
    Ok(())
}

#[test]
fn branch_protects_pending_uploads_even_without_an_existing_file() -> Result<()> {
    let (_tmp, l, p) = registered_project("project")?;
    let task = l.native_call(
        &p,
        "task_add",
        &json!({"type":"task","title":"Test","author":{"kind":"owner"}}),
    )?["id"]
        .take();
    let upload = l.native_call(
        &p,
        "artifact_upload_begin",
        &json!({"name":"first","task":task}),
    )?;
    let id = string(&upload, "upload")?;
    l.upload_chunk(&p, id, 0, b"partial")?;
    let preview = || {
        l.read_native(&p, |db| {
            db.execute(
                "CREATE TEMP TABLE moving_nodes AS SELECT owner AS id FROM task_ids",
                [],
            )?;
            let counts = branch(db, false)?;
            db.execute("DROP TABLE temp.moving_nodes", [])?;
            Ok(counts)
        })
    };
    assert!(preview().unwrap_err().to_string().contains("pending"));
    assert_eq!(Files::stage_size(&l.base(&p)?, id)?, Some(7));
    l.discard_unfinished_upload(&p, id)?;
    assert_eq!(preview()?, (0, 0));
    Ok(())
}

#[test]
fn empty_queue_check_does_not_republish_stale_metadata_on_startup() -> Result<()> {
    let (_tmp, l, p) = registered_project("project")?;
    let base = l.base(&p)?;
    let cache = l.cache.clone();
    drop(l);
    let meta = base.join("ledger.meta");
    let mut stale: Value = serde_json::from_slice(&fs::read(&meta)?)?;
    stale["ori_version"] = "0.0.1".into();
    fs::write(&meta, stale.to_string())?;
    let l = Ledger::open(cache)?;
    assert_eq!(serde_json::from_slice::<Value>(&fs::read(&meta)?)?, stale);
    l.register(&p)?;
    assert_ne!(serde_json::from_slice::<Value>(&fs::read(&meta)?)?, stale);
    Ok(())
}

#[test]
fn moved_versions_keep_public_revisions_and_pins_in_current_and_retired_lists() -> Result<()> {
    let (tmp, l, src) = registered_project("project")?;
    let author = json!({"kind":"owner"});
    let task = l.native_call(
        &src,
        "task_add",
        &json!({"type":"task","title":"Test","author":author}),
    )?["id"]
        .take();
    let mut args = json!({"task":task,"name":"report","author":author});
    let mut revisions = Vec::new();
    for location in ["initial", "old", "current"] {
        args["location"] = location.into();
        args["if_revision"] = l.native_call(&src, "artifact_link", &args)?["revision"].take();
        revisions.push(args["if_revision"].clone());
    }
    l.native_call(
        &src,
        "task_log",
        &json!({"task":task,"text":"Pinned","artifact":"report",
        "artifact_revision":revisions[0],"author":author}),
    )?;
    let dest = tmp.path().join("destination");
    fs::create_dir(&dest)?;
    let dest = l.register(dest.to_str().unwrap())?;
    let call = |tool, args: &Value| l.native_call(&dest, tool, args);
    let moved = l.native_call(
        &src,
        "task_move",
        &json!({"task":task,"to_project":dest,"author":author}),
    )?["id"]
        .take();
    let mut selected = json!({"task":moved,"name":"report","if_revision":revisions[2]});
    let prune = json!({"items":[selected],"keep_current":true});
    assert_eq!(l.write_native(&dest, |db| files(db, &prune, true))?, (1, 1));
    selected["author"] = author.clone();
    call("artifact_remove", &selected)?;
    let direct = call("artifact_list", &json!({"retired":true,"direct":true}))?;
    assert_eq!(direct["items"], json!([]));
    let all = call("artifact_list", &json!({"retired":true}))?;
    let row = &all["items"][0];
    assert_eq!(row["task_id"], moved);
    assert_eq!(row["revision"], revisions[2]);
    assert_eq!(row["version_count"], 2);
    assert_eq!(row["author"], author);
    assert_eq!(
        call(
            "artifact_show",
            &json!({"task":moved,"name":"report","revision":revisions[0]})
        )?["revision"],
        revisions[0]
    );
    assert!(
        l.read_native(&dest, |db| files(db, &prune, false))
            .unwrap_err()
            .to_string()
            .contains("retired")
    );
    let remove = json!({"items":[item(row)]});
    assert!(
        l.read_native(&dest, |db| files(db, &remove, false))
            .unwrap_err()
            .to_string()
            .contains("pinned")
    );
    call(
        "artifact_link",
        &json!({"task":moved,"name":"report","location":"reopened","author":author}),
    )?;
    assert!(
        l.write_native(&dest, |db| files(db, &remove, true))
            .unwrap_err()
            .to_string()
            .contains("changed")
    );
    assert_eq!(
        call("artifact_list", &json!({"retired":true}))?["items"],
        json!([])
    );
    Ok(())
}

#[test]
fn viable_uploads_block_rename_and_delete_then_superseded_stages_are_reclaimed() -> Result<()> {
    let (tmp, l, p) = registered_project("project")?;
    let external = tmp.path().join("external");
    fs::write(&external, b"external")?;
    let base = l.base(&p)?;
    let mut args = json!({"name":"link","location":external,"author":{"kind":"owner"}});
    let link = l.native_call(&p, "artifact_link", &args)?;
    let begin = l.native_call(&p, "artifact_upload_begin", &item(&link))?;
    let handle = string(&begin, "upload")?;
    l.upload_chunk(&p, handle, 0, b"sample")?;
    let mut target = item(&link);
    let request = json!({"items":[target]});
    assert!(
        l.write_native(&p, |db| files(db, &request, true))
            .unwrap_err()
            .to_string()
            .contains("pending")
    );
    target["new_name"] = "destination".into();
    let rename_request = json!({"items":[target],"author":{"kind":"owner"}});
    assert!(
        l.write_native(&p, |db| rename(db, &p, &rename_request))
            .unwrap_err()
            .to_string()
            .contains("pending")
    );
    args["if_revision"] = link["revision"].clone();
    let replacement = l.write_native(&p, |db| call(db, &base, &p, "artifact_link", &args))?;
    let request = json!({"items":[item(&replacement)]});
    assert_eq!(l.write_native(&p, |db| files(db, &request, true))?, (1, 2));
    assert_eq!(Files::stage_size(&base, handle)?, Some(6));
    assert!(!l.drain_artifacts(&p));
    assert_eq!(Files::stage_size(&base, handle)?, None);
    assert_eq!(fs::read(external)?, b"external");
    Ok(())
}

#[test]
fn restart_upgrades_v2_data_and_recovers_cleanup_despite_an_unavailable_project() -> Result<()> {
    let (tmp, l, p) = registered_project("project")?;
    let unavailable = tmp.path().join("unavailable");
    fs::create_dir(&unavailable)?;
    l.register(unavailable.to_str().unwrap())?;
    let original = store(&l, &p, "report", "file")?;
    let generation = l.read_native(&p, database::project_generation)?;
    let base = l.base(&p)?;
    let cache = l.cache.clone();
    drop(l);
    fs::rename(&unavailable, tmp.path().join("missing"))?;
    let db = Connection::open(base.join("ledger.db"))?;
    db.execute_batch("DROP TABLE artifact_reclamation; DROP INDEX artifact_versions_stored; PRAGMA user_version=2")?;
    drop(db);
    let meta = base.join("ledger.meta");
    let mut old: Value = serde_json::from_slice(&fs::read(&meta)?)?;
    old["database_format"] = 2.into();
    fs::write(&meta, old.to_string())?;
    let l = Ledger::open(cache.clone())?;
    assert_eq!(l.read_native(&p, database::project_generation)?, generation);
    assert_eq!(
        l.native_call(&p, "artifact_read", &json!({"name":"report"}))?["bytes_base64"],
        "YQ=="
    );
    let request = json!({"items":[item(&original)]});
    l.write_native(&p, |db| files(db, &request, true))?;
    let path = Path::new(original["path"].as_str().unwrap());
    assert!(path.exists());
    drop(l);
    let _ledger = Ledger::open(cache)?;
    assert!(!path.exists());
    Ok(())
}
