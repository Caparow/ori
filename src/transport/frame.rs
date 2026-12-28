use axum::{
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};
pub(super) const MAX_FRAME_BYTES: usize = 2 * 1024 * 1024;
const MAX_NAME_BYTES: usize = 255;
pub(crate) enum Payload<'a> {
    Json(&'a [u8]),
    Ueba(&'a [u8]),
}

#[derive(Debug)]
pub(crate) struct Failure {
    pub(super) status: StatusCode,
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

pub(super) fn valid_name(name: &str) -> bool {
    (1..=MAX_NAME_BYTES).contains(&name.len())
}

use axum::{body::Bytes, extract::ws::Message};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const REQUEST: u8 = 0;
const RESPONSE: u8 = 1;
const ERROR: u8 = 2;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Text {
    kind: u8,
    message_id: String,
    service_name: String,
    method_name: String,
    payload: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorFrame {
    kind: u8,
    message_id: String,
    message: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Envelope {
    Call(Text),
    Error(ErrorFrame),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Encoding {
    Json,
    Ueba,
}

pub(super) enum Body {
    Json(String),
    Ueba(Bytes),
}

impl Body {
    pub fn encoding(&self) -> Encoding {
        match self {
            Self::Json(_) => Encoding::Json,
            Self::Ueba(_) => Encoding::Ueba,
        }
    }
}

pub(super) struct Call {
    pub id: Uuid,
    pub service: String,
    pub method: String,
    pub body: Body,
}

pub(super) enum Frame {
    Request(Call),
    Response(Call),
    Error {
        id: Uuid,
        encoding: Encoding,
        message: String,
    },
}

fn uuid(text: &str) -> Option<Uuid> {
    let id = Uuid::parse_str(text).ok()?;
    id.to_string().eq_ignore_ascii_case(text).then_some(id)
}

impl Frame {
    fn call(kind: u8, call: Call) -> Option<Self> {
        if !valid_name(&call.service) || !valid_name(&call.method) {
            return None;
        }
        match kind {
            REQUEST => Some(Self::Request(call)),
            RESPONSE => Some(Self::Response(call)),
            _ => None,
        }
    }

    pub fn json(text: &str) -> Option<Self> {
        match serde_json::from_str(text).ok()? {
            Envelope::Call(frame) => Self::call(
                frame.kind,
                Call {
                    id: uuid(&frame.message_id)?,
                    service: frame.service_name,
                    method: frame.method_name,
                    body: Body::Json(frame.payload),
                },
            ),
            Envelope::Error(frame) if frame.kind == ERROR => Some(Self::Error {
                id: uuid(&frame.message_id)?,
                encoding: Encoding::Json,
                message: frame.message,
            }),
            Envelope::Error(_) => None,
        }
    }

    pub fn binary(data: Bytes) -> Option<Self> {
        let (&kind, input) = data.split_first()?;
        let (id, mut input) = input.split_first_chunk()?;
        let id = Uuid::from_bytes_le(*id);
        if kind == ERROR {
            let message = string(&mut input, MAX_FRAME_BYTES)?;
            return input.is_empty().then_some(Self::Error {
                id,
                encoding: Encoding::Ueba,
                message,
            });
        }
        let service = string(&mut input, MAX_NAME_BYTES)?;
        let method = string(&mut input, MAX_NAME_BYTES)?;
        let (size, input) = input.split_first_chunk()?;
        if usize::try_from(i32::from_le_bytes(*size)).ok()? != input.len() {
            return None;
        }
        Self::call(
            kind,
            Call {
                id,
                service,
                method,
                body: Body::Ueba(data.slice(data.len() - input.len()..)),
            },
        )
    }
}

impl Call {
    pub fn payload(&self) -> Payload<'_> {
        match &self.body {
            Body::Json(text) => Payload::Json(text.as_bytes()),
            Body::Ueba(bytes) => Payload::Ueba(bytes),
        }
    }

    pub fn request(self) -> Message {
        self.encode(REQUEST)
    }

    pub fn respond(mut self, result: Result<Vec<u8>, Failure>) -> Message {
        match result {
            Ok(bytes) => {
                self.body = match self.body {
                    Body::Json(_) => {
                        Body::Json(String::from_utf8(bytes).expect("JSON response must be UTF-8"))
                    }
                    Body::Ueba(_) => Body::Ueba(bytes.into()),
                };
                self.encode(RESPONSE)
            }
            Err(error) => match self.body {
                Body::Json(_) => Message::Text(
                    serde_json::to_string(&ErrorFrame {
                        kind: ERROR,
                        message_id: self.id.to_string(),
                        message: error.message,
                    })
                    .expect("serializable JSON error")
                    .into(),
                ),
                Body::Ueba(_) => {
                    let mut bytes = vec![ERROR];
                    bytes.extend(self.id.to_bytes_le());
                    write_string(&mut bytes, &error.message);
                    Message::Binary(bytes.into())
                }
            },
        }
    }

    fn encode(self, kind: u8) -> Message {
        match self.body {
            Body::Json(payload) => Message::Text(
                serde_json::to_string(&Text {
                    kind,
                    message_id: self.id.to_string(),
                    service_name: self.service,
                    method_name: self.method,
                    payload,
                })
                .expect("serializable JSON frame")
                .into(),
            ),
            Body::Ueba(data) => {
                let mut bytes = vec![kind];
                bytes.extend(self.id.to_bytes_le());
                write_string(&mut bytes, &self.service);
                write_string(&mut bytes, &self.method);
                bytes.extend(
                    i32::try_from(data.len())
                        .expect("UEBA length")
                        .to_le_bytes(),
                );
                bytes.extend(data);
                Message::Binary(bytes.into())
            }
        }
    }
}

fn string(input: &mut &[u8], limit: usize) -> Option<String> {
    let mut length = 0usize;
    for shift in (0..usize::BITS).step_by(7) {
        let byte = *input.split_off_first()?;
        if limit >> shift == 0 {
            return None;
        }
        length |= usize::from(byte & 0x7f) << shift;
        if length > limit {
            return None;
        }
        if byte & 0x80 == 0 {
            if shift != 0 && byte == 0 {
                return None;
            }
            return Some(
                std::str::from_utf8(input.split_off(..length)?)
                    .ok()?
                    .to_owned(),
            );
        }
    }
    None
}

fn write_string(bytes: &mut Vec<u8>, value: &str) {
    let mut n = value.len();
    while n >= 128 {
        bytes.push(n as u8 | 0x80);
        n >>= 7;
    }
    bytes.push(n as u8);
    bytes.extend_from_slice(value.as_bytes());
}
