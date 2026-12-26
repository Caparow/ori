use crate::{
    ledger::{Ledger, state_dir},
    mcp::Server,
    operations,
    store::Store,
};
use anyhow::Result;
use axum::{
    Extension, Json, Router,
    extract::{Query, Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::net::Ipv4Addr;
mod shutdown;
mod transfer;

type Error = crate::error::OriError;
type Api<T> = std::result::Result<T, Error>;

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (self.status(), Json(self)).into_response()
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportRequest {
    project: String,
    snapshot: std::path::PathBuf,
}

async fn import_project(
    State(store): State<Store>,
    Json(input): Json<ImportRequest>,
) -> Api<Json<Value>> {
    Ok(Json(
        store.import_project(input.project, input.snapshot).await?,
    ))
}

#[derive(Deserialize)]
struct EventFilter {
    project: Option<String>,
}

async fn events(
    State(store): State<Store>,
    Extension(shutdown): Extension<tokio::sync::watch::Receiver<bool>>,
    Query(filter): Query<EventFilter>,
) -> Api<Response> {
    use axum::response::sse::{Event, KeepAlive, Sse};
    use tokio::sync::broadcast::error::RecvError;
    let receiver = store.subscribe();
    let (project, initial) = store.initial_snapshot(filter.project).await?;
    let stream = futures_util::stream::unfold(
        (Some(initial), receiver, shutdown),
        move |(initial, mut changes, mut stop)| {
            let project = project.clone();
            let store = store.clone();
            async move {
                let (kind, value) = if let Some(initial) = initial {
                    ("snapshot", initial)
                } else {
                    loop {
                        tokio::select! {
                            biased;
                            _ = shutdown::stopped(&mut stop) => return None,
                            received = changes.recv() => match received {
                                Ok(change) if project.as_ref().is_none_or(|p|*p==change.project) => break ("change", json!(change)),
                                Ok(_) => continue,
                                Err(RecvError::Closed) => return None,
                                Err(RecvError::Lagged(_)) => {
                                    changes = changes.resubscribe();
                                    match store.generation_snapshot(project).await {
                                        Ok(snapshot) => break ("snapshot",snapshot),
                                        Err(error) => break ("unavailable",json!(error)),
                                    }
                                }
                            },
                        }
                    }
                };
                let event = Event::default().event(kind).data(value.to_string());
                Some((
                    Ok::<_, std::convert::Infallible>(event),
                    (None, changes, stop),
                ))
            }
        },
    );
    Ok(Sse::new(stream)
        .keep_alive(KeepAlive::new().interval(std::time::Duration::from_secs(15)))
        .into_response())
}

fn admit(port: u16, headers: &HeaderMap, path: &str, method: &Method) -> bool {
    let host = crate::daemon::address(port);
    let localhost = format!("localhost:{port}");
    fn single(headers: &HeaderMap, k: header::HeaderName) -> Option<&str> {
        let mut values = headers.get_all(k).iter();
        let value = values.next()?.to_str().ok()?;
        values.next().is_none().then_some(value)
    }
    let Some(actual) = single(headers, header::HOST).filter(|h| *h == host || *h == localhost)
    else {
        return false;
    };
    let origin = single(headers, header::ORIGIN);
    let mismatch = headers.contains_key(header::ORIGIN)
        && !origin.is_some_and(|o| o == format!("http://{actual}"));
    let browser_post = path.starts_with("/admin/api/") && method == Method::POST;
    let browser_import = path.starts_with("/cli/")
        && (headers.contains_key(header::ORIGIN) || headers.contains_key("sec-fetch-mode"));
    !(mismatch || browser_import || (browser_post && origin.is_none()))
}

async fn local_access(State(port): State<u16>, request: Request, next: Next) -> Response {
    if !admit(
        port,
        request.headers(),
        request.uri().path(),
        request.method(),
    ) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let policy = if request.uri().path() == "/favicon.svg" {
        // Allow the supplied icon's inline prefers-color-scheme stylesheet.
        "default-src 'none'; style-src 'sha256-Gj4SF5axvfRURlv2zLD3p3THRZg2lfuwSQ0bhVUIimo='; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"
    } else {
        "default-src 'none'; script-src 'self'; connect-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"
    };
    let mut response = next.run(request).await;
    for (key, value) in [
        (header::CONTENT_SECURITY_POLICY, policy),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::CACHE_CONTROL, "no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
    ] {
        response
            .headers_mut()
            .insert(key, header::HeaderValue::from_static(value));
    }
    response
}

async fn panel() -> Html<&'static str> {
    Html(include_str!("admin/index.html"))
}

const JAVASCRIPT: &str = "text/javascript; charset=utf-8";
const STYLESHEET: &str = "text/css; charset=utf-8";

/// Portal assets: served path, content type and body.
static ASSETS: [(&str, &str, &str); 19] = [
    (
        "/api/browser.mjs",
        JAVASCRIPT,
        include_str!("../api/browser.mjs"),
    ),
    (
        "/favicon.svg",
        "image/svg+xml",
        include_str!("admin/favicon.svg"),
    ),
    (
        "/admin/commands.js",
        JAVASCRIPT,
        include_str!("admin/commands.js"),
    ),
    ("/admin/app.js", JAVASCRIPT, include_str!("admin/app.js")),
    (
        "/admin/refresh.js",
        JAVASCRIPT,
        include_str!("admin/refresh.js"),
    ),
    ("/admin/api.js", JAVASCRIPT, include_str!("admin/api.js")),
    ("/admin/dom.js", JAVASCRIPT, include_str!("admin/dom.js")),
    ("/admin/rail.js", JAVASCRIPT, include_str!("admin/rail.js")),
    ("/admin/tree.js", JAVASCRIPT, include_str!("admin/tree.js")),
    (
        "/admin/project.js",
        JAVASCRIPT,
        include_str!("admin/project.js"),
    ),
    (
        "/admin/decision.js",
        JAVASCRIPT,
        include_str!("admin/decision.js"),
    ),
    (
        "/admin/needs.js",
        JAVASCRIPT,
        include_str!("admin/needs.js"),
    ),
    (
        "/admin/workspace.js",
        JAVASCRIPT,
        include_str!("admin/workspace.js"),
    ),
    (
        "/admin/timeline.js",
        JAVASCRIPT,
        include_str!("admin/timeline.js"),
    ),
    ("/admin/task.js", JAVASCRIPT, include_str!("admin/task.js")),
    (
        "/admin/forms.js",
        JAVASCRIPT,
        include_str!("admin/forms.js"),
    ),
    (
        "/admin/files.js",
        JAVASCRIPT,
        include_str!("admin/files.js"),
    ),
    (
        "/admin/search.js",
        JAVASCRIPT,
        include_str!("admin/search.js"),
    ),
    (
        "/admin/portal.css",
        STYLESHEET,
        concat!(
            include_str!("admin/tokens.css"),
            include_str!("admin/base.css"),
            include_str!("admin/shell.css"),
            include_str!("admin/tree.css"),
            include_str!("admin/project.css"),
            include_str!("admin/needs.css"),
            include_str!("admin/workspace.css"),
            include_str!("admin/decision.css"),
            include_str!("admin/timeline.css"),
            include_str!("admin/dialog.css"),
            include_str!("admin/forms.css"),
            include_str!("admin/files.css"),
            include_str!("admin/search.css"),
        ),
    ),
];

fn parse_artifact_roots(roots: &std::ffi::OsStr) -> Result<Vec<std::path::PathBuf>> {
    std::env::split_paths(roots)
        .filter(|path| !path.as_os_str().is_empty())
        .map(|path| {
            anyhow::ensure!(
                path.is_absolute(),
                "ORI_ARTIFACT_ROOTS entry {} must be an absolute path",
                path.display()
            );
            Ok(path)
        })
        .collect()
}

#[test]
fn artifact_roots_skip_empty_entries_and_reject_relative_paths() {
    let roots = parse_artifact_roots(std::ffi::OsStr::new(":/one::/two:")).unwrap();
    assert_eq!(roots, ["/one", "/two"].map(std::path::PathBuf::from));
    assert!(
        parse_artifact_roots(std::ffi::OsStr::new(""))
            .unwrap()
            .is_empty()
    );
    let error = parse_artifact_roots(std::ffi::OsStr::new("/one:relative/dir")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "ORI_ARTIFACT_ROOTS entry relative/dir must be an absolute path"
    );
}

pub async fn serve(
    port: u16,
    search: crate::search::SearchOptions,
    mut artifact_roots: Vec<std::path::PathBuf>,
) -> Result<()> {
    if let Some(roots) = std::env::var_os("ORI_ARTIFACT_ROOTS") {
        artifact_roots.extend(parse_artifact_roots(&roots)?);
    }
    let semantic = search.semantic();
    let factory = search.factory();
    // SAFETY: serve starts once, before opening any SQLite connection or starting ledger workers.
    // Ori does not use SQLite's process-wide allocation counters or heap limits.
    let status =
        unsafe { rusqlite::ffi::sqlite3_config(rusqlite::ffi::SQLITE_CONFIG_MEMSTATUS, 0_i32) };
    anyhow::ensure!(
        status == rusqlite::ffi::SQLITE_OK,
        "configure SQLite allocation statistics: {status}"
    );
    use tokio::signal::unix::{SignalKind, signal};
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    let port = listener.local_addr()?.port();
    let store = Store::with_search(
        Ledger::open(state_dir()?)?.with_artifact_roots(artifact_roots)?,
        factory,
    );
    store.start_search()?;
    let server = Server::new(store.clone());
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true);
    let mcp = StreamableHttpService::new(
        move || Ok(server.clone()),
        LocalSessionManager::default().into(),
        config,
    );
    let (shutdown, stopping) = tokio::sync::watch::channel(false);
    let listener = shutdown::ServerSocket(listener, stopping.clone());
    let assets = ASSETS
        .iter()
        .fold(Router::new(), |router, &(path, kind, body)| {
            router.route(
                path,
                get(async move || ([(header::CONTENT_TYPE, kind)], body)),
            )
        });
    let app = assets
        .route("/", get(panel))
        .route(
            "/favicon.ico",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "image/x-icon")],
                    include_bytes!("admin/favicon.ico").as_slice(),
                )
            }),
        )
        .route(
            "/apple-touch-icon.png",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "image/png")],
                    include_bytes!("admin/apple-touch-icon.png").as_slice(),
                )
            }),
        )
        .route(
            "/admin/vocabulary.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, JAVASCRIPT)],
                    format!(
                        "export const daemonVersion = \"{}\";\n{}",
                        env!("CARGO_PKG_VERSION"),
                        crate::vocabulary::module()
                    ),
                )
            }),
        )
        .route(crate::daemon::EVENTS, get(events))
        .route(crate::daemon::IMPORT, post(import_project))
        .route(
            "/admin/api/commands",
            get(async || Json(operations::catalog())),
        )
        .route(crate::daemon::UPLOAD, post(transfer::upload))
        .route(crate::daemon::DOWNLOAD, get(transfer::artifact))
        .route(
            "/api/{service}/{method}",
            post(crate::transport::http::<crate::rpc::Services>),
        )
        .route(
            crate::daemon::WS,
            get(crate::transport::websocket::<crate::rpc::Services>),
        )
        .layer(Extension(crate::rpc::Services::new(
            store.clone(),
            semantic,
        )))
        .route_service(crate::daemon::MCP, mcp)
        .layer(middleware::from_fn(shutdown::admit))
        .layer(Extension(stopping))
        .with_state(store)
        .layer(middleware::from_fn_with_state(port, local_access))
        .into_make_service_with_connect_info::<shutdown::Dispatched>();
    eprintln!("Ori listening on {}/", crate::daemon::origin(port));
    let drain = shutdown.clone();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = interrupt.recv() => {},
                _ = terminate.recv() => {},
            }
            shutdown.send_replace(true);
        })
        .await?;
    // Upgraded WebSockets outlive hyper and retain a receiver until admitted work finishes.
    drain.closed().await;
    Ok(())
}

#[cfg(test)]
mod changes_tests {
    use super::*;
    use futures_util::StreamExt;

    #[tokio::test]
    async fn lagged_stream_reads_the_committed_generation() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let project = temp.path().canonicalize()?.join("work");
        std::fs::create_dir(&project)?;
        let ledger = Ledger::open(temp.path().join("registry"))?;
        let store = Store::with_search(ledger, crate::search::SearchOptions::default().factory());
        let project = store
            .register(project.to_str().unwrap().to_owned(), None)
            .await?;
        let status = || {
            store.call(
                "project_status",
                json!({"project":project}).as_object().unwrap().clone(),
            )
        };
        let initial = status().await?["generation"].as_i64().unwrap();
        let (_stop, stopping) = tokio::sync::watch::channel(false);
        let response = events(
            State(store.clone()),
            Extension(stopping),
            Query(EventFilter {
                project: Some(format!("{project}/.")),
            }),
        )
        .await?;
        let mut frames = response.into_body().into_data_stream();
        let snapshot = |generation: i64| {
            let data = json!({"projects":[{"project":project,"generation":generation}]});
            format!("event: snapshot\ndata: {data}\n\n")
        };
        assert_eq!(frames.next().await.unwrap()?, snapshot(initial));
        const WRITES: i64 = 270;
        for n in 0..WRITES {
            let args = json!({
                "project": project, "type": "task", "author": {"kind":"owner"},
                "title": format!("Work {n}")
            });
            store
                .call("task_add", args.as_object().unwrap().clone())
                .await?;
        }
        let committed = status().await?["generation"].as_i64().unwrap();
        assert_eq!(committed, initial + WRITES);
        assert_eq!(frames.next().await.unwrap()?, snapshot(committed));
        Ok(())
    }
}

#[test]
fn admission_matrix() {
    const IP: &[u8] = b"127.0.0.1:8000";
    const LOCAL: &[u8] = b"localhost:8000";
    const ORIGIN: &[u8] = b"http://127.0.0.1:8000";
    const ADMIN: &str = "/admin/api/commands";
    const CLI: &str = "/cli/project/import";
    type Row = (
        &'static [&'static [u8]],
        &'static [&'static [u8]],
        bool,
        &'static str,
        Method,
        bool,
    );
    let rows: &[Row] = &[
        (&[IP], &[], false, ADMIN, Method::GET, true),
        (
            &[LOCAL],
            &[b"http://localhost:8000"],
            false,
            ADMIN,
            Method::POST,
            true,
        ),
        (&[LOCAL], &[ORIGIN], false, ADMIN, Method::POST, false),
        (
            &[IP],
            &[b"http://localhost:8000"],
            false,
            "/",
            Method::GET,
            false,
        ),
        (&[b"127.0.0.1:8001"], &[], false, "/", Method::GET, false),
        (&[], &[], false, "/", Method::GET, false),
        (&[IP, IP], &[], false, "/", Method::GET, false),
        (&[b"\xff"], &[], false, "/", Method::GET, false),
        (&[IP], &[ORIGIN, ORIGIN], false, "/", Method::GET, false),
        (&[IP], &[b"\xff"], false, "/", Method::GET, false),
        (&[IP], &[], false, ADMIN, Method::POST, false),
        (&[IP], &[ORIGIN], false, ADMIN, Method::POST, true),
        (&[IP], &[], true, CLI, Method::POST, false),
        (&[IP], &[ORIGIN], false, CLI, Method::POST, false),
        (&[IP], &[], false, CLI, Method::POST, true),
        (&[IP], &[], false, "/", Method::POST, true),
    ];
    for (i, &(hosts, origins, fetch, path, ref method, expected)) in rows.iter().enumerate() {
        let mut headers = HeaderMap::new();
        for (name, values) in [(header::HOST, hosts), (header::ORIGIN, origins)] {
            for value in values {
                headers.append(&name, header::HeaderValue::from_bytes(value).unwrap());
            }
        }
        if fetch {
            headers.insert("sec-fetch-mode", header::HeaderValue::from_static("cors"));
        }

        assert_eq!(admit(8000, &headers, path, method), expected, "row {i}");
    }
}
