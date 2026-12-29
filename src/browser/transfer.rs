use super::api::{Api, Error};

fn invalid(message: impl ToString) -> Error {
    Error::new(crate::error::ErrorCode::InvalidArgument, message)
}
use crate::{
    export::{ExportFormat, ExportRequest, Object},
    limits::ARTIFACT_CHUNK,
    store::Store,
};
use axum::{
    Json,
    body::{Body, Bytes},
    extract::{Query, State},
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
};
use futures_util::{StreamExt, stream};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path};

pub(super) async fn export_tasks(
    State(store): State<Store>,
    axum::Extension(stopping): axum::Extension<tokio::sync::watch::Receiver<bool>>,
    Json(Object(request)): Json<Object<ExportRequest>>,
) -> Api<Response> {
    let format = request.format;
    let (cancelled, _request) = tokio::sync::oneshot::channel();
    let file = store.export_tasks(request, cancelled, stopping).await?;
    export_response(file, format)
}

fn export_response(file: File, format: ExportFormat) -> Api<Response> {
    let (media, filename) = match format {
        ExportFormat::Summary => ("text/markdown; charset=utf-8", "ori-summary.md"),
        ExportFormat::Handoff => ("application/zip", "ori-handoff.zip"),
        ExportFormat::Snapshot => ("application/zip", "ori-snapshot.zip"),
    };
    let size = file
        .metadata()
        .map_err(|e| Error::classify(e.into()))?
        .len();
    let stream = stream::try_unfold((file, size), |(mut file, remaining)| async move {
        if remaining == 0 {
            return Ok::<_, std::io::Error>(None);
        }
        tokio::task::spawn_blocking(move || {
            let length = remaining.min(ARTIFACT_CHUNK as u64);
            let mut bytes = vec![0; length as usize];
            file.read_exact(&mut bytes)?;
            Ok(Some((Bytes::from(bytes), (file, remaining - length))))
        })
        .await?
    });
    Ok((
        [
            (header::CONTENT_TYPE, media.to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
            (header::CONTENT_LENGTH, size.to_string()),
        ],
        Body::from_stream(stream),
    )
        .into_response())
}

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
    store
        .call(name, crate::operations::into_arguments(args))
        .await
}
pub(super) async fn upload(
    State(store): State<Store>,
    Query(q): Query<Artifact>,
    axum::Extension(stopping): axum::Extension<tokio::sync::watch::Receiver<bool>>,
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
    // Cancellation of an HTTP future does not cancel an admitted blocking write.
    // Keep the shutdown receiver until that write and any disposal have finished.
    let (_request, mut cancelled) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn(async move {
        let _drain = stopping;
        let start = call(&store, &q.project, "artifact_upload_begin", args).await?;
        let project = start["project"].as_str().expect("upload project");
        let handle = start["upload"].as_str().expect("upload handle");
        let result = receive(&store, project, handle, body, &mut cancelled).await;
        if result.is_err() {
            let discard = || store.discard_unfinished_upload(project.to_owned(), handle.to_owned());
            if discard().await.is_err()
                && let Err(error) = discard().await
            {
                eprintln!("Failed to clean up browser upload: {error}");
                return Err(error);
            }
        }
        result
    })
    .await
    .map_err(|error| Error::classify(error.into()))?
}

async fn receive(
    store: &Store,
    project: &str,
    handle: &str,
    body: Body,
    cancelled: &mut tokio::sync::oneshot::Receiver<()>,
) -> Api<Json<Value>> {
    let mut offset = 0;
    let mut hash = Sha256::new();
    let mut buffer = Vec::with_capacity(ARTIFACT_CHUNK);
    let mut stream = body.into_data_stream();
    loop {
        let frame = tokio::select! {
            biased;
            _ = &mut *cancelled => return Err(invalid("upload interrupted")),
            frame = stream.next() => match frame {
                Some(frame) => frame.map_err(invalid)?,
                None => break,
            },
        };
        let mut slice = &frame[..];
        hash.update(slice);
        while !slice.is_empty() {
            let (prefix, rest) = slice.split_at(slice.len().min(ARTIFACT_CHUNK - buffer.len()));
            buffer.extend_from_slice(prefix);
            slice = rest;
            if buffer.len() == ARTIFACT_CHUNK {
                store
                    .upload_chunk(project.to_owned(), handle.to_owned(), offset, buffer)
                    .await?;
                offset += ARTIFACT_CHUNK as u64;
                buffer = Vec::with_capacity(ARTIFACT_CHUNK);
            }
        }
    }
    if !buffer.is_empty() {
        let len = buffer.len();
        store
            .upload_chunk(project.to_owned(), handle.to_owned(), offset, buffer)
            .await?;
        offset += len as u64;
    }
    let result = call(
        store,
        project,
        "artifact_upload_finish",
        json!({"upload":handle,"size":offset,"author":{"kind":"owner"},"sha256":crate::records::hex(&hash.finalize())}),
    )
    .await?;
    Ok(Json(result))
}

pub(super) async fn artifact(
    State(store): State<Store>,
    Query(q): Query<Artifact>,
    headers: HeaderMap,
) -> Api<Response> {
    let mut args = Map::new();
    args.insert("project".into(), q.project.into());
    args.insert("name".into(), json!(q.name));
    if let Some(id) = q.task {
        args.insert("task".into(), id.into());
    }
    if let Some(rev) = q.revision {
        args.insert("revision".into(), rev.into());
    }
    let meta = store.call("artifact_show", args.clone()).await?;
    if meta["source"] != "stored" {
        return Err(Error::new(
            crate::error::ErrorCode::ExternalReference,
            "linked artifacts have no managed bytes",
        ));
    }
    args.insert("project".into(), meta["project"].clone());
    args.insert("revision".into(), meta["revision"].clone());
    let filename = meta["location"]
        .as_str()
        .and_then(|s| Path::new(s).file_name())
        .and_then(|s| s.to_str())
        .unwrap_or(&q.name);
    let size = meta["size"].as_u64().expect("stored artifact size");
    let digest = meta["sha256"]
        .as_str()
        .expect("stored artifact digest")
        .to_owned();
    download(store, args, filename, &headers, size, digest).await
}
async fn download(
    store: Store,
    args: Map<String, Value>,
    filename: &str,
    headers: &HeaderMap,
    size: u64,
    digest: String,
) -> Api<Response> {
    store
        .download_chunk(args.clone(), 0, 1, size, digest.clone())
        .await?;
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
    let stream = stream::try_unfold(start, move |offset| {
        let store = store.clone();
        let args = args.clone();
        let digest = digest.clone();
        async move {
            if offset == end {
                return Ok::<_, std::io::Error>(None);
            }
            let length = (end - offset).min(ARTIFACT_CHUNK as u64);
            let data = store
                .download_chunk(args, offset, length, size, digest)
                .await
                .map_err(|e| std::io::Error::other(e.message))?;
            let next = offset + data.len() as u64;
            if next <= offset || next > end {
                return Err(std::io::Error::other("invalid range length"));
            }
            Ok(Some((Bytes::from(data), next)))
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

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use axum::{body::to_bytes, http::StatusCode};

    #[test]
    fn export_requires_named_objects_and_a_format_string() {
        for body in [
            r#"["p","summary",[{"task":"T-1","if_revision":1}]]"#,
            r#"{"project":"p","format":"summary","items":[["T-1",1]]}"#,
            r#"{"project":"p","format":{"summary":null},"items":[]}"#,
            r#"{"project":"p","project":"q","format":"summary","items":[]}"#,
            r#"{"project":"p","format":"summary","items":[{"task":"a","task":"b","if_revision":1}]}"#,
        ] {
            let result = Json::<Object<ExportRequest>>::from_bytes(body.as_bytes());
            assert!(
                matches!(result, Err(e) if e.status() == StatusCode::UNPROCESSABLE_ENTITY),
                "{body}"
            );
        }
    }

    #[tokio::test]
    async fn cancelled_export_drains_the_worker_before_shutdown() -> Result<()> {
        use std::time::Duration;
        use tokio::{sync::oneshot, time::timeout};

        const WAIT: Duration = Duration::from_secs(5);
        let tmp = tempfile::tempdir()?;
        let project = tmp.path().canonicalize()?.join("work");
        std::fs::create_dir(&project)?;
        let ledger = crate::ledger::Ledger::open(tmp.path().join("home"))?;
        let project = ledger.register(project.to_str().unwrap())?;
        let task = ledger.native_call(
            &project,
            "task_add",
            &json!({"type":"task","title":"Work","author":{"kind":"owner"}}),
        )?;
        let request = serde_json::from_value(json!({
            "project":project, "format":"summary",
            "items":[{"task":task["id"],"if_revision":task["revision"]}],
        }))?;
        let (started, reading) = oneshot::channel();
        let (release, blocked) = std::sync::mpsc::channel();
        *ledger.after_read.lock().unwrap() = Some(Box::new(move |_, _| {
            started.send(()).unwrap();
            blocked.recv_timeout(WAIT)?;
            Ok(())
        }));
        let store = Store::with_search(ledger, crate::search::SearchOptions::default().factory());
        let (shutdown, stopping) = tokio::sync::watch::channel(false);
        let pending = tokio::spawn(export_tasks(
            State(store),
            axum::Extension(stopping),
            Json(request),
        ));
        timeout(WAIT, reading).await??;
        pending.abort();
        assert!(pending.await.unwrap_err().is_cancelled());
        shutdown.send_replace(true);
        assert!(!shutdown.is_closed());
        release.send(())?;
        timeout(WAIT, shutdown.closed()).await?;
        Ok(())
    }

    #[tokio::test]
    async fn export_releases_the_file_on_eof_disconnect_and_read_failure() -> Result<()> {
        use std::fs::TryLockError;

        let open = || -> Result<_> {
            let temp = tempfile::NamedTempFile::new()?;
            let probe = temp.reopen()?;
            let file = temp.into_file();
            file.set_len(ARTIFACT_CHUNK as u64 + 1)?;
            file.lock()?;
            let response = export_response(file, ExportFormat::Handoff)?;
            let stream = response.into_body().into_data_stream();
            assert!(matches!(probe.try_lock(), Err(TryLockError::WouldBlock)));
            Ok((stream, probe))
        };

        let (mut stream, probe) = open()?;
        assert_eq!(stream.next().await.unwrap()?.len(), ARTIFACT_CHUNK);
        assert!(matches!(probe.try_lock(), Err(TryLockError::WouldBlock)));
        assert_eq!(stream.next().await.unwrap()?.len(), 1);
        assert!(stream.next().await.is_none());
        probe.try_lock()?;

        let (mut stream, probe) = open()?;
        stream.next().await.unwrap()?;
        drop(stream);
        probe.try_lock()?;

        let (mut stream, probe) = open()?;
        probe.set_len(0)?;
        assert!(stream.next().await.unwrap().is_err());
        probe.try_lock()?;
        Ok(())
    }

    async fn setup(root: &Path) -> Result<(Store, String)> {
        let project = root.canonicalize()?.join("project");
        std::fs::create_dir(&project)?;
        let store = Store::for_test(root.join("home"))?;
        let project = store
            .call(
                "project_add",
                crate::operations::into_arguments(json!({"project":project})),
            )
            .await?["project"]
            .as_str()
            .unwrap()
            .to_owned();
        Ok((store, project))
    }

    fn query(project: &str) -> Artifact {
        Artifact {
            project: project.into(),
            task: None,
            name: "report".into(),
            filename: Some("report.bin".into()),
            if_revision: None,
            revision: None,
        }
    }

    async fn publish(store: &Store, q: Artifact, data: Vec<u8>) -> Api<Value> {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::CONTENT_TYPE,
            "application/octet-stream".parse().unwrap(),
        );
        let Json(receipt) = upload(
            State(store.clone()),
            Query(q),
            axum::Extension(tokio::sync::watch::channel(false).1),
            headers,
            Body::from(data),
        )
        .await?;
        Ok(receipt)
    }

    async fn two_projects(root: &Path) -> Result<(Store, String, String, std::path::PathBuf)> {
        let (store, project) = setup(root).await?;
        let other = root.canonicalize()?.join("other");
        std::fs::create_dir(&other)?;
        call(&store, other.to_str().unwrap(), "project_add", json!({})).await?;
        let alias = root.canonicalize()?.join("alias");
        std::os::unix::fs::symlink(&project, &alias)?;
        Ok((store, project, other.to_str().unwrap().to_owned(), alias))
    }

    #[tokio::test]
    async fn retargeted_download_cannot_switch_projects() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let (store, project, other, alias) = two_projects(tmp.path()).await?;
        let length = ARTIFACT_CHUNK + 1;
        let first = publish(&store, query(&project), vec![1; length]).await?;
        let second = publish(&store, query(&other), vec![2; length]).await?;
        assert_eq!(first["revision"], second["revision"]);
        let response = artifact(
            State(store.clone()),
            Query(query(alias.to_str().unwrap())),
            HeaderMap::new(),
        )
        .await?;
        std::fs::remove_file(&alias)?;
        std::os::unix::fs::symlink(&other, &alias)?;
        let bytes = to_bytes(response.into_body(), length).await?;
        assert_eq!(bytes.len(), length);
        assert_eq!(bytes[0], 1);
        assert!(bytes.iter().all(|byte| *byte == 1));
        Ok(())
    }

    #[tokio::test]
    async fn a_range_cannot_switch_to_a_new_ledger_at_the_same_path() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let (store, project) = setup(tmp.path()).await?;
        let first = publish(&store, query(&project), vec![1; 4]).await?;
        let mut headers = HeaderMap::new();
        headers.insert(header::RANGE, "bytes=2-3".parse()?);
        let response = artifact(State(store.clone()), Query(query(&project)), headers).await?;
        assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
        call(&store, &project, "project_remove", json!({})).await?;
        std::fs::rename(&project, tmp.path().join("original"))?;
        std::fs::create_dir(&project)?;
        call(&store, &project, "project_add", json!({})).await?;
        let second = publish(&store, query(&project), vec![2; 4]).await?;
        assert_eq!(first["revision"], second["revision"]);
        let err = to_bytes(response.into_body(), 2).await.unwrap_err();
        assert!(
            err.to_string().contains("artifact content changed"),
            "{err}"
        );
        Ok(())
    }

    #[tokio::test]
    async fn retargeted_upload_uses_begin_project() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let (store, project, other, alias) = two_projects(tmp.path()).await?;
        let q = query(alias.to_str().unwrap());
        let mut headers = HeaderMap::new();
        headers.insert(header::CONTENT_TYPE, "application/octet-stream".parse()?);
        let body = Body::from_stream(stream::once(async move {
            std::fs::remove_file(&alias)?;
            std::os::unix::fs::symlink(&other, &alias)?;
            Ok::<_, std::io::Error>(Bytes::from_static(b"proof"))
        }));
        let Json(receipt) = upload(
            State(store.clone()),
            Query(q),
            axum::Extension(tokio::sync::watch::channel(false).1),
            headers,
            body,
        )
        .await?;
        assert_eq!(receipt["project"], project);
        assert_eq!(receipt["sha256"], crate::records::digest(b"proof"));
        Ok(())
    }

    #[tokio::test]
    async fn dropped_begin_releases_the_private_upload() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let (store, project) = setup(tmp.path()).await?;
        let db = rusqlite::Connection::open(Path::new(&project).join(".ori/ledger.db"))?;
        db.execute_batch("BEGIN IMMEDIATE")?;
        let mut headers = HeaderMap::new();
        headers.insert(header::CONTENT_TYPE, "application/octet-stream".parse()?);
        let (shutdown, stopping) = tokio::sync::watch::channel(false);
        let future = upload(
            State(store.clone()),
            Query(query(&project)),
            axum::Extension(stopping),
            headers,
            Body::empty(),
        );
        let pending = tokio::time::timeout(std::time::Duration::from_millis(100), future).await;
        assert!(pending.is_err());
        assert!(!shutdown.is_closed());
        db.execute_batch("COMMIT")?;
        tokio::time::timeout(std::time::Duration::from_secs(5), shutdown.closed()).await?;
        call(
            &store,
            &project,
            "artifact_upload_begin",
            json!({"name":"control"}),
        )
        .await?;
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM artifact_uploads WHERE name='report'",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        Ok(())
    }

    #[tokio::test]
    async fn empty_download_has_zero_length() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let (store, project) = setup(tmp.path()).await?;
        publish(&store, query(&project), Vec::new()).await?;
        let response = artifact(State(store), Query(query(&project)), HeaderMap::new()).await?;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_LENGTH], "0");
        assert!(to_bytes(response.into_body(), 0).await?.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn corrupt_first_chunk_fails_before_download_headers() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let (store, project) = setup(tmp.path()).await?;
        let receipt = publish(&store, query(&project), vec![1, 2]).await?;
        std::fs::write(receipt["path"].as_str().unwrap(), [1, 3])?;
        let error = artifact(State(store), Query(query(&project)), HeaderMap::new())
            .await
            .unwrap_err();
        assert_eq!(error.code, crate::error::ErrorCode::IntegrityError);
        Ok(())
    }

    #[tokio::test]
    async fn replacement_after_probe_keeps_every_streamed_byte_at_the_pinned_revision() -> Result<()>
    {
        let tmp = tempfile::tempdir()?;
        let (store, project) = setup(tmp.path()).await?;
        let original: Vec<_> = (0..=u8::MAX).cycle().take(ARTIFACT_CHUNK + 1).collect();
        let receipt = publish(&store, query(&project), original.clone()).await?;
        let response = artifact(
            State(store.clone()),
            Query(query(&project)),
            HeaderMap::new(),
        )
        .await?;
        let mut replacement = query(&project);
        replacement.if_revision = Some(receipt["revision"].as_u64().unwrap());
        let updated = publish(&store, replacement, vec![42; original.len()]).await?;
        assert_ne!(updated["revision"], receipt["revision"]);
        let data = to_bytes(response.into_body(), original.len()).await?;
        assert_eq!(data.len(), original.len());
        for (offset, (actual, expected)) in data.iter().zip(&original).enumerate() {
            assert_eq!(actual, expected, "byte {offset}");
        }
        Ok(())
    }
}
