use crate::operations::{self, Field, Form, Kind, OPERATIONS, Operation};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use std::{ffi::OsString, path::PathBuf};

pub enum Action {
    Status,
    Import(PathBuf),
    Call(&'static str),
    Store(PathBuf),
    Chunk(PathBuf),
    Save(PathBuf),
    Help(String),
}
pub struct Native {
    pub port: u16,
    pub project: Option<PathBuf>,
    pub json: bool,
    pub args: Map<String, Value>,
    pub action: Action,
}

pub(crate) fn group_help(prefix: &[&str]) -> String {
    let name = prefix.join(" ");
    let mut help = format!("Usage: ori {name} COMMAND [OPTIONS]\n\n");
    for op in OPERATIONS.iter().filter(|op| op.path.starts_with(prefix)) {
        help.push_str(&format!("  {:26} {}\n", op.cli(), op.description));
    }
    if prefix == ["artifact"] {
        help.push_str("  artifact save NAME [-o FILE]   Save and verify a selected revision.\n");
    }
    if prefix == ["project"] {
        help.push_str(
            "  project import SNAPSHOT      Import a static project snapshot (CLI only).\n",
        );
    }
    help
}
fn help(op: &Operation) -> String {
    let mut text = format!("Usage: ori {} [OPTIONS]\n{}\n\n", op.cli(), op.description);
    for f in op.fields {
        let form = match f.cli {
            Form::AuthorFlags => "--owner | --author AGENT --session SESSION".into(),
            Form::Positional => format!("{} or {}", f.name.to_uppercase(), f.flag()),
            Form::EnumFlags => std::iter::once(f.flag())
                .chain(f.enum_flags().map(|(_, flag)| flag))
                .collect::<Vec<_>>()
                .join(" | "),
            Form::File => format!("FILE or {}", f.flag()),
            Form::Rest => format!("TARGET... or {}", f.flag()),
            Form::Repeat if matches!(f.kind, Kind::Records(_)) => format!("{} JSON", f.flag()),
            _ => f.flag(),
        };
        let description = match f.name {
            "project"
                if matches!(
                    op.handler,
                    operations::Handler::Register | operations::Handler::Unregister
                ) =>
            {
                "Exact project root, relative or absolute."
            }
            "project" => "Project directory or a subdirectory, relative or absolute.",
            "file" => "Local file to upload (or - for stdin).",
            "assignee" if op.name == "task_update_bulk" => {
                "Set the assignee or use --assignee= to clear it."
            }
            "bytes_base64" if f.cli == Form::File => {
                "FILE reads raw bytes from a local file or - for stdin. --bytes-base64 accepts encoded bytes."
            }
            _ => f.description,
        };
        text.push_str(&format!("  {form:36} {description}"));
        match f.kind {
            Kind::Enum(values) | Kind::EnumList(values) | Kind::NullableEnum(values) => {
                text.push_str(&format!(" [{}]", values.join(", ")));
            }
            Kind::Range(min, max) => text.push_str(&format!(" [{min}–{max}]")),
            _ => {}
        }
        if matches!(f.cli, Form::Repeat | Form::Rest) {
            text.push_str(" Repeatable.");
        }
        if matches!(f.name, "groups" | "project_order") {
            text.push_str(&format!(" Use {}= for an empty list.", f.flag()));
        }
        text.push('\n');
    }
    if op.name == "task_update" {
        text.push_str("  --clear-tags                         Remove all tags.\n");
        text.push_str(
            "  --clear-options                      Switch a decision to written answers.\n",
        );
    }
    if op.name == "task_answer" {
        text.push_str("  --answer TEXT sets literal text, including digits. --answer-index N selects an option.\n");
    }
    text
}
fn wants_help(args: &[&str]) -> bool {
    args.iter()
        .take_while(|&&arg| arg != "--")
        .any(|&arg| matches!(arg, "-h" | "--help"))
}
fn insert(args: &mut Map<String, Value>, name: &str, value: Value) -> Result<()> {
    ensure!(
        args.insert(name.into(), value).is_none(),
        "specify {name} once"
    );
    Ok(())
}
fn input(f: &Field, raw: &str, positional: bool) -> Result<Value> {
    if raw == "-" && matches!(f.kind, Kind::Text) {
        let mut value = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut value)?;
        return Ok(json!(value));
    }
    Ok(match f.kind {
        Kind::Bool => json!(
            raw.parse::<bool>()
                .with_context(|| format!("{} expects true or false", f.flag()))?
        ),
        Kind::Range(..) => json!(
            raw.parse::<u64>()
                .with_context(|| format!("{} expects a nonnegative integer", f.flag()))?
        ),
        Kind::Records(_) => serde_json::from_str(raw)
            .with_context(|| format!("{} expects a JSON object. {}", f.flag(), f.description))?,
        Kind::Answer
            if positional && !raw.is_empty() && raw.bytes().all(|c| c.is_ascii_digit()) =>
        {
            json!(raw.parse::<u64>()?)
        }
        Kind::Nullable | Kind::NullableEnum(_) if raw.is_empty() => Value::Null,
        _ => json!(raw),
    })
}
fn take<'a>(
    inline: Option<&'a str>,
    tail: &'a [&'a str],
    i: &mut usize,
    flag: &str,
) -> Result<&'a str> {
    if let Some(value) = inline {
        return Ok(value);
    }
    let value = *tail
        .get(*i)
        .with_context(|| format!("{flag} requires a value"))?;
    ensure!(
        value == "-" || !value.starts_with('-'),
        "{flag} requires a value; use {flag}=VALUE for a leading hyphen"
    );
    *i += 1;
    Ok(value)
}
impl Native {
    pub fn parse(argv: &[OsString]) -> Result<Option<Self>> {
        let mut port = None;
        let mut project = None;
        let mut json = false;
        let mut tokens = Vec::new();
        let mut literal = false;
        let words = argv
            .iter()
            .skip(1)
            .map(|a| a.to_str().context("argument must be UTF-8"))
            .collect::<Result<Vec<_>>>()?;
        let mut i = 0;
        while i < words.len() {
            let raw = words[i];
            i += 1;
            let (flag, inline) = raw
                .split_once('=')
                .map_or((raw, None), |(k, v)| (k, Some(v)));
            if !literal && flag == "--port" {
                ensure!(
                    port.replace(take(inline, &words, &mut i, flag)?.parse()?)
                        .is_none(),
                    "specify --port once"
                );
            } else if !literal && flag == "--project" {
                ensure!(
                    project
                        .replace(PathBuf::from(take(inline, &words, &mut i, flag)?))
                        .is_none(),
                    "specify --project once"
                );
            } else if !literal && raw == "--json" {
                json = true;
            } else {
                literal |= raw == "--";
                tokens.push(raw);
            }
        }
        if tokens.is_empty() {
            tokens = vec!["project", "status"];
            if project.is_none() {
                tokens.push("--all");
            }
        }
        let init = tokens[0] == "init";
        if init {
            tokens.splice(..1, ["project", "add"]);
        }
        let group = tokens[0];
        if group != "status" && !OPERATIONS.iter().any(|op| op.path[0] == group) {
            return Ok(None);
        }
        let mut native = Self {
            port: port.unwrap_or(crate::daemon::DEFAULT_PORT),
            project,
            json,
            args: Map::new(),
            action: Action::Help(String::new()),
        };
        if group == "status" {
            ensure!(native.project.is_none(), "status takes no project");
            native.action = match &tokens[1..] {
                [] => Action::Status,
                args if wants_help(args) => Action::Help(
                    "Usage: ori status [--port PORT] [--json]\nShow daemon status, links and workspace counts.\n".into(),
                ),
                _ => bail!("usage: ori status [--port PORT] [--json]"),
            };
            return Ok(Some(native));
        }
        if let Some(rest) = tokens.strip_prefix(&["project", "import"]) {
            native.action = match rest {
                args if wants_help(args) => Action::Help(include_str!("project-import.md").into()),
                ["--", path] => Action::Import(PathBuf::from(path)),
                [path] if !path.starts_with('-') && !path.is_empty() => {
                    Action::Import(PathBuf::from(path))
                }
                _ => bail!("usage: ori project import SNAPSHOT"),
            };
            return Ok(Some(native));
        }
        let save = tokens.starts_with(&["artifact", "save"]);
        let Some(op) = (if save {
            Some(operations::lookup("artifact_show")?)
        } else {
            OPERATIONS.iter().find(|op| {
                op.path.len() <= tokens.len()
                    && op
                        .path
                        .iter()
                        .zip(&tokens)
                        .all(|(p, t)| p.replace('_', "-") == *t)
            })
        }) else {
            let prefix = tokens
                .iter()
                .take_while(|s| !matches!(**s, "-h" | "--help"))
                .copied()
                .collect::<Vec<_>>();
            ensure!(
                OPERATIONS.iter().any(|op| op.path.starts_with(&prefix)),
                "unknown {group} command"
            );
            native.action = Action::Help(group_help(&prefix));
            return Ok(Some(native));
        };
        ensure!(
            native.project.is_none() || op.has("project"),
            "{} takes no project",
            op.cli()
        );
        let tail = &tokens[op.path.len()..];
        if wants_help(tail) {
            native.action = Action::Help(if save {
                "Usage: ori artifact save NAME [--task ID] [--revision R] [-o FILE] [--project PATH] [--port PORT] [--json]\nUse --name NAME instead of NAME or --output FILE instead of -o FILE.\n".into()
            } else if init {
                "Usage: ori init [PATH | --project PATH] [--key KEY] [--port PORT] [--json]\nAlias for ori project add. Register PATH or the current directory.\n".into()
            } else {
                help(op)
            });
            return Ok(Some(native));
        }
        let mut file = None;
        let mut pos = Vec::new();
        let mut owner = false;
        let (mut agent, mut session, mut output) = (None, None, None);
        let mut i = 0;
        let mut literal = false;
        let mut clear_options = false;
        let mut clear_tags = false;
        while i < tail.len() {
            let raw = tail[i];
            i += 1;
            if !literal && raw == "--" {
                literal = true;
                continue;
            }
            if literal || raw == "-" || !raw.starts_with('-') {
                pos.push(raw);
                continue;
            }
            let (flag, inline) = raw
                .split_once('=')
                .map_or((raw, None), |(k, v)| (k, Some(v)));
            match flag {
                "--file" if op.name == "artifact_add" => {
                    ensure!(
                        file.replace(PathBuf::from(take(inline, tail, &mut i, flag)?))
                            .is_none(),
                        "specify file once"
                    );
                    continue;
                }
                "--owner" if op.has("author") => {
                    ensure!(
                        !owner && inline.is_none(),
                        "supply --owner once, without a value"
                    );
                    owner = true;
                    continue;
                }
                "--author" | "--session" if op.has("author") => {
                    let target = if flag == "--author" {
                        &mut agent
                    } else {
                        &mut session
                    };
                    ensure!(
                        target.replace(take(inline, tail, &mut i, flag)?).is_none(),
                        "specify {flag} once"
                    );
                    continue;
                }
                "-o" | "--output" if save => {
                    ensure!(
                        output
                            .replace(PathBuf::from(take(inline, tail, &mut i, flag)?))
                            .is_none(),
                        "specify output once"
                    );
                    continue;
                }
                "--clear-tags" if op.name == "task_update" => {
                    ensure!(
                        inline.is_none() && !clear_tags,
                        "supply --clear-tags once, without a value"
                    );
                    clear_tags = true;
                    continue;
                }
                "--clear-options" if op.name == "task_update" => {
                    ensure!(
                        inline.is_none() && !clear_options,
                        "supply --clear-options once, without a value"
                    );
                    clear_options = true;
                    continue;
                }
                "--answer-index" if op.name == "task_answer" => {
                    insert(
                        &mut native.args,
                        "answer",
                        json!(take(inline, tail, &mut i, flag)?.parse::<u64>()?),
                    )?;
                    continue;
                }
                _ => {}
            }
            if let Some((f, v)) = op
                .fields
                .iter()
                .find_map(|f| f.enum_flags().find(|(_, s)| s == flag).map(|(v, _)| (f, v)))
            {
                ensure!(inline.is_none(), "{flag} takes no value");
                insert(&mut native.args, f.name, json!(v))?;
                continue;
            }
            let f = op
                .fields
                .iter()
                .filter(|f| !save || matches!(f.name, "name" | "task" | "revision"))
                .find(|f| f.flag() == flag)
                .with_context(|| {
                    format!(
                        "unknown option {flag} for {}",
                        if save {
                            "artifact save".into()
                        } else {
                            op.cli()
                        }
                    )
                })?;
            let v = if matches!(f.kind, Kind::Bool) && inline.is_none() {
                match tail.get(i).copied() {
                    Some("true" | "false") => {
                        let value = tail[i] == "true";
                        i += 1;
                        json!(value)
                    }
                    _ => json!(true),
                }
            } else {
                input(f, take(inline, tail, &mut i, flag)?, false)?
            };
            if matches!(f.name, "project_order" | "groups") && v == "" {
                insert(&mut native.args, f.name, json!([]))?;
            } else if matches!(f.cli, Form::Repeat | Form::Rest) {
                if let Some(values) = native.args.get_mut(f.name) {
                    let values = values.as_array_mut().unwrap();
                    ensure!(!values.is_empty(), "specify {} once", f.name);
                    values.push(v);
                } else {
                    native.args.insert(f.name.into(), json!([v]));
                }
            } else {
                insert(&mut native.args, f.name, v)?;
            }
        }
        if clear_tags {
            ensure!(
                !native.args.contains_key("tags"),
                "choose --tag or --clear-tags"
            );
            insert(&mut native.args, "tags", json!([]))?;
        }
        if clear_options {
            ensure!(
                !native.args.contains_key("options"),
                "choose --option or --clear-options"
            );
            insert(&mut native.args, "options", json!([]))?;
        }
        if op.has("author") {
            ensure!(
                !owner || (agent.is_none() && session.is_none()),
                "use --owner or --author and --session"
            );
            let author = match (agent, session) {
                (None, None) => json!({"kind":"owner"}),
                (Some(a), Some(s)) => json!({"kind":"agent","agent":a,"session":s}),
                _ => bail!("supply both --author and --session"),
            };
            insert(&mut native.args, "author", author)?;
        }
        let mut pos = pos.into_iter();
        for f in op
            .fields
            .iter()
            .filter(|f| matches!(f.cli, Form::Positional | Form::File | Form::Rest))
        {
            if native.args.contains_key(f.name) {
                continue;
            }
            if f.cli == Form::Rest {
                let values = pos.by_ref().collect::<Vec<_>>();
                if !values.is_empty() {
                    insert(&mut native.args, f.name, json!(values))?;
                }
                continue;
            }
            if let Some(raw) = pos.next() {
                if f.name == "project" {
                    ensure!(
                        native.project.replace(PathBuf::from(raw)).is_none(),
                        "specify project once"
                    );
                } else if f.cli == Form::File {
                    ensure!(
                        file.replace(PathBuf::from(raw)).is_none(),
                        "specify file once"
                    );
                } else {
                    insert(&mut native.args, f.name, input(f, raw, true)?)?;
                }
            }
        }
        ensure!(
            pos.next().is_none(),
            "unexpected positional argument for {}",
            op.cli()
        );
        native.action = if save {
            let name = native
                .args
                .get("name")
                .and_then(Value::as_str)
                .context("missing name")?;
            let filename = std::path::Path::new(name)
                .file_name()
                .context("invalid artifact name")?;
            Action::Save(output.unwrap_or_else(|| PathBuf::from(filename)))
        } else if let Some(path) = file {
            if op.name == "artifact_add" {
                ensure!(
                    !native.args.contains_key("bytes_base64"),
                    "choose a file or --bytes-base64"
                );
                Action::Store(path)
            } else {
                Action::Chunk(path)
            }
        } else {
            Action::Call(op.name)
        };
        if op.handler == operations::Handler::Unregister {
            ensure!(
                native
                    .project
                    .as_ref()
                    .is_some_and(|path| !path.as_os_str().is_empty()),
                "project remove requires PATH or --project PATH"
            );
        }
        let mut check = native.args.clone();
        if op.has("project")
            && (native.project.is_some() || check.get("all") != Some(&Value::Bool(true)))
        {
            check.insert("project".into(), json!("/"));
        }
        match native.action {
            Action::Store(_) => {
                check.insert("bytes_base64".into(), json!(""));
                check.entry("filename").or_insert(json!("FILE"));
            }
            Action::Chunk(_) => {
                check.insert("bytes_base64".into(), json!(""));
                check.entry("sha256").or_insert(json!("computed"));
            }
            _ => {}
        }
        op.validate(&check)?;
        Ok(Some(native))
    }
}

#[cfg(test)]
#[path = "native_cli_tests.rs"]
mod tests;
