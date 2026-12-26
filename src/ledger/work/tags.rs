use super::*;
use std::collections::BTreeSet;

const MAX_TAGS_PER_TASK: usize = 16;
const SCHEMA: &str = "CREATE TABLE task_tags(
    owner INTEGER NOT NULL REFERENCES work_nodes(id) ON DELETE CASCADE,
    tag TEXT NOT NULL CHECK(length(tag) BETWEEN 1 AND 48),
    PRIMARY KEY(owner, tag)) WITHOUT ROWID;
    CREATE INDEX task_tags_tag ON task_tags(tag, owner);";

pub(in crate::ledger) fn init(db: &Connection) -> Result<()> {
    db.execute_batch(SCHEMA)?;
    Ok(())
}

fn check_limit(count: usize) -> Result<()> {
    ensure!(
        count <= MAX_TAGS_PER_TASK,
        "invalid_argument: a task can have at most {MAX_TAGS_PER_TASK} tags"
    );
    Ok(())
}

pub(crate) fn normalize(values: &[String], enforce_limit: bool) -> Result<Vec<String>> {
    let tags = crate::vocabulary::normalize_tags(values)?;
    if enforce_limit {
        check_limit(tags.len())?;
    }
    Ok(tags)
}

pub(in crate::ledger) fn parse_arg(
    args: &Value,
    key: &str,
    enforce_limit: bool,
    reject_empty: bool,
) -> Result<Option<Vec<String>>> {
    let Some(value) = args.get(key) else {
        return Ok(None);
    };
    let values: Vec<String> = serde_json::from_value(value.clone())
        .with_context(|| format!("invalid_argument: expected {key} to be a list of strings"))?;
    ensure!(
        !reject_empty || !values.is_empty(),
        "invalid_argument: {key} must not be empty"
    );
    Ok(Some(normalize(&values, enforce_limit)?))
}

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
    let replacement = parse_arg(args, "tags", true, false)?;
    let add = parse_arg(args, "add_tags", true, true)?;
    let remove = parse_arg(args, "remove_tags", false, true)?;
    if replacement.is_none() && add.is_none() && remove.is_none() {
        return Ok(None);
    }
    let before: BTreeSet<_> = for_owner(db, owner)?.into_iter().collect();
    let after: BTreeSet<_> = if let Some(tags) = replacement {
        ensure!(
            add.is_none() && remove.is_none(),
            "invalid_argument: tags cannot be combined with add_tags or remove_tags"
        );
        tags.into_iter().collect()
    } else {
        let remove: BTreeSet<_> = remove.unwrap_or_default().into_iter().collect();
        let mut result: BTreeSet<_> = before.difference(&remove).cloned().collect();
        for tag in add.unwrap_or_default() {
            ensure!(
                !remove.contains(&tag),
                "invalid_argument: cannot both add and remove tag {tag}"
            );
            result.insert(tag);
        }
        check_limit(result.len())?;
        result
    };
    if before == after {
        return Ok(None);
    }
    let added = after.difference(&before).cloned().collect();
    let removed = before.difference(&after).cloned().collect();
    replace(db, owner, &after.into_iter().collect::<Vec<_>>())?;
    Ok(Some((added, removed)))
}

pub(in crate::ledger) fn validate_scope(args: &Value) -> Result<()> {
    if let Some(view) = args.get("view") {
        ensure!(
            matches!(view.as_str(), Some("current" | "all" | "archived")),
            "invalid_argument: expected current, all or archived"
        );
        ensure!(
            args.get("active_only").is_none() && args.get("archived").is_none(),
            "invalid_argument: view cannot be combined with active_only or archived"
        );
    }
    Ok(())
}

pub(in crate::ledger) fn counts(db: &Connection, args: &Value) -> Result<Vec<(String, i64)>> {
    validate_scope(args)?;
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
