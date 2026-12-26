use super::*;

const PREVIEW_BYTES: usize = 1024;
const PREVIEW_ITEMS: usize = 16;
const READ_SIZE: usize = 8192;

#[derive(Serialize, Deserialize)]
struct Pin {
    source: Source,
    row: i64,
    action: String,
    digest: String,
    offset: usize,
}

/// The event with its task title, which callers keep outside the pin digest.
fn event(
    db: &Connection,
    project: &str,
    source: Source,
    id: i64,
) -> Result<(Value, Option<String>)> {
    let sql = match source {
        Source::Event => {
            "SELECT e.event,t.public_id,n.kind,h.previous_status,h.new_status,h.description,
            h.recorded_at,m.text,p.pin,e.address,
            substr(json_extract(n.data,'$.title'),1,512)
            FROM work_events e JOIN task_ids t ON t.owner=e.owner JOIN work_nodes n ON n.id=e.owner
            LEFT JOIN entry_status_history h ON h.source_event=e.id
            LEFT JOIN task_log_messages m ON m.event=e.id
            LEFT JOIN moved_event_pins p ON p.event=e.id WHERE e.id=?"
        }
        Source::Project => {
            "SELECT event,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL FROM project_events WHERE id=?"
        }
    };
    let mut stmt = db.prepare_cached(sql)?;
    let mut rows = stmt.query([id])?;
    let row = rows
        .next()?
        .context("cursor_stale: timeline event missing")?;
    let mut value: Value = serde_json::from_str(&row.get::<_, String>(0)?)?;
    work::flatten_review(&mut value);
    for (i, key) in [
        "task_id",
        "task_type",
        "previous_status",
        "new_status",
        "description",
        "recorded_at",
    ]
    .iter()
    .enumerate()
    {
        if value[*key].is_null()
            && let Some(field) = row.get::<_, Option<String>>(i + 1)?
        {
            value[*key] = field.into();
        }
    }
    if let Some(bytes) = row.get::<_, Option<Vec<u8>>>(7)? {
        value["text"] = String::from_utf8(bytes)?.into();
    }
    if let Some(pin) = row.get::<_, Option<String>>(8)? {
        value["artifact"] = serde_json::from_str(&pin)?;
    }
    if let Some(address) = row.get::<_, Option<String>>(9)? {
        let original: Value = serde_json::from_str(&address)?;
        if original != value["task_id"] {
            value["original_owner"] = original;
        }
    }
    let identity = value
        .as_object_mut()
        .unwrap()
        .remove("timeline_id")
        .context("missing timeline identity")?;
    value["event_id"] = identity;
    value["project"] = project.into();
    if let Some(note) = value.as_object_mut().unwrap().remove("note") {
        value["text"] = note["text"].clone();
    }
    if let Some(reason) = value["patch"].get("reason") {
        value["reason"] = reason.clone();
    }
    if let Some(fields) = value.as_object_mut().unwrap().remove("timeline_fields") {
        let fields = fields.as_array().context("invalid timeline fields")?;
        value["patch"]
            .as_object_mut()
            .unwrap()
            .retain(|key, _| fields.iter().any(|name| name == key));
    }
    if let Some(patch) = value.get_mut("patch").and_then(Value::as_object_mut) {
        for k in [
            "author",
            "task",
            "if_revision",
            "request_key",
            "tags",
            "add_tags",
            "remove_tags",
        ] {
            patch.remove(k);
        }
    }
    let change = &value["artifact_change"];
    let file_revision = [&change["revision"], &change["previous_revision"]]
        .into_iter()
        .find(|revision| !revision.is_null())
        .cloned();
    if let Some(revision) = file_revision {
        value["revision"] = revision;
    }
    value.as_object_mut().unwrap().retain(|_, v| !v.is_null());
    Ok((value, row.get(10)?))
}

fn shorten(value: &mut Value) -> bool {
    match value {
        Value::String(text) if text.len() > PREVIEW_BYTES => {
            text.truncate(text.floor_char_boundary(PREVIEW_BYTES));
            true
        }
        Value::Array(items) => {
            let mut truncated = items.len() > PREVIEW_ITEMS;
            items.truncate(PREVIEW_ITEMS);
            for item in items {
                truncated |= shorten(item);
            }
            truncated
        }
        Value::Object(fields) => {
            let mut truncated = false;
            for item in fields.values_mut() {
                truncated |= shorten(item);
            }
            truncated
        }
        _ => false,
    }
}

pub(super) fn preview(
    db: &Connection,
    project: &str,
    position: &Position,
    action: &str,
) -> Result<Value> {
    let (mut item, title) = event(db, project, position.source, position.id)?;
    item["type"] = action.into();
    let raw = item.to_string();
    let mut truncated = false;
    for (key, field) in item.as_object_mut().unwrap() {
        if !matches!(
            key.as_str(),
            "project" | "task_id" | "tags" | "tags_added" | "tags_removed"
        ) {
            truncated |= shorten(field);
        }
    }
    if truncated {
        let pin = Pin {
            source: position.source,
            row: position.id,
            action: action.into(),
            digest: digest(&raw),
            offset: 0,
        };
        item["cursor"] = token(("timeline_detail", pin)).into();
        item["truncated"] = true.into();
    }
    // Added after the pin digest so a later title change keeps the pin readable.
    item["task_title"] = title.into();
    Ok(item)
}

impl Ledger {
    pub(in crate::ledger) fn timeline_detail(
        &self,
        project: &str,
        task: Option<&str>,
        cursor: Value,
        offset: u64,
        limit: Option<u64>,
    ) -> Result<Value> {
        let mut pin: Pin =
            serde_json::from_value(cursor).context("cursor_invalid: invalid timeline pin")?;
        let limit = limit.unwrap_or(READ_SIZE as u64) as usize;
        let offset = offset as usize;
        self.read_native(project, |db| {
            let (mut item, _) = event(db,project,pin.source,pin.row)?;
            item["type"] = pin.action.clone().into();
            let bytes = item.to_string();
            ensure!(task == item["task_id"].as_str() && digest(&bytes) == pin.digest,
                "cursor_stale: wrong project, task or timeline event");
            ensure!(offset <= bytes.len() && bytes.is_char_boundary(offset), "invalid_argument: invalid UTF-8 offset");
            let end = bytes.floor_char_boundary(offset.saturating_add(limit));
            ensure!(end > offset || offset == bytes.len(), "invalid_argument: increase limit to fit a UTF-8 character");
            pin.offset = end;
            let next = (end < bytes.len()).then(|| token(("timeline_detail", pin)));
            Ok(json!({"text":&bytes[offset..end],"offset":offset,"total":bytes.len(),"eof":next.is_none(),"next_cursor":next}))
        })
    }
}
