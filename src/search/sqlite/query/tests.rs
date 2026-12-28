use super::*;
use crate::search::{Position, Record, SourceReader, TaskSummary};
use std::path::Path;

impl SourceReader for Connection {
    fn open(&self, _: &str, _: &str, _: &str) -> Result<std::fs::File> {
        unreachable!()
    }
    fn record(&self, project: &str, _: &Position, _: &str, key: &str) -> Result<Record> {
        let mut parts = BTreeMap::new();
        let mut task = None;
        let mut stmt =
            self.prepare("SELECT field,body,owner FROM fixture WHERE project=? AND key=?")?;
        let mut rows = stmt.query(params![project, key])?;
        while let Some(r) = rows.next()? {
            let field: String = r.get(0)?;
            let owner: i64 = r.get(2)?;
            if owner != 0 {
                task = Some(TaskSummary {
                    ancestors: Vec::new(),
                    ancestors_omitted: 0,
                    flow_state: None,
                    wait_key: None,
                    disposition: None,
                    id: if owner == 1 { "A".into() } else { "B".into() },
                    title: "fixture".into(),
                    revision: "r".into(),
                });
            }
            parts.insert(
                field.clone(),
                crate::search::Source {
                    field: crate::vocabulary::SEARCH_FIELDS
                        .iter()
                        .copied()
                        .find(|s| *s == field)
                        .unwrap(),
                    storage: match key {
                        "managed" => Some("managed"),
                        "linked" => Some("linked"),
                        "url" => Some("url"),
                        _ => None,
                    },
                    part: field,
                    kind: "entry",
                    owner,
                    revision: "r".into(),
                    text: r.get(1)?,
                    ..Default::default()
                },
            );
        }
        Ok(Record { task, parts })
    }
}
fn reader(db: &Connection) -> Reader<'_> {
    Reader::new(db, Path::new(""))
}

fn scope(mut request: Value) -> Result<(Connection, SearchQuery, Cursor)> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(include_str!("../schema.sql"))?;
    db.execute_batch(include_str!("../substrings.sql"))?;
    db.execute_batch(
        "INSERT INTO projects(project,state) VALUES('a','ready'),('b','ready');
      INSERT INTO sources(id,project,family,source_key,part,owner,kind,revision,state)
        VALUES(-1,'a','entry','1','id',1,'entry','r','pending'),(-2,'a','entry','2','id',2,'entry','r','pending');
      CREATE TEMP TABLE fixture(project TEXT,key TEXT,field TEXT,body TEXT,owner INTEGER);
      INSERT INTO entries VALUES('a',1,0,'task',0),('a',2,1,'task',0);
      INSERT INTO entry_details VALUES('a',1,'planned'),('a',2,'planned');
      INSERT INTO search_owners(project,owner,archived,assignee,flow_state)
      VALUES('a',1,0,'alpha','running'),('a',2,0,'alpha','running');",
    )?;
    request["verbose"] = true.into();
    request["context"] = 1.into();
    let mut q: SearchQuery = serde_json::from_value(request)?;
    q.scope(&db)?;
    q.select(&db, "a", q.task.as_ref().map(|_| 1))?;
    let c = Cursor {
        source: 0,
        byte: 0,
        offset: 0,
        prefix: String::new(),
        fingerprint: String::new(),
    };
    Ok((db, q, c))
}

fn insert(
    db: &Connection,
    project: &str,
    owner: i64,
    key: &str,
    field: &str,
    text: &str,
) -> Result<()> {
    db.execute(
        "INSERT INTO fixture VALUES(?,?,?,?,?)",
        params![project, key, field, text, owner],
    )?;
    db.execute("INSERT INTO sources(project,family,source_key,part,owner,kind,revision,byte_len,digest,state)
      VALUES(?1,'entry',?3,?4,?2,'entry','r',?5,?6,'ready')",params![project,owner,key,field,text.len(),crate::records::digest(text)])?;
    let id = db.last_insert_rowid();
    db.execute("INSERT INTO search_parts(source_id,field,history,agent,recorded_at) VALUES(?,?,0,'user',1000000)",params![id,field])?;
    super::super::publication::publish(db, id, false, "ready", text)?;
    Ok(())
}

#[test]
fn artifact_hits_classify_resolved_storage() -> Result<()> {
    for (key, expected) in [
        ("managed", "stored"),
        ("linked", "linked"),
        ("url", "linked"),
    ] {
        let (db, mut q, c) = scope(json!({"text":"red"}))?;
        insert(&db, "a", 0, key, "location", "red")?;
        for verbose in [false, true] {
            q.verbose = verbose;
            let (hits, _, _) = ranked(&db, &mut reader(&db), &q, &c, 10, None)?;
            assert_eq!(json!(hits[0])["source"], expected);
        }
    }
    Ok(())
}

fn seed_titles(db: &Connection, q: &SearchQuery, last: &str) -> Result<()> {
    db.execute_batch(
        "INSERT INTO sources(project,family,source_key,part,owner,kind,revision,state)
           SELECT project,'entry',CAST(owner AS TEXT),'id',owner,'entry','r','pending'
           FROM entries WHERE project='b';",
    )?;
    q.select(db, "b", None)?;
    insert(db, "b", 0, "project", "name", "red")?;
    for (owner, key) in [(1, "open"), (2, "closed"), (3, last)] {
        insert(db, "b", owner, key, "title", "red")?;
    }
    Ok(())
}

#[test]
fn active_only_keeps_project_owned_sources() -> Result<()> {
    let (db, q, c) = scope(json!({"text":"red","active_only":true}))?;
    db.execute_batch(
        "INSERT INTO entries VALUES('b',1,0,'task',0),('b',2,0,'task',1),('b',3,2,'task',0);",
    )?;
    seed_titles(&db, &q, "child")?;
    let (hits, _, _) = ranked(&db, &mut reader(&db), &q, &c, 10, None)?;
    let mut owners: Vec<_> = hits.iter().map(|hit| hit.task.as_deref()).collect();
    owners.sort_unstable();
    assert_eq!(owners, [None, Some("A")]);
    Ok(())
}

#[test]
fn archived_filter_treats_project_owned_sources_as_not_archived() -> Result<()> {
    for (archived, expected) in [
        (false, vec![None, Some("A"), Some("B")]),
        (true, vec![Some("B")]),
    ] {
        let (db, q, c) = scope(json!({"text":"red","archived":archived}))?;
        db.execute_batch(
            "INSERT INTO entries VALUES('b',1,0,'task',0),('b',2,0,'task',1),('b',3,0,'task',1);
             INSERT INTO entry_details VALUES('b',1,'planned'),('b',2,'closed'),('b',3,'closed');
             INSERT INTO search_owners(project,owner,archived,flow_state)
               VALUES('b',1,0,'none'),('b',2,0,'none'),('b',3,1,'none');",
        )?;
        seed_titles(&db, &q, "archived")?;
        let (hits, _, _) = ranked(&db, &mut reader(&db), &q, &c, 10, None)?;
        let mut owners: Vec<_> = hits.iter().map(|hit| hit.task.as_deref()).collect();
        owners.sort_unstable();
        assert_eq!(owners, expected, "archived={archived}");
        let mut keys: Vec<_> = hits
            .iter()
            .map(|hit| hit.details.as_ref().unwrap().source_key.as_str())
            .collect();
        keys.sort_unstable();
        if archived {
            assert_eq!(keys, [r#"["entry","archived","title"]"#]);
        } else {
            assert_eq!(
                keys,
                [
                    r#"["entry","closed","title"]"#,
                    r#"["entry","open","title"]"#,
                    r#"["entry","project","name"]"#,
                ]
            );
        }
    }
    Ok(())
}

#[test]
fn verbose_task_hits_alone_include_ancestry() -> Result<()> {
    let (db, mut q, c) = scope(json!({"text":"red"}))?;
    insert(&db, "a", 1, "task", "title", "red")?;
    let (hits, _, _) = ranked(&db, &mut reader(&db), &q, &c, 10, None)?;
    assert_eq!(json!(hits[0])["ancestors"], json!([]));
    assert_eq!(json!(hits[0])["ancestors_omitted"], 0);
    q.verbose = false;
    let (hits, _, _) = ranked(&db, &mut reader(&db), &q, &c, 10, None)?;
    assert!(json!(hits[0]).get("ancestors").is_none());
    Ok(())
}

#[test]
fn verbose_hits_report_task_archived() -> Result<()> {
    let (db, q, c) = scope(json!({"text":"red"}))?;
    db.execute_batch(
        "INSERT INTO entries VALUES('b',1,0,'task',0),('b',2,0,'task',1),('b',3,0,'task',1);
         INSERT INTO entry_details VALUES('b',1,'planned'),('b',2,'closed'),('b',3,'closed');
         INSERT INTO search_owners(project,owner,archived,flow_state)
           VALUES('b',1,0,'none'),('b',2,0,'none'),('b',3,1,'none');",
    )?;
    seed_titles(&db, &q, "archived")?;
    let (hits, _, _) = ranked(&db, &mut reader(&db), &q, &c, 10, None)?;
    let mut flags: Vec<_> = hits
        .iter()
        .map(|hit| {
            let details = hit.details.as_ref().unwrap();
            (details.source_key.clone(), details.task_archived)
        })
        .collect();
    flags.sort();
    let key = |name: &str| {
        format!(
            "[\"entry\",\"{name}\",\"{}\"]",
            if name == "project" { "name" } else { "title" }
        )
    };
    assert_eq!(
        flags,
        [
            (key("archived"), Some(true)),
            (key("closed"), Some(false)),
            (key("open"), Some(false)),
            (key("project"), None),
        ]
    );
    Ok(())
}

#[test]
fn inherited_scope_and_intersecting_filters() -> Result<()> {
    for owner_only in [true, false] {
        let (db, q, c) = scope(
            json!({"task":"A","owner_only":owner_only,"text":"red","active_only":true,
            "type":["decision","task"],"flow_state":["running"],"assignee":["alpha"],"history":false,"archived":false,
            "field":["note","question"],"agent":["user"],"since":"1970-01-01T01:00:01+01:00","until":"1970-01-01T00:00:02Z"}),
        )?;
        for id in 0..=2 {
            for field in ["note", "title"] {
                insert(&db, "a", id, &id.to_string(), field, "red")?;
            }
        }
        let (hits, next, count) = ranked(&db, &mut reader(&db), &q, &c, 10, None)?;
        assert_eq!(count, if owner_only { 1 } else { 2 });
        assert_eq!(hits.len(), count);
        assert_eq!(hits[0].task.as_deref().unwrap(), "A");
        assert!(next.is_none());
    }
    Ok(())
}

#[test]
fn shared_statistics_only_invalidate_a_changed_prefix() -> Result<()> {
    for mode in ["words", "ranked", "semantic"] {
        let (db, q, c) = scope(json!({"text":"red blue","mode":mode}))?;
        for (key, text) in [("1", "red"), ("2", "blue"), ("3", "other"), ("4", "other")] {
            insert(&db, "a", 1, key, "note", text)?;
        }
        let (first, next, _) = ranked(&db, &mut reader(&db), &q, &c, 1, None)?;
        assert_eq!(first[0].text, "red");
        let cursor = next.unwrap();
        insert(&db, "b", 1, "5", "note", "neutral")?;
        assert_eq!(
            ranked(&db, &mut reader(&db), &q, &cursor, 1, None)?.0[0].text,
            "blue"
        );
        insert(&db, "b", 1, "6", "note", "red")?;
        assert_eq!(
            ranked(&db, &mut reader(&db), &q, &c, 1, None)?.0[0].text,
            "blue"
        );
        assert!(
            ranked(&db, &mut reader(&db), &q, &cursor, 1, None)
                .err()
                .unwrap()
                .to_string()
                .contains("cursor_stale")
        );
    }
    Ok(())
}

#[test]
fn an_unseen_reordering_keeps_the_cursor_valid() -> Result<()> {
    let (db, q, c) = scope(json!({"text":"red blue"}))?;
    for (key, text) in [
        ("1", "red"),
        ("2", "blue"),
        ("3", "other"),
        ("4", "other"),
        ("5", "other"),
        ("6", "other"),
    ] {
        insert(&db, "a", 1, key, "note", text)?;
    }
    insert(&db, "a", 1, "7", "title", "red blue")?;
    let (_, next, _) = ranked(&db, &mut reader(&db), &q, &c, 1, None)?;
    let cursor = next.unwrap();
    assert_eq!(
        ranked(&db, &mut reader(&db), &q, &cursor, 2, None)?.0[0].text,
        "red"
    );
    insert(&db, "b", 1, "8", "note", "red")?;
    let (tail, _, _) = ranked(&db, &mut reader(&db), &q, &cursor, 2, None)?;
    assert_eq!(tail[0].text, "blue");
    assert_eq!(tail[1].text, "red");
    Ok(())
}

#[test]
fn tiers_precede_limits_and_keep_phrase_repetitions() -> Result<()> {
    let (db, q, c) = scope(json!({"text":"red red blue"}))?;
    for i in 0..130 {
        insert(&db, "a", 1, &i.to_string(), "note", "red red red")?;
    }
    insert(&db, "a", 1, "a", "note", "blue red")?;
    insert(&db, "a", 1, "b", "note", "red skip RED red blue")?;
    insert(&db, "a", 1, "c", "title", "red red blue")?;
    let (expected, _, count) = ranked(&db, &mut reader(&db), &q, &c, 200, None)?;
    assert_eq!(count, 133);
    assert_eq!(expected[0].field, "title");
    assert_eq!(expected[1].details.as_ref().unwrap().start_byte, 9);
    assert_eq!(expected[1].details.as_ref().unwrap().end_byte, 21);
    assert_eq!(expected[2].details.as_ref().unwrap().source_id, 131);
    let mut actual = Vec::new();
    let mut cursor = Some(c);
    while let Some(current) = cursor {
        let (page, next, _) = ranked(&db, &mut reader(&db), &q, &current, 9, None)?;
        assert!(
            !page.is_empty() && actual.len() + page.len() <= expected.len(),
            "ranked page {}",
            actual.len()
        );
        actual.extend(page);
        assert_eq!(actual, expected[..actual.len()]);
        cursor = next;
    }
    assert_eq!(actual, expected);
    Ok(())
}

#[test]
fn raw_pages_match_direct_scan() -> Result<()> {
    let text = "😀ππ\nx\nππ";
    for (mode, query) in [("exact", "ππ"), ("regex", "^|π*|$"), ("regex", "π\\nx")] {
        let (db, q, c) = scope(json!({"text":query,"mode":mode}))?;
        insert(&db, "a", 1, "first", "note", text)?;
        let mut cursor = Some(c);
        let mut spans = Vec::new();
        while let Some(current) = cursor {
            let (page, next) = exact(&db, &mut reader(&db), &q, &current, 1)?;
            assert!(
                !page.is_empty() && spans.len() < text.len() + 1,
                "{mode} {query}: {spans:?}"
            );
            for item in page {
                spans.push(
                    item.details.as_ref().unwrap().start_byte
                        ..item.details.as_ref().unwrap().end_byte,
                );
            }
            cursor = next;
        }
        assert_eq!(
            spans,
            Regex::new(query)?
                .find_iter(text)
                .map(|m| m.range())
                .collect::<Vec<_>>()
        );
    }
    Ok(())
}

#[test]
fn cursor_binds_every_position_field() -> Result<()> {
    for mode in ["exact", "regex", "words", "ranked", "semantic"] {
        let (db, q, c) = scope(json!({"mode":mode,"text":"red"}))?;
        for key in ["a", "b"] {
            insert(&db, "a", 1, key, "note", "red")?;
        }
        let mut next = match q.mode {
            SearchMode::Exact | SearchMode::Regex => exact(&db, &mut reader(&db), &q, &c, 1)?.1,
            _ => ranked(&db, &mut reader(&db), &q, &c, 1, None)?.1,
        }
        .unwrap();
        next.fingerprint = next.fingerprint(&q, &[]);
        let cursor = decode(&encode(&next)?)?;
        assert_eq!(cursor.fingerprint, cursor.fingerprint(&q, &[]));
        for changed in [
            Cursor {
                source: 10_000_000,
                ..cursor.clone()
            },
            Cursor {
                byte: 5,
                ..cursor.clone()
            },
            Cursor {
                offset: 100,
                ..cursor.clone()
            },
            Cursor {
                prefix: "changed".into(),
                ..cursor.clone()
            },
        ] {
            assert_ne!(
                changed.fingerprint,
                changed.fingerprint(&q, &[]),
                "accepted modified {mode} cursor"
            );
        }
    }
    Ok(())
}

#[test]
fn submicrosecond_bounds_respect_the_original_interval() -> Result<()> {
    let boundary = "1970-01-01T00:00:01.000000001Z";
    for (since, until, expected) in [
        (Some(boundary), None, 0),
        (None, Some(boundary), 1),
        (Some(boundary), Some("1970-01-01T00:00:01.000000002Z"), 0),
    ] {
        let (db, q, c) = scope(json!({"text":"red","mode":"exact","since":since,"until":until}))?;
        insert(&db, "a", 1, "row", "note", "red")?;
        assert_eq!(exact(&db, &mut reader(&db), &q, &c, 1)?.0.len(), expected);
    }
    Ok(())
}

#[test]
fn interleaved_passages_read_each_source_once_in_line_order() -> Result<()> {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let (db, q, c) = scope(json!({"mode":"words","text":"red"}))?;
    let first = "red one two three\nπ\n";
    insert(&db, "a", 1, "a", "description", &format!("{first}red"))?;
    insert(&db, "a", 2, "b", "log", "\nred one")?;
    db.execute("DELETE FROM passages WHERE source_id=1", [])?;
    for (start, passage) in [(0, first), (first.len(), "red")] {
        db.execute(
            "INSERT INTO passages(source_id,start_byte) VALUES(1,?)",
            [start],
        )?;
        db.execute(
            "INSERT INTO words(rowid,text) VALUES(last_insert_rowid(),?)",
            [passage],
        )?;
    }
    let reads = Arc::new(AtomicUsize::new(0));
    let count = reads.clone();
    db.create_scalar_function(
        "read_text",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_UTF8,
        move |args| {
            count.fetch_add(1, Ordering::Relaxed);
            args.get::<String>(0)
        },
    )?;
    db.execute_batch(include_str!("../semantic.sql"))?;
    db.execute_batch(
        "ALTER TABLE fixture RENAME TO originals;
        CREATE TEMP VIEW fixture AS SELECT project,key,field,read_text(body) AS body,owner FROM originals",
    )?;
    let (items, _, _) = ranked(&db, &mut reader(&db), &q, &c, 10, None)?;
    let locations = items
        .iter()
        .map(|item| (item.task.as_deref().unwrap(), item.line))
        .collect::<Vec<_>>();
    assert_eq!(locations, [("A", 3), ("B", 2), ("A", 1)]);
    assert!(items.iter().all(|hit| json!(hit)["ancestors"] == json!([])));
    assert_eq!(reads.load(Ordering::Relaxed), 2);
    Ok(())
}

#[test]
fn search_cursor_errors_and_unbounded_length() -> Result<()> {
    use crate::error::{ErrorCode, OriError};
    for token in ["!", "ew", &"A".repeat(131073)] {
        let e = OriError::classify(decode(token).err().unwrap());
        assert_eq!(e.code, ErrorCode::InvalidArgument);
        assert_eq!(e.message, "invalid search cursor");
    }
    let cursor = Cursor {
        fingerprint: String::new(),
        source: 1,
        byte: 0,
        offset: 0,
        prefix: "x".repeat(131073),
    };
    assert_eq!(decode(&encode(&cursor)?)?.prefix, cursor.prefix);
    Ok(())
}

#[test]
fn search_page_limits() -> Result<()> {
    let check = |limit: usize, context: usize| -> Result<usize> {
        let mut query: SearchQuery = serde_json::from_value(
            json!({"text":"abc","all":true,"limit":limit,"context":context}),
        )?;
        query.validate_and_take_limit()
    };
    for limit in [0, 101] {
        assert_eq!(
            check(limit, 0).unwrap_err().to_string(),
            "invalid_argument: limit must be 1–100"
        );
    }
    assert_eq!(check(100, 256)?, 100);
    assert_eq!(
        check(100, 257).unwrap_err().to_string(),
        "invalid_argument: context must be 0–256"
    );
    Ok(())
}

#[test]
fn tags_filter_by_intersection_and_invalidate_exact_versions() -> Result<()> {
    for bad in [json!([]), json!(["#bad"])] {
        assert!(scope(json!({"text":"blue","tag":bad})).is_err());
    }
    let (db, q, c) = scope(json!({"text":"blue","tag":[" RED ","red","pink"]}))?;
    db.execute_batch(
        "DELETE FROM query_versions;
        INSERT INTO search_owner_tags VALUES('a',1,'red'),('a',1,'pink'),('a',2,'red');",
    )?;
    let version = || {
        db.query_row(
            "SELECT exact FROM query_versions WHERE project='a'",
            [],
            |r| r.get::<_, i64>(0),
        )
    };
    assert_eq!(version()?, 3);
    db.execute_batch("DELETE FROM query_versions;DELETE FROM search_owner_tags WHERE owner=2;")?;
    assert_eq!(version()?, 1);
    db.execute_batch("INSERT INTO search_owner_tags VALUES('a',2,'red')")?;
    for (owner, key) in [(0, "project"), (1, "one"), (2, "two")] {
        insert(&db, "a", owner, key, "name", "blue")?;
    }
    let (hits, _, _) = ranked(&db, &mut reader(&db), &q, &c, 10, None)?;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].task.as_deref(), Some("A"));
    Ok(())
}
