use crate::{
    error::{ErrorCode, OriError},
    store::Store,
};
use anyhow::Result;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

async fn call(store: &Store, name: &str, args: Value) -> Result<Value, OriError> {
    store.call(name, args.as_object().unwrap().clone()).await
}

async fn ready(store: &Store, query: &Value) -> Result<Value> {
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
    let query =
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
    let mut updated = query.clone();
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
