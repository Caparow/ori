use crate::{
    error::{ErrorCode, OriError},
    store::Store,
};
use anyhow::Result;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

#[test]
fn published_search_modes_round_trip() {
    assert_eq!(crate::vocabulary::SEARCH_MODES.len(), 5);
    for mode in crate::vocabulary::SEARCH_MODES {
        let wire = serde_json::json!(mode);
        let parsed: super::SearchMode = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(parsed).unwrap(), wire);
    }
}

async fn call(store: &Store, name: &str, args: Value) -> Result<Value, OriError> {
    store.call(name, args.as_object().unwrap().clone()).await
}

pub(super) async fn ready(store: &Store, query: &Value) -> Result<Value> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let page = call(store, "search_query", query.clone()).await?;
        if page["partial"] == false {
            return Ok(page);
        }
        assert!(Instant::now() < deadline, "index did not catch up: {page}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn verbose_hits_with_pinned_evidence_keep_task_ancestry() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let project = root.join("project");
    std::fs::create_dir(&project)?;
    let store = Store::with_search(
        crate::ledger::Ledger::open(root.join("home"))?,
        |source, home| super::sqlite::create(source, home, Default::default()),
    );
    call(&store, "project_add", json!({"project":project})).await?;
    let author = json!({"kind":"owner"});
    let parent = call(
        &store,
        "task_add",
        json!({"project":project,"type":"task","title":"Parent","author":author}),
    )
    .await?;
    let task = call(
        &store,
        "task_add",
        json!({"project":project,"type":"defect","parent":parent["id"],"title":"Child","author":author}),
    )
    .await?;
    for (name, mut args) in [
        (
            "artifact_link",
            json!({"task":parent["id"],"name":"proof","location":"https://example.org/proof"}),
        ),
        (
            "task_log",
            json!({"task":parent["id"],"text":"Verified","artifact":"proof"}),
        ),
        (
            "task_update",
            json!({"task":task["id"],"evidence":"Original","artifact":"proof","artifact_owner":parent["id"]}),
        ),
        (
            "task_update",
            json!({"task":task["id"],"evidence":"Revised"}),
        ),
    ] {
        args["project"] = json!(project);
        args["author"] = author.clone();
        call(&store, name, args).await?;
    }
    store.start_search()?;
    for (field, text) in [
        ("location", "proof"),
        ("log", "Verified"),
        ("evidence", "Original"),
    ] {
        let page = ready(
            &store,
            &json!({"project":project,"text":text,"mode":"exact","field":[field],"verbose":true}),
        )
        .await?;
        let hit = &page["items"][0];
        let owner = if field == "evidence" { &task } else { &parent };
        assert_eq!(hit["task"], owner["id"], "{page}");
        assert_eq!(hit["artifact"], "proof");
        if field == "location" {
            assert!(hit.get("ancestors").is_none());
            assert!(hit.get("ancestors_omitted").is_none());
        } else {
            let ancestors = if field == "log" {
                json!([])
            } else {
                json!([{"id":parent["id"],"title":"Parent"}])
            };
            assert_eq!(hit["ancestors"], ancestors);
            assert_eq!(hit["ancestors_omitted"], 0);
        }
    }
    Ok(())
}

#[tokio::test]
async fn search_rows_carry_the_state_and_wait_key_of_their_flow() -> Result<()> {
    check_flow_hits(false).await
}

#[tokio::test]
async fn memory_search_rows_carry_the_state_and_wait_key_of_their_flow() -> Result<()> {
    check_flow_hits(true).await
}

async fn check_flow_hits(memory: bool) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let project = root.join("project");
    std::fs::create_dir(&project)?;
    let store = Store::with_search(
        crate::ledger::Ledger::open(root.join("home"))?,
        |source, home| {
            if memory {
                std::sync::Arc::new(super::memory_tests::Memory::new(
                    source,
                    project.to_str().unwrap().into(),
                ))
            } else {
                super::sqlite::create(source, home, Default::default())
            }
        },
    );
    call(&store, "project_add", json!({"project":project})).await?;
    let author = json!({"kind":"owner"});
    for title in ["Marker running", "Marker plain"] {
        let task = call(
            &store,
            "task_add",
            json!({"project":project,"type":"task","title":title,"author":author}),
        )
        .await?;
        if title == "Marker running" {
            call(
                &store,
                "flow_start",
                json!({"project":project,"task":task["id"],"author":author}),
            )
            .await?;
        }
        call(
            &store,
            "task_note",
            json!({"project":project,"task":task["id"],"text":format!("Note {title}"),"author":author}),
        )
        .await?;
    }
    let task = call(
        &store,
        "task_add",
        json!({"project":project,"type":"task","title":"Waiting","author":author}),
    )
    .await?;
    for (name, mut args) in [
        ("task_log", json!({"text":"Log probe"})),
        ("flow_start", json!({})),
        ("flow_await", json!({"reason":"Reply","wait_key":"reply"})),
    ] {
        if memory && name == "task_log" {
            continue;
        }
        args["project"] = json!(project);
        args["task"] = task["id"].clone();
        args["author"] = author.clone();
        call(&store, name, args).await?;
    }
    store.start_search()?;
    for (field, text) in [("note", "Note Marker"), ("title", "Marker")] {
        let page = ready(
            &store,
            &json!({"project":project,"text":text,"mode":"exact","field":[field],"limit":10}),
        )
        .await?;
        let hits = page["items"].as_array().unwrap();
        assert_eq!(hits.len(), 2, "{page}");
        for (suffix, state) in [("running", json!("running")), ("plain", Value::Null)] {
            let expected = format!("{text} {suffix}");
            let hit = hits
                .iter()
                .find(|h| h["text"] == expected)
                .unwrap_or_else(|| panic!("{page}"));
            assert_eq!(hit.get("flow_state"), Some(&state), "{hit}");
            assert_eq!(hit.get("wait_key"), Some(&Value::Null), "{hit}");
        }
    }
    let waiting = ready(
        &store,
        &json!({"project":project,"text":"Waiting","mode":"exact","field":["title"],"limit":10}),
    )
    .await?;
    let hits = waiting["items"].as_array().unwrap();
    assert_eq!(hits.len(), 1, "{waiting}");
    assert_eq!(hits[0]["task"], task["id"], "{waiting}");
    assert_eq!(hits[0]["flow_state"], "waiting", "{waiting}");
    assert_eq!(hits[0]["wait_key"], "reply", "{waiting}");
    if !memory {
        let page = ready(
            &store,
            &json!({"project":project,"text":"Log probe","mode":"exact","field":["log"]}),
        )
        .await?;
        let hit = &page["items"][0];
        assert_eq!(hit["flow_state"], "waiting", "{page}");
        assert_eq!(hit["wait_key"], "reply", "{page}");
    }
    Ok(())
}

pub(crate) async fn exercise<G>(
    store: &Store,
    project: &str,
    destination: &str,
    stall: impl Fn() -> Result<G>,
    advance: impl Fn() -> Result<()>,
) -> Result<()> {
    for path in [project, destination] {
        call(store, "project_add", json!({"project":path})).await?;
    }
    let mut tasks = Vec::new();
    for suffix in ["one", "two"] {
        let task=call(store,"task_add",json!({"project":project,"type":"task",
            "title":format!("Marker title {suffix}"),"desc":format!("Marker π {suffix}"),"author":{"kind":"owner"}})).await?;
        tasks.push(task["id"].clone());
    }
    store.start_search()?;
    let clone = store.clone();
    let mut query =
        json!({"project":project,"text":"Marker","mode":"exact","field":["description"],"limit":1});
    let first = ready(&clone, &query).await?;
    assert_eq!(first["items"].as_array().unwrap().len(), 1);
    assert!(first["next_cursor"].is_string());
    let mut continuation = query.clone();
    continuation["cursor"] = first["next_cursor"].clone();
    let second = call(store, "search_query", continuation.clone()).await?;
    assert_eq!(second["items"].as_array().unwrap().len(), 1);
    assert_eq!(second["next_cursor"], Value::Null);
    let a = &first["items"][0];
    let b = &second["items"][0];
    for hit in [a, b] {
        assert_eq!(hit["field"], "description");
        assert!(tasks.contains(&hit["task"]));
    }
    assert_ne!(a["task"], b["task"]);
    let read = |hit: &Value| json!({"project":project,"hit":hit["hit"],"offset":7,"limit":2});
    let page = call(&clone, "search_read", read(a)).await?;
    assert_eq!(page["task_id"], a["task"]);
    assert_eq!(page["text"], "π");
    assert_eq!(page["next_offset"], 9);

    let guard = stall()?;
    call(
        store,
        "task_update",
        json!({"project":project,"task":a["task"],"desc":"Updated body","author":{"kind":"owner"}}),
    )
    .await?;
    let lag = call(store, "search_query", query.clone()).await?;
    assert_eq!(lag["partial"], true);
    assert_eq!(lag["coverage"][0]["partial"], true);
    assert_eq!(
        call(store, "search_read", read(a)).await.unwrap_err().code,
        ErrorCode::Conflict
    );
    assert_eq!(
        call(store, "search_read", read(b)).await?["task_id"],
        b["task"]
    );
    drop(guard);
    advance()?;
    let mut updated = query.clone();
    query["history"] = json!(false);
    let remaining = ready(store, &query).await?;
    assert_eq!(remaining["items"][0]["task"], b["task"]);
    assert_eq!(remaining["next_cursor"], Value::Null);
    assert_eq!(
        call(store, "search_query", continuation)
            .await
            .unwrap_err()
            .code,
        ErrorCode::CursorStale
    );
    updated["text"] = json!("Updated");
    assert_eq!(ready(store, &updated).await?["items"][0]["task"], a["task"]);
    assert!(matches!(
        call(store, "search_read", read(a)).await.unwrap_err().code,
        ErrorCode::Conflict | ErrorCode::NotFound
    ));

    let guard = stall()?;
    call(
        store,
        "task_move",
        json!({"project":project,"task":b["task"],"to_project":destination,"root":true,"author":{"kind":"owner"}}),
    )
    .await?;
    assert_eq!(
        call(store, "search_read", read(b)).await.unwrap_err().code,
        ErrorCode::NotFound
    );
    drop(guard);
    advance()?;
    assert_eq!(ready(store, &query).await?["items"], json!([]));
    assert_eq!(
        call(store, "search_read", read(b)).await.unwrap_err().code,
        ErrorCode::NotFound
    );
    Ok(())
}
