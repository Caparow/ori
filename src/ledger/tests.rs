use super::*;

#[test]
fn admission_requires_author_checks() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let mut db = Connection::open(f.base.join("ledger.db"))?;
    assert_eq!(
        db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?,
        2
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
    for version in [3, 5, 6] {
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
    call(
        "task_update",
        json!({"author":{"kind":"owner"},"task":"ORI-D-3","tags":["move"]}),
    )?;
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
    assert_eq!(moved["tags"], json!(["move"]));
    assert_eq!(child["tags"], moved["tags"]);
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

fn assert_no_enclosing_ledger(root: &Path) {
    for dir in root.ancestors() {
        let ledger = project_data(dir).join(database::NAME);
        assert!(
            fs::symlink_metadata(&ledger).is_err(),
            "test root is inside an unregistered project: {}",
            ledger.display()
        );
    }
}

#[test]
fn containing_project_picks_the_deepest_registered_ancestor() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let t = tmp.path().canonicalize()?;
    assert_no_enclosing_ledger(&t);
    for dir in ["ATL/src", "ATL2/src", "BCN/nested/a", "ATL2x"] {
        fs::create_dir_all(t.join(dir))?;
    }
    let text = |name: &str| t.join(name).to_str().unwrap().to_owned();
    let projects = [text("ATL"), text("ATL2"), text("BCN"), text("BCN/nested")];
    let at = |name: &str| containing_project(&t.join(name), &projects);
    assert_eq!(at("ATL2/src")?, Containing::Registered(&projects[1]));
    assert_eq!(at("BCN/nested/a")?, Containing::Registered(&projects[3]));
    assert_eq!(at("BCN")?, Containing::Registered(&projects[2]));
    assert_eq!(at("")?, Containing::Outside);
    assert_eq!(at("ATL2x")?, Containing::Outside);
    assert_eq!(at("none/x")?, Containing::Outside);
    Ok(())
}

#[test]
fn containing_project_stops_at_an_unregistered_project_root() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let t = tmp.path().canonicalize()?;
    assert_no_enclosing_ledger(&t);
    fs::create_dir_all(t.join("BCN/inner/x"))?;
    fs::create_dir_all(t.join("BCN/inner/.ori"))?;
    fs::write(t.join("BCN/inner/.ori").join(database::NAME), b"")?;
    fs::create_dir_all(t.join("BCN/other"))?;
    let projects = [t.join("BCN").to_str().unwrap().to_owned()];
    let at = |name: &str| containing_project(&t.join(name), &projects);
    let inner = Containing::UnregisteredRoot(t.join("BCN/inner"));
    assert_eq!(at("BCN/inner/x")?, inner);
    assert_eq!(at("BCN/inner")?, inner);
    assert_eq!(at("BCN/other")?, Containing::Registered(&projects[0]));
    Ok(())
}

fn exec(store: &Ledger, tool: &str, args: serde_json::Value) -> Result<serde_json::Value> {
    let search =
        crate::search::memory_tests::Memory::new(std::sync::Weak::<Ledger>::new(), String::new());
    store.execute_operation(
        crate::operations::lookup(tool)?,
        args.as_object().unwrap().clone(),
        &search,
    )
}

fn added(store: &Ledger, project: &str, title: &str) -> Result<serde_json::Value> {
    exec(
        store,
        "task_add",
        json!({"project":project,"type":"task","title":title,"author":{"kind":"owner"}}),
    )
}

fn task_count(store: &Ledger, project: &str) -> Result<usize> {
    let page = exec(store, "task_list", json!({"project":project}))?;
    Ok(page["items"].as_array().unwrap().len())
}

fn error_code(error: anyhow::Error) -> (crate::error::ErrorCode, String) {
    let error = crate::error::OriError::project_read(error);
    (error.code, error.message)
}

fn fixture_with_dirs(dirs: &[&str]) -> Result<(Fixture, Ledger)> {
    let f = Fixture::new()?;
    assert_no_enclosing_ledger(Path::new(&f.project).parent().unwrap());
    for dir in dirs {
        fs::create_dir_all(Path::new(&f.project).join(dir))?;
    }
    let store = f.start()?;
    f.add(&store)?;
    Ok((f, store))
}

#[test]
fn operations_resolve_a_subdirectory_to_its_registered_project() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["src/deep"])?;
    let deep = format!("{}/src/deep", f.project);
    let task = added(&store, &deep, "From deep")?;
    assert_eq!(task["project"], f.project.as_str());
    let listed = exec(&store, "task_list", json!({"project":f.project}))?;
    assert_eq!(listed["items"].as_array().unwrap().len(), 1);
    let status = exec(&store, "project_status", json!({"project":deep}))?;
    assert_eq!(status["project"], f.project.as_str());
    Ok(())
}

#[test]
fn an_unregistered_project_root_is_never_skipped() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["inner/x", "inner/.ori"])?;
    fs::write(
        Path::new(&f.project)
            .join("inner/.ori")
            .join(database::NAME),
        b"",
    )?;
    let inner = format!("{}/inner", f.project);
    let error = added(&store, &format!("{inner}/x"), "Skipped").unwrap_err();
    let (code, message) = error_code(error);
    assert_eq!(code, crate::error::ErrorCode::UnregisteredProject);
    assert!(message.contains(&inner), "{message}");
    assert_eq!(task_count(&store, &f.project)?, 0);
    Ok(())
}

#[test]
fn nested_registration_remains_possible_and_takes_precedence() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["nested/x", "src"])?;
    let nested = format!("{}/nested", f.project);
    fs::create_dir_all(project_data(Path::new(&nested)))?;
    assert_eq!(store.register(&nested)?, nested);
    let status = |path: String| exec(&store, "project_status", json!({"project":path}));
    assert_eq!(status(format!("{nested}/x"))?["project"], nested.as_str());
    assert_eq!(
        status(format!("{}/src", f.project))?["project"],
        f.project.as_str()
    );
    Ok(())
}

#[test]
fn an_unreadable_deeper_project_is_never_skipped() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["nested/x"])?;
    let nested = format!("{}/nested", f.project);
    fs::create_dir_all(project_data(Path::new(&nested)))?;
    store.register(&nested)?;
    let ledger = project_data(Path::new(&nested)).join(database::NAME);
    fs::rename(&ledger, ledger.with_file_name("missing-database"))?;
    let error = added(&store, &format!("{nested}/x"), "Lost").unwrap_err();
    assert_eq!(
        error_code(error).0,
        crate::error::ErrorCode::ProjectUnavailable
    );
    assert_eq!(task_count(&store, &f.project)?, 0);
    Ok(())
}

#[test]
fn a_missing_ledger_folder_is_project_unavailable_and_is_not_recreated() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let data = project_data(Path::new(&f.project));
    let moved = data.with_file_name("moved-ledger");
    fs::rename(&data, &moved)?;
    for tool in ["task_list", "project_status"] {
        let error = exec(&store, tool, json!({"project":f.project})).unwrap_err();
        assert_eq!(
            crate::error::OriError::classify(error).code,
            crate::error::ErrorCode::ProjectUnavailable,
            "{tool}"
        );
    }
    let all = exec(&store, "project_status", json!({"all":true}))?;
    let listed = all["projects"].as_array().unwrap();
    assert_eq!(listed.len(), 1, "{all}");
    assert_eq!(listed[0]["project"], f.project.as_str());
    assert_eq!(listed[0]["error"]["code"], "project_unavailable", "{all}");
    assert!(!data.exists());
    Ok(())
}

#[test]
fn root_task_rows_carry_the_same_keys_as_general_task_rows() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let owner = json!({"kind":"owner"});
    let rejected = added(&store, &f.project, "Rejected root")?["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let working = added(&store, &f.project, "Working root")?["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for (task, patch) in [
        (
            &rejected,
            json!({"assignee":"ada","status":"closed","disposition":"rejected"}),
        ),
        (&working, json!({"assignee":"bob","status":"in-progress"})),
    ] {
        let mut args = patch;
        args["project"] = f.project.as_str().into();
        args["task"] = task.as_str().into();
        args["author"] = owner.clone();
        exec(&store, "task_update", args)?;
    }
    let rows = |extra: serde_json::Value| -> Result<std::collections::BTreeMap<String, serde_json::Value>> {
        let mut args = json!({"all":true,"root":true,"view":"all"});
        for (key, value) in extra.as_object().unwrap() {
            args[key] = value.clone();
        }
        let page = exec(&store, "task_list", args)?;
        Ok(page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| (row["id"].as_str().unwrap().to_owned(), row.clone()))
            .collect())
    };
    let root_path = rows(json!({}))?;
    let general_path = rows(json!({"unassigned":false}))?;
    assert_eq!(root_path[&rejected]["disposition"], "rejected");
    assert_eq!(root_path[&rejected]["assignee"], "ada");
    assert_eq!(root_path[&working]["assignee"], "bob");
    let current = rows(json!({"view":"current"}))?;
    assert_eq!(current[&working]["assignee"], "bob");
    let general_current = rows(json!({"view":"current","unassigned":false}))?;
    let [mut left, mut right] = [current[&working].clone(), general_current[&working].clone()];
    for row in [&mut left, &mut right] {
        row.as_object_mut().unwrap().remove("next");
    }
    assert_eq!(left, right);
    for id in [&rejected, &working] {
        let mut root_row = root_path[id].clone();
        let mut general_row = general_path[id].clone();
        for row in [&mut root_row, &mut general_row] {
            row.as_object_mut().unwrap().remove("next");
        }
        assert_eq!(root_row, general_row, "{id}");
    }
    Ok(())
}

#[test]
fn timeline_items_carry_the_previous_disposition_of_a_reopened_task() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let id = added(&store, &f.project, "Lamp")?["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for patch in [
        json!({"status":"closed","disposition":"rejected"}),
        json!({"status":"planned"}),
    ] {
        let mut args = patch;
        args["project"] = f.project.as_str().into();
        args["task"] = id.as_str().into();
        args["author"] = json!({"kind":"owner"});
        exec(&store, "task_update", args)?;
    }
    let page = exec(
        &store,
        "timeline",
        json!({"project":f.project,"event":["status"]}),
    )?;
    let reopen = &page["items"][0];
    assert_eq!(reopen["previous_status"], "closed", "{page}");
    assert_eq!(reopen["previous_disposition"], "rejected", "{page}");
    assert!(
        page["items"][1].get("previous_disposition").is_none(),
        "{page}"
    );
    Ok(())
}

#[test]
fn attention_counts_decisions_blocked_and_waiting_flows() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let call = |tool: &str, mut args: serde_json::Value| {
        args["project"] = f.project.as_str().into();
        args["author"] = json!({"kind":"owner"});
        exec(&store, tool, args)
    };
    let id = |title: &str| -> Result<String> {
        Ok(added(&store, &f.project, title)?["id"]
            .as_str()
            .unwrap()
            .to_owned())
    };
    let open = id("Open")?;
    call(
        "task_add",
        json!({"type":"decision","parent":open,"title":"Which?"}),
    )?;
    let blocked = id("Blocked")?;
    call("task_update", json!({"task":blocked,"status":"blocked"}))?;
    let waiting = id("Waiting")?;
    let rejected = id("Rejected")?;
    for task in [&waiting, &rejected] {
        call("flow_start", json!({"task":task}))?;
        call(
            "flow_await",
            json!({"task":task,"reason":"review","wait_key":format!("key-{task}")}),
        )?;
    }
    call(
        "task_update",
        json!({"task":rejected,"status":"closed","disposition":"rejected"}),
    )?;
    let listed = call("flow_list", json!({"state":"waiting"}))?["items"]
        .as_array()
        .unwrap()
        .len() as i64;
    assert_eq!(listed, 2);

    let project = call("project_status", json!({}))?;
    assert_eq!(project["counts"]["attention"], 2 + listed, "{project}");
    assert_eq!(project["counts"]["waiting_flows"], listed, "{project}");
    let all = exec(&store, "project_status", json!({"all":true}))?;
    assert_eq!(all["counts"]["attention"], 2 + listed, "{all}");
    assert_eq!(all["projects"][0]["attention"], 2 + listed, "{all}");
    assert_eq!(all["counts"]["waiting_flows"], listed, "{all}");
    assert_eq!(all["projects"][0]["waiting_flows"], listed, "{all}");
    assert!(all["projects"][0].get("default_key").is_none());
    assert_eq!(all["counts_complete"], true);

    let second = Path::new(&f.project).with_file_name("second");
    fs::create_dir_all(project_data(&second))?;
    let second = store.register_project(second.to_str().unwrap(), Some("CUSTOM"))?;
    let ledger = project_data(Path::new(&second)).join(database::NAME);
    fs::rename(&ledger, ledger.with_file_name("missing-database"))?;
    let all = exec(&store, "project_status", json!({"all":true}))?;
    assert_eq!(all["counts"]["attention"], 2 + listed, "{all}");
    assert_eq!(all["counts_complete"], false);
    let rows = all["projects"].as_array().unwrap();
    let broken = rows.iter().find(|row| row["project"] == second.as_str());
    let broken = broken.expect("row of the unreadable project");
    assert!(
        broken["error"].is_object() && broken.get("attention").is_none(),
        "{all}"
    );
    assert_eq!(broken.get("key"), Some(&json!(null)), "{broken}");
    assert_eq!(broken["default_key"], "SECOND", "{broken}");
    Ok(())
}

#[test]
fn task_rows_carry_the_state_and_wait_key_of_their_flow() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let call = |tool: &str, mut args: serde_json::Value| {
        args["project"] = f.project.as_str().into();
        args["author"] = json!({"kind":"owner"});
        exec(&store, tool, args)
    };
    let id = |title: &str| -> Result<String> {
        Ok(added(&store, &f.project, title)?["id"]
            .as_str()
            .unwrap()
            .to_owned())
    };
    let (plain, running, waiting) = (id("Plain")?, id("Running")?, id("Waiting")?);
    call("task_update", json!({"task":waiting,"status":"blocked"}))?;
    call(
        "task_add",
        json!({"type":"decision","parent":waiting,"title":"Which?"}),
    )?;
    call("flow_start", json!({"task":running}))?;
    call("flow_start", json!({"task":waiting}))?;
    call(
        "flow_await",
        json!({"task":waiting,"reason":"review","wait_key":"review-key"}),
    )?;
    let row = |page: &serde_json::Value, task: &str| -> serde_json::Value {
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == task)
            .unwrap_or_else(|| panic!("{task} missing from {page}"))
            .clone()
    };
    let expected = [
        (&plain, json!(null), json!(null)),
        (&running, json!("running"), json!(null)),
        (&waiting, json!("waiting"), json!("review-key")),
    ];
    let list = call("task_list", json!({}))?;
    let tree = call("task_list", json!({"tree_context":true,"type":"task"}))?;
    let status = call("project_status", json!({}))?;
    for section in ["blocked", "needs_input"] {
        let item = &status[section][0];
        assert_eq!(item["id"], waiting, "{status}");
        assert_eq!(item["flow_state"], "waiting", "{item}");
        assert_eq!(item["wait_key"], "review-key", "{item}");
    }
    for (task, state, key) in expected {
        for page in [&list, &tree] {
            let item = row(page, task);
            assert_eq!(item["flow_state"], state, "{task}: {item}");
            assert_eq!(item["wait_key"], key, "{task}: {item}");
        }
    }
    Ok(())
}

#[test]
fn a_task_with_a_closed_earlier_flow_appears_once_with_its_current_flow() -> Result<()> {
    use crate::search::{Checkpoint, SearchSource};
    let (f, store) = fixture_with_dirs(&[])?;
    let call = |tool: &str, mut args: serde_json::Value| {
        args["project"] = f.project.as_str().into();
        args["author"] = json!({"kind":"owner"});
        exec(&store, tool, args)
    };
    let task = added(&store, &f.project, "Reflowed")?["id"]
        .as_str()
        .unwrap()
        .to_owned();
    call("task_update", json!({"task":task,"status":"blocked"}))?;
    call("flow_start", json!({"task":task}))?;
    call("flow_close", json!({"task":task,"outcome":"first"}))?;
    call(
        "task_archive",
        json!({"task":task,"archive_disposition":"cancelled"}),
    )?;
    call(
        "task_reopen",
        json!({"task":task,"next":"Again","reason":"New information"}),
    )?;
    call("flow_start", json!({"task":task}))?;
    call(
        "flow_await",
        json!({"task":task,"reason":"review","wait_key":"second-key"}),
    )?;

    let flows = store.read_native(&f.project, |db| {
        Ok(
            db.query_row("SELECT count(*),sum(current) FROM work_flows", [], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            })?,
        )
    })?;
    assert_eq!(flows, (2, 1));

    let list = call("task_list", json!({}))?;
    let rows: Vec<_> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["id"] == task)
        .collect();
    assert_eq!(rows.len(), 1, "{list}");
    assert_eq!(rows[0]["flow_state"], "waiting", "{list}");
    assert_eq!(rows[0]["wait_key"], "second-key", "{list}");

    let status = call("project_status", json!({}))?;
    let items: Vec<_> = ["blocked", "needs_input"]
        .iter()
        .flat_map(|section| status[section].as_array().unwrap())
        .filter(|item| item["id"] == task)
        .collect();
    assert!(!items.is_empty(), "{status}");
    for item in &items {
        assert_eq!(item["flow_state"], "waiting", "{status}");
        assert_eq!(item["wait_key"], "second-key", "{status}");
    }
    for section in ["blocked", "needs_input"] {
        let count = status[section]
            .as_array()
            .unwrap()
            .iter()
            .filter(|item| item["id"] == task)
            .count();
        assert!(count <= 1, "{section}: {status}");
    }

    let mut checkpoint = Checkpoint::default();
    let mut entries = Vec::new();
    loop {
        let batch = store.collect(&f.project, checkpoint)?;
        entries.extend(
            batch
                .changes
                .into_iter()
                .filter_map(|change| change.entry)
                .filter(|entry| entry.label == task),
        );
        if batch.done {
            break;
        }
        checkpoint = batch.next;
    }
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].flow_state.as_deref(), Some("waiting"));
    assert_eq!(entries[0].wait_key.as_deref(), Some("second-key"));
    Ok(())
}

fn damaged_project(damage: impl FnOnce(&Path) -> Result<()>) -> Result<(Fixture, Ledger, String)> {
    let (f, store) = fixture_with_dirs(&[])?;
    let task = added(&store, &f.project, "Kept")?["id"]
        .as_str()
        .unwrap()
        .to_owned();
    drop(store);
    let ledger = project_data(Path::new(&f.project)).join(database::NAME);
    damage(&ledger)?;
    let store = f.start()?;
    Ok((f, store, task))
}

fn assert_project_unavailable(store: &Ledger, project: &str, task: &str) {
    let calls = [
        ("task_list", json!({"project":project})),
        ("project_status", json!({"project":project})),
        (
            "task_add",
            json!({"project":project,"type":"task","title":"New","author":{"kind":"owner"}}),
        ),
        (
            "task_update",
            json!({"project":project,"task":task,"title":"Renamed","author":{"kind":"owner"}}),
        ),
    ];
    for (tool, args) in calls {
        let error = exec(store, tool, args).unwrap_err();
        assert_eq!(
            crate::error::OriError::classify(error).code,
            crate::error::ErrorCode::ProjectUnavailable,
            "{tool}"
        );
    }
    let all = exec(store, "project_status", json!({"all":true})).unwrap();
    assert_eq!(
        all["projects"][0]["error"]["code"], "project_unavailable",
        "{all}"
    );
}

#[test]
fn a_corrupt_or_unreadable_ledger_is_project_unavailable() -> Result<()> {
    let (f, store, task) = damaged_project(|ledger| {
        fs::write(ledger, vec![0x5a; 8192])?;
        for suffix in ["-wal", "-shm"] {
            let mut sidecar = ledger.as_os_str().to_owned();
            sidecar.push(suffix);
            let _ = fs::remove_file(sidecar);
        }
        Ok(())
    })?;
    assert_project_unavailable(&store, &f.project, &task);
    if unsafe { libc::geteuid() } != 0 {
        let (f, store, task) = damaged_project(|ledger| {
            fs::set_permissions(ledger, fs::Permissions::from_mode(0o000))?;
            Ok(())
        })?;
        assert_project_unavailable(&store, &f.project, &task);
        let ledger = project_data(Path::new(&f.project)).join(database::NAME);
        fs::set_permissions(ledger, fs::Permissions::from_mode(0o644))?;
    }
    Ok(())
}

#[test]
fn a_read_only_ledger_refuses_writes_as_project_unavailable() -> Result<()> {
    if unsafe { libc::geteuid() } == 0 {
        return Ok(());
    }
    let (f, store, _) = damaged_project(|ledger| {
        fs::set_permissions(ledger, fs::Permissions::from_mode(0o444))?;
        Ok(())
    })?;
    let error = added(&store, &f.project, "Refused").unwrap_err();
    assert_eq!(
        crate::error::OriError::classify(error).code,
        crate::error::ErrorCode::ProjectUnavailable
    );
    let ledger = project_data(Path::new(&f.project)).join(database::NAME);
    fs::set_permissions(ledger, fs::Permissions::from_mode(0o644))?;
    Ok(())
}

#[test]
fn a_locked_ledger_keeps_its_existing_error_code() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let ledger = project_data(Path::new(&f.project)).join(database::NAME);
    let holder = Connection::open(ledger)?;
    holder.execute_batch("BEGIN EXCLUSIVE")?;
    let error = added(&store, &f.project, "Blocked").unwrap_err();
    assert_eq!(
        crate::error::OriError::classify(error).code,
        crate::error::ErrorCode::Internal
    );
    Ok(())
}

#[test]
fn unmatched_paths_keep_the_unregistered_error() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let parent = Path::new(&f.project).parent().unwrap();
    fs::create_dir_all(parent.join("project2"))?;
    for path in [
        format!("{}/absent", f.project),
        parent.to_str().unwrap().to_owned(),
        format!("{}/project2", parent.display()),
        format!("{}/project/../project2/", parent.display()),
    ] {
        let error = exec(&store, "project_status", json!({"project":path})).unwrap_err();
        let error = crate::error::OriError::classify(error);
        assert_eq!(error.code, crate::error::ErrorCode::UnregisteredProject);
        assert_eq!(error.message, path);
        assert_eq!(error.fix, "Register it with `ori project add PATH`.");
    }
    Ok(())
}

#[test]
fn symlinked_directories_resolve_by_physical_location() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["src"])?;
    let root = Path::new(&f.project).parent().unwrap();
    let link = root.join("link");
    std::os::unix::fs::symlink(Path::new(&f.project).join("src"), &link)?;
    let status = exec(&store, "project_status", json!({"project":link}))?;
    assert_eq!(status["project"], f.project.as_str());
    Ok(())
}

#[test]
fn cursor_from_a_subdirectory_is_refused_after_a_deeper_registration() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["sub"])?;
    let sub = format!("{}/sub", f.project);
    for title in ["One", "Two"] {
        added(&store, &f.project, title)?;
    }
    let page = exec(&store, "task_list", json!({"project":sub,"limit":1}))?;
    let cursor = page["next_cursor"].clone();
    assert!(cursor.is_string(), "{page}");
    fs::create_dir_all(project_data(Path::new(&sub)))?;
    store.register(&sub)?;
    let error = exec(
        &store,
        "task_list",
        json!({"project":sub,"limit":1,"cursor":cursor}),
    )
    .unwrap_err();
    let error = crate::error::OriError::classify(error);
    assert_eq!(error.code, crate::error::ErrorCode::CursorStale);
    assert_eq!(error.message, "project or filters changed");
    Ok(())
}

#[test]
fn move_destination_stays_exact() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["src"])?;
    let task = added(&store, &f.project, "Stay")?;
    let error = exec(
        &store,
        "task_move",
        json!({"project":f.project,"task":task["id"],"to_project":format!("{}/src",f.project),"author":{"kind":"owner"}}),
    )
    .unwrap_err();
    let error = crate::error::OriError::classify(error);
    assert_eq!(error.code, crate::error::ErrorCode::UnregisteredProject);
    Ok(())
}

#[test]
fn timeline_cursor_from_a_subdirectory_is_refused_after_a_deeper_registration() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["sub"])?;
    let sub = format!("{}/sub", f.project);
    for title in ["One", "Two"] {
        added(&store, &f.project, title)?;
    }
    let page = exec(&store, "timeline", json!({"project":sub,"limit":1}))?;
    let cursor = page["next_cursor"].clone();
    assert!(cursor.is_string(), "{page}");
    fs::create_dir_all(project_data(Path::new(&sub)))?;
    store.register(&sub)?;
    let error = exec(
        &store,
        "timeline",
        json!({"project":sub,"limit":1,"cursor":cursor}),
    )
    .unwrap_err();
    let error = crate::error::OriError::classify(error);
    assert_eq!(error.code, crate::error::ErrorCode::CursorStale);
    Ok(())
}

#[test]
fn native_relation_and_flow_state() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let a = added(&store, &f.project, "A")?;
    let b = added(&store, &f.project, "B")?;
    let link = |relation: &str| {
        store.native_call(&f.project,"task_link",&json!({"task":a["id"],"targets":[b["id"]],"relation":relation,"author":{"kind":"owner"}}))
    };
    assert_eq!(
        link("x").unwrap_err().to_string(),
        "invalid_argument: unknown task link type"
    );
    link("block")?;
    let flows = |state: &str| store.native_call(&f.project, "flow_list", &json!({"state":state}));
    assert_eq!(
        flows("x").unwrap_err().to_string(),
        "invalid_argument: unknown flow state"
    );
    flows("running")?;
    flows("")?;
    Ok(())
}

#[tokio::test]
async fn store_refuses_unknown_task_fields() -> Result<()> {
    let f = Fixture::new()?;
    let store = crate::store::Store::with_search(f.start()?, |source, _| {
        std::sync::Arc::new(crate::search::memory_tests::Memory::new(source, f.project))
    });
    for (name, args, message) in [
        (
            "task_add",
            json!({"kind":"improvement"}),
            "unknown field kind",
        ),
        (
            "task_update",
            json!({"references":[]}),
            "unknown field references",
        ),
    ] {
        let error = store
            .call(name, crate::operations::into_arguments(args))
            .await
            .unwrap_err();
        assert_eq!(error.code, crate::error::ErrorCode::InvalidArgument);
        assert_eq!(error.message, message);
    }
    Ok(())
}

#[test]
fn native_and_cross_project_request_keys() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let dst = f.cache.parent().unwrap().join("destination");
    fs::create_dir(&dst)?;
    let dst = dst.to_str().unwrap();
    store.register_project(dst, Some("DST"))?;
    for (tool, mut args) in [
        (
            "task_add",
            json!({"type":"task","title":"A","author":{"kind":"owner"}}),
        ),
        (
            "task_move",
            json!({"task":"PROJECT-T-1","to_project":dst,"author":{"kind":"owner"}}),
        ),
    ] {
        for length in [0, 513, 512] {
            args["request_key"] = "k".repeat(length).into();
            let result = store.native_call(&f.project, tool, &args);
            if length == 512 {
                result?;
            } else {
                assert_eq!(
                    result.unwrap_err().to_string(),
                    "invalid_argument: request key length"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn artifact_read_length_limit() -> Result<()> {
    let operation = crate::operations::lookup("artifact_read")?;
    let validate = |length| {
        let args = json!({"project":"/project","name":"file","length":length});
        operation.validate(args.as_object().unwrap())
    };
    validate(262_144)?;
    assert_eq!(
        validate(262_145).unwrap_err().to_string(),
        "length must be in 0..=262144"
    );
    Ok(())
}

#[test]
fn artifact_upload_chunk_limit() -> Result<()> {
    use base64::{Engine as _, engine::general_purpose::STANDARD};

    let (f, store) = fixture_with_dirs(&[])?;
    let begin = json!({"name":"file","filename":"file","request_key":"upload"});
    let receipt = store.native_call(&f.project, "artifact_upload_begin", &begin)?;
    let bytes = vec![0; 262_145];
    let chunk = json!({"upload":receipt["upload"],"offset":0,
        "sha256":crate::records::digest(&bytes),"bytes_base64":STANDARD.encode(bytes)});
    assert_eq!(
        store
            .native_call(&f.project, "artifact_upload_chunk", &chunk)
            .unwrap_err()
            .to_string(),
        "invalid_argument: chunk exceeds 262144 bytes"
    );
    Ok(())
}

#[test]
fn ledger_page_limits() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    for (tool, max, message) in [
        ("flow_list", 200, "invalid_argument: limit must be 1..200"),
        ("task_list", 256, "invalid_argument: limit must be 1–256"),
        ("dashboard", 100, "invalid_argument: limit must be 1–100"),
    ] {
        let page = |limit| {
            if tool == "dashboard" {
                store.status_overview(None, Some(limit), None, false)
            } else {
                store.native_call(&f.project, tool, &json!({"limit":limit}))
            }
        };
        for limit in [0, max + 1] {
            assert_eq!(page(limit).unwrap_err().to_string(), message);
        }
        page(max)?;
    }
    Ok(())
}

#[test]
fn workspace_cursor_errors() -> Result<()> {
    use crate::error::{ErrorCode, OriError};
    let f = Fixture::new()?;
    let store = f.start()?;
    let error = |token: &str| {
        OriError::classify(
            store
                .root_tasks(&[], &Default::default(), 1, "scope", Some(token))
                .unwrap_err(),
        )
    };
    for token in ["!", "ew", &operation::token("x".repeat(16_384))] {
        let e = error(token);
        assert_eq!(e.code, ErrorCode::CursorInvalid);
        assert_eq!(e.message, "invalid workspace cursor");
    }
    let e = error(&operation::token(json!({"scope":"other","after":false})));
    assert_eq!(e.code, ErrorCode::CursorStale);
    assert_eq!(e.message, "registry or search changed");
    Ok(())
}

#[test]
fn upgrade_recovers_only_recognized_v1_metadata_publications() -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    for phase in ["before", "after", "missing", "foreign", "unknown"] {
        let f = Fixture::new()?;
        let store = f.start()?;
        f.add(&store)?;
        added(&store, &f.project, "Keep")?;
        drop(store);
        let path = f.base.join("ledger.db");
        let meta = f.base.join("ledger.meta");
        let db = Connection::open(&path)?;
        db.execute_batch("DROP TABLE task_tags; PRAGMA user_version=1")?;
        let token: String = db.query_row("SELECT token FROM project_state", [], |r| r.get(0))?;
        drop(db);
        let dir = f.base.join(format!(".ori-ledger-meta-{token}"));
        fs::create_dir(&dir)?;
        let document = fs::read_to_string(&meta)?
            .replace("\"database_format\":2", "\"database_format\":1")
            .replace(env!("CARGO_PKG_VERSION"), "0.2.0");
        let prior = document.replace("0.2.0", "0.1.0");
        fs::write(&meta, &prior)?;
        let stat = meta.metadata()?;
        let stage = dir.join(format!(
            "{}-{}-{}",
            stat.dev(),
            stat.ino(),
            crate::records::digest(&prior)
        ));
        match phase {
            "before" => fs::write(&stage, &document)?,
            "missing" => {
                fs::remove_file(&meta)?;
                fs::write(dir.join("missing"), &document)?;
            }
            "after" => {
                fs::rename(&meta, &stage)?;
                fs::write(&meta, &document)?;
            }
            "foreign" => fs::write(&stage, document.replace("PROJECT", "FOREIGN"))?,
            "unknown" => fs::write(&stage, "not metadata")?,
            _ => unreachable!(),
        }
        let store = f.start()?;
        if matches!(phase, "foreign" | "unknown") {
            let before = fs::read(&stage)?;
            assert!(f.add(&store).is_err());
            assert_eq!(fs::read(&stage)?, before);
            assert_eq!(fs::read_to_string(&meta)?, prior);
            assert_eq!(
                Connection::open(&path)?
                    .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?,
                1
            );
        } else {
            assert_eq!(task_count(&store, &f.project)?, 1);
            assert!(!dir.exists());
            let healed: serde_json::Value = serde_json::from_slice(&fs::read(&meta)?)?;
            assert_eq!(healed["database_format"], 2);
            assert_eq!(healed["ori_version"], env!("CARGO_PKG_VERSION"));
        }
    }
    Ok(())
}

#[test]
fn task_tags_migrate_on_open_and_heal_metadata() -> Result<()> {
    for populated in [true, false] {
        let f = Fixture::new()?;
        let store = f.start()?;
        f.add(&store)?;
        if populated {
            added(&store, &f.project, "Keep")?;
        }
        drop(store);
        let path = f.base.join("ledger.db");
        let meta = f.base.join("ledger.meta");
        let db = Connection::open(&path)?;
        let generation = database::project_generation(&db)?;
        db.pragma_update(None, "user_version", 1)?;
        assert!(database::validate_path_migratable(&path, Role::Project).is_err());
        db.execute_batch("DROP TABLE task_tags")?;
        assert!(database::validate(&db, Role::Project).is_err());
        drop(db);
        let mut old: serde_json::Value = serde_json::from_slice(&fs::read(&meta)?)?;
        old["database_format"] = 1.into();
        for _ in 0..2 {
            fs::write(&meta, old.to_string())?;
            let store = f.start()?;
            assert_eq!(task_count(&store, &f.project)?, usize::from(populated));
            let db = Connection::open(&path)?;
            assert_eq!(database::project_generation(&db)?, generation);
            assert_eq!(
                db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?,
                2
            );
            assert_eq!(db.query_row("SELECT count(*) FROM sqlite_master WHERE type='trigger' AND name LIKE 'corpus_tag_%'",[],|r|r.get::<_,i64>(0))?,3);
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&fs::read(&meta)?)?["database_format"],
                2
            );
        }
        if !populated {
            assert_eq!(generation, 1);
            let input = f.cache.parent().unwrap().join("input");
            fs::create_dir(&input)?;
            fs::write(
                input.join("snapshot.jsonl"),
                r#"{"version":1}
{"author":{"kind":"owner"},"record":"entry","id":"a","type":"task","title":"Imported","status":"planned","tags":["Foo","bar"]}
{"author":{"kind":"owner"},"record":"entry","id":"b","type":"task","title":"Legacy","status":"planned"}
"#,
            )?;
            let store = f.start()?;
            store.import_project(&f.project, &input, 1)?;
            let list = store.native_call(&f.project, "task_list", &json!({}))?;
            let tags = |title: &str| {
                &list["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| row["title"] == title)
                    .unwrap()["tags"]
            };
            assert_eq!(tags("Imported"), &json!(["bar", "foo"]));
            assert_eq!(tags("Legacy"), &json!([]));
        }
    }
    Ok(())
}

#[test]
fn task_tags_scope_and_workspace_counts() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let other = f.cache.parent().unwrap().join("other");
    fs::create_dir(&other)?;
    let other = store.register(other.to_str().unwrap())?;
    for (project, kind, tag) in [
        (&other, "task", "extra"),
        (&f.project, "task", "old"),
        (&f.project, "decision", "choice"),
        (&f.project, "task", "live"),
    ] {
        let added = store.native_call(
            project,
            "task_add",
            &json!({"author":{"kind":"owner"},"type":kind,"title":"Work","tags":["shared",tag]}),
        )?;
        if tag == "old" {
            store.native_call(project,"task_archive",&json!({"author":{"kind":"owner"},"task":added["id"],"archive_disposition":"cancelled"}))?;
        }
    }
    let counts = |mut args: serde_json::Value| {
        args["project"] = json!(f.project);
        store.task_tags(&args)
    };
    assert_eq!(
        counts(json!({}))?["items"][0],
        json!({"tag":"shared","count":2})
    );
    assert_eq!(counts(json!({"view":"all"}))?["items"][0]["count"], 3);
    assert_eq!(counts(json!({"archived":false}))?["items"][0]["count"], 2);
    assert_eq!(
        counts(json!({"active_only":false}))?["items"][0]["count"],
        3
    );
    assert_eq!(
        counts(json!({"view":"archived"}))?["items"][0]["tag"],
        "old"
    );
    assert_eq!(
        counts(json!({"active_only":true,"archived":true}))?["items"],
        json!([])
    );
    assert_eq!(
        counts(json!({"exclude_decisions":true}))?["items"][0]["tag"],
        "live"
    );
    assert!(counts(json!({"view":"current","archived":false})).is_err());
    assert_eq!(
        store.task_tags(&json!({"all":true}))?["items"][0]["count"],
        3
    );
    let list = exec(
        &store,
        "task_list",
        json!({"all":true,"root":true,"tag":["LIVE","shared"]}),
    )?;
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert!(exec(&store, "task_list", json!({"all":true,"tag":[]})).is_err());
    fs::rename(&other, f.cache.parent().unwrap().join("gone"))?;
    assert_eq!(
        store.task_tags(&json!({"all":true}))?["unavailable"][0]["project"],
        other
    );
    Ok(())
}

#[test]
fn project_status_bounds_reviews() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let first = reviewed_task(&store, &f.project, &"é".repeat(600))?;
    let second = reviewed_task(&store, &f.project, "Second")?;
    let third = reviewed_task(&store, &f.project, "Third")?;
    let status = |limit| {
        exec(
            &store,
            "project_status",
            json!({"project":f.project,"limit":limit}),
        )
    };
    let page = status(2)?;
    let rows = page["reviews"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["task_id"], first);
    assert_eq!(rows[1]["task_id"], second);
    assert_eq!(rows[0]["title"], "é".repeat(512));
    assert_eq!(page["more"]["reviews"], true);
    let full = status(3)?;
    assert_eq!(full["reviews"].as_array().unwrap().len(), 3);
    assert_eq!(full["reviews"][2]["task_id"], third);
    assert_eq!(full["more"]["reviews"], false);
    Ok(())
}

fn reviewed_task(store: &Ledger, project: &str, title: &str) -> Result<serde_json::Value> {
    Ok(exec(store,"task_add",json!({"project":project,"author":{"kind":"owner"},"type":"task","title":title,"lens":"tests"}))?["id"].clone())
}

#[test]
fn workspace_reviews_share_one_limit() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["other"])?;
    let other = store.register(&format!("{}/other", f.project))?;
    for project in [&f.project, &other] {
        reviewed_task(&store, project, "First")?;
        reviewed_task(&store, project, "Second")?;
    }
    let page = exec(&store, "project_status", json!({"all":true,"limit":3}))?;
    let rows = page["reviews"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["project"], f.project);
    assert_eq!(rows[1]["project"], f.project);
    assert_eq!(rows[2]["project"], other);
    assert_eq!(rows[2]["title"], "First");
    assert_eq!(page["more"]["reviews"], true);
    Ok(())
}

#[test]
fn reviews_repeat_on_cursor_pages() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    for title in ["First", "Second", "Third"] {
        reviewed_task(&store, &f.project, title)?;
    }
    let mut args = json!({"project":f.project,"limit":1});
    let first = exec(&store, "project_status", args.clone())?;
    assert!(first["next_cursor"].is_string());
    args["cursor"] = first["next_cursor"].clone();
    let second = exec(&store, "project_status", args)?;
    assert_eq!(first["reviews"], second["reviews"]);
    assert_eq!(first["more"]["reviews"], true);
    assert_eq!(first["more"]["reviews"], second["more"]["reviews"]);
    Ok(())
}

#[test]
fn review_text_has_a_length_limit() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let task = added(&store, &f.project, "Review")?;
    for key in ["lens", "revision_reviewed"] {
        for (tool, mut args) in [
            ("task_add", json!({"type":"task","title":"Another"})),
            ("task_update", json!({"task":task["id"]})),
            ("task_log", json!({"task":task["id"],"text":"Reviewed"})),
        ] {
            args["project"] = json!(f.project);
            args["author"] = json!({"kind":"owner"});
            args[key] = json!("é".repeat(512));
            exec(&store, tool, args.clone())?;
            args[key] = json!("é".repeat(513));
            let error = exec(&store, tool, args).expect_err("accepted 513 characters");
            assert_eq!(
                error.to_string(),
                format!("invalid_argument: {key} must be at most 512 characters"),
                "{tool}"
            );
        }
    }
    Ok(())
}

#[test]
fn empty_review_text_clears_like_null() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let task = added(&store, &f.project, "Original")?["id"].clone();
    let update = |args: serde_json::Value| {
        let mut args = args;
        args["project"] = json!(f.project);
        args["task"] = task.clone();
        args["author"] = json!({"kind":"owner"});
        exec(&store, "task_update", args)
    };
    let show = || {
        exec(
            &store,
            "task_show",
            json!({"project":f.project,"task":task}),
        )
    };
    update(json!({"lens":"correctness","revision_reviewed":"abc"}))?;
    update(json!({"lens":"","revision_reviewed":""}))?;
    let history = exec(
        &store,
        "task_history",
        json!({"project":f.project,"task":task}),
    )?;
    let patches: Vec<_> = history["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["type"] == "updated")
        .map(|event| {
            (
                event["patch"]["lens"].clone(),
                event["patch"]["revision_reviewed"].clone(),
            )
        })
        .collect();
    assert!(
        patches.contains(&(serde_json::Value::Null, serde_json::Value::Null)),
        "{history}"
    );
    let detail = show()?;
    assert!(detail["lens"].is_null());
    assert!(detail["revision_reviewed"].is_null());
    update(json!({"lens":""}))?;
    assert_eq!(show()?["revision"], detail["revision"]);
    Ok(())
}

#[test]
fn blank_review_text_clears_like_empty_text() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let task = added(&store, &f.project, "Original")?["id"].clone();
    let call = |tool: &str, mut args: serde_json::Value| {
        args["project"] = json!(f.project);
        args["author"] = json!({"kind":"owner"});
        exec(&store, tool, args)
    };
    call(
        "task_update",
        json!({"task":task,"lens":"correctness","revision_reviewed":"abc"}),
    )?;
    call(
        "task_update",
        json!({"task":task,"lens":"  ","revision_reviewed":" \t"}),
    )?;
    let detail = exec(
        &store,
        "task_show",
        json!({"project":f.project,"task":task}),
    )?;
    assert!(detail["lens"].is_null());
    assert!(detail["revision_reviewed"].is_null());
    let history = exec(
        &store,
        "task_history",
        json!({"project":f.project,"task":task}),
    )?;
    assert!(
        history["events"].as_array().unwrap().iter().any(|event| {
            let patch = event["patch"].as_object();
            patch.is_some_and(|patch| {
                patch.get("lens") == Some(&serde_json::Value::Null)
                    && patch.get("revision_reviewed") == Some(&serde_json::Value::Null)
            })
        }),
        "{history}"
    );
    for key in ["lens", "revision_reviewed"] {
        for blank in ["", "  "] {
            let mut args = json!({"type":"task","title":"Another"});
            args[key] = json!(blank);
            assert_eq!(
                call("task_add", args).unwrap_err().to_string(),
                format!("invalid_argument: missing {key}")
            );
        }
    }
    Ok(())
}

#[test]
fn stored_long_review_text_is_kept() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let task = reviewed_task(&store, &f.project, "Original")?;
    let lens = "é".repeat(600);
    Connection::open(f.base.join("ledger.db"))?.execute(
        "UPDATE work_nodes SET data=json_set(data,'$.review.lens',?)",
        [&lens],
    )?;
    exec(
        &store,
        "task_update",
        json!({"project":f.project,"task":task,"title":"Updated","author":{"kind":"owner"}}),
    )?;
    let detail = exec(
        &store,
        "task_show",
        json!({"project":f.project,"task":task}),
    )?;
    assert_eq!(detail["lens"], lens);
    for (tool, rows) in [("project_status", "reviews"), ("task_list", "items")] {
        let page = exec(&store, tool, json!({"project":f.project}))?;
        assert_eq!(
            page[rows][0]["lens"].as_str().unwrap().chars().count(),
            512,
            "{tool}"
        );
    }
    Ok(())
}

#[test]
fn review_gates_count_blocking_findings_in_the_subtree() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let add = |mut args: serde_json::Value| {
        args["project"] = json!(f.project);
        args["author"] = json!({"kind":"owner"});
        exec(&store, "task_add", args)
    };
    let root = reviewed_task(&store, &f.project, "R")?;
    let child = add(json!({"type":"task","title":"S","parent":root,"lens":"tests"}))?["id"].clone();
    let other = reviewed_task(&store, &f.project, "X")?;
    let check = |expected: serde_json::Value| -> Result<()> {
        let page = exec(&store, "project_status", json!({"project":f.project}))?;
        let counts: Vec<_> = page["reviews"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| json!([row["title"], row["open_blocking_findings"]]))
            .collect();
        assert_eq!(json!(counts), expected);
        Ok(())
    };
    let defect = add(json!({"type":"defect","parent":child,"title":"D","blocking":true}))?;
    check(json!([["R", 1], ["S", 1], ["X", 0]]))?;
    add(json!({"type":"defect","parent":defect["id"],"title":"Nested","blocking":true}))?;
    check(json!([["R", 2], ["S", 2], ["X", 0]]))?;
    add(
        json!({"type":"defect","parent":root,"title":"External","blocking":true,"affected":other}),
    )?;
    check(json!([["R", 2], ["S", 2], ["X", 1]]))?;
    add(json!({"type":"defect","parent":child,"title":"Minor","blocking":false}))?;
    add(
        json!({"type":"defect","parent":child,"title":"Resolved","blocking":true,"finding_status":"Closed"}),
    )?;
    check(json!([["R", 2], ["S", 2], ["X", 1]]))?;
    exec(
        &store,
        "task_update",
        json!({"project":f.project,"author":{"kind":"owner"},"task":child,"status":"closed","disposition":"rejected"}),
    )?;
    check(json!([["R", 0], ["X", 1]]))
}

#[test]
fn review_metadata_rolls_up_and_agent_verdict_changes_reach_recap() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let call = |tool: &str, mut args: serde_json::Value| {
        args["project"] = json!(f.project);
        args["author"] = json!({"kind":"agent","agent":"reviewer","session":"review"});
        exec(&store, tool, args)
    };
    let task = call(
        "task_add",
        json!({"type":"task","title":"Review","status":"blocked","lens":"correctness","verdict":"blocked","revision_reviewed":"abc"}),
    )?;
    let id = &task["id"];
    let show = || call("task_show", json!({"task":id}));
    assert_eq!(show()?["lens"], "correctness");
    assert!(show()?.get("review").is_none());
    assert_eq!(
        call("task_list", json!({}))?["items"][0]["revision_reviewed"],
        "abc"
    );
    for patch in [
        json!({"task":id,"verdict":"almost"}),
        json!({"task":id,"lens":"a\nb"}),
        json!({"task":id,"revision_reviewed":"a\nb"}),
    ] {
        assert!(call("task_update", patch).is_err());
    }
    assert!(
        call(
            "task_add",
            json!({"type":"decision","title":"Which?","lens":"docs"})
        )
        .is_err()
    );
    let finding = call(
        "task_add",
        json!({"type":"defect","parent":id,"title":"Problem","affected":id,"blocking":true,"lens":"tests"}),
    )?;
    let status = call("project_status", json!({}))?;
    assert_eq!(status["blocked"][0]["verdict"], "blocked");
    assert_eq!(status["reviews"][0]["open_blocking_findings"], 1);
    let all = exec(&store, "project_status", json!({"all":true}))?;
    assert_eq!(all["reviews"][1]["project"], f.project);
    assert_eq!(all["reviews"][1]["task_id"], finding["id"]);
    call(
        "task_update",
        json!({"task":finding["id"],"finding_status":"Closed"}),
    )?;
    assert_eq!(
        call("project_status", json!({}))?["reviews"][0]["open_blocking_findings"],
        0
    );
    let log = call(
        "task_log",
        json!({"task":id,"text":"result","lens":"docs","verdict":"pass"}),
    )?;
    assert_eq!(log["event"]["verdict"], "pass");
    assert_eq!(show()?["verdict"], "blocked");
    call(
        "task_update",
        json!({"task":id,"verdict":"changes_requested"}),
    )?;
    call("task_update", json!({"task":id,"title":"Renamed"}))?;
    let recap = call("recap", json!({"event":["updated"]}))?;
    assert_eq!(recap["items"].as_array().unwrap().len(), 1);
    assert_eq!(recap["items"][0]["previous_verdict"], "blocked");
    assert_eq!(recap["items"][0]["new_verdict"], "changes_requested");
    assert_eq!(recap["items"][0]["patch"]["verdict"], "changes_requested");
    call(
        "task_update",
        json!({"task":id,"verdict":null,"lens":null,"revision_reviewed":null}),
    )?;
    assert!(show()?["verdict"].is_null());
    let cleared = show()?["revision"].clone();
    assert_eq!(
        call("task_update", json!({"task":id,"verdict":null}))?["revision"],
        cleared
    );
    assert_eq!(
        call("project_status", json!({}))?["reviews"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        call("recap", json!({"event":["updated"]}))?["items"][0]["previous_verdict"],
        "changes_requested"
    );
    Ok(())
}

#[test]
fn project_remove_is_exact_preserves_data_and_accepts_missing_roots() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["child"])?;
    let task = added(&store, &f.project, "Retained")?;
    let remove = |path: &str| exec(&store, "project_remove", json!({"project":path}));
    assert!(remove(&format!("{}/child", f.project)).is_err());
    exec(&store, "project_status", json!({"project":f.project}))?;
    let mut changes = store.subscribe();
    assert_eq!(
        remove(&f.project)?,
        json!({"project":f.project,"removed":true})
    );
    let change = changes.try_recv()?;
    assert_eq!(change.project, f.project);
    assert_eq!(change.generation, REMOVED_GENERATION);
    assert!(store.projects()?.is_empty());
    assert!(!store.verified.lock().unwrap().contains_key(&f.base));
    assert!(f.base.join(database::NAME).is_file());
    assert!(remove(&f.project).is_err());
    f.add(&store)?;
    assert_eq!(
        exec(
            &store,
            "task_show",
            json!({"project":f.project,"task":task["id"]})
        )?["title"],
        "Retained"
    );
    fs::rename(
        &f.project,
        Path::new(&f.project).with_file_name("relocated"),
    )?;
    assert_eq!(remove(&format!("{}/child/..", f.project))?["removed"], true);
    Ok(())
}

#[test]
fn project_remove_refuses_either_side_of_pending_move() -> Result<()> {
    let (f, store) = fixture_with_dirs(&["other"])?;
    let other = store.register(&format!("{}/other", f.project))?;
    let home = store.home(true)?;
    home.execute(
        "INSERT INTO subtree_moves(id,source,destination,arguments) VALUES('pending',?,?,'{}')",
        params![f.project, other],
    )?;
    for project in [&f.project, &other] {
        let err = exec(&store, "project_remove", json!({"project":project})).unwrap_err();
        assert!(err.to_string().contains("move_in_progress"), "{err}");
    }
    assert_eq!(store.projects()?.len(), 2);
    Ok(())
}

#[test]
fn project_remove_prefers_registered_spelling_to_redirected_root() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let other = f.cache.with_file_name("other");
    fs::create_dir(&other)?;
    let other_id = store.register(other.to_str().unwrap())?;
    fs::create_dir(other.join("child"))?;
    std::os::unix::fs::symlink(other.join("child"), Path::new(&f.project).join("redirect"))?;
    assert!(
        store
            .unregister(&format!("{}/redirect/..", f.project))
            .is_err()
    );
    fs::rename(&f.project, f.cache.with_file_name("old-project"))?;
    std::os::unix::fs::symlink(&other, &f.project)?;
    assert_eq!(store.unregister(&format!("{}/.", f.project))?, f.project);
    assert!(store.unregister(&f.project).is_err());
    assert_eq!(store.projects()?, [other_id]);
    Ok(())
}

#[test]
fn project_remove_during_implicit_repair_stays_removed() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let mut home = store.home(true)?;
    home.execute("DELETE FROM project_files WHERE project=?", [&f.project])?;
    fs::remove_file(f.base.join(".gitignore"))?;
    // Hold the registry write lock until maintenance has passed its initial lookup.
    let tx = home.transaction_with_behavior(TransactionBehavior::Immediate)?;
    std::thread::scope(|scope| -> Result<()> {
        let repair = scope.spawn(|| store.base(&f.project));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
        while !f.base.join(".gitignore").exists() {
            ensure!(std::time::Instant::now() < until, "repair did not begin");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        tx.execute("DELETE FROM projects WHERE project=?", [&f.project])?;
        tx.commit()?;
        let result = repair.join().unwrap();
        assert!(
            store.projects()?.is_empty(),
            "repair resurrected registration"
        );
        assert!(result.is_err());
        Ok(())
    })?;
    f.add(&store)?;
    Ok(())
}
