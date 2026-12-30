use super::*;
use crate::error::{ErrorCode, OriError};

#[cfg(test)]
mod tests;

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
struct FlowStart {
    instance: i64,
    event_id: String,
}

fn verified_start(db: &Connection, owner: i64) -> Result<Option<FlowStart>> {
    const EVENT_ID_HEX_LEN: usize = 32;
    // Select the latest boundary before testing whether it proves a local start.
    let latest = db.prepare_cached(
        "SELECT f.id,e.event->'$.timeline_id'
         FROM work_flows f JOIN work_events e ON e.id=(
             SELECT id FROM work_events WHERE owner=f.owner AND (
                 json_extract(event,'$.type') IN ('flow_start','flow_retired')
                 OR (json_extract(event,'$.type')='move' AND json_type(event,'$.destination_project') IS NOT NULL))
             ORDER BY id DESC LIMIT 1)
         WHERE f.owner=?1 AND f.current=1 AND json_extract(e.event,'$.type')='flow_start'
           AND json_type(e.event,'$.instance')='integer' AND json_extract(e.event,'$.instance')=f.id
           AND json_type(e.event,'$.timeline_id')='text'",
    )?.query_row([owner], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
    .optional()?;
    let Some((instance, raw)) = latest else {
        return Ok(None);
    };
    let event_id: String = serde_json::from_str(&raw)?;
    Ok((event_id.len() == EVENT_ID_HEX_LEN
        && event_id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()))
    .then_some(FlowStart { instance, event_id }))
}

pub(super) fn start_event(db: &Connection, owner: i64) -> Result<Option<String>> {
    Ok(verified_start(db, owner)?.map(|start| start.event_id))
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
fn flow_revision(db: &Connection, owner: i64, current: Option<i64>) -> Result<i64> {
    match current {
        Some(rev) => Ok(rev),
        None => Ok(db.query_row(
            "SELECT coalesce(p.revision,n.revision) FROM work_nodes n LEFT JOIN work_flow_periods p ON p.owner=n.id WHERE n.id=?",
            [owner],
            |r| r.get(0),
        )?),
    }
}
fn empty_flow() -> Value {
    json!({"checkpoint":null,"next":null,"wait":null,"outcome":null})
}
fn status_fields(db: &Connection, owner: i64, root: i64, out: &mut Value) -> Result<()> {
    let (revision, budget) = db.prepare_cached(&format!(
        "SELECT b.rev,b.initial,b.used,b.cap,b.deadline,({}) FROM work_budgets b WHERE b.owner=?",
        open_passes_sql("b.owner"),
    ))?.query_row([root], |row| Ok((row.get::<_, i64>(0)?, json!({
        "adopted":row.get::<_,i64>(1)?, "used":row.get::<_,i64>(2)?,
        "cap":row.get::<_,Option<i64>>(3)?, "deadline":row.get::<_,Option<String>>(4)?,
        "open":row.get::<_,i64>(5)?
    }))))
    .optional()?.unwrap_or((0,Value::Null));
    out["budget_revision"] = revision.into();
    out["budget"] = budget;
    out["since"] = db
        .prepare_cached(&format!("SELECT ({})", flow_since_sql("?1")))?
        .query_row([owner], |r| r.get::<_, Option<String>>(0))?
        .into();
    Ok(())
}

pub(super) fn context_header(
    db: &Connection,
    project: &str,
    owner: i64,
    task: &str,
) -> Result<Value> {
    let flow = db
        .prepare_cached(
            "SELECT state,rev,json_object('checkpoint',data->'$.checkpoint','next',data->'$.next',
             'wait',data->'$.wait','outcome',data->'$.outcome')
         FROM work_flows WHERE owner=? AND current=1",
        )?
        .query_row([owner], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .optional()?;
    let (state, rev, mut out) = match flow {
        Some((state, rev, raw)) => (state, rev, serde_json::from_str(&raw)?),
        None => (
            "absent".into(),
            flow_revision(db, owner, None)?,
            empty_flow(),
        ),
    };
    out["state"] = state.into();
    out["revision"] = rev.into();
    let root = top(db, owner)?;
    out["budget_root"] = if root == owner {
        task.into()
    } else {
        owners::identifier(db, root)?.into()
    };
    status_fields(db, owner, root, &mut out)?;
    crate::ledger::continuations::bounded_as(project, owner, out, "flow", rev)
}

fn status(db: &Connection, project: &str, owner: i64, root: i64, address: Value) -> Result<Value> {
    let flow = current(db, owner)?;
    let rev = flow_revision(db, owner, flow.as_ref().map(|f| f.rev))?;
    let state = flow
        .as_ref()
        .map_or("absent", |f| f.state.as_str())
        .to_owned();
    let mut out = flow.map_or_else(empty_flow, |f| f.data);
    flow_fields(&mut out, address, &state, rev);
    out["open_passes"] = passes(db, owner)?.into();
    status_fields(db, owner, root, &mut out)?;
    if let Some(event) = start_event(db, owner)? {
        out["flow_start_event"] = event.into();
    }
    crate::ledger::continuations::bounded_as(project, owner, out, "flow", rev)
}

pub(super) fn call(db: &Connection, project: &str, tool: &str, args: &Value) -> Result<Value> {
    let owner = owners::resolve(db, req(args, "task")?)?;
    if tool == "flow_status" {
        return status(db, project, owner, top(db, owner)?, args["task"].clone());
    }
    if matches!(tool, "flow_start_pass" | "flow_pass_advance") {
        return compound(db, project, owner, tool, args);
    }
    if tool.starts_with("flow_pass_") || tool == "flow_budget_adopt" {
        return accounting(db, tool, args, owner);
    }
    let flow = current(db, owner)?;
    active(db, owner)?;
    let rev = flow_revision(db, owner, flow.as_ref().map(|f| f.rev))?;
    check_rev(args, rev)?;
    let author = Author::read(&args["author"])?;
    let (out, _) = transition(db, owner, flow, tool, args, &author)?;
    let rev = out["revision"].as_i64().unwrap();
    crate::ledger::continuations::bounded_as(project, owner, out, "flow", rev)
}

fn transition(
    db: &Connection,
    owner: i64,
    flow: Option<Flow>,
    tool: &str,
    args: &Value,
    author: &Author,
) -> Result<(Value, i64)> {
    let addr = &args["task"];
    let mut out = flow.as_ref().map_or_else(empty_flow, |f| f.data.clone());
    let state = flow.as_ref().map_or("absent", |f| f.state.as_str());
    out["address"] = addr.clone();
    out["open_passes"] = passes(db, owner)?.into();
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
    event(db, owner, author, &change, None)?;
    Ok((out, flow_id))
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
struct Pass {
    owner: i64,
    flow: Option<i64>,
    round: i64,
    assignment: String,
    outcome: Option<String>,
    open: bool,
}

struct Finish<'a> {
    key: &'a str,
    outcome: &'a str,
    note: Option<&'a str>,
    next: Option<&'a Value>,
}

impl<'a> Finish<'a> {
    fn read(args: &'a Value) -> Result<Self> {
        let note = args.get("note").map(|_| req(args, "note")).transpose()?;
        let (key, outcome) = pass_input(args, "key", "outcome")?;
        Ok(Self {
            key,
            outcome,
            note,
            next: args.get("next"),
        })
    }
}

struct Account<'a> {
    db: &'a Connection,
    owner: i64,
    root: i64,
}

impl Account<'_> {
    fn adopt(&self, args: &Value, exists: bool) -> Result<String> {
        ensure!(
            self.root == self.owner,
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
            let same: bool = self.db.query_row(
                "SELECT initial=? AND cap IS ? AND deadline IS ? FROM work_budgets WHERE owner=?",
                params![initial, cap, deadline, self.root],
                |r| r.get(0),
            )?;
            ensure!(
                same,
                OriError::new(ErrorCode::Conflict, "different adoption settings")
            );
            return Ok(format!("already initialized at round {initial}"));
        }
        let author = Author::read(&args["author"])?;
        self.db.execute(
            "INSERT INTO work_budgets VALUES(?,?,?,?,?,?)",
            params![
                self.root,
                initial,
                initial,
                cap,
                deadline,
                revision(self.db)?
            ],
        )?;
        event(
            self.db,
            self.owner,
            &author,
            &json!({"type":"flow_budget_adopt","adopted":initial,"cap":cap,"deadline":deadline}),
            None,
        )?;
        Ok(format!("initialized at round {initial}"))
    }

    fn pass(&self, key: &str) -> Result<Option<Pass>> {
        ensure!(
            !self.db.query_row(
                "SELECT EXISTS(SELECT 1 FROM moved_pass_keys WHERE budget=? AND key=?)",
                params![self.root, key],
                |r| r.get::<_, bool>(0),
            )?,
            OriError::new(
                ErrorCode::Conflict,
                "pass key already used by a moved entry"
            )
        );
        let pass = self.db.query_row(
            "SELECT owner,flow,round,assignment,outcome,active FROM work_passes WHERE budget=? AND key=?",
            params![self.root, key],
            |r| Ok(Pass {
                owner:r.get(0)?, flow:r.get(1)?, round:r.get(2)?, assignment:r.get(3)?,
                outcome:r.get(4)?, open:r.get(5)?,
            }),
        ).optional()?;
        ensure!(
            pass.as_ref().is_none_or(|p| p.owner == self.owner),
            OriError::new(ErrorCode::Conflict, "different issuing owner")
        );
        Ok(pass)
    }

    fn require_unused(&self, key: &str) -> Result<()> {
        ensure!(
            self.pass(key)?.is_none(),
            OriError::new(ErrorCode::Conflict, "pass key already used")
        );
        Ok(())
    }

    fn reserve(
        &self,
        instance: i64,
        key: &str,
        assignment: &str,
        author: &Author,
    ) -> Result<String> {
        let (used, cap, expired): (i64, Option<i64>, bool) = self.db.query_row(
            "SELECT used,cap,coalesce(deadline<=strftime('%Y-%m-%dT%H:%M:%SZ','now'),0)
             FROM work_budgets WHERE owner=?",
            [self.root],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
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
        self.db.execute(
            "INSERT INTO work_passes VALUES(?,?,?,?,?,?,NULL,1)",
            params![self.root, self.owner, instance, key, round, assignment],
        )?;
        self.db.execute(
            "UPDATE work_budgets SET used=?,rev=? WHERE owner=?",
            params![round, revision(self.db)?, self.root],
        )?;
        event(
            self.db,
            self.owner,
            author,
            &json!({"type":"flow_pass_reserve","key":key,"round":round,"assignment":assignment}),
            None,
        )?;
        Ok(format!("reserved round {round} {key}"))
    }

    fn finish(&self, pass: &Pass, finish: Finish<'_>, author: &Author) -> Result<String> {
        let Finish {
            key,
            outcome,
            note,
            next,
        } = finish;
        self.db.execute(
            "UPDATE work_passes SET active=0,outcome=? WHERE budget=? AND key=?",
            params![outcome, self.root, key],
        )?;
        self.db.execute(
            "UPDATE work_budgets SET rev=? WHERE owner=?",
            params![revision(self.db)?, self.root],
        )?;
        let mut edits = Vec::new();
        if note.is_some() || next.is_some() {
            let mut data = row_data(self.db, self.owner)?;
            if let Some(text) = note {
                edits.push(append_note(&mut data, text, author)?);
            }
            if let Some(next) = next {
                let fields = if data["next"] != *next {
                    vec!["next"]
                } else {
                    Vec::new()
                };
                data["next"] = next.clone();
                edits
                    .push(json!({"type":"updated","patch":{"next":next},"timeline_fields":fields}));
            }
            store(self.db, self.owner, data)?;
        }
        event(
            self.db,
            self.owner,
            author,
            &json!({"type":"flow_pass_finish","key":key,"round":pass.round,"assignment":pass.assignment,"outcome":outcome}),
            None,
        )?;
        for edit in edits {
            event(self.db, self.owner, author, &edit, None)?;
        }
        Ok(format!("finished round {} {key}", pass.round))
    }

    fn task_revision(&self) -> Result<i64> {
        Ok(self.db.query_row(
            "SELECT revision FROM work_nodes WHERE id=?",
            [self.owner],
            |r| r.get(0),
        )?)
    }

    fn reply(&self, key: &Value, receipt: String) -> Result<Value> {
        let (initial, used, cap, deadline, rev): (i64, i64, Option<i64>, Option<String>, i64) =
            self.db.query_row(
                "SELECT initial,used,cap,deadline,rev FROM work_budgets WHERE owner=?",
                [self.root],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )?;
        Ok(
            json!({"key":key,"receipt":receipt,"used":used,"adopted":initial,"cap":cap,"deadline":deadline,"revision":rev}),
        )
    }
}

fn pass_input<'a>(args: &'a Value, key: &str, text: &str) -> Result<(&'a str, &'a str)> {
    let key = req(args, key)?;
    ensure!(
        valid_key(key),
        OriError::new(ErrorCode::InvalidArgument, "invalid pass key")
    );
    let text = req(args, text)?;
    ensure!(
        single(text),
        OriError::new(ErrorCode::InvalidArgument, "invalid pass text")
    );
    Ok((key, text))
}
fn running(flow: Option<&Flow>, message: &str) -> Result<i64> {
    flow.filter(|f| f.state == "running")
        .map(|f| f.id)
        .with_context(|| OriError::new(ErrorCode::InvalidTransition, message))
}
fn require_budget(rev: Option<i64>) -> Result<()> {
    ensure!(
        rev.is_some(),
        OriError::new(ErrorCode::Conflict, "budget has not been adopted")
    );
    Ok(())
}
fn require_pass(pass: Option<Pass>) -> Result<Pass> {
    pass.with_context(|| OriError::new(ErrorCode::NotFound, "unknown pass"))
}

fn guarded_instance(db: &Connection, owner: i64, root: i64, expected: &str) -> Result<i64> {
    ensure!(
        owner == root && !historical(db, owner)?,
        OriError::new(
            ErrorCode::Conflict,
            "guarded pass accounting requires an active top-level task"
        )
    );
    verified_start(db, owner)?
        .filter(|start| start.event_id == expected)
        .map(|start| start.instance)
        .with_context(|| {
            OriError::new(
                ErrorCode::Conflict,
                "flow start event changed or could not be verified",
            )
        })
}

fn check_pass_instance(pass: &Pass, guarded: Option<i64>) -> Result<()> {
    ensure!(
        guarded.is_none_or(|instance| pass.flow == Some(instance)),
        OriError::new(ErrorCode::Conflict, "pass belongs to another flow instance")
    );
    Ok(())
}

fn accounting(db: &Connection, tool: &str, args: &Value, owner: i64) -> Result<Value> {
    if tool == "flow_pass_assert_idle" {
        let open = open_subtree_passes(db, owner)?;
        if open["total"].as_i64().unwrap() > 0 {
            bail!(OriError::open_passes(open));
        }
        return Ok(json!({"idle":true,"address":args["task"]}));
    }
    active(db, owner)?;
    let root = top(db, owner)?;
    let guarded = if matches!(tool, "flow_pass_reserve" | "flow_pass_finish")
        && !args["if_flow_start_event"].is_null()
    {
        Some(guarded_instance(
            db,
            owner,
            root,
            req(args, "if_flow_start_event")?,
        )?)
    } else {
        None
    };
    let account = Account { db, owner, root };
    let budget = budget_revision(db, root)?;
    check_rev(args, budget.unwrap_or(0))?;
    let receipt = match tool {
        "flow_budget_adopt" => account.adopt(args, budget.is_some())?,
        "flow_pass_reserve" => {
            require_budget(budget)?;
            let (key, assignment) = pass_input(args, "key", "assignment")?;
            if let Some(pass) = account.pass(key)? {
                check_pass_instance(&pass, guarded)?;
                ensure!(
                    pass.assignment == assignment,
                    OriError::new(ErrorCode::Conflict, "different assignment")
                );
                format!(
                    "already {} round {} {key}",
                    if pass.open { "reserved" } else { "finished" },
                    pass.round
                )
            } else {
                let instance = running(
                    current(db, owner)?.as_ref(),
                    "reserve requires running flow",
                )?;
                account.reserve(instance, key, assignment, &Author::read(&args["author"])?)?
            }
        }
        "flow_pass_finish" => {
            let finish = Finish::read(args)?;
            require_budget(budget)?;
            let pass = require_pass(account.pass(finish.key)?)?;
            check_pass_instance(&pass, guarded)?;
            ensure!(
                pass.outcome.as_deref().is_none_or(|v| v == finish.outcome),
                OriError::new(ErrorCode::Conflict, "different outcome")
            );
            if pass.open {
                check_task_rev(
                    db,
                    owner,
                    args["if_task_revision"].as_i64(),
                    account.task_revision()?,
                )?;
                account.finish(&pass, finish, &Author::read(&args["author"])?)?
            } else {
                format!("already finished round {} {}", pass.round, finish.key)
            }
        }
        _ => bail!(OriError::new(
            ErrorCode::InvalidArgument,
            "unknown pass tool"
        )),
    };
    let mut out = account.reply(&args["key"], receipt)?;
    out["address"] = args["task"].clone();
    if tool == "flow_pass_finish" {
        out["task_revision"] = account.task_revision()?.into();
    }
    Ok(out)
}

fn compound(db: &Connection, project: &str, owner: i64, tool: &str, args: &Value) -> Result<Value> {
    active(db, owner)?;
    let root = top(db, owner)?;
    let account = Account { db, owner, root };
    let flow = current(db, owner)?;
    let budget = budget_revision(db, root)?;
    let flow_rev = flow_revision(db, owner, flow.as_ref().map(|f| f.rev))?;
    for (guard, rev) in [
        ("if_flow_revision", flow_rev),
        ("if_budget_revision", budget.unwrap_or(0)),
    ] {
        ensure!(
            args[guard].is_null() || args[guard].as_i64() == Some(rev),
            OriError::revision(rev, None)
        );
    }
    if !args["if_task_revision"].is_null() {
        let expected = args["if_task_revision"]
            .as_i64()
            .context("invalid_argument: expected task revision")?;
        check_task_rev(db, owner, Some(expected), account.task_revision()?)?;
    }

    let task = owners::identifier(db, owner)?;
    let author = Author::read(&args["author"])?;
    let (key, assignment) = pass_input(
        args,
        if tool == "flow_start_pass" {
            "key"
        } else {
            "next_key"
        },
        "assignment",
    )?;
    let instance = if tool == "flow_start_pass" {
        ensure!(
            root == owner,
            OriError::new(ErrorCode::InvalidArgument, "budget requires a root task")
        );
        account.require_unused(key)?;
        let (_, instance) = transition(
            db,
            owner,
            flow,
            "flow_start",
            &json!({"task":task}),
            &author,
        )?;
        account.adopt(args, budget.is_some())?;
        instance
    } else {
        let instance = running(flow.as_ref(), "advance requires running flow")?;
        require_budget(budget)?;
        let finish = Finish::read(args)?;
        ensure!(
            finish.key != key,
            OriError::new(ErrorCode::Conflict, "next pass key must differ")
        );
        let pass = require_pass(account.pass(finish.key)?)?;
        ensure!(
            pass.open && pass.flow == Some(instance),
            OriError::new(
                ErrorCode::Conflict,
                "source pass is not open in the current flow"
            )
        );
        account.require_unused(key)?;
        account.finish(&pass, finish, &author)?;
        instance
    };
    let receipt = account.reserve(instance, key, assignment, &author)?;
    let mut receipt = account.reply(&json!(key), receipt)?;
    receipt["task_revision"] = account.task_revision()?.into();
    receipt["project"] = project.into();
    receipt["task_id"] = task.clone().into();
    let mut flow = status(db, project, owner, root, json!(task))?;
    flow.as_object_mut().unwrap().remove("address");
    flow["project"] = project.into();
    flow["task_id"] = task.into();
    Ok(json!({"flow":flow,"receipt":receipt}))
}

pub(super) fn single(s: &str) -> bool {
    !s.trim().is_empty() && !s.chars().any(char::is_control)
}
pub(super) fn valid_key(s: &str) -> bool {
    s.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}
