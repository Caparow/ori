//! Edit a disposable task once and check the conflict returned for a stale edit.
use futures_util::{SinkExt, StreamExt};
use ori_api::{
    baboon_runtime::{BaboonCodecContext, bin_tools},
    ori::api::{
        Failure,
        task_service_client::TaskServiceClient,
        taskservice::{taskshow, taskupdate},
    },
};
use serde_json::{Value, json};
use std::{error::Error, sync::Arc, time::Duration};
use tokio::{net::TcpStream, sync::Mutex, time::timeout};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};
use uuid::Uuid;

type TransportError = Box<dyn Error + Send + Sync>;
const WAIT: Duration = Duration::from_secs(15);

#[derive(Debug)]
struct Refusal(Failure);

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.0.code, self.0.message)
    }
}
impl Error for Refusal {}

fn failure(text: &str) -> TransportError {
    match Failure::from_json(text) {
        Ok(value) => Refusal(value).into(),
        Err(_) => format!("Transport error: {text}").into(),
    }
}

enum Endpoint {
    Http(String, reqwest::Client),
    Socket(Box<Mutex<WebSocketStream<MaybeTlsStream<TcpStream>>>>),
}

struct Request {
    id: Uuid,
    service: String,
    method: String,
    data: Vec<u8>,
    json: bool,
}

impl Request {
    fn new(service: &str, method: &str, data: &[u8], json: bool) -> Self {
        Self {
            id: Uuid::new_v4(),
            service: service.into(),
            method: method.into(),
            data: data.to_vec(),
            json,
        }
    }

    fn header(&self, kind: u8) -> Result<Vec<u8>, TransportError> {
        let mut bytes = vec![kind];
        bytes.extend(self.id.to_bytes_le());
        bin_tools::write_string(&mut bytes, &self.service)?;
        bin_tools::write_string(&mut bytes, &self.method)?;
        Ok(bytes)
    }

    fn frame(&self) -> Result<Message, TransportError> {
        if self.json {
            let frame = json!({"kind":0,"messageId":self.id.to_string(),"serviceName":self.service,
                "methodName":self.method,"payload":str::from_utf8(&self.data)?});
            Ok(Message::Text(frame.to_string().into()))
        } else {
            let mut bytes = self.header(0)?;
            bin_tools::write_bytes(&mut bytes, &self.data)?;
            Ok(Message::Binary(bytes.into()))
        }
    }

    fn decode(&self, message: Message) -> Result<Vec<u8>, TransportError> {
        match message {
            Message::Text(text) if self.json => {
                let reply: Value = serde_json::from_str(&text)?;
                if reply["messageId"] != self.id.to_string() {
                    return Err("Unexpected ID".into());
                }
                if reply["kind"] == 2 {
                    return Err(failure(reply["message"].as_str().ok_or("Missing error")?));
                }
                if reply["kind"] != 1
                    || reply["serviceName"] != self.service
                    || reply["methodName"] != self.method
                {
                    return Err("Unexpected response".into());
                }
                Ok(reply["payload"]
                    .as_str()
                    .ok_or("Missing payload")?
                    .as_bytes()
                    .to_vec())
            }
            Message::Binary(bytes) if !self.json => {
                if bytes.first() == Some(&2) && bytes.get(1..17) == Some(&self.id.to_bytes_le()) {
                    let body = &bytes[17..];
                    let start = body
                        .iter()
                        .take(5)
                        .position(|v| *v < 128)
                        .ok_or("Malformed string length")?
                        + 1;
                    let message = str::from_utf8(&body[start..])?;
                    let mut encoded = Vec::new();
                    bin_tools::write_string(&mut encoded, message)?;
                    if body != encoded {
                        return Err("Invalid error frame".into());
                    }
                    return Err(failure(message));
                }
                let body = bytes
                    .strip_prefix(self.header(1)?.as_slice())
                    .ok_or("Unexpected reply")?;
                let (length, payload) = body.split_first_chunk().ok_or("Missing length")?;
                if i32::from_le_bytes(*length) != i32::try_from(payload.len())? {
                    return Err("Invalid length".into());
                }
                Ok(payload.to_vec())
            }
            _ => Err("Unexpected frame".into()),
        }
    }

    async fn send(self, endpoint: Arc<Endpoint>) -> Result<Vec<u8>, TransportError> {
        match endpoint.as_ref() {
            Endpoint::Http(origin, client) => {
                let path = format!("{origin}/api/{}/{}", self.service, self.method);
                let media = if self.json {
                    "application/json"
                } else {
                    "application/octet-stream"
                };
                let response = client
                    .post(path)
                    .header("Content-Type", media)
                    .body(self.data)
                    .send()
                    .await?;
                if !response.status().is_success() {
                    return Err(failure(&response.text().await?));
                }
                Ok(response.bytes().await?.to_vec())
            }
            Endpoint::Socket(socket) => {
                let mut socket = socket.lock().await;
                socket.send(self.frame()?).await?;
                self.decode(socket.next().await.ok_or("WebSocket closed")??)
            }
        }
    }
}

#[test]
fn binary_response_frames() -> Result<(), TransportError> {
    let request = Request::new("service", "method", b"", false);
    let decode = |bytes: Vec<u8>| request.decode(Message::Binary(bytes.into()));
    let mut response = request.header(1)?;
    bin_tools::write_bytes(&mut response, b"ok")?;
    assert_eq!(decode(response)?, b"ok");
    let mut error = vec![2];
    error.extend(request.id.to_bytes_le());
    bin_tools::write_string(
        &mut error,
        r#"{"code":"conflict","message":"Refused","fix":"Refresh"}"#,
    )?;
    assert!(decode(error.clone()).unwrap_err().is::<Refusal>());
    error.push(0);
    assert_eq!(
        decode(error.clone()).unwrap_err().to_string(),
        "Invalid error frame"
    );
    error.truncate(17);
    assert_eq!(
        decode(error).unwrap_err().to_string(),
        "Malformed string length"
    );
    assert_eq!(
        decode(request.header(3)?).unwrap_err().to_string(),
        "Unexpected reply"
    );
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [origin, protocol, format, project, task] = args.as_slice() else {
        return Err("Expected ORIGIN http|ws json|ueba PROJECT TASK".into());
    };
    let endpoint = Arc::new(match protocol.as_str() {
        "http" => Endpoint::Http(
            origin.clone(),
            reqwest::Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
        ),
        "ws" => Endpoint::Socket(Box::new(Mutex::new(
            timeout(
                WAIT,
                connect_async(origin.replace("http:", "ws:") + "/api/ws"),
            )
            .await??
            .0,
        ))),
        _ => return Err("Expected http or ws".into()),
    });
    let client = TaskServiceClient::new(
        |service, method, bytes| {
            let send = Request::new(service, method, bytes, false).send(endpoint.clone());
            Box::pin(async move { timeout(WAIT, send).await? })
        },
        |service, method, text| {
            let send = Request::new(service, method, text.as_bytes(), true).send(endpoint.clone());
            Box::pin(async move { Ok(String::from_utf8(timeout(WAIT, send).await??)?) })
        },
        BaboonCodecContext::Compact,
    );
    let json = match format.as_str() {
        "json" => true,
        "ueba" => false,
        _ => return Err("Expected json or ueba".into()),
    };
    let read = async || {
        let request = taskshow::input::In {
            project: project.clone(),
            task: task.clone(),
        };
        if json {
            client.task_show_json(request).await
        } else {
            client.task_show(request).await
        }
    };
    let initial = read().await?.task;
    let edit = async |title: String| -> Result<taskupdate::out::Out, Box<dyn Error>> {
        let request = taskupdate::input::In::from_json_value(json!({
            "project":project,"task":task,"title":title,"requestKey":Uuid::new_v4().to_string(),
            "ifRevision":initial.revision,"author":{"kind":"agent","agent":"rust","session":"example"}
        }))?;
        if json {
            client.task_update_json(request).await
        } else {
            client.task_update(request).await
        }
    };
    let title = format!("{} edited", initial.title);
    let updated = edit(title.clone()).await?.task;
    assert!(updated.revision > initial.revision);
    assert_eq!(updated.title, title);
    let refusal = edit("Stale edit".into())
        .await
        .expect_err("stale revision")
        .downcast::<Refusal>()?;
    assert_eq!(refusal.0.code, "conflict");
    let detail = refusal.0.detail.ok_or("Missing conflict detail")?;
    assert_eq!(detail.current_revision, Some(updated.revision));
    assert_eq!(detail.changed_fields.unwrap(), ["title"]);
    let current = read().await?.task;
    assert_eq!(current.revision, updated.revision);
    assert_eq!(current.title, title);
    Ok(())
}
