use super::*;
use crate::error::{ErrorCode, OriError};
use crate::ledger::native;

pub(super) fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE task_questions(
        owner INTEGER PRIMARY KEY REFERENCES work_nodes(id) ON DELETE CASCADE,
        options TEXT NOT NULL,
        answer TEXT);
        CREATE INDEX question_order ON task_questions((answer IS NOT NULL),owner);
        CREATE INDEX unanswered_questions ON task_questions(owner) WHERE answer IS NULL",
    )?;
    Ok(())
}

fn choices(args: &Value) -> Result<String> {
    let options: &[Value] = match args.get("options") {
        Some(v) => v.as_array().with_context(|| {
            OriError::new(ErrorCode::InvalidArgument, "expected ordered options")
        })?,
        None => &[],
    };
    ensure!(
        options
            .iter()
            .all(|v| v.as_str().is_some_and(|s| !s.trim().is_empty())),
        OriError::new(
            ErrorCode::InvalidArgument,
            "supply nonblank options or select free response"
        )
    );
    Ok(serde_json::to_string(options)?)
}

#[test]
fn invalid_choices_produce_typed_errors() {
    for (args, message) in [
        (json!({"options":false}), "expected ordered options"),
        (
            json!({"options":[" "]}),
            "supply nonblank options or select free response",
        ),
    ] {
        let failure = choices(&args).unwrap_err();
        let error = failure.downcast_ref::<OriError>().unwrap();
        assert_eq!(error.code, ErrorCode::InvalidArgument);
        assert_eq!(error.message, message);
        assert!(error.detail.is_none());
    }
}

pub(super) fn create(db: &Connection, owner: i64, args: &Value) -> Result<()> {
    let options = choices(args)?;
    db.execute(
        "INSERT INTO task_questions(owner,options) VALUES(?,?)",
        params![owner, options],
    )?;
    Ok(())
}

pub(super) fn is_question(db: &Connection, owner: i64) -> Result<bool> {
    Ok(db
        .prepare_cached("SELECT EXISTS(SELECT 1 FROM task_questions WHERE owner=?)")?
        .query_row([owner], |r| r.get(0))?)
}

fn historical_ancestor(db: &Connection, owner: i64) -> Result<bool> {
    let parent: i64 = db
        .prepare_cached("SELECT parent FROM work_nodes WHERE id=?")?
        .query_row([owner], |r| r.get(0))?;
    Ok(parent != 0 && historical(db, parent)?)
}

pub(super) fn fields(db: &Connection, owner: i64, item: &mut Value) -> Result<()> {
    let (options, answer): (String, Option<String>) = db
        .prepare_cached("SELECT q.options,q.answer,
            (SELECT recorded_at FROM entry_status_history WHERE entry_id=q.owner ORDER BY id LIMIT 1)
            FROM task_questions q WHERE q.owner=?")?
        .query_row([owner], |r| {
            item["created_at"] = r.get::<_, Option<String>>(2)?.into();
            Ok((r.get(0)?, r.get(1)?))
        })?;
    let choices: Vec<String> = serde_json::from_str(&options)?;
    item["free_response"] = choices.is_empty().into();
    item["options"] = choices.into();
    item["resolution"] = if answer.is_some() { "answered" } else { "open" }.into();
    let response: Value = if answer.is_some() {
        db.prepare_cached("SELECT event FROM work_events WHERE owner=? AND json_extract(event,'$.type')='task_answer' ORDER BY id DESC LIMIT 1")?
            .query_row([owner], |r| r.get::<_,String>(0)).optional()?
            .map(|raw| serde_json::from_str(&raw)).transpose()?.unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    item["answer"] = answer.into();
    item["chosen_option"] = response["option"].clone();
    item["answerer"] = response["author"].clone();
    item["reason"] = response["reason"].clone();
    item["ancestor_historical"] = historical_ancestor(db, owner)?.into();
    Ok(())
}

pub(super) fn check_edit(db: &Connection, owner: i64, tool: &str, args: &Value) -> Result<bool> {
    ensure!(
        tool != "task_archive" && args.get("status").is_none(),
        OriError::new(
            ErrorCode::InvalidArgument,
            "use task_answer or task_reopen to change question resolution"
        )
    );
    ensure!(
        !historical(db, owner)?,
        OriError::new(
            ErrorCode::Conflict,
            "reopen the question or its ancestors before editing"
        )
    );
    if args.get("options").is_some() {
        let options = choices(args)?;
        let changed = db.execute(
            "UPDATE task_questions SET options=?2 WHERE owner=?1 AND options<>?2",
            params![owner, options],
        )?;
        return Ok(changed > 0);
    }
    Ok(false)
}

pub(super) fn respond(
    db: &Connection,
    project: &str,
    owner: i64,
    args: &Value,
    reopen: bool,
) -> Result<Value> {
    ensure!(
        is_question(db, owner)?,
        OriError::new(ErrorCode::InvalidArgument, "task is not a decision")
    );
    let mut data = row_data(db, owner)?;
    check_task_rev(
        db,
        owner,
        args["if_revision"].as_i64(),
        data["revision"].as_i64().unwrap(),
    )?;
    ensure!(
        !data["archived"].as_bool().unwrap() && !historical_ancestor(db, owner)?,
        OriError::new(ErrorCode::Conflict, "question belongs to a closed branch")
    );
    let old = data["status"].clone();
    let author = Author::read(&args["author"])?;
    let mut event_data = if reopen {
        let reason = args["reason"].as_str();
        ensure!(
            old == "closed",
            OriError::new(ErrorCode::Conflict, "question already open")
        );
        db.execute(
            "UPDATE task_questions SET answer=NULL WHERE owner=?",
            [owner],
        )?;
        data["status"] = "in-progress".into();
        json!({"type":"task_reopen","reason":reason,"description":reason,"question":data["title"],"new_status":"in-progress"})
    } else {
        let option = args["answer"].as_u64();
        let selected: String;
        let answer = if let Some(index) = option {
            ensure!(
                index > 0,
                OriError::new(ErrorCode::InvalidArgument, "option numbers start at 1")
            );
            let options: String = db.query_row(
                "SELECT options FROM task_questions WHERE owner=?",
                [owner],
                |r| r.get(0),
            )?;
            let options: Vec<String> = serde_json::from_str(&options)?;
            selected = options
                .into_iter()
                .nth(usize::try_from(index - 1)?)
                .with_context(|| {
                    OriError::new(
                        ErrorCode::InvalidArgument,
                        "select one of the listed options",
                    )
                })?;
            &selected
        } else {
            req(args, "answer")?
        };
        ensure!(
            old != "closed",
            OriError::new(ErrorCode::Conflict, "question already closed")
        );
        db.execute(
            "UPDATE task_questions SET answer=? WHERE owner=?",
            params![answer, owner],
        )?;
        status::ensure_completable(db, owner)?;
        data["status"] = "closed".into();
        json!({"type":"task_answer","answer":answer,"option":option,"reason":args["reason"],"description":data["title"],"question":data["title"],"new_status":"closed"})
    };
    event_data["previous_status"] = old;
    store(db, owner, data)?;
    event(db, owner, &author, &event_data, None)?;
    tasks::mutation_result(db, project, owner)
}

const COLUMNS: &str = "q.owner,i.public_id,p.public_id,substr(json_extract(n.data,'$.title'),1,512),s.status,q.answer IS NOT NULL,n.revision,n.archived,n.parent,
    substr(json_extract(parent.data,'$.title'),1,512),json_extract(n.data,'$.author'),
    (SELECT recorded_at FROM entry_status_history WHERE entry_id=q.owner ORDER BY id LIMIT 1),
    (WITH RECURSIVE ancestors(id,parent) AS (SELECT n.id,n.parent UNION ALL
      SELECT w.id,w.parent FROM ancestors a JOIN work_nodes w ON w.id=a.parent)
     SELECT json_object('id',t.public_id,'title',substr(json_extract(w.data,'$.title'),1,512))
     FROM ancestors a JOIN work_nodes w ON w.id=a.id JOIN task_ids t ON t.owner=a.id WHERE a.parent=0),
    CASE WHEN q.answer IS NOT NULL THEN (SELECT json_object('option',json_extract(event,'$.option'),
        'author',json_extract(event,'$.author'),'reason',substr(json_extract(event,'$.reason'),1,512),
        'answered_at',json_extract(event,'$.recorded_at')) FROM work_events WHERE owner=q.owner
        AND json_extract(event,'$.type')='task_answer' ORDER BY id DESC LIMIT 1) END,
    substr(json_extract(n.data,'$.desc'),1,512),
    q.options,substr(q.answer,1,512),
    (SELECT json_group_array(tag ORDER BY tag) FROM task_tags WHERE owner=q.owner)";
/// Answered decisions list newest answer first; open ones keep creation order.
const ANSWERED_ORDER: &str = "(SELECT id FROM work_events WHERE owner=q.owner
    AND json_extract(event,'$.type')='task_answer' ORDER BY id DESC LIMIT 1) DESC";
const LISTED_OPTIONS: usize = 20;
const OPTION_CHARS: usize = 512;
const FROM: &str =
    "task_questions q CROSS JOIN work_nodes n ON n.id=q.owner CROSS JOIN task_ids i ON i.owner=q.owner
    LEFT JOIN work_nodes parent ON parent.id=n.parent LEFT JOIN task_ids p ON p.owner=n.parent CROSS JOIN entry_status s ON s.entry_id=q.owner";
const VISIBLE: &str = "n.archived=0 AND NOT EXISTS (
    WITH RECURSIVE ancestry(id,parent,archived) AS (
      SELECT id,parent,archived FROM work_nodes WHERE id=n.parent UNION ALL
      SELECT p.id,p.parent,p.archived FROM ancestry a JOIN work_nodes p ON p.id=a.parent)
    SELECT 1 FROM ancestry a CROSS JOIN entry_status st ON st.entry_id=a.id
      WHERE a.archived OR st.status='closed')";

fn filter(value: Option<&str>) -> Result<&'static str> {
    match value {
        None | Some("any") => Ok(""),
        Some("open") => Ok(" AND q.answer IS NULL"),
        Some("answered") => Ok(" AND q.answer IS NOT NULL"),
        _ => bail!(OriError::new(
            ErrorCode::InvalidArgument,
            "resolution must be open or answered"
        )),
    }
}

fn preview(
    db: &Connection,
    project: &str,
    row: &rusqlite::Row<'_>,
    scoped_history: bool,
) -> Result<(i64, Value)> {
    let id: i64 = row.get(0)?;
    let parent: i64 = row.get(8)?;
    let archived: bool = row.get(7)?;
    let ancestor = scoped_history && parent != 0 && historical(db, parent)?;
    let creator = row
        .get::<_, Option<String>>(10)?
        .map(|s| serde_json::from_str::<Value>(&s))
        .transpose()?;
    let root: Value = serde_json::from_str(&row.get::<_, String>(12)?)?;
    let response = row
        .get::<_, Option<String>>(13)?
        .map(|s| serde_json::from_str::<Value>(&s))
        .transpose()?
        .unwrap_or_default();
    let options: Vec<String> = serde_json::from_str(row.get_ref(15)?.as_str()?)?;
    let options_total = options.len();
    let listed: Vec<String> = options
        .into_iter()
        .take(LISTED_OPTIONS)
        .map(|option| option.chars().take(OPTION_CHARS).collect())
        .collect();
    Ok((
        id,
        json!({"project":project,"id":row.get::<_,String>(1)?,"parent":row.get::<_,Option<String>>(2)?,
        "parent_title":row.get::<_,Option<String>>(9)?,"asker":creator,"created_at":row.get::<_,Option<String>>(11)?,
        "root":root,"chosen_option":response["option"],"answerer":response["author"],
        "reason":response["reason"],"answered_at":response["answered_at"],"answer":row.get::<_,Option<String>>(16)?,
        "desc":row.get::<_,Option<String>>(14)?,"options":listed,"tags":serde_json::from_str::<Value>(row.get_ref(17)?.as_str()?)?,
        "options_total":options_total,"free_response":options_total==0,
        "title":row.get::<_,String>(3)?,"type":"decision","status":row.get::<_,String>(4)?,
        "resolution":if row.get::<_,bool>(5)?{"answered"}else{"open"},"revision":row.get::<_,i64>(6)?,
        "ancestor_historical":ancestor,"archived":archived}),
    ))
}

pub(in crate::ledger) fn summaries(
    db: &Connection,
    project: &str,
    status: Option<&str>,
    text: &str,
    after: i64,
    count: u64,
) -> Result<Vec<(i64, Value)>> {
    let open = status == Some("open");
    let visible = if open { VISIBLE } else { "1" };
    let filter = filter(status)?;
    let sql=format!("SELECT {COLUMNS} FROM {FROM} WHERE q.owner>?1 AND {visible} {filter}
        AND (?2='' OR instr(ori_fold(json_extract(n.data,'$.title')),?2)>0 OR instr(ori_fold(i.public_id),?2)>0)
        ORDER BY q.owner LIMIT ?3");
    let mut q = db.prepare_cached(&sql)?;
    let mut rows = q.query(params![after, text, count])?;
    let mut items = Vec::new();
    while let Some(row) = rows.next()? {
        items.push(preview(db, project, row, !open)?);
    }
    Ok(items)
}

pub(super) fn list(db: &Connection, project: &str, args: &Value) -> Result<Value> {
    let native::Page {
        limit,
        offset,
        generation,
    } = native::page(db, project, "task_decisions", args)?;
    let owner = args
        .get("task")
        .map(|v| {
            tasks::resolve(
                db,
                v.as_str().with_context(|| {
                    OriError::new(ErrorCode::InvalidArgument, "expected task ID")
                })?,
            )
        })
        .transpose()?;
    let direct = args["direct"].as_bool().unwrap_or(false);
    let filter = filter(args["state"].as_str())?;
    let scoped_history = args["state"] != "open";
    let scope = match owner {
        None => "1",
        Some(_) if direct => {
            "q.owner IN (SELECT ?1 UNION ALL SELECT id FROM work_nodes WHERE parent=?1)"
        }
        Some(_) => {
            "q.owner IN (WITH RECURSIVE branch(id) AS (VALUES(?1) UNION ALL SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id) SELECT id FROM branch)"
        }
    };
    let visible = if scoped_history { "1" } else { VISIBLE };
    let sql = format!(
        "SELECT {COLUMNS} FROM {FROM} WHERE {scope} {filter} AND {visible} AND (?4 IS NULL OR instr(ori_fold(json_extract(n.data,'$.title')),ori_fold(?4))>0 OR instr(ori_fold(i.public_id),ori_fold(?4))>0) ORDER BY q.answer IS NOT NULL,CASE WHEN q.answer IS NULL THEN q.owner END,{ANSWERED_ORDER},q.owner LIMIT ?2 OFFSET ?3"
    );
    let mut q = db.prepare_cached(&sql)?;
    let mut rows = q.query(params![owner, limit + 1, offset, args["text"].as_str()])?;
    let mut items = Vec::new();
    let mut bytes = 0;
    let mut next = Value::Null;
    while let Some(row) = rows.next()? {
        let item = preview(db, project, row, scoped_history)?.1;
        let len = serde_json::to_vec(&item)?.len() + 1;
        if items.len() == limit as usize || (!items.is_empty() && bytes + len > native::PAGE_BYTES)
        {
            next = native::next_cursor(
                db,
                project,
                "task_decisions",
                args,
                generation,
                offset + items.len() as u64,
            )?;
            break;
        }
        bytes += len;
        items.push(item);
    }
    Ok(native::project_page(project, generation, items, next))
}
