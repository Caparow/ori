use super::*;

#[test]
fn admission_requires_author_checks() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let mut db = Connection::open(f.base.join("ledger.db"))?;
    assert_eq!(
        db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?,
        1
    );
    database::validate(&db, Role::Project)?;
    for table in ["work_events", "project_events"] {
        let tx = db.transaction()?;
        let sql: String = tx.query_row(
            "SELECT sql FROM sqlite_master WHERE type='table' AND name=?",
            [table],
            |r| r.get(0),
        )?;
        tx.execute_batch(&format!(
            "DROP TABLE {table}; {}",
            sql.replace(database::AUTHOR_CHECK, "")
        ))?;
        let error = database::validate(&tx, Role::Project).unwrap_err();
        let db_path = tx.path().unwrap();
        assert_eq!(
            error.to_string(),
            format!(
                "invalid_argument: unsupported project schema at {db_path}: {table} author CHECK or table definition"
            )
        );
        tx.rollback()?;
    }
    Ok(())
}

#[test]
fn event_tables_require_an_author() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let db = Connection::open(f.base.join("ledger.db"))?;
    db.execute(
        "INSERT INTO work_nodes(parent,kind,label,ordinal,origin,revision,data)
        VALUES(0,'task','test',1,'test',1,'{\"status\":\"planned\"}')",
        [],
    )?;
    for sql in [
        "INSERT INTO work_events(owner,address,event) SELECT id,'test',? FROM work_nodes",
        "INSERT INTO project_events(event) VALUES(?)",
    ] {
        for event in [
            json!({}),
            json!({"author":{"kind":"agent"}}),
            json!({"author":{"kind":"agent","agent":"bot"}}),
            json!({"author":{"kind":"agent","agent":1,"session":"s"}}),
            json!({"author":{"kind":"agent","agent":" ","session":"s"}}),
            json!({"author":{"kind":"agent","agent":"","session":"s"}}),
            json!({"author":{"kind":"agent","agent":"bot","session":" \t\n"}}),
        ] {
            let error = db.execute(sql, [event.to_string()]).unwrap_err();
            assert!(
                error.to_string().contains("CHECK constraint failed"),
                "{error}"
            );
        }
        for author in [
            json!({"kind":"owner"}),
            json!({"kind":"agent","agent":"bot","session":"s"}),
        ] {
            assert_eq!(db.execute(sql, [json!({"author":author}).to_string()])?, 1);
        }
    }
    Ok(())
}

#[test]
fn registration_rejects_unsupported_project_formats() -> Result<()> {
    for version in [2, 5, 6] {
        let f = Fixture::new()?;
        let store = f.start()?;
        f.add(&store)?;
        drop(store);
        let db = Connection::open(f.base.join("ledger.db"))?;
        db.pragma_update(None, "user_version", version)?;
        drop(db);
        let data = fs::read(f.base.join("ledger.db"))?;
        let meta = fs::read(f.base.join("ledger.meta"))?;
        let store = f.start()?;
        assert!(
            format!("{:#}", f.add(&store).unwrap_err()).contains("unsupported Project database")
        );
        assert_eq!(fs::read(f.base.join("ledger.db"))?, data);
        assert_eq!(fs::read(f.base.join("ledger.meta"))?, meta);
    }
    Ok(())
}

#[test]
fn task_links_are_atomic_scoped_and_follow_enclosed_transfers() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let dst = Path::new(&f.project).with_file_name("destination");
    fs::create_dir(&dst)?;
    let dst = store.register(dst.to_str().unwrap())?;
    let call = |tool: &str, args: serde_json::Value| store.native_call(&f.project, tool, &args);
    let add = |kind: &str, parent: Option<&str>| -> Result<String> {
        let row = call(
            "task_add",
            json!({"type":kind,"parent":parent,"title":"Task","desc":"Evidence","author":{"kind":"agent","agent":"a","session":"s"}}),
        )?;
        Ok(row["id"].as_str().unwrap().to_owned())
    };
    let root = add("decision", None)?;
    let a = add("task", Some(&root))?;
    let b = add("defect", Some(&root))?;
    let link = |tool: &str, source: &str, targets: &[&str], relation: &str| {
        call(
            tool,
            json!({"author":{"kind":"owner"},"task":source,"targets":targets,"relation":relation}),
        )
    };
    let list = |id: &str| call("task_links", json!({"task":id}));
    let expected = json!({"source":a,"target":b,"relation":"relate"});
    assert_eq!(
        link("task_link", &b, &[&a, &a], "relate")?["items"],
        json!([expected])
    );
    assert_eq!(
        link("task_link", &a, &[&b], "relate")?["items"],
        json!([expected])
    );
    assert_eq!(list(&a)?["items"], json!([expected]));
    assert_eq!(list(&b)?["items"], json!([expected]));
    for invalid in [b.as_str(), "PROJECT-T-999"] {
        assert!(link("task_link", &b, &[&a, invalid], "block").is_err());
    }
    assert_eq!(list(&b)?["items"], json!([expected]));
    let keyed = json!({"author":{"kind":"owner"},"task":b,"targets":[a],"relation":"block","request_key":"block"});
    assert_eq!(call("task_link", keyed.clone())?, call("task_link", keyed)?);
    let events = call("task_history", json!({"task":a}))?;
    assert_eq!(
        events["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["type"] == "task_link")
            .count(),
        2
    );
    let page = call("task_links", json!({"task":a,"limit":1}))?;
    let cursor = &page["next_cursor"];
    assert!(cursor.is_object());
    assert_eq!(
        call("task_links", json!({"task":a,"cursor":cursor}))?["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(
        call("task_links", json!({"task":b,"cursor":cursor}))
            .unwrap_err()
            .to_string()
            .contains("cursor_stale")
    );
    call(
        "task_move",
        json!({"author":{"kind":"owner"},"task":b,"parent":a}),
    )?;
    assert_eq!(list(&a)?["items"].as_array().unwrap().len(), 2);
    assert!(
        call("task_links", json!({"task":a,"cursor":cursor}))
            .unwrap_err()
            .to_string()
            .contains("cursor_stale")
    );
    let failed = call(
        "task_move",
        json!({"author":{"kind":"owner"},"task":b,"to_project":dst,"request_key":"split"}),
    )
    .unwrap_err()
    .to_string();
    assert!(
        failed.contains("crosses transfer boundary") && failed.contains(&a) && failed.contains(&b),
        "{failed}"
    );
    link("task_unlink", &b, &[&a], "relate")?;
    link("task_unlink", &a, &[&b], "block")?;
    assert_eq!(
        list(&a)?["items"],
        json!([{"source":b,"target":a,"relation":"block"}])
    );
    link("task_link", &a, &[&b], "duplicate")?;
    link("task_link", &b, &[&a], "relate")?;
    let args =
        json!({"author":{"kind":"owner"},"task":root,"to_project":dst,"request_key":"whole"});
    let moved = call("task_move", args.clone())?;
    assert_eq!(call("task_move", args)?, moved);
    let ids = &moved["mapping"];
    let a = &ids[1]["destination_id"];
    let b = &ids[2]["destination_id"];
    let moved_links = store.native_call(&dst, "task_links", &json!({"task":a}))?;
    assert_eq!(
        moved_links["items"],
        json!([{"source":a,"target":b,"relation":"duplicate"},{"source":a,"target":b,"relation":"relate"},{"source":b,"target":a,"relation":"block"}])
    );
    Ok(())
}

#[test]
fn task_identity_and_authorship_survive_reparenting_and_project_transfer() -> Result<()> {
    let f = Fixture::new()?;
    let ledger = f.start()?;
    let register = |path: &str, key: &str| ledger.register_project(path, Some(key));
    register(&f.project, "ORI")?;
    let dest = f.cache.parent().unwrap().join("destination");
    fs::create_dir(&dest)?;
    let dest = dest.to_str().unwrap();
    register(dest, "ORI")?;
    assert!(register(&f.project, "RENAME").is_err());
    let create = |project: &str, kind: &str, parent: Option<&str>, key: &str| {
        ledger.native_call(project,"task_add",&json!({"type":kind,"parent":parent,"title":"Example","desc":"Body","author":{"kind":"agent","agent":"a","session":"s1"},"request_key":key}))
    };
    let first = create(&f.project, "milestone", None, "a")?;
    assert_eq!(first["id"], "ORI-M-1");
    assert_eq!(first, create(&f.project, "milestone", None, "a")?);
    assert_eq!(
        create(&f.project, "task", Some("ORI-M-1"), "b")?["id"],
        "ORI-T-2"
    );
    assert_eq!(
        create(&f.project, "defect", Some("ORI-T-2"), "c")?["id"],
        "ORI-D-3"
    );
    let call = |tool: &str, args: serde_json::Value| ledger.native_call(&f.project, tool, &args);
    for author in [
        json!({"kind":"owner"}),
        json!({"kind":"agent","agent":"a","session":"s1"}),
    ] {
        call(
            "task_note",
            json!({"task":"ORI-D-3","text":"same","author":author}),
        )?;
        let history = call("task_history", json!({"task":"ORI-D-3","limit":1}))?;
        let event = &history["events"][0];
        assert_eq!(event["author"], author);
        assert_eq!(event["note"], json!({"text":"same"}));
    }
    let logged = call(
        "task_log",
        json!({"author":{"kind":"owner"},"task":"ORI-M-1","text":"only stored once","request_key":"log"}),
    )?;
    assert_eq!(
        logged,
        call(
            "task_log",
            json!({"author":{"kind":"owner"},"task":"ORI-M-1","text":"only stored once","request_key":"log"})
        )?
    );
    let replicated = ledger.read_native(&f.project, |db| {
        Ok(db.query_row(
            "SELECT instr(result,'only stored once') FROM native_receipts WHERE key='log'",
            [],
            |r| r.get::<_, i64>(0),
        )?)
    })?;
    assert_eq!(replicated, 0, "log message duplicated in receipt");
    let children = call("task_list", json!({"parent":"ORI-M-1"}))?;
    assert_eq!(children["items"][0]["id"], "ORI-T-2");
    assert_eq!(children["items"].as_array().unwrap().len(), 1);
    let moved = call(
        "task_move",
        json!({"author":{"kind":"owner"},"task":"ORI-D-3","parent":"ORI-M-1"}),
    )?;
    assert_eq!(moved["parent"], "ORI-M-1");
    let moved = call("task_show", json!({"task":moved["id"]}))?;
    assert_eq!(moved["notes"].as_array().unwrap().len(), 2);
    let decision = create(&f.project, "decision", Some("ORI-D-3"), "question")?;
    assert_eq!(decision["id"], "ORI-Q-4");
    assert!(
        call(
            "task_move",
            json!({"author":{"kind":"owner"},"task":"ORI-M-1","parent":"ORI-D-3"})
        )
        .is_err()
    );
    assert_eq!(create(dest, "milestone", None, "a")?["id"], "ORI-M-1");
    let args = json!({"author":{"kind":"owner"},"task":"ORI-M-1","to_project":dest,"request_key":"transfer"});
    let transfer = call("task_move", args.clone())?;
    assert_eq!(transfer, call("task_move", args)?);
    assert_eq!(transfer["project"], dest);
    assert_eq!(transfer["id"], "ORI-M-2");
    assert_eq!(transfer["mapping"].as_array().unwrap().len(), 4);
    let child = ledger.native_call(dest, "task_show", &json!({"task":"ORI-D-4"}))?;
    assert_eq!(child["notes"], moved["notes"]);
    assert_eq!(child["parent"], "ORI-M-2");
    assert_eq!(
        ledger.native_call(
            dest,
            "task_decisions",
            &json!({"task":"ORI-D-4","direct":true})
        )?["items"][0]["id"],
        "ORI-Q-5"
    );
    assert_eq!(create(&f.project, "defect", None, "next")?["id"], "ORI-D-5");
    Ok(())
}

#[test]
fn transferred_and_legacy_labels_do_not_reserve_future_task_ids() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    let dst = f.cache.parent().unwrap().join("destination");
    fs::create_dir(&dst)?;
    let dst = dst.to_str().unwrap();
    for p in [&f.project, dst] {
        store.register_project(p, Some("ORI"))?;
    }
    let add = |project: &str| {
        store.native_call(project,"task_add",&json!({"type":"task","title":"Counter","desc":"Find next ID","author":{"kind":"agent","agent":"test","session":"counter"}}))
    };
    add(&f.project)?;
    let source = add(&f.project)?;
    let moved = store.native_call(
        &f.project,
        "task_move",
        &json!({"author":{"kind":"owner"},"task":source["id"],"to_project":dst}),
    )?;
    assert_eq!(moved["id"], "ORI-T-1");
    assert_eq!(add(dst)?["id"], "ORI-T-2");
    assert_eq!(add(dst)?["id"], "ORI-T-3");
    let legacy = f.cache.parent().unwrap().join("legacy");
    fs::create_dir(&legacy)?;
    let input = f.cache.parent().unwrap().join("input");
    fs::create_dir(&input)?;
    fs::write(
        input.join("snapshot.jsonl"),
        r#"{"version":1}
{"author":{"kind":"owner"},"record":"entry","id":"ORI-T-2","type":"task","title":"Imported task","status":"planned"}
"#,
    )?;
    let legacy = legacy.to_str().unwrap();
    store.register_project(legacy, Some("ORI"))?;
    store.import_project(legacy, &input, 1)?;
    assert_eq!(add(legacy)?["id"], "ORI-T-2");
    store.native_call(
        legacy,
        "task_archive",
        &json!({"task":"ORI-T-2","archive_disposition":"cancelled","author":{"kind":"owner"}}),
    )?;
    assert_eq!(
        store.native_call(legacy, "task_show", &json!({"task":"ORI-T-1"}))?["archived"],
        false
    );
    assert_eq!(add(legacy)?["id"], "ORI-T-3");
    Ok(())
}

#[test]
fn snapshot_binds_affected_entries_to_generated_ids() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let input = f.cache.parent().unwrap().join("input");
    fs::create_dir(&input)?;
    fs::write(
        input.join("snapshot.jsonl"),
        r#"{"version":1}
{"author":{"kind":"owner"},"record":"entry","id":"D97","type":"defect","title":"Target","status":"planned","finding":{"kind":"defect"}}
{"author":{"kind":"owner"},"record":"entry","id":"D98","type":"defect","title":"Issue","status":"planned","finding":{"kind":"defect","affected":"D97"}}
"#,
    )?;
    let mut changes = store.subscribe();
    let result = store.import_project(&f.project, &input, 1)?;
    assert!(changes.try_recv().is_ok());
    assert_eq!(store.import_project(&f.project, &input, 1)?, result);
    assert!(matches!(
        changes.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Empty)
    ));
    let get = |id: &str| store.native_call(&f.project, "task_show", &json!({"task":id}));
    assert_eq!(get("PROJECT-D-2")?["affected"], "PROJECT-D-1");
    let pairs = store.read_native(&f.project, |db| {
        Ok(db
            .prepare("SELECT owner,target FROM task_affected")?
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?)
    })?;
    assert_eq!(pairs, [(2, 1)]);
    let child=store.native_call(&f.project,"task_add",&json!({"type":"sub_task","parent":"PROJECT-D-1","title":"Child","desc":"Details","author":{"kind":"agent","agent":"agent","session":"session"}}))?;
    let list = |args| store.native_call(&f.project, "task_list", &args);
    assert_eq!(
        list(json!({"children":true,"text":child["id"]}))?["items"][0]["id"],
        "PROJECT-D-1"
    );
    assert_eq!(
        list(json!({"parent":"PROJECT-D-1","text":child["id"]}))?["items"][0]["id"],
        child["id"]
    );
    assert_eq!(
        list(json!({"task":"PROJECT-D-2","text":"PROJECT-D-2"}))?["items"][0]["id"],
        "PROJECT-D-2"
    );
    Ok(())
}

#[test]
fn transfers_preserve_affected_task_identity_in_both_directions() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    let src = &f.project;
    let dst = f.cache.parent().unwrap().join("destination");
    fs::create_dir(&dst)?;
    let dst = dst.to_str().unwrap();
    for project in [src, dst] {
        store.register_project(project, Some("ORI"))?;
        store.native_call(project,"task_add",&json!({"type":"task","title":"Target","desc":"Target body","author":{"kind":"agent","agent":"a","session":"s"}}))?;
        store.native_call(project,"task_add",&json!({"type":"defect","title":"Finding","desc":"Finding body","affected":"ORI-T-1","author":{"kind":"agent","agent":"a","session":"s"}}))?;
    }
    let snapshot = |project| {
        store.read_native(project,|db|Ok(db.query_row("SELECT p.high_water,(SELECT json_group_array(json_array(i.public_id,n.parent,n.data,n.revision)) FROM work_nodes n JOIN task_ids i ON i.owner=n.id) FROM task_project p",[],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?)))?))
    };
    let before = (snapshot(src)?, snapshot(dst)?);
    for root in ["ORI-D-2", "ORI-T-1"] {
        let error = store
            .native_call(
                src,
                "task_move",
                &json!({"author":{"kind":"owner"},"task":root,"to_project":dst}),
            )
            .unwrap_err()
            .to_string();
        assert!(error.contains("ORI-D-2 affects ORI-T-1"), "{error}");
        assert_eq!((snapshot(src)?, snapshot(dst)?), before);
    }
    store.native_call(
        src,
        "task_move",
        &json!({"author":{"kind":"owner"},"task":"ORI-D-2","parent":"ORI-T-1"}),
    )?;
    let movement =
        json!({"author":{"kind":"owner"},"task":"ORI-T-1","request_key":"move","to_project":dst});
    let receipt = store.native_call(src, "task_move", &movement)?;
    drop(store);
    let store = f.start()?;
    assert_eq!(store.native_call(src, "task_move", &movement)?, receipt);
    let child = store.native_call(dst, "task_show", &json!({"task":"ORI-D-4"}))?;
    assert_eq!(child["affected"], "ORI-T-3");
    Ok(())
}

#[test]
fn task_detail_continuations_follow_mutations() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let call = |tool, args| store.native_call(&f.project, tool, &args);
    let long = "🔵é".repeat(6000);
    let task = call(
        "task_add",
        json!({"type":"defect","title":"Read all","desc":long,"author":{"kind":"agent","agent":"a","session":"s"}}),
    )?;
    let task = call("task_show", json!({"task":task["id"]}))?;
    let recover = |item: &serde_json::Value, field: &str| -> Result<String> {
        let mut cursor = item["continuations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["field"] == field)
            .unwrap()
            .clone();
        let mut output = if cursor["encoding"] == "json" {
            String::new()
        } else {
            item.pointer(field).unwrap().as_str().unwrap().to_string()
        };
        while !cursor.is_null() {
            let part = call("task_read", json!({"task":item["id"],"cursor":cursor}))?;
            output.push_str(part["text"].as_str().unwrap());
            cursor = part["next_cursor"].clone();
        }
        Ok(output)
    };
    assert_eq!(recover(&task, "/desc")?, long);
    let other = call(
        "task_add",
        json!({"type":"task","title":"Other","desc":"Body","author":{"kind":"agent","agent":"a","session":"s"}}),
    )?;
    let cursor = task["continuations"][0].clone();
    assert!(call("task_read", json!({"task":other["id"],"cursor":cursor})).is_err());
    let second = format!("{long} updated");
    let updated = call(
        "task_update",
        json!({"author":{"kind":"owner"},"task":task["id"],"desc":second}),
    )?;
    let updated = call("task_show", json!({"task":updated["id"]}))?;
    assert_eq!(recover(&updated, "/desc")?, second);
    assert!(call("task_read", json!({"task":task["id"],"cursor":cursor})).is_err());
    let author = json!({"kind":"agent","agent":"a","session":long});
    let noted = call(
        "task_note",
        json!({"task":task["id"],"text":long,"author":author}),
    )?;
    let noted = call("task_show", json!({"task":noted["id"]}))?;
    assert!(
        noted["continuations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| !c["field"].as_str().unwrap().starts_with("/notes_preview"))
    );
    assert_eq!(
        noted["notes_preview"]["items"][0]["author"]["session"]
            .as_str()
            .unwrap()
            .chars()
            .count(),
        121
    );
    let notes: serde_json::Value = serde_json::from_str(&recover(&noted, "/notes")?)?;
    assert_eq!(notes, json!([{"text":long,"author":author}]));
    Ok(())
}

pub(super) struct Fixture {
    _tmp: tempfile::TempDir,
    cache: PathBuf,
    pub(super) project: String,
    base: PathBuf,
}

impl Fixture {
    pub(super) fn new() -> Result<Self> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let cache = root.join("home");
        let path = root.join("project");
        let base = project_data(&path);
        fs::create_dir_all(&base)?;
        Ok(Self {
            _tmp: tmp,
            cache,
            project: path.to_str().unwrap().to_owned(),
            base,
        })
    }
    pub(super) fn start(&self) -> Result<Ledger> {
        Ledger::open(self.cache.clone())
    }
    pub(super) fn add(&self, store: &Ledger) -> Result<()> {
        ensure!(
            store.register(&self.project)? == self.project,
            "unexpected canonical ID"
        );
        Ok(())
    }
}

#[test]
fn registration_preserves_the_registry_and_never_reimports_a_missing_database() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    store.register(&f.project)?;
    assert_eq!(store.projects()?, std::slice::from_ref(&f.project));
    fs::rename(f.base.join(database::NAME), f.base.join("missing-database"))?;
    assert!(store.register(&f.project).is_err());
    assert!(store.read_native(&f.project, |_| Ok(())).is_err());
    assert!(!f.base.join(database::NAME).exists());
    Ok(())
}

#[test]
fn project_listing_validates_the_live_registry_format() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    assert_eq!(store.projects()?, [f.project.as_str()]);
    let writer = Connection::open(f.cache.join(database::NAME))?;
    writer.pragma_update(None, "user_version", 999)?;
    assert!(format!("{:#}", store.projects().unwrap_err()).contains("unsupported Home database"));
    Ok(())
}

#[test]
fn registration_preserves_the_existing_project_page() -> Result<()> {
    let f = Fixture::new()?;
    fs::write(f.base.join("index.html"), "hand-written project page")?;
    let store = f.start()?;
    f.add(&store)?;
    assert_eq!(store.projects()?, vec![f.project.clone()]);
    assert_eq!(
        fs::read_to_string(f.base.join("index.html"))?,
        "hand-written project page"
    );
    Ok(())
}

#[test]
fn current_backup_rebinds_only_after_objects_verify() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    store.native_call(
        &f.project,
        "artifact_add",
        &json!({
            "name":"notes.md", "filename":"notes.md", "bytes_base64":"aW1tdXRhYmxlIGJ5dGVz",
            "author":{"kind":"owner"}
        }),
    )?;
    let artifact = store.native_call(&f.project, "artifact_show", &json!({"name":"notes.md"}))?;
    let key = artifact["storage_key"].as_str().unwrap();
    let dest = f.cache.parent().unwrap().join("restored");
    let dest_base = project_data(&dest);
    fs::create_dir_all(&dest_base)?;
    database::open(&f.base, Role::Project, true, false)?.execute(
        "VACUUM INTO ?",
        [dest_base.join(database::NAME).to_str().unwrap()],
    )?;
    let target = dest.to_str().unwrap();
    assert!(store.register(target).is_err());
    assert_eq!(store.projects()?, std::slice::from_ref(&f.project));
    fs::create_dir_all(dest_base.join(key).parent().unwrap())?;
    fs::copy(f.base.join(key), dest_base.join(key))?;
    store.register(target)?;
    assert_eq!(
        store.native_call(target, "artifact_show", &json!({"name":"notes.md"}))?["sha256"],
        artifact["sha256"]
    );
    assert_eq!(
        store.native_call(&f.project, "artifact_show", &json!({"name":"notes.md"}))?,
        artifact
    );
    Ok(())
}

#[test]
fn registered_generation_guards_project_reads_writes_and_registration() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    store.home(true)?.execute(
        "UPDATE projects SET generation=generation+1 WHERE project=?",
        [&f.project],
    )?;
    assert!(store.register(&f.project).is_err());
    assert!(store.read_native(&f.project, |_| Ok(())).is_err());
    assert!(store.stage_native(&f.project, |_| Ok(())).is_err());
    assert!(store.write_native(&f.project, |_| Ok(())).is_err());
    Ok(())
}

#[test]
fn sqlite_readers_see_only_committed_project_and_registry_rows() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let home = store.home(true)?;
    home.execute_batch("BEGIN IMMEDIATE; UPDATE projects SET generation=0")?;
    assert_eq!(store.projects()?, std::slice::from_ref(&f.project));
    home.execute_batch("ROLLBACK")?;
    let db = database::open(&f.base, Role::Project, true, false)?;
    db.execute_batch("BEGIN IMMEDIATE; UPDATE project_state SET generation=99")?;
    assert_eq!(
        store.read_native(&f.project, |r| database::state(r, &f.project))?,
        Some(1)
    );
    db.execute_batch("ROLLBACK")?;
    Ok(())
}

#[test]
fn registration_leaves_unrelated_files_untouched() -> Result<()> {
    let f = Fixture::new()?;
    let project = Path::new(&f.project);
    let source = project.join("agents/tasks/UNKNOWN");
    fs::create_dir_all(&source)?;
    let leaf = source.join("proof.md");
    fs::write(&leaf, "owner file")?;
    std::os::unix::fs::symlink(&source, project.join("inputs"))?;
    fs::write(project.join(database::NAME), "unrelated database")?;
    let ledger = f.start()?;
    f.add(&ledger)?;
    assert_eq!(fs::read(&leaf)?, b"owner file");
    assert_eq!(fs::read_link(project.join("inputs"))?, source);
    assert_eq!(
        fs::read(project.join(database::NAME))?,
        b"unrelated database"
    );
    Ok(())
}

#[test]
fn registration_refuses_untrusted_sidecars() -> Result<()> {
    for hard in [false, true] {
        let f = Fixture::new()?;
        let owner = f.base.join("owner-file");
        fs::write(&owner, b"owner data")?;
        let sidecar = f.base.join("ledger.db-wal");
        if hard {
            fs::hard_link(&owner, &sidecar)?;
        } else {
            std::os::unix::fs::symlink(&owner, &sidecar)?;
        }
        let ledger = f.start()?;
        let error = format!("{:#}", f.add(&ledger).unwrap_err());
        assert!(
            error.contains("unsafe database path") && error.contains("ledger.db-wal"),
            "{error}"
        );
        assert_eq!(fs::read(&owner)?, b"owner data");
        assert!(!f.base.join(database::NAME).exists());
    }
    Ok(())
}

#[test]
fn transferred_snapshot_artifacts_and_log_retain_revision_and_bytes() -> Result<()> {
    let f = Fixture::new()?;
    let input = f.cache.parent().unwrap().join("input");
    fs::create_dir_all(input.join("files"))?;
    let bytes = "α source proof";
    fs::write(input.join("files/pin.md"), bytes)?;
    let records = [
        json!({"version":1}),
        json!({"author":{"kind":"owner"},"record":"entry","id":"a","type":"task","title":"Test release","status":"planned"}),
        json!({"author":{"kind":"owner"},"record":"artifact","id":"file","owner":"a","name":"draft/pin.md","path":"files/pin.md","size":bytes.len(),"sha256":crate::records::digest(bytes)}),
        json!({"author":{"kind":"owner"},"record":"log","owner":"a","recorded_at":"2025-05-02","text":"- 2025-05-02 Repeated β"}),
        json!({"author":{"kind":"owner"},"record":"log","owner":"a","recorded_at":"2025-05-03","text":"- 2025-05-03 Repeated β"}),
    ];
    fs::write(
        input.join("snapshot.jsonl"),
        records
            .iter()
            .map(serde_json::Value::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
    )?;
    let store = f.start()?;
    f.add(&store)?;
    store.import_project(&f.project, &input, 2)?;
    let id = "PROJECT-T-1";
    let info = store.native_call(
        &f.project,
        "artifact_show",
        &json!({"task":id,"name":"draft/pin.md"}),
    )?;
    let dest = f.cache.parent().unwrap().join("dest");
    fs::create_dir(&dest)?;
    let dest = store.register(dest.to_str().unwrap())?;
    let transfer = store.native_call(
        &f.project,
        "task_move",
        &json!({"author":{"kind":"owner"},"task":id,"to_project":dest}),
    )?;
    let moved = &transfer["id"];
    let bytes=store.native_call(&dest,"artifact_read",&json!({"task":moved,"name":"draft/pin.md","revision":info["revision"],"offset":0,"length":512}))?;
    assert_eq!(bytes["sha256"], info["sha256"]);
    assert_eq!(bytes["bytes_base64"], "zrEgc291cmNlIHByb29m");
    let logs = store.timeline(crate::operations::into_arguments(
        json!({"project":dest,"task":moved,"event":["log"]}),
    ))?;
    assert_eq!(logs["items"][0]["text"], "- 2025-05-03 Repeated β");
    assert_eq!(logs["items"][1]["text"], "- 2025-05-02 Repeated β");
    Ok(())
}

#[test]
fn pooled_project_operations_recheck_both_header_values() -> Result<()> {
    let f = Fixture::new()?;
    let ledger = f.start()?;
    f.add(&ledger)?;
    ledger.read_native(&f.project, |_| Ok(()))?;
    ledger.stage_native(&f.project, |_| Ok(()))?;
    let db = Connection::open(f.base.join(database::NAME))?;
    db.pragma_update(None, "application_id", 77)?;
    for result in [
        ledger.read_native(&f.project, |_| Ok(())),
        ledger.stage_native(&f.project, |_| Ok(())),
        ledger.write_native(&f.project, |_| Ok(())),
    ] {
        let error = format!("{:#}", result.expect_err("accepted a changed header"));
        assert!(
            error.contains("unsupported Project database") && error.contains("0000004d"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn dashboard_rows_carry_next_blocked_context_keys_and_oldest_decisions() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let later = Path::new(&f.project).with_file_name("zlater");
    fs::create_dir(&later)?;
    let later = store.register(later.to_str().unwrap())?;
    let owner = json!({"kind":"owner"});
    let add = |project: &str, args: serde_json::Value| -> Result<String> {
        let mut args = args;
        args["author"] = owner.clone();
        Ok(store.native_call(project, "task_add", &args)?["id"]
            .as_str()
            .unwrap()
            .to_owned())
    };
    let root = add(
        &f.project,
        json!({"type":"task","title":"Root","next":"Ship it"}),
    )?;
    store.native_call(
        &f.project,
        "task_update",
        &json!({"author":{"kind":"owner"},"task":root,"status":"in-progress"}),
    )?;
    let middle = add(
        &f.project,
        json!({"type":"milestone","title":"Middle","parent":root}),
    )?;
    let blocked = add(
        &f.project,
        json!({"type":"task","title":"Stuck","parent":middle}),
    )?;
    store.native_call(
        &f.project,
        "task_update",
        &json!({"author":{"kind":"owner"},"task":blocked,"status":"blocked","reason":"Waiting for keys"}),
    )?;
    for index in 0..8 {
        add(
            &later,
            json!({"type":"decision","title":format!("Older {index}")}),
        )?;
    }
    std::thread::sleep(std::time::Duration::from_millis(5));
    for index in 0..8 {
        add(
            &f.project,
            json!({"type":"decision","title":format!("Newer {index}"),"parent":root}),
        )?;
    }
    let overview = store.status_overview(None, None, None, true)?;
    let titles = overview["decisions_open"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["title"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(titles.len(), 12);
    assert!(
        titles[..8].iter().all(|t| t.starts_with("Older")),
        "{titles:?}"
    );
    assert_eq!(overview["more"]["decisions_open"], true);
    let keys = overview["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["key"].clone())
        .collect::<Vec<_>>();
    assert_eq!(keys, [json!("PROJECT"), json!("ZLATER")]);
    let row = &overview["blocked"][0];
    assert_eq!(row["id"], json!(blocked));
    assert_eq!(row["reason"], "Waiting for keys");
    assert!(row["recorded_at"].is_string());
    assert_eq!(
        row["ancestors"],
        json!([{"id":root,"title":"Root"},{"id":middle,"title":"Middle"}])
    );
    let item = overview["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == json!(root))
        .unwrap();
    assert_eq!(item["next"], "Ship it");
    let scoped = store.status_overview(Some(&later), None, None, true)?;
    assert_eq!(scoped["key"], "ZLATER");
    Ok(())
}

#[test]
fn flow_rows_report_context_and_stop_pages_at_the_byte_budget() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let call = |tool: &str, args: serde_json::Value| store.native_call(&f.project, tool, &args);
    let owner = json!({"kind":"owner"});
    let mut parent = serde_json::Value::Null;
    let mut chain = Vec::new();
    for depth in 0..20 {
        let title = format!("{depth} {}", "t".repeat(200));
        parent = call(
            "task_add",
            json!({"type":"task","title":title,"parent":parent,"author":owner}),
        )?["id"]
            .take();
        chain.push(parent.clone());
    }
    call(
        "flow_budget_adopt",
        json!({"author":owner,"task":chain[0],"used":0,"cap":8}),
    )?;
    call("flow_start", json!({"author":owner,"task":chain[0]}))?;
    let mut flows = vec![chain[0].clone()];
    for index in 0..40 {
        let task = call(
            "task_add",
            json!({"type":"task","title":format!("Flow {index}"),"parent":chain[19],"author":owner}),
        )?["id"]
            .take();
        call("flow_start", json!({"author":owner,"task":task}))?;
        if index == 0 {
            call(
                "flow_pass_reserve",
                json!({"author":owner,"task":task,"key":"first","assignment":"Review"}),
            )?;
        }
        call(
            "flow_pause",
            json!({"author":owner,"task":task,"checkpoint":"c".repeat(2000)}),
        )?;
        flows.push(task);
    }
    let refusal = call("flow_pass_assert_idle", json!({"task":chain[0]})).unwrap_err();
    let refusal = refusal.downcast_ref::<crate::error::OriError>().unwrap();
    assert_eq!(
        refusal.detail,
        Some(json!({"passes":[{"key":"first","task_id":flows[1]}],"total":1}))
    );
    let mut seen = Vec::new();
    let mut pages = 0;
    let mut args = json!({});
    loop {
        let page = call("flow_list", args.clone())?;
        let rows = page["items"].as_array().unwrap();
        let row_bytes = rows
            .iter()
            .map(|row| serde_json::to_vec(row).map(|bytes| bytes.len()))
            .sum::<serde_json::Result<usize>>()?;
        assert!(row_bytes <= super::native::PAGE_BYTES, "{row_bytes}");
        // Brackets around the array and one comma between neighbouring rows.
        assert_eq!(
            serde_json::to_vec(&page["items"])?.len(),
            row_bytes + 2 + rows.len().saturating_sub(1)
        );
        pages += 1;
        for row in page["items"].as_array().unwrap() {
            seen.push(row["task_id"].clone());
        }
        if page["next_cursor"].is_null() {
            break;
        }
        args["cursor"] = page["next_cursor"].clone();
    }
    assert!(pages >= 2, "{pages}");
    assert_eq!(seen, flows);
    let rows = call("flow_list", json!({"limit":2}))?;
    let root = &rows["items"][0];
    assert_eq!(
        root["budget"],
        json!({"used":1,"cap":8,"deadline":null,"open":1})
    );
    assert!(root["budget_root"].is_null() && root["ancestors"] == json!([]));
    assert!(root["since"].is_string() && root.get("root").is_none());
    let child = &rows["items"][1];
    assert_eq!(child["budget_root"], chain[0]);
    assert_eq!(child["state"], "paused");
    assert_eq!(child["checkpoint"].as_str().unwrap().chars().count(), 512);
    assert_eq!(child["ancestors_omitted"], 4);
    assert_eq!(child["ancestors"].as_array().unwrap().len(), 16);
    assert_eq!(child["ancestors"][15]["id"], chain[19]);
    assert!(child["budget"].is_null() && child["wait"].is_null() && child["outcome"].is_null());
    let status = call("flow_status", json!({"task":chain[0]}))?;
    assert_eq!(status["budget"]["open"], 1);
    assert_eq!(status["since"], root["since"]);
    Ok(())
}
