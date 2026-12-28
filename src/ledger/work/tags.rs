use super::*;
use std::collections::BTreeSet;

pub(in crate::ledger) fn for_owner(db: &Connection, owner: i64) -> Result<Vec<String>> {
    Ok(db
        .prepare_cached("SELECT tag FROM task_tags WHERE owner=? ORDER BY tag")?
        .query_map([owner], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

pub(super) fn replace(db: &Connection, owner: i64, tags: &[String]) -> Result<()> {
    db.execute("DELETE FROM task_tags WHERE owner=?", [owner])?;
    let mut insert = db.prepare_cached("INSERT INTO task_tags(owner,tag) VALUES(?,?)")?;
    for tag in tags {
        insert.execute(params![owner, tag])?;
    }
    Ok(())
}

pub(super) fn apply_update(
    db: &Connection,
    owner: i64,
    args: &Value,
) -> Result<Option<(Vec<String>, Vec<String>)>> {
    use crate::vocabulary::{TagEdit, tag_edit};
    let Some(edit) = tag_edit(
        args.as_object()
            .context("invalid_argument: expected object")?,
    )?
    else {
        return Ok(None);
    };
    let before: BTreeSet<_> = for_owner(db, owner)?.into_iter().collect();
    let after: BTreeSet<_> = match edit {
        TagEdit::Replace(tags) => tags.into_iter().collect(),
        TagEdit::Modify { add, remove } => {
            let mut result = before.clone();
            for tag in remove {
                result.remove(&tag);
            }
            result.extend(add);
            crate::vocabulary::check_limit(result.len())?;
            result
        }
    };
    if before == after {
        return Ok(None);
    }
    let added = after.difference(&before).cloned().collect();
    let removed = before.difference(&after).cloned().collect();
    replace(db, owner, &after.into_iter().collect::<Vec<_>>())?;
    Ok(Some((added, removed)))
}

pub(in crate::ledger) fn counts(db: &Connection, args: &Value) -> Result<Vec<(String, i64)>> {
    let active = args["active_only"].as_bool();
    let archived = if args["view"] == "archived" {
        Some(true)
    } else {
        args["archived"].as_bool()
    };
    let current = args["view"] == "current"
        || active == Some(true)
        || (args.get("view").is_none() && active.is_none() && archived.is_none());
    let mut stmt = db.prepare(
        "SELECT tt.tag,count(*) cnt FROM task_tags tt JOIN work_nodes n ON n.id=tt.owner
        WHERE (NOT ?1 OR n.id IN (SELECT id FROM active_work_entries))
          AND (?2 IS NULL OR n.archived=?2) AND (NOT ?3 OR n.kind<>'decision')
        GROUP BY tt.tag ORDER BY cnt DESC,tt.tag ASC",
    )?;
    Ok(stmt
        .query_map(
            params![current, archived, args["exclude_decisions"] == true],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?
        .collect::<rusqlite::Result<_>>()?)
}
