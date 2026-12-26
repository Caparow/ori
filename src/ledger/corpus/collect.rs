use super::*;
use crate::search::{Change, Entry, Source};
use serde_json::Value;
use std::path::Path;

pub(super) struct Family {
    pub name: &'static str,
    pub table: &'static str,
    key: &'static str,
}

pub(super) const FAMILIES: &[Family] = &[
    Family {
        name: "entry",
        table: "work_nodes",
        key: "@id",
    },
    Family {
        name: "decision",
        table: "task_questions",
        key: "@owner",
    },
    Family {
        name: "status",
        table: "entry_status_history",
        key: "@id",
    },
    Family {
        name: "event",
        table: "work_events",
        key: "@id",
    },
    Family {
        name: "artifact",
        table: "artifact_names",
        key: "json_array(@owner,@name)",
    },
];

pub(in crate::ledger) fn install(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE corpus_origin(epoch TEXT NOT NULL); INSERT INTO corpus_origin VALUES(hex(randomblob(16)));
        CREATE TABLE corpus_changes(seq INTEGER PRIMARY KEY, family TEXT NOT NULL, source_key TEXT NOT NULL, UNIQUE(family,source_key));")?;
    for family in FAMILIES {
        install_triggers(db, family.name, family)?;
    }
    install_tag_triggers(db)?;
    db.execute_batch("CREATE TRIGGER corpus_question_title AFTER UPDATE OF data ON work_nodes WHEN NEW.kind='decision' BEGIN
      INSERT INTO corpus_changes(family,source_key) VALUES('decision',CAST(NEW.id AS TEXT))
      ON CONFLICT(family,source_key) DO UPDATE SET seq=(SELECT coalesce(max(seq),0)+1 FROM corpus_changes); END;")?;
    Ok(())
}

pub(in crate::ledger) fn install_tag_triggers(db: &Connection) -> Result<()> {
    install_triggers(
        db,
        "tag",
        &Family {
            name: "entry",
            table: "task_tags",
            key: "CAST(@owner AS TEXT)",
        },
    )
}

fn install_triggers(db: &Connection, trigger: &str, family: &Family) -> Result<()> {
    for (op, refs) in [
        ("INSERT", &["NEW"][..]),
        ("UPDATE", &["OLD", "NEW"][..]),
        ("DELETE", &["OLD"][..]),
    ] {
        let mut body = String::new();
        for reference in refs {
            let key = family.key.replace('@', &format!("{reference}."));
            let changed = if op == "UPDATE" && *reference == "OLD" {
                format!(" WHERE {key} IS NOT {}", family.key.replace('@', "NEW."))
            } else {
                String::new()
            };
            body.push_str(&format!("INSERT INTO corpus_changes(family,source_key) SELECT '{}',{key}{changed}
                 ON CONFLICT(family,source_key) DO UPDATE SET seq=(SELECT coalesce(max(seq),0)+1 FROM corpus_changes);",family.name));
        }
        db.execute_batch(&format!(
            "CREATE TRIGGER corpus_{}_{} AFTER {} ON {} BEGIN {} END;",
            trigger, op, op, family.table, body
        ))?;
    }
    Ok(())
}

impl Family {
    pub(super) fn keys(
        &self,
        db: &Connection,
        after: i64,
        limit: i64,
    ) -> Result<Vec<(i64, String)>> {
        if self.name == "artifact" {
            return Ok(db
                .prepare_cached(
                    "SELECT v.revision,json_array(v.owner,v.name)
                FROM artifact_versions v WHERE v.revision>? AND v.revision=(SELECT max(revision)
                FROM artifact_versions WHERE owner=v.owner AND name=v.name)
                ORDER BY v.revision LIMIT ?",
                )?
                .query_map(params![after, limit], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?);
        }
        let filter = match self.name {
            "decision" | "status" => return Ok(Vec::new()),
            "event" => {
                "AND json_extract(event,'$.type') IN ('log','task_link','task_unlink','move')"
            }
            _ => "",
        };
        let sql = format!(
            "SELECT rowid,CAST({} AS TEXT) FROM {} WHERE rowid>? {filter} ORDER BY rowid LIMIT ?",
            self.key.replace('@', ""),
            self.table
        );
        Ok(db
            .prepare(&sql)?
            .query_map(params![after, limit], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?)
    }
}

fn string(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn timestamp(value: &Value) -> Result<Option<i64>> {
    value
        .as_str()
        .map(|s| Ok(chrono::DateTime::parse_from_rfc3339(s)?.timestamp_micros()))
        .transpose()
}

impl Source {
    fn attributed(mut self, author: &Value) -> Self {
        self.agent = string(&author["agent"]);
        self.session = string(&author["session"]);
        self
    }

    fn push(&self, out: &mut Vec<Self>, field: &'static str, value: &str) {
        if value.is_empty() {
            return;
        }
        debug_assert!(crate::vocabulary::SEARCH_FIELDS.contains(&field));
        out.push(Source {
            part: format!("{}{field}", self.part),
            field,
            text: value.into(),
            ..self.clone()
        });
    }

    fn value(&self, out: &mut Vec<Self>, field: &'static str, value: &Value) {
        if let Some(text) = value.as_str() {
            self.push(out, field, text);
        } else if let Some(values) = value.as_array() {
            for (i, v) in values.iter().enumerate() {
                let mut source = self.clone();
                source.part.push_str(&format!("{i}:"));
                source.value(out, field, v);
            }
        }
    }

    fn author(&self, out: &mut Vec<Self>, value: &Value) {
        for (field, key) in [
            ("author", "kind"),
            ("agent", "agent"),
            ("session", "session"),
        ] {
            self.value(out, field, &value[key]);
        }
    }
}

pub(super) fn log(owner: i64, key: &str) -> Source {
    Source {
        owner,
        kind: "log",
        label: "Task log".into(),
        location: key.into(),
        revision: key.into(),
        history: true,
        state: "ready",
        ..Default::default()
    }
}

pub(super) fn read(db: &Connection, project: &str, family: &str, key: &str) -> Result<Change> {
    let mut change = Change {
        family: family.into(),
        key: key.into(),
        entry: None,
        sources: vec![],
    };
    let out = &mut change.sources;
    match family {
        "entry" => change.entry = entry(db, key, out)?,
        "event" => {
            let mut stmt =
                db.prepare_cached("SELECT owner,event FROM task_event_content WHERE id=?")?;
            if let Some(row) = stmt.query([key])?.next()? {
                let e: Value = serde_json::from_str(row.get_ref(1)?.as_str()?)?;
                let kind = e["type"].as_str().context("invalid event")?;
                let mut source = Source {
                    owner: row.get(0)?,
                    kind: "history",
                    history: true,
                    label: kind.into(),
                    location: key.into(),
                    revision: key.into(),
                    state: "ready",
                    recorded_at: timestamp(&e["recorded_at"])?,
                    artifact: string(&e["artifact"]["name"]),
                    ..Default::default()
                }
                .attributed(&e["author"]);
                match kind {
                    "log" => {
                        source = Source {
                            agent: source.agent,
                            session: source.session,
                            artifact: source.artifact,
                            recorded_at: source.recorded_at,
                            ..log(source.owner, key)
                        };
                        source.value(out, "log", &e["text"]);
                        for key in crate::vocabulary::REVIEW_FIELDS {
                            source.value(out, key, &e["review"][key]);
                        }
                        source.value(out, "working_revision", &e["working_revision"]);
                        source.value(out, "evidence", &e["evidence"]);
                        source.author(out, &e["author"]);
                    }
                    "move" => {
                        if e["source_project"].is_string() {
                            source.value(out, "origin", &e["source_project"]);
                            source.value(out, "destination", &e["destination_project"]);
                            source.part = "parent:".into();
                        }
                        source.value(out, "origin", &e["source_parent"]);
                        source.value(out, "destination", &e["destination_parent"]);
                        source.part = "id:".into();
                        source.value(out, "origin", &e["source_id"]);
                        source.value(out, "destination", &e["destination_id"]);
                    }
                    "task_link" | "task_unlink" => {
                        source.value(out, "relation", &e["link"]["relation"]);
                        source.value(out, "origin", &e["link"]["source"]);
                        source.value(out, "target", &e["link"]["target"]);
                    }
                    _ => {}
                }
            }
        }
        "artifact" => artifacts(db, project, key, out)?,
        _ => anyhow::bail!("unknown corpus source family {family}"),
    }
    Ok(change)
}

fn artifacts(db: &Connection, project: &str, key: &str, out: &mut Vec<Source>) -> Result<()> {
    let (owner, name): (i64, String) = serde_json::from_str(key)?;
    let mut stmt=db.prepare_cached("SELECT v.location,v.sha256,v.revision,v.revision IS NOT n.revision FROM artifact_versions v LEFT JOIN artifact_names n USING(owner,name) WHERE v.owner=? AND v.name=? ORDER BY v.revision")?;
    let mut rows = stmt.query(params![owner, name])?;
    while let Some(row) = rows.next()? {
        let location: String = row.get(0)?;
        let hash: Option<String> = row.get(1)?;
        let revision = row.get::<_, i64>(2)?.to_string();
        let history: bool = row.get(3)?;
        let storage = if hash.is_some() {
            "managed"
        } else if url::Url::parse(&location).is_ok() {
            "url"
        } else {
            "linked"
        };
        let mut source = Source {
            part: if history {
                format!("{revision}:")
            } else {
                String::new()
            },
            kind: "artifact",
            owner,
            label: name.clone(),
            artifact: Some(name.clone()),
            storage: Some(storage),
            location: location.clone(),
            revision,
            history,
            state: "ready",
            ..Default::default()
        };
        source.push(out, "name", &name);
        source.push(out, "location", &location);
        if storage != "url" {
            if let Some(filename) = Path::new(&location).file_name().and_then(|s| s.to_str()) {
                source.push(out, "filename", filename);
            }
            if !history {
                source.disk = super::super::artifacts::files::absolute(
                    Path::new(project),
                    &location,
                    hash.is_some(),
                );
                source.expected_hash = hash.unwrap_or_default();
                source.part = "file".into();
                source.kind = "file";
                source.field = "file";
                source.state = "pending";
                out.push(source);
            }
        }
    }
    Ok(())
}

struct Event {
    id: i64,
    data: Value,
    recorded_at: Option<i64>,
}
impl Event {
    fn kind(&self) -> &str {
        self.data["type"].as_str().unwrap_or("")
    }
    fn source(&self, base: &Source) -> Source {
        Source {
            kind: "history",
            part: format!("event:{}:", self.id),
            label: self.kind().into(),
            location: self.id.to_string(),
            revision: self.id.to_string(),
            history: true,
            recorded_at: self.recorded_at,
            artifact: string(&self.data["artifact"]["name"]),
            ..base.clone()
        }
        .attributed(&self.data["author"])
    }
}

fn entry(db: &Connection, key: &str, out: &mut Vec<Source>) -> Result<Option<Entry>> {
    let [flow_state, wait_key] = work::FLOW_COLUMNS;
    let flow_join = work::CURRENT_FLOW_JOIN;
    let mut stmt=db.prepare_cached(&format!("SELECT n.id,n.parent,n.kind,t.public_id,n.revision,n.archived,n.data,q.options,q.answer,{flow_state},{wait_key}
        FROM work_nodes n JOIN task_ids t ON t.owner=n.id LEFT JOIN task_questions q ON q.owner=n.id
        {flow_join} WHERE n.id=?"))?;
    let mut rows = stmt.query([key])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let owner: i64 = row.get(0)?;
    let kind: String = row.get(2)?;
    let label: String = row.get(3)?;
    let data: Value = serde_json::from_str(row.get_ref(6)?.as_str()?)?;
    let title = data["title"].as_str().context("invalid title")?.to_owned();
    let status = data["status"]
        .as_str()
        .context("invalid status")?
        .to_owned();
    let finding = &data["finding"];
    let options = row
        .get::<_, Option<String>>(7)?
        .map(|s| serde_json::from_str::<Value>(&s))
        .transpose()?;
    let answer: Option<String> = row.get(8)?;
    let mut events = Vec::new();
    let mut stmt=db.prepare_cached("SELECT id,event FROM work_events WHERE owner=? AND json_extract(event,'$.type') NOT IN ('log','task_link','task_unlink','move') ORDER BY id")?;
    let mut rows = stmt.query([owner])?;
    while let Some(r) = rows.next()? {
        let data: Value = serde_json::from_str(r.get_ref(1)?.as_str()?)?;
        events.push(Event {
            id: r.get(0)?,
            recorded_at: timestamp(&data["recorded_at"])?,
            data,
        });
    }
    let created = events.iter().find(|e| e.kind() == "created");
    let base = Source {
        owner,
        kind: "entry",
        label: title.clone(),
        location: label.clone(),
        revision: row.get::<_, i64>(4)?.to_string(),
        state: "ready",
        recorded_at: created.and_then(|e| e.recorded_at),
        ..Default::default()
    }
    .attributed(&data["author"]);
    base.push(out, "id", &label);
    base.push(out, "type", &kind);
    let tags = work::tags::for_owner(db, owner)?;
    if !tags.is_empty() {
        let mut current = base.clone();
        if let Some(event) = events.iter().rev().find(|event| match event.kind() {
            "updated" => {
                event.data["tags_added"].is_array() || event.data["tags_removed"].is_array()
            }
            "created" | "import" => true,
            _ => false,
        }) {
            current.recorded_at = event.recorded_at;
            current = current.attributed(&event.data["author"]);
        }
        current.push(out, "tag", &format!("#{}", tags.join(" #")));
    }
    base.value(out, "requirements", &data["requirements"]);
    base.author(out, &data["author"]);
    let decision = options.is_some();
    edits(&base, &data, options.as_ref(), &events, out);
    if let Some(answer) = &answer {
        let mut current = base.clone();
        current.kind = "decision";
        current.part = "answer:".into();
        if let Some(event) = events.iter().rev().find(|e| e.kind() == "task_answer") {
            current = current.attributed(&event.data["author"]);
            current.recorded_at = event.recorded_at;
            current.author(out, &event.data["author"]);
            current.value(out, "reason", &event.data["reason"]);
        }
        current.push(out, "answer", answer);
    }
    let notes = data["notes"].as_array().context("invalid notes")?;
    let mut added = events.iter().rev().filter(|e| e.kind() == "note");
    for (i, note) in notes.iter().enumerate().rev() {
        let s = Source {
            part: format!("note:{i}:"),
            recorded_at: added.next().and_then(|e| e.recorded_at),
            ..base.clone()
        }
        .attributed(&note["author"]);
        s.push(
            out,
            "note",
            note["text"].as_str().context("invalid stored note text")?,
        );
        s.author(out, &note["author"]);
    }
    statuses(db, &base, out)?;
    flows(db, &base, &events, out)?;
    Ok(Some(Entry {
        tags,
        parent: row.get(1)?,
        kind,
        label,
        title,
        status,
        archived: row.get(5)?,
        assignee: string(&data["assignee"]),
        blocking: finding["blocking"].as_bool(),
        severity: string(&finding["severity"]),
        finding_status: string(&finding["status"]),
        decision_state: decision.then_some(if answer.is_some() { "answered" } else { "open" }),
        flow_state: row.get(9)?,
        wait_key: row.get(10)?,
    }))
}

fn edits(
    base: &Source,
    data: &Value,
    options: Option<&Value>,
    events: &[Event],
    out: &mut Vec<Source>,
) {
    let finding = &data["finding"];
    let mut fields = vec![
        (
            "title",
            if options.is_some() {
                "question"
            } else {
                "title"
            },
            &data["title"],
        ),
        ("desc", "description", &data["desc"]),
        ("references", "reference", &data["references"]),
        ("kind", "finding_kind", &finding["kind"]),
        ("finding_status", "finding_status", &finding["status"]),
    ];
    for k in [
        "next",
        "acceptance",
        "position",
        "assignee",
        "working_revision",
        "pr_url",
        "disposition",
    ] {
        fields.push((k, k, &data[k]));
    }
    for k in crate::vocabulary::REVIEW_FIELDS {
        fields.push((k, k, &data["review"][k]));
    }
    for k in ["severity", "affected", "evidence"] {
        fields.push((k, k, &finding[k]));
    }
    if let Some(choices) = options {
        fields.push(("options", "option", choices));
    }
    // Only the last edit of a field can be the origin of its current value.
    for (key, field, value) in fields {
        let mut current = base.clone();
        if matches!(field, "question" | "option") {
            current.kind = "decision";
        }
        let mut latest = true;
        for event in events.iter().rev() {
            let old = match event.kind() {
                "reopen" if key == "next" => &event.data["next"],
                "updated" => &event.data["patch"][key],
                "created" if crate::vocabulary::REVIEW_FIELDS.contains(&key) => {
                    &event.data["review"][key]
                }
                "created" if key == "evidence" => &event.data["evidence"],
                "created" if field == "question" => &event.data["question"],
                "archive" if key == "disposition" => &event.data["disposition"],
                _ => continue,
            };
            if old.is_null() {
                continue;
            }
            if latest && old == value {
                current.recorded_at = event.recorded_at;
                current = current.attributed(&event.data["author"]);
                if field == "evidence" {
                    current.artifact = string(&event.data["artifact"]["name"]);
                }
            } else {
                event.source(base).value(out, field, old);
            }
            latest = false;
        }
        current.value(out, field, value);
    }
    let mut answered = false;
    for event in events.iter().rev() {
        let e = &event.data;
        let s = event.source(base);
        match event.kind() {
            "task_answer" if !answered => {
                answered = true;
            }
            "task_answer" => {
                s.value(out, "answer", &e["answer"]);
                s.value(out, "reason", &e["reason"]);
                s.author(out, &e["author"]);
            }
            "task_reopen" | "archive" | "reopen" => {
                answered |= event.kind() == "task_reopen";
                s.value(out, "reason", &e["reason"]);
                s.author(out, &e["author"]);
            }
            "updated" => {
                if e["new_status"].is_null() {
                    s.value(out, "reason", &e["patch"]["reason"]);
                }
                s.author(out, &e["author"]);
            }
            _ => {}
        }
    }
}

fn statuses(db: &Connection, base: &Source, out: &mut Vec<Source>) -> Result<()> {
    let mut stmt=db.prepare_cached("SELECT h.id,h.previous_status,h.new_status,h.description,h.recorded_at,json_extract(e.event,'$.author'),json_extract(e.event,'$.type')
        FROM entry_status_history h LEFT JOIN work_events e ON e.id=h.source_event WHERE h.entry_id=? ORDER BY h.id DESC")?;
    let mut rows = stmt.query([base.owner])?;
    let mut history = false;
    while let Some(row) = rows.next()? {
        let id = row.get::<_, i64>(0)?.to_string();
        let new: String = row.get(2)?;
        let author = row
            .get::<_, Option<String>>(5)?
            .map(|v| serde_json::from_str::<Value>(&v))
            .transpose()?
            .unwrap_or_default();
        let mut s = Source {
            kind: "status",
            label: new.clone(),
            part: format!("status:{id}:"),
            location: id.clone(),
            revision: id,
            history,
            recorded_at: timestamp(&Value::from(row.get::<_, Option<String>>(4)?))?,
            ..base.clone()
        }
        .attributed(&author);
        s.push(out, "status", &new);
        s.history = true;
        if let Some(prev) = row.get::<_, Option<String>>(1)? {
            s.push(out, "previous_status", &prev);
        }
        if !matches!(
            row.get::<_, Option<String>>(6)?.as_deref(),
            Some("archive" | "reopen" | "task_answer" | "task_reopen")
        ) && let Some(description) = row.get::<_, Option<String>>(3)?
        {
            s.push(out, "status_description", &description);
        }
        history = true;
    }
    Ok(())
}

fn flows(db: &Connection, base: &Source, events: &[Event], out: &mut Vec<Source>) -> Result<()> {
    // Imported pass rows have a budget but may have no corresponding event.
    let budget = db
        .prepare_cached("SELECT deadline FROM work_budgets WHERE owner=?")?
        .query_row([base.owner], |r| r.get::<_, Option<String>>(0))
        .optional()?;
    if budget.is_none() && !events.iter().any(|e| e.kind().starts_with("flow_")) {
        return Ok(());
    }
    let mut stmt = db.prepare_cached(
        "SELECT id,current,rev,data FROM work_flows WHERE owner=? ORDER BY id DESC",
    )?;
    let mut rows = stmt.query([base.owner])?;
    let mut transitions = events
        .iter()
        .rev()
        .filter(|e| e.data["instance"].is_number())
        .peekable();
    while let Some(row) = rows.next()? {
        let current: bool = row.get(1)?;
        let data: Value = serde_json::from_str(row.get_ref(3)?.as_str()?)?;
        let mut s = Source {
            kind: "flow",
            part: format!("flow:{}:", row.get::<_, i64>(0)?),
            revision: row.get::<_, i64>(2)?.to_string(),
            recorded_at: transitions.peek().and_then(|e| e.recorded_at),
            history: !current,
            ..base.clone()
        }
        .attributed(&Value::Null);
        s.value(out, "state", &data["state"]);
        s.value(out, "outcome", &data["outcome"]);
        s.value(out, "wait_key", &data["wait"]["key"]);
        s.value(out, "wait_reason", &data["wait"]["reason"]);
        let mut pending = [("checkpoint", s.clone()), ("next", s.clone())];
        let mut newer = &data;
        while let Some(event) = transitions.next() {
            let before = &event.data["previous"];
            s = event.source(base);
            s.kind = "flow";
            s.value(out, "result", &event.data["result"]);
            s.recorded_at = transitions.peek().and_then(|e| e.recorded_at);
            for (key, source) in &mut pending {
                if before[*key] != newer[*key] {
                    source.recorded_at = event.recorded_at;
                    source.value(out, key, &newer[*key]);
                    *source = s.clone();
                }
            }
            if before.is_null() {
                newer = before;
                break;
            }
            s.value(out, "state", &before["state"]);
            if before["wait"] != newer["wait"] {
                s.value(out, "wait_key", &before["wait"]["key"]);
                s.value(out, "wait_reason", &before["wait"]["reason"]);
            }
            newer = before;
        }
        for (key, source) in pending {
            source.value(out, key, &newer[key]);
        }
    }
    if let Some(Some(deadline)) = budget {
        let s = Source {
            kind: "flow",
            recorded_at: events
                .iter()
                .find(|e| e.kind() == "flow_budget_adopt")
                .and_then(|e| e.recorded_at),
            ..base.clone()
        }
        .attributed(&Value::Null);
        s.push(out, "deadline", &deadline);
    }
    let mut stmt = db.prepare_cached(
        "SELECT rowid,key,assignment,outcome,active FROM work_passes WHERE owner=? ORDER BY rowid",
    )?;
    let mut rows = stmt.query([base.owner])?;
    while let Some(row) = rows.next()? {
        let key = row.get_ref(1)?.as_str()?;
        let at = |kind| {
            events
                .iter()
                .rev()
                .find(|e| e.kind() == kind && e.data["key"] == key)
                .and_then(|e| e.recorded_at)
        };
        let mut s = Source {
            kind: "pass",
            part: format!("pass:{}:", row.get::<_, i64>(0)?),
            history: !row.get::<_, bool>(4)?,
            recorded_at: at("flow_pass_reserve"),
            ..base.clone()
        }
        .attributed(&Value::Null);
        s.push(out, "pass_key", key);
        s.push(out, "assignment", row.get_ref(2)?.as_str()?);
        if let Some(result) = row.get::<_, Option<String>>(3)? {
            s.recorded_at = at("flow_pass_finish");
            s.push(out, "outcome", &result);
        }
    }
    Ok(())
}
