use super::frame::{Body, Call, Encoding, Failure, Frame, MAX_FRAME_BYTES, Payload, valid_name};
pub(super) const MAX_PENDING: usize = 16;
pub(super) const REPLY_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) trait Invoke: Clone + Send + Sync + 'static {
    const REVERSE_CALLS: bool = false;

    /// The adapters belong to this connection only and can be passed to a generated client.
    fn connected(&self, _ueba: Transport<[u8], Vec<u8>>, _json: Transport<str, String>) {}
    fn invoke(
        &self,
        service: &str,
        method: &str,
        payload: Payload<'_>,
    ) -> impl Future<Output = Result<Vec<u8>, Failure>> + Send;
}

use axum::{body::Bytes, extract::ws::Message};
use std::{
    collections::HashMap,
    pin::Pin,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    sync::{mpsc, oneshot},
    time::{Instant, timeout_at},
};
use uuid::Uuid;

type Error = Box<dyn std::error::Error + Send + Sync>;
type Reply<T> = Pin<Box<dyn Future<Output = Result<T, Error>> + Send>>;
pub(crate) type Transport<I, O> = Box<dyn Fn(&str, &str, &I) -> Reply<O> + Send + Sync>;

struct Pending {
    expires: Instant,
    service: String,
    method: String,
    encoding: Encoding,
    reply: oneshot::Sender<Result<Body, String>>,
}

#[derive(Clone, Default)]
pub(super) struct PendingCalls(Arc<Mutex<HashMap<Uuid, Pending>>>);

type Outgoing = mpsc::Receiver<(Uuid, Message)>;

pub(super) fn connect<S: Invoke>(service: &S) -> Option<(PendingCalls, Outgoing)> {
    S::REVERSE_CALLS.then(|| {
        let calls = PendingCalls::default();
        let outgoing = calls.connected(service, REPLY_TIMEOUT);
        (calls, outgoing)
    })
}

// Dropping the generated client's future also cancels correlation and frees capacity.
struct Registration {
    id: Uuid,
    calls: PendingCalls,
}

impl Drop for Registration {
    fn drop(&mut self) {
        self.calls.0.lock().unwrap().remove(&self.id);
    }
}

impl PendingCalls {
    pub fn connected(&self, service: &impl Invoke, deadline: Duration) -> Outgoing {
        let (outgoing, rx) = mpsc::channel(MAX_PENDING);
        let binary = Peer {
            calls: self.clone(),
            outgoing,
            deadline,
        };
        let text = binary.clone();
        service.connected(
            Box::new(move |service, method, data| {
                let response =
                    binary.call(service, method, Body::Ueba(Bytes::copy_from_slice(data)));
                Box::pin(async move {
                    let Body::Ueba(bytes) = response.await? else {
                        unreachable!("matched binary reply")
                    };
                    Ok(bytes.to_vec())
                })
            }),
            Box::new(move |service, method, data| {
                let response = text.call(service, method, Body::Json(data.to_owned()));
                Box::pin(async move {
                    let Body::Json(text) = response.await? else {
                        unreachable!("matched JSON reply")
                    };
                    Ok(text)
                })
            }),
        );
        rx
    }

    pub fn contains(&self, id: Uuid) -> bool {
        self.0
            .lock()
            .unwrap()
            .get(&id)
            .is_some_and(|p| Instant::now() < p.expires)
    }

    pub fn settle(&self, frame: Frame) {
        let mut calls = self.0.lock().unwrap();
        let (id, result) = match frame {
            Frame::Response(call) => {
                if !calls.get(&call.id).is_some_and(|p| {
                    p.service == call.service
                        && p.method == call.method
                        && p.encoding == call.body.encoding()
                }) {
                    return;
                }
                (call.id, Ok(call.body))
            }
            Frame::Error {
                id,
                encoding,
                message,
            } => {
                if !calls.get(&id).is_some_and(|p| p.encoding == encoding) {
                    return;
                }
                (id, Err(message))
            }
            Frame::Request(_) => unreachable!("inbound request"),
        };
        if Instant::now() >= calls[&id].expires {
            return;
        }
        let caller = calls.remove(&id).unwrap().reply;
        drop(calls);
        let _ = caller.send(result);
    }

    pub fn disconnect(&self) {
        self.0.lock().unwrap().clear();
    }
}

#[derive(Clone)]
struct Peer {
    calls: PendingCalls,
    outgoing: mpsc::Sender<(Uuid, Message)>,
    deadline: Duration,
}

impl Peer {
    fn call(&self, service: &str, method: &str, body: Body) -> Reply<Body> {
        let peer = self.clone();
        let service = service.to_owned();
        let method = method.to_owned();
        Box::pin(async move {
            if !valid_name(&service) || !valid_name(&method) {
                return Err("Invalid RPC name".into());
            }
            let id = Uuid::new_v4();
            let (reply, rx) = oneshot::channel();
            let expires = Instant::now() + peer.deadline;
            let pending = Pending {
                expires,
                service: service.clone(),
                method: method.clone(),
                encoding: body.encoding(),
                reply,
            };
            let message = Call {
                id,
                service,
                method,
                body,
            }
            .request();
            let length = match &message {
                Message::Text(s) => s.len(),
                Message::Binary(data) => data.len(),
                _ => unreachable!("request message"),
            };
            if length > MAX_FRAME_BYTES {
                return Err("RPC frame too large".into());
            }
            {
                let mut calls = peer.calls.0.lock().unwrap();
                if calls.len() >= MAX_PENDING {
                    return Err("Peer request limit exceeded".into());
                }
                assert!(calls.insert(id, pending).is_none());
            }
            let _registration = Registration {
                id,
                calls: peer.calls,
            };
            peer.outgoing
                .try_send((id, message))
                .map_err(|_| "Cannot queue peer request")?;
            let result = timeout_at(expires, rx)
                .await
                .map_err(|_| "Peer request timed out")?
                .map_err(|_| "Peer disconnected")?;
            result.map_err(Error::from)
        })
    }
}
