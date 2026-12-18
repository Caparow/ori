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
