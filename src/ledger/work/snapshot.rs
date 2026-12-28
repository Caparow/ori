use super::*;
use crate::ledger::snapshot_schema::*;
use crate::vocabulary::{ARCHIVE_DISPOSITIONS, CLOSE_DISPOSITIONS};

pub(in crate::ledger) fn lookup(db: &Connection, id: &str) -> Result<i64> {
    db.prepare_cached("SELECT owner FROM snapshot_rows WHERE local=? AND owner IS NOT NULL")?
        .query_row([id], |row| row.get(0))
        .optional()?
        .with_context(|| format!("unknown entry {id}"))
}

fn pin(db: &Connection, id: &str) -> Result<Value> {
    let raw: String = db
        .prepare_cached("SELECT pin FROM snapshot_rows WHERE local=? AND pin IS NOT NULL")?
        .query_row([id], |r| r.get(0))
        .optional()?
        .with_context(|| format!("unknown artifact {id}"))?;
    Ok(serde_json::from_str(&raw)?)
}

pub(in crate::ledger) fn entry(db: &Connection, e: &Entry) -> Result<()> {
    let parent = e
        .parent
        .as_deref()
        .map(|p| lookup(db, p).context("entry.parent"))
        .transpose()?
        .unwrap_or(0);
    let archived = if parent == 0 {
        e.archived.unwrap_or(false)
    } else {
        ensure!(e.archived.is_none(), "archived is only allowed on roots");
        db.query_row(
            "SELECT archived FROM work_nodes WHERE id=?",
            [parent],
            |r| r.get(0),
        )?
    };
    let disposition = e.disposition.as_deref();
    if archived && parent == 0 {
        ensure!(
            e.kind == "task"
                && e.status == "closed"
                && disposition.is_some_and(|d| ARCHIVE_DISPOSITIONS.contains(&d)),
            "archived roots require a closed task and archive disposition"
        );
    } else if let Some(value) = disposition {
        ensure!(
            e.status == "closed" && CLOSE_DISPOSITIONS.contains(&value),
            "invalid close disposition"
        );
    }
    ensure!(
        flow::single(&e.title),
        "expected a nonblank single-line title"
    );
    status::check(&e.status)?;
    let mut data = new_data(&e.title, e.desc.as_deref().unwrap_or(""), &e.status);
    data["author"] = json!(e.author);
    data["disposition"] = json!(disposition);
    if let Some(reqs) = &e.requirements {
        ensure!(
            reqs.iter().all(|r| !r.trim().is_empty()),
            "blank requirement"
        );
        data["requirements"] = json!(reqs);
    }
    if let Some(f) = &e.finding {
        for (field, value, allowed) in [
            (
                "status",
                f.status.as_deref(),
                crate::vocabulary::FINDING_STATUSES,
            ),
            (
                "severity",
                f.severity.as_deref(),
                crate::vocabulary::FINDING_SEVERITIES,
            ),
        ] {
            ensure!(
                value.is_none_or(|v| allowed.contains(&v)),
                "finding.{field}: expected {}",
                allowed.join(", ")
            );
        }
        ensure!(
            matches!(
                (e.kind.as_str(), f.kind.as_str()),
                ("defect", "defect") | ("backlog_item", "proposal" | "improvement")
            ),
            "invalid finding kind"
        );
        data["finding"] = json!(f);
        data["finding"]
            .as_object_mut()
            .context("expected finding")?
            .remove("affected");
    } else {
        ensure!(
            !matches!(e.kind.as_str(), "defect" | "backlog_item"),
            "missing finding"
        );
    }
    let public_id = tasks::next_id(db, &e.kind)?;
    let id = insert_generated_node(db, parent, &e.kind, &public_id, &data)?;
    if let Some(values) = &e.tags {
        tags::replace(db, id, &crate::vocabulary::normalize(values, true)?)?;
    }
    db.execute(
        "UPDATE snapshot_rows SET owner=? WHERE local=?",
        params![id, e.id],
    )?;
    if archived {
        db.execute("UPDATE work_nodes SET archived=1 WHERE id=?", [id])?;
    }
    ensure!(
        (e.kind == "decision") == e.decision.is_some(),
        "decision fields must match entry type"
    );
    if let Some(d) = &e.decision {
        ensure!(
            (e.status == "closed") == d.answer.is_some(),
            "closed decision requires answer"
        );
        decisions::create(db, id, &json!({"options":d.options}))?;
    }
    Ok(())
}

fn answer<'a>(db: &Connection, owner: i64, e: &'a Entry) -> Result<Option<(&'a Author, Value)>> {
    let Some(d) = &e.decision else {
        return Ok(None);
    };
    let Some(a) = &d.answer else { return Ok(None) };
    let (answer, option) = match &a.value {
        Choice::Text(text) => (text, None),
        Choice::Index(n) => (
            n.checked_sub(1)
                .and_then(|i| d.options.get(i))
                .context("answer option out of range")?,
            Some(*n),
        ),
    };
    ensure!(!answer.trim().is_empty(), "empty decision answer");
    db.execute(
        "UPDATE task_questions SET answer=? WHERE owner=?",
        params![answer, owner],
    )?;
    Ok(Some((
        &a.author,
        json!({"type":"task_answer","question":e.title,"description":e.title,"answer":answer,"option":option,
        "new_status":"closed","reason":a.reason,"recorded_at":instant(&a.recorded_at)?}),
    )))
}

fn history(db: &Connection, id: i64, e: &Entry) -> Result<()> {
    let mut answer = answer(db, id, e)?;
    let initial;
    let history = if let Some(h) = e.history.as_deref() {
        h
    } else if let Some(a) = e.decision.as_ref().and_then(|d| d.answer.as_ref()) {
        initial = [Transition {
            status: e.status.clone(),
            recorded_at: a.recorded_at.clone(),
            reason: None,
            author: a.author.clone(),
        }];
        &initial
    } else {
        return Ok(());
    };
    ensure!(
        history.last().is_some_and(|h| h.status == e.status),
        "history must end at current status"
    );
    db.execute("DELETE FROM entry_status_history WHERE entry_id=?", [id])?;
    let mut previous = None;
    let mut last = String::new();
    for (index, h) in history.iter().enumerate() {
        let at = instant(&h.recorded_at)?;
        status::check(&h.status)?;
        ensure!(
            at >= last && previous != Some(h.status.as_str()),
            "history must be chronological with distinct adjacent statuses"
        );
        let mut change = if index + 1 == history.len()
            && let Some((author, a)) = answer.take()
        {
            ensure!(
                a["recorded_at"] == at
                    && author == &h.author
                    && (h.reason.is_none() || a["reason"] == json!(h.reason)),
                "final history row conflicts with answer"
            );
            a
        } else {
            json!({"type":if index==0{"created"}else{"updated"},"recorded_at":at,
                "status":h.status,"new_status":h.status,"reason":h.reason,"description":h.reason,"title":e.title,"patch":{"status":h.status}})
        };
        change["previous_status"] = json!(previous);
        let event = write_event(db, id, &h.author, &change, None, true)?;
        db.execute("INSERT INTO entry_status_history(entry_id,previous_status,new_status,description,recorded_at,source_event) VALUES(?,?,?,?,?,?)",
            params![id,previous,h.status,change["reason"].as_str(),at,event])?;
        previous = Some(h.status.as_str());
        last = at;
    }
    Ok(())
}

fn details(db: &Connection, e: &Entry) -> Result<()> {
    let id = lookup(db, &e.id)?;
    let mut data = row_data(db, id)?;
    let parent = e
        .parent
        .as_deref()
        .map(|p| owners::identifier(db, lookup(db, p).context("entry.parent")?))
        .transpose()?;
    let mut proof = None;
    if let Some(f) = &e.finding {
        if let Some(target) = &f.affected {
            let public = json!(owners::identifier(
                db,
                lookup(db, target).context("finding.affected")?
            )?);
            owners::bind_affected(db, id, &public)?;
        }
        if let Some(key) = &f.artifact {
            let p = pin(db, key).context("finding.artifact")?;
            proof = p["revision"].as_i64();
            data["finding"]["artifact"] = p;
        }
        store(db, id, data.clone())?;
    }
    history(db, id, e)?;
    let event = event(
        db,
        id,
        &e.author,
        &json!({"type":"import","title":e.title,"tags":tags::for_owner(db,id)?, "desc":data["desc"],"status":e.status,
        "parent":parent,"options":e.decision.as_ref().map(|d|&d.options),"artifact":data["finding"]["artifact"]}),
        None,
    )?;
    evidence::bind(db, proof, Some(event), Some(id))
}

pub(in crate::ledger) fn apply(db: &Connection, record: Record) -> Result<()> {
    match record {
        Record::Entry(e) => details(db, &e)?,
        Record::Note {
            owner,
            text,
            author,
            recorded_at,
        } => {
            ensure!(!text.trim().is_empty(), "empty note text");
            let id = lookup(db, &owner).context("note.owner")?;
            let note = json!({"text":text,"author":author});
            db.execute(
                "UPDATE work_nodes SET data=json_insert(data,'$.notes[#]',json(?)) WHERE id=?",
                params![note.to_string(), id],
            )?;
            write_event(
                db,
                id,
                &author,
                &json!({"type":"note","note":{"text":text},"recorded_at":instant(&recorded_at)?}),
                None,
                true,
            )?;
        }
        Record::Log {
            owner,
            text,
            author,
            recorded_at,
            artifact,
        } => {
            let id = lookup(db, &owner).context("log.owner")?;
            ensure!(
                db.query_row(
                    "SELECT parent=0 AND kind='task' FROM work_nodes WHERE id=?",
                    [id],
                    |r| r.get::<_, bool>(0)
                )?,
                "logs require a top-level task"
            );
            let (date, at) = log_date(recorded_at.as_deref())?;
            let proof = artifact
                .as_deref()
                .map(|a| pin(db, a).context("log.artifact"))
                .transpose()?;
            let data = json!({"type":"log","recorded_date":date,"recorded_at":at,"artifact":proof});
            let event = write_event(
                db,
                id,
                &author,
                &data,
                Some(Log {
                    text: &text,
                    source: None,
                }),
                true,
            )?;
            evidence::bind(
                db,
                proof.and_then(|p| p["revision"].as_i64()),
                Some(event),
                None,
            )?;
        }
        Record::Flow {
            owner,
            state,
            checkpoint,
            next,
            wait,
            outcome,
        } => {
            let id = lookup(db, &owner).context("flow.owner")?;
            ensure!(
                crate::vocabulary::FLOW_STATES.contains(&state.as_str())
                    && (state == "waiting") == wait.is_some()
                    && (state == "closed") == outcome.is_some(),
                "inconsistent flow state"
            );
            ensure!(
                outcome.as_deref().is_none_or(|s| !s.trim().is_empty())
                    && wait.as_ref().is_none_or(|w| !w.reason.trim().is_empty()
                        && w.key.as_deref().is_none_or(|k| !k.is_empty())),
                "invalid wait or outcome"
            );
            let rev = revision(db)?;
            let data = json!({"checkpoint":checkpoint,"next":next,"wait":wait,"outcome":outcome});
            ensure!(db.execute(
                "INSERT INTO work_flows(owner,current,state,rev,data) VALUES(?,1,?,?,?) ON CONFLICT DO NOTHING",
                params![id, state, rev, data.to_string()],
            )?==1, "duplicate flow owner");
            if let Some(key) = wait.and_then(|w| w.key) {
                db.execute(
                    "INSERT INTO work_wait_keys VALUES(?,?)",
                    params![key, db.last_insert_rowid()],
                )?;
            }
        }
        Record::Budget {
            owner,
            initial,
            used,
            cap,
            deadline,
        } => {
            let id = lookup(db, &owner).context("budget.owner")?;
            ensure!(
                id == top(db, id)?
                    && initial >= 0
                    && used >= initial
                    && cap.is_none_or(|v| v >= used),
                "invalid budget owner or totals"
            );
            ensure!(
                deadline.as_deref().is_none_or(flow::valid_deadline),
                "deadline: expected YYYY-MM-DDTHH:MM:SSZ"
            );
            db.execute(
                "INSERT INTO work_budgets VALUES(?,?,?,?,?,?)",
                params![id, initial, used, cap, deadline, revision(db)?],
            )?;
        }
        Record::Pass {
            owner,
            round,
            key,
            assignment,
            outcome,
        } => {
            let id = lookup(db, &owner).context("pass.owner")?;
            let root = top(db, id)?;
            ensure!(
                flow::valid_key(&key)
                    && flow::single(&assignment)
                    && outcome.as_deref().is_none_or(flow::single),
                "invalid pass key, assignment or outcome"
            );
            let n=db.execute("INSERT INTO work_passes SELECT b.owner,f.owner,f.id,?1,?2,?3,?4,?4 IS NULL FROM work_budgets b,work_flows f WHERE b.owner=?5 AND f.owner=?6 AND f.current=1 AND ?2>b.initial AND ?2<=b.used AND (?4 IS NOT NULL OR f.state<>'closed')",params![key,round,assignment,outcome,root,id])?;
            ensure!(n == 1, "pass requires matching budget, round and flow");
        }
        Record::Artifact(_) => unreachable!(),
    }
    Ok(())
}

pub(in crate::ledger) fn validate(db: &Connection) -> Result<()> {
    let mismatch=db.query_row(
        "SELECT r.line FROM snapshot_rows r JOIN snapshot_rows e ON e.local=json_extract(r.raw,'$.owner')
         JOIN work_budgets b ON b.owner=e.owner
         WHERE r.phase=3 AND json_extract(r.raw,'$.record')='budget'
         AND b.used-b.initial<>(SELECT count(*) FROM work_passes p WHERE p.budget=b.owner) LIMIT 1",
         [], |r|r.get::<_,i64>(0)).optional()?;
    if let Some(line) = mismatch {
        anyhow::bail!("line {line}, budget.used: total disagrees with passes")
    }
    let mut completed=db.prepare("SELECT n.id,r.line FROM work_nodes n JOIN snapshot_rows r ON r.owner=n.id JOIN entry_status s ON s.entry_id=n.id
        WHERE n.archived=0 AND s.status='closed' AND json_extract(n.data,'$.disposition') IS NOT 'rejected'")?;
    for row in completed.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))? {
        let (id, line) = row?;
        status::ensure_completable(db, id).with_context(|| format!("line {line}, status"))?;
    }
    let mut roots = db.prepare(
        "SELECT n.id,json_extract(n.data,'$.disposition'),r.line FROM work_nodes n
         JOIN snapshot_rows r ON r.owner=n.id WHERE n.archived AND n.parent=0",
    )?;
    for root in roots.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })? {
        let (id, disposition, line) = root?;
        flow::ensure_clear(db, id).with_context(|| format!("line {line}, archived"))?;
        if disposition == "completed" {
            for n in subtree(db, id)? {
                if row_data(db, n)?["status"] != "closed" {
                    let child: i64 =
                        db.query_row("SELECT line FROM snapshot_rows WHERE owner=?", [n], |r| {
                            r.get(0)
                        })?;
                    anyhow::bail!(
                        "line {child}, status: completed archive on line {line} requires closed descendants"
                    );
                }
            }
        }
    }
    Ok(())
}
