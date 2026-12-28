use super::*;
use crate::ledger::tests::registered_project;
use crate::operations::{Kind, into_arguments, lookup};
use std::collections::BTreeSet;
use std::fs;

#[test]
fn workspace_token_limit_includes_the_transport_wrapper() {
    let cursor = Cursor {
        scope: "workspace".into(),
        snapshots: vec![None; MAX_CURSOR_BYTES / 6],
        after: Position {
            time: String::new(),
            project: 0,
            source: Source::Event,
            id: 1,
        },
        subtree: None,
    };
    assert!(serde_json::to_vec(&cursor).unwrap().len() < MAX_CURSOR_BYTES);
    assert!(
        cursor
            .encode(Selection::Timeline)
            .unwrap_err()
            .to_string()
            .contains("choose one project")
    );
}

#[test]
fn snapshot_status_and_logs_keep_precision_and_order() -> Result<()> {
    let (tmp, ledger, project) = registered_project("project")?;
    let input = tmp.path().canonicalize()?.join("input");
    fs::create_dir(&input)?;
    fs::write(
        input.join("snapshot.jsonl"),
        r#"{"version":1}
{"author":{"kind":"owner"},"record":"entry","id":"a","type":"task","title":"Original","status":"paused","history":[{"author":{"kind":"owner"},"status":"planned","recorded_at":"2019-01-01T00:00:00Z"},{"author":{"kind":"owner"},"status":"paused","recorded_at":"2020-12-01T00:00:00.000000001Z","reason":"REASON"}]}
{"author":{"kind":"owner"},"record":"log","owner":"a","recorded_at":"2020-12-01","text":"First"}
{"author":{"kind":"owner"},"record":"log","owner":"a","recorded_at":"2020-12-01","text":"Second"}
{"author":{"kind":"owner"},"record":"log","owner":"a","text":"Earlier note"}
"#.replace("REASON",&"Old reason".repeat(110)),
    )?;
    ledger.import_project(&project, &input, 1)?;
    let task = json!({"id":"PROJECT-T-1"});
    let all = ledger.timeline(into_arguments(
        json!({"project":project,"event":["import","status","log"]}),
    ))?;
    let rows = all["items"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    assert!(rows[0]["author"] == json!({"kind":"owner"}) && rows[0]["title"] == "Original");
    assert_eq!(rows[1]["type"], "status");
    assert!(
        rows[1]["description"]
            .as_str()
            .unwrap()
            .starts_with("Old reason")
    );
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let bytes = URL_SAFE_NO_PAD.decode(rows[1]["cursor"].as_str().unwrap())?;
    let (_, pin): (String, Value) = serde_json::from_slice(&bytes)?;
    let part = ledger.timeline_detail(&project, task["id"].as_str(), pin, 0, None)?;
    let expanded: Value = serde_json::from_str(part["text"].as_str().unwrap())?;
    assert_eq!(expanded["type"], "status");
    assert_eq!(expanded["description"], "Old reason".repeat(110));
    assert_eq!(rows[2]["text"], "Second");
    assert_eq!(rows[3]["recorded_date"], "2020-12-01");
    assert!(rows[3]["recorded_at"].is_null());
    assert!(rows[4]["recorded_date"].is_null());
    let timed = ledger.timeline(into_arguments(json!({"project":project,
        "event":["status","log"],"since":"2020-12-01T01:00:00+01:00","until":"2020-12-01T00:00:00.000001Z"})))?;
    assert_eq!(timed["items"], json!(&rows[1..4]));
    Ok(())
}

#[test]
fn transfer_between_project_reads_never_duplicates_or_loses_the_branch() -> Result<()> {
    for separate_home in [false, true] {
        for reverse in [false, true] {
            for move_page in 0..3 {
                interleave_transfer(separate_home, reverse, move_page)?;
            }
        }
    }
    Ok(())
}

fn interleave_transfer(separate_home: bool, reverse: bool, move_page: usize) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let reader = Ledger::open(tmp.path().join("home"))?;
    let writer = separate_home
        .then(|| Ledger::open(tmp.path().join("second")))
        .transpose()?
        .map(std::sync::Arc::new);
    let transfer = writer.clone();
    let writer = writer.as_deref().unwrap_or(&reader);
    let mut projects = Vec::new();
    for name in ["alpha", "beta"] {
        let dir = tmp.path().join(name);
        fs::create_dir(&dir)?;
        let project = reader.register(dir.to_str().unwrap())?;
        if separate_home {
            writer.register(&project)?;
        }
        projects.push(project);
    }
    let source = &projects[usize::from(reverse)];
    let destination = &projects[usize::from(!reverse)];
    let mut moved = Value::Null;
    for i in 0..6 {
        moved = writer.native_call(
            source,
            "task_add",
            &json!({
                "type":"task","title":format!("row {i}"),"author":{"kind":"owner"}
            }),
        )?["id"]
            .take();
    }
    let query = json!({"all":true,"event":["created"],"limit":2});
    let baseline = reader.timeline(into_arguments(json!({"all":true})))?;
    let mut args = query.clone();
    for _ in 0..move_page {
        let page = reader.timeline(into_arguments(args.clone()))?;
        assert!(!page["next_cursor"].is_null());
        args["cursor"] = page["next_cursor"].clone();
    }
    let first = projects[0].clone();
    let from = source.clone();
    let movement = json!({"author":{"kind":"owner"},"task":moved,"to_project":destination});
    *reader.after_read.lock().unwrap() = Some(Box::new(move |reader, project| {
        assert_eq!(project, first);
        transfer
            .as_deref()
            .unwrap_or(reader)
            .native_call(&from, "task_move", &movement)
            .unwrap();
        Ok(())
    }));
    let result = reader.timeline(into_arguments(args));
    let transferred = reader.after_read.lock().unwrap().is_none();
    assert!(transferred);
    if move_page != 0 {
        assert!(result.unwrap_err().to_string().starts_with("cursor_stale:"));
    } else {
        let first = result?;
        assert_eq!(first, reader.timeline(into_arguments(query))?);
    }
    let current = reader.timeline(into_arguments(json!({"all":true,"event":["created"]})))?;
    let identities = |page: &Value| {
        let mut ids = event_ids(page);
        ids.sort();
        ids
    };
    assert_eq!(identities(&current), identities(&baseline));
    assert_eq!(
        current["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["project"] == *destination)
            .count(),
        1
    );
    let new = writer.native_call(
        source,
        "task_add",
        &json!({
            "type":"task","title":"Replacement","author":{"kind":"owner"}
        }),
    )?;
    let replaced = reader.timeline(into_arguments(json!({"project":source,"task":new["id"]})))?;
    assert!(!identities(&baseline).contains(&identities(&replaced)[0]));
    Ok(())
}

#[test]
fn ordinary_commits_preserve_pages_until_snapshot_expires() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("project")?;
    let task = ledger.native_call(
        &project,
        "task_add",
        &json!({
            "type":"task","title":"Original","author":{"kind":"owner"}
        }),
    )?;
    let update = |title: &str| {
        ledger.native_call(
            &project,
            "task_update",
            &json!({"author":{"kind":"owner"},"task":task["id"],"title":title}),
        )
    };
    update("New")?;
    let mut args = json!({"project":project,"limit":1});
    let first = ledger.timeline(into_arguments(args.clone()))?;
    args["cursor"] = first["next_cursor"].clone();
    update("Another")?;
    let previous = ledger.timeline(into_arguments(args.clone()))?;
    assert_eq!(previous["items"][0]["title"], "Original");
    assert!(previous["next_cursor"].is_null());
    ledger.write_native(&project, |db| {
        for _ in 0..1021 {
            super::super::search::advance_generation(db)?;
        }
        Ok(())
    })?;
    assert_eq!(ledger.timeline(into_arguments(args.clone()))?, previous);
    update("Expired")?;
    assert!(
        ledger
            .timeline(into_arguments(args))
            .unwrap_err()
            .to_string()
            .starts_with("cursor_stale:")
    );
    Ok(())
}

fn add_task(ledger: &Ledger, project: &str, title: &str, parent: Option<&Value>) -> Result<Value> {
    Ok(ledger.native_call(
        project,
        "task_add",
        &json!({"type":"task","title":title,"parent":parent,"author":{"kind":"owner"}}),
    )?["id"]
        .take())
}

fn event_ids(page: &Value) -> Vec<String> {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["event_id"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn timeline_groups_select_before_paging_and_keep_project_events() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("project")?;
    let owner = json!({"kind":"owner"});
    let task = add_task(&ledger, &project, "Original", None)?;
    ledger.native_call(
        &project,
        "task_update",
        &json!({"task":task,"status":"blocked","author":owner}),
    )?;
    ledger.native_call(
        &project,
        "artifact_link",
        &json!({"name":"Report","location":"https://example.org/report","author":owner}),
    )?;
    for i in 0..16 {
        ledger.native_call(
            &project,
            "task_add",
            &json!({"type":"decision","title":format!("Why {i}?"),"author":owner}),
        )?;
    }
    let page = |mut args: Value| {
        args["project"] = json!(project);
        ledger.timeline(into_arguments(args))
    };
    let life = page(json!({"groups":["lifecycle"],"limit":1}))?;
    assert_eq!(life["items"][0]["task_id"], task);
    assert!(life["next_cursor"].is_null());
    assert_eq!(
        page(json!({"groups":["status"]}))?["items"][0]["type"],
        "status"
    );
    assert_eq!(
        page(json!({"groups":["files"]}))?["items"][0]["type"],
        "artifact_link"
    );
    assert_eq!(event_ids(&page(json!({"groups":["decisions"]}))?).len(), 16);
    assert_eq!(event_ids(&page(json!({"event":["created"]}))?).len(), 17);
    assert!(event_ids(&page(json!({"groups":[]}))?).is_empty());
    for invalid in [
        json!({"groups":["other"]}),
        json!({"groups":[],"event":["log"]}),
    ] {
        assert!(page(invalid).is_err());
    }
    let first = page(json!({"groups":["decisions","status"],"limit":1}))?;
    let cursor = &first["next_cursor"];
    assert!(cursor.is_object());
    page(json!({"groups":["status","decisions","status"],"cursor":cursor}))?;
    assert!(
        page(json!({"groups":["decisions"],"cursor":cursor}))
            .unwrap_err()
            .to_string()
            .contains("cursor_stale")
    );
    Ok(())
}

#[test]
fn recap_pages_match_filtered_timeline_for_every_action() -> Result<()> {
    let expected_agent_events = BTreeSet::from([
        "created",
        "status",
        "task_answer",
        "task_reopen",
        "archive",
        "reopen",
        "move",
        "flow_close",
        "flow_await",
    ]);
    assert_eq!(
        RECAP_AGENT_EVENTS.iter().copied().collect::<BTreeSet<_>>(),
        expected_agent_events
    );
    let Kind::EnumList(events) = lookup("timeline")?.field("event").unwrap().kind else {
        panic!("expected timeline actions");
    };
    assert!(
        RECAP_AGENT_EVENTS
            .iter()
            .all(|event| events.contains(event))
    );
    let (_tmp, ledger, project) = registered_project("project")?;
    let task = add_task(&ledger, &project, "Root", None)?;
    ledger.write_native(&project, |db| {
        let id = owners::resolve(db, task.as_str().unwrap())?;
        for (i, &action) in events.iter().enumerate() {
            for (j, author) in [
                json!({"kind":"owner"}),
                json!({"kind":"agent","agent":"writer","session":"1"}),
            ]
            .into_iter()
            .enumerate()
            {
                let mut event = json!({"type":action,"timeline_id":format!("{action}-{j}"),
                    "recorded_at":format!("2020-01-01T00:{i:02}:0{j}.000Z")});
                event["author"] = author;
                if action == "note" {
                    event["note"] = json!({"text":"Note"});
                }
                if action == "status" {
                    event["type"] = json!("updated");
                    event["previous_status"] = json!("planned");
                    event["new_status"] = json!("paused");
                }
                if action.starts_with("artifact_") {
                    db.execute(
                        "INSERT INTO project_events(event) VALUES(?)",
                        [event.to_string()],
                    )?;
                } else {
                    db.execute(
                        "INSERT INTO work_events(owner,address,event) VALUES(?,?,?)",
                        params![id, task.to_string(), event.to_string()],
                    )?;
                }
            }
        }
        Ok(())
    })?;
    let all = ledger.timeline(into_arguments(
        json!({"project":project,"event":events,"limit":100}),
    ))?;
    let rows = all["items"].as_array().unwrap();
    assert_eq!(rows.len(), 2 * events.len() + 1);
    let recent_rows = ledger.read_native(&project, |db| recent(db, &project))?;
    assert_eq!(
        recent_rows.iter().map(|(_, row)| row).collect::<Vec<_>>(),
        rows.iter()
            .filter(|r| r["type"] != "log")
            .take(OVERVIEW)
            .collect::<Vec<_>>()
    );
    for filter in [&[][..], &["log", "note", "status", "import", "move"][..]] {
        let expected = rows
            .iter()
            .filter(|row| {
                let action = row["type"].as_str().unwrap();
                action != "import"
                    && (row["author"]["kind"] == "owner" || expected_agent_events.contains(action))
                    && (filter.is_empty() || filter.contains(&action))
            })
            .cloned()
            .collect::<Vec<_>>();
        for limit in 1..=3 {
            let mut args = json!({"project":project,"limit":limit});
            if !filter.is_empty() {
                args["event"] = json!(filter);
            }
            let mut actual = Vec::new();
            loop {
                let page = ledger.recap(into_arguments(args.clone()))?;
                let batch = page["items"].as_array().unwrap();
                assert!(!batch.is_empty() && batch.len() <= limit);
                actual.extend_from_slice(batch);
                assert!(actual.len() <= expected.len());
                if page["next_cursor"].is_null() {
                    break;
                }
                args["cursor"] = page["next_cursor"].clone();
            }
            assert_eq!(actual, expected);
        }
    }
    Ok(())
}

#[tokio::test]
async fn recap_and_timeline_reject_each_others_cursors() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("project")?;
    for title in ["First", "Second"] {
        add_task(&ledger, &project, title, None)?;
    }
    let args = json!({"project":project,"limit":1});
    for (source, target) in [
        (Selection::Timeline, Selection::Recap),
        (Selection::Recap, Selection::Timeline),
    ] {
        let first = ledger.timeline_page(source, into_arguments(args.clone()))?;
        let mut next = args.clone();
        next["cursor"] = first["next_cursor"].clone();
        let error = ledger
            .timeline_page(target, into_arguments(next))
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "cursor_stale: {0} scope changed, restart the {0}",
                target.name()
            )
        );
    }
    let store = crate::store::Store::with_search(ledger, |source, _| {
        std::sync::Arc::new(crate::search::memory_tests::Memory::new(source, project))
    });
    for (source, target) in [("timeline", "recap"), ("recap", "timeline")] {
        let first = store
            .call_operation(lookup(source)?, into_arguments(args.clone()))
            .await?;
        let mut next = args.clone();
        next["cursor"] = first["next_cursor"].clone();
        let error = store
            .call_operation(lookup(target)?, into_arguments(next))
            .await
            .unwrap_err();
        assert_eq!(error.code, crate::error::ErrorCode::CursorStale);
        assert_eq!(error.message, "continuation belongs to another operation");
    }
    Ok(())
}

#[test]
fn descendants_select_the_subtree_and_require_a_task() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("project")?;
    let root = add_task(&ledger, &project, "Root", None)?;
    let child = add_task(&ledger, &project, "Child", Some(&root))?;
    let grandchild = add_task(&ledger, &project, "Grandchild", Some(&child))?;
    add_task(&ledger, &project, "Outside", None)?;
    let owners = |page: &Value| {
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["task_id"].clone())
            .collect::<Vec<_>>()
    };
    let own = ledger.timeline(into_arguments(json!({"project":project,"task":root})))?;
    assert_eq!(owners(&own), std::slice::from_ref(&root));
    let branch = ledger.timeline(into_arguments(
        json!({"project":project,"task":root,"descendants":true}),
    ))?;
    assert_eq!(owners(&branch), [grandchild, child, root.clone()]);
    assert_eq!(branch["items"][0]["task_title"], "Grandchild");
    for args in [
        json!({"all":true,"descendants":true}),
        json!({"project":project,"descendants":true}),
    ] {
        let error = ledger.timeline(into_arguments(args)).unwrap_err();
        assert!(
            error.to_string().starts_with("invalid_argument:"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn descendant_pages_stay_consistent_when_tasks_move_across_the_subtree() -> Result<()> {
    for outward in [true, false] {
        let (_tmp, ledger, project) = registered_project("project")?;
        let root = add_task(&ledger, &project, "Root", None)?;
        let outside = add_task(&ledger, &project, "Outside", None)?;
        let mut inner = Vec::new();
        for index in 0..4 {
            inner.push(add_task(
                &ledger,
                &project,
                &format!("Inner {index}"),
                Some(&root),
            )?);
        }
        let mover = if outward { &inner[0] } else { &outside };
        let query = json!({"project":project,"task":root,"descendants":true,"limit":2});
        let before = event_ids(&ledger.timeline(into_arguments(
            json!({"project":project,"task":root,"descendants":true}),
        ))?);
        let first = ledger.timeline(into_arguments(query.clone()))?;
        let destination = if outward {
            json!({"root":true})
        } else {
            json!({"parent":root})
        };
        let mut moving = json!({"author":{"kind":"owner"},"task":mover});
        moving
            .as_object_mut()
            .unwrap()
            .extend(destination.as_object().unwrap().clone());
        ledger.native_call(&project, "task_move", &moving)?;
        let mut pages = vec![first];
        let mut stale = false;
        while !pages.last().unwrap()["next_cursor"].is_null() {
            let mut args = query.clone();
            args["cursor"] = pages.last().unwrap()["next_cursor"].clone();
            match ledger.timeline(into_arguments(args)) {
                Ok(page) => pages.push(page),
                Err(error) => {
                    assert!(error.to_string().starts_with("cursor_stale:"), "{error}");
                    stale = true;
                    break;
                }
            }
        }
        if !stale {
            let union = pages.iter().flat_map(event_ids).collect::<Vec<_>>();
            assert_eq!(union, before, "outward={outward}");
        }
    }
    Ok(())
}

#[test]
fn task_tags_edits_are_complete_in_all_timelines() -> Result<()> {
    let (_tmp, ledger, project) = registered_project("project")?;
    let task = add_task(&ledger, &project, "Root", None)?;
    let tags = json!(["a", "b", "c", "d", "e"]);
    for mut edit in [
        json!({"title":"Legacy"}),
        json!({"tags":tags}),
        json!({"add_tags":["new"],"remove_tags":["c"]}),
    ] {
        edit["author"] = json!({"kind":"owner"});
        edit["task"] = task.clone();
        ledger.native_call(&project, "task_update", &edit)?;
    }
    let args = into_arguments(json!({"project":project}));
    let all = ledger.timeline(args.clone())?;
    let items = &all["items"];
    assert_eq!(items[0]["tags_added"], json!(["new"]));
    assert_eq!(items[0]["tags_removed"], json!(["c"]));
    assert_eq!(items[0]["patch"], json!({}));
    assert_eq!(items[1]["tags_added"], tags);
    assert!(items[1].get("tags_removed").is_none());
    assert_eq!(items[1]["patch"], json!({}));
    assert_eq!(items[2]["patch"]["title"], "Legacy");
    assert_eq!(ledger.recap(args)?["items"], *items);
    let recent = ledger.read_native(&project, |db| recent(db, &project))?;
    assert_eq!(recent[0].1, items[0]);
    assert_eq!(recent[1].1, items[1]);
    Ok(())
}
