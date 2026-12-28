use super::super::{cache, create, updates::MAX_NOTICES};
use super::*;
use crate::search::{Checkpoint, Position, SearchOptions};
use crate::{ledger::Ledger, search::ChangeListener};
use serde_json::json;
use std::sync::{Mutex, Weak};

#[test]
fn commits_wake_the_indexer_and_notices_are_bounded() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let project = root.join("project");
    fs::create_dir(&project)?;
    let ledger = Ledger::open(root.join("home"))?;
    let (updates, wake) = Updates::new();
    let updates = Arc::new(updates);
    let listener: Arc<dyn ChangeListener> = updates.clone();
    ledger.listen(Arc::downgrade(&listener));
    let name = ledger.register(project.to_str().unwrap())?;
    wake.try_recv()?;
    assert!(updates.notices.lock().unwrap().projects.remove(&name));
    ledger.native_call(
        &name,
        "task_add",
        &json!({"type":"task","title":"Wake","author":{"kind":"owner"}}),
    )?;
    wake.try_recv()?;
    assert!(updates.notices.lock().unwrap().projects.remove(&name));
    ledger.unregister(&name)?;
    wake.try_recv()?;
    assert!(updates.notices.lock().unwrap().registry);
    for i in 0..2 * MAX_NOTICES {
        updates.changed(&i.to_string());
        updates.recheck(i as i64);
    }
    wake.try_recv()?;
    assert_eq!(wake.try_recv(), Err(mpsc::TryRecvError::Empty));
    let pending = updates.notices.lock().unwrap();
    assert_eq!(pending.projects.len(), MAX_NOTICES);
    assert_eq!(pending.files.len(), MAX_NOTICES);
    Ok(())
}

#[test]
fn pending_links_and_managed_objects_progress_independently() -> Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(include_str!("schema.sql"))?;
    db.execute("INSERT INTO projects(project) VALUES('p')", [])?;
    let insert = |key: usize, state: &str, expected: &str| {
        db.execute(
        "INSERT INTO sources(project,family,source_key,part,owner,kind,revision,state,disk_path,expected_hash)
         VALUES('p','artifact',?1,'file',1,'file','1',?2,'path',?3)",
        params![key,state,expected])
    };
    insert(1, "pending", "")?;
    insert(2, "ready", "")?;
    for id in 3..=3 + MANAGED_CHECKS {
        insert(id, "ready", "managed")?;
    }
    let mut state = Project::new();
    state.available = true;
    let before = db.total_changes();
    let observed = Instant::now();
    let mut deadline = observed + RECONCILE;
    let mut busy = HashSet::new();
    assert_eq!(
        state.next_file(&db, "p", &busy, &mut deadline, observed)?,
        Some(1)
    );
    busy.insert(1);
    assert_eq!(
        state.next_file(&db, "p", &busy, &mut deadline, observed)?,
        Some(2)
    );
    for id in 3..3 + MANAGED_CHECKS {
        assert_eq!(
            state.next_file(&db, "p", &busy, &mut deadline, observed)?,
            Some(id as i64)
        );
    }
    assert_eq!(
        state.next_file(&db, "p", &busy, &mut deadline, observed)?,
        None
    );
    assert!(deadline > observed);
    assert_eq!(deadline, observed + LINK_CHECK);
    assert_eq!(state.objects.at, observed + RECONCILE);
    let observed = deadline;
    assert_eq!(
        state.next_file(&db, "p", &busy, &mut deadline, observed)?,
        Some(2)
    );
    let observed = state.objects.at;
    assert_eq!(
        state.next_file(&db, "p", &busy, &mut deadline, observed)?,
        Some((3 + MANAGED_CHECKS) as i64)
    );
    assert_eq!(db.total_changes(), before);
    Ok(())
}

#[test]
fn retirement_drains_more_than_one_batch_before_reconciliation() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path().canonicalize()?;
    let source: Arc<dyn SearchSource> = Arc::new(Ledger::open(home.clone())?);
    let options = SearchOptions::default();
    let (db, _) = cache::prepare(&home.join("search"), options)?;
    let seed = || -> Result<()> {
        for id in 0..=BATCH {
            db.execute(
                "INSERT INTO retired_spools VALUES(?)",
                [format!("{id:064x}.txt")],
            )?;
        }
        Ok(())
    };
    seed()?;
    let observed = Instant::now();
    let text = home.join("search/text");
    assert_eq!(retire_batch(&db, &text, observed)?, observed);
    assert_eq!(
        db.query_row("SELECT count(*) FROM retired_spools", [], |r| r
            .get::<_, i64>(0))?,
        1
    );
    assert_eq!(retire_batch(&db, &text, observed)?, observed + RECONCILE);
    assert_eq!(
        db.query_row("SELECT count(*) FROM retired_spools", [], |r| r
            .get::<_, i64>(0))?,
        0
    );
    seed()?;
    let engine = create(Arc::downgrade(&source), home, options);
    engine.start_workers()?;
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let left: usize = db.query_row("SELECT count(*) FROM retired_spools", [], |r| r.get(0))?;
        if left == 0 {
            break;
        }
        assert!(Instant::now() < deadline, "{left} snapshots still queued");
        thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

#[test]
fn recheck_during_managed_inspection_runs_after_the_worker_finishes() -> Result<()> {
    use crate::search::{Batch, Live, Record, Source, SourceReader};
    struct Blocked {
        object: Source,
        collected: mpsc::Sender<()>,
        opened: mpsc::Sender<()>,
        resume: Mutex<mpsc::Receiver<()>>,
    }
    impl SourceReader for Blocked {
        fn record(&self, _: &str, _: &Position, _: &str, _: &str) -> Result<Record> {
            Ok(Record {
                task: None,
                parts: [("file".into(), self.object.clone())].into(),
            })
        }
        fn open(&self, _: &str, path: &str, _: &str) -> Result<fs::File> {
            self.opened.send(())?;
            self.resume
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(5))?;
            Ok(fs::File::open(path)?)
        }
    }
    impl SearchSource for Blocked {
        fn listen(&self, _: Weak<dyn ChangeListener>) {}
        fn projects(&self) -> Result<Vec<String>> {
            Ok(vec!["p".into()])
        }
        fn known(&self, _: &str) -> Result<()> {
            unreachable!()
        }
        fn resolve(&self, _: &str, _: &str) -> Result<i64> {
            unreachable!()
        }
        fn live(&self, _: &str, _: &Position) -> Result<Live> {
            unreachable!()
        }
        fn collect(&self, _: &str, next: Checkpoint) -> Result<Batch> {
            self.collected.send(())?;
            Ok(Batch {
                next,
                changes: vec![],
                reset: false,
                done: true,
                target: 0,
            })
        }
    }
    let tmp = tempfile::tempdir()?;
    let home = tmp.path().canonicalize()?;
    let path = home.join("object.txt");
    fs::write(&path, "ready")?;
    let stamp = reader::stamp(&path.metadata()?);
    let options = SearchOptions::default();
    let (db, _) = cache::prepare(&home.join("search"), options)?;
    let object = Source {
        part: "file".into(),
        disk: path.to_str().unwrap().into(),
        expected_hash: crate::records::digest("ready"),
        ..Default::default()
    };
    db.execute(
        "INSERT INTO projects(project,state) VALUES('p','ready')",
        [],
    )?;
    db.execute("INSERT INTO sources(id,project,family,source_key,part,owner,kind,revision,state,disk_path,expected_hash,digest,fingerprint,byte_len)
        VALUES(1,'p','artifact','1','file',0,'file','','ready',?1,?2,?2,?3,5)",params![object.disk,object.expected_hash,stamp])?;
    let (collected, events) = mpsc::channel();
    let (opened, checks) = mpsc::channel();
    let (resume, paused) = mpsc::channel();
    let source: Arc<dyn SearchSource> = Arc::new(Blocked {
        object,
        collected,
        opened,
        resume: Mutex::new(paused),
    });
    let engine = create(Arc::downgrade(&source), home, options);
    engine.start_workers()?;
    let updates = &engine.running()?.updates;
    let timeout = Duration::from_secs(2);
    events.recv_timeout(timeout)?;
    checks.recv_timeout(timeout)?;
    let version = || db.query_row("PRAGMA data_version", [], |r| r.get::<_, i64>(0));
    let before = version()?;
    updates.recheck(1);
    for _ in 0..2 {
        updates.changed("p");
        events.recv_timeout(timeout)?;
    }
    resume.send(())?;
    checks
        .recv_timeout(timeout)
        .context("recheck dropped while the first inspection was busy")?;
    resume.send(())?;
    assert_eq!(version()?, before);
    Ok(())
}

#[test]
fn file_queue_queries_seek_by_project_and_deadline_or_cursor() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path().canonicalize()?;
    let (db, _) = cache::prepare(&home.join("search"), SearchOptions::default())?;
    for (sql, index) in [
        (PENDING, "files_pending"),
        (LINKED, "files_linked"),
        (MANAGED, "files_managed"),
    ] {
        let details = db
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?
            .query_map(
                rusqlite::params_from_iter(std::iter::repeat_n(1, sql.matches('?').count())),
                |r| r.get::<_, String>(3),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        eprintln!("{index}: {details:?}");
        assert_eq!(details.len(), 1);
        assert!(
            details[0].starts_with("SEARCH sources") && details[0].contains(index),
            "{details:?}"
        );
    }
    Ok(())
}

#[test]
fn project_remove_refresh_drops_versions_after_cascaded_sources() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let ledger = Ledger::open(tmp.path().join("home"))?;
    let mut db = Connection::open_in_memory()?;
    db.execute_batch(include_str!("schema.sql"))?;
    db.execute("INSERT INTO projects(project) VALUES('gone')", [])?;
    db.execute("INSERT INTO sources(project,family,source_key,part,owner,kind,revision,state) VALUES('gone','entry','1','title',1,'task','1','ready')",[])?;
    let mut projects = vec!["gone".to_owned()];
    refresh(&ledger, &mut db, &mut projects, &mut HashMap::new())?;
    for table in ["projects", "sources", "query_versions"] {
        assert_eq!(
            db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                .get::<_, i64>(0))?,
            0,
            "{table}"
        );
    }
    Ok(())
}
