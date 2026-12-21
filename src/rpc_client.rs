use anyhow::{Context, Result};
use ori_api::ori::api::Failure;
use reqwest::StatusCode;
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
            origin: format!("http://127.0.0.1:{port}"),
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
                let response = request.send().await.map_err(|error| -> TransportError {
                    if error.is_connect() {
                        Unreachable.into()
                    } else {
                        "Ori could not complete the request. Retry the operation.".into()
                    }
                })?;
                let status = response.status();
                let text = response.text().await?;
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
