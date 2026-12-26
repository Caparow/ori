use super::*;
#[cfg(test)]
#[path = "schedule_tests.rs"]
mod tests;
use std::{collections::VecDeque, sync::Mutex};

const LINK_CHECK: Duration = Duration::from_secs(3);
const MANAGED_CHECKS: usize = 128;
const MAX_NOTICES: usize = 256;
const MANAGED: &str = "SELECT id FROM sources WHERE project=? AND disk_path<>'' AND expected_hash<>'' AND state NOT IN ('pending','missing','unreadable','integrity_error') AND id>? AND id<=? ORDER BY id LIMIT 1";
const LINKED: &str = "SELECT id FROM sources WHERE project=? AND disk_path<>'' AND state<>'pending' AND (expected_hash='' OR state IN ('missing','unreadable','integrity_error')) AND id>? AND id<=? ORDER BY id LIMIT 1";
const PENDING: &str = "SELECT id,next_check FROM sources WHERE project=? AND disk_path<>'' AND state='pending' ORDER BY next_check,id LIMIT ?";

#[derive(Default)]
struct Notices {
    registry: bool,
    projects: HashSet<String>,
    files: VecDeque<i64>,
}

pub(super) struct Updates {
    notices: Mutex<Notices>,
    index: mpsc::SyncSender<()>,
    pub(super) vectors: Option<mpsc::SyncSender<()>>,
}

impl crate::search::ChangeListener for Updates {
    fn registry_changed(&self) {
        self.notices.lock().unwrap().registry = true;
        let _ = self.index.try_send(());
    }
    fn changed(&self, project: &str) {
        let mut notices = self.notices.lock().unwrap();
        if notices.projects.len() < MAX_NOTICES {
            notices.projects.insert(project.to_owned());
        }
        let _ = self.index.try_send(());
    }
}

impl Updates {
    pub(super) fn new() -> (Self, mpsc::Receiver<()>) {
        let (index, wake) = mpsc::sync_channel(1);
        (
            Self {
                index,
                notices: Mutex::default(),
                vectors: None,
            },
            wake,
        )
    }
    pub(super) fn recheck(&self, id: i64) {
        let mut notices = self.notices.lock().unwrap();
        if notices.files.len() < MAX_NOTICES && !notices.files.contains(&id) {
            notices.files.push_back(id);
            let _ = self.index.try_send(());
        }
    }
    fn vectors(&self) {
        if let Some(signal) = &self.vectors {
            let _ = signal.try_send(());
        }
    }
    pub(super) fn stop(&self) {
        let _ = self.index.try_send(());
        self.vectors();
    }
}

struct Sweep {
    at: Instant,
    after: i64,
    last: i64,
    checked: usize,
}

impl Sweep {
    fn new() -> Self {
        Self {
            at: Instant::now(),
            after: 0,
            last: 0,
            checked: 0,
        }
    }

    fn next(&mut self, db: &Connection, name: &str, managed: bool) -> Result<Option<i64>> {
        if self.at > Instant::now() {
            return Ok(None);
        }
        if self.after == 0 {
            self.last =
                db.query_row("SELECT coalesce(max(id),0) FROM sources", [], |r| r.get(0))?;
        }
        let sql = if managed { MANAGED } else { LINKED };
        let id = db
            .prepare_cached(sql)?
            .query_row(params![name, self.after, self.last], |r| r.get(0))
            .optional()?;
        if let Some(id) = id {
            self.after = id;
            self.checked += 1;
            if managed && self.checked == MANAGED_CHECKS {
                self.at = Instant::now() + RECONCILE;
                self.checked = 0;
            }
        } else {
            self.after = 0;
            self.checked = 0;
            self.at = Instant::now() + if managed { RECONCILE } else { LINK_CHECK };
        }
        Ok(id)
    }
}

enum Queue {
    Pending,
    Linked,
    Managed,
}

struct Project {
    collect: Instant,
    available: bool,
    links: Sweep,
    objects: Sweep,
    turn: usize,
}

impl Project {
    fn new() -> Self {
        Self {
            collect: Instant::now(),
            available: false,
            links: Sweep::new(),
            objects: Sweep::new(),
            turn: 0,
        }
    }

    fn next_file(
        &mut self,
        db: &Connection,
        name: &str,
        busy: &HashSet<i64>,
        deadline: &mut Instant,
    ) -> Result<Option<i64>> {
        if !self.available {
            return Ok(None);
        }
        const ORDER: [Queue; 3] = [Queue::Pending, Queue::Linked, Queue::Managed];
        for _ in 0..ORDER.len() {
            let turn = &ORDER[self.turn];
            self.turn = (self.turn + 1) % ORDER.len();
            if matches!(turn, Queue::Pending) {
                let mut stmt = db.prepare_cached(PENDING)?;
                let mut rows = stmt.query(params![name, FILE_WORKERS + 1])?;
                while let Some(row) = rows.next()? {
                    let id = row.get(0)?;
                    if busy.contains(&id) {
                        continue;
                    }
                    let delay = row.get::<_, i64>(1)?.saturating_sub(now());
                    if delay <= 0 {
                        return Ok(Some(id));
                    }
                    *deadline =
                        (*deadline).min(Instant::now() + Duration::from_millis(delay as u64));
                    break;
                }
            } else {
                let managed = matches!(turn, Queue::Managed);
                let sweep = if managed {
                    &mut self.objects
                } else {
                    &mut self.links
                };
                if let Some(id) = sweep.next(db, name, managed)?
                    && !busy.contains(&id)
                {
                    return Ok(Some(id));
                }
                *deadline = (*deadline).min(sweep.at);
            }
        }
        Ok(None)
    }
}

fn refresh(
    source: &dyn SearchSource,
    db: &mut Connection,
    projects: &mut Vec<String>,
    states: &mut HashMap<String, Project>,
) -> Result<()> {
    let names = source.projects()?;
    if names != *projects {
        let tx = db.transaction()?;
        for p in projects.iter().filter(|p| names.binary_search(p).is_err()) {
            tx.execute("DELETE FROM projects WHERE project=?", [p])?;
            // Cascaded source deletes bump the version via query_source_removed.
            tx.execute("DELETE FROM query_versions WHERE project=?", [p])?;
        }
        for p in names.iter().filter(|p| projects.binary_search(p).is_err()) {
            tx.execute("INSERT INTO projects(project) VALUES(?)", [p])?;
        }
        tx.commit()?;
        states.retain(|p, _| names.binary_search(p).is_ok());
        *projects = names;
    }
    for p in projects {
        states.entry(p.clone()).or_insert_with(Project::new);
    }
    Ok(())
}

struct Worker {
    send: mpsc::SyncSender<files::Job>,
    active: Option<i64>,
}

fn spawn(
    weak: WorkerSource,
    text: PathBuf,
    finished: mpsc::SyncSender<files::Output>,
    wake: mpsc::SyncSender<()>,
) -> Worker {
    let (send, receive) = mpsc::sync_channel(1);
    thread::spawn(move || {
        while let Ok(job) = receive.recv() {
            let output = files::extract(&weak, job, &text);
            if finished.send(output).is_err() {
                break;
            }
            let _ = wake.try_send(());
        }
    });
    Worker { send, active: None }
}

fn dispatch(db: &Connection, worker: &mut Worker, id: i64) -> Result<()> {
    let job = reader::Indexed::load(db, id)?.into();
    worker
        .send
        .send(job)
        .map_err(|_| anyhow::anyhow!("file extractor stopped"))?;
    worker.active = Some(id);
    Ok(())
}

pub(super) fn run(
    weak: WorkerSource,
    mut db: Connection,
    text: PathBuf,
    updates: Arc<Updates>,
    wake: mpsc::Receiver<()>,
    finished: mpsc::SyncSender<files::Output>,
    results: mpsc::Receiver<files::Output>,
) {
    let mut workers: Vec<_> = (0..FILE_WORKERS)
        .map(|_| {
            spawn(
                weak.clone(),
                text.clone(),
                finished.clone(),
                updates.index.clone(),
            )
        })
        .collect();
    drop(finished);
    let mut projects = Vec::new();
    let mut states = HashMap::<String, Project>::new();
    let mut initialized = false;
    let mut cursor = 0usize;
    let mut file_cursor = 0usize;
    let mut urgent = true;
    let mut registry = Instant::now();
    let mut retire_at = Instant::now();
    let mut cleanup = None;
    let mut passages = None;
    let mut substrings = None;
    loop {
        let Some(source) = weak.upgrade() else { break };
        let before = db.total_changes();
        let result = (|| -> Result<Instant> {
            if !initialized {
                projects = db
                    .prepare("SELECT project FROM projects ORDER BY project")?
                    .query_map([], |r| r.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
                cleanup = Some(fs::read_dir(&text)?);
                initialized = true;
            }
            let mut more = false;
            while let Ok(output) = results.try_recv() {
                let worker = workers
                    .iter_mut()
                    .find(|worker| worker.active == Some(output.job.id))
                    .context("unknown file result")?;
                worker.active = None;
                write_file(source.as_ref(), &db, &text, output)?;
            }
            let mut notices = updates.notices.lock().unwrap();
            if std::mem::take(&mut notices.registry) {
                registry = Instant::now();
            }
            for name in notices.projects.drain() {
                if let Some(state) = states.get_mut(&name) {
                    state.collect = Instant::now();
                } else {
                    registry = Instant::now();
                }
            }
            drop(notices);
            if Instant::now() >= registry {
                refresh(source.as_ref(), &mut db, &mut projects, &mut states)?;
                registry = Instant::now() + RECONCILE;
            }
            for _ in 0..projects.len() {
                let name = &projects[cursor % projects.len()];
                cursor = cursor.wrapping_add(1);
                let state = states.get_mut(name).unwrap();
                if state.collect > Instant::now() {
                    continue;
                }
                let delay = match batch(source.as_ref(), &mut db, name) {
                    Ok(Progress::Busy) => RETRY,
                    Ok(progress) => {
                        state.available = true;
                        if progress == Progress::More {
                            Duration::ZERO
                        } else {
                            RECONCILE
                        }
                    }
                    Err(error) => {
                        db.execute("UPDATE projects SET state='unavailable',error=? WHERE project=? AND (state<>'unavailable' OR error IS NOT ?1)",params![format!("{error:#}"),name])?;
                        state.available = false;
                        RECONCILE
                    }
                };
                state.collect = Instant::now() + delay;
                break;
            }
            more |= reader::Reader::process(source.as_ref(), &text, &mut passages, |reader| {
                files::index_passage(&mut db, reader)
            })?;
            more |= reader::Reader::process(source.as_ref(), &text, &mut substrings, |reader| {
                substrings::batch(&mut db, reader)
            })?;
            if let Some(entries) = cleanup.as_mut() {
                for _ in 0..BATCH {
                    let Some(item) = entries.next() else {
                        cleanup = None;
                        break;
                    };
                    let path = item?.path();
                    if let Some(name) = path.file_name().and_then(|s| s.to_str())
                        && cache::spool(name)
                    {
                        db.execute("INSERT OR IGNORE INTO retired_spools SELECT ?1 WHERE NOT EXISTS(SELECT 1 FROM sources WHERE spool=?1 AND spool<>'')",[name])?;
                    }
                }
                more |= cleanup.is_some();
            }
            if Instant::now() >= retire_at {
                retire_at = if retire(&db, &text)? {
                    Instant::now()
                } else {
                    Instant::now() + RECONCILE
                };
            }
            let mut deadline = states
                .values()
                .map(|p| p.collect)
                .min()
                .unwrap_or(registry)
                .min(registry)
                .min(retire_at);
            let busy: HashSet<_> = workers.iter().filter_map(|w| w.active).collect();
            if let Some(worker) = workers.iter_mut().find(|w| w.active.is_none()) {
                let requested = || {
                    let mut notices = updates.notices.lock().unwrap();
                    let at = notices.files.iter().position(|id| !busy.contains(id))?;
                    notices.files.remove(at)
                };
                let mut selected = if urgent { requested() } else { None };
                if selected.is_none() {
                    for _ in 0..projects.len() {
                        let name = &projects[file_cursor % projects.len()];
                        file_cursor = file_cursor.wrapping_add(1);
                        selected = states.get_mut(name).unwrap().next_file(
                            &db,
                            name,
                            &busy,
                            &mut deadline,
                        )?;
                        if selected.is_some() {
                            break;
                        }
                    }
                    urgent = true;
                    if selected.is_none() {
                        selected = requested();
                    }
                } else {
                    urgent = false;
                }
                if let Some(id) = selected {
                    if db.query_row("SELECT EXISTS(SELECT 1 FROM sources s JOIN projects p USING(project) WHERE s.id=? AND s.disk_path<>'' AND p.state<>'unavailable')",[id],|r|r.get::<_,bool>(0))? {
                        dispatch(&db,worker,id)?;
                    }
                    more = true;
                }
            }
            Ok(if more { Instant::now() } else { deadline })
        })();
        drop(source);
        if db.total_changes() != before {
            updates.vectors();
        }
        let delay = match result {
            Ok(at) => at.saturating_duration_since(Instant::now()),
            Err(error) => {
                eprintln!("Ori search index: {error:#}");
                RETRY
            }
        };
        if !delay.is_zero() {
            passages = None;
            substrings = None;
            let _ = wake.recv_timeout(delay);
        }
    }
}
