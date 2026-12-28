use super::*;
use crate::error::Refusal;
use std::collections::HashSet;

fn targets(args: &Value) -> Result<&[Value]> {
    let items = args["items"]
        .as_array()
        .filter(|items| !items.is_empty())
        .context("invalid_argument: select at least one task")?;
    let mut seen = HashSet::new();
    for item in items {
        let task = req(item, "task")?;
        ensure!(seen.insert(task), "invalid_argument: duplicate task {task}");
        ensure!(
            item["if_revision"].is_i64(),
            "invalid_argument: supply if_revision for {task}"
        );
    }
    Ok(items)
}

pub(in crate::ledger) fn update(db: &Connection, project: &str, args: &Value) -> Result<i64> {
    let items = targets(args)?;
    let mut patch = json!({"author":args["author"]});
    let fields = ["add_tags", "remove_tags", "assignee", "status"];
    ensure!(
        fields.iter().any(|field| args.get(*field).is_some()),
        "invalid_argument: supply add_tags, remove_tags, assignee or status"
    );
    for field in fields.into_iter().chain(["reason", "disposition"]) {
        if let Some(value) = args.get(field) {
            patch[field] = value.clone();
        }
    }
    for item in items {
        let owner = owners::resolve(db, req(item, "task")?)?;
        patch["task"] = item["task"].clone();
        patch["if_revision"] = item["if_revision"].clone();
        records::mutate(db, project, owner, "task_update", &patch, None)?;
    }
    Ok(items.len() as i64)
}

pub(in crate::ledger) fn select_deletion(
    db: &Connection,
    args: &Value,
    recursive: bool,
) -> Result<i64> {
    transfer::reset_selection(db)?;
    let mut lookup = db.prepare_cached("SELECT n.id,n.revision FROM task_ids i JOIN work_nodes n ON n.id=i.owner WHERE i.public_id=?")?;
    let mut insert = db.prepare_cached("INSERT INTO moving_nodes VALUES(?)")?;
    for item in targets(args)? {
        let task = req(item, "task")?;
        let (owner, revision) = lookup
            .query_row([task], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?
            .with_context(|| format!("not_found: task {task}"))?;
        check_task_rev(db, owner, item["if_revision"].as_i64(), revision)?;
        insert.execute([owner])?;
    }
    if recursive {
        db.execute_batch(
            "WITH RECURSIVE branch(id) AS (
                SELECT id FROM moving_nodes UNION SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id
             ) INSERT OR IGNORE INTO moving_nodes SELECT id FROM branch"
        )?;
    } else {
        let parent = db
            .query_row(
                "SELECT i.public_id FROM moving_nodes m JOIN task_ids i ON i.owner=m.id
             WHERE EXISTS(SELECT 1 FROM work_nodes n WHERE n.parent=m.id) LIMIT 1",
                [],
                |r| r.get::<_, String>(0),
            )
            .optional()?;
        if let Some(parent) = parent {
            bail!(
                "conflict: {parent} has children. Set recursive=true to delete the entire branch."
            );
        }
    }
    guard_deletion(db)?;
    Ok(db.query_row("SELECT count(*) FROM moving_nodes", [], |r| r.get(0))?)
}

fn guard_deletion(db: &Connection) -> Result<()> {
    let (pass, flow): (bool, bool) = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM work_passes WHERE active=1 AND (owner IN moving_nodes OR budget IN moving_nodes)),
                EXISTS(SELECT 1 FROM work_flows WHERE owner IN moving_nodes AND current=1 AND state<>'closed')",
        [], |r| Ok((r.get(0)?,r.get(1)?))
    )?;
    ensure!(!pass, Refusal::UNFINISHED_PASS);
    ensure!(!flow, Refusal::NONTERMINAL_FLOW);
    if let Some((source, target, relation)) = links::crossing(db)? {
        bail!("conflict: unlink {source} {relation} {target} or delete both tasks together");
    }
    let crossing: Option<(String, String)> = db.query_row(
        "SELECT o.public_id,t.public_id FROM moving_nodes n CROSS JOIN task_affected f ON f.target=n.id
         JOIN task_ids o ON o.owner=f.owner JOIN task_ids t ON t.owner=n.id WHERE f.owner NOT IN moving_nodes LIMIT 1",
        [], |r| Ok((r.get(0)?,r.get(1)?))
    ).optional()?;
    if let Some((owner, target)) = crossing {
        bail!(
            "conflict: {owner} affects {target}. Change the affected task or delete both tasks together."
        );
    }
    Ok(())
}
