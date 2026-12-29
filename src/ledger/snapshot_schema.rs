use crate::vocabulary::Author;
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, NaiveDate, SecondsFormat};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Header {
    pub version: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "record", rename_all = "snake_case", deny_unknown_fields)]
pub(in crate::ledger) enum Record {
    Entry(Box<Entry>),
    Artifact(Artifact),
    Log {
        owner: String,
        text: String,
        author: Author,
        #[serde(skip_serializing_if = "Option::is_none")]
        recorded_at: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        artifact: Option<String>,
    },
    Note {
        owner: String,
        text: String,
        author: Author,
        recorded_at: String,
    },
    Flow {
        owner: String,
        state: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        checkpoint: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        next: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        wait: Option<Wait>,
        #[serde(skip_serializing_if = "Option::is_none")]
        outcome: Option<String>,
    },
    Budget {
        owner: String,
        initial: i64,
        used: i64,
        #[serde(skip_serializing_if = "Option::is_none")]
        cap: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        deadline: Option<String>,
    },
    Pass {
        owner: String,
        round: i64,
        key: String,
        assignment: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        outcome: Option<String>,
    },
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Entry {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    pub author: Author,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<Decision>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finding: Option<Finding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<Vec<Transition>>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Artifact {
    pub author: Author,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Transition {
    pub status: String,
    pub recorded_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub author: Author,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Decision {
    pub options: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Answer {
    pub value: Choice,
    pub author: Author,
    pub recorded_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub(in crate::ledger) enum Choice {
    Text(String),
    Index(usize),
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Wait {
    pub reason: String,
    pub key: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Finding {
    pub kind: String,
    pub status: Option<String>,
    pub blocking: Option<bool>,
    pub severity: Option<String>,
    pub evidence: Option<String>,
    pub affected: Option<String>,
    pub artifact: Option<String>,
}

pub(in crate::ledger) fn instant(raw: &str) -> Result<String> {
    if let Some((_, digits)) = raw.split_once('.') {
        ensure!(
            digits.bytes().take_while(u8::is_ascii_digit).count() <= 9,
            "timestamp exceeds nanosecond precision"
        );
    }
    let at = DateTime::parse_from_rfc3339(raw)
        .context("expected RFC3339 timestamp")?
        .to_utc();
    let normalized = at.to_rfc3339_opts(SecondsFormat::Nanos, true);
    ensure!(normalized.len() == 30, "timestamp out of range");
    Ok(normalized)
}

pub(in crate::ledger) fn log_date(raw: Option<&str>) -> Result<(Option<String>, Option<String>)> {
    match raw {
        None => Ok((None, None)),
        Some(day) if day.len() == 10 => {
            let date = NaiveDate::parse_from_str(day, "%Y-%m-%d").context("invalid log date")?;
            ensure!(date.to_string() == day, "expected YYYY-MM-DD");
            Ok((Some(day.into()), None))
        }
        Some(time) => Ok((None, Some(instant(time)?))),
    }
}
