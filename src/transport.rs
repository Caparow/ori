use axum::{
    Extension,
    body::Bytes,
    extract::{
        Path, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{
        HeaderMap, StatusCode,
        header::{CONTENT_TYPE, ORIGIN},
    },
    response::{IntoResponse, Response},
};
use std::{collections::HashSet, time::Duration};
use tokio::{sync::watch, task::JoinSet, time::timeout};

mod frame;
mod parameters;
mod peer;
pub(crate) use peer::Transport;
#[cfg(test)]
mod tests;

const MAX_FRAME_BYTES: usize = 2 * 1024 * 1024;
const MAX_NAME_BYTES: usize = 255;
const MAX_PENDING: usize = 16;
const REPLY_TIMEOUT: Duration = Duration::from_secs(30);
const SEND_TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) enum Payload<'a> {
    Json(&'a [u8]),
    Ueba(&'a [u8]),
}

pub(crate) trait Invoke: Clone + Send + Sync + 'static {
    /// The adapters belong to this connection only and can be passed to a generated client.
    fn connected(&self, _ueba: Transport<[u8], Vec<u8>>, _json: Transport<str, String>) {}
    fn invoke(
        &self,
        service: &str,
        method: &str,
        payload: Payload<'_>,
    ) -> impl Future<Output = Result<Vec<u8>, Failure>> + Send;
}

#[derive(Debug)]
pub(crate) struct Failure {
    status: StatusCode,
    message: String,
    content_type: &'static str,
}

impl Failure {
    pub(crate) fn json(status: StatusCode, message: String) -> Self {
        Self {
            status,
            message,
            content_type: "application/json",
        }
    }

    pub(crate) fn protocol(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
            content_type: "text/plain; charset=utf-8",
        }
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (
            self.status,
            [(CONTENT_TYPE, self.content_type)],
            self.message,
        )
            .into_response()
    }
}

fn valid_name(name: &str) -> bool {
    (1..=MAX_NAME_BYTES).contains(&name.len())
}

fn media_type(headers: &HeaderMap) -> Result<mime::Mime, Failure> {
    let malformed = || Failure::protocol(StatusCode::BAD_REQUEST, "Malformed Content-Type");
    let mut values = headers.get_all(CONTENT_TYPE).iter();
    let Some(value) = values.next() else {
        if headers.contains_key(ORIGIN) || headers.contains_key("sec-fetch-mode") {
            return Err(Failure::protocol(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Missing Content-Type",
            ));
        }
        return Ok(mime::APPLICATION_JSON);
    };
    if values.next().is_some() {
        return Err(malformed());
    }
    let value = value.to_str().map_err(|_| malformed())?;
    let (base, parameters) = value.split_once(';').unwrap_or((value, ""));
    parameters::validate(parameters).ok_or_else(malformed)?;
    match base.trim().to_ascii_lowercase().as_str() {
        "application/json" => Ok(mime::APPLICATION_JSON),
        "application/octet-stream" => Ok(mime::APPLICATION_OCTET_STREAM),
        _ => Err(Failure::protocol(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Unsupported Content-Type",
        )),
    }
}

pub(crate) async fn http<S: Invoke>(
    Extension(service): Extension<S>,
    Path((name, method)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, Failure> {
    if !valid_name(&name) || !valid_name(&method) {
        return Err(Failure::protocol(
            StatusCode::BAD_REQUEST,
            "Invalid service or method name",
        ));
    }
    let media = media_type(&headers)?;
    let payload = if media == mime::APPLICATION_JSON {
        Payload::Json(&body)
    } else {
        Payload::Ueba(&body)
    };
    let result = service.invoke(&name, &method, payload).await?;
    Ok(([(CONTENT_TYPE, media.essence_str())], result).into_response())
}

pub(crate) async fn websocket<S: Invoke>(
    Extension(service): Extension<S>,
    Extension(stop): Extension<watch::Receiver<bool>>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade
        .max_message_size(MAX_FRAME_BYTES)
        .max_frame_size(MAX_FRAME_BYTES)
        .on_upgrade(move |socket| serve(socket, service, stop))
}

async fn sent(socket: &mut WebSocket, message: Message) -> bool {
    matches!(
        timeout(SEND_TIMEOUT, socket.send(message)).await,
        Ok(Ok(()))
    )
}

async fn serve<S: Invoke>(mut socket: WebSocket, service: S, mut stop: watch::Receiver<bool>) {
    let calls = peer::PendingCalls::default();
    let mut outgoing = calls.connected(&service, REPLY_TIMEOUT);
    let mut jobs = JoinSet::new();
    let mut pending = HashSet::new();
    loop {
        tokio::select! {
            biased;
            _ = async { let _ = stop.wait_for(|v| *v).await; } => break,
            Some(done) = jobs.join_next(), if !jobs.is_empty() => {
                let (id, response) = done.expect("RPC handler panicked");
                assert!(pending.remove(&id));
                if !sent(&mut socket, response).await { break; }
            }
            Some((id,message))=outgoing.recv() => {
                if calls.contains(id) && !sent(&mut socket, message).await { break; }
            }
            message = socket.recv() => {
                let request = match message {
                    Some(Ok(Message::Text(text))) => frame::Frame::json(&text),
                    Some(Ok(Message::Binary(bytes))) => frame::Frame::binary(bytes),
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
                    _ => break,
                };
                let request=match request {
                    Some(frame::Frame::Request(request))=>request,
                    Some(reply) if !outgoing.is_closed()=>{calls.settle(reply);continue;}
                    _=>break,
                };
                if !pending.insert(request.id) {break;}
                if pending.len()>MAX_PENDING {
                    pending.remove(&request.id);
                    let response=request.respond(Err(Failure::protocol(StatusCode::TOO_MANY_REQUESTS,"Peer request limit exceeded")));
                    if !sent(&mut socket, response).await { break; }
                    continue;
                }
                let service = service.clone();
                jobs.spawn(async move {
                    let result = service.invoke(&request.service, &request.method, request.payload()).await;
                    (request.id, request.respond(result))
                });
            }
        }
    }
    // A disconnected peer can no longer receive replies. Finish admitted mutations before
    // releasing the shutdown receiver, including when hyper already returned after upgrade.
    outgoing.close();
    calls.disconnect();
    drop(socket);
    while let Some(done) = jobs.join_next().await {
        done.expect("RPC handler panicked");
    }
}
