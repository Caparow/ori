use super::*;
use crate::{ledger::Ledger, store::Store};
use serde_json::json;
use std::{
    fs,
    sync::mpsc,
    time::{Duration, Instant},
};

#[derive(PartialEq)]
pub(super) enum Step {
    Rename,
    Commit,
}

pub(super) struct Pause {
    step: Step,
    reached: mpsc::Sender<()>,
    resume: mpsc::Receiver<()>,
}

pub(super) fn wait(engine: &semantic::Engine, step: Step) {
    let mut pause = engine.pause.lock().unwrap();
    if let Some(pause) = pause.take_if(|p| p.step == step) {
        pause.reached.send(()).unwrap();
        pause.resume.recv_timeout(Duration::from_secs(10)).unwrap();
    }
}

#[tokio::test]
async fn graph_publication_holds_daemon_lock_through_shutdown_and_start_failure() -> Result<()> {
    for (step, failed, next_mode) in [
        (Step::Rename, false, Vectors::Usearch),
        (Step::Commit, false, Vectors::Off),
        (Step::Rename, true, Vectors::Off),
        (Step::Commit, true, Vectors::Usearch),
    ] {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let home = root.join("home");
        let project = root.join("project");
        fs::create_dir(&project)?;
        let options = SearchOptions {
            vectors: Vectors::Usearch,
            ..Default::default()
        };
        let mut weak = Weak::new();
        let store = Store::with_search(Ledger::open(home.clone())?, |source, home| {
            let engine = create(source, home, options);
            weak = Arc::downgrade(&engine);
            engine
        });
        store.start_search()?;
        let (reached, paused) = mpsc::channel();
        let (resume, receive) = mpsc::channel();
        let engine = weak.upgrade().unwrap();
        let running = engine.running()?;
        *running.semantic.as_ref().unwrap().pause.lock().unwrap() = Some(Pause {
            step,
            reached,
            resume: receive,
        });
        drop(engine);
        for (operation, args) in [
            ("project_add", json!({"project":project})),
            (
                "task_add",
                json!({"project":project,"type":"task","title":"Graph test","author":{"kind":"owner"}}),
            ),
        ] {
            store
                .call(operation, args.as_object().unwrap().clone())
                .await?;
        }
        paused.recv_timeout(Duration::from_secs(20))?;
        let marker = fs::read(home.join("search.meta"))?;
        let shutdown = thread::spawn(move || -> Result<()> {
            if failed {
                anyhow::bail!("injected startup failure after writers start");
            }
            drop(store);
            Ok(())
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        while weak.strong_count() > 0 && Instant::now() < deadline {
            thread::yield_now();
        }
        assert_eq!(weak.strong_count(), 0);
        assert!(Ledger::open(home.clone()).is_err());
        assert!(!shutdown.is_finished());
        resume.send(())?;
        assert_eq!(shutdown.join().unwrap().is_err(), failed);
        let graph = home.join("search/semantic.usearch");
        assert!(graph.exists());
        let successor = Store::with_search(
            Ledger::open(home.clone())?,
            SearchOptions {
                vectors: next_mode,
                ..options
            }
            .factory(),
        );
        successor.start_search()?;
        assert_eq!(graph.exists(), next_mode == Vectors::Usearch);
        assert_eq!(
            marker == fs::read(home.join("search.meta"))?,
            next_mode == Vectors::Usearch
        );
        drop(successor);
    }
    Ok(())
}

#[tokio::test]
async fn search_read_byte_limit() -> Result<()> {
    use crate::search::conformance_tests::ready;

    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let project = root.join("project");
    fs::create_dir(&project)?;
    let ledger = Ledger::open(root.join("home"))?;
    let project = ledger.register(project.to_str().unwrap())?;
    ledger.native_call(
        &project,
        "task_add",
        &json!({"type":"task","title":"Marker","author":{"kind":"owner"}}),
    )?;
    let mut weak = Weak::new();
    let store = Store::with_search(ledger, |source, home| {
        let engine = create(source, home, Default::default());
        weak = Arc::downgrade(&engine);
        engine
    });
    store.start_search()?;
    let query = json!({"project":project,"text":"Marker","mode":"exact","field":["title"]});
    let page = ready(&store, &query).await?;
    let engine = weak.upgrade().unwrap();
    let read = |limit| {
        engine.source_read(SourceRequest {
            project: project.clone(),
            hit: page["items"][0]["hit"].as_str().unwrap().into(),
            offset: None,
            limit: Some(limit),
        })
    };
    assert_eq!(read(65_536)?.text, "Marker");
    assert_eq!(
        read(65_537).err().unwrap().to_string(),
        "invalid_argument: invalid byte limit (1–65536)"
    );
    Ok(())
}
