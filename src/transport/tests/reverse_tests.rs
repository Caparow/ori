use super::*;
use ori_api::{
    baboon_runtime::BaboonCodecContext,
    ori::api::{
        status_service_client::StatusServiceClient, statusservice::getversioninfo::input::In,
    },
};
use serde_json::{Value, json};
use tokio::sync::mpsc;

type Adapters = (Transport<[u8], Vec<u8>>, Transport<str, String>);
#[derive(Clone)]
struct Host(mpsc::UnboundedSender<Adapters>);

impl Invoke for Host {
    const REVERSE_CALLS: bool = true;

    fn connected(&self, ueba: Transport<[u8], Vec<u8>>, json: Transport<str, String>) {
        self.0.send((ueba, json)).unwrap();
    }
    async fn invoke(&self, _: &str, _: &str, payload: Payload<'_>) -> Result<Vec<u8>, Failure> {
        let (Payload::Json(bytes) | Payload::Ueba(bytes)) = payload;
        Ok(bytes.to_vec())
    }
}

#[tokio::test]
async fn only_participating_services_receive_reverse_calls() {
    assert!(peer::connect(&Arc::new(Echo::default())).is_none());
    let (tx, mut peers) = mpsc::unbounded_channel();
    let (calls, mut outgoing) = peer::connect(&Host(tx)).unwrap();
    let (_, json) = peers.try_recv().unwrap();
    let pending = tokio::spawn(json("Echo", "read", "{}"));
    let (id, message) = timeout(WAIT, outgoing.recv()).await.unwrap().unwrap();
    assert!(calls.contains(id));
    let reply = message.into_text().unwrap().replace("kind\":0", "kind\":1");
    calls.settle(frame::Frame::json(&reply).unwrap());
    assert_eq!(
        timeout(WAIT, pending).await.unwrap().unwrap().unwrap(),
        "{}"
    );
    assert!(!calls.contains(id));
}

type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn receive(socket: &mut Socket) -> Wire {
    timeout(WAIT, socket.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap()
}

async fn text(socket: &mut Socket) -> Value {
    serde_json::from_str(receive(socket).await.to_text().unwrap()).unwrap()
}

fn respond(call: &Value, value: &str) -> Wire {
    let mut reply = call.clone();
    reply["kind"] = json!(1);
    reply["payload"] = json!(value);
    Wire::Text(reply.to_string().into())
}

#[tokio::test]
async fn generated_client_calls_both_encodings_on_one_connection() {
    let (tx, mut peers) = mpsc::unbounded_channel();
    let (addr, stop) = serve_test(Host(tx)).await;
    let (mut socket, _) = connect_async(format!("ws://{addr}/api/ws")).await.unwrap();
    let (ueba, json) = peers.recv().await.unwrap();
    let client = StatusServiceClient::new(ueba, json, BaboonCodecContext::Compact);
    let calls = async {
        let (text, binary) = tokio::join!(
            client.get_version_info_json(In {}),
            client.get_version_info(In {})
        );
        assert_eq!(text.unwrap().current, "text");
        assert_eq!(binary.unwrap().current, "bin");
    };
    let peer = async {
        let first = receive(&mut socket).await;
        let second = receive(&mut socket).await;
        for call in [second, first] {
            let response = match call {
                Wire::Text(request) => {
                    let request: Value = serde_json::from_str(&request).unwrap();
                    assert_eq!(request["serviceName"], "StatusService");
                    assert_eq!(request["methodName"], "getVersionInfo");
                    assert_eq!(request["payload"], "{}");
                    respond(&request, r#"{"current":"text","minimum":"1"}"#)
                }
                Wire::Binary(request) => {
                    let mut response = request.to_vec();
                    assert_eq!(response[0], 0);
                    assert_eq!(
                        &response[17..],
                        b"\x0dStatusService\x0egetVersionInfo\x01\0\0\0\0"
                    );
                    response[0] = 1;
                    response.truncate(response.len() - 5);
                    response.extend_from_slice(b"\x07\0\0\0\0\x03bin\x011");
                    Wire::Binary(response.into())
                }
                _ => panic!("expected RPC"),
            };
            socket.send(response).await.unwrap();
        }
    };
    timeout(WAIT, async {
        tokio::join!(calls, peer);
    })
    .await
    .unwrap();
    stop.send_replace(true);
    timeout(WAIT, stop.closed()).await.unwrap();
}

#[tokio::test]
async fn correlated_calls_are_local_to_each_peer() {
    let (tx, mut peers) = mpsc::unbounded_channel();
    let (addr, stop) = serve_test(Host(tx)).await;
    let url = format!("ws://{addr}/api/ws");
    let (mut a, _) = connect_async(&url).await.unwrap();
    let (_, a_json) = peers.recv().await.unwrap();
    let (mut b, _) = connect_async(&url).await.unwrap();
    let (b_ueba, b_json) = peers.recv().await.unwrap();

    let first = tokio::spawn(a_json("Echo", "read", "1"));
    let one = text(&mut a).await;
    let second = tokio::spawn(a_json("Echo", "read", "2"));
    let two = text(&mut a).await;
    assert_ne!(one["messageId"], two["messageId"]);
    b.send(respond(&one, "wrong peer")).await.unwrap();
    // An inbound round-trip establishes that the other connection processed the stray response.
    b.send(Wire::Text(JSON.into())).await.unwrap();
    assert_eq!(text(&mut b).await["kind"], 1);
    let mut wrong = one.clone();
    wrong["methodName"] = json!("write");
    a.send(respond(&wrong, "wrong method")).await.unwrap();
    let id = uuid::Uuid::parse_str(one["messageId"].as_str().unwrap()).unwrap();
    let mut bytes = vec![2];
    bytes.extend(id.to_bytes_le());
    bytes.extend(b"\x03bad");
    a.send(Wire::Binary(bytes.into())).await.unwrap();
    a.send(respond(&two, "second")).await.unwrap();
    assert_eq!(
        timeout(WAIT, second).await.unwrap().unwrap().unwrap(),
        "second"
    );
    a.send(respond(&two, "duplicate")).await.unwrap();
    a.send(respond(&one, "first")).await.unwrap();
    assert_eq!(
        timeout(WAIT, first).await.unwrap().unwrap().unwrap(),
        "first"
    );

    let closing = tokio::spawn(a_json("Echo", "read", "3"));
    let _ = text(&mut a).await;
    let error = tokio::spawn(b_json("Echo", "read", "4"));
    let request = text(&mut b).await;
    a.close(None).await.unwrap();
    assert_eq!(
        timeout(WAIT, closing)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err()
            .to_string(),
        "Peer disconnected"
    );
    b.send(Wire::Text(
        json!({"kind":2,"messageId":request["messageId"],"message":"refused"})
            .to_string()
            .into(),
    ))
    .await
    .unwrap();
    assert_eq!(
        timeout(WAIT, error)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err()
            .to_string(),
        "refused"
    );
    let error = tokio::spawn(b_ueba("Echo", "read", b"test"));
    let mut bytes = receive(&mut b).await.into_data().to_vec();
    bytes.truncate(17);
    bytes[0] = 2;
    bytes.extend(b"\x03bad");
    b.send(Wire::Binary(bytes.into())).await.unwrap();
    assert_eq!(
        timeout(WAIT, error)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err()
            .to_string(),
        "bad"
    );
    let closing = tokio::spawn(b_json("Echo", "read", "5"));
    let _ = text(&mut b).await;
    stop.send_replace(true);
    assert_eq!(
        timeout(WAIT, closing)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err()
            .to_string(),
        "Peer disconnected"
    );
    timeout(WAIT, stop.closed()).await.unwrap();
}

#[tokio::test]
async fn release_after_cancel_timeout_and_send_failure() {
    assert_eq!(REPLY_TIMEOUT, Duration::from_secs(30));
    let (tx, mut peers) = mpsc::unbounded_channel();
    let calls = peer::PendingCalls::default();
    let mut outgoing = calls.connected(&Host(tx.clone()), Duration::ZERO);
    let (_, json) = peers.recv().await.unwrap();
    assert_eq!(
        json("Echo", "read", "{}").await.unwrap_err().to_string(),
        "Peer request timed out"
    );
    let (expired, msg) = outgoing.recv().await.unwrap();
    let late = msg.into_text().unwrap().replace("kind\":0", "kind\":1");
    let mut rx = calls.connected(&Host(tx), REPLY_TIMEOUT);
    let (_, json) = peers.recv().await.unwrap();
    let pending = tokio::spawn(json("Echo", "read", "{}"));
    let (id, _) = rx.recv().await.unwrap();
    calls.settle(frame::Frame::json(&late).unwrap());
    assert_ne!(expired, id);
    assert!(calls.contains(id));
    pending.abort();
    assert!(pending.await.unwrap_err().is_cancelled());
    assert!(!calls.contains(id));
    drop(rx);
    for _ in 0..=MAX_PENDING {
        assert_eq!(
            json("Echo", "read", "{}").await.unwrap_err().to_string(),
            "Cannot queue peer request"
        );
    }
}
