use super::*;
use crate::error::{ErrorCode, OriError};
use crate::ledger::paging;
use crate::limits::{LISTED_OPTIONS, PREVIEW_CHARS};

/// Creation time of the decision `q`.
macro_rules! created_at {
    () => {
        "(SELECT recorded_at FROM entry_status_history WHERE entry_id=q.owner ORDER BY id LIMIT 1)"
    };
}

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

pub(in crate::ledger) fn fields(db: &Connection, owner: i64, item: &mut Value) -> Result<()> {
    let (options, answer): (String, Option<String>) = db
        .prepare_cached(concat!(
            "SELECT q.options,q.answer,",
            created_at!(),
            " FROM task_questions q WHERE q.owner=?"
        ))?
        .query_row([owner], |r| {
            item["created_at"] = r.get::<_, Option<String>>(2)?.into();
            Ok((r.get(0)?, r.get(1)?))
        })?;
    let choices: Vec<String> = serde_json::from_str(&options)?;
    item["free_response"] = choices.is_empty().into();
    item["options_total"] = choices.len().into();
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
    if !response["recorded_at"].is_null() {
        item["answered_at"] = response["recorded_at"].clone();
    }
    item["answerer"] = response["author"].clone();
    item["reason"] = response["reason"].clone();
    item["ancestor_historical"] = historical_ancestor(db, owner)?.into();
    Ok(())
}

pub(super) fn check_edit(db: &Connection, owner: i64, tool: &str, args: &Value) -> Result<bool> {
    ensure!(
        tool != "task_archive" && args.get("status").is_none(),
        OriError::from(crate::error::Refusal::DECISION_RESOLUTION)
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

pub(super) fn respond(db: &Connection, owner: i64, args: &Value, reopen: bool) -> Result<()> {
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
    Ok(())
}

fn columns() -> String {
    concat!("i.public_id,p.public_id,substr(json_extract(n.data,'$.title'),1,512),s.status,q.answer IS NOT NULL,n.revision,n.archived,n.parent,
    substr(json_extract(parent.data,'$.title'),1,512),json_extract(n.data,'$.author'),
    ",created_at!(),",
    (SELECT json_object('id',t.public_id,'title',substr(json_extract(w.data,'$.title'),1,512))
     FROM work_nodes w JOIN task_ids t ON t.owner=w.id WHERE w.id=({root})),
    CASE WHEN q.answer IS NOT NULL THEN (SELECT json_object('option',json_extract(event,'$.option'),
        'author',json_extract(event,'$.author'),'reason',substr(json_extract(event,'$.reason'),1,512),
        'answered_at',json_extract(event,'$.recorded_at')) FROM work_events WHERE owner=q.owner
        AND json_extract(event,'$.type')='task_answer' ORDER BY id DESC LIMIT 1) END,
    substr(json_extract(n.data,'$.desc'),1,513),
    q.options,substr(q.answer,1,513),
    (SELECT json_group_array(tag ORDER BY tag) FROM task_tags WHERE owner=q.owner)").replace("{root}", &owners::top_sql("n.id"))
}
/// Answered decisions list newest answer first; open ones keep creation order.
const ANSWERED_ORDER: &str = "(SELECT ori_instant(json_extract(event,'$.recorded_at')) FROM work_events WHERE owner=q.owner
    AND json_extract(event,'$.type')='task_answer' ORDER BY id DESC LIMIT 1) DESC,
    (SELECT id FROM work_events WHERE owner=q.owner AND json_extract(event,'$.type')='task_answer' ORDER BY id DESC LIMIT 1) DESC";

fn truncate_preview(text: &mut String) -> bool {
    if let Some((end, _)) = text.char_indices().nth(PREVIEW_CHARS) {
        text.truncate(end);
        true
    } else {
        false
    }
}
const FROM: &str =
    "task_questions q CROSS JOIN work_nodes n ON n.id=q.owner CROSS JOIN task_ids i ON i.owner=q.owner
    LEFT JOIN work_nodes parent ON parent.id=n.parent LEFT JOIN task_ids p ON p.owner=n.parent CROSS JOIN entry_status s ON s.entry_id=q.owner";
const MATCHES: &str = "(?4 IS NULL OR instr(ori_fold(json_extract(n.data,'$.title')),ori_fold(?4))>0 OR instr(ori_fold(i.public_id),ori_fold(?4))>0)";
/// Neither the task `n` nor an ancestor is archived, and no ancestor is closed.
/// The `active` tree of `dashboard::Attention::read` applies the same rule.
pub(in crate::ledger) const VISIBLE: &str = "n.archived=0 AND NOT EXISTS (
    WITH RECURSIVE ancestry(id,parent,archived) AS (
      SELECT id,parent,archived FROM work_nodes WHERE id=n.parent UNION ALL
      SELECT p.id,p.parent,p.archived FROM ancestry a JOIN work_nodes p ON p.id=a.parent)
    SELECT 1 FROM ancestry a CROSS JOIN entry_status st ON st.entry_id=a.id
      WHERE a.archived OR st.status='closed')";

/// Whether the owner of flow f already appears in Decisions or Blocked.
pub(in crate::ledger) fn in_decisions_or_blocked() -> String {
    format!("EXISTS(SELECT 1 FROM work_nodes n WHERE n.id=f.owner AND (
        (n.kind<>'decision' AND n.current_status='blocked') OR
        (n.kind='decision' AND EXISTS(SELECT 1 FROM task_questions q WHERE q.owner=n.id AND q.answer IS NULL))
    ) AND {VISIBLE})")
}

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
) -> Result<Value> {
    let parent: i64 = row.get(7)?;
    let archived: bool = row.get(6)?;
    let ancestor = scoped_history && parent != 0 && historical(db, parent)?;
    let creator = row
        .get::<_, Option<String>>(9)?
        .map(|s| serde_json::from_str::<Value>(&s))
        .transpose()?;
    let root: Value = serde_json::from_str(&row.get::<_, String>(11)?)?;
    let response = row
        .get::<_, Option<String>>(12)?
        .map(|s| serde_json::from_str::<Value>(&s))
        .transpose()?
        .unwrap_or_default();
    let options: Vec<String> = serde_json::from_str(row.get_ref(14)?.as_str()?)?;
    let options_total = options.len();
    let mut desc = row.get::<_, Option<String>>(13)?;
    let desc_truncated = desc.as_mut().is_some_and(truncate_preview);
    let mut answer = row.get::<_, Option<String>>(15)?;
    let answer_truncated = answer.as_mut().is_some_and(truncate_preview);
    let listed: Vec<Value> = options
        .into_iter()
        .take(LISTED_OPTIONS)
        .map(|mut label| {
            let truncated = truncate_preview(&mut label);
            json!({"label":label,"truncated":truncated})
        })
        .collect();
    Ok(
        json!({"project":project,"id":row.get::<_,String>(0)?,"parent":row.get::<_,Option<String>>(1)?,
        "parent_title":row.get::<_,Option<String>>(8)?,"asker":creator,"created_at":row.get::<_,Option<String>>(10)?,
        "root":root,"chosen_option":response["option"],"answerer":response["author"],
        "reason":response["reason"],"answered_at":response["answered_at"],
        "answer":answer,"answer_truncated":answer_truncated,
        "desc":desc,"desc_truncated":desc_truncated,"option_previews":listed,"tags":serde_json::from_str::<Value>(row.get_ref(16)?.as_str()?)?,
        "options_total":options_total,"free_response":options_total==0,
        "title":row.get::<_,String>(2)?,"type":"decision","status":row.get::<_,String>(3)?,
        "resolution":if row.get::<_,bool>(4)?{"answered"}else{"open"},"revision":row.get::<_,i64>(5)?,
        "ancestor_historical":ancestor,"archived":archived}),
    )
}

/// Open decisions after the key `[sort, project, id]`, oldest first, as (sort, id, row).
/// The order equals `dashboard::oldest_first`.
pub(in crate::ledger) fn oldest(
    db: &Connection,
    project: &str,
    text: Option<&str>,
    [sort, last_project, id]: [&str; 3],
    count: u64,
) -> Result<Vec<(String, String, Value)>> {
    let sql = format!(
        "WITH open AS MATERIALIZED (
            SELECT q.owner,i.public_id,
              ori_instant({created}) created
            FROM {FROM} WHERE q.answer IS NULL AND {VISIBLE} AND {MATCHES}
        ), ordered AS MATERIALIZED (
            SELECT owner,public_id,printf('%d:%s',created IS NULL,coalesce(created,'')) sort_key FROM open
        ), page AS MATERIALIZED (
            SELECT owner,public_id,sort_key FROM ordered WHERE (sort_key,?1,public_id)>(?2,?3,?5)
            ORDER BY sort_key,public_id LIMIT ?6
        )
        SELECT {columns},page.sort_key FROM page CROSS JOIN {FROM} WHERE q.owner=page.owner
        ORDER BY page.sort_key,page.public_id",
        columns = columns(),
        created = created_at!()
    );
    let mut q = db.prepare_cached(&sql)?;
    let mut rows = q.query(params![project, sort, last_project, text, id, count])?;
    let mut items = Vec::new();
    while let Some(row) = rows.next()? {
        items.push((
            row.get("sort_key")?,
            row.get(0)?,
            preview(db, project, row, false)?,
        ));
    }
    Ok(items)
}

pub(super) fn list(db: &Connection, project: &str, args: &Value) -> Result<Value> {
    let paging::Page {
        limit,
        offset,
        generation,
    } = paging::page(db, project, "task_decisions", args)?;
    let owner = args
        .get("task")
        .map(|v| {
            owners::resolve(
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
        "SELECT {columns} FROM {FROM} WHERE {scope} {filter} AND {visible} AND {MATCHES} ORDER BY q.answer IS NOT NULL,CASE WHEN q.answer IS NULL THEN ori_instant({created}) END ASC NULLS LAST,CASE WHEN q.answer IS NULL THEN q.owner END,{ANSWERED_ORDER},q.owner LIMIT ?2 OFFSET ?3",
        created = created_at!(),
        columns = columns()
    );
    let mut q = db.prepare_cached(&sql)?;
    let mut rows = q.query(params![owner, limit + 1, offset, args["text"].as_str()])?;
    let mut items = Vec::new();
    let mut budget = paging::PageBudget::new(limit as usize, paging::PAGE_BYTES);
    let mut next = Value::Null;
    while let Some(row) = rows.next()? {
        let item = preview(db, project, row, scoped_history)?;
        let len = serde_json::to_vec(&item)?.len() + 1;
        if !budget.admit(items.len(), len) {
            next = paging::next_cursor(
                db,
                project,
                "task_decisions",
                args,
                generation,
                offset + items.len() as u64,
            )?;
            break;
        }
        items.push(item);
    }
    Ok(paging::project_page(project, generation, items, next))
}
