use super::*;
use crate::ledger::owners::{identifier, resolve};
use crate::vocabulary::Author;
use std::path::Path;

pub(in crate::ledger) fn check_key(db: &Connection, key: Option<&str>) -> Result<()> {
    if let Some(key) = key {
        let stored: String = db.query_row("SELECT key FROM task_project", [], |r| r.get(0))?;
        ensure!(
            stored == key,
            "conflict: project key already registered as {stored}"
        );
    }
    Ok(())
}

/// The key a project registered without an explicit key receives, from its folder name.
pub(in crate::ledger) fn default_key(project: &str) -> String {
    Path::new(project)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

pub(in crate::ledger) fn init(db: &Connection, project: &str, key: Option<&str>) -> Result<()> {
    let derived = default_key(project);
    let key = key.unwrap_or(&derived);
    crate::ledger::metadata::check_key_size(key)?;
    ensure!(
        !key.is_empty()
            && key
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()),
        "invalid_argument: supply a nonempty uppercase ASCII alphanumeric project key"
    );
    db.execute_batch("CREATE TABLE task_project(slot INTEGER PRIMARY KEY CHECK(slot=1),key TEXT NOT NULL,high_water INTEGER NOT NULL CHECK(typeof(high_water)='integer' AND high_water>=0));
        CREATE TABLE task_types(kind TEXT PRIMARY KEY,code TEXT NOT NULL UNIQUE);
        INSERT INTO task_types VALUES('task','T'),('milestone','M'),('defect','D'),('pull_request','P'),('sub_task','S'),('backlog_item','B'),('decision','Q');
        ")?;
    links::init(db)?;
    db.execute("INSERT INTO task_project VALUES(1,?,0)", [key])?;
    db.execute_batch("CREATE TRIGGER task_id_insert AFTER INSERT ON work_nodes BEGIN
        UPDATE task_project SET high_water=high_water+1;
        INSERT INTO task_ids SELECT NEW.id,p.key||'-'||t.code||'-'||p.high_water FROM task_project p JOIN task_types t ON t.kind=NEW.kind;
        END;")?;
    Ok(())
}

pub(in crate::ledger) fn contains(db: &Connection, task: &str) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM task_ids WHERE public_id=?)",
        [task],
        |row| row.get(0),
    )?)
}

pub(super) fn next_id(db: &Connection, kind: &str) -> Result<String> {
    db.query_row(
        "SELECT key||'-'||code||'-'||(high_water+1) FROM task_project, task_types WHERE kind=?",
        [kind],
        |r| r.get(0),
    )
    .optional()?
    .context("invalid_argument: unknown task type")
}

struct Identity {
    id: String,
    parent: Option<String>,
    kind: String,
}

fn set_identity(item: &mut Value, identity: Identity) {
    item["id"] = identity.id.into();
    item["parent"] = identity.parent.into();
    item["type"] = identity.kind.into();
    item.as_object_mut().unwrap().remove("address");
}

pub(in crate::ledger) fn owner_result(db: &Connection, result: &mut Value) -> Result<()> {
    if let Some(addr) = result.get_mut("address") {
        if addr.is_string() {
            result["task_id"] = addr.take();
        } else {
            let owner = resolve_owner(db, addr)?;
            if owner != 0 {
                result["task_id"] = identifier(db, owner)?.into();
            }
        }
        result.as_object_mut().unwrap().remove("address");
    }
    if let Some(items) = result.get_mut("items").and_then(Value::as_array_mut) {
        for item in items {
            owner_result(db, item)?;
        }
    }
    Ok(())
}

fn identity(db: &Connection, owner: i64) -> Result<Identity> {
    Ok(db
        .prepare_cached(
            "SELECT i.public_id,p.public_id,n.kind FROM work_nodes n
            JOIN task_ids i ON i.owner=n.id LEFT JOIN task_ids p ON p.owner=n.parent WHERE n.id=?",
        )?
        .query_row([owner], |r| {
            Ok(Identity {
                id: r.get(0)?,
                parent: r.get(1)?,
                kind: r.get(2)?,
            })
        })?)
}

pub(super) fn context_header(
    db: &Connection,
    project: &str,
    owner: i64,
    root: i64,
) -> Result<(Value, bool)> {
    let (raw, archived, parent): (String, bool, i64) = db
        .prepare_cached(
            "SELECT json_object('revision',revision,
            'status',current_status,'title',data->'$.title','desc',data->'$.desc',
            'requirements',data->'$.requirements','acceptance',data->'$.acceptance',
            'assignee',data->'$.assignee','next',data->'$.next',
            'working_revision',data->'$.working_revision','review',data->'$.review'), archived,parent
         FROM work_nodes WHERE id=?",
        )?
        .query_row([owner], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    let mut task = serde_json::from_str(&raw)?;
    set_identity(&mut task, identity(db, owner)?);
    crate::ledger::continuations::task_fields(&mut task);
    let mut task = crate::ledger::continuations::bounded(project, owner, task)?;
    let ancestor_historical = parent != 0 && historical(db, parent)?;
    task["archived"] = archived.into();
    task["historical"] = (ancestor_historical || archived || task["status"] == "closed").into();
    task["root_id"] = identifier(db, root)?.into();
    Ok((task, ancestor_historical))
}

pub(super) fn get(db: &Connection, project: &str, owner: i64) -> Result<Value> {
    let identity = identity(db, owner)?;
    let mut item = detail_fields(db, owner, identity)?;
    let notes = item["notes"]
        .as_array()
        .context("invalid stored task notes")?
        .len();
    let pending = db.prepare_cached(&DETAIL_SQL)?.query_row([owner],|r| {
        item["parent_title"] = r.get::<_,Option<String>>(0)?.into();
        item["root"] = json!({"id":r.get::<_,String>(1)?,"title":r.get::<_,String>(2)?});
        item["updated_at"] = r.get::<_,Option<String>>(3)?.into();
        item["historical"] = r.get::<_,bool>(4)?.into();
        item["needs_input"] = r.get::<_,bool>(5)?.into();
        item["counts"] = json!({"children":r.get::<_,i64>(7)?,"decisions":r.get::<_,i64>(8)?,"notes":notes,
            "logs":r.get::<_,i64>(9)?,"artifacts":r.get::<_,i64>(10)?,"links":r.get::<_,i64>(11)?,
            "child_done":r.get::<_,i64>(16)?,"child_total":r.get::<_,i64>(17)?});
        item["branch_counts"] = json!({"tasks":r.get::<_,i64>(15)?,"open_decisions":r.get::<_,i64>(12)?,"artifacts":r.get::<_,i64>(13)?,"decisions":r.get::<_,i64>(14)?});
        r.get::<_,Option<String>>(6)
    })?;
    item["pending_decision"] = pending
        .map(|raw| serde_json::from_str(&raw))
        .transpose()?
        .unwrap_or(Value::Null);
    let decision = item["type"] == "decision";
    // Added after bounding so task_read continuations and their digests stay unchanged.
    let mut result = present(project, owner, item)?;
    if result["archived"] == true && result["parent"].is_null() {
        result["archive"] = records::archive_info(db, owner, &result["disposition"])?;
    }
    records::attach_ancestors(db, owner, &mut result)?;
    if let Some(event) = flow::start_event(db, owner)? {
        result["flow_start_event"] = event.into();
    }
    if !decision {
        result["created_at"] = db
            .prepare_cached(
                "SELECT recorded_at FROM entry_status_history WHERE entry_id=? ORDER BY id LIMIT 1",
            )?
            .query_row([owner], |r| r.get::<_, Option<String>>(0))
            .optional()?
            .flatten()
            .into();
    }
    Ok(result)
}

pub(in crate::ledger) fn mutation_result(
    db: &Connection,
    project: &str,
    owner: i64,
) -> Result<Value> {
    let limit = records::PREVIEW_CHARS + 1;
    let mut item = db.prepare_cached(
        "SELECT i.public_id, p.public_id, n.kind, substr(json_extract(n.data,'$.title'),1,?2),
                s.status, n.revision, n.archived, json_extract(n.data,'$.disposition')
         FROM work_nodes n JOIN task_ids i ON i.owner=n.id LEFT JOIN task_ids p ON p.owner=n.parent
         JOIN entry_status s ON s.entry_id=n.id WHERE n.id=?1"
    )?.query_row(params![owner, limit], |r| Ok(json!({
        "project":project, "id":r.get::<_,String>(0)?, "parent":r.get::<_,Option<String>>(1)?,
        "type":r.get::<_,String>(2)?, "title":records::preview_text(&r.get::<_,String>(3)?),
        "status":r.get::<_,String>(4)?, "revision":r.get::<_,i64>(5)?,
        "archived":r.get::<_,bool>(6)?, "disposition":r.get::<_,Option<String>>(7)?
    })))?;
    if item["type"] == "decision" {
        let (answer, option, kind, agent, session) = db.prepare_cached(
            "SELECT substr(q.answer,1,?2), json_extract(e.event,'$.option'), json_extract(e.event,'$.author.kind'),
                    substr(json_extract(e.event,'$.author.agent'),1,?2), substr(json_extract(e.event,'$.author.session'),1,?2)
             FROM task_questions q LEFT JOIN work_events e ON q.answer IS NOT NULL AND e.id=(
               SELECT id FROM work_events WHERE owner=q.owner AND json_extract(event,'$.type')='task_answer'
               ORDER BY id DESC LIMIT 1)
             WHERE q.owner=?1"
        )?.query_row(params![owner,limit], |r| Ok((r.get::<_,Option<String>>(0)?,r.get::<_,Option<i64>>(1)?,
             r.get::<_,Option<String>>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,Option<String>>(4)?)))?;
        let author = match kind.as_deref() {
            None => None,
            Some("owner") => Some(Author::Owner {}),
            Some("agent") => Some(Author::Agent {
                agent: records::preview_text(&agent.context("missing answerer agent")?),
                session: records::preview_text(&session.context("missing answerer session")?),
            }),
            Some(_) => bail!("invalid stored answer author"),
        };
        item["resolution"] = if answer.is_some() { "answered" } else { "open" }.into();
        item["answer"] = answer.as_deref().map(records::preview_text).into();
        item["chosen_option"] = option.into();
        item["answerer"] = json!(author);
    }
    Ok(item)
}

fn add(db: &Connection, project: &str, args: &Value) -> Result<Value> {
    let kind = req(args, "type")?;
    crate::vocabulary::task_creation(args.as_object().unwrap(), kind)?;
    let public_id = next_id(db, kind)?;
    let question = kind == "decision";
    let owner = records::insert_task(
        db,
        project,
        parent(db, args)?,
        kind,
        &public_id,
        args,
        crate::vocabulary::Author::read(&args["author"])?,
    )?;
    if question {
        decisions::create(db, owner, args)?;
    }
    mutation_result(db, project, owner)
}

fn detail_fields(db: &Connection, owner: i64, identity: Identity) -> Result<Value> {
    let mut item = row_data(db, owner)?;
    if item["finding"].is_object() {
        item["finding"]["affected"] = db
            .prepare_cached(&owners::affected_sql("?"))?
            .query_row([owner], |r| r.get::<_, String>(0))
            .optional()?
            .into();
    }
    item["tags"] = tags::for_owner(db, owner)?.into();
    if identity.kind == "decision" {
        decisions::fields(db, owner, &mut item)?;
    }
    set_identity(&mut item, identity);
    crate::ledger::continuations::task_fields(&mut item);
    Ok(item)
}

fn present(project: &str, owner: i64, item: Value) -> Result<Value> {
    let notes = item["notes"]
        .as_array()
        .context("invalid stored task notes")?;
    let mut preview = Vec::new();
    for note in notes.iter().take(records::PREVIEW_ITEMS) {
        let text = records::preview_text(req(note, "text")?);
        let mut author = note["author"].clone();
        for key in ["agent", "session"] {
            if let Some(value) = author[key].as_str() {
                author[key] = records::preview_text(value).into();
            }
        }
        preview.push(json!({"text":text,"author":author}));
    }
    let preview = json!({"total":notes.len(),"items":preview});
    let mut result = crate::ledger::continuations::bounded(project, owner, item)?;
    result
        .as_object_mut()
        .unwrap()
        .entry("continuations")
        .or_insert_with(|| json!([]));
    result["notes_preview"] = preview;
    Ok(result)
}

pub(in crate::ledger) fn normalize_filters(
    args: &mut serde_json::Map<String, Value>,
) -> Result<()> {
    crate::vocabulary::task_filters(args)?;
    for key in ["exclude_decisions", "include_status_history"] {
        if args.get(key) == Some(&Value::Bool(false)) {
            args.remove(key);
        }
    }
    if let Some(tags) = crate::vocabulary::tag_argument(args, "tag")? {
        args.insert("tag".into(), tags.into());
    }
    Ok(())
}

pub(in crate::ledger) fn list(db: &Connection, project: &str, args: &Value) -> Result<Value> {
    let scope = args.get("parent").or_else(|| args.get("task"));
    let root = match scope {
        Some(id) if !id.is_null() => resolve(
            db,
            id.as_str().context("invalid_argument: expected task ID")?,
        )?,
        _ => 0,
    };
    records::list(db, project, args, root)
}

pub(super) fn call(db: &Connection, project: &str, tool: &str, args: &Value) -> Result<Value> {
    let old = tool
        .strip_prefix("task_")
        .context("invalid task operation")?;
    let owner;
    let mut result = match old {
        "add" => return add(db, project, args),
        "show" => return get(db, project, resolve(db, req(args, "task")?)?),
        "decisions" => return decisions::list(db, project, args),
        "answer" => {
            owner = resolve(db, req(args, "task")?)?;
            decisions::respond(db, owner, args, false)?;
            return mutation_result(db, project, owner);
        }
        "links" => return links::list(db, project, args),
        "link" | "unlink" => return links::mutate(db, project, tool, args),
        "history" | "read" => {
            owner = resolve(db, req(args, "task")?)?;
            if old == "history" {
                records::history(db, project, owner, args)?
            } else {
                records::part(db, project, owner, args, || {
                    detail_fields(db, owner, identity(db, owner)?)
                })?
            }
        }
        "list" => {
            let mut filters = args
                .as_object()
                .context("invalid_argument: expected object")?
                .clone();
            normalize_filters(&mut filters)?;
            return list(db, project, &Value::Object(filters));
        }
        "note" => {
            owner = resolve(db, req(args, "task")?)?;
            active(db, owner)?;
            let text = req(args, "text")?;
            let author = Author::read(&args["author"])?;
            let mut item = row_data(db, owner)?;
            check_task_rev(
                db,
                owner,
                args["if_revision"].as_i64(),
                item["revision"].as_i64().context("missing task revision")?,
            )?;
            let change = append_note(&mut item, text, &author)?;
            store(db, owner, item)?;
            event(db, owner, &author, &change, None)?;
            return mutation_result(db, project, owner);
        }
        "move" | "update" | "log" | "archive" | "reopen" => {
            owner = resolve(db, req(args, "task")?)?;
            if old == "reopen" && decisions::is_question(db, owner)? {
                decisions::respond(db, owner, args, true)?;
                return mutation_result(db, project, owner);
            }
            let dest = if old == "move" {
                let p = parent(db, args)?;
                let (k, mut label): (String, String) = db.query_row(
                    "SELECT kind,label FROM work_nodes WHERE id=?",
                    [owner],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                if child(db, p, &k, &label)?.is_some_and(|s| s != owner) {
                    label = format!("@{owner}");
                }
                Some((p, k, label))
            } else {
                None
            };
            if let Some(reply) = records::mutate(db, project, owner, tool, args, dest)? {
                reply
            } else {
                return mutation_result(db, project, owner);
            }
        }
        _ => bail!("invalid_argument: unknown task operation {tool}"),
    };
    if matches!(old, "history" | "log" | "read") {
        result["task_id"] = identifier(db, owner)?.into();
    }
    Ok(result)
}

pub(super) fn parent(db: &Connection, args: &Value) -> Result<i64> {
    match args.get("parent") {
        None | Some(Value::Null) => Ok(0),
        Some(id) => resolve(
            db,
            id.as_str()
                .context("invalid_argument: expected parent ID")?,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_result_keeps_the_task_id_allocation() -> Result<()> {
        let mut result = json!({"items":[{"address":format!("{}-T-1", "X".repeat(1024))}]});
        let original = result["items"][0]["address"].as_str().unwrap().as_ptr();
        owner_result(&Connection::open_in_memory()?, &mut result)?;
        assert_eq!(
            result["items"][0]["task_id"].as_str().unwrap().as_ptr(),
            original
        );
        Ok(())
    }

    #[test]
    fn identity_retains_description_allocation() {
        let mut item = json!({"desc":"x".repeat(8192)});
        let original = item["desc"].as_str().unwrap().as_ptr();
        set_identity(
            &mut item,
            Identity {
                id: "WORK-T-1".into(),
                parent: None,
                kind: "task".into(),
            },
        );
        assert_eq!(item["desc"].as_str().unwrap().as_ptr(), original);
    }
}
