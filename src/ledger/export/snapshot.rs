use super::archive;
use super::{
    evidence::{Evidence, Inventory},
    read::{Budget, History, Node, Pass, Selection, Source, Task},
};
use crate::ledger::artifacts::files::MAX_LABEL_BYTES;
use crate::{
    export::ExportFormat,
    ledger::{
        artifacts::import::bind_stored, init_project, owners, snapshot_schema::*, snapshot_stage,
        work,
    },
    vocabulary::Author,
};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    io::Write,
};

pub(super) fn write(
    out: &mut impl Write,
    project: &str,
    source: &Source<'_>,
    selection: &Selection,
    inventory: &Inventory,
) -> Result<()> {
    let mut stage = snapshot_stage::open()?;
    let tx = stage.transaction()?;
    init_project(&tx, project, Some("EXPORT"))?;
    serde_json::to_writer(&mut *out, &Header { version: 1 })?;
    writeln!(out)?;
    let mut line = 1;
    // Validate against the importer in a private, disposable database. Only
    // metadata is needed here. File bytes have already been checked and copied.
    let emit = |record: Record| -> Result<()> {
        source.check()?;
        line += 1;
        let raw = serde_json::to_string(&record)?;
        snapshot_stage::insert(&tx, line, &raw, &record)?;
        if let Record::Artifact(file) = &record {
            bind(&tx, file, line)?;
        }
        writeln!(out, "{raw}").map_err(archive::write_error)?;
        Ok(())
    };
    project_rows(source, selection, inventory, emit)
        .and_then(|()| snapshot_stage::apply_records(&tx, || source.check()))
        .map_err(|error| {
            archive::input_error(
                error,
                "Cannot represent this selection in Snapshot v1.",
                "Include the necessary ancestors and evidence, or choose Handoff to preserve the full context.",
            ).into()
        })
}

fn bind(db: &Connection, file: &Artifact, line: i64) -> Result<()> {
    let owner = file
        .owner
        .as_deref()
        .map(|id| work::snapshot::lookup(db, id))
        .transpose()?
        .unwrap_or(0);
    let location = format!("storage/{}/data.bin", file.sha256);
    let pin = bind_stored(
        db,
        owner,
        &file.name,
        &file.author,
        &location,
        file.size,
        &file.sha256,
    )?;
    db.execute(
        "UPDATE snapshot_rows SET pin=? WHERE line=?",
        params![pin.to_string(), line],
    )?;
    Ok(())
}

fn project_rows(
    source: &Source<'_>,
    selection: &Selection,
    inventory: &Inventory,
    mut emit: impl FnMut(Record) -> Result<()>,
) -> Result<()> {
    let mut roots = HashMap::<String, String>::new();
    let mut budgets = Vec::<Budget>::new();
    let mut passes = HashMap::<String, Vec<(String, Pass)>>::new();
    for node in &selection.nodes {
        let mut task = source.task(node, ExportFormat::Snapshot)?;
        let entry = entry(source, node, &mut task, selection, inventory)
            .with_context(|| node.id.clone())?;
        let root = match &entry.parent {
            Some(parent) => roots[parent].clone(),
            None => node.id.clone(),
        };
        roots.insert(node.id.clone(), root.clone());
        let accepts_logs = entry.kind == "task" && entry.parent.is_none();
        emit(Record::Entry(Box::new(entry))).with_context(|| node.id.clone())?;
        if let Some(budget) = task
            .budget
            .filter(|b| b.owner == node.id && root == node.id)
        {
            budgets.push(budget);
        }
        if let Some(flow) = task.flows.into_iter().find(|f| f.current) {
            emit(Record::Flow {
                owner: node.id.clone(),
                state: flow.state,
                checkpoint: serde_json::from_value(flow.data["checkpoint"].clone())?,
                next: serde_json::from_value(flow.data["next"].clone())?,
                wait: serde_json::from_value(flow.data["wait"].clone())?,
                outcome: serde_json::from_value(flow.data["outcome"].clone())?,
            })?;
            for pass in task.passes {
                if pass.flow == Some(flow.id) && pass.budget.as_ref() == Some(&root) {
                    passes
                        .entry(root.clone())
                        .or_default()
                        .push((node.id.clone(), pass));
                }
            }
        }
        source.events(node.owner, |id, event| {
            if let Some(record) = event_record(&node.id, accepts_logs, inventory, id, event)? {
                emit(record)?;
            }
            Ok(())
        })?;
    }
    for b in budgets {
        let mut group = passes.remove(&b.owner).unwrap_or_default();
        group.sort_unstable_by_key(|(_, p)| p.round);
        if !group
            .iter()
            .map(|(_, p)| p.round)
            .eq((b.initial..b.used).map(|n| n + 1))
        {
            continue;
        }
        emit(Record::Budget {
            owner: b.owner,
            initial: b.initial,
            used: b.used,
            cap: b.cap,
            deadline: b.deadline,
        })?;
        for (owner, p) in group {
            emit(Record::Pass {
                owner,
                round: p.round,
                key: p.key,
                assignment: p.assignment,
                outcome: p.outcome,
            })?;
        }
    }
    artifacts(inventory, selection, emit)
}

fn entry(
    source: &Source<'_>,
    node: &Node,
    task: &mut Task,
    selection: &Selection,
    inventory: &Inventory,
) -> Result<Entry> {
    let parent = node.parent.clone().filter(|p| selection.ids.contains(p));
    let data = &mut task.data;
    let status = owners::req(data, "status")?.to_owned();
    let archived = data["archived"] == true;
    if parent.is_none() && node.parent.is_some() {
        ensure!(
            !archived,
            "include the full archived path to its original root"
        );
        ensure!(
            status == "closed" || !owners::historical(source.db, node.owner)?,
            "detaching this entry would reactivate hidden work"
        );
    }
    let decision = task.decision.take().map(decision).transpose()?;
    let answer = decision.as_ref().and_then(|d| d.answer.as_ref());
    let history = history(std::mem::take(&mut task.history), &status, answer);
    let finding = if data["finding"].is_null() {
        None
    } else {
        let mut value = data["finding"].take();
        let file = inventory
            .findings
            .get(&node.owner)
            .map(|v| inventory.files[v].id.clone());
        value["artifact"] = file.into();
        value["affected"] = task
            .affected
            .take()
            .filter(|id| selection.ids.contains(id))
            .into();
        Some(serde_json::from_value(value)?)
    };
    Ok(Entry {
        id: node.id.clone(),
        kind: node.kind.clone(),
        status,
        title: serde_json::from_value(data["title"].take())?,
        desc: serde_json::from_value(data["desc"].take())?,
        author: Author::read(&data["author"]).context("missing task author")?,
        requirements: serde_json::from_value(data["requirements"].take())?,
        tags: Some(std::mem::take(&mut task.tags)),
        archived: parent.is_none().then_some(archived),
        parent,
        disposition: serde_json::from_value(data["disposition"].take())?,
        decision,
        finding,
        history,
    })
}

fn decision(mut value: Value) -> Result<Decision> {
    let options: Vec<String> = serde_json::from_value(value["options"].take())?;
    let answer = if let Some(text) = value["answer"].as_str() {
        let choice = match value["chosen_option"].as_u64() {
            Some(option) => {
                let n = usize::try_from(option)?;
                ensure!(
                    n > 0 && options.get(n - 1).is_some_and(|s| s == text),
                    "invalid decision option"
                );
                Choice::Index(n)
            }
            None => Choice::Text(text.to_owned()),
        };
        Some(Answer {
            value: choice,
            author: Author::read(&value["answerer"])?,
            recorded_at: owners::req(&value, "answered_at")?.to_owned(),
            reason: serde_json::from_value(value["reason"].take())?,
        })
    } else {
        None
    };
    Ok(Decision { options, answer })
}

fn history(
    mut rows: Vec<History>,
    status: &str,
    answer: Option<&Answer>,
) -> Option<Vec<Transition>> {
    if answer.is_some() && rows.last().is_some_and(|h| h.status == "closed") {
        rows.pop();
    }
    let mut values = Vec::new();
    for row in rows {
        let (Some(author), Some(at)) = (row.author, row.recorded_at) else {
            continue;
        };
        values.push(Transition {
            status: row.status,
            recorded_at: instant(&at).ok()?,
            author: Author::read(&author).ok()?,
            reason: row.description,
        });
    }
    if let Some(answer) = answer {
        values.push(Transition {
            status: "closed".into(),
            recorded_at: instant(&answer.recorded_at).ok()?,
            author: answer.author.clone(),
            reason: answer.reason.clone(),
        });
    }
    (values.last()?.status == status
        && values.windows(2).all(|pair| {
            pair[0].recorded_at <= pair[1].recorded_at && pair[0].status != pair[1].status
        }))
    .then_some(values)
}

fn event_record(
    owner: &str,
    accepts_logs: bool,
    inventory: &Inventory,
    id: i64,
    mut event: Value,
) -> Result<Option<Record>> {
    let owner = owner.to_owned();
    match event["type"].as_str() {
        Some("note") => Ok(Some(Record::Note {
            owner,
            author: Author::read(&event["author"])?,
            recorded_at: owners::req(&event, "recorded_at")?.to_owned(),
            text: serde_json::from_value(event["note"]["text"].take())?,
        })),
        Some("log") => {
            let file = inventory.events.get(&id).map(|v| &inventory.files[v]);
            let author = Author::read(&event["author"])?;
            let text: String = serde_json::from_value(event["text"].take())?;
            let time = event["recorded_at"].as_str();
            if accepts_logs {
                return Ok(Some(Record::Log {
                    owner,
                    text,
                    author,
                    recorded_at: time
                        .or_else(|| event["recorded_date"].as_str())
                        .map(str::to_owned),
                    artifact: file.map(|f| f.id.clone()),
                }));
            }
            if let Some(file) = file {
                anyhow::bail!(
                    "{owner} has a log pin to {} that cannot be attached to a note",
                    file.name
                );
            }
            Ok(time.map(|at| Record::Note {
                owner,
                text: format!("Log: {text}"),
                author,
                recorded_at: at.to_owned(),
            }))
        }
        _ => Ok(None),
    }
}

fn artifacts(
    inventory: &Inventory,
    selection: &Selection,
    mut emit: impl FnMut(Record) -> Result<()>,
) -> Result<()> {
    let mut files = inventory
        .files
        .values()
        .filter(|f| f.path.is_some())
        .collect::<Vec<_>>();
    files.sort_by_key(|f| f.current);
    let current = files
        .iter()
        .filter(|f| f.current)
        .map(|f| (&f.owner, &f.name))
        .collect::<HashSet<_>>();
    let mut names = files
        .iter()
        .filter(|f| f.owner.is_none())
        .map(|f| f.name.clone())
        .collect::<HashSet<_>>();
    for file in files {
        let mut owner = file.owner.clone();
        let mut name = file.name.clone();
        if !current.contains(&(&owner, &name))
            || owner.as_ref().is_some_and(|id| !selection.ids.contains(id))
        {
            owner = None;
            name = project_name(file, &mut names);
        }
        emit(Record::Artifact(Artifact {
            owner,
            name,
            id: file.id.clone(),
            path: file.path.clone().unwrap(),
            size: file.size.context("missing evidence size")?,
            sha256: file.sha256.clone().context("missing evidence hash")?,
            author: Author::read(&file.author)
                .with_context(|| format!("missing publication author for {}", file.name))?,
        }))?;
    }
    Ok(())
}

fn project_name(file: &Evidence, names: &mut HashSet<String>) -> String {
    let mut owner = file.owner.as_deref().unwrap_or("project");
    let mut path = String::from("export/");
    while owner.len() > MAX_LABEL_BYTES {
        let (part, rest) = owner.split_at(owner.floor_char_boundary(MAX_LABEL_BYTES));
        path.push_str(part);
        path.push('/');
        owner = rest;
    }
    let prefix = format!("{path}{owner}/r{}", file.revision);
    let mut name = format!("{prefix}/{}", file.name);
    let mut n = 1;
    while !names.insert(name.clone()) {
        name = format!("{prefix}-{n}/{}", file.name);
        n += 1;
    }
    name
}
