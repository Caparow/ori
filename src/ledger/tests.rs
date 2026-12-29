use super::*;
use crate::records::{REMOVED_GENERATION, project_labels};

#[test]
fn admission_requires_author_checks() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let mut db = Connection::open(f.base.join("ledger.db"))?;
    assert_eq!(
        db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?,
        3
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
    for version in [4, 5, 6] {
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
    let dst = second_project(&f, &store, "destination")?;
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
    let edges = |page: serde_json::Value| {
        json!(
            page["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| &row["edge"])
                .collect::<Vec<_>>()
        )
    };
    assert_eq!(edges(list(&a)?), json!([expected]));
    assert_eq!(edges(list(&b)?), json!([expected]));
    for invalid in [b.as_str(), "PROJECT-T-999"] {
        assert!(link("task_link", &b, &[&a, invalid], "block").is_err());
    }
    assert_eq!(edges(list(&b)?), json!([expected]));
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
        edges(list(&a)?),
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
        edges(moved_links),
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
    let input = f.snapshot(r#"{"version":1}
{"author":{"kind":"owner"},"record":"entry","id":"ORI-T-2","type":"task","title":"Imported task","status":"planned"}
"#)?;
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
fn project_writes_notify_only_after_a_changed_generation_commits() -> Result<()> {
    use tokio::sync::broadcast::error::TryRecvError;
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let mut changes = store.subscribe();
    let project = &f.project;
    let snapshot = || {
        store.read_native(project, |db| {
            Ok((
                database::project_generation(db)?,
                database::commit_stamp(db)?,
                db.query_row("SELECT count(*) FROM work_events", [], |r| {
                    r.get::<_, i64>(0)
                })?,
                db.query_row("SELECT counter FROM native_clock", [], |r| {
                    r.get::<_, i64>(0)
                })?,
            ))
        })
    };
    let initial = snapshot()?;
    store.stage_native(project, |db| {
        db.execute("UPDATE native_clock SET counter=counter+1", [])?;
        Ok(())
    })?;
    let staged = snapshot()?;
    assert_eq!(staged, (initial.0, initial.1, initial.2, initial.3 + 1));
    store.write_native(project, |_| Ok(()))?;
    let invalid = store.write_native(project, |db| {
        db.execute_batch("PRAGMA defer_foreign_keys=ON; INSERT INTO task_affected VALUES(1,2)")?;
        Ok(())
    });
    assert!(format!("{:#}", invalid.unwrap_err()).contains("FOREIGN KEY constraint failed"));
    assert_eq!(snapshot()?, staged);
    assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));
    let add = || {
        store.native_call(project,"task_add",&json!({"type":"task","title":"Write","desc":"Check revision","author":{"kind":"owner"},"request_key":"published"}))
    };
    let result = add()?;
    assert!(changes.try_recv().is_ok());
    let committed = snapshot()?;
    assert_eq!(committed.0, staged.0 + 1);
    assert_ne!(committed.1, staged.1);
    assert_eq!(committed.2, staged.2 + 1);
    assert_eq!(add()?, result);
    assert_eq!(snapshot()?, committed);
    assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));
    Ok(())
}

#[test]
fn snapshot_binds_affected_entries_to_generated_ids() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let input = f.snapshot(r#"{"version":1}
{"author":{"kind":"owner"},"record":"entry","id":"D97","type":"defect","title":"Target","status":"planned","finding":{"kind":"defect"}}
{"author":{"kind":"owner"},"record":"entry","id":"D98","type":"defect","title":"Issue","status":"planned","finding":{"kind":"defect","affected":"D97"}}
"#)?;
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
        let total = cursor["total"].as_u64().unwrap() as usize;
        while !cursor.is_null() {
            assert_eq!(cursor["offset"], output.len());
            let part = call("task_read", json!({"task":item["id"],"cursor":cursor}))?;
            assert!(!part["text"].as_str().unwrap().is_empty() && output.len() < total);
            output.push_str(part["text"].as_str().unwrap());
            cursor = part["next_cursor"].clone();
        }
        assert_eq!(output.len(), total);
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
    fn snapshot(&self, records: &str) -> Result<std::path::PathBuf> {
        let input = self.cache.parent().unwrap().join("input");
        fs::create_dir(&input)?;
        fs::write(input.join("snapshot.jsonl"), records)?;
        Ok(input)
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
fn current_registry_reopens_without_a_migration_writer() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    let registry = Connection::open(f.cache.join(database::NAME))?;
    let version = || registry.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0));
    assert_eq!(version()?, 1);
    f.add(&store)?;
    drop(store);
    registry.execute_batch("BEGIN IMMEDIATE")?;
    let store = f.start()?;
    assert_eq!(store.projects()?, [f.project.as_str()]);
    registry.execute_batch("ROLLBACK")?;
    assert_eq!(version()?, 1);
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
    database::open(&f.base, Role::Project, true)?.execute(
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
    let db = database::open(&f.base, Role::Project, true)?;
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
    for (key, expected) in [
        ("application_id", "0000004d"),
        ("user_version", "version 77"),
    ] {
        let f = Fixture::new()?;
        let ledger = f.start()?;
        f.add(&ledger)?;
        ledger.read_native(&f.project, |_| Ok(()))?;
        ledger.stage_native(&f.project, |_| Ok(()))?;
        let db = Connection::open(f.base.join(database::NAME))?;
        db.pragma_update(None, key, 77)?;
        for result in [
            ledger.read_native(&f.project, |_| Ok(())),
            ledger.stage_native(&f.project, |_| Ok(())),
            ledger.write_native(&f.project, |_| Ok(())),
        ] {
            let error = format!("{:#}", result.expect_err("accepted a changed header"));
            assert!(
                error.contains("unsupported Project database") && error.contains(expected),
                "{error}"
            );
        }
    }
    Ok(())
}

#[test]
fn dashboard_rows_carry_next_blocked_context_keys_and_oldest_decisions() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let later = second_project(&f, &store, "zlater")?;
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
    for index in 0..8 {
        add(
            &f.project,
            json!({"type":"decision","title":format!("Newer {index}"),"parent":root}),
        )?;
    }
    for (project, time) in [
        (&later, "2026-03-01T10:00:00.000Z"),
        (&f.project, "2026-03-01T10:00:00.001Z"),
    ] {
        store.write_native(project, |db| {
            db.execute(
                "UPDATE entry_status_history SET recorded_at=?1
                 WHERE entry_id IN (SELECT owner FROM task_questions)",
                [time],
            )?;
            Ok(())
        })?;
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
        assert!(pages < flows.len());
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
    let mut listed = seen.clone();
    listed.sort_by_key(|id| flows.iter().position(|flow| flow == id));
    assert_eq!(listed, flows);
    assert_eq!(
        seen[0], flows[0],
        "The running flow precedes the paused ones"
    );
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
fn project_resolve_observes_nearest_root_without_registering() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    f.add(&store)?;
    let inner = Path::new(&f.project).join("inner");
    fs::create_dir_all(inner.join("src"))?;
    let alias = f.cache.join("alias");
    std::os::unix::fs::symlink(inner.join("src"), &alias)?;
    let resolve = |path: &Path| exec(&store, "project_resolve", json!({"directory":path}));
    assert_eq!(
        resolve(&alias)?,
        json!({"root":f.project,"registered":true})
    );
    assert!(!project_data(&inner).exists());
    fs::create_dir(project_data(&inner))?;
    fs::write(project_data(&inner).join(database::NAME), b"")?;
    assert_eq!(resolve(&alias)?, json!({"root":inner,"registered":false}));
    assert_eq!(resolve(&f.cache)?, json!({"root":null,"registered":false}));
    assert_eq!(
        crate::error::OriError::classify(resolve(&inner.join("missing")).unwrap_err()).code,
        crate::error::ErrorCode::UnregisteredProject
    );
    assert!(resolve(Path::new("inner")).is_err());
    assert!(resolve(&project_data(&inner).join(database::NAME)).is_err());
    assert_eq!(store.projects()?, [f.project]);
    Ok(())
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

fn as_owner<'a>(
    store: &'a Ledger,
    project: &'a str,
) -> impl Fn(&str, serde_json::Value) -> Result<serde_json::Value> + 'a {
    move |tool, mut args| {
        args["project"] = project.into();
        args["author"] = json!({"kind":"owner"});
        exec(store, tool, args)
    }
}

pub(super) fn exec(
    store: &Ledger,
    tool: &str,
    args: serde_json::Value,
) -> Result<serde_json::Value> {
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

pub(super) fn registered_project(name: &str) -> Result<(tempfile::TempDir, Ledger, String)> {
    let tmp = tempfile::tempdir()?;
    let ledger = Ledger::open(tmp.path().canonicalize()?.join("home"))?;
    let dir = tmp.path().join(name);
    fs::create_dir(&dir)?;
    let project = ledger.register(dir.to_str().unwrap())?;
    Ok((tmp, ledger, project))
}

pub(super) fn fixture_with_dirs(dirs: &[&str]) -> Result<(Fixture, Ledger)> {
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
fn project_add_registers_before_project_resolution() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    for args in [
        json!({}),
        json!({"project":1}),
        json!({"project":f.project,"key":42}),
    ] {
        let error = exec(&store, "project_add", args).unwrap_err();
        assert_eq!(
            crate::error::OriError::classify(error).code,
            crate::error::ErrorCode::InvalidArgument
        );
    }
    assert!(store.projects()?.is_empty());
    let args = json!({"project":f.project,"key":"PAR"});
    assert_eq!(exec(&store, "project_add", args.clone())?, args);
    Ok(())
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
fn attention_sections_are_disjoint_on_every_page() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "second")?;
    let mut decisions = Vec::new();
    let mut blocked = Vec::new();
    let mut waiting = Vec::new();
    let mut progress = Vec::new();
    for project in [&f.project, &second] {
        let call = as_owner(&store, project);
        let add = |title: &str, kind: &str, status: &str| -> Result<String> {
            let row = call(
                "task_add",
                json!({"type":kind,"title":title,"status":status}),
            )?;
            Ok(row["id"].as_str().unwrap().to_owned())
        };
        let await_reply = |task: String| -> Result<String> {
            call("flow_start", json!({"task":task}))?;
            call("flow_await", json!({"task":task,"reason":"Reply"}))?;
            Ok(task)
        };
        let row = |id| (project.clone(), id);
        decisions.push(row(await_reply(add("Which?", "decision", "in-progress")?)?));
        blocked.push(row(add("Blocked", "task", "blocked")?));
        blocked.push(row(await_reply(add(
            "Blocked waiting",
            "task",
            "blocked",
        )?)?));
        waiting.push(row(await_reply(add("Waiting", "task", "in-progress")?)?));
        let closed = await_reply(add("Closed", "task", "planned")?)?;
        call(
            "task_update",
            json!({"task":closed,"status":"closed","disposition":"rejected"}),
        )?;
        waiting.push(row(closed));
        let answered = await_reply(add("Answered?", "decision", "planned")?)?;
        call("task_answer", json!({"task":answered,"answer":"Yes"}))?;
        waiting.push(row(answered));
        let running = add("Running", "task", "in-progress")?;
        call("flow_start", json!({"task":running}))?;
        call(
            "task_add",
            json!({"type":"task","title":"Child","parent":running,"status":"in-progress"}),
        )?;
        progress.push(row(running));
        progress.push(row(add("Working", "task", "in-progress")?));
        let archived = add("Archived", "task", "in-progress")?;
        call(
            "task_archive",
            json!({"task":archived,"archive_disposition":"cancelled"}),
        )?;
    }
    for scope in [
        json!({"project":f.project}),
        json!({"project":second}),
        json!({"all":true}),
    ] {
        let counts = exec(&store, "project_status", scope.clone())?["counts"].take();
        let mut total = 0;
        for (tool, mut args, count, want) in [
            (
                "task_decisions",
                json!({"state":"open"}),
                Some("open_decisions"),
                &decisions,
            ),
            (
                "task_list",
                json!({"attention":"blocked"}),
                Some("blocked"),
                &blocked,
            ),
            (
                "flow_list",
                json!({"attention":"waiting"}),
                Some("waiting_flows"),
                &waiting,
            ),
            (
                "task_list",
                json!({"root":true,"attention":"in_progress_roots","exclude_decisions":true}),
                None,
                &progress,
            ),
        ] {
            args.as_object_mut()
                .unwrap()
                .extend(scope.as_object().unwrap().clone());
            args["limit"] = 1.into();
            if tool == "task_decisions" && scope["all"] == true {
                args["interleave"] = true.into();
            }
            let mut wanted: Vec<_> = want
                .iter()
                .filter(|(project, _)| scope["all"] == true || scope["project"] == *project)
                .cloned()
                .collect();
            if let Some(field) = count {
                assert_eq!(counts[field], wanted.len(), "{field} {scope}");
                total += wanted.len();
            }
            let mut rows = walk_pages(&store, tool, args.clone())?;
            if count.is_none() {
                args.as_object_mut().unwrap().remove("exclude_decisions");
                assert_eq!(walk_pages(&store, tool, args.clone())?, rows);
            }
            rows.sort();
            wanted.sort();
            assert_eq!(rows, wanted, "{args}");
            if tool == "flow_list" {
                args["state"] = "running".into();
                assert!(walk_pages(&store, tool, args)?.is_empty());
            }
        }
        assert_eq!(counts["attention"], total);
        let mut invalid = scope;
        invalid["attention"] = "in_progress_roots".into();
        assert_eq!(
            error_code(exec(&store, "task_list", invalid).unwrap_err()).0,
            crate::error::ErrorCode::InvalidArgument
        );
    }
    Ok(())
}

#[test]
fn project_labels_use_the_shortest_distinct_path_suffix() {
    let paths = ["/one/api", "/two/api", "/one/web", "/api", "/"].map(str::to_owned);
    let labels = project_labels(&paths);
    assert_eq!(
        paths.each_ref().map(|p| labels[p].as_str()),
        ["one/api", "two/api", "web", "/api", "/"]
    );
}

#[test]
fn words_match_only_id_title_and_workspace_label() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "harbour-side")?;
    let root = added(&store, &f.project, "Parent")?["id"].take();
    let child = exec(
        &store,
        "task_add",
        json!({"project":f.project,"type":"task","parent":root,
        "title":"MÖWE at Harbour-side","author":{"kind":"owner"}}),
    )?["id"]
        .take();
    exec(
        &store,
        "task_note",
        json!({"project":f.project,"task":root,"text":"MÖWE at Harbour","author":{"kind":"owner"}}),
    )?;
    let other = added(&store, &second, "Möwe")?["id"].take();
    let read = |args| exec(&store, "task_list", args);
    for words in [
        "harBOUR\u{2003}möwe",
        "mo\u{308}we harb",
        &format!("{} möwe", child.as_str().unwrap().to_lowercase()),
    ] {
        let page = read(json!({"project":f.project,"words":words}))?;
        assert_eq!(page["items"].as_array().unwrap().len(), 1, "{page}");
        assert_eq!(page["items"][0]["id"], child);
    }
    let tree = read(json!({"project":f.project,"words":"möwe","tree_context":true}))?;
    assert_eq!(tree["items"][0]["id"], root);
    assert_eq!(tree["items"][0]["context"], true);
    assert_eq!(tree["items"][1]["id"], child);
    assert_eq!(tree["items"][1]["context"], false);
    let label_only = added(&store, &second, "Signal")?["id"].take();
    assert_eq!(
        read(json!({"project":second,"words":"harbour-side signal"}))?["items"],
        json!([])
    );
    assert_eq!(
        read(json!({"all":true,"words":"harbour-side signal"}))?["items"][0]["id"],
        label_only
    );
    let roots = read(json!({"all":true,"root":true,"words":"harbour-side signal"}))?;
    assert_eq!(roots["items"][0]["id"], label_only);
    let label_matches = read(json!({"all":true,"words":"harbour-side","tree_context":true}))?;
    assert_eq!(label_matches["items"].as_array().unwrap().len(), 4);
    let query = json!({"all":true,"words":"harbour-side möwe","limit":1});
    let mut continuation = query.clone();
    continuation["cursor"] = read(query.clone())?["next_cursor"].take();
    assert!(continuation["cursor"].is_string());
    let rows = walk_pages(&store, "task_list", query)?;
    assert_eq!(
        rows,
        [
            (second, other.as_str().unwrap().to_owned()),
            (f.project.clone(), child.as_str().unwrap().to_owned())
        ]
    );
    second_project(&f, &store, "new-project")?;
    assert_eq!(
        error_code(read(continuation).unwrap_err()).0,
        crate::error::ErrorCode::CursorStale
    );
    for scope in [json!({"project":f.project}), json!({"all":true})] {
        for mut args in [json!({"tree_context":true}), json!({"words":" \t "})] {
            args.as_object_mut()
                .unwrap()
                .extend(scope.as_object().unwrap().clone());
            assert_eq!(
                error_code(read(args).unwrap_err()).0,
                crate::error::ErrorCode::InvalidArgument
            );
        }
    }
    Ok(())
}

#[test]
fn attention_counts_decisions_blocked_and_waiting_flows() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let call = as_owner(&store, &f.project);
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

pub(super) fn second_project(f: &Fixture, store: &Ledger, name: &str) -> Result<String> {
    let path = Path::new(&f.project).with_file_name(name);
    fs::create_dir(&path)?;
    store.register(path.to_str().unwrap())
}

#[test]
fn status_totals_match_the_decision_and_flow_lists() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "second")?;
    for (project, questions) in [(f.project.as_str(), 3), (second.as_str(), 1)] {
        let call = as_owner(&store, project);
        let branch = added(&store, project, "Branch")?["id"].take();
        for index in 0..questions {
            let question = call(
                "task_add",
                json!({"type":"decision","parent":branch,"title":format!("Q{index}")}),
            )?["id"]
                .take();
            if index == 0 {
                call("task_answer", json!({"task":question,"answer":"Yes"}))?;
            }
        }
        for state in ["running", "paused"] {
            let task = added(&store, project, state)?["id"].take();
            call("flow_start", json!({"task":task}))?;
            if state == "paused" {
                call("flow_pause", json!({"task":task}))?;
                // The closed flow of the reopened task stays stored beside the one that replaces it.
                call("flow_close", json!({"task":task,"outcome":"Done"}))?;
                call(
                    "task_archive",
                    json!({"task":task,"archive_disposition":"cancelled"}),
                )?;
                call("task_reopen", json!({"task":task,"reason":"Again"}))?;
                call("flow_start", json!({"task":task}))?;
                call("flow_pause", json!({"task":task}))?;
            }
        }
        // An archived branch leaves the open list; its questions stay in the full list.
        call(
            "task_archive",
            json!({"task":branch,"archive_disposition":"cancelled"}),
        )?;
        let extra = added(&store, project, "Current")?["id"].take();
        call(
            "task_add",
            json!({"type":"decision","parent":extra,"title":"Open"}),
        )?;
    }
    let listed = |scope: serde_json::Value, state: &str| -> Result<usize> {
        let mut args = scope;
        args["state"] = state.into();
        let page = exec(&store, "task_decisions", args)?;
        Ok(page["items"].as_array().unwrap().len())
    };
    let all = exec(&store, "project_status", json!({"all":true}))?;
    let mut checked = vec![(json!({"all":true}), all["counts"].clone())];
    for (index, project) in [&f.project, &second].into_iter().enumerate() {
        let scope = json!({"project":project});
        let scoped = exec(&store, "project_status", scope.clone())?;
        checked.push((scope.clone(), scoped["counts"].clone()));
        checked.push((scope, all["projects"][index].clone()));
        let states = json!({"running":1,"paused":1});
        assert_eq!(scoped["flow_states"], states);
        assert_eq!(scoped["projects"][0]["flow_states"], states);
        assert_eq!(all["projects"][index]["flow_states"], states);
    }
    assert_eq!(all["flow_states"], json!({"running":2,"paused":2}));
    for (scope, counts) in checked {
        for (field, state) in [
            ("open_decisions", "open"),
            ("answered_decisions", "answered"),
            ("all_decisions", "any"),
        ] {
            assert_eq!(
                counts[field],
                listed(scope.clone(), state)?,
                "{scope} {field}"
            );
        }
    }
    Ok(())
}

#[test]
fn blocked_task_rows_carry_the_context_of_the_attention_rows() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let call = as_owner(&store, &f.project);
    let root = added(&store, &f.project, "Root")?["id"].take();
    let mut parent = root.clone();
    for depth in 0..18 {
        parent = call(
            "task_add",
            json!({"type":"task","parent":parent,"title":format!("Level {depth}")}),
        )?["id"]
            .take();
    }
    let deep = call(
        "task_add",
        json!({"type":"task","parent":parent,"title":"Deep"}),
    )?["id"]
        .take();
    for (task, reason) in [(&deep, "Waiting for keys"), (&root, "Waiting for budget")] {
        call(
            "task_update",
            json!({"task":task,"status":"blocked","reason":reason}),
        )?;
    }
    let fields = [
        "reason",
        "recorded_at",
        "root",
        "ancestors",
        "ancestors_omitted",
    ];
    let attention = call("project_status", json!({}))?["blocked"].take();
    for scope in [json!({"project":f.project}), json!({"all":true})] {
        let mut args = scope;
        args["attention"] = "blocked".into();
        let page = exec(&store, "task_list", args.clone())?;
        let rows = page["items"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        for row in rows {
            let expected = attention
                .as_array()
                .unwrap()
                .iter()
                .find(|item| item["id"] == row["id"])
                .unwrap();
            for field in fields {
                assert_eq!(row.get(field), expected.get(field), "{field}: {row}");
            }
        }
        assert_eq!(rows[1]["ancestors_omitted"], 3);
        assert_eq!(rows[1]["root"], json!({"id":root,"title":"Root"}));
        args["type"] = "task".into();
        args["text"] = "Deep".into();
        args["tree_context"] = true.into();
        args["attention"] = "blocked".into();
        let context = exec(&store, "task_list", args.clone())?;
        let check_rows = |page: &serde_json::Value| {
            let rows = page["items"].as_array().unwrap();
            assert_eq!(rows.len(), 20);
            assert_eq!(rows[0]["id"], root);
            assert!(rows[..19].iter().all(|row| row["context"] == true));
            assert_eq!(rows[19]["id"], deep);
            assert_eq!(rows[19]["context"], false);
        };
        check_rows(&context);
        for row in context["items"].as_array().unwrap() {
            assert_eq!(
                row.get("recorded_at").is_some(),
                row["context"] == false,
                "{row}"
            );
        }
        args.as_object_mut().unwrap().remove("attention");
        let ordinary = exec(&store, "task_list", args)?;
        check_rows(&ordinary);
        for row in ordinary["items"].as_array().unwrap() {
            assert!(fields.iter().all(|field| row.get(field).is_none()), "{row}");
        }
    }
    Ok(())
}

#[test]
fn artifact_versions_continue_from_the_newest_revision() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let call = |tool: &str, mut args: serde_json::Value| {
        args["project"] = f.project.as_str().into();
        exec(&store, tool, args)
    };
    let mut revisions = Vec::new();
    for index in 0..23 {
        let mut args = json!({"name":"Report","author":{"kind":"owner"},
            "location":format!("https://example.org/{index}")});
        if let Some(last) = revisions.last() {
            args["if_revision"] = json!(last);
        }
        revisions.push(call("artifact_link", args)?["revision"].as_i64().unwrap());
    }
    revisions.reverse();
    let read = |limit: Option<u64>| -> Result<Vec<Vec<i64>>> {
        let mut args = json!({"name":"Report","versions":true});
        if let Some(limit) = limit {
            args["limit"] = limit.into();
        }
        let mut pages = Vec::new();
        loop {
            assert!(pages.len() < revisions.len(), "{pages:?}");
            let page = call("artifact_show", args.clone())?;
            assert_eq!(page["revision"], revisions[0]);
            assert_eq!(page["more"], page["next_cursor"].is_string(), "{page}");
            pages.push(
                page["versions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|row| row["revision"].as_i64().unwrap())
                    .collect(),
            );
            if page["next_cursor"].is_null() {
                return Ok(pages);
            }
            args["cursor"] = page["next_cursor"].clone();
        }
    };
    let default = read(None)?;
    assert_eq!(default.iter().map(Vec::len).collect::<Vec<_>>(), [20, 3]);
    assert_eq!(default.concat(), revisions);
    let short = read(Some(10))?;
    assert_eq!(short.iter().map(Vec::len).collect::<Vec<_>>(), [10, 10, 3]);
    assert_eq!(short.concat(), revisions);

    let pin = call(
        "artifact_show",
        json!({"name":"Report","revision":revisions[22],"versions":true}),
    )?;
    assert_eq!(pin["author"], json!({"kind":"owner"}));
    assert!(pin["recorded_at"].is_string());
    let page = pin["versions"].as_array().unwrap();
    assert_eq!(page.len(), 20);
    assert!(page.iter().all(|v| v["revision"] != pin["revision"]));
    let plain = call("artifact_show", json!({"name":"Report"}))?;
    assert!(plain.get("next_cursor").is_none() && plain.get("versions").is_none());
    let first = call(
        "artifact_show",
        json!({"name":"Report","versions":true,"limit":1}),
    )?;
    added(&store, &f.project, "Later change")?;
    let stale = call(
        "artifact_show",
        json!({"name":"Report","versions":true,"limit":1,"cursor":first["next_cursor"]}),
    )
    .unwrap_err();
    assert_eq!(
        crate::error::OriError::classify(stale).code,
        crate::error::ErrorCode::CursorStale
    );
    Ok(())
}

/// More pages than any walk in these tests needs; reached only when a cursor does not advance.
pub(super) const MAX_WALK_PAGES: usize = 200;

/// Rows of every page as (project, ID) pairs.
fn workspace_id(tool: &str, row: &serde_json::Value) -> (String, String) {
    let key = if tool == "flow_list" { "task_id" } else { "id" };
    (
        row["project"].as_str().unwrap().to_owned(),
        row[key].as_str().unwrap().to_owned(),
    )
}

fn remove_titles(db: &Connection) -> Result<()> {
    db.execute("UPDATE work_nodes SET data=json_remove(data,'$.title')", [])?;
    Ok(())
}

fn walk_pages(
    store: &Ledger,
    tool: &str,
    mut args: serde_json::Value,
) -> Result<Vec<(String, String)>> {
    let id = if tool == "flow_list" { "task_id" } else { "id" };
    let limit = args["limit"].as_u64().unwrap() as usize;
    let mut rows = Vec::new();
    for _ in 0..MAX_WALK_PAGES {
        let page = exec(store, tool, args.clone())?;
        let items = page["items"].as_array().unwrap();
        assert!(items.len() <= limit);
        rows.extend(items.iter().map(|row| {
            (
                row["project"]
                    .as_str()
                    .or(args["project"].as_str())
                    .unwrap()
                    .to_owned(),
                row[id].as_str().unwrap().to_owned(),
            )
        }));
        if page["next_cursor"].is_null() {
            return Ok(rows);
        }
        assert_eq!(items.len(), limit, "{page}");
        args["cursor"] = page["next_cursor"].clone();
    }
    panic!("{tool} did not end after {MAX_WALK_PAGES} pages");
}

const PAGE_LIMITS: [u64; 4] = [1, 2, 3, 50];

#[test]
fn flows_list_waiting_running_paused_closed_then_newest_first() -> Result<()> {
    let mut states = crate::vocabulary::FLOW_STATES.to_vec();
    states.push("active");
    assert_eq!(crate::vocabulary::FLOW_FILTERS, states);
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "second")?;
    let (early, late) = ("2026-03-01T10:00:00.000Z", "2026-03-01T10:00:00.001Z");
    let seeds = [
        ("closed", Some(late)),
        ("paused", Some(early)),
        ("running", Some(early)),
        ("running", None),
        ("waiting", Some(early)),
        ("running", Some(early)),
        ("waiting", Some(late)),
        ("running", Some(late)),
        ("closed", Some(early)),
        ("running", Some(early)),
        ("waiting", None),
    ];
    let mut expected = Vec::new();
    for project in [&f.project, &second] {
        let call = as_owner(&store, project);
        for (index, (state, since)) in seeds.into_iter().enumerate() {
            let task = added(&store, project, state)?["id"].take();
            call("flow_start", json!({"task":task}))?;
            match state {
                "waiting" => call("flow_await", json!({"task":task,"reason":"Reply"})),
                "paused" => call("flow_pause", json!({"task":task})),
                "closed" => call("flow_close", json!({"task":task,"outcome":"Done"})),
                _ => Ok(json!(null)),
            }?;
            store.write_native(project, |db| {
                db.execute(
                    "UPDATE work_events SET event=json_set(event,'$.recorded_at',?1)
                    WHERE owner=(SELECT owner FROM task_ids WHERE public_id=?2)",
                    rusqlite::params![since, task.as_str().unwrap()],
                )?;
                Ok(())
            })?;
            let rank = ["waiting", "running", "paused", "closed"]
                .iter()
                .position(|s| *s == state)
                .unwrap();
            expected.push((
                (rank, std::cmp::Reverse(since), index),
                project.clone(),
                task.as_str().unwrap().to_owned(),
            ));
        }
    }
    expected.sort();
    let wanted = |project: Option<&str>, states: std::ops::Range<usize>| -> Vec<_> {
        expected
            .iter()
            .filter(|(key, owner, _)| {
                states.contains(&key.0) && project.is_none_or(|project| project == owner)
            })
            .map(|(_, project, id)| (project.clone(), id.clone()))
            .collect()
    };
    for limit in PAGE_LIMITS {
        for project in [None, Some(f.project.as_str()), Some(second.as_str())] {
            for (state, ranks) in [
                (None, 0..4),
                (Some("active"), 0..3),
                (Some("waiting"), 0..1),
                (Some("running"), 1..2),
                (Some("paused"), 2..3),
                (Some("closed"), 3..4),
            ] {
                let mut args = match project {
                    Some(project) => json!({"project":project}),
                    None => json!({"all":true}),
                };
                args["limit"] = limit.into();
                if let Some(state) = state {
                    args["state"] = state.into();
                }
                assert_eq!(
                    walk_pages(&store, "flow_list", args.clone())?,
                    wanted(project, ranks),
                    "{args}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn flow_lists_follow_a_change_after_an_earlier_read() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let call = as_owner(&store, &f.project);
    let mut tasks = Vec::new();
    for _ in 0..2 {
        let task = added(&store, &f.project, "Flow")?["id"].take();
        call("flow_start", json!({"task":task}))?;
        tasks.push(task.as_str().unwrap().to_owned());
    }
    let states = || -> Result<Vec<_>> {
        let mut lists = Vec::new();
        for args in [json!({"project":f.project}), json!({"all":true})] {
            let page = exec(&store, "flow_list", args)?;
            assert_eq!(page["unavailable"], json!([]));
            lists.push(
                page["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|row| {
                        let field = |name: &str| row[name].as_str().unwrap().to_owned();
                        (field("task_id"), field("state"))
                    })
                    .collect::<Vec<_>>(),
            );
        }
        assert_eq!(lists[0], lists[1]);
        Ok(lists.swap_remove(0))
    };
    let row = |task: usize, state: &str| (tasks[task].clone(), state.to_owned());
    states()?;
    call("flow_pause", json!({"task":tasks[1]}))?;
    assert_eq!(states()?, [row(0, "running"), row(1, "paused")]);
    call("flow_await", json!({"task":tasks[0],"reason":"Reply"}))?;
    assert_eq!(states()?, [row(0, "waiting"), row(1, "paused")]);
    call("flow_close", json!({"task":tasks[0],"outcome":"Done"}))?;
    assert_eq!(states()?, [row(1, "paused"), row(0, "closed")]);
    Ok(())
}

#[test]
fn waiting_flows_mark_the_tasks_listed_as_blocked() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let call = as_owner(&store, &f.project);
    let closed = added(&store, &f.project, "Closed ancestor")?["id"].take();
    let mut tasks = Vec::new();
    for (title, parent, status) in [
        ("Waiting", None, "in-progress"),
        ("Blocked", None, "blocked"),
        ("Blocked below a closed ancestor", Some(&closed), "blocked"),
    ] {
        let mut args = json!({"type":"task","title":title,"status":status});
        if let Some(parent) = parent {
            args["parent"] = parent.clone();
        }
        let task = call("task_add", args)?["id"].take();
        call("flow_start", json!({"task":task}))?;
        call("flow_await", json!({"task":task,"reason":"Reply"}))?;
        tasks.push(task);
    }
    call("task_update", json!({"task":closed,"status":"closed"}))?;
    for scope in [json!({"project":f.project}), json!({"all":true})] {
        let page = exec(&store, "flow_list", scope.clone())?;
        let rows = page["items"].as_array().unwrap();
        let marked = |blocked: bool| -> Vec<_> {
            rows.iter()
                .filter(|row| row["task_blocked"] == blocked)
                .map(|row| row["task_id"].clone())
                .collect()
        };
        assert_eq!(marked(true), [tasks[1].clone()]);
        assert_eq!(marked(false).len(), 2, "{page}");
        let counts = exec(&store, "project_status", scope)?["counts"].take();
        assert_eq!(counts["waiting_flows"], 2);
    }
    Ok(())
}

#[test]
fn workspace_blocked_cursor_detects_changes_in_the_previous_project() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "second")?;
    let owner = json!({"kind":"owner"});
    let add = |project: &str, title: &str, status: &str| {
        exec(
            &store,
            "task_add",
            json!({"project":project,"type":"task","title":title,"status":status,"author":owner}),
        )
    };
    for _ in 0..10 {
        add(&f.project, "Blocked", "blocked")?;
    }
    let x = add(&f.project, "X", "in-progress")?["id"].take();
    add(&second, "Blocked", "blocked")?;
    let progress = exec(
        &store,
        "task_list",
        json!({"all":true,"root":true,"attention":"in_progress_roots","exclude_decisions":true}),
    )?;
    assert_eq!(progress["items"][0]["id"], x);
    let mut args = json!({"all":true,"attention":"blocked","limit":10});
    let first = exec(&store, "task_list", args.clone())?;
    let rows = first["items"].as_array().unwrap();
    assert_eq!(rows.len(), 10);
    assert!(rows.iter().all(|row| row["project"] == f.project));
    assert!(first["next_cursor"].is_string());
    args["cursor"] = first["next_cursor"].clone();
    let unchanged = exec(&store, "task_list", args.clone())?;
    assert_eq!(unchanged["items"].as_array().unwrap().len(), 1);
    assert_eq!(unchanged["items"][0]["project"], second);
    assert!(unchanged["next_cursor"].is_null());
    exec(
        &store,
        "task_update",
        json!({"project":f.project,"task":x,"status":"blocked","author":owner}),
    )?;
    let error = exec(&store, "task_list", args).unwrap_err();
    assert_eq!(error_code(error).0, crate::error::ErrorCode::CursorStale);
    Ok(())
}

#[test]
fn workspace_blocked_cursor_detects_changes_in_the_next_project() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "second")?;
    let owner = json!({"kind":"owner"});
    let add = |project: &str, title: &str, status: &str| {
        exec(
            &store,
            "task_add",
            json!({"project":project,"type":"task","title":title,"status":status,"author":owner}),
        )
    };
    for _ in 0..10 {
        add(&f.project, "Blocked", "blocked")?;
    }
    add(&second, "Blocked", "blocked")?;
    let x = add(&second, "X", "in-progress")?["id"].take();
    let progress = exec(
        &store,
        "task_list",
        json!({"all":true,"root":true,"attention":"in_progress_roots","exclude_decisions":true}),
    )?;
    assert_eq!(progress["items"][0]["id"], x);
    let mut extensions = Vec::new();
    for limit in [10, 9] {
        let mut args = json!({"all":true,"attention":"blocked","limit":limit});
        let first = exec(&store, "task_list", args.clone())?;
        let rows = first["items"].as_array().unwrap();
        assert_eq!(rows.len(), limit);
        assert!(rows.iter().all(|row| row["project"] == f.project));
        assert!(first["next_cursor"].is_string());
        args["cursor"] = first["next_cursor"].clone();
        let unchanged = exec(&store, "task_list", args.clone())?;
        assert_eq!(unchanged["items"].as_array().unwrap().len(), 11 - limit);
        assert!(unchanged["next_cursor"].is_null());
        extensions.push(args);
    }
    exec(
        &store,
        "task_update",
        json!({"project":second,"task":x,"status":"blocked","author":owner}),
    )?;
    for args in extensions {
        let error = exec(&store, "task_list", args).unwrap_err();
        assert_eq!(error_code(error).0, crate::error::ErrorCode::CursorStale);
    }
    Ok(())
}

#[test]
fn task_projects_checks_exact_ids_in_registry_order() -> Result<()> {
    let f = Fixture::new()?;
    let store = f.start()?;
    let other = Path::new(&f.project).with_file_name("another");
    fs::create_dir(&other)?;
    for path in [&f.project, other.to_str().unwrap()] {
        store.register_project(path, Some("SAME"))?;
        added(&store, path, "Same")?;
    }
    let missing = second_project(&f, &store, "missing")?;
    fs::remove_dir_all(project_data(Path::new(&missing)))?;
    let result = exec(
        &store,
        "task_projects",
        json!({"all":true,"task":"SAME-T-1"}),
    )?;
    assert_eq!(result["projects"], json!([other, f.project]));
    assert_eq!(result["unavailable"][0]["project"], missing);
    assert_eq!(
        result["unavailable"][0]["error"]["code"],
        "project_unavailable"
    );
    assert_eq!(
        exec(
            &store,
            "task_projects",
            json!({"project":f.project,"task":"SAME-T-10"})
        )?,
        json!({"projects":[],"unavailable":[]})
    );
    Ok(())
}

#[test]
fn task_projects_propagates_scoped_read_failures() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    fs::remove_dir_all(&f.base)?;
    let result = exec(
        &store,
        "task_projects",
        json!({"project":f.project,"task":"T-1"}),
    );
    assert_eq!(
        error_code(result.unwrap_err()).0,
        crate::error::ErrorCode::ProjectUnavailable
    );
    Ok(())
}

#[test]
fn ordered_workspace_cursor_rejects_duplicate_projects() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    added(&store, &f.project, "First")?;
    added(&store, &f.project, "Second")?;
    let mut args = json!({"all":true,"project_order":[f.project],"limit":1});
    let first = exec(&store, "task_list", args.clone())?;
    assert!(first["next_cursor"].is_string());
    args["cursor"] = first["next_cursor"].clone();
    args["project_order"] = json!([f.project, f.project]);
    assert_eq!(
        error_code(exec(&store, "task_list", args).unwrap_err()).0,
        crate::error::ErrorCode::InvalidArgument
    );
    Ok(())
}

#[test]
fn ordered_workspace_cursor_detects_unregistration() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    added(&store, &f.project, "First")?;
    added(&store, &b, "Second")?;
    let mut args = json!({"all":true,"project_order":[f.project,b],"limit":1});
    let first = exec(&store, "task_list", args.clone())?;
    assert_eq!(first["next_project"], b);
    args["cursor"] = first["next_cursor"].clone();
    store.unregister(&b)?;
    assert_eq!(
        error_code(exec(&store, "task_list", args).unwrap_err()).0,
        crate::error::ErrorCode::CursorStale
    );
    Ok(())
}

#[test]
fn ordered_workspace_pages_bind_order_and_boundary_project() -> Result<()> {
    use crate::error::ErrorCode;
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    let empty = second_project(&f, &store, "empty")?;
    for project in [&f.project, &b] {
        for i in 0..51 {
            exec(
                &store,
                "task_add",
                json!({"project":project,"type":"decision","title":format!("Question {i}"),"author":{"kind":"owner"}}),
            )?;
        }
    }
    for tool in ["task_list", "task_decisions"] {
        let mut args = json!({"all":true,"project_order":[b,empty]});
        if tool == "task_list" {
            args["root"] = true.into();
        }
        for limit in [1, 49, 50, 51] {
            let mut query = args.clone();
            query["limit"] = limit.into();
            let mut seen = 0;
            let mut ids = std::collections::HashSet::new();
            loop {
                let page = exec(&store, tool, query.clone())?;
                assert!(!page["items"].as_array().unwrap().is_empty() && seen < 102);
                assert_eq!(page["unavailable"], json!([]));
                for row in page["items"].as_array().unwrap() {
                    assert_eq!(
                        row["project"],
                        if seen < 51 {
                            b.as_str()
                        } else {
                            f.project.as_str()
                        }
                    );
                    assert!(ids.insert((row["project"].clone(), row["id"].clone())));
                    seen += 1;
                }
                if page["next_cursor"].is_null() {
                    assert!(page["next_project"].is_null());
                    break;
                }
                assert_eq!(
                    page["next_project"],
                    if seen < 51 {
                        b.as_str()
                    } else {
                        f.project.as_str()
                    }
                );
                query["cursor"] = page["next_cursor"].clone();
            }
            assert_eq!(seen, 102);
        }
        let scoped = exec(&store, tool, json!({"project":b,"limit":1}))?;
        assert_eq!(scoped["unavailable"], json!([]));
        assert!(scoped["next_project"].is_null());
        for order in [json!([b, b]), json!(["/unknown"])] {
            assert_eq!(
                error_code(
                    exec(&store, tool, json!({"all":true,"project_order":order})).unwrap_err()
                )
                .0,
                ErrorCode::InvalidArgument
            );
        }
        args["project_order"] = json!([]);
        args["limit"] = 51.into();
        let first = exec(&store, tool, args.clone())?;
        assert_eq!(first["next_project"], b);
        args["cursor"] = first["next_cursor"].clone();
        args["project_order"] = json!([b]);
        assert_eq!(
            error_code(exec(&store, tool, args).unwrap_err()).0,
            ErrorCode::CursorStale
        );
    }
    let c = second_project(&f, &store, "third")?;
    added(&store, &c, "C")?;
    let mut args = json!({"all":true,"project_order":[f.project,b,c],"limit":51});
    args["cursor"] = exec(&store, "task_list", args.clone())?["next_cursor"].clone();
    {
        let db = Connection::open(project_data(Path::new(&b)).join(database::NAME))?;
        db.execute(
            "UPDATE work_nodes SET data=json_remove(data,'$.title') WHERE json_extract(data,'$.title')='Question 0'",
            [],
        )?;
        let page = exec(&store, "task_list", args.clone())?;
        assert_eq!(page["unavailable"][0]["project"], b);
        assert_eq!(page["items"][0]["project"], c);
    }
    repair_task_title(&store, &b, "Question 0")?;
    assert_eq!(
        error_code(exec(&store, "task_list", args.clone()).unwrap_err()).0,
        ErrorCode::CursorStale
    );
    args.as_object_mut().unwrap().remove("cursor");
    args["cursor"] = exec(&store, "task_list", args.clone())?["next_cursor"].clone();
    fs::remove_dir_all(project_data(Path::new(&b)))?;
    assert_eq!(
        error_code(exec(&store, "task_list", args).unwrap_err()).0,
        ErrorCode::CursorStale
    );
    Ok(())
}

fn flows_and_decisions(
    store: &Ledger,
    project: &str,
    count: usize,
) -> Result<Vec<(String, String)>> {
    let call = as_owner(store, project);
    (0..count)
        .map(|_| {
            let task = added(store, project, "Flow")?["id"].take();
            call("flow_start", json!({"task":task}))?;
            let decision = call("task_add", json!({"type":"decision","title":"Which?"}))?;
            Ok((
                task.as_str().unwrap().to_owned(),
                decision["id"].as_str().unwrap().to_owned(),
            ))
        })
        .collect()
}

#[test]
fn workspace_pages_return_a_cursor_only_before_another_row() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    // Projects without rows lie between, and after, the two projects that have rows.
    second_project(&f, &store, "q-empty")?;
    for index in 0..13 {
        second_project(&f, &store, &format!("z-empty-{index}"))?;
    }
    let second = second_project(&f, &store, "second")?;
    for (project, count) in [(&f.project, 4), (&second, 2)] {
        flows_and_decisions(&store, project, count)?;
    }
    let mut failures = Vec::new();
    for (tool, filters) in [
        ("task_decisions", json!({"state":"open"})),
        ("task_decisions", json!({"state":"open","interleave":true})),
        ("task_list", json!({})),
        ("task_list", json!({"status":"planned"})),
        ("task_list", json!({"root":true})),
        ("flow_list", json!({})),
        ("timeline", json!({})),
        ("recap", json!({})),
        ("project_status", json!({})),
    ] {
        let walk = |limit: usize| -> Result<_> {
            let mut args = filters.clone();
            args["all"] = true.into();
            args["limit"] = limit.into();
            let (mut seen, mut sizes) = (Vec::new(), Vec::new());
            loop {
                assert!(sizes.len() < MAX_WALK_PAGES, "{tool} {filters}");
                let mut page = exec(&store, tool, args.clone())?;
                let items: Vec<serde_json::Value> = serde_json::from_value(page["items"].take())?;
                assert!(items.len() <= limit, "{tool} {filters} limit {limit}");
                sizes.push(items.len());
                seen.extend(items);
                if page["next_cursor"].is_null() {
                    return Ok((seen, sizes));
                }
                args["cursor"] = page["next_cursor"].take();
            }
        };
        const ALL_ROWS: usize = 100;
        let (rows, _) = walk(ALL_ROWS)?;
        assert!(rows.len() >= 6, "{tool} {filters}");
        for limit in [4, rows.len(), ALL_ROWS] {
            let (seen, sizes) = walk(limit)?;
            assert_eq!(seen, rows, "{tool} {filters} limit {limit}");
            if sizes.len() != rows.len().div_ceil(limit) {
                failures.push(format!("{tool} {filters} limit {limit}: pages {sizes:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    Ok(())
}

#[test]
fn unreadable_projects_after_the_last_row_are_reported_without_a_cursor() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let broken = second_project(&f, &store, "z-broken")?;
    added(&store, &f.project, "Only")?;
    fs::remove_dir_all(project_data(Path::new(&broken)))?;
    let page = exec(&store, "task_list", json!({"all":true,"limit":1}))?;
    assert_eq!(page["items"].as_array().unwrap().len(), 1);
    assert_eq!(page["unavailable"][0]["project"], broken.as_str(), "{page}");
    assert!(page["next_cursor"].is_null(), "{page}");
    Ok(())
}

#[test]
fn attention_text_ignores_closed_children_in_every_project_order() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let root = exec(
        &store,
        "task_add",
        json!({"project":f.project,"type":"task","title":"Root","status":"in-progress","author":{"kind":"owner"}}),
    )?;
    exec(
        &store,
        "task_add",
        json!({"project":f.project,"type":"task","parent":root["id"],"title":"needle","status":"closed","author":{"kind":"owner"}}),
    )?;
    for mut args in [
        json!({"project":f.project}),
        json!({"all":true,"project_order":[]}),
        json!({"all":true}),
    ] {
        args["root"] = true.into();
        args["text"] = "needle".into();
        let page = exec(&store, "task_list", args.clone())?;
        assert_eq!(page["items"][0]["id"], root["id"], "{args}");
        args["attention"] = "in_progress_roots".into();
        let page = exec(&store, "task_list", args.clone())?;
        assert_eq!(page["items"], json!([]), "{args}");
    }
    Ok(())
}

#[test]
fn scoped_and_merged_roots_apply_the_same_task_filters() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let task = exec(
        &store,
        "task_add",
        json!({"project":f.project,"type":"task","title":"Beacon work",
        "tags":["sky","sea"],"author":{"kind":"owner"}}),
    )?;
    added(&store, &f.project, "Beacon work")?;
    for scope in [json!({"project":f.project}), json!({"all":true})] {
        let mut filters = json!({"root":true,"view":"current","status":"planned","type":"task",
            "tag":["sea","sky"],"text":"beacon","words":"work"});
        filters
            .as_object_mut()
            .unwrap()
            .extend(scope.as_object().unwrap().clone());
        let page = exec(&store, "task_list", filters.clone())?;
        assert_eq!(page["items"].as_array().unwrap().len(), 1);
        assert_eq!(page["items"][0]["id"], task["id"]);
        for (key, value) in [
            ("status", "closed"),
            ("type", "decision"),
            ("view", "archived"),
            ("flow_state", "waiting"),
            ("text", "other"),
            ("words", "other"),
        ] {
            let mut args = filters.clone();
            args[key] = value.into();
            let page = exec(&store, "task_list", args)?;
            assert_eq!(page["items"], json!([]), "{key}");
            assert_eq!(page["unavailable"], json!([]), "{key}");
        }
    }
    Ok(())
}

#[test]
fn workspace_decisions_reread_the_fitting_prefix_at_the_byte_boundary() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "second")?;
    for project in [&f.project, &second] {
        for _ in 0..4 {
            exec(
                &store,
                "task_add",
                json!({"project":project,"type":"decision","title":"Choose",
                "options":vec!["x";20],"author":{"kind":"owner"}}),
            )?;
        }
    }
    let args = json!({"all":true,"state":"open","limit":20});
    let read = |args| exec(&store, "task_decisions", args);
    let mut rows = read(args.clone())?["items"].as_array().unwrap().clone();
    assert_eq!(rows.len(), 8);
    let total =
        |items: &[serde_json::Value]| items.iter().map(|row| row.to_string().len()).sum::<usize>();
    let padding = native::PAGE_BYTES - total(&rows);
    let slots = rows.len() * 20;
    for extra in 0..=1 {
        for (index, row) in rows.iter_mut().enumerate() {
            let options: Vec<_> = (0..20)
                .map(|i| {
                    let slot = index * 20 + i;
                    "x".repeat(
                        1 + (padding + extra) / slots
                            + usize::from(slot < (padding + extra) % slots),
                    )
                })
                .collect();
            for (preview, label) in row["option_previews"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .zip(&options)
            {
                preview["label"] = json!(label);
            }
            store.write_native(row["project"].as_str().unwrap(), |db| {
                assert_eq!(db.execute("UPDATE task_questions SET options=? WHERE owner=(SELECT owner FROM task_ids WHERE public_id=?)",
                    rusqlite::params![json!(options).to_string(),row["id"].as_str().unwrap()])?, 1);
                Ok(())
            })?;
        }
        assert_eq!(total(&rows), native::PAGE_BYTES + extra);
        let page = read(args.clone())?;
        let split = rows.len() - extra;
        assert_eq!(page["items"].as_array().unwrap(), &rows[..split]);
        if extra == 0 {
            assert!(page["next_cursor"].is_null());
        } else {
            assert!(page["next_cursor"].is_string());
            let mut more = args.clone();
            more["cursor"] = page["next_cursor"].clone();
            let tail = read(more)?;
            assert_eq!(tail["items"].as_array().unwrap(), &rows[split..]);
            assert!(tail["next_cursor"].is_null());
        }
    }
    Ok(())
}

#[test]
fn workspace_pages_stop_at_the_byte_limit_across_projects() -> Result<()> {
    const PROJECTS: usize = 8;
    const ROWS: usize = 3;
    let (f, store) = fixture_with_dirs(&[])?;
    let owner = json!({"kind":"owner"});
    let mut projects = vec![f.project.clone()];
    for index in 1..PROJECTS {
        projects.push(second_project(&f, &store, &format!("r-{index}"))?);
    }
    let text = "x".repeat(512);
    // Escaped control characters: one row is larger than a page.
    let oversized = "\u{1}".repeat(512);
    let mut expected = Vec::new();
    for (index, project) in projects.iter().enumerate() {
        for row in 0..ROWS {
            let option = if index == 2 && row == 1 {
                &oversized
            } else {
                &text
            };
            let question = exec(
                &store,
                "task_add",
                json!({"project":project,"type":"decision","title":text,"desc":option,
                    "options":vec![option;20],"author":owner}),
            )?;
            expected.push(question["id"].clone());
        }
    }
    let mut args = json!({"all":true,"state":"open","limit":200});
    let mut seen = Vec::new();
    let mut oversized_pages = 0;
    loop {
        assert!(seen.len() < expected.len(), "{seen:?}");
        let page = exec(&store, "task_decisions", args.clone())?;
        let rows = page["items"].as_array().unwrap();
        assert!(!rows.is_empty());
        let bytes: usize = rows.iter().map(|row| row.to_string().len()).sum();
        if bytes > native::PAGE_BYTES {
            assert_eq!(rows.len(), 1, "{bytes}");
            oversized_pages += 1;
        }
        assert!(!rows.is_empty());
        seen.extend(rows.iter().map(|row| row["id"].clone()));
        if page["next_cursor"].is_null() {
            break;
        }
        args["cursor"] = page["next_cursor"].clone();
    }
    assert_eq!(seen, expected);
    assert_eq!(oversized_pages, 1);
    Ok(())
}

#[test]
fn workspace_cursor_skips_a_decode_failure_first_encountered_on_page_two() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    let c = second_project(&f, &store, "third")?;
    for (project, title) in [(&f.project, "A1"), (&f.project, "A2"), (&b, "B"), (&c, "C")] {
        added(&store, project, title)?;
    }
    let db = Connection::open(project_data(Path::new(&b)).join(database::NAME))?;
    remove_titles(&db)?;

    let page_two = || {
        let mut args = json!({"all":true,"limit":1});
        let first = exec(&store, "task_list", args.clone())?;
        assert_eq!(first["items"][0]["project"], f.project);
        assert_eq!(first["unavailable"], json!([]));
        assert!(first["next_cursor"].is_string());
        args["cursor"] = first["next_cursor"].clone();
        exec(&store, "task_list", args)
    };
    let attempts = [page_two(), page_two()].map(|page| page.map_err(error_code));
    assert!(attempts.iter().all(Result::is_ok), "{attempts:?}");
    for second in attempts.into_iter().flatten() {
        assert_eq!(second["items"][0]["project"], f.project);
        assert_eq!(second["unavailable"][0]["project"], b);
        assert!(second["next_cursor"].is_string());
        let third = exec(
            &store,
            "task_list",
            json!({"all":true,"limit":1,"cursor":second["next_cursor"]}),
        )?;
        assert_eq!(third["items"][0]["project"], c);
        assert_eq!(third["unavailable"], json!([]));
        assert!(third["next_cursor"].is_null());
    }
    Ok(())
}

#[test]
fn workspace_cursor_skips_a_mid_project_lookahead_failure() -> Result<()> {
    check_mid_project_lookahead_failure(json!({"all":true,"limit":1}))
}

#[test]
fn ordered_workspace_cursor_skips_a_mid_project_lookahead_failure() -> Result<()> {
    check_mid_project_lookahead_failure(json!({"all":true,"project_order":[],"limit":1}))
}

fn check_mid_project_lookahead_failure(mut args: serde_json::Value) -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    let c = second_project(&f, &store, "third")?;
    for (title, status) in [("A1", "in-progress"), ("A2", "blocked"), ("A3", "planned")] {
        exec(
            &store,
            "task_add",
            json!({"project":f.project,"type":"task","title":title,"status":status,"author":{"kind":"owner"}}),
        )?;
    }
    added(&store, &b, "B1")?;
    added(&store, &c, "C1")?;
    let db = Connection::open(f.base.join(database::NAME))?;
    assert_eq!(
        db.execute(
            "UPDATE work_nodes SET data=json_remove(data,'$.title') WHERE json_extract(data,'$.title')='A3'",
            [],
        )?,
        1
    );

    let first = exec(&store, "task_list", args.clone())?;
    assert_eq!(first["items"][0]["title"], "A1");
    assert_eq!(first["next_project"], f.project);
    assert_eq!(first["unavailable"], json!([]));
    args["cursor"] = first["next_cursor"].clone();
    let second = exec(&store, "task_list", args.clone())?;
    assert_eq!(second["items"][0]["title"], "B1");
    assert_eq!(second["unavailable"][0]["project"], f.project);
    assert!(second["next_cursor"].is_string());
    args["cursor"] = second["next_cursor"].clone();
    let third = || exec(&store, "task_list", args.clone()).map_err(error_code);
    let attempts = [third(), third()];
    assert!(attempts.iter().all(Result::is_ok), "{attempts:?}");
    for page in attempts.into_iter().flatten() {
        assert_eq!(page["items"][0]["title"], "C1");
        assert_eq!(page["unavailable"], json!([]));
        assert!(page["next_cursor"].is_null());
    }
    Ok(())
}

#[test]
fn workspace_cursor_uses_the_version_from_the_reread() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    let c = second_project(&f, &store, "third")?;
    // Two decisions fit in a page. Only the first of B's two rows fits after A.
    let options = vec!["\u{1}".repeat(240); 20];
    for (project, title) in [
        (&f.project, "Pick A"),
        (&b, "Pick B1"),
        (&b, "Pick B2"),
        (&c, "Pick C1"),
        (&c, "Pick C2"),
    ] {
        exec(
            &store,
            "task_add",
            json!({"project":project,"type":"decision","title":title,"options":options,"author":{"kind":"owner"}}),
        )?;
    }
    // The open reader can finish, but the prefix reread cannot open the ledger.
    let base = project_data(Path::new(&b));
    store.read_native(&b, |db| {
        db.create_scalar_function(
            "ori_fold",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8,
            move |args| {
                let text = args.get::<String>(0)?;
                if text == "Pick B2" {
                    fs::rename(&base, base.with_file_name("offline")).unwrap();
                }
                Ok(crate::records::fold(&text))
            },
        )?;
        Ok(())
    })?;
    let mut args = json!({"all":true,"state":"open","text":"Pick"});
    let first = exec(&store, "task_decisions", args.clone())?;
    assert_eq!(first["items"][0]["title"], "Pick A");
    assert_eq!(first["items"][1]["title"], "Pick C1");
    assert_eq!(first["unavailable"][0]["project"], b);
    assert!(first["next_cursor"].is_string());
    args["cursor"] = first["next_cursor"].clone();
    let second = exec(&store, "task_decisions", args)?;
    assert_eq!(second["items"][0]["title"], "Pick C2");
    assert_eq!(second["unavailable"], json!([]));
    assert!(second["next_cursor"].is_null());
    Ok(())
}

fn repair_task_title(store: &Ledger, project: &str, title: &str) -> Result<()> {
    let before = store.read_native(project, database::commit_stamp)?;
    store.write_native(project, |db| {
        assert_eq!(
            db.execute(
                "UPDATE work_nodes SET data=json_set(data,'$.title',?) WHERE json_extract(data,'$.title') IS NULL",
                [title],
            )?,
            1
        );
        Ok(())
    })?;
    assert_ne!(store.read_native(project, database::commit_stamp)?, before);
    Ok(())
}

#[test]
fn workspace_cursor_skips_a_persistent_read_failure_until_recovery() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    let c = second_project(&f, &store, "third")?;
    let d = second_project(&f, &store, "z-last")?;
    for (project, title) in [(&f.project, "A"), (&b, "B"), (&c, "C"), (&d, "D")] {
        added(&store, project, title)?;
    }
    let db = Connection::open(project_data(Path::new(&b)).join(database::NAME))?;
    remove_titles(&db)?;
    let mut args = json!({"all":true,"limit":1});
    let first = exec(&store, "task_list", args.clone())?;
    assert_eq!(first["items"][0]["title"], "A");
    assert_eq!(first["unavailable"][0]["project"], b);
    args["cursor"] = first["next_cursor"].clone();
    let second = exec(&store, "task_list", args.clone())?;
    assert_eq!(second["items"][0]["title"], "C");
    assert_eq!(second["unavailable"], json!([]));
    assert!(second["next_cursor"].is_string());

    args["cursor"] = second["next_cursor"].clone();
    let third = exec(&store, "task_list", args.clone())?;
    assert_eq!(third["items"][0]["title"], "D");
    assert_eq!(third["unavailable"], json!([]));
    assert!(third["next_cursor"].is_null());

    repair_task_title(&store, &b, "B")?;
    let error = exec(&store, "task_list", args).unwrap_err();
    assert_eq!(error_code(error).0, crate::error::ErrorCode::CursorStale);
    Ok(())
}

#[test]
fn workspace_cursor_skips_a_failed_project_when_the_limit_shrinks() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    for title in ["one", "two", "three"] {
        added(&store, &f.project, title)?;
        added(&store, &b, title)?;
    }
    let db = Connection::open(project_data(Path::new(&f.project)).join(database::NAME))?;
    db.execute(
        &format!(
            "WITH {} UPDATE work_nodes SET data=json_remove(data,'$.title')
            WHERE id=(SELECT id FROM ordered_roots ORDER BY sort_key DESC LIMIT 1)",
            task_order::ROOTS
        ),
        [],
    )?;
    let first = exec(&store, "task_list", json!({"all":true,"limit":2}))?;
    assert_eq!(first["unavailable"][0]["project"], f.project);
    let expected = exec(&store, "task_list", json!({"project":b}))?;
    let rows = expected["items"].as_array().unwrap();
    assert_eq!(first["items"].as_array().unwrap(), &rows[..2]);
    let next = exec(
        &store,
        "task_list",
        json!({"all":true,"limit":1,"cursor":first["next_cursor"]}),
    )?;
    assert_eq!(next["items"][0]["project"], b);
    assert_eq!(next["items"].as_array().unwrap(), &rows[2..]);
    assert_eq!(next["unavailable"], json!([]));
    assert!(next["next_cursor"].is_null());
    Ok(())
}

#[test]
fn workspace_cursor_expires_when_a_failed_task_read_recovers() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    let c = second_project(&f, &store, "third")?;
    added(&store, &f.project, "A")?;
    added(&store, &b, "B")?;
    added(&store, &c, "C")?;

    // Fail title decoding after the version read without advancing the ledger.
    let db = Connection::open(project_data(Path::new(&b)).join(database::NAME))?;
    remove_titles(&db)?;
    let mut args = json!({"all":true,"limit":1});
    let page = exec(&store, "task_list", args.clone())?;
    assert_eq!(page["items"][0]["title"], "A");
    assert_eq!(page["unavailable"][0]["project"], b);
    assert!(page["next_cursor"].is_string());

    repair_task_title(&store, &b, "B")?;
    assert_eq!(task_count(&store, &b)?, 1);
    args["cursor"] = page["next_cursor"].clone();
    let error = exec(&store, "task_list", args).unwrap_err();
    assert_eq!(error_code(error).0, crate::error::ErrorCode::CursorStale);
    Ok(())
}

#[test]
fn workspace_walks_report_an_unreadable_project_once() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let broken = second_project(&f, &store, "q-broken")?;
    let second = second_project(&f, &store, "second")?;
    let mut expected = Vec::new();
    for project in [&f.project, &second] {
        for (flow, decision) in flows_and_decisions(&store, project, 2)? {
            expected.push((project.clone(), flow, decision));
        }
    }
    fs::remove_dir_all(project_data(Path::new(&broken)))?;
    for (tool, filters) in [
        ("task_decisions", json!({"state":"open"})),
        ("task_decisions", json!({"state":"open","interleave":true})),
        ("task_list", json!({"root":true})),
        ("flow_list", json!({})),
    ] {
        let mut args = filters;
        args["all"] = true.into();
        args["limit"] = 1.into();
        let mut readable = Vec::new();
        let mut wanted = Vec::new();
        for (project, flow, decision) in &expected {
            if tool != "task_decisions" {
                wanted.push((project.clone(), flow.clone()));
            }
            if tool != "flow_list" {
                wanted.push((project.clone(), decision.clone()));
            }
        }
        let mut unavailable = Vec::new();
        for page in 0.. {
            assert!(page < MAX_WALK_PAGES, "{tool}");
            let mut page = exec(&store, tool, args.clone())?;
            readable.extend(
                page["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|row| workspace_id(tool, row)),
            );
            unavailable.append(page["unavailable"].as_array_mut().unwrap());
            if page["next_cursor"].is_null() {
                break;
            }
            args["cursor"] = page["next_cursor"].take();
        }
        readable.sort();
        wanted.sort();
        assert_eq!(readable, wanted, "{tool}");
        assert_eq!(unavailable.len(), 1, "{args}: {unavailable:?}");
        assert_eq!(unavailable[0]["project"], broken.as_str());
    }
    Ok(())
}

#[test]
fn a_false_interleave_continues_the_default_list() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    for _ in 0..2 {
        exec(
            &store,
            "task_add",
            json!({"project":f.project,"type":"decision","title":"Which?","author":{"kind":"owner"}}),
        )?;
    }
    for scope in [json!({"all":true}), json!({"project":f.project})] {
        let mut omitted = scope;
        omitted["state"] = "open".into();
        omitted["limit"] = 1.into();
        let mut explicit = omitted.clone();
        explicit["interleave"] = false.into();
        let first = exec(&store, "task_decisions", omitted.clone())?;
        assert_eq!(exec(&store, "task_decisions", explicit.clone())?, first);
        assert!(first["next_cursor"].is_string());
        let mut continued = Vec::new();
        for args in [&mut omitted, &mut explicit] {
            args["cursor"] = first["next_cursor"].clone();
            let second = exec(&store, "task_decisions", args.clone())?;
            assert_eq!(second["items"].as_array().unwrap().len(), 1, "{args}");
            assert_ne!(second["items"][0]["id"], first["items"][0]["id"]);
            assert!(second["next_cursor"].is_null());
            continued.push(second);
        }
        assert_eq!(continued[0], continued[1]);
    }
    Ok(())
}

#[test]
fn dashboard_limits_decisions_after_ordering_by_creation_time() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let mut last = serde_json::Value::Null;
    for index in 0..=super::timeline::OVERVIEW {
        last = store.native_call(&f.project, "task_add",
            &json!({"type":"decision","title":format!("Decision {index}"),"author":{"kind":"owner"}}))?["id"].take();
    }
    store.write_native(&f.project, |db| {
        db.execute(
            "UPDATE entry_status_history SET recorded_at='2000-01-01T00:00:00.000Z'
             WHERE entry_id=(SELECT owner FROM task_ids WHERE public_id=?1)",
            [last.as_str().unwrap()],
        )?;
        Ok(())
    })?;
    let dashboard = store.status_overview(None, None, None, true)?;
    let page = exec(
        &store,
        "task_decisions",
        json!({"all":true,"state":"open","interleave":true,"limit":super::timeline::OVERVIEW}),
    )?;
    let ids = |rows: &serde_json::Value| {
        rows.as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(page["items"][0]["id"], last);
    assert_eq!(ids(&dashboard["decisions_open"]), ids(&page["items"]));
    Ok(())
}

#[test]
fn interleaved_decisions_run_oldest_first_across_projects() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "second")?;
    let times = [
        Some("2026-03-01T10:00:00.002Z"),
        Some("2026-03-01T10:00:00.001Z"),
        None,
        Some("2026-03-01T10:00:00.001Z"),
        Some("2026-03-01T10:00:00.000Z"),
        None,
        Some("2026-03-01T10:00:00.001Z"),
    ];
    let mut expected = Vec::new();
    for project in [&second, &f.project] {
        let call = as_owner(&store, project);
        for time in times {
            let question = call("task_add", json!({"type":"decision","title":"Which?"}))?["id"]
                .as_str()
                .unwrap()
                .to_owned();
            store.write_native(project, |db| {
                db.execute(
                    "UPDATE entry_status_history SET recorded_at=?1
                    WHERE entry_id=(SELECT owner FROM task_ids WHERE public_id=?2)",
                    rusqlite::params![time, question],
                )?;
                Ok(())
            })?;
            expected.push(((time.is_none(), time), project.clone(), question));
        }
        let answered = call("task_add", json!({"type":"decision","title":"Which?"}))?;
        call(
            "task_answer",
            json!({"task":answered["id"],"answer":"This"}),
        )?;
        call("task_add", json!({"type":"decision","title":"Other"}))?;
        let archived = added(&store, project, "Archived")?["id"].take();
        call(
            "task_add",
            json!({"type":"decision","title":"Which?","parent":archived}),
        )?;
        call(
            "task_archive",
            json!({"task":archived,"archive_disposition":"cancelled"}),
        )?;
    }
    expected.sort();
    let expected = expected
        .into_iter()
        .map(|(_, project, id)| (project, id))
        .collect::<Vec<_>>();
    let args = json!({"all":true,"state":"open","interleave":true,"text":"which"});
    for limit in PAGE_LIMITS {
        let mut args = args.clone();
        args["limit"] = limit.into();
        assert_eq!(walk_pages(&store, "task_decisions", args)?, expected);
    }
    let mut listed = exec(&store, "task_decisions", args)?["items"].take();
    assert_eq!(listed.as_array().unwrap().len(), expected.len());
    for (row, (project, id)) in listed.as_array().unwrap().iter().zip(&expected) {
        assert_eq!(row["project"], *project);
        assert_eq!(row["id"], *id);
    }
    listed
        .as_array_mut()
        .unwrap()
        .sort_by(super::dashboard::oldest_first);
    let sorted: Vec<_> = listed.as_array().unwrap().iter().collect();
    assert!(
        sorted
            .iter()
            .zip(&expected)
            .all(|(row, (project, id))| row["project"] == *project && row["id"] == *id)
    );
    Ok(())
}

#[test]
fn workspace_cursors_with_skipped_projects_are_stale_for_a_single_project() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    added(&store, &f.project, "A")?;
    added(&store, &b, "B1")?;
    added(&store, &b, "B2")?;
    let db = Connection::open(f.base.join(database::NAME))?;
    remove_titles(&db)?;
    for op in ["project_status", "task_list"] {
        let first = exec(&store, op, json!({"all":true,"limit":1}))?;
        assert_eq!(first["items"][0]["project"], b, "{first}");
        assert!(first["next_cursor"].is_string());
        let error = exec(
            &store,
            op,
            json!({"project":b,"cursor":first["next_cursor"]}),
        )
        .unwrap_err();
        assert_eq!(
            error_code(error).0,
            crate::error::ErrorCode::CursorStale,
            "{op}"
        );
    }
    Ok(())
}

#[test]
fn workspace_skips_unsupported_headers_but_direct_requests_refuse() -> Result<()> {
    for pragma in ["user_version", "application_id"] {
        let (f, store) = fixture_with_dirs(&[])?;
        let other = second_project(&f, &store, "good")?;
        let task = added(&store, &other, "Visible")?["id"].take();
        store.native_call(
            &other,
            "flow_start",
            &json!({"task":task,"author":{"kind":"owner"}}),
        )?;
        store.native_call(&other,"task_add",&json!({"parent":task,"type":"decision","title":"Open?", "options":["1","2"],"author":{"kind":"owner"}}))?;
        let db = Connection::open(f.base.join(database::NAME))?;
        db.pragma_update(None, pragma, 9000)?;
        assert!(exec(&store, "project_status", json!({"project":f.project})).is_err());
        for (op, args) in [
            ("project_status", json!({"all":true})),
            ("task_list", json!({"all":true})),
            ("task_list", json!({"all":true,"root":true})),
            ("task_decisions", json!({"all":true})),
            ("task_decisions", json!({"all":true,"interleave":true})),
            ("flow_list", json!({"all":true})),
        ] {
            let page = exec(&store, op, args)?;
            assert_eq!(page["items"][0]["project"], other, "{op} {page}");
            let errors = if op == "project_status" {
                assert_eq!(page["counts_complete"], false);
                assert_eq!(page["counts"]["open_tasks"], 1);
                &page["projects"]
            } else {
                &page["unavailable"]
            };
            let failed = errors
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r.get("error").is_some())
                .collect::<Vec<_>>();
            assert_eq!(failed.len(), 1, "{page}");
            assert_eq!(failed[0]["project"], f.project);
            assert_eq!(failed[0]["error"]["code"], "invalid_argument");
        }
    }
    Ok(())
}

#[test]
fn workspace_timeline_keeps_observed_version_when_rows_are_unreadable() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let other = second_project(&f, &store, "good")?;
    added(&store, &other, "First")?;
    added(&store, &other, "Second")?;
    added(&store, &f.project, "Malformed")?;
    let db = Connection::open(f.base.join(database::NAME))?;
    db.execute(
        "UPDATE work_events SET event=json_set(event,'$.type',7)",
        [],
    )?;
    let mut args = json!({"all":true,"limit":1});
    let mut ids = std::collections::BTreeSet::new();
    let mut resume = args.clone();
    for index in 0..2 {
        let page = exec(&store, "timeline", args.clone())?;
        if index == 0 {
            resume["cursor"] = page["next_cursor"].clone();
        }
        assert_eq!(page["items"][0]["project"], other, "{page}");
        assert!(ids.insert(page["items"][0]["event_id"].as_str().unwrap().to_owned()));
        assert_eq!(page["unavailable"][0]["project"], f.project);
        args["cursor"] = page["next_cursor"].clone();
    }
    assert!(args["cursor"].is_null());
    db.execute(
        "UPDATE work_events SET event=json_set(event,'$.type','created')",
        [],
    )?;
    let error = exec(&store, "timeline", resume).unwrap_err();
    assert_eq!(error_code(error).0, crate::error::ErrorCode::CursorStale);
    Ok(())
}

#[test]
fn workspace_only_nonclosed_flows_or_open_ordinary_roots_are_active() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let task = added(&store, &f.project, "Root")?["id"].take();
    let write = |tool: &str, extras: serde_json::Value| {
        let mut args = json!({"task":task,"author":{"kind":"owner"}});
        args.as_object_mut()
            .unwrap()
            .extend(extras.as_object().unwrap().clone());
        store.native_call(&f.project, tool, &args)
    };
    write("flow_start", json!({}))?;
    write("task_update", json!({"status":"closed"}))?;
    for (op, args, state) in [
        ("flow_status", json!({}), "running"),
        ("flow_pause", json!({}), "paused"),
        ("flow_resume", json!({}), "running"),
        ("flow_await", json!({"reason":"Owner"}), "waiting"),
        ("flow_close", json!({"outcome":"Done"}), "closed"),
    ] {
        write(op, args)?;
        let page = exec(&store, "project_status", json!({"all":true}))?;
        assert_eq!(page["counts"]["open_tasks"], 0);
        assert_eq!(page["flow_states"][state], 1);
        assert_eq!(
            page["counts"]["running_flows"],
            u64::from(state == "running")
        );
        assert_eq!(
            page["counts"]["active_projects"],
            u64::from(state != "closed")
        );
    }
    Ok(())
}

#[test]
fn workspace_overview_excludes_decisions_even_with_an_open_root() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    store.native_call(
        &f.project,
        "task_add",
        &json!({"type":"decision","title":"Open?", "options":["1","2"],"author":{"kind":"owner"}}),
    )?;
    let task = added(&store, &f.project, "Root")?["id"].take();
    let page = exec(&store, "project_status", json!({"all":true}))?;
    assert_eq!(page["counts"]["open_tasks"], 1);
    assert_eq!(page["counts"]["open_decisions"], 1);
    for rows in ["items", "priority_items"] {
        assert_eq!(page[rows].as_array().unwrap().len(), 1, "{rows}");
        assert_eq!(page[rows][0]["id"], task);
    }
    Ok(())
}

#[test]
fn workspace_decisions_use_instants_instead_of_allocation_or_fraction_width() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let db = Connection::open(f.base.join(database::NAME))?;
    let make = |title: &str, at: &str| -> Result<String> {
        let id = store.native_call(
            &f.project,
            "task_add",
            &json!({"type":"decision","title":title,"options":["1","2"],"author":{"kind":"owner"}}),
        )?["id"]
            .as_str()
            .unwrap()
            .to_owned();
        db.execute("UPDATE entry_status_history SET recorded_at=? WHERE entry_id=(SELECT owner FROM task_ids WHERE public_id=?)",params![at,id])?;
        Ok(id)
    };
    let later = make("Later", "2026-01-01T00:00:00.123500000Z")?;
    let earlier = make("Earlier", "2026-01-01T00:00:00.123Z")?;
    let mut mismatches = vec![];
    for args in [
        json!({"project":f.project}),
        json!({"all":true,"interleave":true}),
    ] {
        let page = exec(&store, "task_decisions", args.clone())?;
        if page["items"][0]["id"] != earlier {
            mismatches.push(args);
        }
    }
    let status = exec(&store, "project_status", json!({"all":true}))?;
    if status["decisions_open"][0]["id"] != earlier {
        mismatches.push(json!("overview"));
    }
    db.execute("UPDATE work_events SET event=json_set(event,'$.recorded_at','2026-01-01T00:00:00.123Z') WHERE owner=(SELECT owner FROM task_ids WHERE public_id=?)",[&later])?;
    store.native_call(
        &f.project,
        "task_note",
        &json!({"task":later,"text":"Later","author":{"kind":"owner"}}),
    )?;
    db.execute("UPDATE work_events SET event=json_set(event,'$.recorded_at','2026-01-01T00:00:00.123500000Z') WHERE json_extract(event,'$.type')='note'",[])?;
    let detail = store.native_call(&f.project, "task_show", &json!({"task":later}))?;
    if detail["updated_at"] != "2026-01-01T00:00:00.123500000Z" {
        mismatches.push(detail["updated_at"].clone());
    }
    for (task, time) in [
        (&later, "2026-01-02T00:00:00.123500000Z"),
        (&earlier, "2026-01-02T00:00:00.123Z"),
    ] {
        store.native_call(
            &f.project,
            "task_answer",
            &json!({"task":task,"answer":1,"author":{"kind":"owner"}}),
        )?;
        db.execute("UPDATE work_events SET event=json_set(event,'$.recorded_at',?1) WHERE owner=(SELECT owner FROM task_ids WHERE public_id=?2) AND json_extract(event,'$.type')='task_answer'",params![time,task])?;
    }
    let answered = exec(
        &store,
        "task_decisions",
        json!({"project":f.project,"state":"answered","limit":1}),
    )?;
    if answered["items"][0]["id"] != later {
        mismatches.push(json!("answered"));
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
    Ok(())
}

pub(crate) type ProjectAction = Box<dyn FnOnce(&Ledger, &str) -> Result<()> + Send>;

#[test]
fn workspace_transfer_between_participants_does_not_duplicate_or_omit_rows() -> Result<()> {
    let mut mismatches = vec![];
    for reverse in [false, true] {
        for (op, args) in [
            ("project_status", json!({"all":true})),
            ("task_list", json!({"all":true})),
            ("task_list", json!({"all":true,"root":true})),
            ("task_decisions", json!({"all":true})),
            ("task_decisions", json!({"all":true,"interleave":true})),
            ("flow_list", json!({"all":true})),
            ("task_tags", json!({"all":true})),
            ("task_projects", json!({})),
        ] {
            for resumed in [false, true] {
                if resumed && matches!(op, "task_tags" | "task_projects") {
                    continue;
                }
                let (f, store) = fixture_with_dirs(&[])?;
                let dir = Path::new(&f.project).with_file_name("second");
                fs::create_dir(&dir)?;
                let second = store.register_project(dir.to_str().unwrap(), Some("PROJECT"))?;
                let writer = Ledger::open(f.cache.parent().unwrap().join("second-home"))?;
                writer.register(&f.project)?;
                writer.register(&second)?;
                let (src, dst) = if reverse {
                    (&second, &f.project)
                } else {
                    (&f.project, &second)
                };
                let branch = |title: &str| -> Result<_> {
                    let task=exec(&writer,"task_add",
                json!({"project":src,"type":"task","title":title,"tags":["one"],"author":{"kind":"owner"}})
            )?["id"].take();
                    writer.native_call(src,"task_add",
                &json!({"parent":task,"type":"decision","title":"Move?", "options":["Yes","No"],"author":{"kind":"owner"}})
            )?;
                    writer.native_call(
                        src,
                        "flow_start",
                        &json!({"task":task,"author":{"kind":"owner"}}),
                    )?;
                    Ok(task)
                };
                let task = branch("Move")?;
                let mut args = args.clone();
                if op == "task_projects" {
                    args["task"] = task.clone();
                }
                if resumed {
                    branch("Stay")?;
                    args["limit"] = 1.into();
                    let page = exec(&store, op, args.clone())?;
                    assert!(page["next_cursor"].is_string(), "{op} {page}");
                    args["cursor"] = page["next_cursor"].clone();
                }
                let _lease = store.workers.try_lease(usize::MAX);
                let first = f.project.clone();
                let movement = json!({"task":task,"to_project":dst,"author":{"kind":"owner"}});
                let src = src.clone();
                *store.after_read.lock().unwrap() = Some(Box::new(move |_, project| {
                    assert_eq!(project, first);
                    writer.native_call(&src, "task_move", &movement)?;
                    Ok(())
                }));
                let observed = exec(&store, op, args.clone());
                assert!(store.after_read.lock().unwrap().is_none());
                if resumed {
                    assert_eq!(
                        error_code(observed.unwrap_err()).0,
                        crate::error::ErrorCode::CursorStale
                    );
                } else {
                    let settled = exec(&store, op, args.clone())?;
                    if observed? != settled {
                        mismatches.push((op, args, reverse));
                    }
                }
            }
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
    Ok(())
}

#[test]
fn project_status_skips_a_failed_project_when_the_limit_shrinks() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    for (project, statuses) in [
        (&f.project, ["paused", "paused", "planned"]),
        (&b, ["in-progress"; 3]),
    ] {
        for status in statuses {
            exec(
                &store,
                "task_add",
                json!({"project":project,"type":"task","title":status,"status":status,"author":{"kind":"owner"}}),
            )?;
        }
    }
    let db = Connection::open(f.base.join(database::NAME))?;
    db.execute(
        "UPDATE work_nodes SET data=json_remove(data,'$.title') WHERE current_status='planned'",
        [],
    )?;
    let first = exec(&store, "project_status", json!({"all":true,"limit":2}))?;
    assert_eq!(first["counts_complete"], false);
    assert!(first["next_cursor"].is_string());
    let next = exec(
        &store,
        "project_status",
        json!({"all":true,"limit":1,"cursor":first["next_cursor"]}),
    )?;
    assert_eq!(next["items"][0]["project"], b);
    assert!(next["next_cursor"].is_null(), "skipped roots reappeared");
    assert_eq!(next["counts_complete"], false);
    Ok(())
}

#[test]
fn project_status_replays_a_mid_project_lookahead_failure_until_repair() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    for (title, status) in [("A1", "in-progress"), ("A2", "blocked"), ("A3", "paused")] {
        exec(
            &store,
            "task_add",
            json!({"project":f.project,"type":"task","title":title,"status":status,"author":{"kind":"owner"}}),
        )?;
    }
    added(&store, &b, "B")?;
    let db = Connection::open(f.base.join(database::NAME))?;
    assert_eq!(
        db.execute(
            "UPDATE work_nodes SET data=json_remove(data,'$.title') WHERE current_status='paused'",
            [],
        )?,
        1
    );
    let mut args = json!({"all":true,"limit":1});
    let first = exec(&store, "project_status", args.clone())?;
    assert_eq!(first["items"][0]["title"], "A1", "{first}");
    assert_eq!(first["counts_complete"], true);
    assert!(first["next_cursor"].is_string());
    args["cursor"] = first["next_cursor"].clone();
    let read = || exec(&store, "project_status", args.clone()).map_err(error_code);
    let attempts = [read(), read()];
    assert!(attempts.iter().all(Result::is_ok), "{attempts:?}");
    let [page, replay] = attempts.map(Result::unwrap);
    assert_eq!(page, replay);
    assert_eq!(page["items"][0]["project"], b);
    assert!(page["next_cursor"].is_null());
    assert_eq!(page["counts_complete"], false);
    assert!(
        page["projects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|summary| { summary["project"] == f.project && summary["error"].is_object() })
    );
    repair_task_title(&store, &f.project, "A3")?;
    assert_eq!(read().unwrap_err().0, crate::error::ErrorCode::CursorStale);
    Ok(())
}

#[test]
fn merged_roots_skip_a_mid_project_lookahead_failure() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    for (title, status) in [("A1", "in-progress"), ("A2", "blocked"), ("A3", "paused")] {
        exec(
            &store,
            "task_add",
            json!({"project":f.project,"type":"task","title":title,"status":status,"author":{"kind":"owner"}}),
        )?;
    }
    added(&store, &b, "B")?;
    check_merged_lookahead(&f, &store, &b, "task_list", json!({"all":true,"root":true}))
}

#[test]
fn merged_decisions_skip_a_mid_project_lookahead_failure() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    for (project, title) in [
        (&f.project, "A1"),
        (&f.project, "A2"),
        (&f.project, "A3"),
        (&b, "B"),
    ] {
        exec(
            &store,
            "task_add",
            json!({"project":project,"type":"decision","title":title,"author":{"kind":"owner"}}),
        )?;
    }
    // Decisions without a creation time sort last.
    store.write_native(&b, |db| {
        db.execute("UPDATE entry_status_history SET recorded_at=NULL", [])?;
        Ok(())
    })?;
    check_merged_lookahead(
        &f,
        &store,
        &b,
        "task_decisions",
        json!({"all":true,"state":"open","interleave":true}),
    )
}

#[test]
fn merged_flows_skip_a_mid_project_lookahead_failure() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    for (project, title) in [
        (&f.project, "A1"),
        (&f.project, "A2"),
        (&f.project, "A3"),
        (&b, "B"),
    ] {
        let task = added(&store, project, title)?;
        let args = json!({"project":project,"task":task["id"],"author":{"kind":"owner"}});
        exec(&store, "flow_start", args.clone())?;
        if project == &b {
            exec(&store, "flow_pause", args)?;
        }
    }
    check_merged_lookahead(&f, &store, &b, "flow_list", json!({"all":true}))
}

fn check_merged_lookahead(
    f: &Fixture,
    store: &Ledger,
    b: &str,
    tool: &str,
    mut args: serde_json::Value,
) -> Result<()> {
    let ordered = exec(store, tool, args.clone())?;
    let third = &ordered["items"][2];
    assert_eq!(third["project"], f.project);
    let title = third["title"].as_str().unwrap();
    let db = Connection::open(f.base.join(database::NAME))?;
    assert_eq!(
        db.execute(
            "UPDATE work_nodes SET data=json_remove(data,'$.title') WHERE json_extract(data,'$.title')=?",
            [title],
        )?,
        1
    );
    args["limit"] = 1.into();
    let first = exec(store, tool, args.clone())?;
    assert_eq!(first["items"][0]["project"], f.project);
    assert_eq!(first["unavailable"], json!([]));
    assert!(first["next_cursor"].is_string());
    args["cursor"] = first["next_cursor"].clone();
    let read = || exec(store, tool, args.clone()).map_err(error_code);
    let attempts = [read(), read()];
    assert!(attempts.iter().all(Result::is_ok), "{attempts:?}");
    for page in attempts.into_iter().flatten() {
        assert_eq!(page["items"][0]["project"], b);
        assert_eq!(page["unavailable"][0]["project"], f.project);
        assert!(page["next_cursor"].is_null());
    }
    if tool == "flow_list" {
        let error = exec(store, tool, json!({"project": f.project, "limit": 3})).unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<rusqlite::Error>(),
                Some(rusqlite::Error::InvalidColumnType(
                    3,
                    _,
                    rusqlite::types::Type::Null
                ))
            ),
            "{error:#}"
        );
    }
    repair_task_title(store, &f.project, title)?;
    assert_eq!(read().unwrap_err().0, crate::error::ErrorCode::CursorStale);
    Ok(())
}

#[test]
fn merged_roots_skip_a_failed_project_when_the_limit_shrinks() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let b = second_project(&f, &store, "second")?;
    for (project, statuses) in [
        (&f.project, ["paused", "paused", "planned"]),
        (&b, ["in-progress", "blocked", "closed"]),
    ] {
        for status in statuses {
            exec(
                &store,
                "task_add",
                json!({"project":project,"type":"task","title":status,"status":status,"author":{"kind":"owner"}}),
            )?;
        }
    }
    let db = Connection::open(f.base.join(database::NAME))?;
    db.execute(
        "UPDATE work_nodes SET data=json_remove(data,'$.title') WHERE current_status='planned'",
        [],
    )?;
    let first = exec(
        &store,
        "task_list",
        json!({"all":true,"root":true,"limit":2}),
    )?;
    assert_eq!(first["unavailable"][0]["project"], f.project);
    let next = exec(
        &store,
        "task_list",
        json!({"all":true,"root":true,"limit":1,"cursor":first["next_cursor"]}),
    )?;
    assert_eq!(next["items"][0]["project"], b);
    assert_eq!(next["unavailable"], json!([]));
    assert!(next["next_cursor"].is_null());
    Ok(())
}

#[test]
fn merged_lists_refuse_a_cursor_after_a_change_in_any_project() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "second")?;
    for project in [&f.project, &second] {
        flows_and_decisions(&store, project, 2)?;
    }
    for (tool, args, changed) in [
        (
            "flow_list",
            json!({"all":true}),
            json!({"all":true,"state":"active"}),
        ),
        (
            "task_decisions",
            json!({"all":true,"state":"open","interleave":true}),
            json!({"all":true,"state":"open","interleave":true,"text":"Which"}),
        ),
    ] {
        let read = |args: &serde_json::Value, cursor: &serde_json::Value| {
            let mut args = args.clone();
            args["limit"] = 1.into();
            if !cursor.is_null() {
                args["cursor"] = cursor.clone();
            }
            exec(&store, tool, args)
        };
        let stale = |args: &serde_json::Value, cursor: &serde_json::Value| {
            let error = crate::error::OriError::classify(read(args, cursor).unwrap_err());
            assert_eq!(error.code, crate::error::ErrorCode::CursorStale, "{tool}");
        };
        for project in [&second, &f.project] {
            let cursor = read(&args, &json!(null))?["next_cursor"].take();
            assert!(cursor.is_string());
            read(&args, &cursor)?;
            stale(&changed, &cursor);
            added(&store, project, "Later change")?;
            stale(&args, &cursor);
        }
    }
    Ok(())
}

#[test]
fn merged_pages_stop_at_the_byte_limit() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let second = second_project(&f, &store, "second")?;
    let owner = json!({"kind":"owner"});
    let text = "x".repeat(2000);
    let mut tasks = Vec::new();
    let mut decisions = Vec::new();
    for project in [&f.project, &second] {
        for _ in 0..50 {
            let task = added(&store, project, &text)?["id"].take();
            for (tool, extra) in [("flow_start", None), ("flow_pause", Some(&text))] {
                let mut args = json!({"project":project,"task":task,"author":owner});
                if let Some(text) = extra {
                    args["checkpoint"] = text.as_str().into();
                }
                exec(&store, tool, args)?;
            }
            let decision = exec(
                &store,
                "task_add",
                json!({"project":project,"type":"decision","title":"Which?","desc":text,
                    "options":[text],"author":owner}),
            )?;
            tasks.push((project.clone(), task.as_str().unwrap().to_owned()));
            decisions.push((project.clone(), decision["id"].as_str().unwrap().to_owned()));
        }
    }
    tasks.sort();
    decisions.sort();
    for (tool, args) in [
        ("flow_list", json!({"all":true})),
        (
            "task_decisions",
            json!({"all":true,"state":"open","interleave":true}),
        ),
        ("task_list", json!({"all":true,"root":true,"type":"task"})),
        (
            "task_list",
            json!({"all":true,"root":true,"type":"task","include_status_history":true}),
        ),
        (
            "task_list",
            json!({"all":true,"root":true,"type":"task","exclude_decisions":true}),
        ),
    ] {
        let mut args = args;
        args["limit"] = 100.into();
        let mut total = 0;
        let mut pages = 0;
        let mut seen = Vec::new();
        loop {
            assert!(pages < MAX_WALK_PAGES, "{tool}");
            let page = exec(&store, tool, args.clone())?;
            let rows = page["items"].as_array().unwrap();
            if args["include_status_history"] == true {
                for row in rows {
                    let history = &row["status_history"];
                    assert_eq!(history["changes"][0]["status"], row["status"]);
                    assert_eq!(history["current"], true);
                    assert_eq!(history["truncated"], false);
                }
            }
            let bytes: usize = rows.iter().map(|row| row.to_string().len()).sum();
            assert!(bytes <= native::PAGE_BYTES, "{tool}: {bytes}");
            seen.extend(rows.iter().map(|row| workspace_id(tool, row)));
            total += rows.len();
            pages += 1;
            if page["next_cursor"].is_null() {
                break;
            }
            args["cursor"] = page["next_cursor"].clone();
        }
        seen.sort();
        assert_eq!(
            &seen,
            if tool == "task_decisions" {
                &decisions
            } else {
                &tasks
            },
            "{tool}"
        );
        assert_eq!(total, 100, "{tool}");
        assert!(pages > 1, "{tool}");
    }
    Ok(())
}

#[test]
fn task_rows_carry_the_state_and_wait_key_of_their_flow() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let call = as_owner(&store, &f.project);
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
    let call = as_owner(&store, &f.project);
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
    for count in 0.. {
        assert!(count < MAX_WALK_PAGES);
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
                .root_tasks(
                    &mut paging::WorkspaceReads::new(&store, &[]),
                    &[],
                    &Default::default(),
                    1,
                    "scope",
                    Some(token),
                )
                .unwrap_err(),
        )
    };
    for token in ["!", "ew", &paging::token("x".repeat(16_384))] {
        let e = error(token);
        assert_eq!(e.code, ErrorCode::CursorInvalid);
        assert_eq!(e.message, "invalid workspace cursor");
    }
    let e = error(&paging::token(json!({"scope":"other","after":false})));
    assert_eq!(e.code, ErrorCode::CursorStale);
    assert_eq!(e.message, "registry or search changed");
    Ok(())
}

#[test]
fn concurrent_first_reads_admit_consistent_project_formats() -> Result<()> {
    const MAX_CHECKS: usize = 32;
    let (f, store) = fixture_with_dirs(&[])?;
    added(&store, &f.project, "Existing task")?;
    drop(store);
    let path = f.base.join(database::NAME);
    let metadata = f.base.join("ledger.meta");
    let mut old: serde_json::Value = serde_json::from_slice(&fs::read(&metadata)?)?;
    old["database_format"] = 2.into();
    for live_wal in [false, true] {
        let db = Connection::open(&path)?;
        db.execute_batch("DROP TABLE artifact_reclamation; DROP INDEX artifact_versions_stored; PRAGMA user_version=2")?;
        let _writer = live_wal.then_some(db);
        fs::write(&metadata, old.to_string())?;
        let store = f.start()?;
        let ready = std::sync::Barrier::new(3);
        std::thread::scope(|scope| -> Result<()> {
            let admission = scope.spawn(|| -> Result<()> {
                ready.wait();
                for _ in 0..MAX_CHECKS {
                    if database::validate_path_migratable(&path, Role::Project)? == 3 {
                        break;
                    }
                }
                Ok(())
            });
            let reader = scope.spawn(|| {
                ready.wait();
                task_count(&store, &f.project)
            });
            ready.wait();
            for _ in 0..MAX_CHECKS {
                if store
                    .current_registration(&f.project, &f.base, None)?
                    .is_some()
                {
                    break;
                }
            }
            admission.join().unwrap()?;
            assert_eq!(reader.join().unwrap()?, 1);
            Ok(())
        })?;
        assert_eq!(database::validate_path_migratable(&path, Role::Project)?, 3);
    }
    Ok(())
}

#[test]
fn upgrade_recovers_only_recognized_v1_metadata_publications() -> Result<()> {
    recover_previous_metadata(1)
}

#[test]
fn upgrade_recovers_only_recognized_v2_metadata_publications() -> Result<()> {
    recover_previous_metadata(2)
}

fn recover_previous_metadata(version: i64) -> Result<()> {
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
        db.execute_batch("DROP TABLE artifact_reclamation; DROP INDEX artifact_versions_stored")?;
        if version == 1 {
            db.execute_batch("DROP TABLE task_tags")?;
        }
        db.pragma_update(None, "user_version", version)?;
        let token: String = db.query_row("SELECT token FROM project_state", [], |r| r.get(0))?;
        drop(db);
        let dir = f.base.join(format!(".ori-ledger-meta-{token}"));
        fs::create_dir(&dir)?;
        let document = fs::read_to_string(&meta)?
            .replace(
                "\"database_format\":3",
                &format!("\"database_format\":{version}"),
            )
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
                version
            );
        } else {
            assert_eq!(task_count(&store, &f.project)?, 1);
            assert!(!dir.exists());
            let healed: serde_json::Value = serde_json::from_slice(&fs::read(&meta)?)?;
            assert_eq!(healed["database_format"], 3);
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
        db.execute_batch("DROP TABLE artifact_reclamation; DROP INDEX artifact_versions_stored")?;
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
                3
            );
            assert_eq!(db.query_row("SELECT count(*) FROM sqlite_master WHERE type='trigger' AND name LIKE 'corpus_tag_%'",[],|r|r.get::<_,i64>(0))?,3);
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&fs::read(&meta)?)?["database_format"],
                3
            );
        }
        if !populated {
            assert_eq!(generation, 1);
            let input = f.snapshot(r#"{"version":1}
{"author":{"kind":"owner"},"record":"entry","id":"a","type":"task","title":"Imported","status":"planned","tags":["Foo","bar"]}
{"author":{"kind":"owner"},"record":"entry","id":"b","type":"task","title":"Legacy","status":"planned"}
"#)?;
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
fn task_tag_limit_applies_to_merged_tags_but_not_filters_or_removals() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let tags = (0..17).map(|i| i.to_string()).collect::<Vec<_>>();
    let task = exec(
        &store,
        "task_add",
        json!({"project":f.project,"author":{"kind":"owner"},"type":"task","title":"Full","tags":&tags[..16]}),
    )?;
    let mut update = json!({"project":f.project,"task":task["id"],"author":{"kind":"owner"}});
    update["add_tags"] = json!([tags[16]]);
    let error = exec(&store, "task_update", update.clone()).unwrap_err();
    assert!(error.to_string().contains("at most 16 tags"), "{error:#}");
    let page = exec(&store, "task_list", json!({"all":true,"tag":tags}))?;
    assert_eq!(page["items"], json!([]));
    assert_eq!(page["unavailable"], json!([]));
    update.as_object_mut().unwrap().remove("add_tags");
    update["remove_tags"] = json!(tags);
    exec(&store, "task_update", update)?;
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
    let cleared = &history["events"][0]["patch"];
    for key in ["lens", "revision_reviewed"] {
        assert_eq!(cleared.get(key), Some(&serde_json::Value::Null));
    }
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
    let call = as_owner(&store, &f.project);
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
    let generation = database::home_generation(&home, &f.project)?.unwrap();
    store.unregister(&f.project)?;
    let tx = home.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let error =
        Ledger::commit_registration(tx, &f.project, &f.base, generation, Registration::Repair)
            .unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("unregistered_project: {}", f.project)
    );
    assert!(store.projects()?.is_empty());
    f.add(&store)?;
    Ok(())
}

#[test]
fn stored_log_receipt_survives_a_later_write() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let task = added(&store, &f.project, "Log")?;
    let mut args = json!({"author":{"kind":"owner"},"task":task["id"],"text":"once"});
    let first = store.native_call(&f.project, "task_log", &args)?;
    let db = Connection::open(f.base.join("ledger.db"))?;
    let event: i64 = db.query_row(
        "SELECT id FROM work_events WHERE json_extract(event,'$.timeline_id')=?",
        [first["event_id"].as_str().unwrap()],
        |r| r.get(0),
    )?;
    let receipt = json!({"log_receipt":event, "event_id":first["event_id"],"task_id":task["id"],"revision":first["revision"],"project":f.project});
    let signature = crate::records::digest(json!(["task_log", args]).to_string().as_bytes());
    db.execute(
        "INSERT INTO native_receipts(key,signature,result) VALUES('saved',?,?)",
        params![signature, receipt.to_string()],
    )?;
    let later = store.native_call(
        &f.project,
        "task_update",
        &json!({"author":{"kind":"owner"},"task":task["id"],"title":"Later"}),
    )?;
    assert_ne!(later["revision"], first["revision"]);
    args["request_key"] = "saved".into();
    assert_eq!(store.native_call(&f.project, "task_log", &args)?, first);
    args["text"] = "different".into();
    assert_eq!(
        store
            .native_call(&f.project, "task_log", &args)
            .unwrap_err()
            .to_string(),
        "conflict: request key reused with different arguments"
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM task_log_messages", [], |r| r
            .get::<_, i64>(0))?,
        1
    );
    Ok(())
}

#[test]
fn project_migrations_roll_back_both_steps_and_retry() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let task = added(&store, &f.project, "Keep")?;
    let registration = |store: &Ledger| -> Result<(i64, String)> {
        Ok(store.home(false)?.query_row(
            "SELECT generation,identity FROM projects JOIN project_files USING(project) WHERE project=?",
            [&f.project],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?)
    };
    let registered = registration(&store)?;
    drop(store);
    let path = f.base.join(database::NAME);
    let meta = f.base.join("ledger.meta");
    let mut previous: serde_json::Value = serde_json::from_slice(&fs::read(&meta)?)?;
    previous["database_format"] = 1.into();
    let previous = serde_json::to_vec(&previous)?;
    fs::write(&meta, &previous)?;
    let db = Connection::open(&path)?;
    let generation = database::project_generation(&db)?;
    db.execute_batch(
        "DROP TABLE artifact_reclamation; DROP TABLE task_tags; PRAGMA user_version=1",
    )?;
    drop(db);

    let store = f.start()?;
    let error = f.add(&store).unwrap_err();
    assert!(
        format!("{error:#}").contains("index artifact_versions_stored already exists"),
        "{error:#}"
    );
    let db = Connection::open(&path)?;
    assert_eq!(
        db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?,
        1
    );
    assert_eq!(db.query_row(
        "SELECT count(*) FROM sqlite_schema WHERE name IN ('task_tags','task_tags_tag','artifact_reclamation')
         OR name GLOB 'corpus_tag_*'", [], |r| r.get::<_, i64>(0)
    )?, 0);
    assert_eq!(database::project_generation(&db)?, generation);
    assert_eq!(fs::read(&meta)?, previous);
    assert_eq!(registration(&store)?, registered);

    db.execute_batch("DROP INDEX artifact_versions_stored")?;
    drop(db);
    f.add(&store)?;
    let db = Connection::open(&path)?;
    database::validate(&db, Role::Project)?;
    assert_eq!(database::project_generation(&db)?, generation);
    assert_eq!(registration(&store)?, (generation, registered.1));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&fs::read(&meta)?)?["database_format"],
        3
    );
    assert_eq!(
        store.native_call(&f.project, "task_show", &json!({"task":task["id"]}))?["title"],
        "Keep"
    );
    Ok(())
}

#[test]
fn tag_migration_rolls_back_on_trigger_conflict() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    drop(store);
    let mut db = Connection::open(f.base.join("ledger.db"))?;
    let generation = database::project_generation(&db)?;
    db.execute_batch(
        "DROP TABLE artifact_reclamation; DROP INDEX artifact_versions_stored;
        DROP TABLE task_tags; PRAGMA user_version=1;
        CREATE TRIGGER corpus_tag_UPDATE AFTER UPDATE ON work_nodes BEGIN SELECT 1; END;",
    )?;
    let tx = db.transaction()?;
    assert!(
        database::migrate_v1_to_v2(&tx)
            .unwrap_err()
            .to_string()
            .contains("already exists")
    );
    tx.rollback()?;
    drop(db);
    let store = f.start()?;
    let error = f.add(&store).unwrap_err();
    assert!(format!("{error:#}").contains("already exists"), "{error:#}");
    drop(store);
    let db = Connection::open(f.base.join("ledger.db"))?;
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?,
        1
    );
    assert_eq!(
        db.query_row(
            "SELECT count(*) FROM sqlite_master WHERE name IN ('task_tags','corpus_tag_INSERT')",
            [],
            |r| r.get::<_, i64>(0)
        )?,
        0
    );
    assert_eq!(database::project_generation(&db)?, generation);
    Ok(())
}

#[test]
fn interrupted_preparation_resumes_once() -> Result<()> {
    let (f, store) = fixture_with_dirs(&[])?;
    let dest = second_project(&f, &store, "other")?;
    let task = added(&store, &f.project, "Moved")?;
    let args = json!({"author":{"kind":"owner"},"task":task["id"],"to_project":dest});
    store.home(true)?.execute(
        "INSERT INTO subtree_moves(id,source,destination,arguments) VALUES('pending',?,?,?)",
        params![f.project, dest, args.to_string()],
    )?;
    Connection::open(f.base.join("ledger.db"))?.execute(
        "INSERT INTO subtree_move(slot,job,phase) VALUES(1,'pending','prepared')",
        [],
    )?;
    drop(store);
    let store = f.start()?;
    let recovered = |store: &Ledger| -> Result<_> {
        let home = store.home(true)?;
        assert_eq!(
            home.query_row("SELECT count(*) FROM subtree_moves", [], |r| r
                .get::<_, i64>(0))?,
            1
        );
        // The keyless receipt remains available for the interrupted client's next retry.
        assert_eq!(
            home.query_row(
                "SELECT committed,done FROM subtree_moves WHERE id='pending'",
                [],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            )?,
            (1, 2)
        );
        for project in [&f.project, &dest] {
            let db = Connection::open(project_data(Path::new(project)).join(database::NAME))?;
            assert_eq!(
                db.query_row("SELECT count(*) FROM subtree_move", [], |r| r
                    .get::<_, i64>(0))?,
                0
            );
        }
        assert_eq!(task_count(store, &f.project)?, 0);
        assert_eq!(task_count(store, &dest)?, 1);
        let id = exec(store, "task_list", json!({"project":dest}))?["items"][0]["id"].take();
        let history = exec(store, "task_history", json!({"project":dest,"task":id}))?;
        let moves: Vec<_> = history["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["type"] == "move")
            .collect();
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0]["source_id"], task["id"]);
        assert_eq!(moves[0]["destination_id"], id);
        Ok((id, history))
    };
    store.recover_moves()?;
    let first = recovered(&store)?;
    store.recover_moves()?;
    assert_eq!(recovered(&store)?, first);
    drop(store);
    assert_eq!(recovered(&f.start()?)?, first);
    Ok(())
}
