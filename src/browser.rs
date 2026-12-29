use crate::{mcp::Server, operations, store::Store};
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
pub(crate) mod shutdown;
mod transfer;
mod api {
    pub(super) type Error = crate::error::OriError;
    pub(super) type Api<T> = std::result::Result<T, Error>;
}
use api::{Api, Error};
pub(crate) mod vocabulary;

impl crate::rpc::Executor for Store {
    async fn call_operation(
        &self,
        op: &'static operations::Operation,
        args: serde_json::Map<String, Value>,
    ) -> Api<Value> {
        self.call_operation(op, args).await
    }
}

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
    fn authority(port: u16, value: &str) -> &str {
        if port == 80 {
            value.strip_suffix(":80").unwrap_or(value)
        } else {
            value
        }
    }
    let Some(actual) = single(headers, header::HOST)
        .map(|h| authority(port, h))
        .filter(|h| *h == authority(port, &host) || *h == authority(port, &localhost))
    else {
        return false;
    };
    let origin = single(headers, header::ORIGIN);
    let mismatch = headers.contains_key(header::ORIGIN)
        && !origin
            .and_then(|o| o.strip_prefix("http://"))
            .is_some_and(|o| authority(port, o) == actual);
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
static ASSETS: [(&str, &str, &str); 33] = [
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
        "/admin/decision_card.js",
        JAVASCRIPT,
        include_str!("admin/decision_card.js"),
    ),
    (
        "/admin/router.js",
        JAVASCRIPT,
        include_str!("admin/router.js"),
    ),
    (
        "/admin/layers.js",
        JAVASCRIPT,
        include_str!("admin/layers.js"),
    ),
    ("/admin/live.js", JAVASCRIPT, include_str!("admin/live.js")),
    (
        "/admin/shell.js",
        JAVASCRIPT,
        include_str!("admin/shell.js"),
    ),
    (
        "/admin/paging.js",
        JAVASCRIPT,
        include_str!("admin/paging.js"),
    ),
    ("/admin/tags.js", JAVASCRIPT, include_str!("admin/tags.js")),
    (
        "/admin/read_errors.js",
        JAVASCRIPT,
        include_str!("admin/read_errors.js"),
    ),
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
        "/admin/selection.js",
        JAVASCRIPT,
        include_str!("admin/selection.js"),
    ),
    ("/admin/bulk.js", JAVASCRIPT, include_str!("admin/bulk.js")),
    (
        "/admin/export.js",
        JAVASCRIPT,
        include_str!("admin/export.js"),
    ),
    (
        "/admin/task_items.js",
        JAVASCRIPT,
        include_str!("admin/task_items.js"),
    ),
    (
        "/admin/task_table.js",
        JAVASCRIPT,
        include_str!("admin/task_table.js"),
    ),
    (
        "/admin/swimlanes.js",
        JAVASCRIPT,
        include_str!("admin/swimlanes.js"),
    ),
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
            include_str!("admin/task_table.css"),
            include_str!("admin/swimlanes.css"),
            include_str!("admin/project.css"),
            include_str!("admin/needs.css"),
            include_str!("admin/workspace.css"),
            include_str!("admin/decision.css"),
            include_str!("admin/timeline.css"),
            include_str!("admin/dialog.css"),
            include_str!("admin/forms.css"),
            include_str!("admin/files.css"),
            include_str!("admin/selection.css"),
            include_str!("admin/bulk.css"),
            include_str!("admin/search.css"),
        ),
    ),
];

pub(crate) fn router(
    port: u16,
    store: Store,
    semantic_fix: Option<&'static str>,
    stopping: tokio::sync::watch::Receiver<bool>,
) -> Router {
    let server = Server::new(store.clone());
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true);
    let mcp = StreamableHttpService::new(
        move || Ok(server.clone()),
        LocalSessionManager::default().into(),
        config,
    );
    let assets = ASSETS
        .iter()
        .fold(Router::new(), |router, &(path, kind, body)| {
            router.route(
                path,
                get(async move || ([(header::CONTENT_TYPE, kind)], body)),
            )
        });
    assets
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
                        vocabulary::module()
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
        .route(crate::daemon::EXPORT, post(transfer::export_tasks))
        .route(
            "/api/{service}/{method}",
            post(crate::transport::http::<crate::rpc::Services<Store>>),
        )
        .route(
            crate::daemon::WS,
            get(crate::transport::websocket::<crate::rpc::Services<Store>>),
        )
        .layer(Extension(crate::rpc::Services::new(
            store.clone(),
            semantic_fix,
        )))
        .route_service(crate::daemon::MCP, mcp)
        .layer(middleware::from_fn(shutdown::admit))
        .layer(Extension(stopping))
        .with_state(store)
        .layer(middleware::from_fn_with_state(port, local_access))
}

#[cfg(test)]
mod changes_tests {
    use super::*;
    use crate::ledger::Ledger;
    use anyhow::Result;
    use futures_util::StreamExt;

    #[tokio::test]
    async fn lagged_stream_reads_the_committed_generation() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let project = temp.path().canonicalize()?.join("work");
        std::fs::create_dir(&project)?;
        let ledger = Ledger::open(temp.path().join("registry"))?;
        let store = Store::with_search(ledger, crate::search::SearchOptions::default().factory());
        let project = store
            .call(
                "project_add",
                operations::into_arguments(json!({"project":project})),
            )
            .await?["project"]
            .as_str()
            .unwrap()
            .to_owned();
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

#[tokio::test]
async fn export_refuses_new_requests_during_shutdown() -> anyhow::Result<()> {
    use axum::extract::connect_info::MockConnectInfo;

    let root = tempfile::tempdir()?;
    let store = Store::for_test(root.path().join("home"))?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    let origin = crate::daemon::origin(port);
    let (_shutdown, stopping) = tokio::sync::watch::channel(true);
    let app =
        router(port, store, None, stopping).layer(MockConnectInfo(shutdown::Dispatched::default()));
    let request = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .no_proxy()
        .build()?
        .post(format!("{origin}{}", crate::daemon::EXPORT))
        .header(header::ORIGIN, origin)
        .json(&json!({"project":"/p","format":"summary","items":[]}));
    let response = tokio::select! {
        result = axum::serve(listener, app) => panic!("server exited early: {result:?}"),
        response = request.send() => response?,
    };
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[test]
fn portal_text_changes_follow_the_operation_catalog() {
    use crate::services::camel;

    let mut table = String::from("const TEXT_CHANGES = Object.freeze({\n");
    for op in operations::OPERATIONS {
        let fields: Vec<_> = op
            .fields
            .iter()
            .filter(|field| field.is_text_change())
            .map(|field| camel(field.name))
            .collect();
        if !fields.is_empty() {
            table.push_str(&format!("  {}: {:?},\n", camel(op.name), fields.join(" ")));
        }
    }
    table.push_str("});");
    assert!(
        include_str!("admin/api.js").contains(&table),
        "Expected generated table:\n{table}"
    );
}

#[test]
fn http_default_port_is_optional_for_same_origin_requests() {
    for host in ["127.0.0.1", "localhost"] {
        for authority in [host.to_owned(), format!("{host}:80")] {
            for origin in [format!("http://{host}"), format!("http://{host}:80")] {
                let mut headers = HeaderMap::new();
                headers.insert(header::HOST, authority.parse().unwrap());
                headers.insert(header::ORIGIN, origin.parse().unwrap());
                assert!(admit(80, &headers, "/admin/api/a", &Method::POST));
                assert!(!admit(81, &headers, "/admin/api/a", &Method::POST));
                headers.insert(header::ORIGIN, "http://localhost".parse().unwrap());
                assert_eq!(admit(80, &headers, "/", &Method::GET), host == "localhost");
            }
        }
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
