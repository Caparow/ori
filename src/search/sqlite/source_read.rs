use super::reader::{Indexed, Reader};
use crate::limits::READ_LIMIT_MAX;
use crate::search::{SourcePage, SourceRequest};
use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rusqlite::params;

use sha2::{Digest, Sha256};
use std::ops::Range;

const DEFAULT_BYTES: usize = 8192;

#[cfg(test)]
mod hit_tests;

const PIN_VERSION: u8 = 1;
const TAG_BYTES: usize = 16;
pub(super) struct Pin {
    pub source: i64,
    pub span: Range<usize>,
}

pub(super) struct PinSource<'a> {
    pub project: &'a str,
    pub task: Option<&'a str>,
    pub epoch: &'a str,
    pub part: &'a str,
    pub revision: &'a str,
    pub digest: &'a str,
    pub fingerprint: &'a str,
}

impl Pin {
    pub(super) fn encode(&self, source: &PinSource<'_>) -> String {
        let mut bytes = vec![PIN_VERSION];
        bytes.extend(self.source.to_le_bytes());
        bytes.extend((self.span.start as u64).to_le_bytes());
        bytes.extend((self.span.end as u64).to_le_bytes());
        let fields = [
            source.project,
            source.epoch,
            source.part,
            source.revision,
            source.digest,
            source.fingerprint,
        ];
        let mut hash = Sha256::new()
            .chain_update(&bytes)
            .chain_update(serde_json::to_vec(&fields).unwrap());
        // Private row IDs can be reused. Keep project-only pins byte-compatible.
        if let Some(task) = source.task {
            hash.update(task.as_bytes());
        }
        let hash = hash.finalize();
        bytes.extend(&hash[..TAG_BYTES]);
        URL_SAFE_NO_PAD.encode(bytes)
    }

    fn decode(hit: &str) -> Result<Self> {
        const INVALID: &str = "cursor_invalid: invalid search hit";
        let bytes = URL_SAFE_NO_PAD.decode(hit).context(INVALID)?;
        ensure!(
            bytes.len() == 25 + TAG_BYTES && bytes[0] == PIN_VERSION,
            INVALID
        );
        let source = i64::from_le_bytes(bytes[1..9].try_into()?);
        let start = u64::from_le_bytes(bytes[9..17].try_into()?) as usize;
        let end = u64::from_le_bytes(bytes[17..25].try_into()?) as usize;
        ensure!(source > 0 && start <= end, INVALID);
        Ok(Self {
            source,
            span: start..end,
        })
    }

    fn window(
        &self,
        size: usize,
        offset: Option<u64>,
        limit: usize,
        read: impl FnOnce(usize, usize) -> Result<Vec<u8>>,
    ) -> Result<(usize, String)> {
        ensure!(self.span.end <= size, "conflict: search hit outside source");
        let base = offset.map(|n| n as usize).unwrap_or_else(|| {
            self.span
                .start
                .saturating_sub(limit.saturating_sub(self.span.len()) / 2)
                .min(size.saturating_sub(limit))
        });
        ensure!(base <= size, "invalid_argument: offset exceeds source size");
        let mut bytes = read(base, limit + if offset.is_none() { 4 } else { 1 })?;
        let boundary = |i: usize| i == bytes.len() || bytes[i] & 0xc0 != 0x80;
        let mut start = 0;
        if offset.is_none() {
            while !boundary(start) {
                start += 1;
            }
        }
        let mut end = (start + limit).min(bytes.len());
        while end > start && !boundary(end) {
            end -= 1;
        }
        ensure!(
            boundary(start) && (end > start || base + start == size),
            "invalid_argument: offset must start on a UTF-8 boundary and limit must fit the next character"
        );
        bytes.truncate(end);
        bytes.drain(..start);
        Ok((base + start, String::from_utf8(bytes)?))
    }
}

impl super::engine::Engine {
    pub(super) fn source_read(&self, request: SourceRequest) -> Result<SourcePage> {
        let SourceRequest {
            project,
            hit,
            offset,
            limit,
        } = request;
        let hit = hit
            .strip_prefix(&self.running()?.generation)
            .and_then(|token| token.strip_prefix('.'))
            .context("cursor_invalid: search hit belongs to a different cache generation")?;
        let pin = Pin::decode(hit)?;
        let source = self.source()?;
        source.known(&project)?;
        let limit = limit.unwrap_or(DEFAULT_BYTES);
        ensure!(
            (1..=READ_LIMIT_MAX as usize).contains(&limit),
            "invalid_argument: invalid byte limit (1–{READ_LIMIT_MAX})"
        );
        let folder = &self.directory;
        let mut db = super::connection::reader(folder)?;
        let db = db.transaction()?;
        let present: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sources s JOIN projects p USING(project) WHERE s.id=? AND s.project=? AND p.state<>'unavailable' AND s.state IN ('ready','indexing_text'))",
            params![pin.source,project],|r|r.get(0))?;
        ensure!(present, "not_found: search source in project");
        let snapshot = Indexed::load(&db, pin.source)?;
        let verify = |task: Option<&str>| -> Result<()> {
            ensure!(
                hit == pin.encode(&PinSource {
                    project: &project,
                    task,
                    epoch: &snapshot.position.epoch,
                    part: &snapshot.identity.part,
                    revision: &snapshot.identity.revision,
                    digest: &snapshot.identity.digest,
                    fingerprint: &snapshot.fingerprint,
                }),
                "conflict: search source or task changed. Repeat the search."
            );
            Ok(())
        };
        let text = folder.join("text");
        let mut reader = Reader::new(source.as_ref(), &text).with_updates(&self.running()?.updates);
        let size = snapshot.length;
        let mut details = None;
        let (offset, text) = pin.window(size, offset, limit, |start, count| {
            if let Some(window) = reader.log_window(&db, &snapshot, start, count)? {
                verify(Some(&window.task_id))?;
                details = Some((
                    Some(window.task_id),
                    window.part.kind.to_owned(),
                    window.part.label,
                    window.part.location,
                ));
                return Ok(window.bytes);
            }
            let resolved = reader.resolve(&snapshot)?;
            verify(resolved.task.map(|task| task.id.as_str()))?;
            let part = resolved.part;
            details = Some((
                resolved.task.map(|task| task.id.clone()),
                part.kind.to_owned(),
                part.label.clone(),
                part.location.clone(),
            ));
            Ok(reader.bytes(&snapshot, start, count)?.into_owned())
        })?;
        let (task_id, kind, label, location) = details.unwrap();
        let next = offset + text.len();
        let identity = snapshot.identity;
        Ok(SourcePage {
            project,
            source_id: pin.source,
            source_family: identity.family,
            source_kind: kind,
            task_id,
            label,
            location,
            revision: identity.revision,
            digest: identity.digest,
            offset,
            next_offset: (next < size).then_some(next),
            total_bytes: size,
            text,
        })
    }
}

#[test]
fn unicode_window_and_pin_identity() -> Result<()> {
    let size = 16 * 1024 * 1024;
    let near_end = Pin {
        source: 42,
        span: size - 2..size - 1,
    };
    assert_eq!(
        near_end.window(size, Some((size - 2) as u64), 1, |start, count| {
            assert_eq!((start, count), (size - 2, 2));
            Ok(b"x ".to_vec())
        })?,
        (size - 2, "x".into())
    );
    let mut text = "😀".repeat(300000);
    let start = text.len();
    text.push_str("π\nλ");
    let pin = Pin {
        source: 42,
        span: start..text.len(),
    };
    text.push_str("😀😀");
    let source = PinSource {
        project: "a",
        task: None,
        epoch: "epoch",
        part: "option.1",
        revision: "revision",
        digest: "digest",
        fingerprint: "",
    };
    let token = pin.encode(&source);
    assert_eq!(
        token,
        "ASoAAAAAAAAAgE8SAAAAAACFTxIAAAAAAJDMAyTKGkryZemFJVYlwhY"
    );
    let decoded = Pin::decode(&token)?;
    assert_ne!(
        decoded.encode(&PinSource {
            part: "option.2",
            ..source
        }),
        token
    );
    let read = |start: usize, count: usize| {
        Ok(text.as_bytes()[start..(start + count).min(text.len())].to_vec())
    };
    assert_eq!(
        decoded.window(text.len(), None, 11, read)?,
        (start, "π\nλ😀".into())
    );
    assert_eq!(
        decoded.window(text.len(), Some(0), 4, read)?,
        (0, "😀".into())
    );
    assert!(decoded.window(text.len(), Some(1), 8, read).is_err());
    assert!(decoded.window(start, None, 8, read).is_err());
    assert_eq!(
        decoded.window(text.len(), Some(start as u64), 2, |pos, count| {
            assert_eq!((pos, count), (start, 3));
            read(pos, count)
        })?,
        (start, "π".into())
    );
    Ok(())
}
