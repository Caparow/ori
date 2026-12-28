use super::writer::{Progress, batch, retire, write_file};
use super::*;
use crate::ledger::Ledger;
use crate::search::Position;
use rusqlite::{Connection, params};
use serde_json::json;
use std::{
    fs,
    time::{Duration, Instant},
};

fn source_ledger() -> Result<(tempfile::TempDir, std::path::PathBuf, Ledger, String)> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let project = root.join("project");
    fs::create_dir(&project)?;
    let ledger = Ledger::open(root.join("home"))?;
    let p = ledger.register(project.to_str().unwrap())?;
    Ok((tmp, root, ledger, p))
}

fn add_task(store: &Ledger, project: &str, title: &str) -> Result<serde_json::Value> {
    store.native_call(
        project,
        "task_add",
        &json!({"type":"task","title":title,"author":{"kind":"owner"}}),
    )
}

fn index() -> Result<Connection> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(include_str!("sqlite/schema.sql"))?;
    semantic::install(&db)?;
    db.execute_batch(include_str!("sqlite/substrings.sql"))?;
    Ok(db)
}

fn snapshot(ledger: &Ledger, db: &mut Connection, project: &str) -> Result<Vec<String>> {
    db.execute(
        "INSERT OR IGNORE INTO projects(project) VALUES(?)",
        [project],
    )?;
    let max_batches = ledger.read_native(project, |source| {
        Ok(
            source.query_row("SELECT count(*) FROM corpus_changes", [], |r| {
                r.get::<_, usize>(0)
            })?,
        )
    })?;
    let mut batches = 0;
    while batch(ledger, db, project)? == Progress::More {
        batches += 1;
        assert!(
            batches <= max_batches,
            "{project} still indexing after {batches} batches"
        );
    }
    let sql="SELECT json_array(s.family,s.source_key,s.part,s.kind,s.revision,s.owner,s.byte_len,s.digest,s.disk_path,
        p.field,p.agent,p.session,p.history,p.artifact,p.storage,p.recorded_at,
        o.archived,o.assignee,o.blocking,o.severity,o.finding_status,o.decision_state,o.flow_state)
        FROM sources s JOIN search_parts p ON p.source_id=s.id LEFT JOIN search_owners o USING(project,owner)
        WHERE project=? ORDER BY s.family,s.source_key,s.part";
    Ok(db
        .prepare(sql)?
        .query_map([project], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

fn index_text(db: &mut Connection, reader: &mut reader::Reader<'_>) -> Result<()> {
    let limit = db.query_row(
        "SELECT coalesce(sum(1+2*byte_len/?),0) FROM sources WHERE state='indexing_text'",
        [files::INLINE],
        |row| row.get::<_, usize>(0),
    )?;
    let mut passages = 0;
    while files::index_passage(db, reader)? {
        passages += 1;
        assert!(
            passages <= limit,
            "text still indexing after {passages} passages"
        );
    }
    Ok(())
}

fn compare(ledger: &Ledger, db: &mut Connection, project: &str) -> Result<()> {
    assert_eq!(
        snapshot(ledger, db, project)?,
        snapshot(ledger, &mut index()?, project)?
    );
    Ok(())
}

#[test]
fn log_windows_verify_only_requested_blocks_and_index_embedded_nuls() -> Result<()> {
    let (_tmp, root, store, p) = source_ledger()?;
    let task = add_task(&store, &p, "Logs")?;
    let text = format!("padding\0{}δ witness", " ".repeat(files::INLINE - 9));
    store.native_call(
        &p,
        "task_log",
        &json!({"task":task["id"],"text":text,"author":{"kind":"owner"}}),
    )?;
    let mut db = index()?;
    snapshot(&store, &mut db, &p)?;
    let mut reader = reader::Reader::new(&store, &root);
    index_text(&mut db, &mut reader)?;
    let id = db.query_row(
        "SELECT id FROM sources WHERE part='log' AND state='ready'",
        [],
        |r| r.get(0),
    )?;
    let row = reader::Indexed::load(&db, id)?;
    let offsets = db
        .prepare("SELECT start_byte FROM passages WHERE source_id=? ORDER BY start_byte")?
        .query_map([id], |r| r.get::<_, usize>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    assert_eq!(offsets, [0, files::INLINE - 1]);
    let matches=db.prepare("SELECT p.start_byte FROM words JOIN passages p ON p.id=words.rowid WHERE words MATCH 'witness' AND p.source_id=?")?
        .query_map([id],|r|r.get::<_,usize>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    assert_eq!(matches, [files::INLINE - 1]);
    db.execute(
        "UPDATE log_blocks SET digest='' WHERE source_id=? AND start_byte=0",
        [id],
    )?;
    let last = reader.log_window(&db, &row, text.len() - 7, 7)?.unwrap();
    assert_eq!(last.bytes, b"witness");
    assert_eq!(last.task_id, task["id"]);
    assert!(
        reader
            .range(&db, &row, 0, 1)
            .unwrap_err()
            .is::<crate::search::StaleSource>()
    );
    Ok(())
}

#[test]
fn late_successful_extraction_cannot_reach_a_successor() -> Result<()> {
    let (_tmp, root, ledger, p) = source_ledger()?;
    let ledger = Arc::new(ledger);
    let project = std::path::Path::new(&p);
    let home = root.join("home");
    let task = add_task(&ledger, &p, "Late")?;
    let text = "late linked contents";
    fs::write(project.join("late.txt"), text)?;
    ledger.native_call(
        &p,
        "artifact_link",
        &json!({"author":{"kind":"owner"},"task":task["id"],"name":"late","location":"late.txt"}),
    )?;
    let mut db = index()?;
    snapshot(&ledger, &mut db, &p)?;
    let id = db.query_row("SELECT id FROM sources WHERE part='file'", [], |r| r.get(0))?;
    let source = Arc::downgrade(&(ledger.clone() as Arc<dyn SearchSource>));
    let engine = create(source.clone(), home.clone(), SearchOptions::default());
    engine.start_workers()?;
    let running = engine.running()?;
    let finished = running.finished.clone();
    let worker = WorkerSource {
        owner: Arc::downgrade(running.owner.as_ref().unwrap()),
        source,
    };
    let output = files::extract(
        &worker,
        reader::Indexed::load(&db, id)?.into(),
        &home.join("search/text"),
    );
    assert_eq!(output.result.state, "ready");
    assert_eq!(output.result.digest, crate::records::digest(text));
    assert!(output.result.staged.is_some());
    let cache = Connection::open(home.join("search/corpus.db"))?;
    let deadline = Instant::now() + Duration::from_secs(5);
    while !cache.query_row(
        "SELECT EXISTS(SELECT 1 FROM sources WHERE part='file' AND state='ready')",
        [],
        |r| r.get::<_, bool>(0),
    )? {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(5));
    }
    drop(cache);
    drop(engine);
    drop(ledger);
    let successor: Arc<dyn SearchSource> = Arc::new(Ledger::open(home.clone())?);
    let engine = create(Arc::downgrade(&successor), home, SearchOptions::default());
    engine.start_workers()?;
    let returned = finished
        .send(output)
        .expect_err("old receiver still open")
        .0;
    assert_eq!(
        returned.result.staged.unwrap().metadata()?.len(),
        text.len() as u64
    );
    Ok(())
}

#[test]
fn rejected_snapshot_publications_are_reclaimed_without_restart() -> Result<()> {
    let (_tmp, root, ledger, p) = source_ledger()?;
    let ledger = Arc::new(ledger);
    let project = std::path::Path::new(&p);
    let task = add_task(&ledger, &p, "Rejection")?;
    fs::write(project.join("link"), "contents")?;
    ledger.native_call(
        &p,
        "artifact_link",
        &json!({"author":{"kind":"owner"},"task":task["id"],"name":"link","location":"link"}),
    )?;
    let mut db = Connection::open(root.join("cache.db"))?;
    db.execute_batch(include_str!("sqlite/schema.sql"))?;
    db.execute_batch(include_str!("sqlite/substrings.sql"))?;
    snapshot(&ledger, &mut db, &p)?;
    let id = db.query_row("SELECT id FROM sources WHERE part='file'", [], |r| r.get(0))?;
    let owner = Arc::new(());
    let worker = WorkerSource {
        owner: Arc::downgrade(&owner),
        source: Arc::downgrade(&(ledger.clone() as Arc<dyn SearchSource>)),
    };
    let mut remaining = Vec::new();
    for aborted in [false, true] {
        let job = reader::Indexed::load(&db, id)?.into();
        let output = files::extract(&worker, job, &root);
        assert_eq!(output.result.state, "ready");
        let path = root.join(&output.result.spool);
        if aborted {
            db.execute_batch("CREATE TRIGGER reject BEFORE UPDATE OF spool ON sources BEGIN SELECT RAISE(ABORT,'reject publication'); END;")?;
            let error = write_file(ledger.as_ref(), &db, &root, output).unwrap_err();
            assert!(error.to_string().contains("reject publication"));
        } else {
            db.execute("UPDATE projects SET generation=generation+1", [])?;
            write_file(ledger.as_ref(), &db, &root, output)?;
        }
        retire(&db, &root)?;
        remaining.push(path.exists());
    }
    assert_eq!(
        remaining,
        [false, false],
        "remaining snapshots after zero-row and aborted updates"
    );
    Ok(())
}

#[test]
fn stale_extractions_do_not_interrupt_pending_results() -> Result<()> {
    let (_tmp, root, store, p) = source_ledger()?;
    let store = Arc::new(store);
    let project = std::path::Path::new(&p);
    let task = add_task(&store, &p, "Files")?;
    let link = |name: &str| {
        fs::write(project.join(name), name)?;
        store.native_call(
            &p,
            "artifact_link",
            &json!({"author":{"kind":"owner"},"task":task["id"],"name":name,"location":name}),
        )
    };
    link("directory")?;
    link("permission")?;
    let initial = link("removed")?;
    link("edited")?;
    link("missing")?;
    let replaced = link("replaced")?;
    link("current")?;
    let mut db = index()?;
    snapshot(&store, &mut db, &p)?;
    let owner = Arc::new(());
    let worker = WorkerSource {
        owner: Arc::downgrade(&owner),
        source: Arc::downgrade(&(store.clone() as Arc<dyn SearchSource>)),
    };
    let extract = |name: &str| -> Result<files::Output> {
        let position = store.live(&p, &Position::default())?.position;
        let job = db.query_row(
            "SELECT id,family,source_key,part,owner,revision,disk_path,state
             FROM sources WHERE disk_path=?",
            [project.join(name).to_str().unwrap()],
            |r| {
                Ok(files::Job {
                    id: r.get(0)?,
                    project: p.clone(),
                    identity: crate::search::Identity {
                        family: r.get(1)?,
                        key: r.get(2)?,
                        part: r.get(3)?,
                        owner: r.get(4)?,
                        revision: r.get(5)?,
                        file: r.get(6)?,
                        expected_hash: String::new(),
                        digest: String::new(),
                    },
                    position,
                    fingerprint: String::new(),
                    state: r.get(7)?,
                    spool: String::new(),
                    snapshot_stamp: String::new(),
                })
            },
        )?;
        let output = files::extract(&worker, job, &root);
        assert_eq!(output.result.state, "ready");
        Ok(output)
    };
    let directory = project.join("directory");
    write_file(store.as_ref(), &db, &root, extract("directory")?)?;
    fs::remove_file(&directory)?;
    fs::create_dir(&directory)?;
    let invalid = extract("current")?;
    let current = project.join("current");
    fs::remove_file(&current)?;
    fs::create_dir(&current)?;
    let error = write_file(store.as_ref(), &db, &root, invalid).unwrap_err();
    assert!(
        error
            .root_cause()
            .to_string()
            .contains("expected regular file")
    );
    fs::remove_dir(&current)?;
    fs::write(&current, "current")?;
    let pending = [
        extract("replaced")?,
        extract("missing")?,
        extract("edited")?,
        extract("removed")?,
        extract("current")?,
    ];
    store.native_call(
        &p,
        "artifact_remove",
        &json!({"author":{"kind":"owner"},"task":task["id"],"name":"removed","if_revision":initial["revision"]}),
    )?;
    fs::write(project.join("edited"), "new contents")?;
    fs::remove_file(project.join("missing"))?;
    store.native_call(&p,"artifact_link",&json!({"author":{"kind":"owner"},"task":task["id"],"name":"replaced","location":"other","if_revision":replaced["revision"]}))?;
    for output in pending {
        write_file(store.as_ref(), &db, &root, output)?;
    }
    let permission = project.join("permission");
    let id = db.query_row(
        "SELECT id FROM sources WHERE disk_path=?",
        [permission.to_str().unwrap()],
        |r| r.get(0),
    )?;
    let job = reader::Indexed::load(&db, id)?.into();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&permission, fs::Permissions::from_mode(0o000))?;
    let output = files::extract(&worker, job, &root);
    fs::set_permissions(&permission, fs::Permissions::from_mode(0o600))?;
    let mut reader = reader::Reader::new(store.as_ref(), &root);
    let result = files::index_passage(&mut db, &mut reader);
    assert_eq!(
        output.result.state, "unreadable",
        "index passage {result:?}"
    );
    result?;
    assert_eq!(
        db.query_row(
            "SELECT state FROM sources WHERE disk_path=?",
            [directory.to_str().unwrap()],
            |r| r.get::<_, String>(0)
        )?,
        "pending"
    );
    index_text(&mut db, &mut reader::Reader::new(store.as_ref(), &root))?;
    let published: String = db.query_row(
        "SELECT group_concat(digest) FROM sources WHERE disk_path<>'' AND state='ready'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(published, crate::records::digest("current"));
    Ok(())
}

#[test]
fn workspace_search_keeps_readable_hits_when_one_project_is_lost() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let store = Arc::new(Ledger::open(root.join("home"))?);
    let home = root.join("index");
    fs::create_dir(&home)?;
    let engine = create(
        Arc::downgrade(&(store.clone() as Arc<dyn SearchSource>)),
        home,
        SearchOptions::default(),
    );
    let (mut db, generation) = cache::prepare(&engine.directory, engine.options)?;
    assert!(
        engine
            .running
            .set(Running {
                owner: None,
                semantic: None,
                updates: Arc::new(Updates::new().0),
                finished: mpsc::sync_channel(0).0,
                writers: vec![],
                generation
            })
            .is_ok()
    );
    let project = |name: &str| -> Result<String> {
        let path = root.join(name);
        fs::create_dir(&path)?;
        let p = store.register(path.to_str().unwrap())?;
        store.native_call(
            &p,
            "task_add",
            &json!({"type":"task","title":"Anchor","author":{"kind":"owner"}}),
        )?;
        Ok(p)
    };
    let a = project("a")?;
    let b = project("b")?;
    let workspace = |mode, verbose| {
        serde_json::from_value::<SearchQuery>(
            json!({"text":"Anchor","mode":mode,"all":true,"verbose":verbose}),
        )
    };
    let query = |mode, verbose| engine.search(workspace(mode, verbose)?);
    snapshot(&store, &mut db, &a)?;
    snapshot(&store, &mut db, &b)?;
    assert_eq!(query("exact", true)?.items.len(), 2);
    let healthy = query("words", true)?;
    assert!(!healthy.partial);
    assert_eq!(healthy.items.len(), 2);
    assert_eq!(healthy.items[0].project.as_ref(), Some(&a));
    assert_eq!(healthy.items[1].project.as_ref(), Some(&b));
    assert_eq!(
        healthy.items[0].details.as_ref().unwrap().score,
        healthy.items[1].details.as_ref().unwrap().score
    );
    let lost = root.join("lost");
    let search_with_loss = |request: SearchQuery| -> Result<Page> {
        let missing = lost.clone();
        *store.after_read.lock().unwrap() = Some(Box::new(move |_, project| {
            assert!(project.ends_with("/a"));
            fs::rename(project, missing)?;
            Ok(())
        }));
        let result = engine.search(request);
        fs::rename(&lost, &a)?;
        let page = result?;
        assert!(page.partial);
        let coverage = page.coverage.as_ref().unwrap();
        assert_eq!(coverage.len(), 2);
        assert_eq!(coverage[0].project, a);
        assert_eq!(coverage[1].project, b);
        assert!(coverage[0].partial && !coverage[1].partial);
        Ok(page)
    };
    for mode in ["exact", "words", "ranked"] {
        let page = search_with_loss(workspace(mode, true)?)?;
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].project.as_ref(), Some(&b));
    }
    for mode in ["words", "ranked"] {
        let mut request = workspace(mode, true)?;
        request.limit = Some(1);
        let mut page = search_with_loss(request.clone())?;
        assert_eq!(page.lexical_matches, Some(2));
        assert!(page.next_cursor.is_some());
        if mode == "words" {
            assert!(page.items.is_empty());
            request.cursor = page.next_cursor;
            page = engine.search(request)?;
            assert!(!page.partial);
            assert!(page.next_cursor.is_none());
        }
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].project.as_ref(), Some(&b));
    }
    store.native_call(
        &a,
        "artifact_link",
        &json!({"name":"missing","location":"missing.txt","author":{"kind":"owner"}}),
    )?;
    snapshot(&store, &mut db, &a)?;
    db.execute("UPDATE sources SET state='missing' WHERE disk_path<>''", [])?;
    let check_details = |page: Page, expected| {
        assert!(page.items.is_empty());
        assert_eq!(page.unavailable_count, 1);
        let coverage = page.coverage.unwrap();
        assert_eq!(coverage[0].project, a);
        let details = coverage[0].details.as_ref().unwrap();
        assert_eq!(details.unavailable_sources.len(), expected);
    };
    let mut missing = workspace("words", true)?;
    missing.text = "nonmatching".into();
    let healthy = engine.search(missing.clone())?;
    assert!(!healthy.partial);
    check_details(healthy, 1);
    check_details(search_with_loss(missing.clone())?, 0);

    missing.project = Some(a.clone());
    missing.all = false;
    let title = |mode| {
        serde_json::from_value::<SearchQuery>(json!({
            "text":"Anchor","mode":mode,"project":a,"field":["title"]
        }))
    };
    for request in [title("exact")?, title("words")?, title("ranked")?, missing] {
        let healthy = engine.search(request.clone())?;
        assert!(!healthy.partial);
        if request.verbose {
            check_details(healthy, 1);
        } else {
            assert_eq!(healthy.items.len(), 1);
            assert_eq!(healthy.items[0].field, "title");
            assert_eq!(healthy.items[0].text, "Anchor");
        }

        // Arm the failure after live so only the first record read fails.
        let expected = a.clone();
        *store.after_read.lock().unwrap() = Some(Box::new(move |store, project| {
            assert_eq!(project, expected);
            *store.after_read.lock().unwrap() = Some(Box::new(move |_, project| {
                assert_eq!(project, expected);
                Err(rusqlite::Error::InvalidParameterName("fixture".into()).into())
            }));
            Ok(())
        }));
        let error = engine.search(request).err().expect("record read error");
        assert!(store.after_read.lock().unwrap().is_none());
        assert!(matches!(
            error.chain().next().unwrap().downcast_ref::<rusqlite::Error>(),
            Some(rusqlite::Error::InvalidParameterName(name)) if name == "fixture"
        ));
    }
    db.execute(
        "UPDATE projects SET state='unavailable' WHERE project=?",
        [&a],
    )?;
    let cached = query("exact", false)?;
    fs::rename(&a, &lost)?;
    let offline = query("exact", true);
    fs::rename(&lost, &a)?;
    assert_eq!(
        cached.unavailable_count,
        2,
        "offline {:?}",
        offline.as_ref().err()
    );
    let offline = offline?;
    assert_eq!(offline.items.len(), 1);
    assert_eq!(offline.unavailable_count, 2);
    assert_eq!(offline.coverage.unwrap()[0].unavailable_count, 2);
    db.execute("UPDATE projects SET state='ready' WHERE project=?", [&a])?;
    Ok(())
}

#[test]
fn unchanged_updates_refresh_entry_reasons() -> Result<()> {
    let (_tmp, _root, store, p) = source_ledger()?;
    let owner = json!({"kind":"owner"});
    let task = add_task(&store, &p, "Start")?;
    let mut db = index()?;
    compare(&store, &mut db, &p)?;
    for patch in [
        json!({"reason":"First"}),
        json!({"status":"planned","reason":"Second"}),
    ] {
        let mut update = json!({"task":task["id"],"author":owner});
        update
            .as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        store.native_call(&p, "task_update", &update)?;
        let current = snapshot(&store, &mut db, &p)?;
        let fresh = snapshot(&store, &mut index()?, &p)?;
        assert_eq!(current.len(), fresh.len(), "{patch}");
        assert_eq!(current, fresh);
    }
    Ok(())
}

#[test]
fn imported_child_flow_and_historical_edits_are_indexed() -> Result<()> {
    let (_tmp, root, store, p) = source_ledger()?;
    let input = root.join("snapshot");
    fs::create_dir(&input)?;
    fs::write(
        input.join("snapshot.jsonl"),
        r#"{"version":1}
{"record":"entry","author":{"kind":"owner"},"id":"t","type":"task","title":"Prior","desc":"Description","status":"planned"}
{"record":"entry","author":{"kind":"owner"},"id":"c","parent":"t","type":"sub_task","title":"Child","status":"planned"}
{"record":"entry","author":{"kind":"owner"},"id":"d","parent":"t","type":"decision","title":"Question","decision":{"options":["Choice"]},"status":"planned"}
{"record":"budget","owner":"t","initial":0,"used":1,"cap":2}
{"record":"flow","owner":"c","state":"waiting","wait":{"key":"Waiting","reason":"Confirmation"}}
{"record":"pass","owner":"c","key":"Review","assignment":"Inspect","outcome":"Complete","round":1}
"#,
    )?;
    store.import_project(&p, &input, 2)?;
    let mut db = index()?;
    compare(&store, &mut db, &p)?;
    let ids: Vec<String> = store.read_native(&p, |db| {
        Ok(db
            .prepare("SELECT public_id FROM task_ids ORDER BY owner")?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    })?;
    store.native_call(
        &p,
        "task_update",
        &json!({"task":ids[0],"author":{"kind":"owner"},"title":"Current","desc":"Updated"}),
    )?;
    store.native_call(
        &p,
        "task_update",
        &json!({"task":ids[2],"author":{"kind":"owner"},"title":"Revised","options":["Other"]}),
    )?;
    compare(&store, &mut db, &p)?;
    let mut missing = Vec::new();
    for (field, text, history) in [
        ("title", "Prior", true),
        ("description", "Description", true),
        ("question", "Question", true),
        ("option", "Choice", true),
        ("assignment", "Inspect", true),
        ("outcome", "Complete", true),
        ("wait_key", "Waiting", false),
        ("title", "Current", false),
    ] {
        let count:i64=db.query_row("SELECT count(*) FROM sources JOIN search_parts ON id=source_id WHERE field=? AND digest=? AND history=?",params![field,crate::records::digest(text),history],|r|r.get(0))?;
        if count != 1 {
            missing.push((field, text, count));
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
    Ok(())
}

#[test]
fn whole_words_cross_passage_boundaries_without_fragments() -> Result<()> {
    let (_tmp, root, store, p) = source_ledger()?;
    let task = add_task(&store, &p, "Logs")?;
    for text in [
        format!("{}redwood.", ".".repeat(files::INLINE - 3)),
        format!("{}caféine.", ".".repeat(files::INLINE - 4)),
        format!("before.{}redwood.after", "x".repeat(files::INLINE * 2 - 7)),
    ] {
        store.native_call(
            &p,
            "task_log",
            &json!({"task":task["id"],"text":text,"author":{"kind":"owner"}}),
        )?;
    }
    let mut db = index()?;
    snapshot(&store, &mut db, &p)?;
    let mut reader = reader::Reader::new(&store, &root);
    index_text(&mut db, &mut reader)?;
    let positions = |word| -> Result<Vec<usize>> {
        Ok(db.prepare("SELECT p.start_byte FROM words JOIN passages p ON p.id=words.rowid WHERE words MATCH ? ORDER BY p.start_byte")?.query_map([word],|r|r.get(0))?.collect::<rusqlite::Result<_>>()?)
    };
    assert_eq!(positions("redwood")?, [files::INLINE - 3]);
    assert_eq!(positions("caféine")?, [files::INLINE - 4]);
    assert_eq!(positions("before")?, [0]);
    assert_eq!(positions("after")?, [2 * files::INLINE + 7]);
    for fragment in ["red", "wood", "caf", "éine"] {
        assert!(positions(fragment)?.is_empty(), "{fragment}");
    }
    Ok(())
}

#[test]
fn projection_tracks_owner_history_and_flow_only_writes_across_transfer() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let cache = root.join("home");
    let store = Ledger::open(cache.clone())?;
    let register = |name: &str| -> Result<String> {
        let dir = root.join(name);
        fs::create_dir(&dir)?;
        store.register(dir.to_str().unwrap())
    };
    let p = register("project")?;
    let dst = register("dest")?;
    let mut db = index()?;
    compare(&store, &mut db, &p)?;
    compare(&store, &mut db, &dst)?;
    let mut call = |tool: &str, args| {
        let result = store.native_call(&p, tool, &args)?;
        compare(&store, &mut db, &p)?;
        Ok::<_, anyhow::Error>(result)
    };
    let author = json!({"kind":"agent","agent":"creator","session":"scope"});
    let t = call(
        "task_add",
        json!({"type":"task","title":"Title","author":author}),
    )?["id"]
        .clone();
    call(
        "task_update",
        json!({"author":{"kind":"owner"},"task":t,"desc":"first"}),
    )?;
    call(
        "task_update",
        json!({"author":{"kind":"owner"},"task":t,"desc":"second"}),
    )?;
    call("task_note", json!({"task":t,"text":"same","author":author}))?;
    call("task_note", json!({"task":t,"text":"same","author":author}))?;
    call("task_log", json!({"task":t,"text":"event","author":author}))?;
    let d=call("task_add",json!({"type":"decision","parent":t,"title":"Choose","options":["one","one"],"author":author}))?["id"].clone();
    call("task_answer", json!({"task":d,"answer":1,"author":author}))?;
    call(
        "task_reopen",
        json!({"author":{"kind":"owner"},"task":d,"reason":"recheck"}),
    )?;
    call("task_answer", json!({"task":d,"answer":1,"author":author}))?;
    call(
        "flow_budget_adopt",
        json!({"author":{"kind":"owner"},"task":t,"used":0,"cap":1}),
    )?;
    call("flow_start", json!({"author":{"kind":"owner"},"task":t}))?;
    call(
        "flow_pass_reserve",
        json!({"author":{"kind":"owner"},"task":t,"key":"pass","assignment":"investigate"}),
    )?;
    call(
        "flow_pass_finish",
        json!({"author":{"kind":"owner"},"task":t,"key":"pass","outcome":"finished"}),
    )?;
    call(
        "flow_await",
        json!({"author":{"kind":"owner"},"task":t,"checkpoint":"checkpoint","next":"handoff","reason":"confirm","wait_key":"key"}),
    )?;
    call(
        "flow_resume",
        json!({"author":{"kind":"owner"},"task":t,"answer":"resume","wait_key":"key"}),
    )?;
    call(
        "flow_close",
        json!({"author":{"kind":"owner"},"task":t,"outcome":"closed"}),
    )?;
    call(
        "task_archive",
        json!({"author":{"kind":"owner"},"task":t,"archive_disposition":"cancelled","reason":"stop"}),
    )?;
    call(
        "task_reopen",
        json!({"author":{"kind":"owner"},"task":t,"reason":"continue"}),
    )?;
    call(
        "task_move",
        json!({"author":{"kind":"owner"},"task":t,"to_project":dst,"request_key":"transfer"}),
    )?;
    assert!(snapshot(&store, &mut db, &p)?.is_empty());
    compare(&store, &mut db, &dst)?;
    drop(store);
    let store = Ledger::open(cache)?;
    db.execute("UPDATE projects SET epoch='old' WHERE project=?", [&dst])?;
    compare(&store, &mut db, &dst)?;
    for (field, text, history, count) in [
        ("answer", "one", true, 1),
        ("answer", "one", false, 1),
        ("option", "one", false, 2),
        ("note", "same", false, 2),
        ("description", "first", true, 1),
        ("description", "second", false, 1),
        ("wait_reason", "confirm", true, 1),
        ("next", "handoff", true, 1),
        ("result", "resume", true, 1),
        ("assignment", "investigate", true, 1),
        ("outcome", "finished", true, 1),
        ("outcome", "closed", true, 1),
    ] {
        let actual:i64=db.query_row("SELECT count(*) FROM sources JOIN search_parts ON id=source_id WHERE field=? AND digest=? AND history=?",params![field,crate::records::digest(text),history],|r|r.get(0))?;
        assert_eq!(actual, count, "{field} {text} history={history}");
    }
    Ok(())
}

#[test]
fn imported_values_and_retired_references_follow_the_owner() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let store = Ledger::open(root.join("home"))?;
    let project = root.join("project");
    fs::create_dir(&project)?;
    let input = root.join("input");
    fs::create_dir(&input)?;
    fs::write(
        input.join("snapshot.jsonl"),
        r#"{"version":1}
{"author":{"kind":"owner"},"record":"entry","id":"task","type":"task","title":"Test release","status":"planned"}
{"author":{"kind":"owner"},"record":"entry","id":"issue","type":"defect","title":"Finding","status":"planned","finding":{"kind":"defect","blocking":true}}
{"author":{"kind":"owner"},"record":"log","owner":"task","recorded_at":"2025-05-02","text":"Imported"}
"#,
    )?;
    let p = store.register(project.to_str().unwrap())?;
    store.import_project(&p, &input, 1)?;
    let dst = root.join("dest");
    fs::create_dir(&dst)?;
    let dst = store.register(dst.to_str().unwrap())?;
    let mut db = index()?;
    compare(&store, &mut db, &p)?;
    compare(&store, &mut db, &dst)?;
    // Native databases may contain historical list-valued annotations and references.
    store.write_native(&p,|db|{
        db.execute("UPDATE work_nodes SET data=json_set(data,'$.finding.affected',json_array('front','back')) WHERE kind='defect'",[])?;
        db.execute("UPDATE work_nodes SET data=json_set(data,'$.references',json_array('first ref','second ref')) WHERE kind='task'",[])?;
        Ok(())
    })?;
    compare(&store, &mut db, &p)?;
    assert_eq!(db.query_row("SELECT count(*) FROM sources JOIN search_parts ON id=source_id WHERE field='reference' AND digest IN (?,?)",params![crate::records::digest("first ref"),crate::records::digest("second ref")],|r|r.get::<_,usize>(0))?,2);
    let task = store.read_native(&p,|db| Ok(db.query_row("SELECT t.public_id FROM work_nodes n JOIN task_ids t ON t.owner=n.id WHERE n.kind='task'", [], |r|r.get::<_,String>(0))?))?;
    let count = |db: &Connection, sql: &str| db.query_row(sql, [], |r| r.get::<_, usize>(0));
    assert_eq!(db.query_row("SELECT count(*) FROM sources JOIN search_parts ON id=source_id WHERE field='affected' AND digest IN (?,?)",
        params![crate::records::digest("front"),crate::records::digest("back")], |r|r.get::<_,usize>(0))?,2);
    let annotations = |db: &Connection,
                       project: &str,
                       field: &str,
                       expected: &[&str]|
     -> Result<()> {
        let actual = db.prepare("SELECT digest FROM sources JOIN search_parts ON id=source_id WHERE project=? AND field=? AND history=0 ORDER BY digest")?
            .query_map(params![project,field],|r|r.get::<_,String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut digests = expected
            .iter()
            .map(crate::records::digest)
            .collect::<Vec<_>>();
        digests.sort();
        assert_eq!(actual, digests, "{project} {field}");
        Ok(())
    };
    annotations(&db, &p, "reference", &["first ref", "second ref"])?;
    let areas = ["front", "back"];
    annotations(&db, &p, "affected", &areas)?;
    let defect = store.read_native(&p,|db| Ok(db.query_row("SELECT t.public_id FROM work_nodes n JOIN task_ids t ON t.owner=n.id WHERE n.kind='defect'", [], |r|r.get::<_,String>(0))?))?;
    let owner = json!({"kind":"owner"});
    store.native_call(
        &p,
        "task_update",
        &json!({"author":owner,"task":defect,"title":"Updated finding"}),
    )?;
    compare(&store, &mut db, &p)?;
    annotations(&db, &p, "affected", &areas)?;
    let moved = store.native_call(
        &p,
        "task_move",
        &json!({"author":owner,"task":defect,"to_project":dst}),
    )?;
    compare(&store, &mut db, &p)?;
    compare(&store, &mut db, &dst)?;
    annotations(&db, &p, "affected", &[])?;
    annotations(&db, &dst, "affected", &areas)?;
    store.read_native(&dst, |db| {
        assert_eq!(count(db, "SELECT count(*) FROM task_affected")?, 0);
        Ok(())
    })?;
    let detail = store.native_call(&dst, "task_show", &json!({"task":moved["id"]}))?;
    let list = store.native_call(&dst, "task_list", &json!({}))?;
    assert_eq!(list["items"][0]["id"], moved["id"]);
    assert!(list["items"][0]["affected"].is_null() && detail["affected"].is_null());
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM sources JOIN search_parts ON id=source_id WHERE field='log' AND recorded_at IS NULL"
        )?,
        1
    );
    let initial = store.native_call(
        &p,
        "artifact_link",
        &json!({"author":{"kind":"owner"},"task":task,"name":"proof","location":"first.txt"}),
    )?;
    compare(&store, &mut db, &p)?;
    let next=store.native_call(&p,"artifact_link",&json!({"author":{"kind":"owner"},"task":task,"name":"proof","location":"https://example.invalid/next","if_revision":initial["revision"]}))?;
    compare(&store, &mut db, &p)?;
    store.native_call(
        &p,
        "artifact_remove",
        &json!({"author":{"kind":"owner"},"task":task,"name":"proof","if_revision":next["revision"]}),
    )?;
    compare(&store, &mut db, &p)?;
    store.native_call(
        &p,
        "task_move",
        &json!({"author":{"kind":"owner"},"task":task,"to_project":dst}),
    )?;
    compare(&store, &mut db, &p)?;
    compare(&store, &mut db, &dst)?;
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM search_parts WHERE artifact='proof' AND history=1 AND field='location'"
        )?,
        2
    );
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM search_parts WHERE artifact='proof' AND (history=0 OR field='file')"
        )?,
        0
    );
    let target=store.read_native(&dst,|db| Ok(db.query_row("SELECT t.public_id FROM work_nodes n JOIN task_ids t ON t.owner=n.id WHERE n.kind='task'", [], |r|r.get::<_,String>(0))?))?;
    store.native_call(
        &dst,
        "task_update",
        &json!({"author":owner,"task":moved["id"],"affected":target}),
    )?;
    compare(&store, &mut db, &dst)?;
    annotations(&db, &dst, "affected", &[&target])?;
    store.write_native(&dst,|db|{
        db.execute("DELETE FROM task_affected",[])?;
        db.execute("UPDATE work_nodes SET data=json_set(data,'$.finding.affected','STALE') WHERE kind='defect'",[])?;
        Ok(())
    })?;
    compare(&store, &mut db, &dst)?;
    annotations(&db, &dst, "affected", &[])?;
    let historical:String=db.query_row("SELECT digest FROM sources JOIN search_parts ON id=source_id WHERE project=? AND field='affected' AND history=1",[&dst],|r|r.get(0))?;
    assert_eq!(historical, crate::records::digest(&target));
    Ok(())
}

#[test]
fn busy_index_retries_without_marking_the_project_unavailable() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let ledger = Ledger::open(root.join("cache"))?;
    fs::create_dir(root.join("project"))?;
    let project = ledger.register(root.join("project").to_str().unwrap())?;
    let path = root.join("index.db");
    let mut db = Connection::open(&path)?;
    db.execute_batch(include_str!("sqlite/schema.sql"))?;
    semantic::install(&db)?;
    db.execute_batch(include_str!("sqlite/substrings.sql"))?;
    db.busy_timeout(Duration::ZERO)?;
    compare(&ledger, &mut db, &project)?;
    let mut other = Connection::open(path)?;
    let lock = other.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    ledger.native_call(
        &project,
        "task_add",
        &json!({"title":"queued","type":"task","author":{"kind":"owner"}}),
    )?;
    assert_eq!(batch(&ledger, &mut db, &project)?, Progress::Busy);
    assert_eq!(
        db.query_row("SELECT state,seq FROM projects", [], |r| Ok((
            r.get::<_, String>(0)?,
            r.get::<_, i64>(1)?
        )))?,
        ("ready".into(), 0)
    );
    lock.commit()?;
    compare(&ledger, &mut db, &project)?;
    Ok(())
}

#[test]
fn reopened_handoff_uses_its_own_author_and_timestamp() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let store = Ledger::open(root.join("cache"))?;
    fs::create_dir(root.join("project"))?;
    let project = store.register(root.join("project").to_str().unwrap())?;
    let call = |op, args| store.native_call(&project, op, &args);
    let initial = json!({"kind":"agent","agent":"initial","session":"before"});
    let latest = json!({"kind":"agent","agent":"latest","session":"after"});
    let t = call(
        "task_add",
        json!({"type":"task","title":"Task","author":initial}),
    )?["id"]
        .clone();
    call(
        "task_archive",
        json!({"author":{"kind":"owner"},"task":t,"archive_disposition":"cancelled"}),
    )?;
    call(
        "task_reopen",
        json!({"task":t,"author":latest,"next":"newHandoff"}),
    )?;
    let mut db = index()?;
    let handoff = |db: &mut Connection| -> Result<serde_json::Value> {
        compare(&store, db, &project)?;
        Ok(db.query_row("SELECT agent,session,recorded_at FROM sources JOIN search_parts ON id=source_id WHERE field='next' AND digest=? AND history=0",[crate::records::digest("newHandoff")],|r|Ok(json!([r.get::<_,Option<String>>(0)?,r.get::<_,Option<String>>(1)?,r.get::<_,Option<i64>>(2)?])))?)
    };
    let at=store.read_native(&project,|db|{
        let stamp:String=db.query_row("SELECT json_extract(event,'$.recorded_at') FROM work_events WHERE json_extract(event,'$.type')='reopen'",[],|r|r.get(0))?;
        Ok(chrono::DateTime::parse_from_rfc3339(&stamp)?.timestamp_micros())
    })?;
    assert_eq!(handoff(&mut db)?, json!(["latest", "after", at]));
    call(
        "task_archive",
        json!({"author":{"kind":"owner"},"task":t,"archive_disposition":"cancelled"}),
    )?;
    call("task_reopen", json!({"task":t,"author":initial}))?;
    assert_eq!(handoff(&mut db)?, json!(["latest", "after", at]));
    Ok(())
}
