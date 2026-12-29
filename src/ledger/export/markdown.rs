use super::{
    evidence::{Evidence, Inventory},
    read::{Flow, Node, Selection, Source, Task},
};
use crate::export::{ExportFormat, ExportRequest};
use anyhow::{Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::Write;

// Use a longer delimiter than any backtick run in the value. Padding keeps
// leading and trailing backticks separate from the delimiters.
fn inline(text: &str) -> String {
    let text = text.trim_end_matches(['\r', '\n']);
    if text.contains(['\r', '\n']) {
        return text
            .replace("\r\n", "\n")
            .split(['\r', '\n'])
            .map(inline)
            .collect::<Vec<_>>()
            .join("\\\n  ");
    }
    if text.starts_with(['-', '+', '='])
        || text
            .trim_start_matches(|c: char| c.is_ascii_digit())
            .starts_with(['.', ')'])
            && text.starts_with(|c: char| c.is_ascii_digit())
        || text.contains(['`', '\\', '<', '>', '[', ']', '*', '_', '~', '#'])
        || text.contains("://")
        || text.contains('&') && text.contains(';')
        || text.starts_with(char::is_whitespace)
        || text.ends_with(char::is_whitespace)
    {
        let longest = text.split(|c| c != '`').map(str::len).max().unwrap();
        let fence = "`".repeat(longest + 1);
        let pad = if text.starts_with(['`', ' ']) || text.ends_with(['`', ' ']) {
            " "
        } else {
            ""
        };
        format!("{fence}{pad}{text}{pad}{fence}")
    } else {
        text.into()
    }
}

// Indented code keeps embedded HTML, images and Markdown fences inert.
// A blank line is required to interrupt the preceding paragraph.
fn prose(out: &mut impl Write, text: &str) -> Result<()> {
    let mut literal = false;
    let mut paragraph = false;
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    for line in text.split('\n') {
        let code = line
            .trim_start()
            .starts_with(['#', '<', '>', '[', '{', '`', '~'])
            || line.contains("![")
            || line.starts_with("    ")
            || line.starts_with('\t');
        if paragraph && (code || line.is_empty()) {
            writeln!(out, "\n")?;
        } else if literal && !code {
            writeln!(out)?;
        } else if paragraph {
            writeln!(out, "\\")?;
        }
        if code {
            writeln!(out, "    {line}")?;
        } else if line.is_empty() {
            writeln!(out)?;
        } else {
            write!(out, "{}", inline(line))?;
        }
        literal = code;
        paragraph = !code && !line.is_empty();
    }
    if paragraph {
        writeln!(out)?;
    }
    writeln!(out)?;
    Ok(())
}

fn author(value: &Value) -> String {
    match value["kind"].as_str() {
        Some("agent") => format!(
            "agent {} (session {})",
            value["agent"].as_str().unwrap(),
            value["session"].as_str().unwrap()
        ),
        Some("owner") => "owner".into(),
        _ => unreachable!("invalid stored author"),
    }
}

fn label(key: &str) -> String {
    match key {
        "desc" => "Description".into(),
        "pr_url" => "Pull request".into(),
        "open_passes" => "Open passes at last transition".into(),
        "timeline_id" => "Timeline ID".into(),
        "task_id" => "Task ID".into(),
        "id" => "ID".into(),
        "sha256" => "SHA-256".into(),
        "next" => "Next step".into(),
        "timeline_fields" => "Changed fields".into(),
        _ => {
            let mut name = key.replace('_', " ");
            if let Some(first) = name.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            name
        }
    }
}

fn present(value: &Value) -> bool {
    !value.is_null()
        && !value.as_str().is_some_and(str::is_empty)
        && !value.as_array().is_some_and(Vec::is_empty)
}

fn bullet(out: &mut impl Write, name: &str, text: &str) -> Result<()> {
    writeln!(out, "- **{name}**: {}", inline(text))?;
    Ok(())
}

fn field(out: &mut impl Write, name: &str, value: &Value) -> Result<()> {
    if present(value) {
        detail(out, "", name, value)?;
    }
    Ok(())
}

// Nested changes can contain earlier flow states, review fields or a list
// of edits. Preserve the grouping and distinguish explicit clears from absence.
fn detail(out: &mut impl Write, indent: &str, name: &str, value: &Value) -> Result<()> {
    write!(out, "{indent}- **{name}**:")?;
    if !present(value) {
        writeln!(out, " cleared")?;
        return Ok(());
    }
    match value {
        Value::Object(_) if matches!(value["kind"].as_str(), Some("owner" | "agent")) => {
            writeln!(out, " {}", inline(&author(value)))?;
        }
        Value::Object(fields) => {
            writeln!(out)?;
            let sub = format!("{indent}  ");
            for (key, item) in fields {
                if present(item) || name == "Update" {
                    detail(out, &sub, &inline(&label(key)), item)?;
                }
            }
        }
        Value::Array(values) if name == "Open passes at last transition" => {
            writeln!(out)?;
            for pass in values {
                writeln!(
                    out,
                    "{indent}  - Round {} · {} — {}",
                    pass["round"].as_i64().unwrap(),
                    inline(pass["key"].as_str().unwrap()),
                    inline(pass["assignment"].as_str().unwrap())
                )?;
            }
        }
        Value::Array(values) => {
            writeln!(out)?;
            for item in values {
                if let Some(text) = item.as_str() {
                    writeln!(out, "{indent}  - {}", inline(text))?;
                } else {
                    detail(out, &format!("{indent}  "), "Item", item)?;
                }
            }
        }
        Value::String(text) => writeln!(out, " {}", inline(text))?,
        Value::Bool(b) => writeln!(out, " {}", if *b { "yes" } else { "no" })?,
        Value::Number(n) => writeln!(out, " {n}")?,
        Value::Null => unreachable!(),
    }
    Ok(())
}

fn question(out: &mut impl Write, data: &Value) -> Result<()> {
    for (key, name) in [
        ("resolution", "Resolution"),
        ("answer", "Answer"),
        ("chosen_option", "Chosen option"),
        ("answerer", "Answered by"),
        ("answered_at", "Answered at"),
        ("reason", "Reason"),
        ("created_at", "Created at"),
        ("ancestor_historical", "Historical ancestor"),
    ] {
        field(out, name, &data[key])?;
    }
    if data["free_response"] == true {
        bullet(out, "Response", "Free response")?;
    }
    Ok(())
}

fn task(
    out: &mut impl Write,
    node: &Node,
    task: &Task,
    handoff: bool,
    inventory: &Inventory,
) -> Result<()> {
    let data = &task.data;
    field(out, "Status", &data["status"])?;
    if let Some(decision) = &task.decision {
        question(out, decision)?;
    }
    field(out, "Next step", &data["next"])?;
    field(out, "Assignee", &data["assignee"])?;
    field(out, "Disposition", &data["disposition"])?;
    writeln!(
        out,
        "- **Type**: {} · **Revision**: {} · **Archived**: {}",
        node.kind,
        data["revision"].as_i64().unwrap(),
        if data["archived"] == true {
            "yes"
        } else {
            "no"
        }
    )?;
    bullet(out, "Parent", node.parent.as_deref().unwrap_or("none"))?;
    if !task.tags.is_empty() {
        bullet(out, "Tags", &task.tags.join(", "))?;
    }
    if let Some(affected) = &task.affected {
        bullet(out, "Affected task", affected)?;
    }
    field(out, "Pull request", &data["pr_url"])?;
    for link in &task.links {
        writeln!(
            out,
            "- **Link**: {} → {} ({})",
            link["source"].as_str().unwrap(),
            link["target"].as_str().unwrap(),
            link["relation"].as_str().unwrap()
        )?;
    }
    field(out, "References", &data["references"])?;
    if handoff {
        for key in ["author", "origin", "position", "working_revision"] {
            field(out, &label(key), &data[key])?;
        }
    }
    writeln!(out)?;
    if let Some(decision) = &task.decision
        && decision["free_response"] == false
    {
        let options = decision["options"].as_array().unwrap();
        writeln!(out, "### Options ({})\n", options.len())?;
        for (index, option) in options.iter().enumerate() {
            let number = index + 1;
            let chosen = if decision["chosen_option"] == number {
                " (chosen)"
            } else {
                ""
            };
            writeln!(
                out,
                "{number}. {}{chosen}",
                inline(option.as_str().unwrap())
            )?;
        }
        writeln!(out)?;
    }
    for (key, title) in [
        ("desc", "Description"),
        ("requirements", "Requirements"),
        ("acceptance", "Acceptance"),
    ] {
        if !present(&data[key]) {
            continue;
        }
        writeln!(out, "### {title}\n")?;
        if let Some(items) = data[key].as_array() {
            for value in items {
                writeln!(out, "- {}", inline(value.as_str().unwrap()))?;
            }
            writeln!(out)?;
        } else {
            prose(out, data[key].as_str().unwrap())?;
        }
    }
    if handoff {
        for key in ["finding", "review"] {
            if let Some(fields) = data[key].as_object() {
                writeln!(out, "### {}\n", label(key))?;
                for (key, item) in fields {
                    if key == "artifact" {
                        pin(out, item, inventory.findings.get(&node.owner), inventory)?;
                    } else {
                        field(out, &label(key), item)?;
                    }
                }
                writeln!(out)?;
            }
        }
        if let Some(notes) = data["notes"].as_array().filter(|notes| !notes.is_empty()) {
            writeln!(out, "### Notes\n")?;
            for note in notes {
                writeln!(
                    out,
                    "- **{}**: {}",
                    inline(&author(&note["author"])),
                    inline(note["text"].as_str().unwrap())
                )?;
            }
            writeln!(out)?;
        }
    }
    for flow in task.flows.iter().filter(|flow| flow.current) {
        write_flow(out, flow)?;
    }
    if !handoff {
        return Ok(());
    }
    for flow in task.flows.iter().filter(|flow| !flow.current) {
        write_flow(out, flow)?;
    }
    if let Some(b) = &task.budget {
        writeln!(
            out,
            "### Budget\n\n- **Owner**: {} · **Revision**: {}",
            b.owner, b.revision
        )?;
        writeln!(
            out,
            "- **Rounds used**: {} · **Initial**: {}",
            b.used, b.initial
        )?;
        if let Some(cap) = b.cap {
            writeln!(out, "- **Cap**: {cap}")?;
        }
        if let Some(deadline) = &b.deadline {
            bullet(out, "Deadline", deadline)?;
        }
        writeln!(out)?;
    }
    if !task.passes.is_empty() {
        writeln!(out, "### Passes\n")?;
        for pass in &task.passes {
            let state = if pass.active { "active" } else { "finished" };
            writeln!(
                out,
                "- **Round {}** · {} · {state}",
                pass.round,
                inline(&pass.key)
            )?;
            writeln!(out, "  - Assignment: {}", inline(&pass.assignment))?;
            if let Some(outcome) = &pass.outcome {
                writeln!(out, "  - Outcome: {}", inline(outcome))?;
            }
            if let Some(flow) = pass.flow {
                writeln!(out, "  - Flow: {flow}")?;
            }
            if let Some(budget) = &pass.budget {
                writeln!(out, "  - Budget: {budget}")?;
            }
            if let Some(project) = &pass.origin_project {
                writeln!(out, "  - Origin project: {}", inline(project))?;
            }
            if let Some(raw) = &pass.origin_address {
                let parts: Vec<Value> = serde_json::from_str(raw)?;
                let mut path = Vec::new();
                for part in parts {
                    let (kind, id) = crate::ledger::owners::segment(&part)?;
                    path.push(format!("{kind} {id}"));
                }
                writeln!(out, "  - Origin address: {}", inline(&path.join(" / ")))?;
            }
        }
        writeln!(out)?;
    }
    if !task.history.is_empty() {
        writeln!(out, "### Status history\n")?;
        for row in &task.history {
            write!(out, "- ")?;
            if let Some(prev) = &row.previous_status {
                write!(out, "{} → ", inline(prev))?;
            }
            write!(out, "**{}**", inline(&row.status))?;
            if let Some(time) = &row.recorded_at {
                write!(out, " · {}", inline(time))?;
            }
            if let Some(who) = &row.author {
                write!(out, " · {}", inline(&author(who)))?;
            }
            if let Some(id) = row.source_event {
                write!(out, " · Source event {id}")?;
            }
            if let Some(text) = &row.description {
                write!(out, " · {}", inline(text))?;
            }
            writeln!(out)?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn write_flow(out: &mut impl Write, flow: &Flow) -> Result<()> {
    let kind = if flow.current { "Current" } else { "Previous" };
    writeln!(out, "### {kind} flow {}\n", flow.id)?;
    bullet(out, "State", &flow.state)?;
    for key in [
        "checkpoint",
        "next",
        "wait",
        "outcome",
        "previous_state",
        "open_passes",
    ] {
        field(out, &label(key), &flow.data[key])?;
    }
    writeln!(out, "- **Revision**: {}\n", flow.revision)?;
    Ok(())
}

fn pin(
    out: &mut impl Write,
    pin: &Value,
    version: Option<&i64>,
    inventory: &Inventory,
) -> Result<()> {
    if let Some(version) = version {
        let file = &inventory.files[version];
        writeln!(
            out,
            "- **Evidence**: {} · {} · revision {}",
            file.id,
            inline(&file.name),
            file.revision
        )?;
        for (key, value) in pin.as_object().context("invalid stored pin")? {
            let indexed = match key.as_str() {
                "name" => value == &file.name,
                "revision" => value == file.revision,
                "task_id" => value.as_str() == file.owner.as_deref(),
                "source" => value == &file.source,
                "location" | "url" | "storage_key" => value == &file.location,
                "size" => value.as_u64() == file.size,
                "sha256" => value.as_str() == file.sha256.as_deref(),
                _ => false,
            };
            if !indexed && present(value) {
                detail(out, "  ", &label(key), value)?;
            }
        }
    }
    Ok(())
}

fn evidence(out: &mut impl Write, file: &Evidence) -> Result<()> {
    let status = if file.current { "current" } else { "previous" };
    writeln!(
        out,
        "### {} · revision {}\n",
        inline(&file.name),
        file.revision
    )?;
    writeln!(
        out,
        "- **Owner**: {} · {} · {status}",
        file.owner.as_deref().unwrap_or("project"),
        file.id
    )?;
    if let Some(path) = &file.path {
        bullet(out, "Archive path", path)?;
    }
    bullet(out, "Source", &file.source)?;
    bullet(out, "Location", &file.location)?;
    field(out, "Author", &file.author)?;
    field(out, "Recorded at", &file.recorded_at)?;
    if let Some(size) = file.size {
        writeln!(out, "- **Size**: {size} bytes")?;
    }
    if let Some(sha) = &file.sha256 {
        bullet(out, "SHA-256", sha)?;
    }
    for pin in &file.pins {
        if let Some(event) = pin.event {
            writeln!(out, "- **Pin**: {} · Ledger event {event}", pin.task)?;
        } else {
            writeln!(out, "- **Pin**: {} · finding", pin.task)?;
        }
    }
    writeln!(out)?;
    Ok(())
}

fn description(value: &Value) -> Option<[u8; 32]> {
    value
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| Sha256::digest(s).into())
}

fn event_title(kind: &str) -> String {
    match kind {
        "artifact_add" => "Artifact added",
        "artifact_replace" => "Artifact replaced",
        "artifact_remove" => "Artifact removed",
        "artifact_link" => "Artifact linked",
        "task_answer" => "Decision answered",
        "task_reopen" => "Decision reopened",
        "task_link" => "Task linked",
        "task_unlink" => "Task unlinked",
        "move" => "Moved",
        "flow_start" => "Flow started",
        "flow_pause" => "Flow paused",
        "flow_resume" => "Flow resumed",
        "flow_await" => "Flow waiting",
        "flow_close" => "Flow closed",
        "flow_budget_adopt" => "Budget adopted",
        "flow_pass_reserve" => "Pass reserved",
        "flow_pass_finish" => "Pass finished",
        _ => return inline(&label(kind)),
    }
    .into()
}

fn attribution(out: &mut impl Write, fields: &mut serde_json::Map<String, Value>) -> Result<()> {
    for keys in [
        &["author", "recorded_at", "recorded_date"][..],
        &["revision", "timeline_id"],
    ] {
        let mut parts = Vec::new();
        for &key in keys {
            if let Some(value) = fields.remove(key).filter(present) {
                let text = match key {
                    "author" => inline(&author(&value)),
                    "revision" => value
                        .as_i64()
                        .context("invalid event revision")?
                        .to_string(),
                    _ => inline(value.as_str().context("invalid event metadata")?),
                };
                parts.push(format!("**{}**: {text}", label(key)));
            }
        }
        if !parts.is_empty() {
            writeln!(out, "- {}", parts.join(" · "))?;
        }
    }
    Ok(())
}

fn event(
    out: &mut impl Write,
    node: &Node,
    id: i64,
    mut data: Value,
    current: Option<[u8; 32]>,
    inventory: &Inventory,
) -> Result<()> {
    let kind = data["type"].as_str().context("invalid stored event")?;
    writeln!(out, "#### Event {id} · {}\n", event_title(kind))?;
    let log = kind == "log";
    let transition = matches!(
        kind,
        "flow_start" | "flow_pause" | "flow_resume" | "flow_await" | "flow_close"
    );
    let fields = data.as_object_mut().unwrap();
    fields.remove("type");
    let mut patch = fields.remove("patch");
    if let Some(update) = patch.as_mut().and_then(Value::as_object_mut) {
        update.retain(|key, value| {
            let same = match key.as_str() {
                "task" => return value != &node.id,
                "status" => fields.get("new_status"),
                "reason" => fields.get("description"),
                "add_tags" => fields.get("tags_added"),
                "remove_tags" => fields.get("tags_removed"),
                "verdict" | "lens" | "revision_reviewed" => {
                    fields.get("review").and_then(|r| r.get(key))
                }
                _ => fields.get(key),
            };
            !present(value) || same != Some(value)
        });
    }
    if let Some(verdict) = fields
        .get("review")
        .and_then(|review| review.get("verdict"))
        && Some(verdict) == fields.get("new_verdict")
    {
        fields.remove("new_verdict");
    }
    attribution(out, fields)?;
    if let Some(value) = fields.remove("artifact") {
        pin(out, &value, inventory.events.get(&id), inventory)?;
    }
    for (key, alias) in [
        ("title", "question"),
        ("description", "question"),
        ("description", "reason"),
        ("status", "new_status"),
    ] {
        if fields.contains_key(key) && fields.get(key) == fields.get(alias) {
            fields.remove(key);
        }
    }
    if let Some(current) = current {
        for item in [
            fields.get_mut("desc"),
            patch.as_mut().and_then(|p| p.get_mut("desc")),
        ]
        .into_iter()
        .flatten()
        {
            if description(item) == Some(current) {
                *item = format!("See current description of {}.", node.id).into();
            }
        }
    }
    if let Some(patch) = patch.filter(|p| !p.as_object().is_some_and(serde_json::Map::is_empty)) {
        field(out, "Update", &patch)?;
    }
    let text = fields.remove("text");
    for (key, value) in fields {
        if value.is_null() && matches!(key.as_str(), "source_parent" | "destination_parent") {
            bullet(out, &label(key), "top level")?;
        } else if transition && matches!(key.as_str(), "next" | "checkpoint") {
            detail(out, "", &label(key), value)?;
        } else if key == "timeline_fields" && present(value) {
            let changed = value
                .as_array()
                .context("invalid changed fields")?
                .iter()
                .map(|field| label(field.as_str().unwrap()))
                .collect::<Vec<_>>();
            bullet(out, "Changed fields", &changed.join(", "))?;
        } else if key == "note"
            && value.as_object().is_some_and(|note| note.len() == 1)
            && let Some(note) = value["text"].as_str()
        {
            bullet(out, "Note", note)?;
        } else {
            field(out, &inline(&label(key)), value)?;
        }
    }
    if let Some(text) = text {
        let text = text.as_str().context("invalid event text")?;
        if log && !text.contains(['\r', '\n']) {
            bullet(out, "Log", text)?;
        } else {
            writeln!(out, "\n**{}**\n", if log { "Log" } else { "Text" })?;
            return prose(out, text);
        }
    }
    writeln!(out)?;
    Ok(())
}

pub(super) fn write(
    out: &mut impl Write,
    request: &ExportRequest,
    source: &Source<'_>,
    selection: &Selection,
    inventory: &Inventory,
) -> Result<()> {
    let handoff = request.format == ExportFormat::Handoff;
    let title = if handoff { "handoff" } else { "summary" };
    writeln!(out, "# Ori task {title}\n")?;
    writeln!(out, "**Project**: {}\n", inline(&request.project))?;
    writeln!(out, "**Selected tasks**: {}\n", request.items.len())?;
    let decisions = selection
        .nodes
        .iter()
        .filter(|node| node.kind == "decision")
        .count();
    writeln!(
        out,
        "**Included tasks**: {} · **Included decisions**: {decisions}\n",
        selection.nodes.len() - decisions
    )?;
    let mut descriptions = Vec::new();
    let mut path = Vec::<(&str, usize)>::new();
    for node in &selection.nodes {
        let record = source.task(node, request.format)?;
        // In preorder the last node popped is the preceding sibling.
        let mut number = 1;
        while let Some(&(id, position)) = path.last() {
            if Some(id) == node.parent.as_deref() {
                break;
            }
            path.pop();
            number = position + 1;
        }
        path.push((&node.id, number));
        write!(out, "## ")?;
        for (depth, (_, position)) in path.iter().enumerate() {
            if depth != 0 {
                write!(out, ".")?;
            }
            write!(out, "{position}")?;
        }
        let kind = if record.decision.is_some() {
            "Decision"
        } else {
            "Task"
        };
        writeln!(
            out,
            " {kind} {} — {}\n",
            node.id,
            inline(record.data["title"].as_str().unwrap())
        )?;
        task(out, node, &record, handoff, inventory)?;
        if handoff {
            descriptions.push(description(&record.data["desc"]));
        }
    }
    writeln!(out, "## Evidence\n")?;
    if handoff {
        writeln!(
            out,
            "Archive paths locate the bytes captured at export for stored and linked local files.\nPaths and URLs are plain text. The archive contains no downloads from URLs.\n"
        )?;
    } else if !inventory.files.is_empty() {
        writeln!(
            out,
            "Locations refer to the source project. Pins identify ledger events or findings.\n"
        )?;
    }
    if inventory.files.is_empty() && inventory.unavailable.is_empty() {
        writeln!(out, "No evidence files.\n")?;
    }
    for file in inventory.files.values() {
        source.check()?;
        evidence(out, file)?;
    }
    for message in &inventory.unavailable {
        bullet(out, "Unavailable", message)?;
    }
    if handoff {
        writeln!(out, "## Events and logs\n")?;
        writeln!(
            out,
            "Events are grouped by task or decision and retain their ledger event IDs.\n"
        )?;
        for (node, digest) in selection.nodes.iter().zip(descriptions) {
            writeln!(out, "### {}\n", node.id)?;
            source.events(node.owner, |id, value| {
                event(out, node, id, value, digest, inventory)
            })?;
        }
    }
    Ok(())
}
