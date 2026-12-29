use super::*;
use crate::{
    export::ExportItem,
    ledger::{artifacts::files, tests::registered_project},
};
use serde_json::{Value, json};
use std::{cell::Cell, fs, io::Read, path::Path};
use zip::ZipArchive;

fn request(
    ledger: &Ledger,
    project: &str,
    ids: &[&str],
    format: ExportFormat,
) -> Result<ExportRequest> {
    let mut items = Vec::new();
    for id in ids {
        let row = ledger.native_call(project, "task_show", &json!({"task":id}))?;
        items.push(ExportItem {
            task: (*id).into(),
            if_revision: row["revision"].as_u64().unwrap(),
        });
    }
    Ok(ExportRequest {
        project: project.into(),
        format,
        items,
    })
}

#[test]
fn selection_expands_through_decisions_and_checks_overlapping_picks() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("source")?;
    let add = |args: Value| ledger.native_call(&project, "task_add", &args);
    let author = json!({"kind":"owner"});
    let root = add(json!({"type":"task","title":"Release","author":author}))?;
    let question =
        add(json!({"type":"decision","title":"Where?","parent":root["id"],"author":author}))?;
    let child =
        add(json!({"type":"task","title":"Verify","parent":question["id"],"author":author}))?;
    let root = root["id"].as_str().unwrap();
    let child = child["id"].as_str().unwrap();
    let expected = [root, question["id"].as_str().unwrap(), child];
    for picks in [&[root][..], &[root, child], &[child, root]] {
        let req = request(&ledger, &project, picks, ExportFormat::Summary)?;
        ledger.read_native(&project, |db| {
            let source = Source {
                db,
                cancelled: &|| false,
            };
            let selection = source.selection(&req)?;
            assert_eq!(
                selection
                    .nodes
                    .iter()
                    .map(|n| n.id.as_str())
                    .collect::<Vec<_>>(),
                expected
            );
            Ok(())
        })?;
    }
    let stale = request(&ledger, &project, &[root, child], ExportFormat::Summary)?;
    ledger.native_call(
        &project,
        "task_update",
        &json!({"task":child,"title":"Verify installer","author":author}),
    )?;
    let err = ledger.export_tasks(&stale, || false).unwrap_err();
    assert!(err.to_string().contains("revision changed"), "{err:#}");
    let req = request(&ledger, &project, &[root], ExportFormat::Summary)?;
    ledger.read_native(&project, |db| {
        let checks = Cell::new(0);
        let cancelled = || {
            checks.set(checks.get() + 1);
            checks.get() > req.items.len() + expected.len()
        };
        let source = Source {
            db,
            cancelled: &cancelled,
        };
        let err = source.selection(&req).map(|_| ()).unwrap_err();
        assert!(err.to_string().contains("export cancelled"), "{err:#}");
        Ok(())
    })
}

#[test]
fn handoff_distinguishes_current_description_history_and_clears() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("source")?;
    let call = |op, args: Value| ledger.native_call(&project, op, &args);
    let author = json!({"kind":"owner"});
    let task = call(
        "task_add",
        json!({"type":"task","title":"Report","author":author,"desc":"Original text"}),
    )?;
    let id = task["id"].as_str().unwrap();
    let literal = r#"{"type":"input","values":[1,2]}"#;
    let current = format!("Read the report.\r\n![x](https://example.invalid)\r## Other\n{literal}");
    for desc in ["Changed text", "", &current] {
        call(
            "task_update",
            json!({"task":id,"author":author,"desc":desc}),
        )?;
    }
    let req = request(&ledger, &project, &[id], ExportFormat::Handoff)?;
    let mut archive = ZipArchive::new(ledger.export_tasks(&req, || false)?)?;
    let mut text = String::new();
    archive.by_name("handoff.md")?.read_to_string(&mut text)?;
    assert!(text.contains("Read the report.\n\n    ![x](https://example.invalid)\n    ## Other"));
    assert_eq!(text.matches(literal).count(), 1);
    let (_, events) = text.split_once("## Events and logs").unwrap();
    for value in [
        "Original text",
        "Changed text",
        "Description**: cleared",
        &format!("See current description of {id}."),
    ] {
        assert!(events.contains(value), "{events}");
    }
    assert!(!events.contains("Read the report."));
    Ok(())
}

#[test]
fn linked_bytes_are_checked_during_capture_and_not_read_by_summary() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("source")?;
    let author = json!({"kind":"owner"});
    let row = ledger.native_call(
        &project,
        "task_add",
        &json!({
            "type":"task","title":"Report","author":author,
            "desc":"See this.\n\n<script>alert(1)</script>\r# Heading\n![image](https://example.org/)"
        }),
    )?;
    let id = row["id"].as_str().unwrap();
    ledger.native_call(
        &project,
        "artifact_link",
        &json!({"task":id,"name":"proof","location":"sample","author":author}),
    )?;
    let path = Path::new(&project).join("sample");
    let mut req = request(&ledger, &project, &[id], ExportFormat::Summary)?;
    let mut text = String::new();
    ledger
        .export_tasks(&req, || false)?
        .read_to_string(&mut text)?;
    assert!(text.contains("proof"));
    for untrusted in ["<script>", "# Heading", "![image]"] {
        assert!(text.contains(&format!("\n    {untrusted}")));
    }
    req.format = ExportFormat::Handoff;
    assert!(
        ledger
            .export_tasks(&req, || false)
            .unwrap_err()
            .to_string()
            .contains("proof")
    );
    let replacement = Path::new(&project).join("replacement");
    let len = files::CHUNK + 1;
    fs::write(&path, vec![1; len])?;
    fs::write(&replacement, vec![2; len])?;
    ledger.read_native(&project, |db| {
        let source = Source {
            db,
            cancelled: &|| false,
        };
        let mut inventory = source.evidence(&source.selection(&req)?, req.format)?;
        let checks = Cell::new(0);
        let replace_on_first_chunk = || {
            checks.set(checks.get() + 1);
            if checks.get() == 2 {
                fs::rename(&replacement, &path).unwrap();
            }
            false
        };
        let mut file = tempfile::tempfile()?;
        let mut zip = ZipWriter::new(&mut file);
        let error = inventory
            .capture(
                &ledger,
                &project,
                &mut zip,
                &Source {
                    db,
                    cancelled: &replace_on_first_chunk,
                },
            )
            .unwrap_err();
        assert!(
            error.to_string().contains("linked file changed"),
            "{error:#}"
        );
        assert_eq!(checks.get(), 3);
        Ok(())
    })?;
    let mut archive = ZipArchive::new(ledger.export_tasks(&req, || false)?)?;
    assert_eq!(archive.len(), 2);
    let mut bytes = Vec::new();
    archive
        .by_name("files/000001/data.bin")?
        .read_to_end(&mut bytes)?;
    assert_eq!(bytes, vec![2; len]);
    let mut handoff = String::new();
    archive
        .by_name("handoff.md")?
        .read_to_string(&mut handoff)?;
    assert!(handoff.contains("captured at export"));
    assert!(!Path::new(&project).join(".ori/storage").exists());
    Ok(())
}

#[test]
fn snapshot_import_preserves_answer_and_pinned_older_version() -> Result<()> {
    let (tmp, ledger, project) = registered_project("source")?;
    let author = json!({"kind":"agent","agent":"a","session":"s"});
    let call = |op, args: Value| ledger.native_call(&project, op, &args);
    let task = call(
        "task_add",
        json!({"type":"task","title":"Review","author":author}),
    )?;
    let id = task["id"].as_str().unwrap();
    let question = call(
        "task_add",
        json!({"parent":id,"type":"decision","title":"Choice","author":author,"options":["A","B"]}),
    )?;
    call(
        "task_answer",
        json!({"task":question["id"],"answer":2,"author":{"kind":"owner"},"reason":"Accepted"}),
    )?;
    let mut args =
        json!({"name":"proof","filename":"x","task":id,"author":author,"bytes_base64":"YQ=="});
    args["if_revision"] = call("artifact_add", args.clone())?["revision"].take();
    call(
        "task_log",
        json!({"task":id,"text":"Initial","artifact":"proof","author":author}),
    )?;
    args["bytes_base64"] = "Yg==".into();
    call("artifact_add", args)?;
    let req = request(&ledger, &project, &[id], ExportFormat::Snapshot)?;
    let mut file = ledger.export_tasks(&req, || false)?;
    assert_eq!(file.stream_position()?, 0);
    let mut archive = ZipArchive::new(file)?;
    let extract = tmp.path().canonicalize()?.join("extract");
    archive.extract(&extract)?;
    let rows = fs::read_to_string(extract.join("snapshot.jsonl"))?
        .lines()
        .map(serde_json::from_str)
        .collect::<serde_json::Result<Vec<Value>>>()?;
    let decision = rows.iter().find(|row| row["type"] == "decision").unwrap();
    assert_eq!(decision["decision"]["answer"]["value"], 2);
    assert_eq!(
        decision["history"].as_array().unwrap().last().unwrap()["reason"],
        "Accepted"
    );
    let target = tmp.path().join("target");
    fs::create_dir(&target)?;
    let target = ledger.register(target.to_str().unwrap())?;
    let first = ledger.import_project(&target, &extract, 1)?;
    assert_eq!(first, ledger.import_project(&target, &extract, 1)?);
    assert_eq!(first["entries"], 2);
    assert_eq!(first["artifacts"], 2);
    ledger.read_native(&target, |db| {
        let pins: (String, String) = db.query_row(
            "SELECT v.location,c.location FROM event_artifacts e JOIN artifact_versions v ON v.revision=e.version
             JOIN artifact_names a ON a.name=v.name AND a.owner=v.owner JOIN artifact_versions c ON c.revision=a.revision",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let base = Path::new(&target).join(".ori");
        assert_eq!(fs::read(base.join(pins.0))?, b"a");
        assert_eq!(fs::read(base.join(pins.1))?, b"b");
        Ok(())
    })
}

#[test]
fn cancelled_capture_releases_managed_storage_lock() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("source")?;
    let author = json!({"kind":"owner"});
    let row = ledger.native_call(
        &project,
        "task_add",
        &json!({"type":"task","title":"Report","author":author}),
    )?;
    let id = row["id"].as_str().unwrap();
    ledger.native_call(
        &project,
        "artifact_add",
        &json!({"name":"proof","task":id,"filename":"x","bytes_base64":"YQ==","author":author}),
    )?;
    let req = request(&ledger, &project, &[id], ExportFormat::Handoff)?;
    let root = files::Files::open(&Path::new(&project).join(".ori"), false)?.root;
    let error = ledger
        .export_tasks(&req, || match root.try_lock() {
            Ok(()) => {
                root.unlock().unwrap();
                false
            }
            Err(std::fs::TryLockError::WouldBlock) => true,
            Err(e) => panic!("{e}"),
        })
        .unwrap_err();
    assert!(error.to_string().contains("export cancelled"), "{error:#}");
    root.try_lock()?;
    Ok(())
}

#[test]
fn deletion_and_name_reuse_during_capture_do_not_replace_snapshot_bytes() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("source")?;
    let author = json!({"kind":"owner"});
    let row = ledger.native_call(
        &project,
        "task_add",
        &json!({"type":"task","title":"Report","author":author}),
    )?;
    let id = row["id"].as_str().unwrap();
    let publish = |bytes: &str| {
        ledger.native_call(
            &project,
            "artifact_add",
            &json!({"name":"proof","task":id,"filename":"x","bytes_base64":bytes,"author":author}),
        )
    };
    let old = publish("YQ==")?;
    let req = request(&ledger, &project, &[id], ExportFormat::Handoff)?;
    let root = files::Files::open(&Path::new(&project).join(".ori"), false)?.root;
    let replaced = Cell::new(false);
    let file = ledger.export_tasks(&req, || {
        match root.try_lock() {
            Ok(()) => root.unlock().unwrap(),
            Err(std::fs::TryLockError::WouldBlock) if !replaced.replace(true) => {
                std::thread::scope(|scope| {
                    scope
                        .spawn(|| -> Result<()> {
                            ledger.write_native(&project, |db| {
                                crate::ledger::artifacts::cleanup::files(
                                    db,
                                    &json!({"items":[
                                        {"name":"proof","task":id,"if_revision":old["revision"]}
                                    ]}),
                                    true,
                                )
                            })?;
                            assert!(ledger.drain_artifacts(&project));
                            publish("Yg==")?;
                            Ok(())
                        })
                        .join()
                        .unwrap()
                })
                .unwrap();
            }
            Err(std::fs::TryLockError::WouldBlock) => (),
            Err(e) => panic!("{e}"),
        }
        false
    })?;
    assert!(replaced.get());
    assert!(!ledger.drain_artifacts(&project));
    for (file, expected) in [(file, "a"), (ledger.export_tasks(&req, || false)?, "b")] {
        let mut zip = ZipArchive::new(file)?;
        let mut bytes = String::new();
        zip.by_name("files/000001/data.bin")?
            .read_to_string(&mut bytes)?;
        assert_eq!(bytes, expected);
    }
    Ok(())
}

#[test]
fn snapshot_log_eligibility_follows_the_exported_parent() -> Result<()> {
    let (tmp, ledger, project) = registered_project("source")?;
    let seed = tmp.path().canonicalize()?.join("seed");
    fs::create_dir(&seed)?;
    let author = json!({"kind":"owner"});
    let mut rows = vec![json!({"version":1})];
    for id in ["timed", "pinned", "parent"] {
        rows.push(json!({
            "record":"entry","id":id,"type":"task","status":"planned","title":id,"author":author
        }));
    }
    let stamps = [
        None,
        Some("2026-01-01"),
        Some("2026-01-02T00:00:00.000000001Z"),
    ];
    for (i, stamp) in stamps.iter().enumerate() {
        rows.push(json!({
            "record":"log","owner":"timed","author":author,
            "recorded_at":stamp,"text":format!("event {i}")
        }));
    }
    fs::write(
        seed.join("snapshot.jsonl"),
        rows.iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
    )?;
    ledger.import_project(&project, &seed, 1)?;
    let (timed, pinned, parent) = ("SOURCE-T-1", "SOURCE-T-2", "SOURCE-T-3");
    ledger.native_call(
        &project,
        "artifact_add",
        &json!({"name":"proof","filename":"x","task":pinned,"author":author,"bytes_base64":"YQ=="}),
    )?;
    ledger.native_call(
        &project,
        "task_log",
        &json!({"task":pinned,"text":"Pinned","artifact":"proof","author":author}),
    )?;
    let move_under_parent = |task: &str| {
        ledger.native_call(
            &project,
            "task_move",
            &json!({"task":task,"parent":parent,"author":author}),
        )
    };
    let export = |ids: &[&str]| -> Result<Vec<Value>> {
        let req = request(&ledger, &project, ids, ExportFormat::Snapshot)?;
        let mut zip = ZipArchive::new(ledger.export_tasks(&req, || false)?)?;
        let mut manifest = String::new();
        zip.by_name("snapshot.jsonl")?
            .read_to_string(&mut manifest)?;
        Ok(manifest
            .lines()
            .map(serde_json::from_str)
            .collect::<serde_json::Result<_>>()?)
    };
    move_under_parent(timed)?;
    let nested = export(&[parent, timed])?;
    assert_eq!(nested[3]["record"], "note");
    assert_eq!(nested[3]["text"], "Log: event 2");
    move_under_parent(pinned)?;
    for picks in [&[parent][..], &[parent, pinned]] {
        let err = export(picks).unwrap_err();
        assert!(err.to_string().contains("log pin to proof"), "{err:#}");
    }
    let detached = export(&[timed, pinned])?;
    let logs = detached
        .iter()
        .filter(|row| row["record"] == "log")
        .collect::<Vec<_>>();
    assert_eq!(logs.len(), 4);
    for (row, stamp) in logs.iter().zip(stamps) {
        assert_eq!(row["recorded_at"].as_str(), stamp);
    }
    let proof = detached.iter().find(|r| r["record"] == "artifact").unwrap();
    assert_eq!(logs[3]["artifact"], proof["id"]);
    Ok(())
}

#[test]
fn retired_pin_preserves_long_owner_identifiers() -> Result<()> {
    let (tmp, ledger, _) = registered_project("main")?;
    let author = json!({"kind":"owner"});
    for length in [251, 252, 1200] {
        let path = tmp.path().join(length.to_string());
        fs::create_dir(&path)?;
        let project = ledger.register_project(path.to_str().unwrap(), Some(&"K".repeat(length)))?;
        let call = |name, args: Value| ledger.native_call(&project, name, &args);
        let task = call(
            "task_add",
            json!({"type":"task","title":"Review","author":author}),
        )?;
        let id = task["id"].as_str().unwrap();
        let file = call(
            "artifact_add",
            json!({
                "task":id,"author":author,"filename":"x","bytes_base64":"YQ==","name":"proof"
            }),
        )?;
        call(
            "task_log",
            json!({"task":id,"author":author,"text":"Report","artifact":"proof"}),
        )?;
        call(
            "artifact_remove",
            json!({
                "task":id,"author":author,"name":"proof","if_revision":file["revision"]
            }),
        )?;
        let req = request(&ledger, &project, &[id], ExportFormat::Snapshot)?;
        let mut zip = ZipArchive::new(
            ledger
                .export_tasks(&req, || false)
                .with_context(|| format!("owner length {}", id.len()))?,
        )?;
        let mut manifest = String::new();
        zip.by_name("snapshot.jsonl")?
            .read_to_string(&mut manifest)?;
        let rows = manifest
            .lines()
            .map(serde_json::from_str)
            .collect::<serde_json::Result<Vec<Value>>>()?;
        let artifact = rows.iter().find(|row| row["record"] == "artifact").unwrap();
        let name = artifact["name"].as_str().unwrap();
        files::name(name)?;
        let owner = name
            .strip_prefix("export/")
            .unwrap()
            .strip_suffix(&format!("/r{}/proof", file["revision"]))
            .unwrap();
        assert_eq!(owner.replace('/', ""), id);
        if id.len() == 255 {
            assert_eq!(owner, id);
        }
    }
    Ok(())
}

#[test]
fn evidence_write_failure_is_an_internal_error() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("source")?;
    let author = json!({"kind":"owner"});
    let row = ledger.native_call(
        &project,
        "task_add",
        &json!({"type":"task","title":"Report","author":author}),
    )?;
    let id = row["id"].as_str().unwrap();
    const CAPACITY: usize = 1024;
    fs::write(Path::new(&project).join("data"), vec![1; CAPACITY * 2])?;
    ledger.native_call(
        &project,
        "artifact_link",
        &json!({"task":id,"name":"proof","location":"data","author":author}),
    )?;
    let req = request(&ledger, &project, &[id], ExportFormat::Handoff)?;
    let mut out = std::io::Cursor::new([0u8; CAPACITY]);
    let err = ledger
        .read_native(&project, |db| {
            let source = Source {
                db,
                cancelled: &|| false,
            };
            let selection = source.selection(&req)?;
            let mut inventory = source.evidence(&selection, req.format)?;
            let mut zip = ZipWriter::new(&mut out);
            let result = inventory.capture(&ledger, &project, &mut zip, &source);
            assert_eq!(zip.get_ref().unwrap().get_ref()[CAPACITY - 1], 1);
            zip.abort_file()?;
            result
        })
        .unwrap_err();
    let err = crate::error::OriError::classify(err);
    assert_eq!(err.code.status().as_u16(), 500, "{err}");
    Ok(())
}

#[test]
fn manifest_write_failure_is_an_internal_error() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("source")?;
    let row = ledger.native_call(
        &project,
        "task_add",
        &json!({"type":"task","title":"Report","author":{"kind":"owner"}}),
    )?;
    let req = request(
        &ledger,
        &project,
        &[row["id"].as_str().unwrap()],
        ExportFormat::Snapshot,
    )?;
    let header = b"{\"version\":1}\n";
    let mut buffer = vec![0; header.len()];
    let err = ledger
        .read_native(&project, |db| {
            let source = Source {
                db,
                cancelled: &|| false,
            };
            let selection = source.selection(&req)?;
            let inventory = source.evidence(&selection, req.format)?;
            snapshot::write(
                &mut buffer.as_mut_slice(),
                &project,
                &source,
                &selection,
                &inventory,
            )
        })
        .unwrap_err();
    assert_eq!(&buffer, header);
    let err = crate::error::OriError::classify(err);
    assert_eq!(err.code.status().as_u16(), 500, "{err}");
    Ok(())
}

#[test]
fn snapshot_uses_import_completion_rules_and_preserves_rejections() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("source")?;
    let author = json!({"kind":"owner"});
    for disposition in ["completed", "rejected"] {
        let parent = ledger.native_call(
            &project,
            "task_add",
            &json!({
                "type":"task","title":"Parent","author":author,
                "status":"closed","disposition":disposition
            }),
        )?;
        let id = parent["id"].as_str().unwrap();
        ledger.native_call(
            &project,
            "task_add",
            &json!({"type":"decision","title":"Open","parent":id,"author":author}),
        )?;
        let child = ledger.native_call(
            &project,
            "task_add",
            &json!({"type":"sub_task","title":"Hidden","parent":id,"author":author}),
        )?;
        let child_id = child["id"].as_str().unwrap();
        let req = request(&ledger, &project, &[child_id], ExportFormat::Snapshot)?;
        let err = ledger.export_tasks(&req, || false).unwrap_err();
        assert!(err.to_string().contains("reactivate hidden"), "{err:#}");
        let req = request(&ledger, &project, &[child_id, id], ExportFormat::Snapshot)?;
        let result = ledger.export_tasks(&req, || false);
        if disposition == "completed" {
            let err = result.unwrap_err();
            assert!(err.to_string().contains("open decision"), "{err:#}");
        } else {
            let mut zip = ZipArchive::new(result?)?;
            let mut manifest = String::new();
            zip.by_name("snapshot.jsonl")?
                .read_to_string(&mut manifest)?;
            let rows = manifest
                .lines()
                .map(serde_json::from_str)
                .collect::<serde_json::Result<Vec<Value>>>()?;
            assert_eq!(rows[1]["disposition"], "rejected");
            assert_eq!(rows[2]["type"], "decision");
            assert_eq!(rows[3]["parent"], id);
        }
    }
    Ok(())
}
