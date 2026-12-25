use crate::human;
use crate::{
    ledger::ARTIFACT_CHUNK,
    native_cli::{Action, Native},
    operations::{Output, into_arguments},
    records,
};
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use rmcp::{
    RoleClient, ServiceExt,
    model::{CallToolRequestParams, ClientConfig},
    service::{Peer, RunningService},
    transport::StreamableHttpClientTransport,
};
use rustix::fs::{self, AtFlags, Mode, OFlags};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::hash::{BuildHasher, RandomState};
use std::{
    fs::File,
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
pub(crate) trait OperationClient: Sync {
    fn operation(
        &self,
        name: &str,
        args: Map<String, Value>,
    ) -> impl std::future::Future<Output = Result<Value>> + Send;
}
impl OperationClient for Peer<RoleClient> {
    async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
        call_tool(self, name, args).await
    }
}
struct Client<'a, C> {
    peer: &'a C,
    project: String,
}
pub(crate) enum FileTransfer {
    StoreArtifact,
    SaveArtifact,
}
pub(crate) async fn transfer_file(
    peer: &impl OperationClient,
    project: String,
    kind: FileTransfer,
    args: Map<String, Value>,
    path: &Path,
) -> Result<Value> {
    let client = Client { peer, project };
    match kind {
        FileTransfer::StoreArtifact => client.store(args, path).await,
        FileTransfer::SaveArtifact => client.save(args, path).await,
    }
}
impl<C: OperationClient> Client<'_, C> {
    async fn call(&self, tool: &str, mut args: Map<String, Value>) -> Result<Value> {
        args.insert("project".into(), json!(self.project));
        self.peer.operation(tool, args).await
    }
    async fn send_chunks(
        &self,
        tool: &str,
        receipt: &Value,
        source: &mut (dyn Read + Send),
    ) -> Result<(u64, String)> {
        let handle = receipt["upload"]
            .as_str()
            .context("missing upload handle")?;
        let size = receipt["max_chunk_bytes"]
            .as_u64()
            .unwrap_or(ARTIFACT_CHUNK as u64)
            .min(ARTIFACT_CHUNK as u64) as usize;
        ensure!(size > 0, "invalid chunk bound");
        let mut buf = vec![0u8; size];
        let mut offset = 0u64;
        let mut digest = Sha256::new();
        loop {
            let n = source.read(&mut buf)?;
            if n == 0 {
                break;
            }
            let bytes = &buf[..n];
            digest.update(bytes);
            let mut args = json!({"upload":handle,"offset":offset,"bytes_base64":null,"sha256":records::digest(bytes)});
            args["bytes_base64"] = Value::String(STANDARD.encode(bytes));
            let result = self.call(tool, into_arguments(args)).await?;
            offset += n as u64;
            ensure!(
                result["next_offset"].as_u64() == Some(offset),
                "incorrect acknowledged offset"
            );
        }
        Ok((offset, records::hex(&digest.finalize())))
    }
    async fn store(&self, mut args: Map<String, Value>, file: &Path) -> Result<Value> {
        let mut source = open_source(file)?;
        let filename = if file == Path::new("-") {
            "stdin"
        } else {
            file.file_name()
                .and_then(|s| s.to_str())
                .context("invalid source file name")?
        };
        args.entry("filename").or_insert(json!(filename));
        args.entry("name").or_insert(json!(filename));
        let author = args.remove("author");
        let request_key = args.get("request_key").cloned();
        if let Some(key) = request_key.as_ref().and_then(Value::as_str) {
            args.insert(
                "request_key".into(),
                json!(format!("begin-{}", records::digest(key.as_bytes()))),
            );
        }
        let r = self.call("artifact_upload_begin", args).await?;
        let (size, sha256) = self
            .send_chunks("artifact_upload_chunk", &r, &mut source)
            .await?;
        self.call("artifact_upload_finish", {
            let mut finish =
                into_arguments(json!({"upload":r["upload"],"size":size,"sha256":sha256}));
            if let Some(actor) = author {
                finish.insert("author".into(), actor);
            }
            if let Some(key) = request_key {
                finish.insert("request_key".into(), key);
            }
            finish
        })
        .await
    }
    async fn save(&self, mut args: Map<String, Value>, dest: &Path) -> Result<Value> {
        ensure!(
            !dest.exists(),
            "destination already exists: {}",
            dest.display()
        );
        let parent = dest
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let parent = crate::ledger::physical_directory(parent)?;
        let dest_name = dest.file_name().context("missing destination filename")?;
        let temp = DownloadFile::create(&parent)?;
        let mut output = &temp.file;
        let meta = self.call("artifact_show", args.clone()).await?;
        let expected = meta["sha256"]
            .as_str()
            .with_context(|| format!("external_reference: {}", meta["location"]))?;
        let declared_size = meta["size"].as_u64().context("missing artifact size")?;
        args.insert("revision".into(), meta["revision"].clone());
        let mut offset = 0;
        let mut hash = Sha256::new();
        loop {
            args.insert("offset".into(), json!(offset));
            args.insert("length".into(), json!(ARTIFACT_CHUNK));
            let r = self.call("artifact_read", args.clone()).await?;
            let digest = r["sha256"].as_str().context("missing file digest")?;
            ensure!(expected == digest, "file digest changed");
            let bytes = STANDARD.decode(r["bytes_base64"].as_str().context("missing bytes")?)?;
            ensure!(
                bytes.len() <= ARTIFACT_CHUNK,
                "range exceeds requested size"
            );
            let next = offset + bytes.len() as u64;
            ensure!(
                r["next_offset"].as_u64() == Some(next)
                    || r["eof"] == true && r["next_offset"].is_null(),
                "invalid range offset"
            );
            output.write_all(&bytes)?;
            hash.update(&bytes);
            offset = next;
            if r["eof"] == true {
                break;
            }
            ensure!(!bytes.is_empty(), "range reader did not advance");
        }
        ensure!(declared_size == offset, "incomplete download");
        let digest = records::hex(&hash.finalize());
        ensure!(expected == digest, "download digest mismatch");
        temp.file.sync_all()?;
        fs::linkat(
            &parent,
            temp.name.as_str(),
            &parent,
            dest_name,
            AtFlags::empty(),
        )
        .with_context(|| format!("publish verified download {}", dest.display()))?;
        Ok(json!({"path":dest,"size":offset,"sha256":digest}))
    }
}

struct DownloadFile<'a> {
    parent: &'a File,
    name: String,
    file: File,
}
impl<'a> DownloadFile<'a> {
    fn create(parent: &'a File) -> Result<Self> {
        let random = RandomState::new();
        for attempt in 0..128 {
            let name = format!(".ori-download-{:016x}", random.hash_one(attempt));
            match fs::openat(
                parent,
                name.as_str(),
                OFlags::CREATE | OFlags::EXCL | OFlags::WRONLY | OFlags::CLOEXEC,
                Mode::RUSR | Mode::WUSR,
            ) {
                Ok(fd) => {
                    return Ok(Self {
                        parent,
                        name,
                        file: fd.into(),
                    });
                }
                Err(rustix::io::Errno::EXIST) => continue,
                Err(e) => return Err(e.into()),
            }
        }
        bail!("could not allocate a temporary download file")
    }
}
impl Drop for DownloadFile<'_> {
    fn drop(&mut self) {
        let _ = fs::unlinkat(self.parent, self.name.as_str(), AtFlags::empty());
    }
}
fn open_source(path: &Path) -> Result<Box<dyn Read + Send>> {
    if path == Path::new("-") {
        Ok(Box::new(io::stdin()))
    } else {
        Ok(Box::new(
            crate::ledger::physical_file(path)
                .with_context(|| format!("open {}", path.display()))?,
        ))
    }
}
fn emit(value: &Value, json_output: bool, tool: &str, show_cursor: bool) -> Result<()> {
    let mut out = io::stdout().lock();
    if json_output {
        serde_json::to_writer_pretty(&mut out, value)?;
        writeln!(out)?;
    } else {
        let op = crate::operations::lookup(tool)?;
        human::render(&mut out, value, tool, op.result)?;
        if show_cursor && let Some(cursor) = value["next_cursor"].as_str() {
            if tool.ends_with("_read") && !value["text"].as_str().is_none_or(|s| s.ends_with('\n'))
            {
                writeln!(out)?;
            }
            writeln!(out, "Next cursor: {cursor}")?;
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
            .context("cannot reach Ori import service")?;
        if !response.status().is_success() {
            return Err(response.json::<crate::error::OriError>().await?.into());
        }
        let result: Value = response.json().await?;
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
    let show_cursor = matches!(tool, "flow_list" | "search_query")
        || ((args.contains_key("limit") || args.contains_key("cursor"))
            && !matches!(op.result, Output::Timeline));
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
                    emit(&page, false, tool, false)?;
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
        let detail = call_tool(
            peer.peer(),
            "task_show",
            into_arguments(json!({"project":project,"task":value["id"]})),
        )
        .await?;
        return emit(&detail, false, "task_show", false);
    }
    emit(&value, native.json, tool, show_cursor)?;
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
