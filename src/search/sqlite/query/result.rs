use super::super::{
    reader::{Indexed, Reader},
    source_read::{Pin, PinSource},
};
use crate::search::{Highlight, Hit, HitDetails, SearchQuery};
use anyhow::{Context, Result, ensure};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::ops::Range;
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Cursor {
    pub(super) fingerprint: String,
    pub(super) source: i64,
    pub(super) byte: usize,
    pub(super) offset: usize,
    pub(super) prefix: String,
}
impl Cursor {
    pub(super) fn fingerprint(&self, q: &SearchQuery, clocks: &[Value]) -> String {
        crate::records::digest(
            &json!([q, clocks, self.source, self.byte, self.offset, self.prefix]).to_string(),
        )
    }
}
pub(super) fn encode(c: &Cursor) -> Result<String> {
    crate::records::opaque_encode(c)
}
pub(super) fn decode(cursor: &str) -> Result<Cursor> {
    crate::records::opaque_decode(cursor).context("invalid_argument: invalid search cursor")
}

pub(super) fn record_stale(
    reader: &mut Reader<'_>,
    project: String,
    error: anyhow::Error,
) -> Result<()> {
    if !error.is::<crate::search::StaleSource>() {
        return Err(error);
    }
    reader.stale.insert(project);
    Ok(())
}

pub(super) struct Source {
    source: Option<&'static str>,
    flow_state: Option<String>,
    wait_key: Option<String>,
    pub(super) id: i64,
    project: String,
    ancestors: Option<Vec<crate::search::TaskRef>>,
    ancestors_omitted: Option<usize>,
    task_id: Option<String>,
    task_title: Option<String>,
    task_status: Option<String>,
    task_disposition: Option<String>,
    task_archived: Option<bool>,
    task_type: Option<String>,
    key: String,
    family: String,
    kind: String,
    label: String,
    location: String,
    revision: String,
    digest: String,
    fingerprint: String,

    pages: Vec<usize>,
    field: String,
    artifact: Option<String>,
    epoch: String,
    part: String,
}
impl Source {
    fn load(db: &Connection, reader: &mut Reader<'_>, row: &Indexed) -> Result<Self> {
        let resolved = reader.resolve(row)?;
        let part = resolved.part;
        let identity = &row.identity;
        let (status,kind,pages,revision,history,archived) = db.prepare_cached(
            "SELECT d.status,e.kind,s.pages,o.revision,m.history,a.archived FROM sources s LEFT JOIN entries e USING(project,owner)
             LEFT JOIN search_owners a ON a.project=s.project AND a.owner=s.owner
             JOIN search_parts m ON m.source_id=s.id
             LEFT JOIN sources o ON o.project=s.project AND o.family='entry' AND o.source_key=CAST(s.owner AS TEXT) AND o.part='id'
             LEFT JOIN entry_details d ON d.project=s.project AND d.owner=s.owner WHERE s.id=?")?
            .query_row([row.id],|r|Ok((r.get(0)?,r.get(1)?,r.get::<_,String>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,bool>(4)?,r.get::<_,Option<bool>>(5)?)))?;
        ensure!(
            resolved.task.map(|task| &task.revision) == revision.as_ref()
                && history == part.history,
            crate::search::StaleSource("conflict: task or source history changed")
        );
        let task = resolved.task.filter(|_| part.is_task_source());
        Ok(Self {
            ancestors: task.map(|t| t.ancestors.clone()),
            ancestors_omitted: task.map(|t| t.ancestors_omitted),
            source: match part.storage {
                Some("managed") => Some("stored"),
                Some("linked" | "url") => Some("linked"),
                None => None,
                Some(other) => anyhow::bail!("unknown storage {other}"),
            },
            id: row.id,
            flow_state: resolved.task.and_then(|t| t.flow_state.clone()),
            wait_key: resolved.task.and_then(|t| t.wait_key.clone()),
            project: row.project.clone(),
            task_id: resolved.task.map(|task| task.id.clone()),
            task_title: resolved.task.map(|task| task.title.clone()),
            task_status: status,
            task_disposition: resolved.task.and_then(|task| task.disposition.clone()),
            task_archived: archived,
            task_type: kind,
            field: part.field.into(),
            artifact: part.artifact.clone(),
            epoch: row.position.epoch.clone(),
            part: identity.part.clone(),
            key: serde_json::to_string(&[&identity.family, &identity.key, &identity.part])?,
            family: identity.family.clone(),
            kind: part.kind.into(),
            label: part.label.clone(),
            location: part.location.clone(),
            revision: identity.revision.clone(),
            digest: identity.digest.clone(),
            fingerprint: row.fingerprint.clone(),
            pages: serde_json::from_str(&pages)?,
        })
    }
    pub(super) fn read<'a>(
        db: &Connection,
        reader: &'a mut Reader<'_>,
        row: &Indexed,
    ) -> Result<(Self, std::borrow::Cow<'a, str>)> {
        Ok((Self::load(db, reader, row)?, reader.text(row)?))
    }
    pub(super) fn hit(
        &self,
        q: &SearchQuery,
        t: &str,
        span: Range<usize>,
        line: usize,
        score: f32,
        via: &[&str],
    ) -> Hit {
        const MAX_MATCH: usize = 256;
        let Range { start, end } = span;
        let context = q.context.unwrap();
        let left = t[..start]
            .char_indices()
            .rev()
            .nth(context.saturating_sub(1))
            .map_or(0, |(i, _)| i);
        let left = if context == 0 { start } else { left };
        let stop = t[start..end]
            .char_indices()
            .nth(MAX_MATCH)
            .map_or(end, |(i, _)| start + i);
        let right = if stop < end {
            stop
        } else {
            t[end..]
                .char_indices()
                .nth(context)
                .map_or(t.len(), |(i, _)| end + i)
        };
        let snippet = &t[left..right];
        let hit = Pin {
            source: self.id,
            span,
        }
        .encode(&PinSource {
            project: &self.project,
            task: self.task_id.as_deref(),
            epoch: &self.epoch,
            part: &self.part,
            revision: &self.revision,
            digest: &self.digest,
            fingerprint: &self.fingerprint,
        });
        let page = (!self.pages.is_empty()).then(|| self.pages.partition_point(|p| *p <= start));
        let semantic_only = via == ["semantic"];
        let details = q.verbose.then(|| {
            let mut label = if self.field == "tag" {
                "Tags".to_owned()
            } else {
                self.field.replace('_', " ")
            };
            label[..1].make_ascii_uppercase();
            let highlights = if start < end && !semantic_only {
                vec![Highlight {
                    start_byte: start - left,
                    end_byte: stop - left,
                }]
            } else {
                Vec::new()
            };
            HitDetails {
                ancestors: self.ancestors.clone(),
                ancestors_omitted: self.ancestors_omitted,
                task_id: self.task_id.clone(),
                task_title: self.task_title.clone(),
                task_status: self.task_status.clone(),
                task_disposition: self.task_disposition.clone(),
                task_archived: self.task_archived,
                task_type: self.task_type.clone(),
                source_id: self.id,
                source_key: self.key.clone(),
                source_family: self.family.clone(),
                source_kind: self.kind.clone(),
                source_label: label,
                snippet_truncated_start: left > 0,
                snippet_truncated_end: right < t.len(),
                label: self.label.clone(),
                location: self.location.clone(),
                revision: self.revision.clone(),
                digest: self.digest.clone(),
                snippet: snippet.to_owned(),
                snippet_start_byte: left,
                start_byte: start,
                end_byte: end,
                score,
                matched_by: via.iter().map(|s| s.to_string()).collect(),
                highlights,
            }
        });
        Hit {
            source: self.source,
            flow_state: self.flow_state.clone(),
            wait_key: self.wait_key.clone(),
            r#type: self.task_type.as_deref().unwrap_or("artifact").into(),
            field: self.field.clone(),
            text: snippet.to_owned(),
            hit,
            line,
            project: (q.all || q.verbose).then(|| self.project.clone()),
            task: self.task_id.clone(),
            artifact: self.artifact.clone(),
            truncated: left > 0 || right < t.len(),
            semantic_only,
            page: (page.is_some() || q.verbose).then_some(page),
            details,
        }
    }
}
