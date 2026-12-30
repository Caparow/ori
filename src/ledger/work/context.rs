use super::*;
use crate::ledger::{
    continuations::{compact_header, output::context_page_bytes},
    paging::{self, PAGE_BYTES},
    timeline::{ACTION, VISIBLE_EVENT},
};
use crate::limits::PREVIEW_CHARS;
use rusqlite::Row;

const TOO_LARGE: &str = "invalid_argument: task context exceeds the page limit";
const SECTIONS: [&str; 5] = [
    "decisions",
    "blockers",
    "findings",
    "open_passes",
    "evidence",
];
// BLOB prefixes also preserve embedded NULs, which SQLite text substrings stop at.
const LOOKAHEAD: usize = (PREVIEW_CHARS + 1) * char::MAX.len_utf8();

fn preview(row: &Row<'_>, column: usize) -> Result<(Value, bool)> {
    let Some(bytes) = row.get_ref(column)?.as_blob_or_null()? else {
        return Ok((Value::Null, false));
    };
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(e) if bytes.len() == LOOKAHEAD && e.error_len().is_none() => {
            std::str::from_utf8(&bytes[..e.valid_up_to()])?
        }
        Err(e) => return Err(e.into()),
    };
    match text.char_indices().nth(PREVIEW_CHARS) {
        Some((end, _)) => Ok((text[..end].into(), true)),
        None => Ok((text.into(), false)),
    }
}

fn blocked_reason(db: &Connection, owner: i64, task: &mut Value) -> Result<()> {
    let mut statement = db.prepare_cached(
        "SELECT substr(CAST(description AS BLOB),1,?2),recorded_at FROM entry_status_history
         WHERE entry_id=?1 ORDER BY id DESC LIMIT 1",
    )?;
    let mut rows = statement.query(params![owner, LOOKAHEAD])?;
    let row = rows.next()?.context("missing blocked status history")?;
    let (reason, truncated) = preview(row, 0)?;
    task["reason"] = reason;
    task["reason_truncated"] = truncated.into();
    task["recorded_at"] = row.get::<_, Option<String>>(1)?.into();
    Ok(())
}

fn section(
    db: &Connection,
    sql: &str,
    args: impl rusqlite::Params,
    read: impl Fn(&Row<'_>) -> Result<Value>,
) -> Result<Value> {
    let mut statement = db.prepare_cached(sql)?;
    let mut rows = statement.query(args)?;
    let mut items = Vec::new();
    let mut bytes = 0;
    while let Some(row) = rows.next()? {
        let item = read(row)?;
        bytes += serde_json::to_vec(&item)?.len();
        items.push(item);
        if bytes > PAGE_BYTES && items.len() > 1 {
            break;
        }
    }
    Ok(Value::Array(items))
}

const DECISIONS: &str = "WITH RECURSIVE branch(id,archived,status,ancestor_historical) AS (
    SELECT id,archived,current_status,?5 FROM work_nodes WHERE id=?1
    UNION ALL SELECT n.id,n.archived,n.current_status,b.ancestor_historical OR b.archived OR b.status='closed'
    FROM branch b CROSS JOIN work_nodes n ON n.parent=b.id
), selected AS MATERIALIZED (
    SELECT q.owner,b.ancestor_historical,q.answer IS NOT NULL answered,
        q.answer IS NULL AND (b.archived OR b.ancestor_historical) historical_open
    FROM branch b CROSS JOIN task_questions q ON q.owner=b.id
    ORDER BY answered,historical_open,q.owner LIMIT ?2 OFFSET ?3
)
SELECT i.public_id,n.revision,substr(CAST(json_extract(n.data,'$.title') AS BLOB),1,?4),
    substr(CAST(q.answer AS BLOB),1,?4),n.current_status,n.archived,s.ancestor_historical
FROM selected s JOIN work_nodes n ON n.id=s.owner JOIN task_ids i ON i.owner=s.owner
JOIN task_questions q ON q.owner=s.owner ORDER BY s.answered,s.historical_open,s.owner";

fn decision(row: &Row<'_>) -> Result<Value> {
    let (title, title_truncated) = preview(row, 2)?;
    let (answer, answer_truncated) = preview(row, 3)?;
    let resolution = if answer.is_null() { "open" } else { "answered" };
    Ok(
        json!({"id":row.get::<_,String>(0)?,"revision":row.get::<_,i64>(1)?,
        "title":title,"title_truncated":title_truncated,"resolution":resolution,
        "answer":answer,"answer_truncated":answer_truncated,"status":row.get::<_,String>(4)?,
        "archived":row.get::<_,bool>(5)?,"ancestor_historical":row.get::<_,bool>(6)?}),
    )
}

fn blockers() -> String {
    format!("SELECT s.public_id,t.public_id,n.kind,n.current_status,
        substr(CAST(json_extract(n.data,'$.title') AS BLOB),1,?4),json_extract(n.data,'$.disposition'),
        CASE WHEN q.owner IS NOT NULL THEN CASE WHEN q.answer IS NULL THEN 'open' ELSE 'answered' END END
        FROM task_links l JOIN work_nodes n ON n.id=l.source JOIN task_ids s ON s.owner=l.source
        JOIN task_ids t ON t.owner=l.target LEFT JOIN task_questions q ON q.owner=l.source
        WHERE l.target=?1 AND l.relation='block' AND n.current_status<>'closed' AND {visible}
        ORDER BY l.source LIMIT ?2 OFFSET ?3", visible=decisions::VISIBLE)
}

fn blocker(row: &Row<'_>) -> Result<Value> {
    let (title, truncated) = preview(row, 4)?;
    let source: String = row.get(0)?;
    let edge = json!({"source":source,"target":row.get::<_,String>(1)?,"relation":"block"});
    let peer = json!({"id":source,"type":row.get::<_,String>(2)?,"status":row.get::<_,String>(3)?,
        "title":title,"disposition":row.get::<_,Option<String>>(5)?,"archived":false,
        "resolution":row.get::<_,Option<String>>(6)?,"ancestor_historical":false});
    Ok(json!({"link":{"edge":edge,"peer":peer},"title_truncated":truncated}))
}

fn findings() -> String {
    format!("WITH RECURSIVE branch(id) AS (
        SELECT n.id FROM work_nodes n WHERE n.id=?1 AND n.current_status<>'closed' AND {visible}
        UNION ALL SELECT c.id FROM branch b CROSS JOIN work_nodes c ON c.parent=b.id
            WHERE c.archived=0 AND c.current_status<>'closed'
    ), targets(owner,target) AS (
        SELECT f.owner,b.id FROM branch b CROSS JOIN task_affected f ON f.target=b.id
        UNION ALL SELECT c.id,b.id FROM branch b CROSS JOIN work_nodes c ON c.parent=b.id
            WHERE c.kind IN ('defect','backlog_item') AND NOT EXISTS(SELECT 1 FROM task_affected WHERE owner=c.id)
    ), selected AS MATERIALIZED (
        SELECT t.owner,t.target FROM targets t JOIN work_nodes n ON n.id=t.owner
        WHERE n.kind IN ('defect','backlog_item') AND n.current_status<>'closed'
            AND json_extract(n.data,'$.finding.status') IS NOT 'Closed' AND {visible}
        ORDER BY t.owner LIMIT ?2 OFFSET ?3
    )
    SELECT i.public_id,n.revision,substr(CAST(json_extract(n.data,'$.title') AS BLOB),1,?4),
        t.public_id,json_extract(n.data,'$.finding.kind'),n.current_status,
        json_extract(n.data,'$.finding.status'),json_extract(n.data,'$.finding.severity'),
        json_extract(n.data,'$.finding.blocking')
    FROM selected s JOIN work_nodes n ON n.id=s.owner JOIN task_ids i ON i.owner=s.owner
    JOIN task_ids t ON t.owner=s.target ORDER BY s.owner", visible=decisions::VISIBLE)
}

fn finding(row: &Row<'_>) -> Result<Value> {
    let (title, truncated) = preview(row, 2)?;
    Ok(
        json!({"id":row.get::<_,String>(0)?,"revision":row.get::<_,i64>(1)?,
        "title":title,"title_truncated":truncated,"affected":row.get::<_,String>(3)?,
        "finding_kind":row.get::<_,String>(4)?,"status":row.get::<_,String>(5)?,
        "finding_status":row.get::<_,Option<String>>(6)?,"severity":row.get::<_,Option<String>>(7)?,
        "blocking":row.get::<_,Option<bool>>(8)?}),
    )
}

const PASSES: &str =
    "SELECT round,substr(CAST(key AS BLOB),1,?4),substr(CAST(assignment AS BLOB),1,?4)
    FROM work_passes WHERE budget=?5 AND owner=?1 AND active=1 ORDER BY round LIMIT ?2 OFFSET ?3";

fn pass(row: &Row<'_>) -> Result<Value> {
    let (key, key_truncated) = preview(row, 1)?;
    let (assignment, assignment_truncated) = preview(row, 2)?;
    Ok(
        json!({"round":row.get::<_,i64>(0)?,"key":key,"key_truncated":key_truncated,
        "assignment":assignment,"assignment_truncated":assignment_truncated}),
    )
}

fn evidence() -> String {
    let changed = |field: &str| {
        format!(
            "(json_type(e.event,'$.timeline_fields') IS NULL OR EXISTS(
        SELECT 1 FROM json_each(e.event,'$.timeline_fields') WHERE value='{field}'))"
        )
    };
    let proof = changed("evidence");
    let working = changed("working_revision");
    format!("WITH selected AS MATERIALIZED (
        SELECT e.id FROM work_events e WHERE e.owner=?1 AND {VISIBLE_EVENT} AND (
            json_extract(e.event,'$.type') IN ('note','log') OR json_type(e.event,'$.review') IN ('object','null')
            OR json_type(e.event,'$.artifact')='object' OR EXISTS(SELECT 1 FROM moved_event_pins WHERE event=e.id)
            OR json_type(e.event,'$.evidence')='text' OR (json_type(e.event,'$.patch.evidence')='text' AND {proof}))
        UNION ALL SELECT e.id FROM work_events e WHERE ?1<>?5 AND e.owner=?5 AND {VISIBLE_EVENT}
            AND json_extract(e.event,'$.type')='log'
        ORDER BY id DESC LIMIT ?2 OFFSET ?3
    ), facts AS (
        SELECT e.id,json_extract(e.event,'$.type') kind,
            coalesce(json_extract(e.event,'$.previous_status'),h.previous_status) old,
            coalesce(json_extract(e.event,'$.new_status'),h.new_status) new,
            coalesce(json_extract(e.event,'$.recorded_at'),h.recorded_at) recorded_at
        FROM selected s JOIN work_events e ON e.id=s.id LEFT JOIN entry_status_history h ON h.source_event=e.id
    )
    SELECT i.public_id,json_extract(e.event,'$.timeline_id'),{ACTION},f.recorded_at,json_extract(e.event,'$.revision'),
        CASE WHEN m.event IS NOT NULL THEN substr(m.text,1,?4)
            ELSE substr(CAST(json_extract(e.event,'$.note.text') AS BLOB),1,?4) END,
        substr(CAST(coalesce(json_extract(e.event,'$.evidence'),
            CASE WHEN {proof} THEN json_extract(e.event,'$.patch.evidence') END) AS BLOB),1,?4),
        substr(CAST(CASE WHEN p.event IS NOT NULL THEN json_extract(p.pin,'$.name')
            ELSE json_extract(e.event,'$.artifact.name') END AS BLOB),1,?4),
        substr(CAST(coalesce(json_extract(e.event,'$.working_revision'),
            CASE WHEN {working} THEN json_extract(e.event,'$.patch.working_revision') END) AS BLOB),1,?4),
        substr(CAST(json_extract(e.event,'$.review.lens') AS BLOB),1,?4),
        substr(CAST(json_extract(e.event,'$.review.revision_reviewed') AS BLOB),1,?4),
        substr(CAST(json_extract(e.event,'$.review.verdict') AS BLOB),1,?4)
    FROM facts f JOIN work_events e ON e.id=f.id JOIN task_ids i ON i.owner=e.owner
    LEFT JOIN moved_event_pins p ON p.event=e.id LEFT JOIN task_log_messages m ON m.event=e.id
    ORDER BY f.id DESC")
}

const EVIDENCE_FIELDS: [&str; 7] = [
    "text",
    "evidence",
    "artifact_name",
    "working_revision",
    "lens",
    "revision_reviewed",
    "verdict",
];

fn event_preview(row: &Row<'_>) -> Result<Value> {
    let mut event = json!({"task_id":row.get::<_,String>(0)?,"event_id":row.get::<_,String>(1)?,
        "type":row.get::<_,String>(2)?,"recorded_at":row.get::<_,Option<String>>(3)?,
        "revision":row.get::<_,Option<i64>>(4)?});
    let mut truncated = false;
    for (index, key) in EVIDENCE_FIELDS.iter().enumerate() {
        let (value, cut) = preview(row, index + 5)?;
        event[*key] = value;
        truncated |= cut;
    }
    event["truncated"] = truncated.into();
    Ok(event)
}

fn drop_group(page: &mut Value, count: usize) -> Result<usize> {
    let mut bytes = 0;
    for name in SECTIONS {
        let items = page[name].as_array_mut().unwrap();
        if items.len() == count {
            bytes += serde_json::to_vec(&items.pop().unwrap())?.len() + usize::from(count > 1);
        }
    }
    Ok(bytes)
}

fn compact(page: &mut Value, project: &str, owner: i64) -> Result<()> {
    let limit = records::PREVIEW_CHARS;
    compact_header(
        project,
        owner,
        &mut page["task"],
        "task",
        &[
            "/title",
            "/desc",
            "/requirements",
            "/acceptance",
            "/assignee",
            "/next",
            "/working_revision",
            "/lens",
            "/revision_reviewed",
        ],
        limit,
    )?;
    compact_header(
        project,
        owner,
        &mut page["flow"],
        "flow",
        &[
            "/checkpoint",
            "/next",
            "/outcome",
            "/wait/key",
            "/wait/reason",
        ],
        limit,
    )?;
    fn shorten(row: &mut Value, path: &str, flag: &str, limit: usize) {
        if let Some(Value::String(text)) = row.pointer_mut(path)
            && text.len() > limit
        {
            text.truncate(text.floor_char_boundary(limit));
            row[flag] = true.into();
        }
    }
    shorten(&mut page["task"], "/reason", "reason_truncated", limit);
    for (name, path, flag) in [
        ("decisions", "/title", "title_truncated"),
        ("decisions", "/answer", "answer_truncated"),
        ("blockers", "/link/peer/title", "title_truncated"),
        ("findings", "/title", "title_truncated"),
        ("open_passes", "/key", "key_truncated"),
        ("open_passes", "/assignment", "assignment_truncated"),
    ] {
        if let Some(row) = page[name].get_mut(0) {
            shorten(row, path, flag, limit);
        }
    }
    if let Some(row) = page["evidence"].get_mut(0) {
        for key in EVIDENCE_FIELDS {
            shorten(row, &format!("/{key}"), "truncated", limit);
        }
    }
    Ok(())
}

pub(super) fn read(db: &Connection, project: &str, args: &Value) -> Result<Value> {
    let task = req(args, "task")?;
    let owner = owners::resolve(db, task)?;
    ensure!(task.len() < PAGE_BYTES, TOO_LARGE);
    let root = top(db, owner)?;
    let paging::Page {
        limit,
        offset,
        generation,
    } = paging::page(db, project, "task_context", args)?;
    ensure!(
        offset <= i64::MAX as u64,
        "cursor_invalid: invalid context offset"
    );
    let limit = if args["limit"].is_null() {
        records::PREVIEW_ITEMS
    } else {
        limit as usize
    };
    let (mut header, ancestor_historical) = tasks::context_header(db, project, owner, root)?;
    header["reason_truncated"] = false.into();
    if header["status"] == "blocked" {
        blocked_reason(db, owner, &mut header)?;
    }
    let mut page = json!({"generation":generation,"next_cursor":null,
        "history_cursor":records::history_start(db, project, task, generation)?});
    page["task"] = header;
    page["flow"] = flow::context_header(db, project, owner, task)?;
    let scope = params![owner, limit + 1, offset, LOOKAHEAD];
    let with_root = params![owner, limit + 1, offset, LOOKAHEAD, root];
    let questions = params![owner, limit + 1, offset, LOOKAHEAD, ancestor_historical];
    page["decisions"] = section(db, DECISIONS, questions, decision)?;
    page["blockers"] = section(db, &blockers(), scope, blocker)?;
    page["findings"] = section(db, &findings(), scope, finding)?;
    page["open_passes"] = section(db, PASSES, with_root, pass)?;
    page["evidence"] = section(db, &evidence(), with_root, event_preview)?;

    let available = SECTIONS
        .iter()
        .map(|&key| page[key].as_array().unwrap().len())
        .max()
        .unwrap();
    let mut count = available.min(limit);
    if count < available {
        drop_group(&mut page, available)?;
    }
    loop {
        if count < available {
            page["next_cursor"] = paging::next_cursor(
                db,
                project,
                "task_context",
                args,
                generation,
                offset + count as u64,
            )?;
        }
        let mut excess = context_page_bytes(project, &page)?.saturating_sub(PAGE_BYTES);
        if excess == 0 {
            break;
        }
        if count <= 1 {
            compact(&mut page, project, owner)?;
            ensure!(context_page_bytes(project, &page)? <= PAGE_BYTES, TOO_LARGE);
            break;
        }
        // Drop whole groups, then charge the new cursor before accepting the page.
        while excess != 0 && count > 1 {
            excess = excess.saturating_sub(drop_group(&mut page, count)?);
            count -= 1;
        }
    }
    Ok(page)
}
