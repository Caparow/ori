use super::*;
use crate::ledger::Ledger;
use serde_json::json;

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
    while batch(ledger, db, project)? == Progress::More {}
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

fn compare(ledger: &Ledger, db: &mut Connection, project: &str) -> Result<()> {
    assert_eq!(
        snapshot(ledger, db, project)?,
        snapshot(ledger, &mut index()?, project)?
    );
    Ok(())
}

#[test]
fn log_windows_verify_only_requested_blocks_and_index_embedded_nuls() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let store = Ledger::open(root.join("home"))?;
    let project = root.join("project");
    fs::create_dir(&project)?;
    let p = store.register(project.to_str().unwrap())?;
    let task = store.native_call(
        &p,
        "task_add",
        &json!({"type":"task","title":"Logs","author":{"kind":"owner"}}),
    )?;
    let text = format!("witness\0{}δ witness", " ".repeat(files::INLINE - 9));
    store.native_call(
        &p,
        "task_log",
        &json!({"task":task["id"],"text":text,"author":{"kind":"owner"}}),
    )?;
    let mut db = index()?;
    snapshot(&store, &mut db, &p)?;
    let mut reader = reader::Reader::new(&store, &root);
    while files::index_passage(&mut db, &mut reader)? {}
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
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let home = root.join("home");
    let project = root.join("project");
    fs::create_dir(&project)?;
    let ledger = Arc::new(Ledger::open(home.clone())?);
    let p = ledger.register(project.to_str().unwrap())?;
    let task = ledger.native_call(
        &p,
        "task_add",
        &json!({"type":"task","title":"Late","author":{"kind":"owner"}}),
    )?;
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
    assert_eq!(output.state, "ready");
    assert_eq!(output.digest, crate::records::digest(text));
    assert!(output.staged.is_some());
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
        returned.staged.unwrap().metadata()?.len(),
        text.len() as u64
    );
    Ok(())
}

#[test]
fn rejected_snapshot_publications_are_reclaimed_without_restart() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let ledger = Arc::new(Ledger::open(root.join("home"))?);
    let project = root.join("project");
    fs::create_dir(&project)?;
    let p = ledger.register(project.to_str().unwrap())?;
    let task = ledger.native_call(
        &p,
        "task_add",
        &json!({"type":"task","title":"Rejection","author":{"kind":"owner"}}),
    )?;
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
        assert_eq!(output.state, "ready");
        let path = root.join(&output.spool);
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
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let store = Arc::new(Ledger::open(root.join("home"))?);
    let project = root.join("project");
    fs::create_dir(&project)?;
    let p = store.register(project.to_str().unwrap())?;
    let task = store.native_call(
        &p,
        "task_add",
        &json!({"type":"task","title":"Files","author":{"kind":"owner"}}),
    )?;
    let link = |name: &str| {
        fs::write(project.join(name), name)?;
        store.native_call(
            &p,
            "artifact_link",
            &json!({"author":{"kind":"owner"},"task":task["id"],"name":name,"location":name}),
        )
    };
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
        assert_eq!(output.state, "ready");
        Ok(output)
    };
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
    while files::index_passage(&mut db, &mut reader::Reader::new(store.as_ref(), &root))? {}
    let published: String = db.query_row(
        "SELECT group_concat(digest) FROM sources WHERE disk_path<>'' AND state='ready'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(published, crate::records::digest("current"));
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
