use super::*;

fn command(args: &[&str]) -> Result<Native> {
    let values = std::iter::once("ori")
        .chain(args.iter().copied())
        .map(OsString::from)
        .collect::<Vec<_>>();
    Native::parse(&values)?.context("expected ledger command")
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
