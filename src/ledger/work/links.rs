use super::*;
use crate::ledger::paging;
use std::collections::HashSet;

pub(super) fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE task_links(
            source INTEGER NOT NULL REFERENCES work_nodes(id) ON DELETE CASCADE,
            target INTEGER NOT NULL REFERENCES work_nodes(id) ON DELETE CASCADE,
            relation TEXT NOT NULL CHECK(relation IN ('duplicate','block','relate')),
            CHECK(source<>target AND (relation<>'relate' OR source<target)),
            PRIMARY KEY(source,target,relation)) WITHOUT ROWID;
        CREATE INDEX task_links_target ON task_links(target,source,relation);",
    )?;
    Ok(())
}

fn triple(source: &str, target: &str, relation: &str) -> Value {
    json!({"source":source, "target":target, "relation":relation})
}

pub(super) fn mutate(db: &Connection, project: &str, tool: &str, args: &Value) -> Result<Value> {
    let id = req(args, "task")?;
    let owner = owners::resolve(db, id)?;
    active(db, owner)?;
    if args.get("if_revision").is_some() {
        let current = db.query_row(
            "SELECT revision FROM work_nodes WHERE id=?",
            [owner],
            |row| row.get(0),
        )?;
        check_task_rev(db, owner, args["if_revision"].as_i64(), current)?;
    }
    let author = Author::read(&args["author"])?;
    let relation = req(args, "relation")?;
    ensure!(
        crate::vocabulary::RELATIONS.contains(&relation),
        "invalid_argument: unknown task link type"
    );
    let targets = args["targets"]
        .as_array()
        .context("invalid_argument: expected task targets")?;
    ensure!(
        !targets.is_empty(),
        "invalid_argument: at least one target required"
    );
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    let sql = if tool == "task_link" {
        "INSERT INTO task_links VALUES(?1,?2,?3) ON CONFLICT(source,target,relation) DO NOTHING"
    } else {
        "DELETE FROM task_links WHERE source=?1 AND target=?2 AND relation=?3"
    };
    let mut change = db.prepare_cached(sql)?;
    for target in targets {
        let other = target
            .as_str()
            .context("invalid_argument: expected target task ID")?;
        ensure!(
            other != id,
            "invalid_argument: a task cannot link to itself"
        );
        if seen.insert(other) {
            let target = owners::resolve(db, other)?;
            active(db, target)?;
            let (from, to, item) = if relation == "relate" && owner > target {
                (target, owner, triple(other, id, relation))
            } else {
                (owner, target, triple(id, other, relation))
            };
            if change.execute(params![from, to, relation])? != 0 {
                db.prepare_cached("UPDATE work_nodes SET revision=?1 WHERE id IN (?2,?3)")?
                    .execute(params![revision(db)?, owner, target])?;
                let audit = json!({"type":tool,"project":project,"link":item});
                event(db, owner, &author, &audit, None)?;
                event(db, target, &author, &audit, None)?;
            }
            items.push(item);
        }
    }
    let mut result = json!({"items":[]});
    result["items"] = Value::Array(items);
    Ok(result)
}

pub(super) fn list(db: &Connection, project: &str, args: &Value) -> Result<Value> {
    const ENVELOPE_BYTES: usize = 256;
    let owner = owners::resolve(db, req(args, "task")?)?;
    let paging::Page {
        limit,
        offset,
        generation,
    } = paging::page(db, project, "task_links", args)?;
    let mut q = db.prepare_cached(
        "WITH edges AS (
            SELECT *,target AS peer FROM task_links WHERE source=?1
            UNION ALL SELECT *,source AS peer FROM task_links WHERE target=?1
            ORDER BY source,target,relation LIMIT ?2 OFFSET ?3
        )
        SELECT e.source=?1,n.kind,e.relation,s.public_id,t.public_id,substr(json_extract(n.data,'$.title'),1,?4),
            n.current_status,json_extract(n.data,'$.disposition'),n.archived,
            CASE WHEN q.owner IS NOT NULL THEN CASE WHEN q.answer IS NULL THEN 'open' ELSE 'answered' END END,
            EXISTS(WITH RECURSIVE ancestors(id) AS (
                SELECT n.parent UNION ALL SELECT p.parent FROM ancestors a JOIN work_nodes p ON p.id=a.id)
                SELECT 1 FROM ancestors a JOIN work_nodes p ON p.id=a.id WHERE p.archived OR p.current_status='closed')
        FROM edges e JOIN task_ids s ON s.owner=e.source JOIN task_ids t ON t.owner=e.target
        JOIN work_nodes n ON n.id=e.peer LEFT JOIN task_questions q ON q.owner=n.id
        ORDER BY e.source,e.target,e.relation",
    )?;
    let mut rows = q.query(params![
        owner,
        limit + 1,
        offset,
        crate::limits::PREVIEW_CHARS
    ])?;
    let mut items = Vec::new();
    let mut budget = paging::PageBudget::new(
        limit as usize,
        paging::PAGE_BYTES.saturating_sub(ENVELOPE_BYTES + serde_json::to_vec(project)?.len()),
    );
    let mut next = Value::Null;
    while let Some(row) = rows.next()? {
        let edge = triple(
            row.get_ref(3)?.as_str()?,
            row.get_ref(4)?.as_str()?,
            row.get_ref(2)?.as_str()?,
        );
        let peer = if row.get::<_, bool>(0)? {
            &edge["target"]
        } else {
            &edge["source"]
        };
        let item = json!({"edge":edge,"peer":{"id":peer,"type":row.get::<_,String>(1)?,
            "title":row.get::<_,String>(5)?,"status":row.get::<_,String>(6)?,
            "disposition":row.get::<_,Option<String>>(7)?,"archived":row.get::<_,bool>(8)?,
            "resolution":row.get::<_,Option<String>>(9)?,"ancestor_historical":row.get::<_,bool>(10)?}});
        let len = serde_json::to_vec(&item)?.len() + 1;
        if !budget.admit(items.len(), len) {
            next = paging::next_cursor(
                db,
                project,
                "task_links",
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

pub(super) fn crossing(db: &Connection) -> Result<Option<(String, String, String)>> {
    Ok(db.query_row("SELECT s.public_id,t.public_id,e.relation FROM (
            SELECT l.* FROM moving_nodes n CROSS JOIN task_links l ON l.source=n.id WHERE l.target NOT IN moving_nodes
            UNION ALL SELECT l.* FROM moving_nodes n CROSS JOIN task_links l ON l.target=n.id WHERE l.source NOT IN moving_nodes
        ) e JOIN task_ids s ON s.owner=e.source JOIN task_ids t ON t.owner=e.target LIMIT 1",
        [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()?)
}

pub(super) fn guard_move(db: &Connection) -> Result<()> {
    if let Some((source, target, relation)) = crossing(db)? {
        bail!("conflict: task link crosses transfer boundary: {source} {relation} {target}");
    }
    Ok(())
}

pub(super) fn transfer(db: &Connection) -> Result<()> {
    db.execute("INSERT INTO task_links(source,target,relation)
            SELECT CASE WHEN l.relation='relate' THEN min(s.new,t.new) ELSE s.new END,
                   CASE WHEN l.relation='relate' THEN max(s.new,t.new) ELSE t.new END,l.relation
            FROM nodes s CROSS JOIN prior.task_links l ON l.source=s.old JOIN nodes t ON t.old=l.target", [])?;
    Ok(())
}
