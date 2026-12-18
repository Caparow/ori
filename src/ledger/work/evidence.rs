use super::*;

pub(super) fn init(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE event_artifacts(event INTEGER NOT NULL REFERENCES work_events(id) ON DELETE CASCADE,version INTEGER NOT NULL REFERENCES artifact_versions(revision) ON DELETE CASCADE,PRIMARY KEY(event,version));
        CREATE INDEX event_artifact_version ON event_artifacts(version);
        CREATE TABLE finding_artifacts(owner INTEGER NOT NULL REFERENCES work_nodes(id) ON DELETE CASCADE,version INTEGER NOT NULL REFERENCES artifact_versions(revision) ON DELETE CASCADE,PRIMARY KEY(owner,version));
        CREATE INDEX finding_artifact_version ON finding_artifacts(version);")?;
    Ok(())
}
pub(super) fn bind(
    db: &Connection,
    version: Option<i64>,
    event: Option<i64>,
    finding: Option<i64>,
) -> Result<()> {
    let Some(version) = version else {
        return Ok(());
    };
    if let Some(event) = event {
        db.execute(
            "INSERT OR REPLACE INTO event_artifacts VALUES(?,?)",
            params![event, version],
        )?;
    }
    if let Some(id) = finding {
        db.execute("DELETE FROM finding_artifacts WHERE owner=?", [id])?;
        db.execute(
            "INSERT OR REPLACE INTO finding_artifacts VALUES(?,?)",
            params![id, version],
        )?;
    }
    Ok(())
}

pub(in crate::ledger) fn relocate(db: &Connection, project: &str) -> Result<()> {
    let mut query=db.prepare("SELECT p.event,p.finding,v.revision,v.name,i.public_id FROM (
        SELECT event,NULL AS finding,min(version) AS version FROM event_artifacts GROUP BY event HAVING count(*)=1
        UNION ALL SELECT NULL,owner,min(version) FROM finding_artifacts GROUP BY owner HAVING count(*)=1
    ) p JOIN artifact_versions v ON v.revision=p.version LEFT JOIN task_ids i ON i.owner=v.owner")?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let owner = row
            .get::<_, Option<String>>(4)?
            .map_or_else(|| json!([]), Value::from);
        let pin = super::super::artifacts::pin_value(
            db,
            project,
            &owner,
            row.get_ref(3)?.as_str()?,
            row.get(2)?,
        )?;
        if let Some(event) = row.get::<_, Option<i64>>(0)? {
            db.execute(
                "INSERT OR REPLACE INTO moved_event_pins VALUES(?,?)",
                params![event, pin.to_string()],
            )?;
        } else {
            db.execute(
                "UPDATE work_nodes SET data=json_set(data,'$.finding.artifact',json(?)) WHERE id=?",
                params![pin.to_string(), row.get::<_, i64>(1)?],
            )?;
        }
    }
    Ok(())
}

pub(super) fn guard_move(db: &Connection) -> Result<()> {
    let ambiguous:Option<String>=db.query_row("SELECT i.public_id FROM (
        SELECT n.id FROM moving_nodes n CROSS JOIN work_events e ON e.owner=n.id WHERE (SELECT count(*) FROM event_artifacts p WHERE p.event=e.id)>1
        UNION ALL SELECT n.id FROM moving_nodes n WHERE (SELECT count(*) FROM finding_artifacts p WHERE p.owner=n.id)>1
    ) x JOIN task_ids i ON i.owner=x.id LIMIT 1",[],|r|r.get(0)).optional()?;
    if let Some(holder) = ambiguous {
        bail!("conflict: ambiguous historical evidence on {holder}");
    }
    let crossing:Option<(String,String)>=db.query_row("SELECT source.public_id,target.public_id FROM (
        SELECT e.owner AS holder,v.owner AS artifact FROM moving_nodes n CROSS JOIN artifact_versions v ON v.owner=n.id CROSS JOIN event_artifacts p ON p.version=v.revision JOIN work_events e ON e.id=p.event WHERE e.owner NOT IN moving_nodes
        UNION ALL SELECT p.owner,v.owner FROM moving_nodes n CROSS JOIN artifact_versions v ON v.owner=n.id CROSS JOIN finding_artifacts p ON p.version=v.revision WHERE p.owner NOT IN moving_nodes
    ) x JOIN task_ids source ON source.owner=x.holder JOIN task_ids target ON target.owner=x.artifact LIMIT 1",[],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    if let Some((holder, owner)) = crossing {
        bail!("conflict: {holder} retains evidence owned by {owner}");
    }
    Ok(())
}
