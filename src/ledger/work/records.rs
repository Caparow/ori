use super::*;
use crate::ledger::native;
use crate::operations::TASK_LIMIT_MAX;
use crate::vocabulary::{REVIEW_FIELDS, REVIEW_TEXT_CHARS, REVIEW_VERDICTS};

const PAGE: usize = 64;
const EXCERPT: usize = 4096;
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
    format!(
        "json_extract({node}.data,'$.finding.kind'),json_extract({node}.data,'$.finding.blocking'),
        json_quote(json_extract({node}.data,'$.finding.affected')),substr(json_extract({node}.data,'$.assignee'),1,512),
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
    item["affected"] = serde_json::from_str(&r.get::<_, String>(first + 2)?)?;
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
pub(super) fn preview_text(value: &str) -> String {
    let mut chars = value.chars();
    let mut text: String = chars.by_ref().take(PREVIEW_CHARS).collect();
    if chars.next().is_some() {
        text.push('…');
    }
    text
}
fn page(args: &Value) -> Result<(usize, usize)> {
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(PAGE as u64);
    ensure!(
        limit > 0 && limit <= TASK_LIMIT_MAX,
        "invalid_argument: limit must be 1–{TASK_LIMIT_MAX}"
    );
    let offset = args["cursor"]
        .get("offset")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    Ok((limit as usize, offset as usize))
}
fn excerpt(text: &str, start: usize, limit: usize) -> Result<(&str, usize)> {
    ensure!(
        start <= text.len() && text.is_char_boundary(start),
        "invalid_argument: UTF-8 offset"
    );
    let mut end = start.saturating_add(limit).min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1
    }
    ensure!(
        end > start || start == text.len(),
        "invalid_argument: limit must fit the next UTF-8 character"
    );
    Ok((&text[start..end], end))
}
pub(super) fn bounded(project: &str, owner: i64, data: Value) -> Result<Value> {
    let rev = data["revision"].as_i64().unwrap_or(0);
    bounded_as(project, owner, data, "task", rev)
}
pub(super) fn bounded_as(
    project: &str,
    owner: i64,
    mut data: Value,
    source: &str,
    revision: i64,
) -> Result<Value> {
    fn trim(
        value: &mut Value,
        path: &str,
        source: &str,
        revision: i64,
        out: &mut Vec<Value>,
    ) -> Result<()> {
        match value {
            Value::Object(fields) => {
                for (key, v) in fields {
                    if matches!(key.as_str(), "address" | "origin") {
                        continue;
                    }
                    let field = format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"));
                    trim(v, &field, source, revision, out)?;
                }
            }
            Value::String(text) if text.len() > EXCERPT => {
                let (part, offset) = excerpt(text, 0, EXCERPT)?;
                out.push(json!({"source":source,"field":path,"revision":revision,"offset":offset,"total":text.len(),"digest":crate::records::digest(text)}));
                *value = part.into();
            }
            Value::Array(items) if !items.is_empty() => {
                let raw = serde_json::to_string(items)?;
                if raw.len() > EXCERPT {
                    out.push(json!({"source":source,"field":path,"revision":revision,"offset":0,"total":raw.len(),"encoding":"json","digest":crate::records::digest(&raw)}));
                    items.clear();
                }
            }
            _ => {}
        }
        Ok(())
    }
    let mut parts = Vec::new();
    trim(&mut data, "", source, revision, &mut parts)?;
    for cursor in &mut parts {
        cursor["scope"] = field_scope(project, owner, cursor).into();
    }
    if !parts.is_empty() {
        data["continuations"] = parts.into();
    }
    Ok(data)
}
fn field_scope(project: &str, owner: i64, cursor: &Value) -> String {
    crate::records::digest(
        &json!([
            project,
            "task_read",
            owner,
            cursor["source"],
            cursor["revision"],
            cursor["field"],
            cursor["encoding"],
            cursor["digest"],
            cursor["total"]
        ])
        .to_string(),
    )
}
pub(super) fn part(
    db: &Connection,
    project: &str,
    id: i64,
    c: &Value,
    record: impl FnOnce() -> Result<Value>,
) -> Result<Value> {
    ensure!(
        c["scope"] == field_scope(project, id, c),
        "cursor_stale: field continuation belongs to another project, owner or field"
    );
    let rev = c["revision"]
        .as_i64()
        .context("invalid_argument: missing cursor revision")?;
    let source = match c["source"]
        .as_str()
        .context("cursor_invalid: missing cursor source")?
    {
        "task" | "summary" => {
            let record = record()?;
            ensure!(
                record["revision"] == rev,
                "cursor_stale: task changed; read task_show to get a fresh continuation"
            );
            record
        }
        "event" | "status" => {
            let (address, raw): (String, String) = db
                .query_row(
                    if c["source"]=="status" {"SELECT n.origin,json_object('type','status','previous_status',h.previous_status,'new_status',h.new_status,'description',h.description,'recorded_at',h.recorded_at) FROM entry_status_history h JOIN work_nodes n ON n.id=h.entry_id WHERE entry_id=? AND h.id=?"}
                    else {"SELECT address,event FROM task_event_content WHERE owner=? AND id=?"},
                    params![id, rev],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?
                .context("cursor_stale: historical event unavailable")?;
            history_event(rev, &address, &raw)?
        }
        "flow" => flow::part_source(db, id, rev)?,
        _ => bail!("cursor_invalid: invalid cursor source"),
    };
    let field = c["field"]
        .as_str()
        .context("invalid_argument: missing field")?;
    let value = if field.is_empty()
        && matches!(c["source"].as_str(), Some("event" | "status"))
        && c["encoding"] == "json"
    {
        Some(&source)
    } else if field.starts_with('/') {
        source.pointer(field)
    } else {
        source.get(field)
    }
    .context("cursor_stale: field unavailable")?;
    let serialized;
    let text = if c["encoding"] == "json" {
        serialized = serde_json::to_string(value)?;
        serialized.as_str()
    } else {
        value
            .as_str()
            .context("invalid_argument: expected text field")?
    };
    ensure!(
        c["digest"] == crate::records::digest(text),
        "cursor_stale: field content changed"
    );
    let (s, next) = excerpt(
        text,
        c["offset"]
            .as_u64()
            .context("invalid_argument: cursor offset")? as usize,
        c["limit"].as_u64().map_or(EXCERPT, |n| n as usize),
    )?;
    let mut cursor = c.clone();
    cursor["offset"] = next.into();
    Ok(
        json!({"text":s,"eof":next==text.len(),"next_cursor":if next==text.len(){Value::Null}else{cursor}}),
    )
}
fn generation(db: &Connection) -> Result<i64> {
    Ok(db
        .query_row("SELECT generation FROM project_state LIMIT 1", [], |r| {
            r.get(0)
        })
        .optional()?
        .unwrap_or(0))
}
pub(in crate::ledger) fn text_matches(active: Option<&str>, exclude_decisions: bool) -> String {
    let kind = if exclude_decisions {
        "kind<>'decision' AND "
    } else {
        ""
    };
    let visibility = active
        .map(|table| format!("id IN (SELECT id FROM {table}) AND"))
        .unwrap_or_default();
    format!("WITH RECURSIVE ancestors(id) AS (
        SELECT id FROM work_nodes WHERE {kind}{visibility} (
            instr(ori_fold((SELECT public_id FROM task_ids WHERE owner=work_nodes.id)),?3)>0
            OR instr(ori_fold(json_extract(data,'$.title')),?3)>0
            OR instr(ori_fold(coalesce(json_extract(data,'$.desc'),'')),?3)>0
            OR EXISTS(SELECT 1 FROM task_tags tt WHERE tt.owner=work_nodes.id AND instr('#'||tt.tag,?3)>0)
            OR EXISTS(SELECT 1 FROM json_each(data,'$.notes') WHERE instr(ori_fold(json_extract(value,'$.text')),?3)>0)
            OR EXISTS(SELECT 1 FROM json_each(data,'$.requirements') WHERE instr(ori_fold(value),?3)>0))
        UNION SELECT p.parent FROM ancestors a JOIN work_nodes p ON p.id=a.id WHERE p.parent<>0)
        SELECT id FROM ancestors")
}

/// Validates `tree_context` and reports whether it is requested.
pub(in crate::ledger) fn tree_context(args: &serde_json::Map<String, Value>) -> Result<bool> {
    if args.get("tree_context") != Some(&Value::Bool(true)) {
        return Ok(false);
    }
    ensure!(
        ["type", "status", "flow_state", "tag"]
            .iter()
            .any(|key| args.get(*key).is_some_and(|v| !v.is_null())),
        "invalid_argument: tree_context requires type, status, flow_state or tag"
    );
    ensure!(
        args.get("parent").is_none()
            && ["root", "children"]
                .iter()
                .all(|key| args.get(*key) != Some(&Value::Bool(true))),
        "invalid_argument: tree_context cannot be combined with root, children or parent"
    );
    Ok(true)
}

pub(super) fn list(db: &Connection, project: &str, args: &Value, root: i64) -> Result<Value> {
    let context = tree_context(
        args.as_object()
            .context("invalid_argument: expected object")?,
    )?;
    let direct = args["children"] == true || args["root"] == true || args.get("parent").is_some();
    let (limit, _) = page(args)?;
    let gen_id = generation(db)?;
    let exclude_decisions = args["exclude_decisions"] == true;
    let tags = tags::parse_arg(args, "tag", false, true)?;
    let mut normalized;
    let args = if args["exclude_decisions"] == false || tags.is_some() {
        normalized = args.clone();
        if args["exclude_decisions"] == false {
            normalized
                .as_object_mut()
                .unwrap()
                .remove("exclude_decisions");
        }
        if let Some(tags) = &tags {
            normalized["tag"] = json!(tags);
        }
        &normalized
    } else {
        args
    };
    let scope = super::super::native::page_scope(db, project, "task_list/task_order_v1", args)?;
    if !args["cursor"].is_null() {
        ensure!(
            args["cursor"].is_object()
                && args["cursor"]["generation"].is_number()
                && args["cursor"]["scope"].is_string(),
            "cursor_invalid: invalid task cursor"
        );
        ensure!(
            args["cursor"]["generation"] == gen_id && args["cursor"]["scope"] == scope,
            "cursor_stale: project or filters changed"
        );
    }
    let after = args["cursor"]["sort"].as_str().unwrap_or("");
    let projection;
    let (cte, sort_key, source, scope_filter, order) = match (direct, root) {
        _ if exclude_decisions => {
            projection = super::super::task_order::projection(root != 0);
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
    let text_filter = if args["text"].is_string() {
        let active_matches = args["active"] == true
            || args["attention"].is_string()
            || matches!(args["view"].as_str(), Some("current" | "findings"));
        let matches = text_matches(active_matches.then_some(active_entries), exclude_decisions);
        format!("AND n.id IN ({matches})")
    } else {
        "AND ?3 IS NULL".into()
    };
    let conditions = format!("(NOT ?2 OR n.id IN (SELECT id FROM {active_entries}))
        AND (NOT ?4 OR (n.parent=0 AND json_extract(n.data,'$.finding.kind') IS NOT NULL))
        AND (?5 IS NULL OR json_extract(n.data,'$.finding.blocking')=?5)
        AND (?9 IS NULL OR n.id IN (SELECT rowid FROM entry_text WHERE entry_text MATCH ?9))
        AND (?10 IS NULL OR s.status=?10) AND (?11 IS NULL OR n.kind=?11)
        AND (?12 IS NULL OR ?12='all' OR (?12='archived' AND n.archived=1) OR (n.id IN (SELECT id FROM {active_entries}) AND (?12='current' OR (?12='findings' AND n.kind IN ('defect','backlog_item')))))
        AND (?13 IS NULL OR EXISTS(SELECT 1 FROM work_flows f WHERE f.owner=n.id AND f.current=1 AND f.state=?13))
        AND (?14 IS NULL OR (n.kind<>'decision' AND n.id IN (SELECT id FROM {active_entries}) AND (
             (?14='needs_input' AND n.id IN (SELECT id FROM {pending_entries})) OR (?14='blocked' AND s.status='blocked') OR (?14='in_progress' AND s.status='in-progress'))))
        AND (?15 IS NULL OR (SELECT count(*) FROM task_tags tt WHERE tt.owner=n.id AND tt.tag IN (SELECT value FROM json_each(?15)))=?16)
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
        (String::new(), conditions, "0")
    };
    let progress = super::child_progress("n.id");
    let severity = super::severity("n.data");
    let summary = summary_columns("n");
    let sql=format!("WITH RECURSIVE {roots}{cte}{scope_ctes}{context_ctes} SELECT {sort_key},i.public_id,n.archived,n.revision,json_extract(n.data,'$.title'),
        n.id,
        {children},s.status,substr(json_extract(n.data,'$.desc'),1,512),
        CASE WHEN n.kind<>'decision' AND EXISTS(SELECT 1 FROM task_questions WHERE answer IS NULL)
             THEN n.id IN (SELECT id FROM {pending_entries}) ELSE 0 END,p.public_id,n.kind,
        {severity},{summary},{is_context},{progress}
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
        tags.as_ref().map(|_| args["tag"].to_string()),
        tags.as_ref().map(Vec::len)
    ])?;
    let mut items = Vec::new();
    let mut last = String::new();
    let mut bytes = 0;
    let mut more = false;
    while let Some(r) = rows.next()? {
        let mut value = json!({"project":project,"id":r.get::<_,String>(1)?,"parent":r.get::<_,Option<String>>(10)?,"type":r.get::<_,String>(11)?,
            "child_done":r.get::<_,i64>(FIRST_SUMMARY_COLUMN + SUMMARY_COLUMNS + 1)?,"child_total":r.get::<_,i64>(FIRST_SUMMARY_COLUMN + SUMMARY_COLUMNS + 2)?,
            "has_children":r.get::<_,bool>(6)?,"archived":r.get::<_,bool>(2)?,"revision":r.get::<_,i64>(3)?,
            "title":r.get::<_,String>(4)?,"status":r.get::<_,String>(7)?,"desc":r.get::<_,String>(8)?,"needs_input":r.get::<_,bool>(9)?,
            "severity":r.get::<_,Option<String>>(12)?});
        read_summary_columns(r, FIRST_SUMMARY_COLUMN, &mut value)?;
        if r.get::<_, bool>(FIRST_SUMMARY_COLUMN + SUMMARY_COLUMNS)? {
            value["context"] = true.into();
        }
        let item = bounded_as(project, r.get(5)?, value, "summary", r.get(3)?)?;
        let size = serde_json::to_vec(&item)?.len();
        if items.len() == limit || (!items.is_empty() && bytes + size > native::PAGE_BYTES) {
            more = true;
            break;
        }
        bytes += size;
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
pub(in crate::ledger) fn flatten_review(item: &mut Value) {
    let fields = item.as_object_mut().unwrap();
    if let Some(Value::Object(review)) = fields.remove("review") {
        fields.extend(review);
    }
}

pub(in crate::ledger) fn flatten_review_summary(item: &mut Value) {
    if let Some(review) = item["review"].as_object_mut() {
        for value in review.values_mut() {
            if let Value::String(text) = value
                && let Some((end, _)) = text.char_indices().nth(REVIEW_TEXT_CHARS)
            {
                text.truncate(end);
            }
        }
    }
    flatten_review(item);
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
    req(data, "title")?;
    ensure!(
        !req(data, "title")?.chars().any(char::is_control),
        "invalid_argument: single-line title"
    );
    status::check(req(data, "status")?)?;
    if !data["finding"].is_null() {
        for (source, key) in [
            ("kind", "kind"),
            ("finding_status", "status"),
            ("affected", "affected"),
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
pub(super) fn history(db: &Connection, project: &str, id: i64, args: &Value) -> Result<Value> {
    let (limit, offset) = page(args)?;
    let gen_id = generation(db)?;
    let scope = super::super::native::page_scope(db, project, "task_history", args)?;
    if !args["cursor"].is_null() {
        ensure!(
            args["cursor"].is_object()
                && args["cursor"]["generation"].is_number()
                && args["cursor"]["scope"].is_string(),
            "cursor_invalid: invalid task cursor"
        );
        ensure!(
            args["cursor"]["generation"] == gen_id && args["cursor"]["scope"] == scope,
            "cursor_stale: history changed"
        );
    }
    let statuses = args["status"].is_array();
    let source = if statuses { "status" } else { "event" };
    let mut stmt = db.prepare(if statuses {
        "SELECT h.id,n.origin,json_object('type','status','previous_status',h.previous_status,'new_status',h.new_status,'description',h.description,'recorded_at',h.recorded_at)
        FROM entry_status_history h JOIN work_nodes n ON n.id=h.entry_id WHERE h.entry_id=?1 AND h.id<?2 AND h.new_status IN (SELECT value FROM json_each(?4)) ORDER BY h.id DESC LIMIT ?3"
    } else {"SELECT id,address,event FROM task_event_content WHERE owner=?1 AND id<?2 AND ?4 IS NULL ORDER BY id DESC LIMIT ?3"})?;
    let mut out = Vec::new();
    let cursor = |offset: i64| json!({"generation":gen_id,"scope":scope,"offset":offset});
    let mut envelope = json!({"project":project,"events":[],"next_cursor":cursor(i64::MAX)});
    if let Some(id) = args.get("task") {
        envelope["task_id"] = id.clone();
    }
    let overhead = envelope.to_string().len();
    let mut bytes = overhead;
    let mut next_cursor = Value::Null;
    let before = if args["cursor"].is_null() {
        i64::MAX
    } else {
        i64::try_from(offset)?
    };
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
        if overhead + size > native::PAGE_BYTES {
            let full = history_event(key, &a, &v)?.to_string();
            event = json!({"id":key,"type":event["type"],"continuations":[
                {"source":source,"project":project,"revision":key,"field":"","encoding":"json","offset":0,
                 "total":full.len(),"digest":crate::records::digest(&full)}]});
            let cursor = &mut event["continuations"][0];
            cursor["scope"] = field_scope(project, id, cursor).into();
            size = event.to_string().len();
        }
        if out.len() == limit || bytes + size + usize::from(!out.is_empty()) > native::PAGE_BYTES {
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
    let mut data = new_data(
        req(args, "title")?,
        args["desc"].as_str().unwrap_or(""),
        "planned",
    );
    data["author"] = json!(author);
    if matches!(k, "backlog_item" | "defect") {
        let fk = if k == "defect" { "defect" } else { "proposal" };
        data["finding"] = json!({"kind":fk,"affected":null,"blocking":null,"severity":null,"status":null,"evidence":null});
    }
    common_patch(&mut data, args)?;
    review_patch(&mut data, args, k == "decision", false)?;
    let (version, artifact) = pin(db, project, args)?;
    if let Some(proof) = &artifact {
        ensure!(
            !data["finding"].is_null(),
            "invalid_argument: evidence attachment requires a finding"
        );
        data["finding"]["artifact"] = proof.clone();
    }
    let id = insert_generated_node(db, p, k, label, &data)?;
    if let Some(target) = args.get("affected") {
        ensure!(
            !data["finding"].is_null(),
            "invalid_argument: affected requires a finding"
        );
        tasks::bind_affected(db, id, target)?;
    }
    let mut created = json!({"type":"created","title":data["title"],"desc":data["desc"],"parent":args["parent"],"options":args["options"],"status":data["status"],"evidence":args["evidence"],"artifact":artifact});
    if let Some(tags) = tags::parse_arg(args, "tags", true, false)?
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
            let before = data.clone();
            let patch = args;
            let (version, artifact) = pin(db, project, patch)?;
            if let Some(proof) = &artifact {
                ensure!(
                    !data["finding"].is_null(),
                    "invalid_argument: evidence attachment requires a finding"
                );
                data["finding"]["artifact"] = proof.clone();
            }
            if patch["status"] == "closed" && data["status"] != "closed" {
                if patch["disposition"] != "rejected" {
                    status::ensure_completable(db, id)?;
                }
                ensure!(
                    patch["disposition"].is_null()
                        || patch["disposition"].as_str().is_some_and(|value| {
                            crate::vocabulary::CLOSE_DISPOSITIONS.contains(&value)
                        }),
                    "invalid_argument: unknown close disposition"
                );
            }
            let previous = data["status"].clone();
            if previous == "closed"
                && patch.get("status").is_some_and(|new| new != "closed")
                && patch.get("disposition").is_none()
            {
                data["disposition"] = Value::Null;
            }
            common_patch(&mut data, patch)?;
            review_patch(&mut data, patch, question, true)?;
            if let Some(target) = patch.get("affected") {
                ensure!(
                    !data["finding"].is_null(),
                    "invalid_argument: affected requires a finding"
                );
                tasks::bind_affected(db, id, target)?;
            }
            let mut changed = Vec::new();
            for key in args.as_object().unwrap().keys() {
                let differs = match key.as_str() {
                    "options" => choices_changed,
                    "lens" | "verdict" | "revision_reviewed" => {
                        before["review"][key] != data["review"][key]
                    }
                    "finding_status" => before["finding"]["status"] != data["finding"]["status"],
                    "kind" | "affected" | "severity" | "blocking" | "evidence" | "artifact" => {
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
            // A change in either child table needs a revision only if store did not advance it.
            if edits.is_some() || choices_changed {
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
                let owner: String = db.query_row(
                    "WITH RECURSIVE ancestors(id,parent) AS (
                    SELECT id,parent FROM work_nodes WHERE id=? UNION ALL SELECT n.id,n.parent
                    FROM ancestors a JOIN work_nodes n ON n.id=a.parent)
                    SELECT public_id FROM ancestors JOIN task_ids ON owner=id WHERE parent=0",
                    [id],
                    |r| r.get(0),
                )?;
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
            if top(db, id)? != top(db, p)? {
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
            ensure!(
                root,
                "invalid_argument: archive and restore require a top-level task"
            );
            flow::ensure_clear(db, id)?;
            let before = data["status"].clone();
            let reopen = tool == "task_reopen";
            let transition = if reopen {
                ensure!(data["archived"] == true, "conflict: task is active");
                let previous = db.query_row("SELECT json_extract(event,'$.previous_status') FROM work_events
                    WHERE owner=? AND json_extract(event,'$.type')='archive' ORDER BY id DESC LIMIT 1",
                    [id], |row| row.get::<_,Option<String>>(0)).optional()?.flatten();
                let prior = previous.as_deref().unwrap_or("closed");
                data["status"] = prior.into();
                data["disposition"] = Value::Null;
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
                    "invalid_argument: choose a disposition of completed, cancelled, or superseded"
                );
                if disposition == Some("completed") {
                    status::ensure_completable(db, id)?;
                    for descendant in subtree(db, id)?.into_iter().skip(1) {
                        let child = row_data(db, descendant)?;
                        ensure!(
                            child["status"] == "closed",
                            "conflict: unfinished descendants"
                        );
                    }
                }
                data["status"] = "closed".into();
                data["disposition"] = json!(disposition);
                json!({"type":"archive","previous_status":before,"new_status":"closed","disposition":disposition,"reason":args["reason"]})
            };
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
            let revision = revision(db)?;
            db.execute(
                "WITH RECURSIVE branch(id) AS (VALUES(?1) UNION ALL
                SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id)
                UPDATE work_nodes SET archived=?2,revision=?3 WHERE id IN branch",
                params![id, !reopen, revision],
            )?;
            if reopen {
                db.execute(
                    "WITH RECURSIVE branch(id) AS (VALUES(?1) UNION ALL
                     SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id)
                     UPDATE work_flows SET current=0 WHERE current=1 AND owner IN branch",
                    [id],
                )?;
            }
            store(db, id, data)?;
            event(db, id, &author, &transition, None)?;
        }
        _ => bail!("invalid_argument: unknown task operation {tool}"),
    }
    Ok(None)
}
pub(in crate::ledger) fn log_reply(
    db: &Connection,
    project: &str,
    event: i64,
    receipt: Option<&Value>,
) -> Result<Value> {
    if let Some(saved) = receipt {
        let matches: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM work_events e JOIN task_ids t ON t.owner=e.owner
             WHERE e.id=? AND t.public_id=? AND json_extract(e.event,'$.type')='log'
               AND json_extract(e.event,'$.timeline_id')=? AND json_extract(e.event,'$.revision')=?)",
            params![event, saved["task_id"].as_str(), saved["event_id"].as_str(), saved["revision"].as_i64()],
            |r| r.get(0),
        )?;
        ensure!(
            matches,
            "conflict: original task log is no longer available"
        );
    }
    let (owner, raw): (i64, String) = db.query_row(
        "SELECT owner,event FROM task_event_content WHERE id=?",
        [event],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let mut data: Value = serde_json::from_str(&raw)?;
    flatten_review(&mut data);
    let event_id = data
        .as_object_mut()
        .context("invalid log event")?
        .remove("timeline_id")
        .context("missing log identity")?;
    let revision = data["revision"].as_i64().context("missing log revision")?;
    let content = bounded_as(project, owner, data, "event", event)?;
    let mut reply = json!({"event_id":event_id,"log_receipt":event,"revision":revision});
    reply["event"] = content;
    Ok(reply)
}
