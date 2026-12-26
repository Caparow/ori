use super::*;

fn fixture() -> Result<Connection> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(
        "PRAGMA foreign_keys=ON;
        CREATE TABLE project_state(generation INTEGER); INSERT INTO project_state VALUES(1);
        CREATE TABLE native_clock(counter INTEGER NOT NULL); INSERT INTO native_clock VALUES(0);",
    )?;
    super::super::artifacts::init(&db)?;
    init(&db)?;
    tasks::init(&db, "/project", Some("WORK"))?;
    transfer::pass_schema(&db)?;
    super::super::search::install_commits(&db)?;
    super::super::database::project_functions(&db)?;
    Ok(db)
}

#[test]
fn task_handoff_edits_preserve_finished_and_reserved_loop_rounds() -> Result<()> {
    let mut db = fixture()?;
    let task = add(&mut db, "task", None, "Inspect handoff")?;
    invoke(
        &mut db,
        "flow_budget_adopt",
        json!({"author":{"kind":"owner"},"task":task,"used":0,"cap":4}),
    )?;
    invoke(
        &mut db,
        "flow_start",
        json!({"author":{"kind":"owner"},"task":task}),
    )?;
    invoke(
        &mut db,
        "flow_pass_reserve",
        json!({"author":{"kind":"owner"},"task":task,"key":"review","assignment":"Inspect"}),
    )?;
    let finish = json!({"author":{"kind":"owner"},"task":task,"key":"review","outcome":"Reviewed"});
    invoke(&mut db, "flow_pass_finish", finish.clone())?;
    invoke(
        &mut db,
        "task_update",
        json!({"author":{"kind":"owner"},"task":task,"next":"Verify handoff"}),
    )?;
    invoke(&mut db, "flow_pass_assert_idle", json!({"task":task}))?;
    assert_eq!(
        invoke(&mut db, "flow_pass_finish", finish)?["receipt"],
        "already finished round 1 review"
    );
    invoke(
        &mut db,
        "flow_pass_reserve",
        json!({"author":{"kind":"owner"},"task":task,"key":"handoff","assignment":"Deliver"}),
    )?;
    invoke(
        &mut db,
        "task_update",
        json!({"author":{"kind":"owner"},"task":task,"title":"Updated handoff"}),
    )?;
    let status = invoke(&mut db, "flow_status", json!({"task":task}))?;
    assert_eq!(
        status["open_passes"],
        json!([{"key":"handoff","round":2,"assignment":"Deliver"}])
    );
    assert!(invoke(&mut db, "flow_pass_assert_idle", json!({"task":task})).is_err());
    Ok(())
}

fn invoke(db: &mut Connection, name: &str, args: Value) -> Result<Value> {
    let tx = db.transaction()?;
    let value = call(&tx, "/project", name, &args)?;
    tx.commit()?;
    Ok(value)
}
fn add(db: &mut Connection, kind: &str, parent: Option<&str>, title: &str) -> Result<String> {
    let added = invoke(
        db,
        "task_add",
        json!({"type":kind,"parent":parent,"title":title,"author":{"kind":"owner"}}),
    )?;
    Ok(req(&added, "id")?.to_owned())
}
#[test]
fn task_detail_uses_the_parent_index_for_pending_descendants() -> Result<()> {
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Root")?;
    let child = add(&mut db, "sub_task", Some(&root), "Child")?;
    invoke(
        &mut db,
        "task_add",
        json!({"type":"decision","parent":child,"title":"Proceed?","author":{"kind":"owner"}}),
    )?;
    add(&mut db, "task", None, "Unrelated")?;
    let owner: i64 = db.query_row(
        "SELECT owner FROM task_ids WHERE public_id=?",
        [root],
        |row| row.get(0),
    )?;
    let mut detail = db.prepare(&DETAIL_SQL)?;
    assert!(detail.query_row([owner], |row| row.get::<_, bool>(5))?);
    assert_eq!(detail.get_status(rusqlite::StatementStatus::AutoIndex), 0);
    let mut plan = db.prepare(&format!("EXPLAIN QUERY PLAN {}", *DETAIL_SQL))?;
    let steps = plan
        .query_map([owner], |row| row.get::<_, String>(3))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    assert!(
        steps.iter().any(|step| step.contains("work_event_owner")),
        "{steps:?}"
    );
    Ok(())
}

#[test]
fn summary_columns_select_the_number_the_reader_consumes() -> Result<()> {
    let db = fixture()?;
    let statement = db.prepare(&format!(
        "SELECT {} FROM work_nodes n {}",
        records::summary_columns("n"),
        records::CURRENT_FLOW_JOIN
    ))?;
    assert_eq!(statement.column_count(), records::SUMMARY_COLUMNS);
    Ok(())
}

#[test]
fn stale_wait_cannot_resume_the_replacement_task() -> Result<()> {
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Task")?;
    let parent = add(&mut db, "milestone", Some(&root), "Parent")?;
    let original = add(&mut db, "sub_task", Some(&root), "Old item")?;
    invoke(
        &mut db,
        "flow_start",
        json!({"author":{"kind":"owner"},"task":original}),
    )?;
    let wait = invoke(
        &mut db,
        "flow_await",
        json!({"author":{"kind":"owner"},"task":original,"reason":"review","wait_key":"k1"}),
    )?;
    invoke(
        &mut db,
        "task_move",
        json!({"author":{"kind":"owner"},"task":original,"parent":parent}),
    )?;
    let a = add(&mut db, "sub_task", Some(&root), "Replacement")?;
    invoke(
        &mut db,
        "flow_start",
        json!({"author":{"kind":"owner"},"task":a}),
    )?;
    assert!(
        invoke(
            &mut db,
            "flow_await",
            json!({"author":{"kind":"owner"},"task":a,"reason":"review","wait_key":"k1"})
        )
        .is_err()
    );
    let new = invoke(
        &mut db,
        "flow_await",
        json!({"author":{"kind":"owner"},"task":a,"reason":"review","wait_key":"k2"}),
    )?;
    assert_ne!(wait["revision"], new["revision"]);
    for guard in [
        json!({"wait_key":"k1"}),
        json!({"if_revision":wait["revision"]}),
        json!({"wait_key":"k1","if_revision":wait["revision"]}),
    ] {
        let mut args = guard;
        args["task"] = json!(a);
        args["author"] = json!({"kind":"owner"});
        assert!(invoke(&mut db, "flow_resume", args).is_err());
    }
    invoke(
        &mut db,
        "flow_resume",
        json!({"author":{"kind":"owner"},"task":a}),
    )?;
    assert_eq!(
        invoke(&mut db, "flow_status", json!({"task":original}))?["state"],
        "waiting"
    );
    Ok(())
}
#[test]
fn loop_receipts_replay_and_task_resume_reflects_archive() -> Result<()> {
    let mut db = fixture()?;
    let task = add(&mut db, "task", None, "Task")?;
    invoke(
        &mut db,
        "flow_budget_adopt",
        json!({"author":{"kind":"owner"},"task":task,"used":2,"cap":3}),
    )?;
    invoke(
        &mut db,
        "flow_start",
        json!({"author":{"kind":"owner"},"task":task}),
    )?;
    let pass = invoke(
        &mut db,
        "flow_pass_reserve",
        json!({"author":{"kind":"owner"},"task":task,"key":"review","assignment":"Inspect"}),
    )?;
    assert_eq!(pass["used"], 3);
    let archive = json!({"task":task,"archive_disposition":"completed","author":{"kind":"owner"}});
    assert!(invoke(&mut db, "task_archive", archive.clone()).is_err());
    let finish = json!({"author":{"kind":"owner"},"task":task,"key":"review","outcome":"Done"});
    let first = invoke(&mut db, "flow_pass_finish", finish.clone())?;
    let second = invoke(&mut db, "flow_pass_finish", finish)?;
    assert_eq!(first["revision"], second["revision"]);
    invoke(
        &mut db,
        "flow_close",
        json!({"author":{"kind":"owner"},"task":task,"outcome":"Complete"}),
    )?;
    let archived = invoke(&mut db, "task_archive", archive)?;
    assert_eq!(archived["status"], "closed");
    assert_eq!(archived["archived"], true);
    let reopened = invoke(
        &mut db,
        "task_reopen",
        json!({"task":task,"author":{"kind":"owner"}}),
    )?;
    assert_eq!(reopened["archived"], false);
    assert_eq!(reopened["status"], "planned");
    Ok(())
}
#[test]
fn transfer_removes_unassigned_entry_and_retains_its_origin() -> Result<()> {
    let mut db = fixture()?;
    let finding = add(&mut db, "defect", None, "Report")?;
    let before = invoke(&mut db, "task_show", json!({"task":finding}))?;
    assert!(before["parent"].is_null());
    let root = add(&mut db, "task", None, "Task")?;
    invoke(
        &mut db,
        "task_move",
        json!({"author":{"kind":"owner"},"task":finding,"parent":root}),
    )?;
    let after = invoke(&mut db, "task_show", json!({"task":finding}))?;
    assert_eq!(after["parent"], root);
    assert_eq!(after["origin"], before["origin"]);
    Ok(())
}

#[test]
fn long_history_and_wait_fields_can_be_read_through_pinned_parts() -> Result<()> {
    let mut db = fixture()?;
    let a = add(&mut db, "task", None, "Task")?;
    let big = "é".repeat(60_000);
    let log = invoke(
        &mut db,
        "task_log",
        json!({"author":{"kind":"owner"},"task":a,"text":big}),
    )?;
    assert!(log.to_string().len() < 16_384);
    let page = invoke(&mut db, "task_history", json!({"task":a}))?;
    let ev = page["events"].as_array().unwrap().first().unwrap();
    let c = ev["continuations"][0].clone();
    let mut collected = ev["text"].as_str().unwrap().to_owned();
    let mut cursor = c;
    while !cursor.is_null() {
        let part = invoke(&mut db, "task_read", json!({"task":a,"cursor":cursor}))?;
        collected.push_str(part["text"].as_str().unwrap());
        cursor = part["next_cursor"].clone();
    }
    assert_eq!(collected, big);
    invoke(
        &mut db,
        "flow_start",
        json!({"author":{"kind":"owner"},"task":a}),
    )?;
    let wait = invoke(
        &mut db,
        "flow_await",
        json!({"author":{"kind":"owner"},"task":a,"reason":big,"checkpoint":big}),
    )?;
    assert!(wait.to_string().len() < 32_768);
    Ok(())
}

#[test]
fn native_update_preserves_title_with_pipe() -> Result<()> {
    let mut db = fixture()?;
    let a = add(&mut db, "task", None, "Compare left | right")?;
    invoke(
        &mut db,
        "task_update",
        json!({"author":{"kind":"owner"},"task":a,"next":"duration-0"}),
    )?;
    let changed = invoke(&mut db, "task_show", json!({"task":a}))?;
    assert_eq!(changed["title"], "Compare left | right");
    assert_eq!(changed["next"], "duration-0");
    Ok(())
}

#[test]
fn flow_status_exposes_the_shared_task_budget_guard_independently_of_the_flow_period() -> Result<()>
{
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Task")?;
    let child = add(&mut db, "sub_task", Some(&root), "Subtask")?;
    let status = |db: &mut Connection, addr: &str| invoke(db, "flow_status", json!({"task":addr}));
    assert_eq!(status(&mut db, &child)?["budget_revision"], 0);
    let budget = invoke(
        &mut db,
        "flow_budget_adopt",
        json!({"author":{"kind":"owner"},"task":root,"used":0,"cap":4,"if_revision":0}),
    )?;
    let running = invoke(
        &mut db,
        "flow_start",
        json!({"author":{"kind":"owner"},"task":child}),
    )?;
    assert_eq!(
        status(&mut db, &child)?["budget_revision"],
        budget["revision"]
    );
    let pass = invoke(
        &mut db,
        "flow_pass_reserve",
        json!({"author":{"kind":"owner"},"task":child,"key":"pass","assignment":"Review","if_revision":budget["revision"]}),
    )?;
    for addr in [&root, &child] {
        assert_eq!(status(&mut db, addr)?["budget_revision"], pass["revision"]);
    }
    assert_eq!(status(&mut db, &child)?["revision"], running["revision"]);
    let finished = invoke(
        &mut db,
        "flow_pass_finish",
        json!({"author":{"kind":"owner"},"task":child,"key":"pass","outcome":"Complete","if_revision":pass["revision"]}),
    )?;
    assert_eq!(
        status(&mut db, &root)?["budget_revision"],
        finished["revision"]
    );
    assert!(
        invoke(
            &mut db,
            "flow_pass_reserve",
            json!({"author":{"kind":"owner"},"task":child,"key":"next","assignment":"Late","if_revision":pass["revision"]})
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn canonical_status_triggers_validate_direct_writes_and_record_one_transition() -> Result<()> {
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Task")?;
    invoke(
        &mut db,
        "task_add",
        json!({"type":"decision","title":"Proceed?","parent":root,"author":{"kind":"owner"}}),
    )?;
    let owner = tasks::resolve(&db, &root)?;
    let update = "UPDATE work_nodes SET data=json_set(data,'$.status',?1) WHERE id=?2";
    assert!(
        db.execute(update, params!["closed", owner])
            .unwrap_err()
            .to_string()
            .contains("open decision")
    );
    assert!(
        db.execute(update, params!["done", owner])
            .unwrap_err()
            .to_string()
            .contains("CHECK constraint")
    );
    db.execute(update, params!["paused", owner])?;
    db.execute(update, params!["paused", owner])?;
    let current: String = db.query_row(
        "SELECT status FROM entry_status WHERE entry_id=?",
        [owner],
        |r| r.get(0),
    )?;
    assert_eq!(current, "paused");
    let history: Vec<String> = db
        .prepare("SELECT new_status FROM entry_status_history WHERE entry_id=? ORDER BY id")?
        .query_map([owner], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    assert_eq!(history, ["planned", "paused"]);
    Ok(())
}

fn ids(page: &Value) -> Vec<String> {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn task_rows_list_severity_assignee_and_the_first_block_targets() -> Result<()> {
    let mut db = fixture()?;
    let defect = invoke(
        &mut db,
        "task_add",
        json!({"type":"defect","title":"Broken","severity":"high","assignee":"ada","author":{"kind":"owner"}}),
    )?["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut targets = Vec::new();
    for index in 0..33 {
        targets.push(add(&mut db, "task", None, &format!("Target {index}"))?);
    }
    invoke(
        &mut db,
        "task_link",
        json!({"task":defect,"relation":"block","targets":targets,"author":{"kind":"owner"}}),
    )?;
    let rows = invoke(&mut db, "task_list", json!({"type":"defect"}))?;
    let row = &rows["items"][0];
    assert_eq!(row["severity"], "high");
    assert_eq!(row["assignee"], "ada");
    assert_eq!(row["blocks"], json!(&targets[..3]));
    assert_eq!(row["blocks_count"], 33);
    let target = invoke(&mut db, "task_list", json!({"task":targets[0]}))?;
    assert_eq!(target["items"][0]["blocks"], json!([]));
    assert_eq!(target["items"][0]["blocks_count"], 0);
    assert!(target["items"][0]["severity"].is_null());
    Ok(())
}

fn last_event(db: &Connection) -> Result<Value> {
    Ok(serde_json::from_str(&db.query_row(
        "SELECT event FROM work_events ORDER BY id DESC LIMIT 1",
        [],
        |r| r.get::<_, String>(0),
    )?)?)
}

#[test]
fn reopening_a_rejected_task_records_the_previous_disposition() -> Result<()> {
    let mut db = fixture()?;
    let owner = json!({"kind":"owner"});
    for (disposition, expected) in [("rejected", "rejected"), ("completed", "completed")] {
        let task = add(&mut db, "task", None, disposition)?;
        invoke(
            &mut db,
            "task_update",
            json!({"task":task,"status":"closed","disposition":disposition,"author":owner}),
        )?;
        assert!(last_event(&db)?.get("previous_disposition").is_none());
        invoke(
            &mut db,
            "task_update",
            json!({"task":task,"status":"planned","author":owner}),
        )?;
        let event = last_event(&db)?;
        assert_eq!(event["previous_status"], "closed", "{event}");
        assert_eq!(event["previous_disposition"], expected, "{event}");
    }
    let task = add(&mut db, "task", None, "plain")?;
    invoke(
        &mut db,
        "task_update",
        json!({"task":task,"status":"in-progress","author":owner}),
    )?;
    assert!(last_event(&db)?.get("previous_disposition").is_none());
    let task = add(&mut db, "task", None, "closed without disposition")?;
    invoke(
        &mut db,
        "task_update",
        json!({"task":task,"status":"closed","author":owner}),
    )?;
    invoke(
        &mut db,
        "task_update",
        json!({"task":task,"status":"planned","author":owner}),
    )?;
    assert!(last_event(&db)?.get("previous_disposition").is_none());
    Ok(())
}

#[test]
fn tree_context_adds_each_ancestor_of_the_matches_once() -> Result<()> {
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Root")?;
    let middle = add(&mut db, "milestone", Some(&root), "Middle")?;
    let first = add(&mut db, "defect", Some(&middle), "First defect")?;
    let second = add(&mut db, "defect", Some(&middle), "Second defect")?;
    let below = add(&mut db, "sub_task", Some(&first), "Below")?;
    add(&mut db, "task", None, "Unrelated")?;
    let defects = invoke(&mut db, "task_list", json!({"type":"defect"}))?;
    assert_eq!(ids(&defects), [first.clone(), second.clone()]);
    let full = invoke(
        &mut db,
        "task_list",
        json!({"type":"defect","tree_context":true}),
    )?;
    assert_eq!(
        ids(&full),
        [root.clone(), middle.clone(), first.clone(), second.clone()]
    );
    let flags = full["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row.get("context").cloned())
        .collect::<Vec<_>>();
    assert_eq!(flags, [Some(json!(true)), Some(json!(true)), None, None]);
    let scoped = invoke(
        &mut db,
        "task_list",
        json!({"task":middle,"type":"defect","tree_context":true}),
    )?;
    assert_eq!(
        ids(&scoped),
        [middle.clone(), first.clone(), second.clone()]
    );
    let mut pages = Vec::new();
    let mut args = json!({"type":"defect","tree_context":true,"limit":2});
    loop {
        let page = invoke(&mut db, "task_list", args.clone())?;
        pages.extend(ids(&page));
        if page["next_cursor"].is_null() {
            break;
        }
        args["cursor"] = page["next_cursor"].clone();
    }
    assert_eq!(pages, ids(&full));
    for invalid in [
        json!({"tree_context":true}),
        json!({"tree_context":true,"text":"defect"}),
        json!({"tree_context":true,"type":"defect","root":true}),
        json!({"tree_context":true,"type":"defect","children":true,"task":root}),
        json!({"tree_context":true,"type":"defect","parent":root}),
    ] {
        let error = invoke(&mut db, "task_list", invalid).unwrap_err();
        assert!(
            error.to_string().starts_with("invalid_argument:"),
            "{error}"
        );
    }
    assert_eq!(
        ids(&invoke(
            &mut db,
            "task_list",
            json!({"type":"sub_task","tree_context":false})
        )?),
        [below]
    );
    Ok(())
}

#[test]
fn task_detail_lists_ancestors_and_creation_time_outside_the_bounded_body() -> Result<()> {
    let mut db = fixture()?;
    let mut chain = vec![add(&mut db, "task", None, &"Root ".repeat(40))?];
    for depth in 1..18 {
        let parent = chain.last().unwrap().clone();
        chain.push(add(
            &mut db,
            "sub_task",
            Some(&parent),
            &format!("Level {depth}"),
        )?);
    }
    let third = invoke(&mut db, "task_show", json!({"task":chain[2]}))?;
    assert_eq!(third["ancestors_omitted"], 0);
    assert_eq!(
        third["ancestors"][1],
        json!({"id":chain[1],"title":"Level 1"})
    );
    let title = third["ancestors"][0]["title"].as_str().unwrap();
    assert_eq!(title.chars().count(), records::PREVIEW_CHARS + 1);
    assert!(title.ends_with('…'));
    assert!(third["created_at"].is_string());
    let leaf = invoke(&mut db, "task_show", json!({"task":chain[17]}))?;
    assert_eq!(leaf["ancestors_omitted"], 1);
    let listed = leaf["ancestors"].as_array().unwrap();
    assert_eq!(listed.len(), 16);
    assert_eq!(listed[0]["id"], json!(chain[1]));
    assert_eq!(listed[15]["id"], json!(chain[16]));
    let root = invoke(&mut db, "task_show", json!({"task":chain[0]}))?;
    assert_eq!(root["ancestors"], json!([]));
    let text = "x".repeat(1000);
    for _ in 0..8 {
        invoke(
            &mut db,
            "task_note",
            json!({"task":chain[2],"text":text,"author":{"kind":"owner"}}),
        )?;
    }
    let noted = invoke(&mut db, "task_show", json!({"task":chain[2]}))?;
    let cursor = noted["continuations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["field"] == "/notes")
        .unwrap()
        .clone();
    let stored: String = db.query_row(
        "SELECT json_extract(data,'$.notes') FROM work_nodes n JOIN task_ids i ON i.owner=n.id WHERE i.public_id=?",
        [&chain[2]],
        |r| r.get(0),
    )?;
    assert_eq!(
        cursor["digest"],
        crate::records::digest(&serde_json::to_string(&serde_json::from_str::<Value>(
            &stored
        )?)?)
    );
    let mut read = String::new();
    let mut next = cursor;
    while !next.is_null() {
        let part = invoke(&mut db, "task_read", json!({"task":chain[2],"cursor":next}))?;
        read.push_str(part["text"].as_str().unwrap());
        next = part["next_cursor"].clone();
    }
    assert_eq!(
        serde_json::from_str::<Value>(&read)?
            .as_array()
            .unwrap()
            .len(),
        8
    );
    Ok(())
}

#[test]
fn decision_previews_carry_bounded_bodies_and_the_latest_answer_time() -> Result<()> {
    let mut db = fixture()?;
    let parent = add(&mut db, "task", None, "Release")?;
    let options = (0..25)
        .map(|index| format!("{index} {}", "o".repeat(600)))
        .collect::<Vec<_>>();
    let question = invoke(
        &mut db,
        "task_add",
        json!({"type":"decision","parent":parent,"title":"Which?","desc":"d".repeat(700),
            "options":options,"author":{"kind":"owner"}}),
    )?["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let preview = |db: &mut Connection| -> Result<Value> {
        Ok(invoke(db, "task_decisions", json!({"task":question}))?["items"][0].take())
    };
    let open = preview(&mut db)?;
    assert_eq!(open["desc"].as_str().unwrap().chars().count(), 512);
    assert_eq!(open["options_total"], 25);
    assert_eq!(open["options"].as_array().unwrap().len(), 20);
    assert_eq!(open["options"][0].as_str().unwrap().chars().count(), 512);
    assert_eq!(open["free_response"], false);
    assert!(open["answered_at"].is_null() && open["answer"].is_null());
    let answered_at = |db: &mut Connection| -> Result<Value> {
        Ok(
            invoke(db, "task_history", json!({"task":question}))?["events"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["type"] == "task_answer")
                .map_or(Value::Null, |e| e["recorded_at"].clone()),
        )
    };
    let answer = json!({"task":question,"answer":2,"reason":"Cheaper","author":{"kind":"owner"}});
    invoke(&mut db, "task_answer", answer.clone())?;
    let first = preview(&mut db)?;
    assert_eq!(first["answered_at"], answered_at(&mut db)?);
    assert!(first["answered_at"].is_string());
    assert_eq!(first["reason"], "Cheaper");
    assert_eq!(first["answer"].as_str().unwrap().chars().count(), 512);
    invoke(
        &mut db,
        "task_reopen",
        json!({"task":question,"author":{"kind":"owner"}}),
    )?;
    let reopened = preview(&mut db)?;
    assert!(reopened["answered_at"].is_null() && reopened["reason"].is_null());
    std::thread::sleep(std::time::Duration::from_millis(5));
    invoke(&mut db, "task_answer", answer)?;
    let second = preview(&mut db)?;
    assert_eq!(second["answered_at"], answered_at(&mut db)?);
    assert!(second["answered_at"].as_str() > first["answered_at"].as_str());
    Ok(())
}

#[test]
fn decisions_order_open_oldest_then_newest_answer() -> Result<()> {
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Root")?;
    let ids = ["A", "B", "C", "D", "E"]
        .map(|title| add(&mut db, "decision", Some(&root), title).unwrap());
    for index in [2, 0, 3] {
        invoke(
            &mut db,
            "task_answer",
            json!({"task":ids[index],"answer":"Yes","author":{"kind":"owner"}}),
        )?;
    }
    let mut args = json!({"task":root,"state":"any","limit":2});
    let mut order = Vec::new();
    loop {
        let page = invoke(&mut db, "task_decisions", args.clone())?;
        order.extend(
            page["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| item["title"].as_str().unwrap().to_owned()),
        );
        if page["next_cursor"].is_null() {
            break;
        }
        args["cursor"] = page["next_cursor"].clone();
    }
    assert_eq!(order, ["B", "E", "D", "A", "C"]);
    Ok(())
}

#[test]
fn live_branch_totals() -> Result<()> {
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Root")?;
    let child = add(&mut db, "sub_task", Some(&root), "Child")?;
    add(&mut db, "decision", Some(&child), "Proceed?")?;
    db.execute("INSERT INTO artifact_versions SELECT 1,owner,'file','origin','stored','path',0,NULL FROM task_ids WHERE public_id=?", [&child])?;
    db.execute(
        "INSERT INTO artifact_names SELECT owner,name,revision FROM artifact_versions",
        [],
    )?;
    let answered = add(&mut db, "decision", Some(&child), "Why?")?;
    invoke(
        &mut db,
        "task_answer",
        json!({"task":answered,"answer":"Ready","author":{"kind":"owner"}}),
    )?;
    let record = invoke(&mut db, "task_show", json!({"task":root}))?;
    assert_eq!(record["branch_counts"]["open_decisions"], 1);
    assert_eq!(record["branch_counts"]["decisions"], 2);
    for (state, field) in [("any", "decisions"), ("open", "open_decisions")] {
        let page = invoke(
            &mut db,
            "task_decisions",
            json!({"task":root,"state":state}),
        )?;
        assert_eq!(
            record["branch_counts"][field],
            page["items"].as_array().unwrap().len()
        );
    }
    assert_eq!(record["branch_counts"]["artifacts"], 1);
    assert_eq!(record["counts"]["artifacts"], 0);
    Ok(())
}

#[test]
fn task_list_validates_context_before_excluding_decisions() -> Result<()> {
    let mut db = fixture()?;
    let root = add(&mut db, "decision", None, "Question")?;
    for mut invalid in [
        json!({"tree_context":true}),
        json!({"tree_context":true,"text":"defect"}),
        json!({"tree_context":true,"type":"defect","root":true}),
        json!({"tree_context":true,"type":"defect","children":true,"task":root}),
        json!({"tree_context":true,"type":"defect","parent":root}),
    ] {
        invalid["exclude_decisions"] = true.into();
        let error = invoke(&mut db, "task_list", invalid).unwrap_err();
        assert!(
            error.to_string().starts_with("invalid_argument:"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn address_and_snapshot_values() -> Result<()> {
    assert_eq!(
        segment(&json!({"kind":"x","id":"a"}))
            .unwrap_err()
            .to_string(),
        "invalid_argument: unknown address kind"
    );
    assert_eq!(segment(&json!({"kind":"task","id":"a"}))?, ("task", "a"));
    let db = fixture()?;
    db.execute_batch(
        "CREATE TEMP TABLE snapshot_rows(local TEXT, owner INTEGER);
    INSERT INTO snapshot_rows(local) VALUES('a');",
    )?;
    let entry = |status: &str| {
        snapshot::entry(
            &db,
            &serde_json::from_value(
                json!({"id":"a","type":"task","title":"A","author":{"kind":"owner"},"status":status}),
            )?,
        )
    };
    assert_eq!(
        entry("x").unwrap_err().to_string(),
        "invalid_argument: status must be planned, in-progress, blocked, paused or closed"
    );
    entry("planned")?;
    let flow = |state: &str| {
        snapshot::apply(
            &db,
            serde_json::from_value(json!({"record":"flow","owner":"a","state":state}))?,
        )
    };
    assert_eq!(
        flow("x").unwrap_err().to_string(),
        "inconsistent flow state"
    );
    flow("running")
}

fn check_page_bytes(
    db: &mut Connection,
    mut args: Value,
    read: impl Fn(&mut Connection, Value) -> Result<Value>,
    total: impl Fn(&[Value]) -> usize,
    key: &str,
    field: &str,
    update: impl Fn(&Connection, &Value, &str) -> Result<usize>,
) -> Result<()> {
    use crate::ledger::native::PAGE_BYTES;

    let mut baseline = read(db, args.clone())?;
    assert!(baseline["next_cursor"].is_null());
    let rows = baseline[key].as_array_mut().unwrap();
    let count = rows.len();
    assert!(count > 1);
    let padding = PAGE_BYTES - total(rows);
    for (index, row) in rows.iter_mut().enumerate() {
        let extra = padding / count + usize::from(index < padding % count);
        let text = format!("{}{}", req(row, field)?, "x".repeat(extra));
        assert_eq!(update(db, row, &text)?, 1);
        row[field] = text.into();
    }
    assert_eq!(total(rows), PAGE_BYTES);
    let exact = read(db, args.clone())?;
    assert!(
        exact["next_cursor"].is_null(),
        "exact fit returned a cursor"
    );
    assert_eq!(exact[key].as_array().unwrap(), rows);

    let last = rows.last_mut().unwrap();
    let text = format!("{}x", req(last, field)?);
    assert_eq!(update(db, last, &text)?, 1);
    last[field] = text.into();
    assert_eq!(total(rows), PAGE_BYTES + 1);
    let first = read(db, args.clone())?;
    assert!(!first["next_cursor"].is_null());
    assert_eq!(first[key].as_array().unwrap(), &rows[..count - 1]);
    args["cursor"] = first["next_cursor"].clone();
    let second = read(db, args)?;
    assert_eq!(second[key].as_array().unwrap(), &rows[count - 1..]);
    assert!(second["next_cursor"].is_null());
    Ok(())
}

fn row_bytes(rows: &[Value]) -> usize {
    rows.iter().map(|row| row.to_string().len()).sum()
}

#[test]
fn flow_list_admits_rows_exactly_at_the_page_byte_limit() -> Result<()> {
    let mut db = fixture()?;
    for _ in 0..110 {
        let task = add(&mut db, "task", None, "Flow")?;
        invoke(
            &mut db,
            "flow_start",
            json!({"task":task,"author":{"kind":"owner"}}),
        )?;
    }
    check_page_bytes(
        &mut db,
        json!({"limit":150}),
        |db, args| crate::ledger::dashboard::flows(db, "/project", &args),
        row_bytes,
        "items",
        "title",
        |db, row, text| {
            Ok(db.execute(
                "UPDATE work_nodes SET data=json_set(data,'$.title',?)
                WHERE id=(SELECT owner FROM task_ids WHERE public_id=?)",
                params![text, req(row, "task_id")?],
            )?)
        },
    )
}

fn check_task_page_bytes(tool: &str, kind: &str, separator: usize) -> Result<()> {
    let mut db = fixture()?;
    for _ in 0..85 {
        invoke(
            &mut db,
            "task_add",
            json!({"type":kind,"title":"Title","desc":"Text","author":{"kind":"owner"}}),
        )?;
    }
    check_page_bytes(
        &mut db,
        json!({"limit":100}),
        |db, args| invoke(db, tool, args),
        |rows| row_bytes(rows) + separator * rows.len(),
        "items",
        "desc",
        |db, row, text| {
            Ok(db.execute(
                "UPDATE work_nodes SET data=json_set(data,'$.desc',?)
                WHERE id=(SELECT owner FROM task_ids WHERE public_id=?)",
                params![text, req(row, "id")?],
            )?)
        },
    )
}

#[test]
fn task_list_admits_rows_exactly_at_the_page_byte_limit() -> Result<()> {
    check_task_page_bytes("task_list", "task", 0)
}

#[test]
fn task_decisions_admits_rows_exactly_at_the_page_byte_limit() -> Result<()> {
    check_task_page_bytes("task_decisions", "decision", 1)
}

#[test]
fn task_links_admits_rows_exactly_at_the_page_byte_limit() -> Result<()> {
    let mut db = fixture()?;
    let task = add(&mut db, "task", None, "Source")?;
    let a = add(&mut db, "task", None, "First")?;
    let b = add(&mut db, "task", None, "Last")?;
    invoke(
        &mut db,
        "task_link",
        json!({"task":task,"targets":[a,b],"relation":"block","author":{"kind":"owner"}}),
    )?;
    let start = 256 + json!("/project").to_string().len();
    // Generated IDs are short. Pad the stored target IDs without changing edge order.
    check_page_bytes(
        &mut db,
        json!({"task":task}),
        |db, args| invoke(db, "task_links", args),
        |rows| start + row_bytes(rows) + rows.len(),
        "items",
        "target",
        |db, row, text| {
            Ok(db.execute(
                "UPDATE task_ids SET public_id=? WHERE public_id=?",
                params![text, req(row, "target")?],
            )?)
        },
    )
}

#[test]
fn task_history_admits_rows_exactly_at_the_page_byte_limit() -> Result<()> {
    let mut db = fixture()?;
    let task = add(&mut db, "task", None, "History")?;
    let owner = tasks::resolve(&db, &task)?;
    for _ in 0..20 {
        db.execute("INSERT INTO entry_status_history(entry_id,new_status,description) VALUES(?,'blocked','Text')", [owner])?;
    }
    let mut args = json!({"task":task,"status":["blocked"],"limit":1});
    let mut cursor = invoke(&mut db, "task_history", args.clone())?["next_cursor"].take();
    cursor["offset"] = json!(i64::MAX);
    let envelope = json!({"project":"/project","task_id":task,"events":[],"next_cursor":cursor});
    args["limit"] = json!(50);
    check_page_bytes(
        &mut db,
        args,
        |db, args| invoke(db, "task_history", args),
        |rows| envelope.to_string().len() + row_bytes(rows) + rows.len() - 1,
        "events",
        "description",
        |db, row, text| {
            Ok(db.execute(
                "UPDATE entry_status_history SET description=? WHERE id=?",
                params![text, row["id"].as_i64()],
            )?)
        },
    )
}

#[test]
fn task_tags_edits_conflicts_and_filters() -> Result<()> {
    let mut db = fixture()?;
    let parent = add(&mut db, "task", None, "Root")?;
    let new = invoke(
        &mut db,
        "task_add",
        json!({"author":{"kind":"owner"},"type":"decision","parent":parent,"title":"Choose","tags":[" Zoo ","a.b-c_d","ZOO"]}),
    )?;
    let id = &new["id"];
    let shown = invoke(&mut db, "task_show", json!({"task":id}))?;
    assert_eq!(shown["tags"], json!(["a.b-c_d", "zoo"]));
    assert_eq!(
        invoke(&mut db, "task_decisions", json!({}))?["items"][0]["tags"],
        shown["tags"]
    );
    for args in [
        json!({"text":"zoo"}),
        json!({"text":"#Zoo"}),
        json!({"tree_context":true,"tag":["ZOO","zoo","a.b-c_d"]}),
    ] {
        let page = invoke(&mut db, "task_list", args)?;
        assert_eq!(page["items"][1]["tags"], shown["tags"]);
    }
    assert_eq!(
        invoke(&mut db, "task_list", json!({"tag":["zoo","other"]}))?["items"],
        json!([])
    );
    assert!(invoke(&mut db, "task_list", json!({"tag":[]})).is_err());
    let clock: i64 = db.query_row("SELECT counter FROM native_clock", [], |r| r.get(0))?;
    let mut update = |mut patch: Value| {
        patch["author"] = json!({"kind":"owner"});
        patch["task"] = id.clone();
        invoke(&mut db, "task_update", patch)
    };
    for invalid in ["#a", "_a", "a b", "", "å", &"a".repeat(49)] {
        assert!(update(json!({"tags":[invalid]})).is_err());
    }
    assert!(update(json!({"tags":(0..17).map(|i|i.to_string()).collect::<Vec<_>>()})).is_err());
    assert!(update(json!({"tags":[],"add_tags":["a"]})).is_err());
    assert!(update(json!({"add_tags":["A"],"remove_tags":["a"]})).is_err());
    let rev = shown["revision"].as_i64().unwrap();
    let changed = update(json!({"add_tags":["new"],"remove_tags":["Zoo"]}))?;
    assert_eq!(changed["revision"], clock + 1);
    let err = update(json!({"if_revision":rev,"tags":[]})).unwrap_err();
    assert_eq!(
        err.downcast_ref::<crate::error::OriError>()
            .unwrap()
            .detail
            .as_ref()
            .unwrap()["changed_fields"],
        json!(["tags"])
    );
    assert_eq!(
        update(json!({"title":"New","tags":["only"],"options":["Yes","No"]}))?["revision"],
        clock + 2
    );
    assert_eq!(update(json!({"tags":["ONLY"]}))?["revision"], clock + 2);
    assert_eq!(update(json!({"tags":[]}))?["revision"], clock + 3);
    assert_eq!(
        invoke(&mut db, "task_show", json!({"task":id}))?["tags"],
        json!([])
    );
    Ok(())
}

#[test]
fn stale_revision_ignores_resubmitted_unchanged_tags() -> Result<()> {
    let mut db = fixture()?;
    let task = invoke(
        &mut db,
        "task_add",
        json!({"author":{"kind":"owner"},"type":"task","title":"Before","tags":["red"]}),
    )?;
    invoke(
        &mut db,
        "task_update",
        json!({"task":task["id"],"author":{"kind":"owner"},"title":"After","tags":[" RED "]}),
    )?;
    let err=invoke(&mut db,"task_update",json!({"task":task["id"],"author":{"kind":"owner"},"if_revision":task["revision"],"tags":[]})).unwrap_err();
    assert_eq!(
        err.downcast_ref::<crate::error::OriError>()
            .unwrap()
            .detail
            .as_ref()
            .unwrap()["changed_fields"],
        json!(["title"])
    );
    Ok(())
}

#[test]
fn finish_handoff_is_atomic_and_keyless_replay_is_inert() -> Result<()> {
    let mut db = fixture()?;
    let task = add(&mut db, "task", None, "Review")?;
    let args = json!({"task":task,"author":{"kind":"owner"},"key":"review","assignment":"Inspect","used":0});
    for op in ["flow_budget_adopt", "flow_start", "flow_pass_reserve"] {
        invoke(&mut db, op, args.clone())?;
    }
    let before = invoke(&mut db, "task_show", json!({"task":task}))?;
    let mut finish = json!({"task":task,"author":{"kind":"owner"},"key":"review","outcome":"Reviewed","note":"Pass notes","next":"Ship","if_task_revision":0});
    assert!(invoke(&mut db, "flow_pass_finish", finish.clone()).is_err());
    finish["if_task_revision"] = before["revision"].clone();
    let mut blank = finish.clone();
    blank["note"] = json!("  ");
    assert!(invoke(&mut db, "flow_pass_finish", blank).is_err());
    assert!(invoke(&mut db, "flow_pass_assert_idle", json!({"task":task})).is_err());
    let first = invoke(&mut db, "flow_pass_finish", finish.clone())?;
    let replay = invoke(&mut db, "flow_pass_finish", finish)?;
    let after = invoke(&mut db, "task_show", json!({"task":task}))?;
    assert_eq!(after["revision"], first["task_revision"]);
    assert_eq!(replay["task_revision"], first["task_revision"]);
    assert_ne!(after["revision"], before["revision"]);
    assert_eq!(after["next"], "Ship");
    assert_eq!(after["notes"].as_array().unwrap().len(), 1);
    let history = invoke(&mut db, "task_history", json!({"task":task}))?;
    for kind in ["flow_pass_finish", "note", "updated"] {
        assert_eq!(
            history["events"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|e| e["type"] == kind)
                .count(),
            1
        );
    }
    Ok(())
}

#[test]
fn flow_receipts_only_include_task_revision_on_finish() -> Result<()> {
    let mut db = fixture()?;
    let task = add(&mut db, "task", None, "Review")?;
    let args = json!({"task":task,"author":{"kind":"owner"},"key":"review","assignment":"Inspect","used":0});
    let adopt = invoke(&mut db, "flow_budget_adopt", args.clone())?;
    invoke(&mut db, "flow_start", args.clone())?;
    let reserve = invoke(&mut db, "flow_pass_reserve", args)?;
    let finish = invoke(
        &mut db,
        "flow_pass_finish",
        json!({"task":task,"author":{"kind":"owner"},"key":"review","outcome":"Reviewed"}),
    )?;
    assert_eq!(
        [adopt.get("task_revision"), reserve.get("task_revision")],
        [None, None]
    );
    assert!(finish.get("task_revision").is_some());
    Ok(())
}
