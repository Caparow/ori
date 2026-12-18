use super::*;

#[test]
fn question_answers_close_the_task_and_reopen_keeps_history() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("project");
    std::fs::create_dir(&root)?;
    let ledger = Ledger::open(temp.path().join("home"))?;
    let project = ledger.register(root.canonicalize()?.to_str().unwrap())?;
    let call = |tool, args: Value| ledger.native_call(&project, tool, &args);
    let task = call(
        "task_add",
        json!({"type":"decision","title":"Where?","options":["disk","RAM"],"author":{"kind":"agent","agent":"a","session":"s"}}),
    )?;
    let id = &task["id"];
    let decision = call("task_show", json!({"task":id}))?;
    assert_eq!(decision["resolution"], "open");
    assert_eq!(decision["needs_input"], false);
    let args = json!({"task":id,"answer":"disk","author":{"kind":"owner"},"reason":"Durable","request_key":"answer","if_revision":task["revision"]});
    let answer = call("task_answer", args.clone())?;
    assert_eq!(answer["status"], "closed");
    assert_eq!(call("task_answer", args)?, answer);
    assert_eq!(
        call("task_decisions", json!({"state":"answered"}))?["items"][0]["id"],
        *id
    );
    let reopened = call(
        "task_reopen",
        json!({"task":id,"reason":"New constraints","author":{"kind":"owner"}}),
    )?;
    assert_eq!(reopened["resolution"], "open");
    assert_eq!(reopened["answer"], Value::Null);
    call(
        "task_update",
        json!({"author":{"kind":"owner"},"task":id,"desc":"Earlier context"}),
    )?;
    call(
        "task_update",
        json!({"author":{"kind":"owner"},"task":id,"desc":""}),
    )?;
    assert_eq!(call("task_show", json!({"task":id}))?["desc"], "");
    let history = call("task_history", json!({"task":id}))?;
    assert!(
        history["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["type"] == "task_answer" && e["answer"] == "disk")
    );
    assert!(
        history["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["type"] == "task_reopen" && e["reason"] == "New constraints")
    );
    Ok(())
}

#[test]
fn keyed_update_replays_while_the_former_ledger_path_is_obstructed() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path().join("project");
    std::fs::create_dir(&dir)?;
    let ledger = Ledger::open(temp.path().join("home"))?;
    let project = ledger.register(dir.canonicalize()?.to_str().unwrap())?;
    let project = project.trim();
    let task = ledger.native_call(project,"task_add",&json!({"type":"task","title":"Receipt","desc":"Check receipt","author":{"kind":"agent","agent":"review","session":"fixture"}}))?;
    let id = &task["id"];
    let resume = dir.join(".ori/tasks/PUBLISH-01/tasks.md");
    std::fs::create_dir_all(&resume)?;
    let request = json!({"author":{"kind":"owner"},"task":id,"position":"Committed","request_key":"durable-receipt"});
    let first = ledger.native_call(project, "task_update", &request)?;
    assert_eq!(first, ledger.native_call(project, "task_update", &request)?);
    assert_eq!(
        ledger.native_call(project, "task_show", &json!({"task":id}))?["position"],
        "Committed"
    );
    assert!(resume.is_dir());
    Ok(())
}
