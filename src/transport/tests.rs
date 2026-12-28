use super::*;
use axum::{
    Router,
    routing::{get, post},
};
use futures_util::{SinkExt, StreamExt};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tokio::{net::TcpListener, sync::Notify};
use tokio_tungstenite::{connect_async, tungstenite::Message as Wire};

const WAIT: Duration = Duration::from_secs(5);
// Echo frames encoded by FireTether's BaboonFrameCodec for the same request in both encodings.
const JSON: &str = r#"{"kind":0,"messageId":"3f2504e0-4f89-41d3-9a0c-0305e82c3301","serviceName":"Echo","methodName":"echo","payload":"{\"a\":123}"}"#;
const BINARY: &[u8] = &[
    0, 224, 4, 37, 63, 137, 79, 211, 65, 154, 12, 3, 5, 232, 44, 51, 1, 4, 69, 99, 104, 111, 4,
    101, 99, 104, 111, 2, 0, 0, 0, 0, 255,
];

#[derive(Default)]
struct Echo {
    count: AtomicUsize,
    started: Notify,
    release: Notify,
    done: Notify,
}

impl Invoke for Arc<Echo> {
    async fn invoke(
        &self,
        service: &str,
        method: &str,
        payload: Payload<'_>,
    ) -> Result<Vec<u8>, Failure> {
        self.count.fetch_add(1, Ordering::Relaxed);
        match (service, method) {
            ("Echo", "echo") => {}
            ("Echo", "wait") => {
                self.started.notify_one();
                self.release.notified().await;
                self.done.notify_one();
            }
            ("Echo", "refuse") => {
                return Err(Failure::json(
                    StatusCode::CONFLICT,
                    r#"{"code":"conflict"}"#.into(),
                ));
            }
            _ => return Err(Failure::protocol(StatusCode::NOT_FOUND, "no method")),
        }
        Ok(match payload {
            Payload::Json(data) | Payload::Ueba(data) => data.to_vec(),
        })
    }
}

async fn listen() -> (String, Arc<Echo>, watch::Sender<bool>) {
    let service = Arc::new(Echo::default());
    let (addr, shutdown) = serve_test(service.clone()).await;
    (addr, service, shutdown)
}

async fn serve_test<S: Invoke>(service: S) -> (String, watch::Sender<bool>) {
    let (shutdown, stop) = watch::channel(false);
    let mut graceful = stop.clone();
    let app = Router::new()
        .route("/api/{service}/{method}", post(http::<S>))
        .route("/api/ws", get(websocket::<S>))
        .layer(Extension(service.clone()))
        .layer(Extension(stop));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let _ = graceful.wait_for(|v| *v).await;
            })
            .await
            .unwrap();
    });
    (addr.to_string(), shutdown)
}

#[tokio::test]
async fn http_dispatch() {
    let (addr, echo, shutdown) = listen().await;
    let url = format!("http://{addr}/api/Echo");
    let client = reqwest::Client::builder()
        .timeout(WAIT)
        .no_proxy()
        .build()
        .unwrap();
    let call = || client.post(format!("{url}/echo"));
    for (request, status) in [
        (call().header("Content-Type", "application/json; bad"), 400),
        (
            call().header("Content-Type", "application/json; a=x; A=y"),
            400,
        ),
        (call().header("Content-Type", "text/plain"), 415),
        (call().header("Origin", format!("http://{addr}")), 415),
        (call().header("sec-fetch-mode", "same-origin"), 415),
        (client.get(format!("{url}/echo")), 405),
    ] {
        assert_eq!(request.send().await.unwrap().status(), status);
    }
    assert_eq!(echo.count.load(Ordering::Relaxed), 0);
    for (request, ty, data) in [
        (call(), "application/json", &b"{}"[..]),
        (
            call().header("Content-Type", "Application/JSON; charset=utf-8"),
            "application/json",
            b"{}",
        ),
        (
            call().header("Content-Type", "application/octet-stream"),
            "application/octet-stream",
            b"\x00\xff",
        ),
    ] {
        let response = request.body(data).send().await.unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(response.headers()[CONTENT_TYPE], ty);
        assert_eq!(response.bytes().await.unwrap(), data);
    }
    assert_eq!(
        client
            .post(format!("{url}/absent"))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    let response = client
        .post(format!("{url}/refuse"))
        .header(CONTENT_TYPE, "application/octet-stream")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 409);
    assert_eq!(response.headers()[CONTENT_TYPE], "application/json");
    assert_eq!(response.text().await.unwrap(), r#"{"code":"conflict"}"#);
    shutdown.send_replace(true);
    timeout(WAIT, shutdown.closed()).await.unwrap();
}

#[test]
fn firetether_vectors_and_invalid_frames() {
    let Some(frame::Frame::Request(request)) = frame::Frame::json(JSON) else {
        panic!("request")
    };
    let Some(frame::Frame::Request(binary)) = frame::Frame::binary(Bytes::from_static(BINARY))
    else {
        panic!("request")
    };
    assert_eq!(request.id, binary.id);
    let err = || Failure::protocol(StatusCode::NOT_FOUND, "no method");
    assert_eq!(request.respond(Err(err())),Message::Text(r#"{"kind":2,"messageId":"3f2504e0-4f89-41d3-9a0c-0305e82c3301","message":"no method"}"#.into()));
    assert_eq!(
        binary.respond(Err(err())),
        Message::Binary(Bytes::from_static(&[
            2, 224, 4, 37, 63, 137, 79, 211, 65, 154, 12, 3, 5, 232, 44, 51, 1, 9, 110, 111, 32,
            109, 101, 116, 104, 111, 100
        ]))
    );
    for text in [
        JSON.replace("3f2504e0", "invalid"),
        JSON.replace("kind\":0", "kind\":1"),
        JSON.replace("Echo", &"x".repeat(256)),
        JSON.replace("payload", "oops"),
    ] {
        assert!(!matches!(
            frame::Frame::json(&text),
            Some(frame::Frame::Request(_))
        ));
    }
    for len in 0..BINARY.len() {
        assert!(frame::Frame::binary(Bytes::copy_from_slice(&BINARY[..len])).is_none());
    }
    for (start, bytes) in [
        (0, &[1][..]),
        (17, &[0x80, 2]),
        (17, &[0x80, 0x80, 0x80, 0x80, 0x80]),
        (27, &[255; 4]),
        (27, &[1, 0, 0, 0]),
    ] {
        let mut frame = BINARY.to_vec();
        frame[start..start + bytes.len()].copy_from_slice(bytes);
        assert!(!matches!(
            frame::Frame::binary(frame.into()),
            Some(frame::Frame::Request(_))
        ));
    }
}

#[tokio::test]
async fn concurrent_requests_and_shutdown() {
    let (addr, echo, shutdown) = listen().await;
    let url = format!("ws://{addr}/api/ws");
    let (mut a, _) = connect_async(&url).await.unwrap();
    let (mut b, _) = connect_async(&url).await.unwrap();
    let held = JSON.replace("echo", "wait").replace("3301", "3302");
    a.send(Wire::Text(held.into())).await.unwrap();
    timeout(WAIT, echo.started.notified()).await.unwrap();
    a.send(Wire::Binary(Bytes::from_static(BINARY)))
        .await
        .unwrap();
    b.send(Wire::Text(JSON.into())).await.unwrap();
    let mut expected = BINARY.to_vec();
    expected[0] = 1;
    assert_eq!(
        timeout(WAIT, a.next()).await.unwrap().unwrap().unwrap(),
        Wire::Binary(expected.into())
    );
    assert_eq!(
        timeout(WAIT, b.next()).await.unwrap().unwrap().unwrap(),
        Wire::Text(JSON.replace("kind\":0", "kind\":1").into())
    );
    b.send(Wire::Text(JSON.replace("kind\":0", "kind\":1").into()))
        .await
        .unwrap();
    assert!(!matches!(
        timeout(WAIT, b.next()).await.unwrap(),
        Some(Ok(Wire::Text(_) | Wire::Binary(_)))
    ));
    a.close(None).await.unwrap();
    shutdown.send_replace(true);
    echo.release.notify_one();
    timeout(WAIT, shutdown.closed()).await.unwrap();
    timeout(WAIT, echo.done.notified()).await.unwrap();
    assert_eq!(echo.count.load(Ordering::Relaxed), 3);
}
#[test]
fn media_parameter_rules() {
    let mut mismatches = Vec::new();
    for (value, expected) in [
        ("garbage", 415),
        ("application/json ; charset=utf-8", 200),
        ("application/json\t;\tcharset=utf-8", 200),
        ("application/json;", 200),
        ("application/json; x= y", 200),
        (r#"application/json; x="a\"b""#, 200),
        ("application/json; x*=utf-8''%zz", 400),
        ("application/json; x*=utf-8''ok'%zz", 400),
        ("application/json; x*=us-ascii''%C3%A9", 400),
        ("application/json; x*=utf-8''valid; x*0*=utf-8''%zz", 400),
        ("application/json; x*0=ok; x*0*=utf-8''%zz", 400),
        ("application/json; x*0=ok; x*1=plain; x*1*=%zz", 400),
        ("application/json; x*2*=%zz", 400),
        ("application/json; x*0*=utf-8''ok; x*2*=%zz", 400),
        ("application/json; x*0*=utf-8''ok; x*1=100%; x*2*=%20", 200),
        ("application/json; x*0*=iso-8859-1''abc; x*1*=%E9", 200),
        ("application/json; x=", 400),
        ("application/json; name*0*=utf-8''%C3; name*1*=%A9", 200),
        ("application/json; name*0*=utf-8''%C3; name*1*=%28", 400),
        (
            "application/json; name*0*=utf-8''ok; name*1*=; name*2*=tail",
            200,
        ),
        ("application/json; x*=iso-8859-1''%zz", 200),
        ("application/octet-stream; foo=\"bar; baz\"", 200),
        ("application/json;;charset=utf-8", 400),
        ("application/json; =utf-8", 400),
    ] {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, value.parse().unwrap());
        let status = match media_type(&headers) {
            Ok(ty)
                if matches!(
                    ty.essence_str(),
                    "application/json" | "application/octet-stream"
                ) =>
            {
                200
            }
            Ok(_) => 415,
            Err(f) => f.status.as_u16(),
        };
        if status != expected {
            mismatches.push((value, status, expected));
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}
mod reverse_tests;
