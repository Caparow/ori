use crate::client_transfer::{FileTransfer, OperationClient, open_source, transfer_file};
use crate::human;
use crate::{
    limits::ARTIFACT_CHUNK,
    native_cli::{Action, Native},
    operations::{Operation, Output, into_arguments},
    records,
};
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use rmcp::{
    RoleClient, ServiceExt,
    model::{CallToolRequestParams, ClientConfig},
    service::{Peer, RunningService},
    transport::StreamableHttpClientTransport,
};
use serde_json::{Map, Value, json};
use std::{
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

pub(crate) async fn call_tool(
    peer: &Peer<RoleClient>,
    tool: &str,
    args: Map<String, Value>,
) -> Result<Value> {
    let result = peer
        .call_tool(CallToolRequestParams::new(tool.to_owned()).with_arguments(args))
        .await?;
    let value = result
        .structured_content
        .or_else(|| {
            result.content.iter().find_map(|c| {
                c.as_text()
                    .map(|s| serde_json::from_str(&s.text).unwrap_or_else(|_| json!(s.text)))
            })
        })
        .context("empty MCP result")?;
    if result.is_error == Some(true) {
        return Err(serde_json::from_value::<crate::error::OriError>(value)
            .context("invalid error envelope")?
            .into());
    }
    Ok(value)
}
impl OperationClient for Peer<RoleClient> {
    async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
        call_tool(self, name, args).await
    }
}
fn emit(
    value: &Value,
    json_output: bool,
    op: &Operation,
    show_cursor: bool,
    port: u16,
) -> Result<()> {
    let mut out = io::stdout().lock();
    if json_output {
        serde_json::to_writer_pretty(&mut out, value)?;
        writeln!(out)?;
    } else {
        human::render(&mut out, value, op, Some(port))?;
        if show_cursor && let Some(cursor) = value["next_cursor"].as_str() {
            if matches!(op.result, Output::TextPage) {
                writeln!(io::stderr().lock(), "Next cursor: {cursor}")?;
            } else {
                writeln!(out, "Next cursor: {cursor}")?;
            }
        }
    }
    out.flush()?;
    Ok(())
}

pub(crate) async fn connect(port: u16) -> Result<RunningService<RoleClient, ClientConfig>> {
    let transport = StreamableHttpClientTransport::from_uri(format!(
        "{}{}",
        crate::daemon::origin(port),
        crate::daemon::MCP
    ));
    ClientConfig::default()
        .serve(transport)
        .await
        .with_context(|| crate::error::OriError::unreachable(port))
}

pub async fn run(native: Native) -> Result<()> {
    if let Action::Status = native.action {
        return crate::status::run(native.port, native.json).await;
    }
    if let Action::Help(text) = native.action {
        return Ok(io::stdout().lock().write_all(text.as_bytes())?);
    }
    if let Action::Import(ref path) = native.action {
        let project = std::path::absolute(native.project.as_deref().unwrap_or(Path::new(".")))?;
        let url = format!(
            "{}{}",
            crate::daemon::origin(native.port),
            crate::daemon::IMPORT
        );
        let response = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()?
            .post(url)
            .json(&json!({"project":project,"snapshot":std::path::absolute(path)?}))
            .send()
            .await
            .map_err(|error| {
                if crate::rpc_client::connection_failure(&error).is_some() {
                    crate::error::OriError::unreachable(native.port).into()
                } else {
                    anyhow::Error::new(error)
                        .context("Import outcome unknown. Check the project before retrying.")
                }
            })?;
        let status = response.status();
        if !status.is_success() {
            return Err(response
                .json::<crate::error::OriError>()
                .await
                .with_context(|| format!("Ori returned HTTP {status}"))?
                .into());
        }
        let result: Value = response
            .json()
            .await
            .context("Import outcome unknown. Check the project before retrying.")?;
        let mut out = io::stdout().lock();
        if native.json {
            writeln!(out, "{result:#}")?;
        } else {
            writeln!(
                out,
                "Imported {} entries and {} artifacts into {}.",
                result["entries"],
                result["artifacts"],
                result["project"].as_str().context("missing project")?
            )?;
        }
        return Ok(());
    }
    let peer = connect(native.port).await?;
    let mut args = native.args;
    let tool = match &native.action {
        Action::Call(name) => *name,
        Action::Store(_) => "artifact_add",
        Action::Save(_) => "artifact_show",
        Action::Chunk(_) => "artifact_upload_chunk",
        Action::Help(_) | Action::Import(_) | Action::Status => unreachable!(),
    };
    let op = crate::operations::lookup(tool)?;
    let project = if op.has("project") && args.get("all") != Some(&Value::Bool(true)) {
        let path = native.project.unwrap_or_else(|| PathBuf::from("."));
        Some(
            std::path::absolute(path)?
                .into_os_string()
                .into_string()
                .map_err(|_| anyhow::anyhow!("project must be UTF-8"))?,
        )
    } else {
        None
    };
    let show_cursor = matches!(tool, "flow_list" | "search_query" | "task_context")
        || args.get("versions") == Some(&Value::Bool(true))
        || ((args.contains_key("limit") || args.contains_key("cursor"))
            && !matches!(op.result, Output::Timeline | Output::Dashboard));
    let mut search_feedback = None;
    let value = match native.action {
        Action::Help(_) | Action::Import(_) | Action::Status => unreachable!(),
        Action::Store(path) => {
            transfer_file(
                peer.peer(),
                project.context("missing project")?,
                FileTransfer::StoreArtifact,
                args,
                &path,
            )
            .await?
        }
        Action::Save(path) => {
            transfer_file(
                peer.peer(),
                project.context("missing project")?,
                FileTransfer::SaveArtifact,
                args,
                &path,
            )
            .await?
        }
        Action::Call(_) | Action::Chunk(_) => {
            if let Some(p) = project {
                args.insert("project".into(), json!(p));
            }
            if let Action::Chunk(path) = native.action {
                let mut bytes = Vec::new();
                open_source(&path)?
                    .take(ARTIFACT_CHUNK as u64 + 1)
                    .read_to_end(&mut bytes)?;
                ensure!(
                    bytes.len() <= ARTIFACT_CHUNK,
                    "chunk exceeds {ARTIFACT_CHUNK} bytes"
                );
                args.entry("sha256")
                    .or_insert_with(|| json!(records::digest(&bytes)));
                args.insert("bytes_base64".into(), Value::String(STANDARD.encode(bytes)));
            }
            let auto = !native.json
                && !show_cursor
                && matches!(
                    tool,
                    "task_list"
                        | "task_links"
                        | "task_decisions"
                        | "artifact_list"
                        | "task_history"
                );
            let human_search = tool == "search_query" && !native.json;
            loop {
                let mut request = if auto || human_search {
                    args.clone()
                } else {
                    std::mem::take(&mut args)
                };
                if human_search {
                    request.insert("verbose".into(), json!(true));
                }
                let page = call_tool(peer.peer(), tool, request).await?;
                if auto && !page["next_cursor"].is_null() {
                    ensure!(
                        args.get("cursor") != Some(&page["next_cursor"]),
                        "cursor did not advance"
                    );
                    emit(&page, false, op, false, native.port)?;
                    args.insert("cursor".into(), page["next_cursor"].clone());
                } else {
                    if human_search {
                        search_feedback = human::empty_search_feedback(&page, &args, native.port)?;
                    }
                    break page;
                }
            }
        }
    };
    if !native.json && tool == "task_add" && value["type"] == "decision" {
        let project = value["project"]
            .as_str()
            .context("missing decision project")?;
        let show = crate::operations::lookup("task_show")?;
        let detail = call_tool(
            peer.peer(),
            show.name,
            into_arguments(json!({"project":project,"task":value["id"]})),
        )
        .await?;
        return emit(&detail, false, show, false, native.port);
    }
    emit(&value, native.json, op, show_cursor, native.port)?;
    if !native.json
        && tool == "search_read"
        && let Some(offset) = value["next_offset"].as_u64()
    {
        writeln!(io::stderr().lock(), "Next offset: {offset}")?;
    }
    if let Some(message) = search_feedback {
        writeln!(io::stdout().lock(), "{message}")?;
    }
    Ok(())
}
