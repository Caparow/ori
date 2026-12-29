use super::{
    evidence::Inventory,
    read::{Selection, Source},
};
use crate::export::{ExportFormat, ExportRequest};
use anyhow::Result;
use serde_json::Value;
use std::io::Write;

// Indented code keeps even embedded HTML, URLs and Markdown fences inert.
fn block(out: &mut impl Write, text: &str) -> Result<()> {
    for line in text.split(['\n', '\r']) {
        writeln!(out, "    {line}")?;
    }
    writeln!(out)?;
    Ok(())
}

fn field(out: &mut impl Write, label: &str, value: &Value) -> Result<()> {
    if !value.is_null() && !value.as_array().is_some_and(Vec::is_empty) {
        writeln!(out, "**{label}**\n")?;
        if let Some(text) = value.as_str() {
            block(out, text)?;
        } else {
            block(out, &serde_json::to_string_pretty(value)?)?;
        }
    }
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
    writeln!(out, "# Ori task {title}\n\n**Project**\n")?;
    block(out, &request.project)?;
    writeln!(out, "Selected tasks: {}\n", request.items.len())?;
    for node in &selection.nodes {
        let task = source.task(node, request.format)?;
        let data = &task.data;
        let kind = if node.kind == "decision" {
            "Decision"
        } else {
            "Task"
        };
        writeln!(out, "## {kind} {}\n", node.id)?;
        block(
            out,
            &format!(
                "{} · revision {} · {} · archived {}\nParent: {}",
                node.kind,
                data["revision"],
                data["status"].as_str().unwrap(),
                data["archived"],
                node.parent.as_deref().unwrap_or("none")
            ),
        )?;
        for (key, label) in [
            ("title", "Title"),
            ("disposition", "Disposition"),
            ("desc", "Description"),
            ("requirements", "Requirements"),
            ("acceptance", "Acceptance"),
            ("assignee", "Assignee"),
            ("next", "Next"),
            ("pr_url", "Pull request"),
            ("references", "References"),
        ] {
            field(out, label, &data[key])?;
        }
        field(out, "Tags", &task.tags.into())?;
        field(out, "Links", &task.links.into())?;
        field(out, "Affected task", &task.affected.into())?;
        if let Some(question) = task.decision {
            field(
                out,
                if question["answer"].is_null() {
                    "Open question"
                } else {
                    "Answered question"
                },
                &question,
            )?;
        }
        for flow in task.flows {
            if flow.current || handoff {
                field(
                    out,
                    if flow.current {
                        "Current flow"
                    } else {
                        "Previous flow"
                    },
                    &serde_json::to_value(flow)?,
                )?;
            }
        }
        if handoff {
            for (key, label) in [
                ("author", "Author"),
                ("origin", "Origin"),
                ("position", "Position"),
                ("working_revision", "Working revision"),
                ("finding", "Finding"),
                ("review", "Review"),
                ("notes", "Notes"),
            ] {
                field(out, label, &data[key])?;
            }
            field(out, "Budget", &serde_json::to_value(task.budget)?)?;
            field(out, "Passes", &serde_json::to_value(task.passes)?)?;
            field(out, "Status history", &serde_json::to_value(task.history)?)?;
            writeln!(out, "### Events\n")?;
            source.events(node.owner, |id, mut event| {
                writeln!(out, "**Event {id}**\n")?;
                if event["type"] == "log" {
                    let text = event.as_object_mut().unwrap().remove("text").unwrap();
                    field(out, "Log", &text)?;
                }
                block(out, &serde_json::to_string_pretty(&event)?)
            })?;
        }
    }
    writeln!(out, "## Evidence\n")?;
    if handoff {
        writeln!(
            out,
            "Linked files contain the bytes captured at export. URLs are references only. A pin without an event identifies a finding.\n"
        )?;
    }
    for file in inventory.files.values() {
        source.check()?;
        block(out, &serde_json::to_string_pretty(file)?)?;
    }
    for message in &inventory.unavailable {
        block(out, message)?;
    }
    Ok(())
}
