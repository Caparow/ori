use super::*;
pub(super) fn call(
    db: &Connection,
    _base: &Path,
    _project: &str,
    tool: &str,
    a: &Value,
) -> Result<Value> {
    if tool == "artifact_upload_begin" {
        let root = json!([]);
        let address = a.get("task").unwrap_or(&root);
        let owner = work::resolve_owner(db, address)?;
        work::active(db, owner)?;
        let name = files::name(string(a, "name")?)?;
        let filename = label(
            a["filename"]
                .as_str()
                .unwrap_or_else(|| name.rsplit('/').next().unwrap()),
        )?;
        guard(db, owner, name, a["if_revision"].as_i64())?;
        let id = crate::records::random_token();
        db.execute("INSERT INTO artifact_uploads(upload,owner,name,filename,address,expected_revision,declared_size,declared_digest) VALUES(?,?,?,?,?,?,?,?)",params![id,owner,name,filename,address.to_string(),a["if_revision"].as_i64(),a["size"].as_i64(),a["sha256"].as_str()])?;
        return Ok(json!({"upload":id,"next_offset":0,"max_chunk_bytes":CHUNK}));
    }
    let id = string(a, "upload")?;
    let state = status(db, id)?;
    if tool == "artifact_upload_status" {
        return Ok(state);
    }
    bail!("unknown upload operation")
}
pub(super) fn status(db: &Connection, id: &str) -> Result<Value> {
    let (next, finished): (u64, Option<i64>) = db
        .query_row(
            "SELECT next_offset,finished FROM artifact_uploads WHERE upload=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .context("not_found: upload handle")?;
    Ok(json!({"upload":id,"next_offset":next,"max_chunk_bytes":CHUNK,"revision":finished}))
}
pub(super) fn decode(a: &Value) -> Result<Vec<u8>> {
    let encoded = string(a, "bytes_base64")?;
    ensure!(
        encoded.len() <= CHUNK.div_ceil(3) * 4,
        "invalid_argument: chunk exceeds {CHUNK} bytes"
    );
    let bytes = STANDARD.decode(encoded)?;
    ensure!(
        bytes.len() <= CHUNK,
        "invalid_argument: chunk exceeds {CHUNK} bytes"
    );
    Ok(bytes)
}
