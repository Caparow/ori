use super::*;
pub(super) fn begin(db: &Connection, a: &Value) -> Result<Value> {
    let root = json!([]);
    let address = a.get("task").unwrap_or(&root);
    let owner = owners::resolve_owner(db, address)?;
    owners::active(db, owner)?;
    let name = files::name(string(a, "name")?)?;
    let filename = label(
        a["filename"]
            .as_str()
            .unwrap_or_else(|| name.rsplit('/').next().unwrap()),
    )?;
    guard(db, owner, name, a["if_revision"].as_i64())?;
    let id = crate::records::random_token();
    db.execute("INSERT INTO artifact_uploads(upload,owner,name,filename,address,expected_revision,declared_size,declared_digest) VALUES(?,?,?,?,?,?,?,?)",params![id,owner,name,filename,address.to_string(),a["if_revision"].as_i64(),a["size"].as_i64(),a["sha256"].as_str()])?;
    Ok(json!({"upload":id,"next_offset":0,"max_chunk_bytes":CHUNK}))
}
pub(super) fn status(db: &Connection, id: &str) -> Result<Value> {
    let mut query=db.prepare_cached("SELECT next_offset,finished,expected_revision,owner,name FROM artifact_uploads WHERE upload=?")?;
    let mut rows = query.query([id])?;
    let row = rows.next()?.context("not_found: upload handle")?;
    let next: u64 = row.get(0)?;
    let finished: Option<i64> = row.get(1)?;
    if finished.is_none()
        && let Some(expected @ 1..) = row.get::<_, Option<i64>>(2)?
    {
        guard(db, row.get(3)?, row.get_ref(4)?.as_str()?, Some(expected))?;
    }
    Ok(json!({"upload":id,"next_offset":next,"max_chunk_bytes":CHUNK,"revision":finished}))
}
pub(super) fn decode(a: &Value) -> Result<Vec<u8>> {
    let encoded = string(a, "bytes_base64")?;
    ensure!(
        encoded.len() <= CHUNK.div_ceil(3) * 4,
        "invalid_argument: chunk exceeds {CHUNK} bytes"
    );
    let bytes = STANDARD
        .decode(encoded)
        .context("invalid_argument: invalid base64 data")?;
    ensure!(
        bytes.len() <= CHUNK,
        "invalid_argument: chunk exceeds {CHUNK} bytes"
    );
    Ok(bytes)
}
