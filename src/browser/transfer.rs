use super::{Api, Error};
fn invalid(message: impl ToString) -> Error {
    Error::new(crate::error::ErrorCode::InvalidArgument, message)
}
use crate::{ledger::ARTIFACT_CHUNK, store::Store};
use axum::{
    Json,
    body::{Body, Bytes},
    extract::{Query, State},
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use futures_util::{StreamExt, stream};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Deserialize)]
pub(super) struct Artifact {
    project: String,
    task: Option<String>,
    name: String,
    filename: Option<String>,
    if_revision: Option<u64>,
    revision: Option<u64>,
}
async fn call(store: &Store, project: &str, name: &str, mut args: Value) -> Api<Value> {
    args["project"] = json!(project);
    let Value::Object(args) = args else {
        unreachable!("artifact arguments must be an object")
    };
    store.call(name, args).await
}
pub(super) async fn upload(
    State(store): State<Store>,
    Query(q): Query<Artifact>,
    headers: HeaderMap,
    body: Body,
) -> Api<Json<Value>> {
    if headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        != Some("application/octet-stream")
    {
        return Err(invalid("expected application/octet-stream"));
    }
    let mut args =
        json!({"name":q.name,"filename":q.filename.ok_or_else(||invalid("missing filename"))?});
    if let Some(id) = &q.task {
        args["task"] = json!(id);
    }
    if let Some(rev) = q.if_revision {
        args["if_revision"] = json!(rev);
    }
    let start = call(&store, &q.project, "artifact_upload_begin", args).await?;
    let handle = start["upload"]
        .as_str()
        .expect("artifact_begin returns an upload id");
    let mut cleanup = PendingUpload {
        store: store.clone(),
        project: q.project.clone(),
        handle: Some(handle.to_string()),
    };
    let mut offset = 0;
    let mut hash = Sha256::new();
    let mut buffer = Vec::with_capacity(ARTIFACT_CHUNK);
    let mut stream = body.into_data_stream();
    while let Some(frame) = stream.next().await {
        let frame = match frame {
            Ok(frame) => frame,
            Err(error) => {
                store
                    .discard_unfinished_upload(q.project, handle.to_owned())
                    .await?;
                cleanup.handle = None;
                return Err(invalid(error));
            }
        };
        let mut slice = &frame[..];
        hash.update(slice);
        while !slice.is_empty() {
            let (prefix, rest) = slice.split_at(slice.len().min(ARTIFACT_CHUNK - buffer.len()));
            buffer.extend_from_slice(prefix);
            slice = rest;
            if buffer.len() == ARTIFACT_CHUNK {
                store
                    .upload_chunk(q.project.clone(), handle.to_owned(), offset, buffer)
                    .await?;
                offset += ARTIFACT_CHUNK as u64;
                buffer = Vec::with_capacity(ARTIFACT_CHUNK);
            }
        }
    }
    if !buffer.is_empty() {
        let len = buffer.len();
        store
            .upload_chunk(q.project.clone(), handle.to_owned(), offset, buffer)
            .await?;
        offset += len as u64;
    }
    let result = call(
        &store,
        &q.project,
        "artifact_upload_finish",
        json!({"upload":handle,"size":offset,"author":{"kind":"owner"},"sha256":crate::records::hex(&hash.finalize())}),
    )
    .await?;
    cleanup.handle = None;
    Ok(Json(result))
}

// HTTP upload handles are private to one request. A disconnect must release their unfinished staging.
struct PendingUpload {
    store: Store,
    project: String,
    handle: Option<String>,
}
impl Drop for PendingUpload {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            let store = self.store.clone();
            let project = self.project.clone();
            tokio::spawn(async move {
                if let Err(error) = store.discard_unfinished_upload(project, handle).await {
                    eprintln!("Failed to clean up browser upload: {error}");
                }
            });
        }
    }
}
pub(super) async fn artifact(
    State(store): State<Store>,
    Query(q): Query<Artifact>,
    headers: HeaderMap,
) -> Api<Response> {
    let mut args = json!({"name":q.name});
    if let Some(id) = &q.task {
        args["task"] = json!(id);
    }
    if let Some(rev) = q.revision {
        args["revision"] = json!(rev);
    }
    let meta = call(&store, &q.project, "artifact_show", args.clone()).await?;
    if meta["source"] != "stored" {
        return Err(Error::new(
            crate::error::ErrorCode::ExternalReference,
            "linked artifacts have no managed bytes",
        ));
    }
    args["revision"] = meta["revision"].clone();
    let filename = meta["location"]
        .as_str()
        .and_then(|s| Path::new(s).file_name())
        .and_then(|s| s.to_str())
        .unwrap_or(&q.name);
    download(store, q.project, "artifact_read", args, filename, &headers).await
}
async fn download(
    store: Store,
    project: String,
    tool: &'static str,
    mut args: Value,
    filename: &str,
    headers: &HeaderMap,
) -> Api<Response> {
    args["offset"] = json!(0);
    args["length"] = json!(1);
    let metadata = call(&store, &project, tool, args.clone()).await?;
    let size = metadata["size"].as_u64().expect("read range reports size");
    let range = headers.get(header::RANGE);
    let (start, end) = if let Some(value) = range {
        let parsed = value.to_str().ok().and_then(|v| byte_range(v, size));
        let Some(bounds) = parsed else {
            return Ok((
                axum::http::StatusCode::RANGE_NOT_SATISFIABLE,
                [(header::CONTENT_RANGE, format!("bytes */{size}"))],
            )
                .into_response());
        };
        bounds
    } else {
        (0, size)
    };
    let stream = stream::try_unfold((start, args), move |(offset, mut args)| {
        let store = store.clone();
        let project = project.clone();
        async move {
            if offset == end {
                return Ok::<_, std::io::Error>(None);
            }
            args["offset"] = json!(offset);
            args["length"] = json!((end - offset).min(ARTIFACT_CHUNK as u64));
            let part = call(&store, &project, tool, args.clone())
                .await
                .map_err(|e| std::io::Error::other(e.message))?;
            let data = STANDARD
                .decode(part["bytes_base64"].as_str().expect("range bytes"))
                .map_err(std::io::Error::other)?;
            let next = offset + data.len() as u64;
            if next <= offset || next > end {
                return Err(std::io::Error::other("invalid range length"));
            }
            Ok(Some((Bytes::from(data), (next, args))))
        }
    });
    let encoded = url::form_urlencoded::byte_serialize(filename.as_bytes())
        .collect::<String>()
        .replace('+', "%20");
    let mut response = (
        [
            (header::ACCEPT_RANGES, "bytes".into()),
            (header::CONTENT_TYPE, "application/octet-stream".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename*=UTF-8''{encoded}"),
            ),
            (header::CONTENT_LENGTH, (end - start).to_string()),
        ],
        Body::from_stream(stream),
    )
        .into_response();
    if range.is_some() {
        *response.status_mut() = axum::http::StatusCode::PARTIAL_CONTENT;
        response.headers_mut().insert(
            header::CONTENT_RANGE,
            format!("bytes {start}-{}/{size}", end - 1)
                .parse()
                .expect("numeric byte range"),
        );
    }
    Ok(response)
}

// Return half-open bounds for a single HTTP byte range.
fn byte_range(value: &str, size: u64) -> Option<(u64, u64)> {
    let (start, end) = value.strip_prefix("bytes=")?.split_once('-')?;
    fn number(s: &str) -> Option<u64> {
        if !s.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        s.parse().ok()
    }
    let (start, end) = if start.is_empty() {
        (size.saturating_sub(number(end)?), size)
    } else {
        (
            number(start)?,
            if end.is_empty() {
                size
            } else {
                number(end)?.saturating_add(1).min(size)
            },
        )
    };
    (start < end).then_some((start, end))
}
