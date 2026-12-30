use super::*;
use crate::ledger::{continuations::output::context_page_bytes, paging::PAGE_BYTES};

fn write(db: &mut Connection, name: &str, task: &str, mut args: Value) -> Result<Value> {
    args["author"] = json!({"kind":"owner"});
    args["task"] = task.into();
    invoke(db, name, args)
}

#[test]
fn aggregate_escaped_headers_resume_at_the_actual_utf8_prefix() -> Result<()> {
    let mut db = fixture()?;
    let task = add(&mut db, "task", None, "Oversized")?;
    let desc = "\u{1}".repeat(8000);
    let next = "\u{2}".repeat(4000);
    let reason = "\u{3}".repeat(6000);
    let checkpoint = "α🪶界".repeat(900);
    write(
        &mut db,
        "task_update",
        &task,
        json!({"status":"blocked", "desc":desc, "next":next, "reason":reason}),
    )?;
    write(&mut db, "flow_start", &task, json!({}))?;
    write(
        &mut db,
        "flow_await",
        &task,
        json!({"reason":reason, "wait_key":"reply", "checkpoint":checkpoint}),
    )?;
    for label in ["first", "second"] {
        write(
            &mut db,
            "task_note",
            &task,
            json!({"text":format!("{label}{desc}")}),
        )?;
    }
    let page = invoke(&mut db, "task_context", json!({"task":task}))?;
    assert!(context_page_bytes("/project", &page)? <= PAGE_BYTES);
    assert!(page["next_cursor"].is_object());
    assert_eq!(page["task"]["reason_truncated"], true);
    assert_eq!(page["evidence"][0]["truncated"], true);
    for (section, field, expected) in [
        ("task", "/desc", &desc),
        ("task", "/next", &next),
        ("flow", "/wait/reason", &reason),
        ("flow", "/checkpoint", &checkpoint),
    ] {
        let header = &page[section];
        let mut actual = header.pointer(field).unwrap().as_str().unwrap().to_owned();
        let mut cursor = header["continuations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["field"] == field)
            .unwrap()
            .clone();
        loop {
            assert_eq!(cursor["offset"], actual.len());
            let chunk = invoke(&mut db, "task_read", json!({"task":task,"cursor":cursor}))?;
            assert!(!req(&chunk, "text")?.is_empty());
            actual.push_str(chunk["text"].as_str().unwrap());
            if chunk["eof"] == true {
                break;
            }
            cursor = chunk["next_cursor"].clone();
        }
        assert_eq!(&actual, expected);
    }
    Ok(())
}

#[test]
fn a_byte_stop_keeps_sections_in_step_and_does_not_repeat_rows() -> Result<()> {
    let mut db = fixture()?;
    let task = add(&mut db, "task", None, "Pages")?;
    let mut expected = Vec::new();
    for n in 0..30 {
        let note = format!("{n}\0{}", "\u{1}".repeat(500));
        let decision = add(&mut db, "decision", Some(&task), &format!("Choose {n}"))?;
        write(&mut db, "task_note", &task, json!({"text":note}))?;
        expected.push((decision, note));
    }
    let mut args = json!({"task":task,"limit":100});
    let mut seen = 0;
    let mut pages = 0;
    loop {
        let mut page = invoke(&mut db, "task_context", args.clone())?;
        assert!(context_page_bytes("/project", &page)? <= PAGE_BYTES);
        let notes = page["evidence"].as_array().unwrap();
        let decisions = page["decisions"].as_array().unwrap();
        assert_eq!(notes.len(), decisions.len());
        assert!(!notes.is_empty());
        for (note, decision) in notes.iter().zip(decisions) {
            assert_eq!(decision["id"], expected[seen].0);
            assert_eq!(note["text"], expected[expected.len() - seen - 1].1);
            assert_eq!(note["truncated"], false);
            seen += 1;
        }
        pages += 1;
        args["cursor"] = page["next_cursor"].take();
        if args["cursor"].is_null() {
            break;
        }
    }
    assert!(pages > 1);
    assert_eq!(seen, expected.len());
    Ok(())
}

#[test]
fn evidence_retains_the_last_review_field_withdrawal_but_not_repeated_clears() -> Result<()> {
    let mut db = fixture()?;
    let task = invoke(
        &mut db,
        "task_add",
        json!({
            "type":"task", "title":"Inspect", "author":{"kind":"owner"}, "verdict":"pass"
        }),
    )?;
    let id = req(&task, "id")?;
    let removed = write(&mut db, "task_update", id, json!({"verdict":null}))?;
    write(&mut db, "task_update", id, json!({"verdict":null}))?;
    write(
        &mut db,
        "task_update",
        id,
        json!({"verdict":null, "title":"Inspect again"}),
    )?;
    let page = invoke(&mut db, "task_context", json!({"task":id, "limit":1}))?;
    let latest = &page["evidence"][0];
    assert_eq!(latest["revision"], removed["revision"]);
    assert_eq!(latest["type"], "updated");
    assert!(latest["verdict"].is_null());
    let prior = invoke(
        &mut db,
        "task_context",
        json!({"task":id,"cursor":page["next_cursor"]}),
    )?;
    assert_eq!(prior["evidence"].as_array().unwrap().len(), 1);
    assert_eq!(prior["evidence"][0]["verdict"], "pass");
    Ok(())
}

#[test]
fn actionable_decisions_precede_history_and_scoped_decisions_inherit_ancestor_state() -> Result<()>
{
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Root")?;
    let branch = add(&mut db, "sub_task", Some(&root), "Rejected")?;
    let old = add(&mut db, "decision", Some(&branch), "Still needed?")?;
    write(
        &mut db,
        "task_update",
        &branch,
        json!({"status":"closed","disposition":"rejected"}),
    )?;
    let answered = add(&mut db, "decision", Some(&root), "Done?")?;
    write(&mut db, "task_answer", &answered, json!({"answer":"Yes"}))?;
    let current = add(&mut db, "decision", Some(&root), "Proceed?")?;
    let open = invoke(
        &mut db,
        "task_decisions",
        json!({"task":root, "state":"open"}),
    )?;
    assert_eq!(open["items"].as_array().unwrap().len(), 1);
    assert_eq!(open["items"][0]["id"], current);
    let first = invoke(&mut db, "task_context", json!({"task":root,"limit":1}))?;
    assert_eq!(first["decisions"][0]["id"], current);
    let rest = invoke(
        &mut db,
        "task_context",
        json!({"task":root,"cursor":first["next_cursor"]}),
    )?;
    assert_eq!(rest["decisions"][0]["id"], old);
    assert_eq!(rest["decisions"][1]["id"], answered);
    let scoped = invoke(&mut db, "task_context", json!({"task":old}))?;
    assert_eq!(scoped["decisions"][0]["ancestor_historical"], true);
    let scoped = invoke(&mut db, "task_context", json!({"task":answered}))?;
    assert_eq!(scoped["decisions"][0]["ancestor_historical"], false);
    for archived in [false, true] {
        if archived {
            write(
                &mut db,
                "task_archive",
                &root,
                json!({"archive_disposition":"cancelled","reason":"Retired"}),
            )?;
        }
        let listed = invoke(
            &mut db,
            "task_decisions",
            json!({"task":root,"state":"any"}),
        )?;
        let page = invoke(&mut db, "task_context", json!({"task":root}))?;
        for item in listed["items"].as_array().unwrap() {
            let row = page["decisions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == item["id"])
                .unwrap();
            for key in ["status", "archived", "ancestor_historical", "resolution"] {
                assert_eq!(row[key], item[key]);
            }
        }
    }
    Ok(())
}

#[test]
fn evidence_omits_suppressed_updates_and_unchanged_patch_fields_before_limiting() -> Result<()> {
    let mut db = fixture()?;
    let id = add(&mut db, "defect", None, "Finding")?;
    let evidence = json!({"evidence":"original", "working_revision":"a"});
    let original = write(&mut db, "task_update", &id, evidence.clone())?;
    write(&mut db, "task_update", &id, evidence.clone())?;
    write(
        &mut db,
        "task_update",
        &id,
        json!({"title":"Renamed", "evidence":"original"}),
    )?;
    write(
        &mut db,
        "task_update",
        &id,
        json!({"verdict":"fail", "working_revision":"a"}),
    )?;
    let page = invoke(&mut db, "task_context", json!({"task":id,"limit":2}))?;
    let events = page["evidence"].as_array().unwrap();
    assert_eq!(events[0]["verdict"], "fail");
    assert!(events[0]["working_revision"].is_null());
    assert_eq!(events[1]["revision"], original["revision"]);
    assert_eq!(events[1]["evidence"], evidence["evidence"]);
    assert_eq!(events[1]["working_revision"], evidence["working_revision"]);
    assert!(page["next_cursor"].is_null());
    Ok(())
}

#[test]
fn an_irreducible_identity_is_not_shortened_or_returned_with_a_nonprogress_cursor() -> Result<()> {
    for key_bytes in [PAGE_BYTES / 2, PAGE_BYTES] {
        let mut db = fixture()?;
        db.execute("UPDATE task_project SET key=?", ["X".repeat(key_bytes)])?;
        let task = add(&mut db, "task", None, "Large project key")?;
        let err = invoke(&mut db, "task_context", json!({"task":task})).unwrap_err();
        assert_eq!(
            crate::error::OriError::classify(err).code,
            crate::error::ErrorCode::InvalidArgument
        );
    }
    Ok(())
}

#[test]
fn scope_includes_external_findings_but_only_direct_active_inbound_blocks() -> Result<()> {
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Root")?;
    let child = add(&mut db, "sub_task", Some(&root), "Work")?;
    let peer = add(&mut db, "task", None, "Peer")?;
    let source = add(
        &mut db,
        "task",
        None,
        &"界".repeat(crate::limits::PREVIEW_CHARS + 1),
    )?;
    let closed = add(&mut db, "task", None, "Closed")?;
    let hidden = add(&mut db, "sub_task", Some(&closed), "Hidden")?;
    for sender in [&source, &closed, &hidden] {
        write(
            &mut db,
            "task_link",
            sender,
            json!({"relation":"block","targets":[root]}),
        )?;
    }
    write(
        &mut db,
        "task_link",
        &root,
        json!({"relation":"block","targets":[peer]}),
    )?;
    write(
        &mut db,
        "task_link",
        &source,
        json!({"relation":"duplicate","targets":[root]}),
    )?;
    let local = add(&mut db, "defect", Some(&child), "Regression")?;
    let remote = add(&mut db, "backlog_item", Some(&peer), "External")?;
    write(
        &mut db,
        "task_update",
        &remote,
        json!({"affected":child,"blocking":true,"severity":"high"}),
    )?;
    let elsewhere = add(&mut db, "defect", Some(&child), "Another target")?;
    write(&mut db, "task_update", &elsewhere, json!({"affected":peer}))?;
    let fixed = add(&mut db, "defect", Some(&root), "Fixed")?;
    write(
        &mut db,
        "task_update",
        &fixed,
        json!({"finding_status":"Closed"}),
    )?;
    let retired = add(&mut db, "defect", Some(&hidden), "Retired branch")?;
    write(&mut db, "task_update", &retired, json!({"affected":root}))?;
    write(&mut db, "task_update", &closed, json!({"status":"closed"}))?;
    let reason = "Needs approval".repeat(200);
    write(
        &mut db,
        "task_update",
        &root,
        json!({"status":"blocked","reason":reason}),
    )?;
    let args = json!({"task":root});
    let page = invoke(&mut db, "task_context", args.clone())?;
    let links = invoke(&mut db, "task_links", args.clone())?;
    let expected = links["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["edge"]["source"] == source && item["edge"]["relation"] == "block")
        .unwrap();
    assert_eq!(
        page["blockers"],
        json!([{"link":expected,"title_truncated":true}])
    );
    let findings = page["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 2);
    for (finding, id) in findings.iter().zip([local, remote]) {
        let item = invoke(&mut db, "task_show", json!({"task":id}))?;
        for field in [
            "id",
            "revision",
            "status",
            "severity",
            "finding_kind",
            "blocking",
        ] {
            assert_eq!(finding[field], item[field]);
        }
        assert_eq!(finding["affected"], child);
    }
    let history = invoke(
        &mut db,
        "task_history",
        json!({"task":root,"status":["blocked"]}),
    )?;
    assert_eq!(
        page["task"]["recorded_at"],
        history["events"][0]["recorded_at"]
    );
    assert_eq!(page["task"]["reason_truncated"], true);
    assert!(reason.starts_with(req(&page["task"], "reason")?));
    let status = invoke(&mut db, "flow_status", args.clone())?;
    assert_eq!(page["flow"]["revision"], status["revision"]);
    assert_eq!(page["flow"]["state"], "absent");
    write(&mut db, "task_update", &root, json!({"status":"closed"}))?;
    let old = invoke(&mut db, "task_context", json!({"task":child}))?;
    assert_eq!(old["task"]["historical"], true);
    assert_eq!(old["findings"], json!([]));
    assert!(invoke(&mut db, "task_context", args)?["task"]["reason"].is_null());
    assert!(invoke(&mut db, "task_context", json!({"task":"WORK-T-404"})).is_err());
    Ok(())
}

#[test]
fn context_pages_pin_history_and_separate_local_passes_from_shared_charges() -> Result<()> {
    let mut db = fixture()?;
    let root = add(&mut db, "task", None, "Root")?;
    let task = add(&mut db, "sub_task", Some(&root), "Review")?;
    let answered = add(&mut db, "decision", Some(&task), "A?")?;
    write(&mut db, "task_answer", &answered, json!({"answer":"Yes"}))?;
    let open = add(&mut db, "decision", Some(&task), "B?")?;
    add(&mut db, "decision", Some(&root), "Sibling?")?;
    write(
        &mut db,
        "task_update",
        &task,
        json!({"next":"task handoff","assignee":"team"}),
    )?;
    write(&mut db, "flow_budget_adopt", &root, json!({"used":7}))?;
    for id in [&root, &task] {
        write(&mut db, "flow_start", id, json!({}))?;
        write(
            &mut db,
            "flow_pass_reserve",
            id,
            json!({"key":id,"assignment":"check"}),
        )?;
    }
    write(&mut db, "flow_pause", &task, json!({"next":"flow handoff"}))?;
    write(&mut db, "task_note", &root, json!({"text":"root note"}))?;
    write(&mut db, "task_log", &root, json!({"text":"root log"}))?;
    write(&mut db, "task_note", &task, json!({"text":"local note"}))?;
    write(
        &mut db,
        "task_update",
        &task,
        json!({"status":"blocked","lens":"style","verdict":"blocked"}),
    )?;
    let page = invoke(&mut db, "task_context", json!({"task":task,"limit":1}))?;
    let status = invoke(&mut db, "flow_status", json!({"task":task}))?;
    assert_eq!(page["task"]["root_id"], root);
    assert_eq!(page["task"]["next"], "task handoff");
    for field in [
        "state",
        "revision",
        "since",
        "next",
        "budget_revision",
        "budget",
    ] {
        assert_eq!(page["flow"][field], status[field]);
    }
    assert_eq!(page["flow"]["budget"]["open"], 2);
    assert_eq!(
        page["open_passes"][0]["round"],
        status["open_passes"][0]["round"]
    );
    assert_eq!(page["decisions"][0]["id"], open);
    assert_eq!(page["evidence"][0]["type"], "status");
    assert_eq!(page["evidence"][0]["verdict"], "blocked");
    let pinned = json!({"task":task,"cursor":page["history_cursor"]});
    assert_eq!(
        invoke(&mut db, "task_history", pinned.clone())?,
        invoke(&mut db, "task_history", json!({"task":task}))?
    );
    let next = json!({"task":task,"cursor":page["next_cursor"]});
    let tail = invoke(&mut db, "task_context", next.clone())?;
    assert_eq!(tail["decisions"][0]["id"], answered);
    assert_eq!(tail["decisions"][0]["answer"], "Yes");
    assert_eq!(tail["open_passes"], json!([]));
    assert_eq!(tail["evidence"][0]["text"], "local note");
    assert_eq!(tail["evidence"][1]["text"], "root log");
    assert_eq!(tail["evidence"][1]["task_id"], root);
    assert_eq!(tail["evidence"].as_array().unwrap().len(), 2);
    assert!(tail["next_cursor"].is_null());
    assert!(
        invoke(
            &mut db,
            "task_context",
            json!({"task":root,"cursor":next["cursor"]})
        )
        .is_err()
    );
    db.execute("UPDATE search_commits SET stamp=randomblob(16)", [])?;
    for (tool, query) in [("task_history", pinned), ("task_context", next)] {
        let err = invoke(&mut db, tool, query).unwrap_err();
        assert_eq!(
            crate::error::OriError::classify(err).code,
            crate::error::ErrorCode::CursorStale
        );
    }
    Ok(())
}
