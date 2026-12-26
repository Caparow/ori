use super::*;
use crate::search::{SearchOptions, conformance_tests::exercise, memory_tests::Memory};
use std::{fs, time::Duration};

#[test]
fn blocked_extraction_releases_source_on_store_drop() -> Result<()> {
    blocked_extraction(false, None)
}

#[test]
fn blocked_extraction_stops_polling_while_source_is_alive() -> Result<()> {
    blocked_extraction(true, None)
}

#[test]
fn blocked_extraction_cannot_publish_after_restart_or_mode_switch() -> Result<()> {
    use clap::Parser;
    for mode in ["off", "usearch"] {
        let cli = crate::Cli::try_parse_from(["ori", "serve", "--search-vectors", mode])?;
        let crate::Command::Serve {
            search: options, ..
        } = cli.command
        else {
            unreachable!()
        };
        blocked_extraction(true, Some(options))?;
    }
    Ok(())
}

fn blocked_extraction(keep_source: bool, restart: Option<SearchOptions>) -> Result<()> {
    use crate::search::{Batch, Change, Checkpoint, Live, Position, Record, Source, SourceReader};
    use std::{
        os::{fd::OwnedFd, unix::net::UnixStream},
        sync::mpsc,
    };

    struct Blocked {
        ledger: std::sync::Weak<Ledger>,
        opened: mpsc::Sender<UnixStream>,
        polls: mpsc::Sender<()>,
        regular: Option<std::path::PathBuf>,
        opened_once: std::sync::atomic::AtomicBool,
    }
    impl SearchSource for Blocked {
        fn listen(&self, _: std::sync::Weak<dyn crate::search::ChangeListener>) {}
        fn projects(&self) -> Result<Vec<String>> {
            self.polls.send(())?;
            Ok(vec!["project".into()])
        }
        fn collect(&self, _: &str, next: Checkpoint) -> Result<Batch> {
            Ok(Batch {
                next,
                target: 0,
                reset: false,
                done: true,
                changes: vec![Change {
                    family: "file".into(),
                    key: "key".into(),
                    entry: None,
                    sources: vec![Source {
                        disk: "blocked".into(),
                        state: "pending",
                        ..Source::default()
                    }],
                }],
            })
        }
        fn known(&self, project: &str) -> Result<()> {
            self.ledger.upgrade().unwrap().known(project)
        }
        fn resolve(&self, project: &str, task: &str) -> Result<i64> {
            self.ledger.upgrade().unwrap().resolve(project, task)
        }
        fn live(&self, project: &str, indexed: &Position) -> Result<Live> {
            self.ledger.upgrade().unwrap().live(project, indexed)
        }
    }
    impl SourceReader for Blocked {
        fn record(&self, _: &str, _: &Position, _: &str, _: &str) -> Result<Record> {
            Ok(Record {
                task: None,
                parts: [(
                    String::new(),
                    Source {
                        disk: "blocked".into(),
                        state: "pending",
                        ..Source::default()
                    },
                )]
                .into(),
            })
        }
        fn open(&self, _: &str, _: &str, _: &str) -> Result<fs::File> {
            let (mut reader, writer) = UnixStream::pair()?;
            if let Some(path) = &self.regular {
                let file = fs::File::open(path)?;
                // Pause the final identity check after a successful extraction.
                if self
                    .opened_once
                    .swap(true, std::sync::atomic::Ordering::SeqCst)
                {
                    self.opened.send(writer)?;
                    let mut byte = [0];
                    assert_eq!(std::io::Read::read(&mut reader, &mut byte)?, 0);
                }
                Ok(file)
            } else {
                self.opened.send(writer)?;
                Ok(OwnedFd::from(reader).into())
            }
        }
    }

    let tmp = tempfile::tempdir()?;
    let home = tmp.path().canonicalize()?.join("home");
    let ledger = Arc::new(Ledger::open(home.clone())?);
    let weak = Arc::downgrade(&ledger);
    let (opened, files) = mpsc::channel();
    let (polls, registry) = mpsc::channel();
    let regular = tmp.path().join("late.txt");
    fs::write(&regular, "late result".repeat(100_000))?;
    let source: Arc<dyn SearchSource> = Arc::new(Blocked {
        regular: restart.map(|_| regular),
        opened_once: std::sync::atomic::AtomicBool::new(false),
        ledger: weak.clone(),
        opened,
        polls,
    });
    let store = Store(Arc::new(Services {
        ledger,
        engine: SearchOptions::default().factory()(Arc::downgrade(&source), home.clone()),
    }));
    store.start_search()?;
    let timeout = Duration::from_secs(5);
    registry.recv_timeout(timeout)?;
    let writer = files.recv_timeout(timeout)?;
    drop(store);
    if let Some(options) = restart {
        let switched = options != SearchOptions::default();
        let previous = fs::read(home.join("search.meta"))?;
        let successor = Store::with_search(Ledger::open(home.clone())?, options.factory());
        successor.start_search()?;
        let marker = fs::read(home.join("search.meta"))?;
        assert_eq!(previous != marker, switched);
        let db = rusqlite::Connection::open(home.join("search/corpus.db"))?;
        let deadline = std::time::Instant::now() + timeout;
        let empty = || {
            db.query_row("SELECT NOT EXISTS(SELECT 1 FROM projects)", [], |r| {
                r.get::<_, bool>(0)
            })
        };
        let ready = || {
            db.query_row("SELECT EXISTS(SELECT 1 FROM embedding_model)", [], |r| {
                r.get::<_, bool>(0)
            })
        };
        while !empty()? || (switched && !ready()?) {
            assert!(
                std::time::Instant::now() < deadline,
                "successor did not finish initialization"
            );
            std::thread::yield_now();
        }
        let version = || db.query_row("PRAGMA data_version", [], |r| r.get::<_, i64>(0));
        let before = version()?;
        assert!(Arc::weak_count(&source) > 0);
        drop(writer);
        // Each extractor owns a weak reference until its result send has returned.
        let deadline = std::time::Instant::now() + timeout;
        while Arc::weak_count(&source) > 0 {
            assert!(
                std::time::Instant::now() < deadline,
                "old extraction did not finish"
            );
            std::thread::yield_now();
        }
        assert_eq!(before, version()?);
        assert_eq!(marker, fs::read(home.join("search.meta"))?);
        assert!(!home.join("search/semantic.usearch").exists());
        assert_eq!(fs::read_dir(home.join("search/text"))?.count(), 0);
        assert_eq!(
            db.query_row("SELECT count(*) FROM sources", [], |r| r.get::<_, i64>(0))?,
            0
        );
        return Ok(());
    }
    let held = keep_source.then_some(source);
    let poll = registry.recv_timeout(Duration::from_secs(2));
    let retained = weak.strong_count();
    drop(writer);
    if held.is_some() {
        assert_eq!(poll, Err(mpsc::RecvTimeoutError::Timeout));
    } else {
        assert_eq!(
            (poll, retained),
            (Err(mpsc::RecvTimeoutError::Disconnected), 0)
        );
    }
    Ok(())
}

#[tokio::test]
async fn production_search() -> Result<()> {
    run(true).await
}

#[tokio::test]
async fn memory_search() -> Result<()> {
    run(false).await
}

async fn run(production: bool) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let home = root.join("home");
    let corpus = home.join("search/corpus.db");
    let project = root.join("source");
    let dest = root.join("destination");
    fs::create_dir(&project)?;
    fs::create_dir(&dest)?;
    let project = project.to_str().unwrap();
    let ledger = Ledger::open(home)?;
    let mut memory = None;
    let store = if production {
        Store::with_search(ledger, SearchOptions::default().factory())
    } else {
        Store::with_search(ledger, |source, _| {
            let engine = Arc::new(Memory::new(source, project.into()));
            memory = Some(Arc::downgrade(&engine));
            engine
        })
    };
    let source = Arc::downgrade(&store.0.ledger);
    let engine = Arc::downgrade(&store.0.engine);
    exercise(
        &store,
        project,
        dest.to_str().unwrap(),
        || {
            if !production {
                return Ok(None);
            }
            let writer = rusqlite::Connection::open(&corpus)?;
            writer.execute_batch("BEGIN IMMEDIATE")?;
            Ok(Some(writer))
        },
        || {
            if let Some(index) = &memory {
                index.upgrade().unwrap().advance()?;
            }
            Ok(())
        },
    )
    .await?;
    drop(store);
    assert!(engine.upgrade().is_none());
    tokio::time::timeout(Duration::from_secs(5), async {
        while source.upgrade().is_some() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await?;
    assert_eq!(corpus.try_exists()?, production);
    Ok(())
}

#[test]
fn search_start_failure_reaches_store() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path().canonicalize()?.join("home");
    let store = Store::with_search(
        Ledger::open(home.clone())?,
        SearchOptions::default().factory(),
    );
    fs::write(home.join("search"), "occupied")?;
    let error = store.start_search().unwrap_err();
    assert_eq!(
        error.downcast_ref::<OriError>().unwrap().code,
        ErrorCode::Internal
    );
    Ok(())
}

#[test]
fn tags_search_fields_and_attached_files() -> Result<()> {
    use serde_json::json;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let store = Store::with_search(
        Ledger::open(root.join("home"))?,
        SearchOptions::default().factory(),
    );
    let ledger = &store.0.ledger;
    let path = root.join("project");
    fs::create_dir(&path)?;
    let project = ledger.register(path.to_str().unwrap())?;
    let author = json!({"kind":"owner"});
    let mut ids = vec![];
    for tags in [json!(["ocean", "blue"]), json!(["ocean"])] {
        ids.push(
            ledger.native_call(
                &project,
                "task_add",
                &json!({"title":"Tagged","type":"task","author":author,"tags":tags}),
            )?["id"]
                .clone(),
        );
    }
    for task in [json!([]), ids[0].clone(), ids[1].clone()] {
        ledger.native_call(&project,"artifact_link",&json!({"task":task,"author":author,"name":"sample","location":"https://example.invalid/sample"}))?;
    }
    store.start_search()?;
    let query =
        |args: serde_json::Value| store.0.engine.query(serde_json::from_value(args).unwrap());
    let ready = |args: serde_json::Value| -> Result<_> {
        let start = std::time::Instant::now();
        loop {
            let result = query(args.clone())?;
            if !result.partial {
                return Ok(result);
            }
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    for mode in ["ranked", "words", "exact", "regex"] {
        let page = ready(
            json!({"project":project,"mode":mode,"field":["tag"],"text":"blue","verbose":true}),
        )?;
        assert_eq!(page.items.len(), 1, "{mode}");
        let hit = &page.items[0];
        assert_eq!(hit.field, "tag");
        assert_eq!(hit.text, "#blue #ocean");
        assert_eq!(hit.details.as_ref().unwrap().source_label, "Tags");
    }
    let mut args = json!({"project":project,"mode":"exact","field":["name"],"text":"sample","tag":["BLUE","blue","ocean"]});
    let files = ready(args.clone())?;
    assert_eq!(files.items.len(), 1);
    assert_eq!(files.items[0].task.as_deref(), ids[0].as_str());
    args["tag"] = json!(["ocean"]);
    args["limit"] = json!(1);
    let first = ready(args.clone())?;
    let cursor = first.next_cursor.unwrap();
    ledger.native_call(
        &project,
        "task_update",
        &json!({"author":author,"task":ids[0],"tags":[]}),
    )?;
    assert!(ready(args.clone())?.next_cursor.is_none());
    args["cursor"] = json!(cursor);
    assert_eq!(query(args).err().unwrap().code, ErrorCode::CursorStale);
    Ok(())
}

#[test]
fn tag_search_uses_last_actual_editor_and_time() -> Result<()> {
    use serde_json::json;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let store = Store::with_search(
        Ledger::open(root.join("home"))?,
        SearchOptions::default().factory(),
    );
    let ledger = &store.0.ledger;
    let path = root.join("project");
    fs::create_dir(&path)?;
    let project = ledger.register(path.to_str().unwrap())?;
    let owner = json!({"kind":"owner"});
    let task = ledger.native_call(
        &project,
        "task_add",
        &json!({"type":"task","title":"Example","author":owner,"tags":["blue"]}),
    )?["id"]
        .clone();
    let editor = json!({"kind":"agent","agent":"editor","session":"session-two"});
    ledger.native_call(
        &project,
        "task_update",
        &json!({"task":task,"author":editor,"add_tags":["ocean"]}),
    )?;
    ledger.native_call(
        &project,
        "task_update",
        &json!({"task":task,"author":owner,"title":"Revised","tags":["blue","ocean"]}),
    )?;
    let db = rusqlite::Connection::open(path.join(".ori/ledger.db"))?;
    db.execute_batch(
        "UPDATE work_events SET event=json_set(event,'$.recorded_at',CASE
        WHEN json_extract(event,'$.type')='created' THEN '2026-01-01T00:00:00Z'
        WHEN json_extract(event,'$.tags_added') IS NOT NULL THEN '2026-02-01T00:00:00Z'
        ELSE '2026-03-01T00:00:00Z' END)",
    )?;
    drop(db);
    store.start_search()?;
    let query = |filters: Value| -> Result<_> {
        let mut args = json!({"project":project,"mode":"exact","field":["tag"],"text":"ocean"});
        args.as_object_mut()
            .unwrap()
            .extend(filters.as_object().unwrap().clone());
        let start = std::time::Instant::now();
        loop {
            let page = store
                .0
                .engine
                .query(serde_json::from_value(args.clone())?)?;
            if !page.partial {
                return Ok(page.items.len());
            }
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    assert_eq!(
        query(
            json!({"agent":["editor"],"session":["session-two"],"since":"2026-02-01T00:00:00Z"})
        )?,
        1
    );
    for filter in [
        json!({"session":["wrong"]}),
        json!({"agent":["another"]}),
        json!({"since":"2026-02-02T00:00:00Z"}),
    ] {
        assert_eq!(query(filter)?, 0);
    }
    Ok(())
}
