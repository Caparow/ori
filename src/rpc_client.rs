use crate::error::{ErrorCode, OriError};
use anyhow::{Context, Result};
use ori_api::ori::api::Failure;
use reqwest::StatusCode;
use serde_json::json;
use std::{future::Future, pin::Pin, time::Duration};

pub(crate) type TransportError = Box<dyn std::error::Error + Send + Sync>;
type Reply<T> = Pin<Box<dyn Future<Output = Result<T, TransportError>> + Send>>;

#[derive(Debug)]
pub(crate) struct Unreachable;

impl std::fmt::Display for Unreachable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Ori daemon is not reachable. Start it with ori serve.")
    }
}
impl std::error::Error for Unreachable {}

#[derive(Debug)]
pub(crate) struct ReplyInterrupted(pub(crate) String);

impl std::fmt::Display for ReplyInterrupted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ReplyInterrupted {}

pub(crate) fn disconnected(error: &(dyn std::error::Error + 'static)) -> bool {
    error.is::<Unreachable>() || error.is::<ReplyInterrupted>()
}

pub(crate) fn connection_failure(error: &reqwest::Error) -> Option<Unreachable> {
    error.is_connect().then_some(Unreachable)
}

fn transport_error(error: reqwest::Error) -> TransportError {
    if let Some(unreachable) = connection_failure(&error) {
        return unreachable.into();
    }
    let message = if error.is_request() {
        "Ori could not complete the request. Retry the operation.".to_owned()
    } else {
        error.to_string()
    };
    if error.is_timeout() {
        message.into()
    } else {
        ReplyInterrupted(message).into()
    }
}

pub(crate) fn json_only(_: &str, _: &str, _: &[u8]) -> Reply<Vec<u8>> {
    Box::pin(async { Err("This client requests JSON".into()) })
}

#[derive(Clone)]
pub(crate) struct Http {
    pub origin: String,
    client: reqwest::Client,
}

impl Http {
    pub(crate) fn new(port: u16) -> Self {
        Self {
            origin: crate::daemon::origin(port),
            client: reqwest::Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(30))
                .build()
                .expect("local HTTP client"),
        }
    }

    pub(crate) fn json(
        &self,
        reject: impl Fn(StatusCode, Result<Failure>) -> TransportError + Clone + Send + Sync + 'static,
    ) -> impl Fn(&str, &str, &str) -> Reply<String> {
        move |service, method, body| {
            let request = self
                .client
                .post(format!("{}/api/{service}/{method}", self.origin))
                .header("Content-Type", "application/json")
                .body(body.to_owned());
            let reject = reject.clone();
            Box::pin(async move {
                let response = request.send().await.map_err(transport_error)?;
                let status = response.status();
                let text = response.text().await.map_err(transport_error)?;
                if status.is_success() {
                    return Ok(text);
                }
                Err(reject(
                    status,
                    Failure::from_json(&text).context("Invalid daemon error envelope"),
                ))
            })
        }
    }
}

impl OriError {
    pub(crate) fn unreachable(port: u16) -> Self {
        Self::new(
            ErrorCode::DaemonUnreachable,
            format!("Cannot connect to Ori at {}.", crate::daemon::address(port)),
        )
    }
}

pub(crate) fn decode_failure<T: serde::de::DeserializeOwned>(
    failure: &Failure,
) -> serde_json::Result<T> {
    let detail = failure.detail.as_ref().map(|detail| {
        let header = |db:&ori_api::ori::api::DatabaseHeader| json!({"application_id":db.application_id,"version":db.version});
        let passes = detail.passes.as_ref().map(|passes| passes.iter().map(|pass|json!({"key":pass.key,"task_id":pass.task_id})).collect::<Vec<_>>());
        let mut value = json!({
            "path":detail.path,"role":detail.role,
            "found":detail.found.as_ref().map(header),"expected":detail.expected.as_ref().map(header),
            "current_revision":detail.current_revision,"changed_fields":detail.changed_fields,
            "passes":passes,"total":detail.total,
        });
        value.as_object_mut().unwrap().retain(|_,v|!v.is_null());
        value
    });
    serde_json::from_value(
        json!({"code":failure.code,"message":failure.message,"fix":failure.fix,"cause":failure.cause,"detail":detail}),
    )
}

pub(crate) fn refusal(status: reqwest::StatusCode, envelope: Result<Failure>) -> TransportError {
    match envelope {
        Ok(failure) => match decode_failure::<OriError>(&failure) {
            Ok(error) => error.into(),
            Err(_) => format!("{}: {}\n{}", failure.code, failure.message, failure.fix).into(),
        },
        Err(_) if status == reqwest::StatusCode::SERVICE_UNAVAILABLE => Unreachable.into(),
        Err(error) => error.context(format!("Ori returned HTTP {status}")).into(),
    }
}

#[cfg(test)]
mod failure_tests {
    use super::*;
    use reqwest::StatusCode;
    use serde_json::json;

    async fn failed_request(reply: Option<&[u8]>) -> TransportError {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut http = Http::new(listener.local_addr().unwrap().port());
        if reply.is_none() {
            http.client = reqwest::Client::builder()
                .no_proxy()
                .timeout(Duration::from_millis(200))
                .build()
                .unwrap();
        }
        let server = async {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n{}") {
                request.push(stream.read_u8().await.unwrap());
            }
            if let Some(bytes) = reply {
                stream.write_all(bytes).await.unwrap();
                return None;
            }
            Some(stream)
        };
        let (_, result) = tokio::join!(
            server,
            http.json(refusal)("TaskService", "taskUpdate", "{}")
        );
        result.unwrap_err()
    }

    #[tokio::test]
    async fn socket_closed_before_headers() {
        let error = failed_request(Some(b"")).await;
        assert!(error.is::<ReplyInterrupted>(), "{error:?}");
        assert_eq!(
            error.to_string(),
            "Ori could not complete the request. Retry the operation."
        );
    }

    #[tokio::test]
    async fn socket_closed_during_body() {
        let error = failed_request(Some(b"HTTP/1.1 200 OK\r\nContent-Length: 20\r\n\r\n{")).await;
        assert!(error.is::<ReplyInterrupted>(), "{error:?}");
        assert!(
            error
                .to_string()
                .starts_with("error decoding response body")
        );
    }

    #[tokio::test]
    async fn slow_reply_is_not_a_disconnect() {
        let error = failed_request(None).await;
        assert!(!disconnected(error.as_ref()));
    }

    #[test]
    fn unknown_code_and_malformed_envelopes() {
        let failure =
            Failure::from_json_value(json!({"code":"unknown","message":"future","fix":"upgrade"}))
                .unwrap();
        assert_eq!(
            refusal(StatusCode::CONFLICT, Ok(failure)).to_string(),
            "unknown: future\nupgrade"
        );
        let malformed = || Err(anyhow::anyhow!("malformed"));
        assert!(refusal(StatusCode::SERVICE_UNAVAILABLE, malformed()).is::<Unreachable>());
        assert_eq!(
            refusal(StatusCode::CONFLICT, malformed()).to_string(),
            "Ori returned HTTP 409 Conflict"
        );
    }

    #[test]
    fn generated_failure_preserves_detail_and_cause() {
        let failure=Failure::from_json_value(json!({"code":"conflict","message":"stale","fix":"refresh","cause":"changed","detail":{
            "currentRevision":"9007199254740993","changedFields":["title"],"found":{"applicationId":"123","version":"2"},"passes":[{"key":"review","taskId":"P-T-1"}],"total":"1"
        }})).unwrap();
        let error = refusal(StatusCode::CONFLICT, Ok(failure))
            .downcast::<OriError>()
            .unwrap();
        assert_eq!(
            json!(error),
            json!({"code":"conflict","message":"stale","fix":"refresh","cause":"changed","detail":{
                "current_revision":9007199254740993i64,"changed_fields":["title"],"found":{"application_id":123,"version":2},"passes":[{"key":"review","task_id":"P-T-1"}],"total":1
            }})
        );
    }
}
