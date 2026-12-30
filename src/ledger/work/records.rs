use super::*;
use crate::ledger::{
    continuations::{
        EXCERPT, bounded_as, excerpt, field_scope, flatten_review, flatten_review_summary,
    },
    paging,
    receipts::log_reply,
};
use crate::limits::TASK_LIMIT_MAX;
use crate::vocabulary::{REVIEW_FIELDS, REVIEW_TEXT_CHARS, REVIEW_VERDICTS};

pub(in crate::ledger) fn severity(data: &str) -> String {
    format!("json_extract({data},'$.finding.severity')")
}

/// Two integer columns: closed children and all children, excluding archived ones and decisions.
pub(in crate::ledger) fn child_progress(owner: &str) -> String {
    include_str!("child_progress.sql")
        .trim()
        .replace("{owner}", owner)
}

/// The task detail query: the select list, the child-progress columns, then the FROM clause.
pub(in crate::ledger) static DETAIL_SQL: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| {
        [
            include_str!("detail_select.sql"),
            &child_progress("?1"),
            include_str!("detail_from.sql"),
        ]
        .join("\n")
    });

const PAGE: usize = 64;
pub(super) const PREVIEW_ITEMS: usize = 3;
pub(super) const PREVIEW_CHARS: usize = 120;
const LISTED_BLOCKS: usize = 3;
/// Number of columns `summary_columns` selects and `read_summary_columns` reads, in that order.
pub(in crate::ledger) const SUMMARY_COLUMNS: usize = 11;
/// Position of the first summary column in the `list` query.
const FIRST_SUMMARY_COLUMN: usize = 13;

pub(in crate::ledger) const CURRENT_FLOW_JOIN: &str =
    "LEFT JOIN work_flows f ON f.owner=n.id AND f.current=1";
pub(in crate::ledger) const FLOW_COLUMNS: [&str; 2] =
    ["f.state", "json_extract(f.data,'$.wait.key')"];

pub(in crate::ledger) fn summary_columns(node: &str) -> String {
    let [state, key] = FLOW_COLUMNS;
    let affected = owners::affected_sql(&format!("{node}.id"));
    format!(
        "json_extract({node}.data,'$.finding.kind'),json_extract({node}.data,'$.finding.blocking'),
        ({affected}),substr(json_extract({node}.data,'$.assignee'),1,512),
        (SELECT json_group_array(public_id) FROM (SELECT t.public_id FROM task_links l JOIN task_ids t ON t.owner=l.target
            WHERE l.source={node}.id AND l.relation='block' ORDER BY l.target LIMIT {LISTED_BLOCKS})),
        (SELECT count(*) FROM task_links WHERE source={node}.id AND relation='block'),
        json_extract({node}.data,'$.disposition'),{state},{key},
        (SELECT json_group_array(tag ORDER BY tag) FROM task_tags WHERE owner={node}.id),json_extract({node}.data,'$.review')"
    )
}
pub(in crate::ledger) fn read_summary_columns(
    r: &rusqlite::Row<'_>,
    first: usize,
    item: &mut Value,
) -> Result<()> {
    ensure!(
        r.as_ref().column_count() >= first + SUMMARY_COLUMNS,
        "summary columns missing from the row"
    );
    item["finding_kind"] = r.get::<_, Option<String>>(first)?.into();
    item["blocking"] = r.get::<_, Option<bool>>(first + 1)?.into();
    item["affected"] = r.get::<_, Option<String>>(first + 2)?.into();
    item["assignee"] = r.get::<_, Option<String>>(first + 3)?.into();
    item["blocks"] = serde_json::from_str(&r.get::<_, String>(first + 4)?)?;
    item["blocks_count"] = r.get::<_, i64>(first + 5)?.into();
    item["disposition"] = r.get::<_, Option<String>>(first + 6)?.into();
    item["flow_state"] = r.get::<_, Option<String>>(first + 7)?.into();
    item["wait_key"] = r.get::<_, Option<String>>(first + 8)?.into();
    item["tags"] = serde_json::from_str(r.get_ref(first + 9)?.as_str()?)?;
    if let Some(raw) = r.get::<_, Option<String>>(first + 10)? {
        item["review"] = serde_json::from_str(&raw)?;
        flatten_review_summary(item);
    }
    Ok(())
}
/// Ancestors of ?1, nearest first, with titles cut to ?2 characters.
const ANCESTORS: &str = "WITH RECURSIVE a(id,depth) AS (
        SELECT parent,1 FROM work_nodes WHERE id=?1 AND parent<>0
        UNION ALL SELECT n.parent,a.depth+1 FROM a JOIN work_nodes n ON n.id=a.id WHERE n.parent<>0)
    SELECT t.public_id,substr(json_extract(n.data,'$.title'),1,?2)
    FROM a JOIN work_nodes n ON n.id=a.id JOIN task_ids t ON t.owner=a.id ORDER BY a.depth";
const LISTED_ANCESTORS: usize = 16;

/// ID and title of the top-level task above `owner`, or of `owner` itself at the top level.
fn task_root(db: &Connection, owner: i64) -> Result<Value> {
    Ok(db
        .prepare_cached(
            "SELECT t.public_id,substr(json_extract(n.data,'$.title'),1,512)
            FROM work_nodes n JOIN task_ids t ON t.owner=n.id WHERE n.id=?",
        )?
        .query_row([top(db, owner)?], |r| {
            Ok(json!({"id":r.get::<_,String>(0)?,"title":r.get::<_,String>(1)?}))
        })?)
}

/// Adds the reason and time of the latest status change and the ancestor path.
pub(in crate::ledger) fn blocked_context(
    db: &Connection,
    owner: i64,
    row: &mut Value,
) -> Result<()> {
    let (reason, recorded_at) = db
        .prepare_cached(
            "SELECT substr(description,1,512),recorded_at FROM entry_status_history
            WHERE entry_id=? ORDER BY id DESC LIMIT 1",
        )?
        .query_row([owner], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, Option<String>>(1)?,
            ))
        })?;
    row["reason"] = reason.into();
    row["recorded_at"] = recorded_at.into();
    attach_ancestors(db, owner, row)
}

/// Sets `ancestors` (root first, at most the 16 nearest) and `ancestors_omitted`.
pub(in crate::ledger) fn attach_ancestors(
    db: &Connection,
    owner: i64,
    item: &mut Value,
) -> Result<()> {
    let (nearest, omitted) = ancestors(db, owner)?;
    item["ancestors"] = json!(nearest);
    item["ancestors_omitted"] = omitted.into();
    Ok(())
}

pub(in crate::ledger) fn ancestors(
    db: &Connection,
    owner: i64,
) -> Result<(Vec<crate::records::TaskRef>, usize)> {
    let mut nearest = db
        .prepare_cached(ANCESTORS)?
        .query_map(params![owner, PREVIEW_CHARS + 1], |r| {
            Ok(crate::records::TaskRef {
                id: r.get(0)?,
                title: preview_text(&r.get::<_, String>(1)?),
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let omitted = nearest.len().saturating_sub(LISTED_ANCESTORS);
    nearest.truncate(LISTED_ANCESTORS);
    nearest.reverse();
    Ok((nearest, omitted))
}

pub(super) fn preview_text(value: &str) -> String {
    let mut chars = value.chars();
    let mut text: String = chars.by_ref().take(PREVIEW_CHARS).collect();
    if chars.next().is_some() {
        text.push('…');
    }
    text
}
struct TaskPage<'a> {
    limit: usize,
    generation: i64,
    scope: String,
    cursor: Option<&'a Value>,
}

fn page<'a>(
    db: &Connection,
    project: &str,
    tool: &str,
    args: &'a Value,
    stale: &str,
) -> Result<TaskPage<'a>> {
    let limit = args["limit"].as_u64().unwrap_or(PAGE as u64);
    ensure!(
        limit > 0 && limit <= TASK_LIMIT_MAX,
        "invalid_argument: limit must be 1–{TASK_LIMIT_MAX}"
    );
    let generation = crate::ledger::database::project_generation(db)?;
    let scope = paging::page_scope(db, project, tool, args)?;
    let cursor = args.get("cursor").filter(|cursor| !cursor.is_null());
    if let Some(c) = cursor {
        ensure!(
            c["generation"].is_i64() && c["scope"].is_string(),
            "cursor_invalid: invalid task cursor"
        );
        ensure!(
            c["generation"] == generation && c["scope"] == scope,
            "cursor_stale: {stale}"
        );
    }
    Ok(TaskPage {
        limit: limit as usize,
        generation,
        scope,
        cursor,
    })
}
const STATUS_HISTORY: &str = "SELECT h.id,coalesce(e.address,n.origin),json_object(
    'type','status','previous_status',h.previous_status,'new_status',h.new_status,
    'description',h.description,'recorded_at',h.recorded_at,
    'previous_disposition',json_extract(e.event,'$.previous_disposition'),
    'patch',CASE WHEN json_extract(e.event,'$.patch.disposition') IS NOT NULL
        THEN json_object('disposition',json_extract(e.event,'$.patch.disposition')) END)
    FROM entry_status_history h JOIN work_nodes n ON n.id=h.entry_id
    LEFT JOIN work_events e ON e.id=h.source_event WHERE h.entry_id=?1";

fn summary_source(db: &Connection, id: i64) -> Result<Value> {
    let sql = format!(
        "SELECT n.revision,json_extract(n.data,'$.title'),{} FROM work_nodes n {CURRENT_FLOW_JOIN} WHERE n.id=?",
        summary_columns("n")
    );
    let mut statement = db.prepare_cached(&sql)?;
    let mut rows = statement.query([id])?;
    let row = rows.next()?.context("cursor_stale: summary unavailable")?;
    let mut item = json!({"revision":row.get::<_,i64>(0)?, "title":row.get::<_,String>(1)?});
    read_summary_columns(row, 2, &mut item)?;
    Ok(item)
}

#[derive(serde::Deserialize)]
struct FieldCursor<'a> {
    source: &'a str,
    revision: i64,
    field: &'a str,
    encoding: Option<&'a str>,
    offset: u64,
    total: u64,
    digest: &'a str,
    scope: &'a str,
    limit: Option<u64>,
}

pub(super) fn part(
    db: &Connection,
    project: &str,
    id: i64,
    args: &Value,
    record: impl FnOnce() -> Result<Value>,
) -> Result<Value> {
    use crate::limits::READ_LIMIT_MAX;
    use serde::Deserialize;
    let c = &args["cursor"];
    ensure!(c.is_object(), "cursor_invalid: invalid field continuation");
    let cursor =
        FieldCursor::deserialize(c).context("cursor_invalid: invalid field continuation")?;
    ensure!(
        cursor.offset <= cursor.total
            && matches!(
                cursor.source,
                "task" | "summary" | "event" | "status" | "flow"
            )
            && (cursor.limit.is_some() || c.get("limit").is_none())
            && cursor.encoding.is_none_or(|e| e == "json")
            && cursor
                .limit
                .is_none_or(|n| (1..=READ_LIMIT_MAX).contains(&n)),
        "cursor_invalid: invalid field continuation"
    );
    ensure!(
        cursor.scope == field_scope(project, id, c),
        "cursor_stale: field continuation belongs to another project, owner or field"
    );
    let rev = cursor.revision;
    let source = match cursor.source {
        "task" | "summary" => {
            let record = if cursor.source == "summary" {
                summary_source(db, id)?
            } else {
                record()?
            };
            ensure!(
                record["revision"] == rev,
                "cursor_stale: task changed; read task_show to get a fresh continuation"
            );
            record
        }
        "event" | "status" => {
            let query = if cursor.source == "status" {
                format!("{STATUS_HISTORY} AND h.id=?2")
            } else {
                "SELECT id,address,event FROM task_event_content WHERE owner=? AND id=?".into()
            };
            let (address, raw): (String, String) = db
                .query_row(&query, params![id, rev], |r| Ok((r.get(1)?, r.get(2)?)))
                .optional()?
                .context("cursor_stale: historical event unavailable")?;
            history_event(rev, &address, &raw)?
        }
        "flow" => flow::part_source(db, id, rev)?,
        _ => bail!("cursor_invalid: invalid cursor source"),
    };
    let field = cursor.field;
    let value = if field.is_empty()
        && matches!(cursor.source, "event" | "status")
        && cursor.encoding == Some("json")
    {
        Some(&source)
    } else if field.starts_with('/') {
        source.pointer(field)
    } else {
        source.get(field)
    }
    .filter(|value| !value.is_null())
    .context("cursor_stale: field unavailable")?;
    let serialized;
    let text = if cursor.encoding == Some("json") {
        serialized = serde_json::to_string(value)?;
        serialized.as_str()
    } else {
        value
            .as_str()
            .context("invalid_argument: expected text field")?
    };
    ensure!(
        cursor.total == text.len() as u64 && cursor.digest == crate::records::digest(text),
        "cursor_stale: field content changed"
    );
    let offset = args["offset"].as_u64().unwrap_or(cursor.offset);
    let limit = args["limit"]
        .as_u64()
        .or(cursor.limit)
        .unwrap_or(EXCERPT as u64);
    ensure!(
        (1..=READ_LIMIT_MAX).contains(&limit),
        "invalid_argument: limit must be 1–{READ_LIMIT_MAX}"
    );
    let (s, next) = excerpt(text, offset as usize, limit as usize)?;
    let mut cursor = c.clone();
    if args.get("limit").is_some() {
        cursor["limit"] = limit.into();
    }
    cursor["offset"] = next.into();
    Ok(
        json!({"text":s,"eof":next==text.len(),"next_cursor":if next==text.len(){Value::Null}else{cursor}}),
    )
}
pub(in crate::ledger) fn text_matches(
    args: &serde_json::Map<String, Value>,
    active_entries: &str,
) -> String {
    let kind = if args.get("exclude_decisions") == Some(&Value::Bool(true)) {
        "kind<>'decision' AND "
    } else {
        ""
    };
    let visibility = if args.get("active") == Some(&Value::Bool(true))
        || args.get("attention").is_some_and(Value::is_string)
        || matches!(
            args.get("view").and_then(Value::as_str),
            Some("current" | "findings")
        ) {
        format!("id IN (SELECT id FROM {active_entries}) AND")
    } else {
        String::new()
    };
    format!("text_hits(id) AS MATERIALIZED (
        SELECT id FROM work_nodes WHERE {kind}{visibility} (
            instr(ori_fold((SELECT public_id FROM task_ids WHERE owner=work_nodes.id)),?3)>0
            OR instr(ori_fold(json_extract(data,'$.title')),?3)>0
            OR instr(ori_fold(coalesce(json_extract(data,'$.desc'),'')),?3)>0
            OR EXISTS(SELECT 1 FROM task_tags tt WHERE tt.owner=work_nodes.id AND instr('#'||tt.tag,?3)>0)
            OR EXISTS(SELECT 1 FROM json_each(data,'$.notes') WHERE instr(ori_fold(json_extract(value,'$.text')),?3)>0)
            OR EXISTS(SELECT 1 FROM json_each(data,'$.requirements') WHERE instr(ori_fold(value),?3)>0))
    ), text_tree(id) AS (
        SELECT id FROM text_hits
        UNION SELECT p.parent FROM text_tree a JOIN work_nodes p ON p.id=a.id WHERE p.parent<>0)")
}

pub(in crate::ledger) fn no_waiting_flow(node: &str) -> String {
    format!(
        "NOT EXISTS(SELECT 1 FROM work_flows WHERE owner={node}.id AND current=1 AND state='waiting')"
    )
}

pub(in crate::ledger) fn task_filters(
    node: &str,
    status: &str,
    active: &str,
    [state, kind, view, flow, tags, count, words]: [&str; 7],
) -> String {
    format!("({state} IS NULL OR {status}={state})
        AND ({kind} IS NULL OR {node}.kind={kind})
        AND ({view} IS NULL OR {view}='all' OR ({view}='archived' AND {node}.archived=1)
             OR (({active}) AND ({view}='current' OR ({view}='findings' AND {node}.kind IN ('defect','backlog_item')))))
        AND ({flow} IS NULL OR EXISTS(SELECT 1 FROM work_flows f WHERE f.owner={node}.id AND f.current=1 AND f.state={flow}))
        AND ({tags} IS NULL OR (SELECT count(*) FROM task_tags tt WHERE tt.owner={node}.id AND tt.tag IN (SELECT value FROM json_each({tags})))={count})
        AND ({words} IS NULL OR NOT EXISTS (
            SELECT 1 FROM json_each({words}) word
            WHERE instr(ori_fold(json_extract({node}.data,'$.title')),word.value)=0
              AND instr(ori_fold((SELECT public_id FROM task_ids WHERE owner={node}.id)),word.value)=0))")
}

pub(super) fn list(db: &Connection, project: &str, args: &Value, root: i64) -> Result<Value> {
    let context = args["tree_context"] == true;
    let direct = args["children"] == true || args["root"] == true || args.get("parent").is_some();
    let TaskPage {
        limit,
        generation: gen_id,
        scope,
        cursor,
    } = page(
        db,
        project,
        "task_list/task_order_v1",
        args,
        "project or filters changed",
    )?;
    let exclude_decisions = args["exclude_decisions"] == true;
    let tags = args["tag"].as_array();
    let after = match cursor {
        Some(c) => c["sort"]
            .as_str()
            .filter(|key| !key.is_empty())
            .context("cursor_invalid: invalid task position")?,
        None => "",
    };
    let projection;
    let (cte, sort_key, source, scope_filter, order) = match (direct, root) {
        _ if exclude_decisions => {
            projection = super::super::task_order::projection(root != 0, direct);
            (
                projection.as_str(),
                "t.sort",
                "projected t JOIN work_nodes n ON n.id=t.id",
                if direct {
                    "t.first_level AND NOT t.boundary AND t.sort>?6"
                } else {
                    "t.sort>?6"
                },
                "t.sort",
            )
        }
        (true, 0) => (
            "",
            "r.sort_key",
            "ordered_roots r JOIN work_nodes n ON n.id=r.id",
            "r.sort_key>?6",
            "r.sort_key",
        ),
        (true, _) => (
            "",
            "printf('%020d:%020d/',n.ordinal,n.id)",
            "work_nodes n",
            "n.parent=?1 AND n.ordinal>=?7 AND printf('%020d:%020d/',n.ordinal,n.id)>?6",
            "n.ordinal,n.id",
        ),
        (false, _) => (
            ", tree(id,sort) AS (
                SELECT id,sort_key FROM ordered_roots WHERE ?1=0
                UNION ALL SELECT ?1,'0/' WHERE ?1<>0
                UNION ALL SELECT n.id,t.sort||printf('%020d:%020d/',n.ordinal,n.id)
                    FROM tree t JOIN work_nodes n ON n.parent=t.id)",
            "t.sort",
            "tree t JOIN work_nodes n ON n.id=t.id",
            "t.sort>?6",
            "t.sort",
        ),
    };
    let last_ordinal = after
        .split_once(':')
        .and_then(|(ordinal, _)| ordinal.parse::<i64>().ok())
        .unwrap_or(i64::MIN);
    let mut conditions = Vec::new();
    for (flag, column) in [("title", "title"), ("desc", "description")] {
        if let Some(pattern) = args.get(flag) {
            let value = pattern
                .as_str()
                .context("invalid_argument: expected text filter")?;
            ensure!(!value.is_empty(), "invalid_argument: empty text filter");
            conditions.push(format!("{column} : \"{}\"", value.replace('"', "\"\"")));
        }
    }
    let text_query = (!conditions.is_empty()).then(|| conditions.join(" AND "));
    if let Some(filter) = args["status"].as_str() {
        status::check(filter)?;
    }
    let roots = super::super::task_order::ROOTS;
    let (scope_ctes, active_entries, pending_entries) = if root == 0 {
        ("", "active_work_entries", "entries_needing_input")
    } else if historical(db, root)? {
        (
            ", scoped_active(id) AS (SELECT ?1 WHERE 0)",
            "scoped_active",
            "scoped_active",
        )
    } else {
        (", scoped_active(id) AS (
            VALUES(?1) UNION ALL SELECT n.id FROM scoped_active a JOIN work_nodes n ON n.parent=a.id
            JOIN entry_status s ON s.entry_id=n.id WHERE n.archived=0 AND s.status<>'closed'),
          scoped_pending(id) AS (
            SELECT a.id FROM scoped_active a CROSS JOIN task_questions q ON q.owner=a.id WHERE q.answer IS NULL
            UNION SELECT n.parent FROM scoped_pending p JOIN work_nodes n ON n.id=p.id WHERE p.id<>?1)",
         "scoped_active", "scoped_pending")
    };
    let (text_ctes, text_filter, text_context) = if args["text"].is_string() {
        let matches = text_matches(args.as_object().unwrap(), active_entries);
        let selected = if context { "text_hits" } else { "text_tree" };
        (
            format!(", {matches}"),
            format!("AND n.id IN (SELECT id FROM {selected})"),
            "n.id NOT IN (SELECT id FROM text_hits)",
        )
    } else {
        (String::new(), "AND ?3 IS NULL".into(), "0")
    };
    let active = format!("n.id IN (SELECT id FROM {active_entries})");
    let filters = task_filters(
        "n",
        "s.status",
        &active,
        ["?10", "?11", "?12", "?13", "?15", "?16", "?17"],
    );
    let no_waiting_flow = no_waiting_flow("n");
    let conditions = format!("(NOT ?2 OR {active})
        AND (NOT ?4 OR (n.parent=0 AND json_extract(n.data,'$.finding.kind') IS NOT NULL))
        AND (?5 IS NULL OR json_extract(n.data,'$.finding.blocking')=?5)
        AND (?9 IS NULL OR n.id IN (SELECT rowid FROM entry_text WHERE entry_text MATCH ?9))
        AND {filters}
        AND (?14 IS NULL OR (n.kind<>'decision' AND {active} AND (
             (?14='needs_input' AND n.id IN (SELECT id FROM {pending_entries})) OR (?14='blocked' AND s.status='blocked') OR (?14='in_progress' AND s.status='in-progress')
             OR (?14='in_progress_roots' AND s.status='in-progress' AND {no_waiting_flow}))))
        {text_filter}");
    // With tree_context the rows are the matches plus their ancestors within the scope.
    let (parent, children) = if exclude_decisions {
        ("t.pp", "t.has_children")
    } else {
        (
            "n.parent",
            "EXISTS(SELECT 1 FROM work_nodes child WHERE child.parent=n.id)",
        )
    };
    let (context_ctes, selection, is_context) = if context {
        let lineage = if exclude_decisions {
            "SELECT r.pp FROM matched m JOIN retained r ON r.id=m.id WHERE r.pp IS NOT NULL
                UNION SELECT r.pp FROM lineage l JOIN retained r ON r.id=l.id WHERE r.pp IS NOT NULL"
        } else {
            "SELECT n.parent FROM matched m JOIN work_nodes n ON n.id=m.id WHERE n.parent<>0
                UNION SELECT n.parent FROM lineage l JOIN work_nodes n ON n.id=l.id WHERE n.parent<>0"
        };
        (
            format!(", matched(id) AS MATERIALIZED (SELECT n.id FROM {source} JOIN entry_status s ON s.entry_id=n.id WHERE {conditions}),
            lineage(id) AS ({lineage})"),
            "(n.id IN (SELECT id FROM matched) OR n.id IN (SELECT id FROM lineage))".to_owned(),
            "n.id NOT IN (SELECT id FROM matched)",
        )
    } else {
        (String::new(), conditions, text_context)
    };
    let progress = child_progress("n.id");
    let severity = severity("n.data");
    let summary = summary_columns("n");
    let include_history = args["include_status_history"] == true;
    let history = status::history_columns(include_history);
    let sql=format!("WITH RECURSIVE {roots}{cte}{scope_ctes}{text_ctes}{context_ctes} SELECT {sort_key},i.public_id,n.archived,n.revision,json_extract(n.data,'$.title'),
        n.id,
        {children},s.status,substr(json_extract(n.data,'$.desc'),1,512),
        CASE WHEN n.kind<>'decision' AND EXISTS(SELECT 1 FROM task_questions WHERE answer IS NULL)
             THEN n.id IN (SELECT id FROM {pending_entries}) ELSE 0 END,p.public_id,n.kind,
        {severity},{summary},{is_context},{progress}{history}
        FROM {source} JOIN task_ids i ON i.owner=n.id LEFT JOIN task_ids p ON p.owner={parent}
        JOIN entry_status s ON s.entry_id=n.id {CURRENT_FLOW_JOIN} WHERE {scope_filter} AND {selection}
        ORDER BY {order} LIMIT ?8");
    let mut q = db.prepare(&sql)?;
    let mut rows = q.query(params![
        root,
        args["active"] == true,
        args["text"].as_str().map(crate::records::fold),
        args["unassigned"] == true,
        args["blocking"].as_bool(),
        after,
        last_ordinal,
        (limit + 1) as i64,
        text_query,
        args["status"].as_str(),
        args["type"].as_str(),
        args["view"].as_str(),
        args["flow_state"].as_str(),
        args["attention"].as_str(),
        tags.map(|_| args["tag"].to_string()),
        tags.map(Vec::len),
        args.get("words").map(Value::to_string)
    ])?;
    let mut items = Vec::new();
    let mut last = String::new();
    let mut budget = paging::PageBudget::new(limit, paging::PAGE_BYTES);
    let mut more = false;
    while let Some(r) = rows.next()? {
        let mut value = json!({"project":project,"id":r.get::<_,String>(1)?,"parent":r.get::<_,Option<String>>(10)?,"type":r.get::<_,String>(11)?,
            "child_done":r.get::<_,i64>(FIRST_SUMMARY_COLUMN + SUMMARY_COLUMNS + 1)?,"child_total":r.get::<_,i64>(FIRST_SUMMARY_COLUMN + SUMMARY_COLUMNS + 2)?,
            "has_children":r.get::<_,bool>(6)?,"archived":r.get::<_,bool>(2)?,"revision":r.get::<_,i64>(3)?,
            "title":r.get::<_,String>(4)?,"status":r.get::<_,String>(7)?,"desc":r.get::<_,String>(8)?,"needs_input":r.get::<_,bool>(9)?,
            "severity":r.get::<_,Option<String>>(12)?});
        read_summary_columns(r, FIRST_SUMMARY_COLUMN, &mut value)?;
        value["context"] = r
            .get::<_, bool>(FIRST_SUMMARY_COLUMN + SUMMARY_COLUMNS)?
            .into();
        let owner = r.get(5)?;
        let mut item = bounded_as(project, owner, value, "summary", r.get(3)?)?;
        if include_history {
            item["status_history"] = status::read_history(r)?;
        }
        if args["attention"] == "blocked" && item["context"] == false {
            item["root"] = task_root(db, owner)?;
            blocked_context(db, owner, &mut item)?;
        }
        let size = serde_json::to_vec(&item)?.len();
        if !budget.admit(items.len(), size) {
            more = true;
            break;
        }
        last = r.get(0)?;
        items.push(item);
    }
    let mut page = json!({"generation":gen_id,"items":[],"next_cursor":null});
    page["items"] = Value::Array(items);
    if more {
        page["next_cursor"] = json!({"generation":gen_id,"scope":scope,"sort":last});
    }
    Ok(page)
}
fn last_archive(db: &Connection, owner: i64) -> Result<Value> {
    Ok(db
        .prepare_cached(
            "SELECT event FROM work_events
        WHERE owner=? AND json_extract(event,'$.type')='archive' ORDER BY id DESC LIMIT 1",
        )?
        .query_row([owner], |row| row.get::<_, String>(0))
        .optional()?
        .map(|raw| serde_json::from_str::<Value>(&raw))
        .transpose()?
        .unwrap_or(Value::Null))
}

pub(super) fn archive_info(db: &Connection, owner: i64, disposition: &Value) -> Result<Value> {
    let event = last_archive(db, owner)?;
    Ok(
        json!({"previous_status":event["previous_status"].as_str().unwrap_or("closed"),
        "disposition":disposition, "author":event["author"], "recorded_at":event["recorded_at"]}),
    )
}

fn clears_review(key: &str, value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| text.is_empty() || key != "verdict" && text.trim().is_empty())
}

fn review_patch(data: &mut Value, args: &Value, decision: bool, clearable: bool) -> Result<()> {
    for key in REVIEW_FIELDS {
        let Some(value) = args.get(key) else { continue };
        ensure!(
            !decision,
            "invalid_argument: review fields are not available on decisions"
        );
        if clearable && (value.is_null() || clears_review(key, value)) {
            if let Some(review) = data.get_mut("review").and_then(Value::as_object_mut) {
                review.remove(key);
                if review.is_empty() {
                    data.as_object_mut().unwrap().remove("review");
                }
            }
            continue;
        }
        let text = req(args, key)?;
        ensure!(
            flow::single(text),
            "invalid_argument: expected single-line {key}"
        );
        ensure!(
            key == "verdict" || text.chars().count() <= REVIEW_TEXT_CHARS,
            "invalid_argument: {key} must be at most {REVIEW_TEXT_CHARS} characters"
        );
        ensure!(
            key != "verdict" || REVIEW_VERDICTS.contains(&text),
            "invalid_argument: unknown review verdict"
        );
        data["review"][key] = value.clone();
    }
    Ok(())
}

fn common_patch(data: &mut Value, args: &Value) -> Result<()> {
    for key in [
        "title",
        "desc",
        "status",
        "next",
        "assignee",
        "acceptance",
        "position",
        "working_revision",
        "disposition",
        "pr_url",
    ] {
        if let Some(v) = args.get(key) {
            data[key] = v.clone();
        }
    }
    ensure!(
        !req(data, "title")?.chars().any(char::is_control),
        "invalid_argument: single-line title"
    );
    status::check(req(data, "status")?)?;
    if !args["disposition"].is_null() {
        ensure!(
            data["status"] == "closed",
            "invalid_argument: disposition requires a closed task"
        );
        ensure!(
            args["disposition"]
                .as_str()
                .is_some_and(|value| crate::vocabulary::CLOSE_DISPOSITIONS.contains(&value)),
            crate::error::Refusal::CLOSE_DISPOSITION
        );
    }
    if !data["finding"].is_null() {
        for (source, key) in [
            ("kind", "kind"),
            ("finding_status", "status"),
            ("severity", "severity"),
            ("blocking", "blocking"),
            ("evidence", "evidence"),
        ] {
            if let Some(v) = args.get(source) {
                data["finding"][key] = v.clone();
            }
        }
    }
    Ok(())
}
fn pin(db: &Connection, project: &str, args: &Value) -> Result<(Option<i64>, Option<Value>)> {
    if args["artifact"].is_null() && args["artifact_revision"].is_null() {
        return Ok((None, None));
    }
    let owner = args.get("artifact_owner").unwrap_or(&args["task"]);
    let (version, pin) = super::super::artifacts::bound_pin(
        db,
        project,
        owner,
        req(args, "artifact")?,
        args["artifact_revision"].as_i64(),
    )?;
    Ok((Some(version), Some(pin)))
}
fn history_event(id: i64, address: &str, raw: &str) -> Result<Value> {
    let mut event: Value = serde_json::from_str(raw)?;
    flatten_review(&mut event);
    event
        .as_object_mut()
        .context("invalid stored event")?
        .remove("timeline_id");
    event.as_object_mut().unwrap().remove("timeline_fields");
    event["id"] = id.into();
    let owner: Value = serde_json::from_str(address)?;
    let field = if owner.is_string() {
        "task_id"
    } else {
        "address"
    };
    event[field] = owner;
    event
        .as_object_mut()
        .context("invalid stored history event")?
        .retain(|_, v| !v.is_null());
    Ok(event)
}
const HISTORY_START: i64 = i64::MAX;

fn history_cursor(generation: i64, scope: &str, offset: i64) -> Value {
    json!({"generation":generation,"scope":scope,"offset":offset})
}

pub(super) fn history_start(
    db: &Connection,
    project: &str,
    task: &str,
    generation: i64,
) -> Result<Value> {
    let scope = paging::page_scope(db, project, "task_history", &json!({"task":task}))?;
    Ok(history_cursor(generation, &scope, HISTORY_START))
}

pub(super) fn history(db: &Connection, project: &str, id: i64, args: &Value) -> Result<Value> {
    let TaskPage {
        limit,
        generation: gen_id,
        scope,
        cursor,
    } = page(db, project, "task_history", args, "history changed")?;
    let before = match cursor {
        Some(c) => c["offset"]
            .as_i64()
            .filter(|id| *id > 0)
            .context("cursor_invalid: invalid history offset")?,
        None => HISTORY_START,
    };
    let statuses = args["status"].is_array();
    let source = if statuses { "status" } else { "event" };
    let query = if statuses {
        format!(
            "{STATUS_HISTORY} AND h.id<?2 AND h.new_status IN (SELECT value FROM json_each(?4)) ORDER BY h.id DESC LIMIT ?3"
        )
    } else {
        "SELECT id,address,event FROM task_event_content WHERE owner=?1 AND id<?2 AND ?4 IS NULL ORDER BY id DESC LIMIT ?3".into()
    };
    let mut stmt = db.prepare(&query)?;
    let mut out = Vec::new();
    let cursor = |offset: i64| history_cursor(gen_id, &scope, offset);
    let mut envelope = json!({"project":project,"events":[],"next_cursor":cursor(HISTORY_START)});
    if let Some(id) = args.get("task") {
        envelope["task_id"] = id.clone();
    }
    let overhead = envelope.to_string().len();
    let mut bytes = overhead;
    let mut next_cursor = Value::Null;
    for e in stmt.query_map(
        params![
            id,
            before,
            (limit + 1) as i64,
            args.get("status").map(Value::to_string)
        ],
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        },
    )? {
        let (key, a, v) = e?;
        let mut event = bounded_as(project, id, history_event(key, &a, &v)?, source, key)?;
        let mut size = event.to_string().len();
        if overhead + size > paging::PAGE_BYTES {
            let full = history_event(key, &a, &v)?.to_string();
            event = json!({"id":key,"type":event["type"],"continuations":[
                {"source":source,"project":project,"revision":key,"field":"","encoding":"json","offset":0,
                 "total":full.len(),"digest":crate::records::digest(&full)}]});
            let cursor = &mut event["continuations"][0];
            cursor["scope"] = field_scope(project, id, cursor).into();
            size = event.to_string().len();
        }
        if out.len() == limit || bytes + size + usize::from(!out.is_empty()) > paging::PAGE_BYTES {
            let last: &Value = out.last().context("history entry exceeds the page limit")?;
            next_cursor = cursor(last["id"].as_i64().context("missing event ID")?);
            break;
        }
        bytes += size + usize::from(!out.is_empty());
        out.push(event);
    }
    let mut page = json!({"events":[],"next_cursor":null});
    page["events"] = Value::Array(out);
    page["next_cursor"] = next_cursor;
    Ok(page)
}
pub(super) fn insert_task(
    db: &Connection,
    project: &str,
    p: i64,
    k: &str,
    label: &str,
    args: &Value,
    author: crate::vocabulary::Author,
) -> Result<i64> {
    active(db, p)?;
    let mut data = new_data("", "", "planned");
    data["author"] = json!(author);
    if matches!(k, "backlog_item" | "defect") {
        let fk = if k == "defect" { "defect" } else { "proposal" };
        data["finding"] =
            json!({"kind":fk,"blocking":null,"severity":null,"status":null,"evidence":null});
    }
    common_patch(&mut data, args)?;
    review_patch(&mut data, args, k == "decision", false)?;
    let (version, artifact) = pin(db, project, args)?;
    if let Some(proof) = &artifact {
        data["finding"]["artifact"] = proof.clone();
    }
    let id = insert_generated_node(db, p, k, label, &data)?;
    if let Some(target) = args.get("affected") {
        owners::bind_affected(db, id, target)?;
    }
    let mut created = json!({"type":"created","title":data["title"],"desc":data["desc"],"parent":args["parent"],"options":args["options"],"status":data["status"],"evidence":args["evidence"],"artifact":artifact});
    if let Some(tags) = crate::vocabulary::tag_argument(args.as_object().unwrap(), "tags")?
        && !tags.is_empty()
    {
        tags::replace(db, id, &tags)?;
        created["tags"] = tags.into();
    }
    if k == "decision" {
        created["question"] = data["title"].clone();
    }
    if let Some(review) = data.get("review") {
        created["review"] = review.clone();
    }
    let event = event(db, id, &author, &created, None)?;
    evidence::bind(db, version, Some(event), Some(id))?;
    Ok(id)
}

pub(super) fn mutate(
    db: &Connection,
    project: &str,
    id: i64,
    tool: &str,
    args: &Value,
    move_parent: Option<(i64, String, String)>,
) -> Result<Option<Value>> {
    let author = Author::read(&args["author"])?;
    let editable = matches!(tool, "task_update" | "task_archive");
    let question = (editable || tool == "task_log") && decisions::is_question(db, id)?;
    let mut data = row_data(db, id)?;
    let root = db.query_row("SELECT parent=0 FROM work_nodes WHERE id=?", [id], |r| {
        r.get::<_, bool>(0)
    })?;
    check_task_rev(
        db,
        id,
        args["if_revision"].as_i64(),
        data["revision"].as_i64().unwrap(),
    )?;
    let mut choices_changed = false;
    if editable {
        if question {
            choices_changed = decisions::check_edit(db, id, tool, args)?;
        } else {
            ensure!(
                args.get("options").is_none(),
                "invalid_argument: question fields require a decision task"
            );
        }
    }
    if tool != "task_reopen" {
        active(db, id)?;
    }
    match tool {
        "task_update" => {
            crate::vocabulary::finding_fields(
                args.as_object().unwrap(),
                !data["finding"].is_null(),
            )?;
            let before = data.clone();
            let patch = args;
            let (version, artifact) = pin(db, project, patch)?;
            if let Some(proof) = &artifact {
                data["finding"]["artifact"] = proof.clone();
            }
            let previous = data["status"].clone();
            if patch.get("status").is_some_and(|new| new != &previous)
                && patch.get("disposition").is_none()
            {
                data["disposition"] = Value::Null;
            }
            common_patch(&mut data, patch)?;
            if data["status"] == "closed"
                && data["disposition"] != "rejected"
                && (previous != "closed" || before["disposition"] == "rejected")
            {
                status::ensure_completable(db, id)?;
            }
            review_patch(&mut data, patch, question, true)?;
            let affected_changed = if let Some(target) = patch.get("affected") {
                owners::bind_affected(db, id, target)?
            } else {
                false
            };
            let mut changed = Vec::new();
            for key in args.as_object().unwrap().keys() {
                let differs = match key.as_str() {
                    "options" => choices_changed,
                    "lens" | "verdict" | "revision_reviewed" => {
                        before["review"][key] != data["review"][key]
                    }
                    "finding_status" => before["finding"]["status"] != data["finding"]["status"],
                    "affected" => affected_changed,
                    "kind" | "severity" | "blocking" | "evidence" | "artifact" => {
                        before["finding"][key] != data["finding"][key]
                    }
                    _ => before[key] != data[key],
                };
                if differs {
                    changed.push(key.as_str());
                }
            }
            let review = data["review"].clone();
            let edits = tags::apply_update(db, id, args)?;
            store(db, id, data)?;
            if edits.is_some() {
                changed.push("tags");
            }
            // A change in a child table needs a revision only if store did not advance it.
            if edits.is_some() || choices_changed || affected_changed {
                let current: i64 =
                    db.query_row("SELECT revision FROM work_nodes WHERE id=?", [id], |r| {
                        r.get(0)
                    })?;
                if before["revision"] == current {
                    db.execute(
                        "UPDATE work_nodes SET revision=? WHERE id=?",
                        params![revision(db)?, id],
                    )?;
                }
            }
            let mut stored = args.clone();
            for key in REVIEW_FIELDS {
                if clears_review(key, &args[key]) {
                    stored[key] = Value::Null;
                }
            }
            let mut e = json!({"type":"updated","patch":stored,"artifact":artifact,"timeline_fields":changed});
            if before["review"]["verdict"] != review["verdict"] {
                e["previous_verdict"] = before["review"]["verdict"].clone();
                e["new_verdict"] = review["verdict"].clone();
            }
            if before["review"] != review {
                e["review"] = review;
            }
            if let Some((added, removed)) = edits {
                if !added.is_empty() {
                    e["tags_added"] = added.into();
                }
                if !removed.is_empty() {
                    e["tags_removed"] = removed.into();
                }
            }
            if let Some(next) = patch["status"].as_str()
                && previous != next
            {
                if previous == "closed" && before["disposition"].is_string() {
                    e["previous_disposition"] = before["disposition"].clone();
                }
                e["previous_status"] = previous;
                e["new_status"] = next.into();
                e["description"] = patch["reason"].clone();
            }
            let event = event(db, id, &author, &e, None)?;
            evidence::bind(db, version, Some(event), Some(id))?;
        }
        "task_log" => {
            if !root {
                let owner = owners::identifier(db, top(db, id)?)?;
                bail!("invalid_argument: logs belong to the top-level task {owner}");
            }
            let text = req(args, "text")?;
            let (version, artifact) = pin(db, project, args)?;
            let mut event_data = json!({"type":"log","artifact":artifact,"evidence":args["evidence"],"working_revision":args["working_revision"]});
            review_patch(&mut event_data, args, question, false)?;
            db.execute(
                "UPDATE work_nodes SET revision=? WHERE id=?",
                params![revision(db)?, id],
            )?;
            let eid = event(
                db,
                id,
                &author,
                &event_data,
                Some(Log { text, source: None }),
            )?;
            evidence::bind(db, version, Some(eid), None)?;
            return Ok(Some(log_reply(db, project, eid, None)?));
        }
        "task_move" => {
            let dest = move_parent.context("invalid_argument: missing move destination")?;
            let (p, k, new_label) = dest;
            active(db, p)?;
            let source: Option<String> = db.query_row("SELECT p.public_id FROM work_nodes n LEFT JOIN task_ids p ON p.owner=n.parent WHERE n.id=?",[id],|r|r.get(0))?;
            let nodes = subtree(db, id)?;
            ensure!(!nodes.contains(&p), "conflict: move cycle");
            ensure!(
                child(db, p, &k, &new_label)?.is_none_or(|n| n == id),
                "conflict: destination occupied"
            );
            let destination_root = if p == 0 { id } else { top(db, p)? };
            if top(db, id)? != destination_root {
                ensure!(
                    !flow::subtree_has_open_passes(db, id)?,
                    "open_passes: unfinished pass tied to source budget"
                );
            }
            super::super::artifacts::remember_addresses(db, &nodes)?;
            db.execute("UPDATE work_nodes SET parent=?1,label=?2,ordinal=(SELECT coalesce(max(ordinal),-1)+1 FROM work_nodes WHERE parent=?1),revision=?3 WHERE id=?4",params![p,new_label,revision(db)?,id])?;
            super::super::artifacts::remember_addresses(db, &nodes)?;
            let movement = json!({"type":"move","id":args["task"],"source_parent":source,"destination_parent":args["parent"]});
            event(db, id, &author, &movement, None)?;
        }
        "task_archive" | "task_reopen" => {
            ensure!(root, crate::error::Refusal::TOP_LEVEL_REQUIRED);
            flow::ensure_clear(db, id)?;
            let before = data["status"].clone();
            let reopen = tool == "task_reopen";
            let transition = if reopen {
                ensure!(data["archived"] == true, "conflict: task is active");
                let archive = last_archive(db, id)?;
                let prior = archive["previous_status"].as_str().unwrap_or("closed");
                data["status"] = prior.into();
                data["disposition"] = archive["previous_disposition"].clone();
                if let Some(next) = args.get("next") {
                    data["next"] = next.clone();
                }
                json!({"type":"reopen","previous_status":before,"new_status":prior,"reason":args["reason"],"next":args["next"]})
            } else {
                let disposition = args["archive_disposition"]
                    .as_str()
                    .or((before == "closed").then_some("completed"));
                ensure!(
                    disposition.is_some_and(
                        |value| crate::vocabulary::ARCHIVE_DISPOSITIONS.contains(&value)
                    ),
                    crate::error::Refusal::ARCHIVE_DISPOSITION
                );
                if disposition == Some("completed") {
                    status::ensure_completable(db, id)?;
                    for descendant in subtree(db, id)?.into_iter().skip(1) {
                        let child = row_data(db, descendant)?;
                        ensure!(
                            child["status"] == "closed",
                            crate::error::Refusal::UNFINISHED_DESCENDANTS
                        );
                    }
                }
                let mut archive = json!({"type":"archive","previous_status":before,"new_status":"closed","disposition":disposition,"reason":args["reason"]});
                if before == "closed" && data["disposition"].is_string() {
                    archive["previous_disposition"] = data["disposition"].take();
                }
                data["status"] = "closed".into();
                data["disposition"] = json!(disposition);
                archive
            };
            let revision = revision(db)?;
            db.execute(
                "WITH RECURSIVE branch(id) AS (VALUES(?1) UNION ALL
                SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id)
                UPDATE work_nodes SET archived=?2,revision=?3 WHERE id IN branch",
                params![id, !reopen, revision],
            )?;
            store(db, id, data)?;
            for owner in subtree(db, id)? {
                if owner != id {
                    let kind = if reopen {
                        "branch_reopen"
                    } else {
                        "branch_archive"
                    };
                    event(
                        db,
                        owner,
                        &author,
                        &json!({"type":kind,"root":args["task"],
                        "reason":args["reason"],"disposition":transition["disposition"]}),
                        None,
                    )?;
                }
                if reopen
                    && let Some(instance) = db
                        .query_row(
                            "SELECT id FROM work_flows WHERE owner=? AND current=1",
                            [owner],
                            |r| r.get::<_, i64>(0),
                        )
                        .optional()?
                {
                    event(
                        db,
                        owner,
                        &author,
                        &json!({"type":"flow_retired","retired_instance":instance,
                        "root":args["task"],"reason":args["reason"]}),
                        None,
                    )?;
                }
            }
            if reopen {
                db.execute(
                    "WITH RECURSIVE branch(id) AS (VALUES(?1) UNION ALL
                     SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id)
                     UPDATE work_flows SET current=0 WHERE current=1 AND owner IN branch",
                    [id],
                )?;
            }
            event(db, id, &author, &transition, None)?;
        }
        _ => bail!("invalid_argument: unknown task operation {tool}"),
    }
    Ok(None)
}
