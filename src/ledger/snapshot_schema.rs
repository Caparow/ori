use crate::vocabulary::Author;
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, NaiveDate, SecondsFormat};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Header {
    pub version: u32,
}

#[derive(Deserialize)]
#[serde(tag = "record", rename_all = "snake_case", deny_unknown_fields)]
pub(in crate::ledger) enum Record {
    Entry(Box<Entry>),
    Artifact(Artifact),
    Log {
        owner: String,
        text: String,
        author: Author,
        recorded_at: Option<String>,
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
        checkpoint: Option<String>,
        next: Option<String>,
        wait: Option<Wait>,
        outcome: Option<String>,
    },
    Budget {
        owner: String,
        initial: i64,
        used: i64,
        cap: Option<i64>,
        deadline: Option<String>,
    },
    Pass {
        owner: String,
        round: i64,
        key: String,
        assignment: String,
        outcome: Option<String>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Entry {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub status: String,
    pub parent: Option<String>,
    pub desc: Option<String>,
    pub author: Author,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    pub requirements: Option<Vec<String>>,
    pub archived: Option<bool>,
    pub disposition: Option<String>,
    pub decision: Option<Decision>,
    pub finding: Option<Finding>,
    pub history: Option<Vec<Transition>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Artifact {
    pub author: Author,
    pub id: String,
    pub owner: Option<String>,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Transition {
    pub status: String,
    pub recorded_at: String,
    pub reason: Option<String>,
    pub author: Author,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Decision {
    pub options: Vec<String>,
    pub answer: Option<Answer>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ledger) struct Answer {
    pub value: Choice,
    pub author: Author,
    pub recorded_at: String,
    pub reason: Option<String>,
}

#[derive(Deserialize)]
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
