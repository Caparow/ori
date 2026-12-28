use super::*;
use crate::error::{ErrorCode, OriError};
use crate::ledger::tests::{exec, registered_project};

struct Project {
    _temp: tempfile::TempDir,
    ledger: Ledger,
    path: String,
}

impl Project {
    fn new() -> Result<Self> {
        let (_temp, ledger, path) = registered_project("project")?;
        Ok(Self {
            _temp,
            ledger,
            path,
        })
    }

    fn call(&self, tool: &str, mut args: Value) -> Result<Value> {
        args["project"] = self.path.as_str().into();
        if crate::operations::lookup(tool)?.has("author") {
            args["author"] = json!({"kind":"owner"});
        }
        exec(&self.ledger, tool, args)
    }

    fn item(&self, id: &str) -> Result<Value> {
        let shown = self.call("task_show", json!({"task":id}))?;
        Ok(json!({"task":id,"if_revision":shown["revision"]}))
    }

    fn position(&self) -> Result<(i64, i64)> {
        self.ledger.read_native(&self.path, |db| {
            Ok(db.query_row(
                "SELECT generation,(SELECT count(*) FROM native_receipts) FROM project_state",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?)
        })
    }

    fn update_state(&self) -> Result<String> {
        self.ledger.read_native(&self.path, |db| {
            Ok(db.query_row(
                "SELECT json_array(generation, (SELECT counter FROM native_clock),
                (SELECT json_group_array(json_array(id,revision,data)) FROM work_nodes),
                (SELECT json_group_array(json_array(owner,tag)) FROM task_tags),
                (SELECT count(*) FROM entry_status_history),
                (SELECT count(*) FROM work_events),
                (SELECT count(*) FROM native_receipts),
                (SELECT json_group_array(json_array(seq,family,source_key)) FROM corpus_changes))
                FROM project_state",
                [],
                |r| r.get(0),
            )?)
        })
    }

    fn refused_update(&self, args: Value, code: ErrorCode) -> Result<()> {
        let before = self.update_state()?;
        let error = self.call("task_update_bulk", args).unwrap_err();
        assert_eq!(OriError::classify(error).code, code);
        assert_eq!(self.update_state()?, before);
        Ok(())
    }
}

#[test]
fn moved_task_status_history_uses_the_identity_at_each_transition() -> Result<()> {
    let mut p = Project::new()?;
    let destination = p._temp.path().join("new");
    std::fs::create_dir(&destination)?;
    let destination = p
        .ledger
        .register_project(destination.to_str().unwrap(), Some("NEW"))?;
    let task = p.call("task_add", json!({"type":"task","title":"Print"}))?;
    let old = &task["id"];
    p.call(
        "task_update",
        json!({"task":old,"status":"in-progress","reason":"Started"}),
    )?;
    let moved = p.call(
        "task_move",
        json!({"task":old,"root":true,"to_project":destination}),
    )?;
    let new = moved["id"].as_str().unwrap();
    assert_ne!(old, new);
    p.path = destination;
    p.call(
        "task_update",
        json!({"task":new,"status":"blocked","reason":"Waiting"}),
    )?;
    let reason = "x".repeat(crate::ledger::continuations::EXCERPT) + "paused";
    p.call(
        "task_update_bulk",
        json!({"items":[p.item(new)?],"status":"paused","reason":reason}),
    )?;

    let full = p.call("task_history", json!({"task":new}))?;
    let history = |status| p.call("task_history", json!({"task":new,"status":[status]}));
    for (status, owner) in [
        ("in-progress", old),
        ("blocked", &moved["id"]),
        ("paused", &moved["id"]),
    ] {
        let event = full["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["new_status"] == status)
            .unwrap();
        let filtered = history(status)?;
        let row = &filtered["events"][0];
        assert_eq!(&event["task_id"], owner);
        assert_eq!(&row["task_id"], owner);
        let (source_event, transition_time, event_time): (i64,String,String) = p.ledger.read_native(&p.path, |db| {
            Ok(db.query_row(
                "SELECT h.source_event,h.recorded_at,json_extract(e.event,'$.recorded_at')
                 FROM entry_status_history h JOIN work_events e ON e.id=h.source_event WHERE h.id=?",
                [row["id"].as_i64().unwrap()],
                |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))
            )?)
        })?;
        assert_eq!(event["id"], source_event);
        assert_eq!(row["recorded_at"], transition_time);
        assert_eq!(event["recorded_at"], event_time);
        assert_eq!(row["description"], event["description"]);
    }
    let paused = &history("paused")?["events"][0];
    let continuation = &paused["continuations"][0];
    assert_eq!(continuation["field"], "/description");
    let part = p.call(
        "task_read",
        json!({"task":new,"cursor":continuation["cursor"]}),
    )?;
    assert_eq!(part["text"], "paused");
    assert_eq!(
        paused["description"].as_str().unwrap().to_owned() + part["text"].as_str().unwrap(),
        reason
    );
    assert_eq!(part["eof"], true);

    p.ledger.write_native(&p.path, |db| {
        assert_eq!(
            db.execute(
                "UPDATE entry_status_history SET source_event=NULL WHERE new_status='blocked'",
                []
            )?,
            1
        );
        Ok(())
    })?;
    assert_eq!(&history("blocked")?["events"][0]["task_id"], old);
    Ok(())
}

#[test]
fn status_updates_follow_input_order_and_publish_once() -> Result<()> {
    let parent = "PROJECT-T-1";
    let child = "PROJECT-S-2";
    for [first, second] in [[parent, child], [child, parent]] {
        let p = Project::new()?;
        p.call("task_add", json!({"type":"task","title":"Parent"}))?;
        p.call(
            "task_add",
            json!({"type":"sub_task","title":"Child","parent":parent}),
        )?;
        let items = || -> Result<Value> { Ok(json!([p.item(first)?, p.item(second)?])) };
        let blocked = json!({"items":items()?,"status":"blocked","reason":"Awaiting space","request_key":"block"});
        let before = p.position()?;
        let receipt = p.call("task_update_bulk", blocked.clone())?;
        assert_eq!(receipt["updated"], 2);
        assert_eq!(p.position()?, (before.0 + 1, before.1 + 1));
        let revisions = items()?;
        assert!(
            revisions[0]["if_revision"].as_i64().unwrap()
                < revisions[1]["if_revision"].as_i64().unwrap()
        );
        let attention = p.call("project_status", json!({}))?;
        let rows = attention["blocked"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| row["reason"] == "Awaiting space"));
        p.call(
            "task_update_bulk",
            json!({"items":revisions,"status":"blocked","reason":"Repeated"}),
        )?;
        for id in [parent, child] {
            let history = p.call("task_history", json!({"task":id,"status":["blocked"]}))?;
            assert_eq!(history["events"].as_array().unwrap().len(), 1);
            assert_eq!(history["events"][0]["description"], "Awaiting space");
            let events = p.call("task_history", json!({"task":id}))?;
            assert_eq!(events["events"][0]["patch"]["reason"], "Repeated");
        }
        p.call(
            "task_update_bulk",
            json!({"items":items()?,"status":"closed","disposition":"completed"}),
        )?;
        assert_eq!(
            p.call("task_list", json!({"status":"blocked"}))?["items"],
            json!([])
        );
        assert_eq!(p.call("project_status", json!({}))?["blocked"], json!([]));
        p.call(
            "task_update_bulk",
            json!({"items":items()?,"status":"in-progress","reason":"Revisit"}),
        )?;
        let timeline = p.call("timeline", json!({"event":["status"]}))?;
        for row in &timeline["items"].as_array().unwrap()[..2] {
            assert_eq!(row["previous_disposition"], "completed");
        }
        let saved = p.update_state()?;
        assert_eq!(p.call("task_update_bulk", blocked)?, receipt);
        assert_eq!(p.update_state()?, saved);
    }
    Ok(())
}

#[test]
fn status_failures_keep_prior_edits_out_of_history_and_search() -> Result<()> {
    use ErrorCode::{Conflict, InvalidArgument};
    let p = Project::new()?;
    let parent = "PROJECT-T-1";
    let child = "PROJECT-S-2";
    let question = "PROJECT-Q-3";
    p.call("task_add", json!({"type":"task","title":"Parent"}))?;
    p.call(
        "task_add",
        json!({"type":"sub_task","title":"Child","parent":parent,"status":"blocked"}),
    )?;
    p.call(
        "task_add",
        json!({"type":"decision","title":"Ready?","parent":child}),
    )?;
    let close = |first, second| -> Result<Value> {
        Ok(
            json!({"items":[p.item(first)?,p.item(second)?],"status":"closed","disposition":"completed",
            "reason":"Verified","add_tags":["ready"],"assignee":"Pat","request_key":"complete"}),
        )
    };
    p.refused_update(close(parent, question)?, Conflict)?;
    p.refused_update(close(question, parent)?, InvalidArgument)?;
    p.call(
        "task_update_bulk",
        json!({"items":[p.item(child)?],"status":"closed","disposition":"rejected"}),
    )?;
    p.refused_update(close(parent, child)?, Conflict)?;
    p.refused_update(close(child, parent)?, Conflict)?;
    p.call(
        "task_update_bulk",
        json!({"items":[p.item(parent)?,p.item(child)?],"status":"closed"}),
    )?;
    assert_eq!(
        p.call("task_show", json!({"task":child}))?["disposition"],
        "rejected"
    );
    p.call(
        "task_update_bulk",
        json!({"items":[p.item(child)?,p.item(parent)?],"status":"planned"}),
    )?;
    let reopened = p.call("task_show", json!({"task":child}))?;
    assert!(reopened["disposition"].is_null());
    let history = p.call("task_history", json!({"task":child,"status":["planned"]}))?;
    assert_eq!(history["events"][0]["previous_disposition"], "rejected");
    let stale =
        json!({"items":[p.item(parent)?,p.item(child)?],"status":"paused","request_key":"pause"});
    p.call("task_note", json!({"task":child,"text":"Concurrent"}))?;
    p.refused_update(stale, Conflict)?;
    p.call(
        "task_archive",
        json!({"task":parent,"archive_disposition":"cancelled"}),
    )?;
    p.refused_update(
        json!({"items":[p.item(parent)?],"status":"paused"}),
        Conflict,
    )?;
    Ok(())
}

#[test]
fn recursive_delete_previews_archived_branches_and_replays_one_receipt() -> Result<()> {
    let p = Project::new()?;
    let root = "PROJECT-T-1";
    let child = "PROJECT-S-2";
    p.call("task_add", json!({"type":"task","title":"Root"}))?;
    p.call(
        "task_add",
        json!({"type":"sub_task","title":"Child","parent":root}),
    )?;
    p.call(
        "task_add",
        json!({"type":"decision","title":"Ready?","parent":child}),
    )?;
    let file = json!({"task":child,"name":"report","location":"https://example.org/first"});
    let first = p.call("artifact_link", file.clone())?;
    let mut next = file;
    next["if_revision"] = first["revision"].clone();
    next["location"] = "https://example.org/second".into();
    let second = p.call("artifact_link", next)?;
    p.call(
        "artifact_remove",
        json!({"task":child,"name":"report","if_revision":second["revision"]}),
    )?;
    p.call(
        "task_archive",
        json!({"task":root,"archive_disposition":"cancelled"}),
    )?;
    let items = json!([p.item(root)?, p.item(child)?]);
    let before = p.position()?;
    let mut args = json!({"items":items,"dry_run":true,"recursive":true});
    for (field, value) in [
        ("recursive", json!(false)),
        ("items", json!([items[0], items[0]])),
        ("items", json!([items[0],{"task":child,"if_revision":1}])),
        (
            "items",
            json!([items[0],{"task":"PROJECT-T-999","if_revision":1}]),
        ),
        ("snapshot", json!("invalid")),
        ("request_key", json!("invalid")),
    ] {
        let mut bad = args.clone();
        bad[field] = value;
        assert!(p.call("task_delete", bad).is_err(), "{field}");
    }
    let preview = p.call("task_delete", args.clone())?;
    assert!(preview["snapshot"].is_string());
    assert_eq!(
        preview,
        json!({"project":p.path,"tasks":3,"artifacts":1,"versions":2,
        "dry_run":true,"cleanup_pending":false,"snapshot":preview["snapshot"]})
    );
    assert_eq!(p.position()?, before);
    assert_eq!(p.item(child)?, items[1]);
    args["dry_run"] = false.into();
    args["snapshot"] = preview["snapshot"].clone();
    args["request_key"] = "delete-branch".into();
    let receipt = p.call("task_delete", args.clone())?;
    assert_eq!(
        receipt,
        json!({"project":p.path,"tasks":3,"artifacts":1,"versions":2,
        "dry_run":false,"cleanup_pending":false})
    );
    assert_eq!(p.position()?, (before.0 + 1, before.1 + 1));
    for id in [root, child, "PROJECT-Q-3"] {
        assert!(p.item(id).is_err());
    }
    let replacement = p.call("task_add", json!({"type":"task","title":"Replacement"}))?;
    assert_eq!(replacement["id"], "PROJECT-T-4");
    let after = p.position()?;
    assert_eq!(p.call("task_delete", args.clone())?, receipt);
    args["items"] = json!([p.item("PROJECT-T-4")?]);
    assert!(p.call("task_delete", args).is_err());
    assert_eq!(p.position()?, after);
    p.item("PROJECT-T-4")?;
    Ok(())
}

#[test]
fn preview_binds_selection_recursion_generation_and_history() -> Result<()> {
    let p = Project::new()?;
    for title in ["One", "Two"] {
        p.call("task_add", json!({"type":"task","title":title}))?;
    }
    let preview = json!({"items":[p.item("PROJECT-T-1")?],"dry_run":true});
    let first = p.call("task_delete", preview.clone())?;
    let apply =
        json!({"items":preview["items"],"snapshot":first["snapshot"],"request_key":"approve"});
    let before = p.position()?;
    for (key, value) in [
        ("items", json!([p.item("PROJECT-T-2")?])),
        ("recursive", json!(true)),
    ] {
        let mut changed = apply.clone();
        changed[key] = value;
        assert!(
            p.call("task_delete", changed)
                .unwrap_err()
                .to_string()
                .contains("snapshot")
        );
    }
    p.ledger.stage_native(&p.path, |db| {
        db.execute(
            "UPDATE search_commits SET stamp=randomblob(16) WHERE generation=?",
            [before.0],
        )?;
        Ok(())
    })?;
    assert!(
        p.call("task_delete", apply.clone())
            .unwrap_err()
            .to_string()
            .contains("snapshot")
    );
    assert_eq!(p.position()?, before);
    let mut retry = apply;
    retry["snapshot"] = p.call("task_delete", preview)?["snapshot"].clone();
    p.call(
        "task_note",
        json!({"task":"PROJECT-T-2","text":"Unrelated change"}),
    )?;
    assert!(
        p.call("task_delete", retry)
            .unwrap_err()
            .to_string()
            .contains("snapshot")
    );
    assert_eq!(p.position()?, (before.0 + 1, before.1));
    p.item("PROJECT-T-1")?;
    Ok(())
}

#[test]
fn task_delete_protects_crossing_links_and_inbound_findings() -> Result<()> {
    let p = Project::new()?;
    let source = "PROJECT-T-1";
    let target = "PROJECT-T-2";
    let finding = "PROJECT-D-3";
    for title in ["One", "Two"] {
        p.call("task_add", json!({"type":"task","title":title}))?;
    }
    p.call(
        "task_add",
        json!({"type":"defect","title":"Finding","affected":target}),
    )?;
    p.call(
        "task_link",
        json!({"task":source,"relation":"block","targets":[target]}),
    )?;
    let before = p.position()?;
    let pair = json!([p.item(source)?, p.item(target)?]);
    for dry_run in [true, false] {
        for items in [json!([pair[0]]), json!([pair[1]]), pair.clone()] {
            assert!(
                p.call("task_delete", json!({"items":items,"dry_run":dry_run}))
                    .is_err()
            );
        }
    }
    assert_eq!(p.position()?, before);
    p.call("task_delete", json!({"items":[p.item(finding)?]}))?;
    assert_eq!(p.call("task_delete", json!({"items":pair}))?["tasks"], 2);
    Ok(())
}

#[test]
fn delete_requires_closed_flows_and_preserves_spent_rounds() -> Result<()> {
    let p = Project::new()?;
    let root = "PROJECT-T-1";
    let child = "PROJECT-S-2";
    p.call("task_add", json!({"type":"task","title":"Root"}))?;
    p.call(
        "task_add",
        json!({"type":"sub_task","title":"Child","parent":root}),
    )?;
    p.call("flow_budget_adopt", json!({"task":root,"used":0,"cap":2}))?;
    p.call("flow_start", json!({"task":child}))?;
    p.call(
        "flow_pass_reserve",
        json!({"task":child,"key":"review","assignment":"Check"}),
    )?;
    let delete = || p.call("task_delete", json!({"items":[p.item(child)?]}));
    assert!(
        delete()
            .unwrap_err()
            .to_string()
            .contains("unfinished pass")
    );
    p.call(
        "flow_pass_finish",
        json!({"task":child,"key":"review","outcome":"Done"}),
    )?;
    assert!(
        delete()
            .unwrap_err()
            .to_string()
            .contains("nonterminal flow")
    );
    p.call("flow_close", json!({"task":child,"outcome":"Complete"}))?;
    delete()?;
    p.call("flow_start", json!({"task":root}))?;
    let reserve = |key| {
        p.call(
            "flow_pass_reserve",
            json!({"task":root,"key":key,"assignment":"Next"}),
        )
    };
    assert!(
        reserve("review")
            .unwrap_err()
            .to_string()
            .contains("already used")
    );
    assert_eq!(reserve("other")?["used"], 2);
    Ok(())
}

#[test]
fn task_update_bulk_is_atomic_and_replays_after_further_changes() -> Result<()> {
    let p = Project::new()?;
    let first = "PROJECT-T-1";
    let second = "PROJECT-Q-2";
    p.call(
        "task_add",
        json!({"type":"task","title":"One","tags":["old","keep"]}),
    )?;
    p.call("task_add", json!({"type":"decision","title":"Two?"}))?;
    let items = json!([p.item(first)?, p.item(second)?]);
    let before = p.position()?;
    let args = json!({"items":items,"add_tags":[" NEW ","new"],"remove_tags":["Old"],"assignee":"Pat","request_key":"edit"});
    for invalid in [
        json!({"items":items}),
        json!({"items":items,"add_tags":["x"],"remove_tags":["X"]}),
        json!({"items":[items[0],items[0]],"assignee":"Pat"}),
        json!({"items":[items[0],{"task":second,"if_revision":1}],"assignee":"Pat","request_key":"edit"}),
    ] {
        assert!(p.call("task_update_bulk", invalid).is_err());
    }
    assert_eq!(p.position()?, before);
    assert_eq!(p.item(first)?, items[0]);
    let receipt = p.call("task_update_bulk", args.clone())?;
    assert_eq!(receipt, json!({"project":p.path,"updated":2}));
    assert_eq!(p.position()?, (before.0 + 1, before.1 + 1));
    for (id, tags) in [(first, json!(["keep", "new"])), (second, json!(["new"]))] {
        let shown = p.call("task_show", json!({"task":id}))?;
        assert_eq!(shown["assignee"], "Pat");
        assert_eq!(shown["tags"], tags);
        let update = p.call(
            "task_update_bulk",
            json!({"items":[p.item(id)?],"add_tags":["new"]}),
        )?;
        assert_eq!(update["updated"], 1);
        assert_eq!(p.call("task_show", json!({"task":id}))?["assignee"], "Pat");
    }
    p.call(
        "task_update_bulk",
        json!({"items":[p.item(first)?],"assignee":null}),
    )?;
    p.call("task_answer", json!({"task":second,"answer":"Yes"}))?;
    let closed = json!({"items":[p.item(first)?,p.item(second)?],"assignee":"New"});
    let after = p.position()?;
    assert!(p.call("task_update_bulk", closed).is_err());
    assert_eq!(p.call("task_update_bulk", args)?, receipt);
    assert_eq!(p.position()?, after);
    assert!(p.call("task_show", json!({"task":first}))?["assignee"].is_null());
    Ok(())
}

#[test]
fn old_log_receipt_does_not_alias_a_new_task_after_deletion() -> Result<()> {
    let p = Project::new()?;
    let task = json!({"type":"task","title":"Root"});
    p.call("task_add", task.clone())?;
    let log = json!({"task":"PROJECT-T-1","text":"Old","request_key":"old-log"});
    p.call("task_log", log.clone())?;
    p.call("task_delete", json!({"items":[p.item("PROJECT-T-1")?]}))?;
    p.call("task_add", task)?;
    p.call("task_log", json!({"task":"PROJECT-T-2","text":"New"}))?;
    let error = p.call("task_log", log).unwrap_err();
    assert!(error.to_string().contains("no longer available"));
    Ok(())
}

#[test]
fn file_preview_cannot_switch_cleanup_mode_and_replay_preserves_reused_name() -> Result<()> {
    let p = Project::new()?;
    let file = json!({"name":"report","location":"https://example.org/file"});
    let original = p.call("artifact_link", file.clone())?;
    let mut next = file.clone();
    next["if_revision"] = original["revision"].clone();
    let latest = p.call("artifact_link", next)?;
    let mut args = json!({"items":[{"name":"report","if_revision":latest["revision"]}],"dry_run":true,"keep_current":true});
    let preview = p.call("artifact_delete", args.clone())?;
    assert_eq!(preview["versions"], 1);
    args["dry_run"] = false.into();
    args["snapshot"] = preview["snapshot"].clone();
    args["keep_current"] = false.into();
    args["request_key"] = "files".into();
    assert!(
        p.call("artifact_delete", args.clone())
            .unwrap_err()
            .to_string()
            .contains("snapshot")
    );
    args.as_object_mut().unwrap().remove("snapshot");
    let receipt = p.call("artifact_delete", args.clone())?;
    assert_eq!(receipt["versions"], 2);
    let replacement = p.call("artifact_link", file)?;
    let before = p.position()?;
    assert_eq!(p.call("artifact_delete", args)?, receipt);
    assert_eq!(p.position()?, before);
    assert_eq!(
        p.call("artifact_show", json!({"name":"report"}))?["revision"],
        replacement["revision"]
    );
    Ok(())
}
