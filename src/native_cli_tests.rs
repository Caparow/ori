use super::*;

fn command(args: &[&str]) -> Result<Native> {
    let values = std::iter::once("ori")
        .chain(args.iter().copied())
        .map(OsString::from)
        .collect::<Vec<_>>();
    Native::parse(&values)?.context("expected ledger command")
}

#[test]
fn repeated_items_preserve_revisions_and_owner_scope() -> Result<()> {
    let task = r#"{"task":"A","if_revision":9007199254740993}"#;
    let edit = command(&[
        "task",
        "update-bulk",
        "--item",
        task,
        "--item",
        r#"{"task":"B","if_revision":2}"#,
        "--assignee=",
        "--add-tag",
        "red",
    ])?;
    assert_eq!(
        edit.args["items"],
        json!([
            {"task":"A","if_revision":9007199254740993_i64}, {"task":"B","if_revision":2}
        ])
    );
    assert_eq!(edit.args.get("assignee"), Some(&Value::Null));
    assert_eq!(edit.args["add_tags"], json!(["red"]));
    let delete = command(&[
        "artifact",
        "delete",
        "--item",
        r#"{"name":"file","if_revision":1}"#,
        "--keep-current",
        "--dry-run",
    ])?;
    assert_eq!(
        delete.args["items"],
        json!([{"name":"file","if_revision":1}])
    );
    assert_eq!(delete.args["keep_current"], true);
    assert_eq!(delete.args["dry_run"], true);
    for item in [
        "{",
        "[]",
        "null",
        r#"{"task":"A"}"#,
        r#"{"task":"A","if_revision":"1"}"#,
        r#"{"task":"A","if_revision":1,"name":"x"}"#,
    ] {
        assert!(
            command(&["task", "delete", "--item", item]).is_err(),
            "{item}"
        );
    }
    Ok(())
}

#[test]
fn save_uses_download_options() -> Result<()> {
    for field in ["--versions", "--limit=1", "--cursor=x"] {
        let Err(error) = command(&["artifact", "save", "plan", field]) else {
            panic!("{field}")
        };
        assert!(error.to_string().contains("unknown option"), "{error}");
    }
    for flag in ["-o", "--output"] {
        let save = command(&[
            "artifact",
            "save",
            "--name",
            "plan",
            "--task",
            "A",
            "--revision",
            "2",
            flag,
            "path",
        ])?;
        assert!(matches!(save.action, Action::Save(p) if p == std::path::Path::new("path")));
    }
    Ok(())
}

#[test]
fn help_after_options_respects_literal_operands() -> Result<()> {
    for (args, terms) in [
        (
            &["artifact", "save", "plan", "--help"][..],
            &["--task", "--revision", "-o FILE", "--output", "--name"][..],
        ),
        (
            &["artifact", "add", "file", "-h"],
            &["--file", "--bytes-base64", "stdin"],
        ),
        (
            &["artifact", "upload", "chunk", "u", "-h"],
            &["FILE", "--bytes-base64", "stdin"],
        ),
        (
            &["task", "add", "--title", "T", "--help"],
            &["Repeatable.", "backlog_item"],
        ),
        (
            &["task", "list", "--tag", "tag", "--help"],
            &["top level", "parent", "assignee", "--project-order="],
        ),
        (&["project", "import", "snapshot", "-h"], &["SNAPSHOT"]),
    ] {
        let Action::Help(text) = command(args)?.action else {
            panic!("{args:?}")
        };
        for term in terms {
            assert!(text.contains(term), "{term}: {text}");
        }
    }
    assert_eq!(
        command(&["task", "note", "A", "--", "--help"])?.args["text"],
        "--help"
    );
    Ok(())
}

#[test]
fn invalid_filters_fail_before_connecting() -> Result<()> {
    for args in [
        &["task", "list", "--attention", "in_progress_roots"][..],
        &["task", "list", "--all", "--tree-context"],
        &["task", "list", "--tree-context", "--type", "task", "--root"],
        &["timeline", "--all", "--task", "A"],
        &["timeline", "--descendants"],
        &["recap", "--descendants"],
        &[
            "timeline",
            "--since",
            "2026-01-01T01:00:00+01:00",
            "--until",
            "2026-01-01T00:00:00Z",
        ],
        &["task", "list", "--tag", "bad!"],
        &["search", "query", "x", "--tag", "bad!"],
        &["search", "query", "x", "--since", "not-a-date"],
        &[
            "search",
            "query",
            "x",
            "--since",
            "2026-01-01T01:00:00+01:00",
            "--until",
            "2026-01-01T00:00:00Z",
        ],
        &[
            "task",
            "add",
            "--type",
            "task",
            "--title",
            "T",
            "--severity",
            "high",
        ],
        &[
            "task", "add", "--type", "decision", "--title", "Q", "--status", "closed",
        ],
    ] {
        assert!(command(args).is_err(), "{args:?}");
    }
    command(&["timeline", "--groups="])?;
    command(&["task", "list", "--tree-context", "--tag", "ok"])?;
    Ok(())
}

#[test]
fn generated_commands_preserve_literal_values_and_repeatable_flags() -> Result<()> {
    let value = command(&["task", "note", "A", "--", "--port"])?;
    assert_eq!(value.args["text"], "--port");
    assert_eq!(value.args["author"], json!({"kind":"owner"}));
    let choice = command(&["task", "answer", "A", "--answer", "2"])?;
    let index = command(&["task", "answer", "A", "2"])?;
    assert_eq!(choice.args["answer"], "2");
    assert_eq!(index.args["answer"], 2);
    let history = command(&[
        "task", "history", "A", "--status", "planned", "--status", "closed",
    ])?;
    assert_eq!(history.args["status"], json!(["planned", "closed"]));
    let list = command(&["task", "list", "--blocking", "false", "--project=."])?;
    assert_eq!(list.args["blocking"], false);
    assert_eq!(list.project, Some(PathBuf::from(".")));
    Ok(())
}

#[test]
fn empty_list_flags_exclude_values_in_both_orders() {
    let mut accepted = Vec::new();
    for (prefix, flag, value, field) in [
        (&["timeline"][..], "--groups", "logs", "groups"),
        (
            &["task", "list", "--all"][..],
            "--project-order",
            "/a",
            "project_order",
        ),
    ] {
        let empty = format!("{flag}=");
        for flags in [[flag, value, &empty], [&empty, flag, value]] {
            let args = [prefix, &flags].concat();
            match command(&args) {
                Ok(_) => accepted.push(args.join(" ")),
                Err(error) => assert_eq!(error.to_string(), format!("specify {field} once")),
            }
        }
    }
    assert!(accepted.is_empty(), "accepted {accepted:?}");
}

#[test]
fn ordered_pages_and_timeline_filters() -> Result<()> {
    assert_eq!(
        command(&["project", "resolve", "/work"])?.args["directory"],
        "/work"
    );
    assert_eq!(
        command(&["task", "projects", "T-1", "--all"])?.args["task"],
        "T-1"
    );
    assert_eq!(
        command(&["task", "list", "--all", "--project-order="])?.args["project_order"],
        json!([])
    );
    assert_eq!(
        command(&[
            "task",
            "decisions",
            "--all",
            "--project-order",
            "/b",
            "--project-order",
            "/a"
        ])?
        .args["project_order"],
        json!(["/b", "/a"])
    );
    assert!(command(&["task", "list", "--project-order", "/b"]).is_err());
    assert!(
        command(&[
            "task",
            "decisions",
            "--all",
            "--open",
            "--interleave",
            "--project-order",
            "/b"
        ])
        .is_err()
    );
    assert_eq!(
        command(&["timeline", "--groups="])?.args["groups"],
        json!([])
    );
    assert_eq!(
        command(&["timeline", "--groups", "logs", "--groups", "notes"])?.args["groups"],
        json!(["logs", "notes"])
    );
    assert!(command(&["timeline", "--event", "created", "--groups", "notes"]).is_err());
    assert!(command(&["recap", "--groups", "notes"]).is_err());
    Ok(())
}

#[test]
fn generated_commands_validate_scope_authorship_and_files() -> Result<()> {
    let store = command(&["artifact", "add", "--name", "proof", "-"])?;
    assert!(matches!(store.action,Action::Store(path) if path==Path::new("-")));
    let save = command(&[
        "artifact",
        "save",
        "proof",
        "--revision",
        "12",
        "-o",
        "file",
    ])?;
    assert_eq!(save.args["revision"], 12);
    assert!(matches!(save.action,Action::Save(path) if path==Path::new("file")));
    assert!(command(&["task", "list", "--all", "--project", "."]).is_err());
    assert!(command(&["task", "note", "A", "message", "--author", "agent"]).is_err());
    assert!(command(&["project", "list", "--project", "."]).is_err());
    Ok(())
}

use std::path::Path;

#[test]
fn task_tags_flags_clear_conflicts_and_search() -> Result<()> {
    let add = command(&[
        "task", "add", "--type", "task", "--title", "T", "--tag", "blue", "--tag", "red",
    ])?;
    assert_eq!(add.args["tags"], json!(["blue", "red"]));
    let update = command(&[
        "task",
        "update",
        "A",
        "--add-tag",
        "green",
        "--remove-tag",
        "red",
    ])?;
    assert_eq!(update.args["add_tags"], json!(["green"]));
    assert_eq!(update.args["remove_tags"], json!(["red"]));
    assert_eq!(
        command(&["task", "update", "A", "--tag", "orange"])?.args["tags"],
        json!(["orange"])
    );
    assert_eq!(
        command(&["task", "update", "A", "--clear-tags"])?.args["tags"],
        json!([])
    );
    for option in ["--tag", "--add-tag", "--remove-tag"] {
        assert!(command(&["task", "update", "A", "--clear-tags", option, "red"]).is_err());
    }
    assert!(command(&["task", "update", "A", "--tag", "blue", "--add-tag", "red"]).is_err());
    assert!(
        command(&[
            "task",
            "update",
            "A",
            "--add-tag",
            "BLUE",
            "--remove-tag",
            "blue"
        ])
        .is_err()
    );
    let list = command(&[
        "task",
        "list",
        "--tag",
        "blue",
        "--tag",
        "red",
        "--tree-context",
    ])?;
    assert_eq!(list.args["tag"], json!(["blue", "red"]));
    let history = command(&["task", "list", "--include-status-history"])?;
    assert_eq!(history.args["include_status_history"], true);
    let tags = command(&[
        "task",
        "tags",
        "--all",
        "--view",
        "archived",
        "--exclude-decisions",
    ])?;
    assert!(matches!(tags.action, Action::Call("task_tags")));
    assert_eq!(
        tags.args,
        json!({"all":true,"view":"archived","exclude_decisions":true})
            .as_object()
            .unwrap()
            .clone()
    );
    assert!(command(&["task", "tags", "--view", "current", "--active-only"]).is_err());
    assert!(command(&["task", "tags", "--view", "all", "--archived", "false"]).is_err());
    let search = command(&["search", "query", "blue", "--tag", "red", "--field", "tag"])?;
    assert_eq!(search.args["tag"], json!(["red"]));
    assert_eq!(search.args["field"], json!(["tag"]));
    Ok(())
}

#[test]
fn task_text_and_snapshot_help_describe_tags() -> Result<()> {
    let Action::Help(list) = command(&["task", "list", "--help"])?.action else {
        unreachable!()
    };
    assert!(
        list.lines()
            .find(|line| line.contains("--text"))
            .unwrap()
            .contains("tags")
    );
    let Action::Help(import) = command(&["project", "import", "--help"])?.action else {
        unreachable!()
    };
    assert!(import.contains("tags") && import.contains("array"));
    Ok(())
}

#[test]
fn artifact_file_input_is_exclusive() -> Result<()> {
    let add = command(&["artifact", "add", "--file", "proof"])?;
    assert!(matches!(add.action,Action::Store(path) if path==Path::new("proof")));
    assert!(!add.args.contains_key("file"));
    for extra in ["other", "--bytes-base64=YQ==", "--file=other"] {
        assert!(command(&["artifact", "add", "--file", "proof", extra]).is_err());
    }
    assert!(command(&["artifact", "add"]).is_err());
    Ok(())
}

#[test]
fn finish_handoff_flags() -> Result<()> {
    let op = command(&[
        "flow",
        "pass",
        "finish",
        "A",
        "--key",
        "k",
        "--outcome",
        "done",
        "--note",
        "proof",
        "--next",
        "ship",
        "--if-task-revision",
        "2",
    ])?;
    assert_eq!(op.args["if_task_revision"], 2);
    assert_eq!(op.args["note"], "proof");
    assert_eq!(op.args["next"], "ship");
    Ok(())
}

#[test]
fn compound_pass_guards_and_handoff() -> Result<()> {
    let start = command(&[
        "flow",
        "start-pass",
        "A",
        "--used",
        "0",
        "--key",
        "one",
        "--assignment",
        "Draft",
        "--if-budget-revision=0",
        "--if-flow-revision=17",
        "--if-task-revision=19",
        "--deadline=",
        "--author",
        "reviewer",
        "--session",
        "s",
    ])?;
    assert!(matches!(start.action, Action::Call("flow_start_pass")));
    assert_eq!(start.args["if_budget_revision"], 0);
    assert_eq!(start.args["if_flow_revision"], 17);
    assert_eq!(start.args["if_task_revision"], 19);
    assert_eq!(start.args.get("deadline"), Some(&Value::Null));
    assert_eq!(start.args["author"]["session"], "s");
    let mut args = vec![
        "flow",
        "pass",
        "advance",
        "A",
        "--key",
        "one",
        "--outcome",
        "Drafted",
        "--next-key",
        "two",
        "--assignment",
        "Review",
    ];
    let advance = command(&args)?;
    assert!(matches!(advance.action, Action::Call("flow_pass_advance")));
    assert_eq!(advance.args["key"], "one");
    assert_eq!(advance.args["next_key"], "two");
    assert!(!advance.args.contains_key("next"));
    args.push("--next=");
    assert_eq!(command(&args)?.args.get("next"), Some(&Value::Null));
    args.push("--if-revision=2");
    assert!(command(&args).is_err());
    Ok(())
}

#[test]
fn review_metadata_flags() -> Result<()> {
    let add = command(&[
        "task",
        "add",
        "--type",
        "task",
        "--title",
        "Review",
        "--lens",
        "tests",
        "--verdict",
        "pass",
        "--revision-reviewed",
        "rev",
    ])?;
    assert_eq!(add.args["revision_reviewed"], "rev");
    let edit = command(&["task", "update", "A", "--verdict="])?;
    assert_eq!(edit.args.get("verdict"), Some(&Value::Null));
    let error = command(&["task", "update", "A", "--verdict", "bogus"])
        .err()
        .unwrap();
    assert_eq!(
        error.to_string(),
        "invalid verdict: expected pass, fail, changes_requested, blocked"
    );
    Ok(())
}

#[test]
fn project_remove_requires_explicit_root() -> Result<()> {
    for args in [
        &["project", "remove"][..],
        &["project", "remove", "--project="],
        &["project", "remove", "p", "--project", "p"],
    ] {
        assert!(command(args).is_err());
    }
    for args in [
        &["project", "remove", "p"][..],
        &["project", "remove", "--project", "p"],
    ] {
        let parsed = command(args)?;
        assert_eq!(parsed.project, Some(PathBuf::from("p")));
        assert!(matches!(parsed.action, Action::Call("project_remove")));
    }
    Ok(())
}

#[test]
fn task_tags_help_describes_counts() -> Result<()> {
    let op = operations::lookup("task_tags")?;
    let usage = help(op);
    let schema = op.input_schema();
    for (name, other) in [
        ("active_only", "search_query"),
        ("exclude_decisions", "task_list"),
    ] {
        let description = schema["properties"][name]["description"]
            .as_str()
            .context("missing description")?;
        let listed = operations::lookup(other)?.input_schema();
        assert_ne!(listed["properties"][name]["description"], description);
        assert!(description.contains("count"), "{description}");
        assert!(usage.contains(description));
    }
    Ok(())
}
