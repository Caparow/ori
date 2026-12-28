use super::*;
use crate::ledger::artifacts;
use std::path::Path;

#[derive(PartialEq)]
pub(in crate::ledger) struct Branch {
    root: i64,
    address: Value,
    ids: Vec<i64>,
    revisions: Vec<i64>,
    objects: Vec<(String, u64, String)>,
}

pub(in crate::ledger) fn pass_schema(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE pass_budget_origin(pass INTEGER PRIMARY KEY,project TEXT NOT NULL,address TEXT NOT NULL);
        CREATE TABLE moved_pass_keys(budget INTEGER NOT NULL REFERENCES work_budgets(owner),key TEXT NOT NULL,PRIMARY KEY(budget,key));")?;
    Ok(())
}
pub(in crate::ledger) fn source(db: &Connection, args: &Value) -> Result<Branch> {
    let root = owners::resolve(db, req(args, "task")?)?;
    active(db, root)?;
    let addr = owner_address(db, root)?;
    let revision: i64 =
        db.query_row("SELECT revision FROM work_nodes WHERE id=?", [root], |r| {
            r.get(0)
        })?;
    check_rev(args, revision)?;
    let ids = select_subtree(db, root)?;
    if !args["parent"].is_null() {
        ensure!(
            !flow::subtree_has_open_passes(db, root)?,
            "conflict: unfinished pass tied to source budget"
        );
    }
    ensure!(
        !artifacts::uploads::pending_in_subtree(db)?,
        "conflict: unfinished artifact upload in source subtree"
    );
    ensure!(!db.query_row("SELECT EXISTS(SELECT 1 FROM work_passes WHERE (budget IN moving_nodes)<>(owner IN moving_nodes) AND active=1)",[],|r|r.get::<_,bool>(0))?,"conflict: active pass crosses subtree boundary");
    links::guard_move(db)?;
    evidence::guard_move(db)?;
    let crossing:Option<(String,String)>=db.query_row("SELECT o.public_id,t.public_id FROM (
        SELECT f.owner,f.target FROM moving_nodes n CROSS JOIN task_affected f ON f.owner=n.id WHERE f.target NOT IN moving_nodes
        UNION ALL SELECT f.owner,f.target FROM moving_nodes n CROSS JOIN task_affected f ON f.target=n.id WHERE f.owner NOT IN moving_nodes
    ) f JOIN task_ids o ON o.owner=f.owner JOIN task_ids t ON t.owner=f.target LIMIT 1",[],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    if let Some((owner, target)) = crossing {
        bail!("conflict: affected reference crosses transfer boundary: {owner} affects {target}");
    }
    let mut q=db.prepare("SELECT DISTINCT location,size,sha256 FROM artifact_versions WHERE owner IN moving_nodes AND source='stored' ORDER BY 1,2,3")?;
    let objects = q
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let revisions = db
        .prepare("SELECT revision FROM work_nodes WHERE id IN moving_nodes ORDER BY id")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Branch {
        root,
        address: addr,
        ids,
        revisions,
        objects,
    })
}

pub(super) fn reset_selection(db: &Connection) -> Result<()> {
    db.execute_batch("DROP TABLE IF EXISTS temp.moving_nodes; CREATE TEMP TABLE moving_nodes(id INTEGER PRIMARY KEY)")?;
    Ok(())
}

fn select_subtree(db: &Connection, root: i64) -> Result<Vec<i64>> {
    let ids = subtree(db, root)?;
    reset_selection(db)?;
    for id in &ids {
        db.execute("INSERT INTO moving_nodes VALUES(?)", [id])?;
    }
    Ok(ids)
}

pub(in crate::ledger) fn remove_installed(db: &Connection, src: &str, args: &Value) -> Result<()> {
    select_subtree(db, owners::resolve(db, req(args, "task")?)?)?;
    remove(db, src)
}

pub(in crate::ledger) fn validate_destination(db: &Connection, args: &Value) -> Result<()> {
    active(db, tasks::parent(db, args)?)
}

pub(in crate::ledger) fn objects(
    from: &Path,
    to: &Path,
    b: &Branch,
) -> Result<Option<artifacts::import::ImportFiles>> {
    artifacts::copy_objects(from, to, &b.objects)
}

fn mapping(db: &Connection, table: &str, map: &str, key: &str, filter: &str) -> Result<()> {
    // Assign private keys in source order above the existing keys in both databases.
    db.execute_batch(&format!("CREATE TEMP TABLE {map}(old INTEGER PRIMARY KEY,new INTEGER UNIQUE);
        INSERT INTO {map} SELECT a.{key},max((SELECT coalesce(max({key}),0) FROM main.{table}),(SELECT coalesce(max({key}),0) FROM prior.{table}))
        +row_number() OVER (ORDER BY a.{key}) FROM prior.{table} a WHERE {filter};"))?;
    Ok(())
}
fn move_pin(
    db: &Connection,
    pin: &mut Value,
    version: Option<i64>,
    src: &str,
    dst: &str,
) -> Result<Option<i64>> {
    let Some(version) = version else {
        return Ok(None);
    };
    let (source_id,dest_id,dest_version):(Option<String>,Option<String>,Option<i64>)=db.query_row("SELECT s.public_id,t.public_id,v.new
        FROM prior.artifact_versions a LEFT JOIN prior.task_ids s ON s.owner=a.owner
        LEFT JOIN nodes n ON n.old=a.owner LEFT JOIN task_ids t ON t.owner=n.new LEFT JOIN versions v ON v.old=a.revision WHERE a.revision=?",
        [version],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
    if let Some(rev) = dest_version {
        let task = Value::from(dest_id.context("missing moved artifact owner")?);
        *pin = artifacts::pin_value(db, dst, &task, req(pin, "name")?, rev)?;
    } else {
        pin["project"] = src.into();
        if let Some(id) = source_id {
            pin.as_object_mut()
                .context("invalid artifact pin")?
                .remove("address");
            pin["task_id"] = id.into();
        }
    }
    Ok(dest_version)
}

pub(in crate::ledger) fn install(
    db: &Connection,
    src: &str,
    dst: &str,
    args: &Value,
    b: &Branch,
) -> Result<Value> {
    db.execute_batch("CREATE TEMP TABLE selected(id INTEGER PRIMARY KEY)")?;
    for id in &b.ids {
        db.execute("INSERT INTO selected VALUES(?)", [id])?;
    }
    mapping(db, "work_nodes", "nodes", "id", "a.id IN selected")?;
    let parent = tasks::parent(db, args)?;
    let (kind, source_label) = segment(array(&b.address)?.last().context("missing moved task")?)?;
    let label = if source_label.starts_with('@') || child(db, parent, kind, source_label)?.is_some()
    {
        let rowid: i64 =
            db.query_row("SELECT new FROM nodes WHERE old=?", [b.root], |r| r.get(0))?;
        format!("@{rowid}")
    } else {
        source_label.to_owned()
    };
    mapping(db, "work_events", "events", "id", "a.owner IN selected")?;
    mapping(db, "work_flows", "flows", "id", "a.owner IN selected")?;
    mapping(
        db,
        "artifact_versions",
        "versions",
        "revision",
        "a.owner IN selected",
    )?;
    db.execute("UPDATE native_clock SET counter=max(counter,(SELECT counter FROM prior.native_clock),(SELECT coalesce(max(new),0) FROM versions))",[])?;
    db.execute("INSERT INTO work_nodes(id,parent,kind,label,ordinal,origin,revision,archived,data)
       SELECT n.new,CASE WHEN a.id=?1 THEN ?2 ELSE p.new END,a.kind,CASE WHEN a.id=?1 THEN ?3 WHEN substr(a.label,1,1)='@' THEN '@'||n.new ELSE a.label END,CASE WHEN a.id=?1 THEN (SELECT coalesce(max(ordinal),-1)+1 FROM work_nodes WHERE parent=?2) ELSE a.ordinal END,
       a.origin,a.revision,a.archived,
       CASE WHEN json_type(a.data,'$.finding.affected')='array' THEN a.data ELSE json_remove(a.data,'$.finding.affected') END
       FROM prior.work_nodes a JOIN nodes n ON n.old=a.id LEFT JOIN nodes p ON p.old=a.parent ORDER BY n.old",params![b.root,parent,label])?;
    links::transfer(db)?;
    db.execute_batch("INSERT INTO task_affected SELECT n.new,t.new FROM prior.task_affected f JOIN nodes n ON n.old=f.owner JOIN nodes t ON t.old=f.target;
        DELETE FROM entry_status_history WHERE entry_id IN (SELECT new FROM nodes);
       INSERT INTO task_tags(owner,tag) SELECT n.new,t.tag FROM nodes n JOIN prior.task_tags t ON t.owner=n.old;
       INSERT INTO task_questions(owner,options,answer)
          SELECT n.new,q.options,q.answer FROM nodes n JOIN prior.task_questions q ON q.owner=n.old;
       INSERT INTO work_flows SELECT i.new,n.new,d.current,d.state,d.rev,json_remove(d.data,'$.state','$.revision','$.address') FROM prior.work_flows d JOIN flows i ON i.old=d.id JOIN nodes n ON n.old=d.owner;
       INSERT OR REPLACE INTO work_flow_periods SELECT n.new,d.revision FROM prior.work_flow_periods d JOIN nodes n ON n.old=d.owner;
       INSERT INTO work_wait_keys SELECT d.key,f.new FROM prior.work_wait_keys d JOIN flows f ON f.old=d.flow;
       INSERT INTO work_budgets SELECT n.new,d.initial,d.used,d.cap,d.deadline,d.rev FROM prior.work_budgets d JOIN nodes n ON n.old=d.owner;
       INSERT INTO work_passes SELECT budget.new,n.new,f.new,d.key,d.round,d.assignment,d.outcome,d.active FROM prior.work_passes d
         JOIN nodes n ON n.old=d.owner JOIN nodes budget ON budget.old=d.budget LEFT JOIN flows f ON f.old=d.flow;
       INSERT INTO artifact_versions SELECT i.new,n.new,d.name,d.origin_address,d.source,d.location,d.size,d.sha256
         FROM prior.artifact_versions d JOIN versions i ON i.old=d.revision JOIN nodes n ON n.old=d.owner;
       INSERT INTO artifact_names SELECT n.new,d.name,i.new FROM prior.artifact_names d JOIN nodes n ON n.old=d.owner JOIN versions i ON i.old=d.revision;
       INSERT OR REPLACE INTO corpus_changes(family,source_key)
         SELECT DISTINCT 'artifact',json_array(v.owner,v.name) FROM artifact_versions v
         WHERE v.owner IN (SELECT new FROM nodes) AND NOT EXISTS(SELECT 1 FROM artifact_names n WHERE n.owner=v.owner AND n.name=v.name);
       INSERT OR IGNORE INTO artifact_hashes SELECT * FROM prior.artifact_hashes WHERE digest IN (SELECT sha256 FROM artifact_versions WHERE revision IN (SELECT new FROM versions));")?;
    db.execute_batch("INSERT INTO moved_pass_keys SELECT n.new,k.key FROM prior.moved_pass_keys k JOIN nodes n ON n.old=k.budget;
       INSERT INTO moved_pass_keys SELECT n.new,p.key FROM prior.work_passes p JOIN nodes n ON n.old=p.budget
         WHERE p.active=0 AND p.owner NOT IN selected;")?;
    // A completed pass follows its issuer. The original budget retains its spent round and key.
    let mut detached=db.prepare("SELECT p.rowid,p.budget,n.new,f.new,p.key,p.round,p.assignment,p.outcome,origin.project,origin.address
       FROM prior.work_passes p JOIN nodes n ON n.old=p.owner LEFT JOIN flows f ON f.old=p.flow
       LEFT JOIN prior.pass_budget_origin origin ON origin.pass=p.rowid
       WHERE p.active=0 AND (p.budget IS NULL OR p.budget NOT IN selected)")?;
    let mut entries = detached.query([])?;
    while let Some(r) = entries.next()? {
        let (origin_project, origin_address) = if let Some(origin) =
            r.get::<_, Option<String>>(8)?
        {
            (origin, r.get::<_, String>(9)?)
        } else {
            let budget: i64 = r.get(1)?;
            let mut ancestors=db.prepare("WITH RECURSIVE a(id,parent,kind,label,depth) AS (SELECT id,parent,kind,label,0 FROM prior.work_nodes WHERE id=? UNION ALL SELECT n.id,n.parent,n.kind,n.label,a.depth+1 FROM prior.work_nodes n JOIN a ON n.id=a.parent)
                SELECT kind,label FROM a ORDER BY depth DESC")?;
            let addr = ancestors
                .query_map([budget], |r| {
                    Ok(json!({"kind":r.get::<_,String>(0)?,"id":r.get::<_,String>(1)?}))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            (src.to_owned(), serde_json::to_string(&addr)?)
        };
        db.execute(
            "INSERT INTO work_passes VALUES(NULL,?,?,?,?,?,?,0)",
            params![
                r.get::<_, i64>(2)?,
                r.get::<_, Option<i64>>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, Option<String>>(7)?
            ],
        )?;
        db.execute(
            "INSERT INTO pass_budget_origin VALUES(?,?,?)",
            params![db.last_insert_rowid(), origin_project, origin_address],
        )?;
    }
    db.execute_batch("INSERT INTO artifact_move_ids(revision,number) SELECT r.new,coalesce(a.number,r.old) FROM versions r LEFT JOIN prior.artifact_move_ids a ON a.revision=r.old;")?;
    let mut links=db.prepare("SELECT revision,location FROM artifact_versions WHERE revision IN (SELECT new FROM versions) AND source='linked'")?;
    for pair in links.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
        let (id, location) = pair?;
        if Path::new(&location).is_relative() && url::Url::parse(&location).is_err() {
            db.execute(
                "UPDATE artifact_versions SET location=? WHERE revision=?",
                params![
                    Path::new(src)
                        .join(location)
                        .to_str()
                        .context("invalid linked path")?,
                    id
                ],
            )?;
        }
    }
    let root: i64 = db.query_row("SELECT new FROM nodes WHERE old=?", [b.root], |r| r.get(0))?;
    let mut moved_ids = vec![];
    let mut stmt=db.prepare("SELECT s.public_id,d.public_id FROM nodes n JOIN prior.task_ids s ON s.owner=n.old JOIN task_ids d ON d.owner=n.new ORDER BY n.old")?;
    for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (source_id, destination_id) = row?;
        moved_ids.push(json!({"source_project":src,"source_id":source_id,"destination_project":dst,"destination_id":destination_id}));
    }
    let mut events=db.prepare("SELECT m.new,n.new,d.address,d.event,d.source,coalesce(p.pin,json_extract(d.event,'$.artifact')),p.event IS NOT NULL,a.version FROM prior.work_events d JOIN events m ON m.old=d.id JOIN nodes n ON n.old=d.owner LEFT JOIN prior.moved_event_pins p ON p.event=d.id LEFT JOIN prior.event_artifacts a ON a.event=d.id ORDER BY m.old")?;
    let mut rows = events.query([])?;
    while let Some(r) = rows.next()? {
        let payload: String = r.get(3)?;
        let source: Option<String> = r.get(4)?;
        db.execute(
            "INSERT INTO work_events VALUES(?,?,?,?,?)",
            params![
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                payload,
                source.map(|k| format!("{src}:{k}"))
            ],
        )?;
        if let Some(raw) = r.get::<_, Option<String>>(5)? {
            let mut pin: Value = serde_json::from_str(&raw)?;
            let version = r.get::<_, Option<i64>>(7)?;
            let dest = move_pin(db, &mut pin, version, src, dst)?;
            evidence::bind(db, dest, Some(r.get(0)?), None)?;
            if version.is_some() || r.get::<_, bool>(6)? {
                db.execute(
                    "INSERT INTO moved_event_pins VALUES(?,?)",
                    params![r.get::<_, i64>(0)?, pin.to_string()],
                )?;
            }
        }
    }
    db.execute_batch("INSERT INTO entry_status_history(entry_id,previous_status,new_status,description,recorded_at,source_event)
       SELECT n.new,h.previous_status,h.new_status,h.description,h.recorded_at,e.new FROM prior.entry_status_history h
       JOIN nodes n ON n.old=h.entry_id LEFT JOIN events e ON e.old=h.source_event ORDER BY h.id;")?;
    for &old_id in &b.ids {
        let id: i64 = db.query_row("SELECT new FROM nodes WHERE old=?", [old_id], |r| r.get(0))?;
        artifacts::remember_addresses(db, &[id])?;
        let raw: String =
            db.query_row("SELECT data FROM work_nodes WHERE id=?", [id], |r| r.get(0))?;
        let mut item: Value = serde_json::from_str(&raw)?;
        if let Some(pin) = item.pointer_mut("/finding/artifact") {
            let version = db
                .query_row(
                    "SELECT version FROM prior.finding_artifacts WHERE owner=?",
                    [old_id],
                    |r| r.get(0),
                )
                .optional()?;
            let dest = move_pin(db, pin, version, src, dst)?;
            evidence::bind(db, dest, None, Some(id))?;
        }
        let updated = item.to_string();
        if updated != raw {
            db.execute(
                "UPDATE work_nodes SET data=? WHERE id=?",
                params![updated, id],
            )?;
        }
    }
    db.execute_batch("INSERT OR IGNORE INTO artifact_bindings SELECT v.new,b.address FROM prior.artifact_bindings b JOIN versions v ON v.old=b.revision;")?;
    db.execute("INSERT INTO task_log_messages SELECT e.new,m.text FROM prior.task_log_messages m JOIN events e ON e.old=m.event",[])?;
    let author = Author::read(&args["author"])?;
    for mapping in &moved_ids {
        let owner = owners::resolve(db, req(mapping, "destination_id")?)?;
        let (source_parent, destination_parent): (Option<String>, Option<String>) = db.query_row(
            "SELECT a.public_id,b.public_id FROM nodes m JOIN prior.work_nodes s ON s.id=m.old
             JOIN work_nodes d ON d.id=m.new LEFT JOIN prior.task_ids a ON a.owner=s.parent
             LEFT JOIN task_ids b ON b.owner=d.parent WHERE m.new=?",
            [owner],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let mut movement = mapping.clone();
        movement["type"] = "move".into();
        movement["source_parent"] = json!(source_parent);
        movement["destination_parent"] = json!(destination_parent);
        event(db, owner, &author, &movement, None)?;
    }
    let mut result = tasks::mutation_result(db, dst, root)?;
    result["mapping"] = moved_ids.into();
    Ok(result)
}

pub(in crate::ledger) fn remove(db: &Connection, src: &str) -> Result<()> {
    let mut departing = db.prepare(
        "SELECT DISTINCT budget FROM work_passes
        WHERE active=0 AND budget IN moving_nodes AND owner NOT IN moving_nodes",
    )?;
    for budget in departing.query_map([], |r| r.get::<_, i64>(0))? {
        let budget = budget?;
        db.execute(
            "INSERT INTO pass_budget_origin SELECT rowid,?,? FROM work_passes
            WHERE active=0 AND budget=? AND owner NOT IN moving_nodes",
            params![src, owner_address(db, budget)?.to_string(), budget],
        )?;
    }
    db.execute("UPDATE work_passes SET budget=NULL WHERE active=0 AND budget IN moving_nodes AND owner NOT IN moving_nodes", [])?;
    db.execute_batch("DELETE FROM task_log_messages WHERE event IN (SELECT id FROM work_events WHERE owner IN moving_nodes);
      DELETE FROM entry_status_history WHERE entry_id IN moving_nodes;
      DELETE FROM work_events WHERE owner IN moving_nodes;
      DELETE FROM work_wait_keys WHERE flow IN (SELECT id FROM work_flows WHERE owner IN moving_nodes);
      INSERT INTO moved_pass_keys SELECT budget,key FROM work_passes WHERE active=0 AND owner IN moving_nodes AND budget NOT IN moving_nodes;
      DELETE FROM moved_pass_keys WHERE budget IN moving_nodes;
      DELETE FROM pass_budget_origin WHERE pass IN (SELECT rowid FROM work_passes WHERE owner IN moving_nodes);
      DELETE FROM work_passes WHERE owner IN moving_nodes;
      DELETE FROM work_flows WHERE owner IN moving_nodes;
      DELETE FROM work_budgets WHERE owner IN moving_nodes;
      DELETE FROM work_flow_periods WHERE owner IN moving_nodes;
      INSERT OR REPLACE INTO corpus_changes(family,source_key)
         SELECT DISTINCT 'artifact',json_array(v.owner,v.name) FROM artifact_versions v
         WHERE v.owner IN moving_nodes AND NOT EXISTS(SELECT 1 FROM artifact_names n WHERE n.owner=v.owner AND n.name=v.name);
      DELETE FROM artifact_names WHERE owner IN moving_nodes;
      DELETE FROM artifact_bindings WHERE revision IN (SELECT revision FROM artifact_versions WHERE owner IN moving_nodes);
      DELETE FROM artifact_move_ids WHERE revision IN (SELECT revision FROM artifact_versions WHERE owner IN moving_nodes);
      DELETE FROM artifact_upload_chunks WHERE upload IN (SELECT upload FROM artifact_uploads WHERE owner IN moving_nodes);
      DELETE FROM artifact_pending_hash WHERE upload IN (SELECT upload FROM artifact_uploads WHERE owner IN moving_nodes);
      DELETE FROM artifact_uploads WHERE owner IN moving_nodes;
      DELETE FROM artifact_versions WHERE owner IN moving_nodes;
      DELETE FROM task_tags WHERE owner IN moving_nodes;
      DELETE FROM work_nodes WHERE id IN moving_nodes;")?;
    Ok(())
}
