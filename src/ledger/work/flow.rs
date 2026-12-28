use super::*;
use crate::error::{ErrorCode, OriError};

struct Flow {
    id: i64,
    state: String,
    rev: i64,
    data: Value,
}
impl Flow {
    fn read(row: &rusqlite::Row<'_>) -> Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            state: row.get(1)?,
            rev: row.get(2)?,
            data: serde_json::from_str(&row.get::<_, String>(3)?)?,
        })
    }
}
fn current(db: &Connection, id: i64) -> Result<Option<Flow>> {
    let mut stmt =
        db.prepare_cached("SELECT id,state,rev,data FROM work_flows WHERE owner=? AND current=1")?;
    stmt.query([id])?.next()?.map(Flow::read).transpose()
}
pub(super) fn part_source(db: &Connection, owner: i64, revision: i64) -> Result<Value> {
    let f = current(db, owner)?
        .filter(|f| f.rev == revision)
        .with_context(|| OriError::new(ErrorCode::CursorStale, "flow changed"))?;
    let mut data = f.data;
    flow_fields(
        &mut data,
        owners::identifier(db, owner)?.into(),
        &f.state,
        f.rev,
    );
    data["open_passes"] = passes(db, owner)?.into();
    Ok(data)
}

fn flow_fields(out: &mut Value, address: Value, state: &str, revision: i64) {
    out["address"] = address;
    out["state"] = state.into();
    out["revision"] = revision.into();
}
pub(super) fn ensure_clear(db: &Connection, id: i64) -> Result<()> {
    let mut stmt = db.prepare_cached(
        "WITH RECURSIVE branch(id) AS (
        SELECT ?1 UNION ALL SELECT n.id FROM work_nodes n JOIN branch b ON n.parent=b.id)
        SELECT f.id,f.state,f.rev,f.data,b.id IN (SELECT owner FROM work_passes WHERE active=1)
        FROM branch b LEFT JOIN work_flows f ON f.owner=b.id AND f.current=1",
    )?;
    let mut rows = stmt.query([id])?;
    while let Some(row) = rows.next()? {
        ensure!(
            !row.get::<_, bool>(4)?,
            OriError::from(crate::error::Refusal::UNFINISHED_PASS)
        );
        if row.get::<_, Option<i64>>(0)?.is_some() {
            ensure!(
                Flow::read(row)?.state == "closed",
                OriError::from(crate::error::Refusal::NONTERMINAL_FLOW)
            );
        }
    }
    Ok(())
}
pub(super) fn subtree_has_open_passes(db: &Connection, owner: i64) -> Result<bool> {
    Ok(db.query_row(
        "WITH RECURSIVE branch(id) AS (
            VALUES(?1) UNION ALL SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id
         ) SELECT EXISTS(SELECT 1 FROM work_passes WHERE active=1 AND owner IN branch)",
        [owner],
        |row| row.get(0),
    )?)
}
/// Time of the latest flow transition of the task selected by the SQL expression `owner`.
pub(in crate::ledger) fn flow_since_sql(owner: &str) -> String {
    format!(
        "SELECT json_extract(e.event,'$.recorded_at') FROM work_events e
        WHERE e.owner={owner} AND json_extract(e.event,'$.type') IN
        ('flow_start','flow_pause','flow_await','flow_resume','flow_close') ORDER BY e.id DESC LIMIT 1"
    )
}
/// Number of open passes charged to the budget of the task selected by the SQL expression `budget`.
pub(in crate::ledger) fn open_passes_sql(budget: &str) -> String {
    format!("SELECT count(*) FROM work_passes WHERE budget={budget} AND active=1")
}
const LISTED_PASSES: usize = 8;
/// Refusal detail: the first open passes of the subtree with their owners, and their total.
fn open_subtree_passes(db: &Connection, owner: i64) -> Result<Value> {
    let mut stmt = db.prepare_cached(
        "WITH RECURSIVE branch(id) AS (
            VALUES(?1) UNION ALL SELECT n.id FROM branch b JOIN work_nodes n ON n.parent=b.id
         ) SELECT p.key,t.public_id FROM work_passes p JOIN task_ids t ON t.owner=p.owner
         WHERE p.active=1 AND p.owner IN branch ORDER BY p.budget,p.round",
    )?;
    let mut rows = stmt.query([owner])?;
    let (mut listed, mut total) = (Vec::new(), 0);
    while let Some(row) = rows.next()? {
        total += 1;
        if listed.len() < LISTED_PASSES {
            listed.push(json!({"key":row.get::<_,String>(0)?,"task_id":row.get::<_,String>(1)?}));
        }
    }
    Ok(json!({"passes":listed,"total":total}))
}
fn passes(db: &Connection, id: i64) -> Result<Vec<Value>> {
    let mut stmt = db.prepare(
        "SELECT key,round,assignment FROM work_passes WHERE owner=? AND active=1 ORDER BY round",
    )?;
    Ok(stmt.query_map([id],|r|Ok(json!({"key":r.get::<_,String>(0)?,"round":r.get::<_,i64>(1)?,"assignment":r.get::<_,String>(2)?})))?.collect::<rusqlite::Result<_>>()?)
}
fn budget_revision(db: &Connection, root: i64) -> Result<Option<i64>> {
    Ok(db
        .query_row(
            "SELECT rev FROM work_budgets WHERE owner=?",
            [root],
            |row| row.get(0),
        )
        .optional()?)
}
pub(super) fn call(db: &Connection, project: &str, tool: &str, args: &Value) -> Result<Value> {
    let addr = &args["task"];
    let owner = owners::resolve(db, req(args, "task")?)?;
    if tool.starts_with("flow_pass_") || tool == "flow_budget_adopt" {
        return accounting(db, tool, args, owner);
    }
    let mut flow = current(db, owner)?;
    let rev = if let Some(f) = flow.as_ref() {
        f.rev
    } else {
        db.query_row(
            "SELECT coalesce(p.revision,n.revision) FROM work_nodes n LEFT JOIN work_flow_periods p ON p.owner=n.id WHERE n.id=?",
            [owner],
            |r| r.get(0),
        )?
    };
    let mut out = match &mut flow {
        Some(f) if tool == "flow_status" => f.data.take(),
        Some(f) => f.data.clone(),
        None => json!({"checkpoint":null,"next":null,"wait":null,"outcome":null}),
    };
    let state = flow.as_ref().map_or("absent", |f| f.state.as_str());
    flow_fields(&mut out, addr.clone(), state, rev);
    out["open_passes"] = passes(db, owner)?.into();
    if tool == "flow_status" {
        let (revision, budget) = db.query_row(
            &format!(
                "SELECT b.rev,b.initial,b.used,b.cap,b.deadline,({})
                FROM work_budgets b WHERE b.owner=({})",
                open_passes_sql("b.owner"),
                owners::top_sql("?1")
            ),
            [owner],
            |row| Ok((row.get::<_, i64>(0)?, json!({
                "adopted":row.get::<_,i64>(1)?, "used":row.get::<_,i64>(2)?,
                "cap":row.get::<_,Option<i64>>(3)?, "deadline":row.get::<_,Option<String>>(4)?,
                "open":row.get::<_,i64>(5)?
            })))
        ).optional()?.unwrap_or((0,Value::Null));
        out["budget_revision"] = revision.into();
        out["budget"] = budget;
        out["since"] = db
            .prepare_cached(&format!("SELECT ({})", flow_since_sql("?1")))?
            .query_row([owner], |r| r.get::<_, Option<String>>(0))?
            .into();
        return crate::ledger::continuations::bounded_as(project, owner, out, "flow", rev);
    }
    active(db, owner)?;
    check_rev(args, rev)?;

    let target = match tool {
        "flow_start" if state == "absent" => "running",
        "flow_pause" if state == "running" => "paused",
        "flow_await" if state == "running" => {
            let why = req(args, "reason")?;
            out["wait"] = json!({"reason":why,"key":args["wait_key"]});
            "waiting"
        }
        "flow_resume" if matches!(state, "paused" | "waiting") => {
            if let Some(key) = args.get("wait_key").filter(|v| !v.is_null()) {
                ensure!(
                    state == "waiting" && out["wait"]["key"] == *key,
                    OriError::new(ErrorCode::Conflict, "wait key mismatch")
                );
            }
            out["wait"] = Value::Null;
            "running"
        }
        "flow_close" if matches!(state, "paused" | "waiting" | "running") => {
            ensure!(
                out["open_passes"].as_array().unwrap().is_empty(),
                OriError::from(crate::error::Refusal::UNFINISHED_PASS)
            );
            out["outcome"] = req(args, "outcome")?.into();
            out["wait"] = Value::Null;
            "closed"
        }
        _ => bail!(OriError::new(
            ErrorCode::InvalidTransition,
            format!("{tool} from {state}")
        )),
    };
    for field in ["checkpoint", "next"] {
        if let Some(v) = args.get(field) {
            out[field] = v.clone();
        }
    }
    out["previous_state"] = state.into();
    out["state"] = target.into();
    out["revision"] = revision(db)?.into();
    let next = out["revision"].as_i64().unwrap();
    let payload = json!({"checkpoint":out["checkpoint"], "next":out["next"], "wait":out["wait"],
        "outcome":out["outcome"], "previous_state":state,"open_passes":out["open_passes"]})
    .to_string();
    let flow_id = if let Some(f) = &flow {
        db.execute(
            "UPDATE work_flows SET state=?,rev=?,data=? WHERE id=?",
            params![target, next, payload, f.id],
        )?;
        f.id
    } else {
        db.execute(
            "INSERT INTO work_flows(owner,current,state,rev,data) VALUES(?,1,?,?,?)",
            params![owner, target, next, payload],
        )?;
        db.last_insert_rowid()
    };
    if tool == "flow_await"
        && let Some(k) = args["wait_key"].as_str()
    {
        ensure!(
            !k.is_empty(),
            OriError::new(ErrorCode::InvalidArgument, "empty wait key")
        );
        ensure!(
            db.execute(
                "INSERT OR IGNORE INTO work_wait_keys VALUES(?,?)",
                params![k, flow_id]
            )? == 1,
            OriError::new(ErrorCode::Conflict, "wait key previously used")
        );
    }
    let author = Author::read(&args["author"])?;
    // PreviousFlow retains the pass snapshot at the last transition, absent on import.
    let previous = flow.map(|mut f| {
        flow_fields(&mut f.data, addr.clone(), &f.state, f.rev);
        f.data
    });
    let mut change = json!({"type":tool,"instance":flow_id,"previous_state":out["previous_state"],"state":target,"previous":previous,"result":args["answer"]});
    for field in ["checkpoint", "next", "reason", "wait_key", "outcome"] {
        if let Some(value) = args.get(field) {
            change[field] = value.clone();
        }
    }
    event(db, owner, &author, &change, None)?;
    crate::ledger::continuations::bounded_as(project, owner, out, "flow", next)
}
pub(super) fn valid_deadline(s: &str) -> bool {
    if s.len() != 20 || !s.is_ascii() {
        return false;
    }
    if ![4, 7, 10, 13, 16, 19]
        .into_iter()
        .zip(b"--T::Z")
        .all(|(n, b)| s.as_bytes()[n] == *b)
    {
        return false;
    }
    let parse = |a: usize, b: usize| {
        let digits = &s[a..b];
        if !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        digits.parse::<u32>().ok()
    };
    let (Some(y), Some(m), Some(d), Some(h), Some(min), Some(sec)) = (
        parse(0, 4),
        parse(5, 7),
        parse(8, 10),
        parse(11, 13),
        parse(14, 16),
        parse(17, 19),
    ) else {
        return false;
    };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    };
    y > 0 && d > 0 && d <= days && h < 24 && min < 60 && sec < 60
}
fn accounting(db: &Connection, tool: &str, args: &Value, owner: i64) -> Result<Value> {
    let root = top(db, owner)?;
    if tool == "flow_pass_assert_idle" {
        let open = open_subtree_passes(db, owner)?;
        if open["total"].as_i64().unwrap() > 0 {
            bail!(OriError::open_passes(open));
        }
        return Ok(json!({"idle":true,"address":args["task"]}));
    }
    active(db, owner)?;
    let current = current(db, owner)?;
    let budget = budget_revision(db, root)?;
    let exists = budget.is_some();
    let rev = budget.unwrap_or(0);
    check_rev(args, rev)?;
    let finishing = tool == "flow_pass_finish";
    let note = if finishing && args.get("note").is_some() {
        Some(req(args, "note")?)
    } else {
        None
    };
    let mut handoff = None;
    let mut changed = false;
    let receipt = match tool {
        "flow_budget_adopt" => {
            ensure!(
                root == owner,
                OriError::new(ErrorCode::InvalidArgument, "budget requires a root task")
            );
            let initial = args["used"].as_i64().filter(|v| *v >= 0).with_context(|| {
                OriError::new(ErrorCode::InvalidArgument, "expected nonnegative used")
            })?;
            let cap = if args["cap"].is_null() {
                None
            } else {
                Some(
                    args["cap"]
                        .as_i64()
                        .filter(|v| *v >= 0)
                        .with_context(|| OriError::new(ErrorCode::InvalidArgument, "cap"))?,
                )
            };
            let deadline = args["deadline"].as_str();
            ensure!(
                deadline.is_none_or(valid_deadline),
                OriError::new(ErrorCode::InvalidArgument, "deadline")
            );
            if exists {
                let same:bool=db.query_row("SELECT initial=? AND cap IS ? AND deadline IS ? FROM work_budgets WHERE owner=?",params![initial,cap,deadline,root],|r|r.get(0))?;
                ensure!(
                    same,
                    OriError::new(ErrorCode::Conflict, "different adoption settings")
                );
                format!("already initialized at round {initial}")
            } else {
                db.execute(
                    "INSERT INTO work_budgets VALUES(?,?,?,?,?,?)",
                    params![root, initial, initial, cap, deadline, revision(db)?],
                )?;
                changed = true;
                format!("initialized at round {initial}")
            }
        }
        "flow_pass_reserve" | "flow_pass_finish" => {
            ensure!(
                exists,
                OriError::new(ErrorCode::Conflict, "budget has not been adopted")
            );
            let key = req(args, "key")?;
            ensure!(
                valid_key(key),
                OriError::new(ErrorCode::InvalidArgument, "invalid pass key")
            );
            let text = req(
                args,
                if tool == "flow_pass_reserve" {
                    "assignment"
                } else {
                    "outcome"
                },
            )?;
            ensure!(
                single(text),
                OriError::new(ErrorCode::InvalidArgument, "invalid pass text")
            );
            ensure!(
                !db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM moved_pass_keys WHERE budget=? AND key=?)",
                    params![root, key],
                    |r| r.get::<_, bool>(0)
                )?,
                OriError::new(
                    ErrorCode::Conflict,
                    "pass key already used by a moved entry"
                )
            );
            let previous=db.query_row("SELECT owner,round,assignment,outcome,active FROM work_passes WHERE budget=? AND key=?",params![root,key],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,bool>(4)?))).optional()?;
            if let Some((issued, round, assignment, outcome, is_open)) = previous {
                ensure!(
                    issued == owner,
                    OriError::new(ErrorCode::Conflict, "different issuing owner")
                );
                if tool == "flow_pass_reserve" {
                    ensure!(
                        assignment == text,
                        OriError::new(ErrorCode::Conflict, "different assignment")
                    );
                    format!(
                        "already {} round {round} {key}",
                        if is_open { "reserved" } else { "finished" }
                    )
                } else {
                    ensure!(
                        outcome.as_deref().is_none_or(|v| v == text),
                        OriError::new(ErrorCode::Conflict, "different outcome")
                    );
                    if !is_open {
                        format!("already finished round {round} {key}")
                    } else {
                        let data = row_data(db, owner)?;
                        check_task_rev(
                            db,
                            owner,
                            args["if_task_revision"].as_i64(),
                            data["revision"].as_i64().unwrap(),
                        )?;
                        if note.is_some() || args.get("next").is_some() {
                            handoff = Some(data);
                        }
                        db.execute(
                            "UPDATE work_passes SET active=0,outcome=? WHERE budget=? AND key=?",
                            params![text, root, key],
                        )?;
                        changed = true;
                        format!("finished round {round} {key}")
                    }
                }
            } else {
                ensure!(
                    tool == "flow_pass_reserve",
                    OriError::new(ErrorCode::NotFound, "unknown pass")
                );
                let flow = current
                    .as_ref()
                    .filter(|flow| flow.state == "running")
                    .with_context(|| {
                        OriError::new(
                            ErrorCode::InvalidTransition,
                            "reserve requires running flow",
                        )
                    })?
                    .id;
                let (used,cap,expired):(i64,Option<i64>,bool)=db.query_row("SELECT used,cap,coalesce(deadline<=strftime('%Y-%m-%dT%H:%M:%SZ','now'),0) FROM work_budgets WHERE owner=?",[root],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
                ensure!(
                    !expired,
                    OriError::new(ErrorCode::DeadlineReached, "owner deadline reached")
                );
                ensure!(
                    cap.is_none_or(|v| used < v),
                    OriError::new(ErrorCode::BudgetExhausted, "owner cap reached")
                );
                let round = used
                    .checked_add(1)
                    .with_context(|| OriError::new(ErrorCode::BudgetExhausted, "round overflow"))?;
                db.execute(
                    "INSERT INTO work_passes VALUES(?,?,?,?,?,?,NULL,1)",
                    params![root, owner, flow, key, round, text],
                )?;
                db.execute(
                    "UPDATE work_budgets SET used=? WHERE owner=?",
                    params![round, root],
                )?;
                changed = true;
                format!("reserved round {round} {key}")
            }
        }
        _ => bail!(OriError::new(
            ErrorCode::InvalidArgument,
            "unknown pass tool"
        )),
    };
    if changed && tool != "flow_budget_adopt" {
        db.execute(
            "UPDATE work_budgets SET rev=? WHERE owner=?",
            params![revision(db)?, root],
        )?;
    }
    let (initial, used, cap, deadline, rev): (i64, i64, Option<i64>, Option<String>, i64) = db
        .query_row(
            "SELECT initial,used,cap,deadline,rev FROM work_budgets WHERE owner=?",
            [root],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;
    if changed {
        let author = Author::read(&args["author"])?;
        let mut change = json!({"type":tool});
        if tool == "flow_budget_adopt" {
            change["adopted"] = initial.into();
            change["cap"] = cap.into();
            change["deadline"] = json!(deadline);
        } else {
            let key = req(args, "key")?;
            let (round, assignment, outcome): (i64, String, Option<String>) = db.query_row(
                "SELECT round,assignment,outcome FROM work_passes WHERE budget=? AND key=?",
                params![root, key],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?;
            change["key"] = key.into();
            change["round"] = round.into();
            change["assignment"] = assignment.into();
            if let Some(outcome) = outcome {
                change["outcome"] = outcome.into();
            }
        }
        let mut edits = Vec::new();
        if let Some(mut data) = handoff {
            if let Some(text) = note {
                edits.push(append_note(&mut data, text, &author)?);
            }
            if let Some(next) = args.get("next") {
                let fields = if data["next"] != *next {
                    vec!["next"]
                } else {
                    Vec::new()
                };
                data["next"] = next.clone();
                edits
                    .push(json!({"type":"updated","patch":{"next":next},"timeline_fields":fields}));
            }
            store(db, owner, data)?;
        }
        event(db, owner, &author, &change, None)?;
        for edit in edits {
            event(db, owner, &author, &edit, None)?;
        }
    }
    let mut result = json!({"address":args["task"],"key":args["key"],"receipt":receipt,"used":used,"adopted":initial,"cap":cap,"deadline":deadline,"revision":rev});
    if finishing {
        let task_revision: i64 = db.query_row(
            "SELECT revision FROM work_nodes WHERE id=?",
            [owner],
            |row| row.get(0),
        )?;
        result["task_revision"] = json!(task_revision);
    }
    Ok(result)
}

pub(super) fn single(s: &str) -> bool {
    !s.trim().is_empty() && !s.chars().any(char::is_control)
}
pub(super) fn valid_key(s: &str) -> bool {
    s.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}
