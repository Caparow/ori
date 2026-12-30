use super::*;
use crate::ledger::{Ledger, database, receipts::receipt, tests::registered_project};

fn compound(ledger: &Ledger, project: &str, op: &str, args: &Value) -> Result<Value> {
    ledger.write_native(project, |db| {
        receipt(db, project, op, args, || super::call(db, project, op, args))
    })
}

fn add(ledger: &Ledger, project: &str, parent: Option<&Value>) -> Result<Value> {
    ledger.native_call(
        project,
        "task_add",
        &json!({"author":{"kind":"owner"}, "type":"task", "title":"Handoff", "parent":parent}),
    )
}

#[test]
fn compound_flow_publishes_and_replays_only_the_final_state() -> Result<()> {
    let (temp, ledger, project) = registered_project("project")?;
    let task = add(&ledger, &project, None)?;
    let id = &task["id"];
    let native = |op, args: Value| ledger.native_call(&project, op, &args);
    let write = |op, args: &Value| compound(&ledger, &project, op, args);
    let generation = || ledger.read_native(&project, database::project_generation);
    let absent = native("flow_status", json!({"task":id}))?;
    let mut start = json!({"task":id,"author":{"kind":"owner"},"request_key":"start",
        "if_flow_revision":absent["revision"],"if_budget_revision":0,"if_task_revision":task["revision"],
        "used":2,"cap":4,"key":"first","assignment":"Initial review"});
    let before = generation()?;
    let started = write("flow_start_pass", &start)?;
    assert_eq!(generation()?, before + 1);
    assert_eq!(started["flow"], native("flow_status", json!({"task":id}))?);
    assert_eq!(
        started["flow"]["open_passes"],
        json!([{"key":"first","round":3,"assignment":"Initial review"}])
    );
    assert_eq!(started["receipt"]["task_revision"], task["revision"]);
    assert_eq!(
        started["receipt"]["revision"],
        started["flow"]["budget_revision"]
    );

    let advance = json!({"task":id,"author":{"kind":"owner"},"request_key":"advance",
        "if_flow_revision":started["flow"]["revision"],"if_budget_revision":started["receipt"]["revision"],
        "if_task_revision":task["revision"],"key":"first","outcome":"Inspected","note":"Check output",
        "next":"Confirm receipt","next_key":"second","assignment":"Verify"});
    let advanced = write("flow_pass_advance", &advance)?;
    assert_eq!(generation()?, before + 2);
    assert_eq!(advanced["flow"], native("flow_status", json!({"task":id}))?);
    assert_eq!(
        advanced["flow"]["open_passes"],
        json!([{"key":"second","round":4,"assignment":"Verify"}])
    );
    assert_eq!(advanced["receipt"]["key"], "second");
    assert_eq!(advanced["receipt"]["used"], 4);
    let updated = native("task_show", json!({"task":id}))?;
    assert_ne!(updated["revision"], task["revision"]);
    assert_eq!(updated["revision"], advanced["receipt"]["task_revision"]);
    assert_eq!(updated["next"], "Confirm receipt");
    for reply in [&started, &advanced] {
        for field in ["flow", "receipt"] {
            assert_eq!(reply[field]["task_id"], *id);
            assert_eq!(reply[field]["project"], project);
        }
    }
    let history = native("task_history", json!({"task":id}))?;
    let kinds: Vec<_> = history["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["type"].as_str().unwrap())
        .collect();
    assert_eq!(
        &kinds[..7],
        [
            "flow_pass_reserve",
            "updated",
            "note",
            "flow_pass_finish",
            "flow_pass_reserve",
            "flow_budget_adopt",
            "flow_start"
        ]
    );
    drop(ledger);
    let reopened = Ledger::open(temp.path().canonicalize()?.join("home"))?;
    let replay = |op, args: &Value| compound(&reopened, &project, op, args);
    assert_eq!(replay("flow_start_pass", &start)?, started);
    assert_eq!(replay("flow_pass_advance", &advance)?, advanced);
    start["assignment"] = json!("Different review");
    refused(replay("flow_start_pass", &start), ErrorCode::Conflict);
    assert_eq!(
        reopened.read_native(&project, database::project_generation)?,
        before + 2
    );
    Ok(())
}

#[test]
fn flow_start_pass_receipt_rebinds_after_backup_registration() -> Result<()> {
    relocated_receipt("flow_start_pass")
}

#[test]
fn flow_pass_advance_receipt_rebinds_after_backup_registration() -> Result<()> {
    relocated_receipt("flow_pass_advance")
}

fn relocated_receipt(operation: &str) -> Result<()> {
    use crate::ledger::{continuations::EXCERPT, project_data};
    use std::path::Path;

    let (temp, ledger, project) = registered_project("project")?;
    let task = add(&ledger, &project, None)?;
    let id = &task["id"];
    let assignment = "🧭".repeat(EXCERPT);
    let start = json!({"task":id,"author":{"kind":"owner"},"request_key":"start","used":0,
        "key":"first","assignment":assignment});
    let advance = json!({"task":id,"author":{"kind":"owner"},"request_key":"advance",
        "key":"first","outcome":"Checked","next_key":"follow-up","assignment":assignment});
    let started = compound(&ledger, &project, "flow_start_pass", &start)?;
    let (mut original, args) = if operation == "flow_start_pass" {
        (started, &start)
    } else {
        (compound(&ledger, &project, operation, &advance)?, &advance)
    };

    let dest = temp.path().canonicalize()?.join("relocated");
    let dest_base = project_data(&dest);
    std::fs::create_dir_all(&dest_base)?;
    database::open(
        &project_data(Path::new(&project)),
        database::Role::Project,
        true,
    )?
    .execute(
        "VACUUM INTO ?",
        [dest_base.join(database::NAME).to_str().unwrap()],
    )?;
    let relocated = ledger.register(dest.to_str().unwrap())?;
    let before = ledger.read_native(&relocated, database::project_generation)?;
    let replay = compound(&ledger, &relocated, operation, args)?;
    let original_cursor = &original["flow"]["continuations"][0];
    let read = |cursor: &Value| {
        ledger.native_call(&relocated, "task_read", &json!({"task":id,"cursor":cursor}))
    };
    assert_eq!(replay["flow"]["project"], relocated);
    assert_eq!(replay["receipt"]["project"], relocated);
    refused(read(original_cursor), ErrorCode::CursorStale);
    let mut cursor = replay["flow"]["continuations"][0].clone();
    let mut text = String::new();
    while !cursor.is_null() {
        let part = read(&cursor)?;
        text.push_str(part["text"].as_str().unwrap());
        cursor = part["next_cursor"].clone();
    }
    assert_eq!(
        serde_json::from_str::<Value>(&text)?,
        json!([{
            "key":original["receipt"]["key"], "round":original["receipt"]["used"], "assignment":assignment
        }])
    );
    original["flow"]["project"] = relocated.clone().into();
    original["receipt"]["project"] = relocated.clone().into();
    original["flow"]["continuations"][0]["scope"] =
        replay["flow"]["continuations"][0]["scope"].clone();
    assert_eq!(replay, original);
    assert_eq!(
        ledger.read_native(&relocated, database::project_generation)?,
        before
    );

    ledger.native_call(
        &relocated,
        "flow_pass_reserve",
        &json!({"task":id,"author":{"kind":"owner"},
        "key":"later","assignment":"Another handoff"}),
    )?;
    assert_eq!(compound(&ledger, &relocated, operation, args)?, replay);
    refused(
        read(&replay["flow"]["continuations"][0]),
        ErrorCode::CursorStale,
    );
    Ok(())
}

fn snapshot(ledger: &Ledger, project: &str, task: &Value) -> Result<Value> {
    let mut out = json!({"generation":ledger.read_native(project, database::project_generation)?});
    for op in ["flow_status", "task_show", "task_history"] {
        out[op] = ledger.native_call(project, op, &json!({"task":task}))?;
    }
    Ok(out)
}

fn refused(result: Result<Value>, code: ErrorCode) {
    let err = OriError::classify(result.expect_err("unexpected success"));
    assert_eq!(err.code, code, "{err}");
}

const PAST: &str = "2000-02-29T00:00:00Z";

#[test]
fn guarded_pass_accounting_checks_the_start_before_pass_key_shortcuts() -> Result<()> {
    let (_temp, ledger, project) = registered_project("project")?;
    let task = add(&ledger, &project, None)?;
    let id = &task["id"];
    let call = |op, args: Value| ledger.native_call(&project, op, &args);
    compound(
        &ledger,
        &project,
        "flow_start_pass",
        &json!({"task":id,"used":0,
        "author":{"kind":"owner"},"key":"existing","assignment":"Verify"}),
    )?;
    let before = snapshot(&ledger, &project, id)?;
    let mut reserve = json!({"task":id,"key":"existing","assignment":"Verify","author":{"kind":"owner"},
        "if_revision":before["flow_status"]["budget_revision"],"request_key":"reserve"});
    reserve["if_flow_start_event"] = json!("00000000000000000000000000000000");
    refused(
        call("flow_pass_reserve", reserve.clone()),
        ErrorCode::Conflict,
    );
    assert_eq!(snapshot(&ledger, &project, id)?, before);
    reserve
        .as_object_mut()
        .unwrap()
        .remove("if_flow_start_event");
    assert_eq!(call("flow_pass_reserve", reserve)?["used"], 1);

    let mut finish = json!({"task":id,"key":"existing","outcome":"Verified","author":{"kind":"owner"},
        "if_revision":before["flow_status"]["budget_revision"],"request_key":"finish"});
    let before = snapshot(&ledger, &project, id)?;
    finish["if_flow_start_event"] = json!("00000000000000000000000000000000");
    refused(
        call("flow_pass_finish", finish.clone()),
        ErrorCode::Conflict,
    );
    assert_eq!(snapshot(&ledger, &project, id)?, before);
    finish
        .as_object_mut()
        .unwrap()
        .remove("if_flow_start_event");
    assert_eq!(call("flow_pass_finish", finish)?["used"], 1);
    Ok(())
}

#[test]
fn guarded_pass_accounting_rejects_a_restored_fork_with_equal_revisions() -> Result<()> {
    use crate::ledger::project_data;
    use std::path::Path;

    let (temp, ledger, project) = registered_project("project")?;
    let base = project_data(Path::new(&project));
    let file = base.join(database::NAME);
    let backup = temp.path().canonicalize()?.join("fork.db");
    database::open(&base, database::Role::Project, true)?
        .execute("VACUUM INTO ?", [backup.to_str().unwrap()])?;
    let branch = |ledger: &Ledger, title| -> Result<Value> {
        let task = ledger.native_call(
            &project,
            "task_add",
            &json!({"type":"task","title":title,"author":{"kind":"owner"}}),
        )?;
        let id = &task["id"];
        compound(
            ledger,
            &project,
            "flow_start_pass",
            &json!({"task":id,"used":0,"author":{"kind":"owner"},
            "key":"same","assignment":"Check branch"}),
        )?;
        snapshot(ledger, &project, id)
    };
    let old = branch(&ledger, "First branch")?;
    drop(ledger);
    database::open(&base, database::Role::Project, true)?.query_row(
        "PRAGMA journal_mode=DELETE",
        [],
        |r| r.get::<_, String>(0),
    )?;
    std::fs::copy(backup, &file)?;
    database::open(&base, database::Role::Project, true)?;
    let ledger = Ledger::open(temp.path().canonicalize()?.join("home"))?;
    let other = branch(&ledger, "Replacement branch")?;
    let id = &old["task_show"]["id"];
    let old_pin = &old["flow_status"]["flow_start_event"];
    let new_pin = &other["flow_status"]["flow_start_event"];
    assert!(old_pin.is_string() && new_pin.is_string());
    assert_ne!(old_pin, new_pin);
    assert_eq!(old_pin, &old["task_show"]["flow_start_event"]);
    assert_eq!(new_pin, &other["task_show"]["flow_start_event"]);
    assert_eq!(id, &other["task_show"]["id"]);
    assert_eq!(old["task_show"]["revision"], other["task_show"]["revision"]);
    assert_eq!(
        old["flow_status"]["revision"],
        other["flow_status"]["revision"]
    );
    assert_eq!(
        old["flow_status"]["budget_revision"],
        other["flow_status"]["budget_revision"]
    );
    assert_eq!(old["generation"], other["generation"]);

    let call = |op, args: Value| ledger.native_call(&project, op, &args);
    refused(
        call(
            "flow_pass_reserve",
            json!({"task":id,"key":"stale","assignment":"Wrong branch","author":{"kind":"owner"},
        "if_revision":old["flow_status"]["budget_revision"],"if_flow_start_event":old_pin,"request_key":"reserve"}),
        ),
        ErrorCode::Conflict,
    );
    let mut finish = json!({"task":id,"key":"same","outcome":"Checked","next":"Replacement handoff","author":{"kind":"owner"},
        "if_revision":old["flow_status"]["budget_revision"],"if_task_revision":old["task_show"]["revision"],
        "if_flow_start_event":old_pin,"request_key":"finish"});
    refused(
        call("flow_pass_finish", finish.clone()),
        ErrorCode::Conflict,
    );
    assert_eq!(snapshot(&ledger, &project, id)?, other);
    finish["if_flow_start_event"] = new_pin.clone();
    call("flow_pass_finish", finish)?;
    assert_eq!(
        call("task_show", json!({"task":id}))?["next"],
        "Replacement handoff"
    );
    Ok(())
}

#[test]
fn guarded_pass_accounting_refuses_reparented_owner_even_with_matching_budget_revision()
-> Result<()> {
    let (temp, ledger, project) = registered_project("project")?;
    let source = temp.path().join("source");
    std::fs::create_dir(&source)?;
    let source = ledger.register(source.to_str().unwrap())?;

    let seed = |project: &str| -> Result<(Value, Value, Value)> {
        let task = add(&ledger, project, None)?;
        let id = task["id"].clone();
        let started = ledger.native_call(
            project,
            "flow_start",
            &json!({"task":id,"author":{"kind":"owner"}}),
        )?;
        assert!(started.get("flow_start_event").is_none());
        ledger.native_call(
            project,
            "flow_budget_adopt",
            &json!({"task":id,"used":0,"author":{"kind":"owner"}}),
        )?;
        let status = ledger.native_call(project, "flow_status", &json!({"task":id}))?;
        let pin = status["flow_start_event"].clone();
        assert!(pin.is_string());
        let reserve_args = json!({"task":id,"key":"first","assignment":"Verify","author":{"kind":"owner"},
            "if_flow_start_event":pin,"request_key":"start-pass"});
        let reserved = ledger.native_call(project, "flow_pass_reserve", &reserve_args)?;
        let finished = ledger.native_call(
            project,
            "flow_pass_finish",
            &json!({"task":id,"key":"first","outcome":"Done",
            "author":{"kind":"owner"},"if_flow_start_event":pin}),
        )?;
        assert_eq!(finished["used"], reserved["used"]);
        Ok((reserve_args, reserved, finished["revision"].clone()))
    };
    let (reserve, receipt, revision) = seed(&project)?;
    let (source_task, _, other_revision) = seed(&source)?;
    assert_eq!(revision, other_revision);
    let transferred = ledger.native_call(
        &source,
        "task_move",
        &json!({"task":source_task["task"],"root":true,
        "to_project":project,"author":{"kind":"owner"}}),
    )?;
    let id = &reserve["task"];
    let call = |op, args: Value| ledger.native_call(&project, op, &args);
    call(
        "task_move",
        json!({"task":id,"parent":transferred["id"],"author":{"kind":"owner"}}),
    )?;
    let before = snapshot(&ledger, &project, id)?;
    assert_eq!(
        before["flow_status"]["flow_start_event"],
        reserve["if_flow_start_event"]
    );
    assert_eq!(before["flow_status"]["budget_revision"], revision);
    assert_eq!(call("flow_pass_reserve", reserve.clone())?, receipt);
    let mut divergent = reserve.clone();
    divergent["assignment"] = json!("Different payload");
    refused(call("flow_pass_reserve", divergent), ErrorCode::Conflict);
    let mut next = json!({"task":id,"key":"follow-up","assignment":"Review handoff","if_revision":revision,
        "if_flow_start_event":reserve["if_flow_start_event"],"author":{"kind":"owner"}});
    refused(call("flow_pass_reserve", next.clone()), ErrorCode::Conflict);
    assert_eq!(snapshot(&ledger, &project, id)?, before);
    next.as_object_mut().unwrap().remove("if_flow_start_event");
    assert_eq!(call("flow_pass_reserve", next)?["used"], 2);
    Ok(())
}

#[test]
fn flow_start_event_requires_a_proven_latest_start() -> Result<()> {
    let (_temp, ledger, project) = registered_project("project")?;
    let task = add(&ledger, &project, None)?;
    let id = &task["id"];
    let call = |op, args: Value| ledger.native_call(&project, op, &args);
    let started = compound(
        &ledger,
        &project,
        "flow_start_pass",
        &json!({"task":id,"used":0,
        "author":{"kind":"owner"},"key":"first","assignment":"First flow"}),
    )?;
    let pin = &started["flow"]["flow_start_event"];
    let timeline = crate::ledger::tests::exec(
        &ledger,
        "timeline",
        json!({"project":project,"task":id,"event":["flow_start"]}),
    )?;
    assert_eq!(timeline["items"][0]["event_id"], *pin);
    assert!(pin.is_string());
    ledger.write_native(&project, |db| {
        let owner = owners::resolve(db, id.as_str().unwrap())?;
        db.execute(
            "INSERT INTO work_events(owner,address,event,source)
             SELECT owner,address,json_set(json_remove(event,'$.instance'),'$.recorded_at',?2),NULL
             FROM work_events WHERE owner=?1 AND json_extract(event,'$.type')='flow_start'",
            params![owner, PAST],
        )?;
        Ok(())
    })?;
    let before = snapshot(&ledger, &project, id)?;
    assert!(before["task_show"]["flow_start_event"].is_null());
    assert!(before["flow_status"]["flow_start_event"].is_null());
    let mut finish = json!({"task":id,"key":"first","outcome":"Verified","author":{"kind":"owner"},"if_flow_start_event":pin});
    refused(
        call("flow_pass_finish", finish.clone()),
        ErrorCode::Conflict,
    );
    assert_eq!(snapshot(&ledger, &project, id)?, before);
    finish
        .as_object_mut()
        .unwrap()
        .remove("if_flow_start_event");
    call("flow_pass_finish", finish)?;
    Ok(())
}

#[test]
fn transferred_flow_needs_a_fresh_local_start_and_cannot_reuse_a_retired_pass() -> Result<()> {
    let (temp, ledger, project) = registered_project("project")?;
    let task = add(&ledger, &project, None)?;
    let dest = temp.path().join("destination");
    std::fs::create_dir(&dest)?;
    let dest = ledger.register(dest.to_str().unwrap())?;
    let started = compound(
        &ledger,
        &project,
        "flow_start_pass",
        &json!({"task":task["id"],"used":0,
        "author":{"kind":"owner"},"key":"first","assignment":"First flow"}),
    )?;
    let prior_pin = &started["flow"]["flow_start_event"];
    assert!(prior_pin.is_string());
    let moved = ledger.native_call(
        &project,
        "task_move",
        &json!({"task":task["id"],"root":true,
        "to_project":dest,"author":{"kind":"owner"}}),
    )?;
    let id = &moved["id"];
    let call = |op, mut args: Value| {
        args["task"] = id.clone();
        args["author"] = json!({"kind":"owner"});
        ledger.native_call(&dest, op, &args)
    };
    assert!(call("flow_status", json!({}))?["flow_start_event"].is_null());
    ledger.write_native(&dest, |db| {
        let owner = owners::resolve(db, id.as_str().unwrap())?;
        // A matching numeric instance does not make a transferred event local.
        db.execute(
            "UPDATE work_events SET event=json_set(event,'$.instance',
            (SELECT id FROM work_flows WHERE owner=?1 AND current=1))
            WHERE owner=?1 AND json_extract(event,'$.type')='flow_start'",
            [owner],
        )?;
        Ok(())
    })?;
    let before = snapshot(&ledger, &dest, id)?;
    assert!(before["task_show"]["flow_start_event"].is_null());
    assert!(before["flow_status"]["flow_start_event"].is_null());
    refused(
        call(
            "flow_pass_finish",
            json!({"key":"first","outcome":"Checked",
        "if_revision":before["flow_status"]["budget_revision"],"if_flow_start_event":prior_pin}),
        ),
        ErrorCode::Conflict,
    );
    assert_eq!(snapshot(&ledger, &dest, id)?, before);
    call(
        "flow_pass_finish",
        json!({"key":"first","outcome":"Checked"}),
    )?;
    call("flow_close", json!({"outcome":"Done"}))?;
    call("task_archive", json!({"archive_disposition":"cancelled"}))?;
    call("task_reopen", json!({}))?;
    assert!(call("flow_status", json!({}))?["flow_start_event"].is_null());
    call("flow_start", json!({}))?;
    let local = snapshot(&ledger, &dest, id)?;
    let pin = &local["flow_status"]["flow_start_event"];
    assert!(pin.is_string());
    assert_ne!(pin, prior_pin);
    assert_eq!(local["task_show"]["flow_start_event"], *pin);
    for (op, args) in [
        (
            "flow_pass_reserve",
            json!({"key":"first","assignment":"First flow","if_flow_start_event":pin}),
        ),
        (
            "flow_pass_finish",
            json!({"key":"first","outcome":"Checked","if_flow_start_event":pin}),
        ),
        (
            "flow_pass_reserve",
            json!({"key":"second","assignment":"Local flow","if_flow_start_event":prior_pin}),
        ),
    ] {
        refused(call(op, args), ErrorCode::Conflict);
    }
    assert_eq!(snapshot(&ledger, &dest, id)?, local);
    assert_eq!(
        call(
            "flow_pass_reserve",
            json!({"key":"first","assignment":"First flow"})
        )?["used"],
        1
    );
    assert_eq!(
        call(
            "flow_pass_reserve",
            json!({"key":"second","assignment":"Local flow","if_flow_start_event":pin})
        )?["used"],
        2
    );
    Ok(())
}

#[test]
fn compound_flow_advances_a_child_without_reusing_or_forking_keys() -> Result<()> {
    let (temp, ledger, project) = registered_project("project")?;
    let root = add(&ledger, &project, None)?;
    let root = &root["id"];
    let child = add(&ledger, &project, Some(root))?;
    let child = &child["id"];
    let moved = add(&ledger, &project, Some(root))?;
    let moved = &moved["id"];
    let dest = temp.path().join("destination");
    std::fs::create_dir(&dest)?;
    let dest = ledger.register(dest.to_str().unwrap())?;
    let native = |op, mut args: Value| {
        args["author"] = json!({"kind":"owner"});
        ledger.native_call(&project, op, &args)
    };
    native("flow_budget_adopt", json!({"task":root,"used":3,"cap":10}))?;
    native("flow_start", json!({"task":moved}))?;
    native(
        "flow_pass_reserve",
        json!({"task":moved,"key":"moved","assignment":"Inspect"}),
    )?;
    native(
        "flow_pass_finish",
        json!({"task":moved,"key":"moved","outcome":"Inspected"}),
    )?;
    native("flow_close", json!({"task":moved,"outcome":"Delivered"}))?;
    native(
        "task_move",
        json!({"task":moved,"root":true,"to_project":dest}),
    )?;
    let started = compound(
        &ledger,
        &project,
        "flow_start_pass",
        &json!({"task":root,"used":3,"cap":10,"author":{"kind":"owner"},"key":"root","assignment":"Root review"}),
    )?;
    assert_eq!(started["receipt"]["used"], 5);
    native("flow_start", json!({"task":child}))?;
    native("flow_pause", json!({"task":child,"next":"Flow handoff"}))?;
    native("flow_resume", json!({"task":child}))?;
    native("task_update", json!({"task":child,"next":"Old handoff"}))?;
    native(
        "flow_pass_reserve",
        json!({"task":child,"key":"source","assignment":"Review"}),
    )?;
    native(
        "flow_pass_reserve",
        json!({"task":child,"key":"existing","assignment":"Follow-up"}),
    )?;
    let before = snapshot(&ledger, &project, child)?;
    let mut advance = json!({"task":child,"author":{"kind":"owner"},"key":"source","outcome":"Inspected",
        "next":null,"next_key":"destination","assignment":"Follow-up",
        "if_flow_revision":before["flow_status"]["revision"],"if_budget_revision":before["flow_status"]["budget_revision"],
        "if_task_revision":before["task_show"]["revision"]});
    for (field, value, code) in [
        ("if_flow_revision", json!(0), ErrorCode::Conflict),
        ("if_budget_revision", json!(0), ErrorCode::Conflict),
        ("if_task_revision", json!(0), ErrorCode::Conflict),
        ("next_key", json!("source"), ErrorCode::Conflict),
        ("next_key", json!("moved"), ErrorCode::Conflict),
        ("next_key", json!("existing"), ErrorCode::Conflict),
        ("key", json!("root"), ErrorCode::Conflict),
        ("key", json!("missing"), ErrorCode::NotFound),
        ("next_key", json!("/invalid"), ErrorCode::InvalidArgument),
        (
            "assignment",
            json!("Invalid\ntext"),
            ErrorCode::InvalidArgument,
        ),
        ("note", json!(" \t"), ErrorCode::InvalidArgument),
    ] {
        let mut attempt = advance.clone();
        attempt[field] = value;
        refused(
            compound(&ledger, &project, "flow_pass_advance", &attempt),
            code,
        );
        assert_eq!(snapshot(&ledger, &project, child)?, before);
    }
    for guard in ["if_flow_revision", "if_budget_revision", "if_task_revision"] {
        advance.as_object_mut().unwrap().remove(guard);
    }
    let mut fork = advance.clone();
    fork["next_key"] = json!("fork");
    let (left, right) = std::thread::scope(|s| {
        let left = s.spawn(|| compound(&ledger, &project, "flow_pass_advance", &advance));
        let right = s.spawn(|| compound(&ledger, &project, "flow_pass_advance", &fork));
        (left.join().unwrap(), right.join().unwrap())
    });
    let (done, conflict) = match (left, right) {
        (Ok(done), Err(conflict)) | (Err(conflict), Ok(done)) => (done, conflict),
        pair => panic!("expected exactly one advance: {pair:?}"),
    };
    refused(Err(conflict), ErrorCode::Conflict);
    let after = snapshot(&ledger, &project, child)?;
    assert_eq!(
        after["generation"].as_i64().unwrap(),
        before["generation"].as_i64().unwrap() + 1
    );
    assert_eq!(done["flow"], after["flow_status"]);
    assert_eq!(done["flow"]["next"], "Flow handoff");
    assert!(after["task_show"]["next"].is_null());
    assert_eq!(done["receipt"]["used"], 8);
    assert_eq!(
        done["flow"]["open_passes"],
        json!([
            {"key":"existing","round":7,"assignment":"Follow-up"},
            {"key":done["receipt"]["key"],"round":8,"assignment":"Follow-up"}
        ])
    );
    assert_eq!(done["flow"]["budget"]["open"], 3);
    Ok(())
}

#[test]
fn flow_context_projects_text_and_resumes_through_task_read() -> Result<()> {
    let (_temp, ledger, project) = registered_project("project")?;
    let root = add(&ledger, &project, None)?;
    let root = &root["id"];
    let child = add(&ledger, &project, Some(root))?;
    let task = &child["id"];
    let native = |op, mut args: Value| {
        args["author"] = json!({"kind":"owner"});
        ledger.native_call(&project, op, &args)
    };
    let header = || {
        ledger.read_native(&project, |db| {
            let id = task.as_str().unwrap();
            context_header(db, &project, owners::resolve(db, id)?, id)
        })
    };
    let absent = header()?;
    assert_eq!(absent["state"], "absent");
    assert_eq!(absent["budget_root"], *root);
    assert_eq!(absent["budget_revision"], 0);
    assert!(absent["budget"].is_null());
    assert_eq!(
        absent["revision"],
        native("flow_status", json!({"task":task}))?["revision"]
    );
    native("flow_budget_adopt", json!({"task":root,"used":1,"cap":5}))?;
    native("flow_start", json!({"task":task}))?;
    native(
        "flow_pass_reserve",
        json!({"task":task,"key":"check","assignment":"Inspect"}),
    )?;
    let reason = "🌳\0\\\"".repeat(crate::ledger::continuations::EXCERPT);
    native(
        "flow_await",
        json!({"task":task,"reason":reason,"wait_key":"confirm"}),
    )?;
    let mut status = native("flow_status", json!({"task":task}))?;
    assert_eq!(status["open_passes"][0]["key"], "check");
    assert!(status["flow_start_event"].is_string());
    for field in [
        "open_passes",
        "previous_state",
        "task_id",
        "project",
        "flow_start_event",
    ] {
        status.as_object_mut().unwrap().remove(field);
    }
    status["budget_root"] = root.clone();
    let header = header()?;
    assert_eq!(header, status);
    let mut cursor = header["continuations"][0].clone();
    assert_eq!(cursor["field"], "/wait/reason");
    let mut text = header["wait"]["reason"].as_str().unwrap().to_owned();
    while !cursor.is_null() {
        let part = native("task_read", json!({"task":task,"cursor":cursor}))?;
        text.push_str(part["text"].as_str().unwrap());
        cursor = part["next_cursor"].clone();
    }
    assert_eq!(text, reason);
    Ok(())
}

#[test]
fn compound_flow_rolls_back_start_before_reserving() -> Result<()> {
    let (_temp, ledger, project) = registered_project("project")?;
    let task = add(&ledger, &project, None)?;
    let id = &task["id"];
    let before = snapshot(&ledger, &project, id)?;
    let mut start = json!({"task":id,"author":{"kind":"owner"},"request_key":"start",
        "if_flow_revision":before["flow_status"]["revision"],"if_budget_revision":0,"if_task_revision":task["revision"],
        "used":0,"key":"first","assignment":"Review"});
    for (field, value, code) in [
        ("if_flow_revision", json!(0), ErrorCode::Conflict),
        ("if_budget_revision", json!(1), ErrorCode::Conflict),
        ("if_task_revision", json!(0), ErrorCode::Conflict),
        (
            "deadline",
            json!("2001-02-29T00:00:00Z"),
            ErrorCode::InvalidArgument,
        ),
        ("deadline", json!(PAST), ErrorCode::DeadlineReached),
        ("cap", json!(0), ErrorCode::BudgetExhausted),
        ("used", json!(i64::MAX), ErrorCode::BudgetExhausted),
    ] {
        let mut attempt = start.clone();
        attempt[field] = value;
        refused(
            compound(&ledger, &project, "flow_start_pass", &attempt),
            code,
        );
        assert_eq!(snapshot(&ledger, &project, id)?, before);
    }
    let child = add(&ledger, &project, Some(id))?;
    let mut attempt = start.clone();
    attempt["task"] = child["id"].clone();
    attempt["if_task_revision"] = child["revision"].clone();
    let child_before = snapshot(&ledger, &project, &child["id"])?;
    attempt["if_flow_revision"] = child_before["flow_status"]["revision"].clone();
    refused(
        compound(&ledger, &project, "flow_start_pass", &attempt),
        ErrorCode::InvalidArgument,
    );
    assert_eq!(snapshot(&ledger, &project, &child["id"])?, child_before);

    let adopt = ledger.native_call(
        &project,
        "flow_budget_adopt",
        &json!({"task":id,"author":{"kind":"owner"},"used":0,"cap":2}),
    )?;
    start["if_budget_revision"] = adopt["revision"].clone();
    let adopted = snapshot(&ledger, &project, id)?;
    refused(
        compound(&ledger, &project, "flow_start_pass", &start),
        ErrorCode::Conflict,
    );
    assert_eq!(snapshot(&ledger, &project, id)?, adopted);
    start["cap"] = json!(2);
    assert_eq!(
        compound(&ledger, &project, "flow_start_pass", &start)?["receipt"]["used"],
        1
    );
    Ok(())
}

#[test]
fn compound_flow_rolls_back_finish_when_destination_cannot_reserve() -> Result<()> {
    for (cap, deadline, code) in [
        (1, None, ErrorCode::BudgetExhausted),
        (2, Some(PAST), ErrorCode::DeadlineReached),
    ] {
        let (_temp, ledger, project) = registered_project("project")?;
        let task = add(&ledger, &project, None)?;
        let id = &task["id"];
        let native = |op, args: Value| ledger.native_call(&project, op, &args);
        compound(
            &ledger,
            &project,
            "flow_start_pass",
            &json!({"task":id,"used":0,"cap":cap,
            "author":{"kind":"owner"},"key":"source","assignment":"Review"}),
        )?;
        if let Some(deadline) = deadline {
            // Exercise an elapsed budget without waiting for wall-clock time in the test.
            ledger.write_native(&project, |db| {
                Ok(db.execute("UPDATE work_budgets SET deadline=? WHERE owner=(SELECT owner FROM task_ids WHERE public_id=?)",
                    params![deadline, id.as_str()])?)
            })?;
        }
        let before = snapshot(&ledger, &project, id)?;
        let finish = json!({"task":id,"author":{"kind":"owner"},"request_key":"handoff",
            "key":"source","outcome":"Inspected","note":"Checked settings","next":"Ship"});
        let mut advance = finish.clone();
        advance["next_key"] = json!("destination");
        advance["assignment"] = json!("Follow-up");
        refused(
            compound(&ledger, &project, "flow_pass_advance", &advance),
            code,
        );
        assert_eq!(snapshot(&ledger, &project, id)?, before);
        let done = native("flow_pass_finish", finish)?;
        assert_eq!(done["used"], 1);
        assert_eq!(
            native("flow_status", json!({"task":id}))?["open_passes"],
            json!([])
        );
        assert_eq!(native("task_show", json!({"task":id}))?["next"], "Ship");
    }
    Ok(())
}
