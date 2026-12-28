use super::*;
use crate::{
    error::{ErrorCode, OriError},
    search::{conformance_tests::ready, sqlite::connection},
    store::Store,
};
use serde_json::{Value, json};
use std::{fs, path::Path};

struct Project {
    store: Store,
    path: String,
}

impl Project {
    async fn call(&self, tool: &str, mut args: Value) -> Result<Value, OriError> {
        args["project"] = json!(self.path);
        if !matches!(tool, "search_read" | "task_show") {
            args["author"] = json!({"kind":"owner"});
        }
        self.store
            .call(tool, args.as_object().unwrap().clone())
            .await
    }

    async fn branch(&self, suffix: char) -> Result<Value> {
        let task = self
            .call(
                "task_add",
                json!({"type":"task","title":"InitialTitle","desc":"BodyMarker"}),
            )
            .await?;
        let id = &task["id"];
        self.call("task_update", json!({"task":id,"title":"RevisedTitle"}))
            .await?;
        self.call(
            "task_update",
            json!({"task":id,"status":"blocked","reason":"BlockReason"}),
        )
        .await?;
        self.call(
            "task_update",
            json!({"task":id,"status":"paused","reason":"Suspended"}),
        )
        .await?;
        self.call("task_note", json!({"task":id,"text":"NoteMarker"}))
            .await?;
        let child = self
            .call(
                "task_add",
                json!({"type":"sub_task","title":"Child","parent":id}),
            )
            .await?;
        self.call(
            "task_link",
            json!({"task":id,"targets":[child["id"]],"relation":"relate"}),
        )
        .await?;
        let padding = "x".repeat(17_000);
        for text in [
            "ShortMarker".to_owned(),
            format!("LargeMarker {padding}"),
            format!("TailMarker {padding}{suffix}"),
        ] {
            self.call("task_log", json!({"task":id,"text":text}))
                .await?;
        }
        Ok(self.call("task_show", json!({"task":id})).await?)
    }

    async fn hit(&self, task: &Value, field: &str, text: &str) -> Result<Value> {
        let query =
            json!({"project":self.path,"mode":"exact","text":text,"field":[field],"verbose":true});
        let page = ready(&self.store, &query).await?;
        let mut matches = page["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|hit| hit["task"] == *task);
        let hit = matches
            .next()
            .unwrap_or_else(|| panic!("missing {field} hit for {task}: {page}"));
        assert!(matches.next().is_none(), "{page}");
        let live = self.read(hit).await?;
        assert_eq!(&live["task_id"], task);
        assert_eq!(live["source_id"], hit["source_id"]);
        assert_eq!(live["revision"], hit["revision"]);
        assert_eq!(live["digest"], hit["digest"]);
        Ok(hit.clone())
    }

    async fn read(&self, hit: &Value) -> Result<Value, OriError> {
        self.call(
            "search_read",
            json!({"hit":hit["hit"],"offset":0,"limit":64}),
        )
        .await
    }
}

fn legacy_token(folder: &Path, hit: &Value) -> Result<Value> {
    let (generation, encoded) = hit["hit"].as_str().unwrap().split_once('.').unwrap();
    let pin = Pin::decode(encoded)?;
    let indexed = Indexed::load(&connection::reader(folder)?, pin.source)?;
    let legacy = pin.encode(&PinSource {
        project: &indexed.project,
        task: None,
        epoch: &indexed.position.epoch,
        part: &indexed.identity.part,
        revision: &indexed.identity.revision,
        digest: &indexed.identity.digest,
        fingerprint: &indexed.fingerprint,
    });
    Ok(json!({"hit":format!("{generation}.{legacy}")}))
}

#[tokio::test]
async fn moving_a_task_does_not_redirect_old_hits() -> Result<()> {
    check_reused_owner("task_move").await
}

#[tokio::test]
async fn deleting_a_task_does_not_redirect_old_hits() -> Result<()> {
    check_reused_owner("task_delete").await
}

async fn check_reused_owner(operation: &str) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let home = root.join("home");
    let search = home.join("search");
    let destination = root.join("destination");
    let path = root.join("source");
    let store = Store::for_test(home.clone())?;
    for dir in [&path, &destination] {
        fs::create_dir(dir)?;
        store
            .call(
                "project_add",
                json!({"project":dir}).as_object().unwrap().clone(),
            )
            .await?;
    }
    let mut p = Project {
        store,
        path: path.to_str().unwrap().into(),
    };
    let other = p
        .call("task_add", json!({"type":"task","title":"Unaffected"}))
        .await?;
    p.call(
        "artifact_link",
        json!({"name":"ProjectLink","location":"https://example.org/ProjectUrl"}),
    )
    .await?;
    let first = p.branch('a').await?;
    p.store.start_search()?;
    let project_hit = p.hit(&Value::Null, "location", "ProjectUrl").await?;
    let unaffected = p.hit(&other["id"], "title", "Unaffected").await?;
    let legacy_project = legacy_token(&search, &project_hit)?;
    assert_eq!(legacy_project["hit"], project_hit["hit"]);
    let legacy_task = legacy_token(&search, &unaffected)?;
    assert_eq!(
        p.read(&legacy_task).await.unwrap_err().code,
        ErrorCode::Conflict
    );

    let mut cases = Vec::new();
    for (field, text) in [
        ("log", "ShortMarker"),
        ("log", "LargeMarker"),
        ("log", "TailMarker"),
        ("title", "InitialTitle"),
        ("status", "blocked"),
        ("previous_status", "blocked"),
        ("status_description", "BlockReason"),
        ("status", "paused"),
        ("relation", "relate"),
        ("note", "NoteMarker"),
        ("title", "RevisedTitle"),
        ("description", "BodyMarker"),
    ] {
        cases.push((field, text, p.hit(&first["id"], field, text).await?));
    }
    let guard = connection::writer(&search)?;
    guard.execute_batch("BEGIN IMMEDIATE")?;
    let args = if operation == "task_move" {
        json!({"task":first["id"],"to_project":destination,"root":true,"request_key":"move"})
    } else {
        json!({"items":[{"task":first["id"],"if_revision":first["revision"]}],"recursive":true})
    };
    let receipt = p.call(operation, args.clone()).await?;
    let replacement = p.branch('b').await?;
    assert_ne!(first["id"], replacement["id"]);
    if operation == "task_move" {
        assert_eq!(p.call(operation, args).await?, receipt);
    }
    for (_, text, hit) in &cases {
        assert_eq!(
            p.read(hit).await.unwrap_err().code,
            ErrorCode::Conflict,
            "before indexing {text}"
        );
    }
    assert_eq!(p.read(&unaffected).await?["task_id"], other["id"]);
    drop(guard);
    for (field, text, old) in &cases {
        let fresh = p.hit(&replacement["id"], field, text).await?;
        assert_eq!(
            fresh["source_key"], old["source_key"],
            "private identity changed for {text}"
        );
        assert_ne!(old["hit"], fresh["hit"]);
        let original = old["source_id"].as_i64().unwrap();
        let current = fresh["source_id"].as_i64().unwrap();
        let expected = if original == current {
            ErrorCode::Conflict
        } else {
            ErrorCode::NotFound
        };
        assert_eq!(
            p.read(old).await.unwrap_err().code,
            expected,
            "after indexing {text}, source {original} to {current}"
        );
    }
    let marker = fs::read(home.join("search.meta"))?;
    drop(p.store);
    p.store = Store::for_test(home.clone())?;
    p.store.start_search()?;
    assert_eq!(fs::read(home.join("search.meta"))?, marker);
    assert_eq!(p.read(&unaffected).await?["task_id"], other["id"]);
    assert!(p.read(&legacy_project).await?["task_id"].is_null());
    Ok(())
}
