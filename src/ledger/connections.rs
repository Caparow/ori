use super::database::{self, Role};
use anyhow::{Context, Result, ensure};
use rusqlite::Connection;
use std::{
    collections::{HashMap, VecDeque},
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

pub(super) struct Observation {
    pub identity: (u64, u64),
    previous: Option<(i64, String)>,
}
impl Observation {
    pub fn new(identity: (u64, u64)) -> Self {
        Self {
            identity,
            previous: None,
        }
    }

    pub(super) fn observe(&mut self, db: &Connection) -> Result<(&str, bool)> {
        let stamp = database::commit_stamp(db)?;
        let version = db.pragma_query_value(None, "data_version", |row| row.get::<_, i64>(0))?;
        // SQLite data_version can only be compared across reads on the same connection.
        let unstamped_change = self
            .previous
            .as_ref()
            .is_some_and(|(old_version, old_stamp)| *old_version != version && *old_stamp == stamp);
        let (_, stamp) = self.previous.insert((version, stamp));
        Ok((stamp, unstamped_change))
    }
}

const MAX_IDLE: usize = 8;
struct Entry {
    base: PathBuf,
    id: (u64, u64),
    role: Role,
    write: bool,
    connection: Arc<Mutex<Connection>>,
    last_used: std::time::Instant,
}
pub(super) struct Reader {
    base: PathBuf,
    id: (u64, u64),
    db: Connection,
    observation: Observation,
    idle: std::time::Instant,
}
impl Reader {
    pub(super) fn new(base: &Path, id: (u64, u64), db: Connection) -> Self {
        Self {
            base: base.into(),
            id,
            db,
            observation: Observation::new(id),
            idle: std::time::Instant::now(),
        }
    }
}
// Each checkout holds the generation it started in. Eviction retires it even
// while SQLite is opening a connection or a reader is out of the idle pool.
#[derive(Default)]
pub(super) struct Generation {
    evicted: AtomicBool,
}
impl Generation {
    pub(super) fn evicted(&self) -> bool {
        self.evicted.load(Ordering::Acquire)
    }
}

type Entries = Mutex<VecDeque<Entry>>;
pub(super) struct Writers {
    generations: Mutex<HashMap<PathBuf, Arc<Generation>>>,
    entries: Arc<Entries>,
    readers: Arc<Mutex<VecDeque<Reader>>>,
    shutdown: std::sync::mpsc::Sender<()>,
    worker: Option<std::thread::JoinHandle<()>>,
}
const IDLE: std::time::Duration = std::time::Duration::from_secs(60);
impl Default for Writers {
    fn default() -> Self {
        let entries = Arc::new(Entries::default());
        let background = entries.clone();
        let readers = Arc::new(Mutex::new(VecDeque::<Reader>::new()));
        let idle_readers = readers.clone();
        let (shutdown, stopping) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            while matches!(
                stopping.recv_timeout(IDLE),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ) {
                if let Ok(mut pool) = background.lock() {
                    pool.retain(|entry| entry.last_used.elapsed() < IDLE);
                }
                if let Ok(mut pool) = idle_readers.lock() {
                    pool.retain(|reader| reader.idle.elapsed() < IDLE);
                }
            }
        });
        Self {
            generations: Default::default(),
            entries,
            readers,
            shutdown,
            worker: Some(worker),
        }
    }
}
impl Drop for Writers {
    fn drop(&mut self) {
        let _ = self.shutdown.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
impl Writers {
    pub(super) fn generation(&self, base: &Path) -> Arc<Generation> {
        let mut generations = self
            .generations
            .lock()
            .expect("connection generations poisoned");
        if let Some(current) = generations.get(base) {
            return current.clone();
        }
        let current = Arc::new(Generation::default());
        generations.insert(base.to_owned(), current.clone());
        current
    }
    pub(super) fn evict(&self, base: &Path) {
        let mut generations = self
            .generations
            .lock()
            .expect("connection generations poisoned");
        if let Some(current) = generations.remove(base) {
            current.evicted.store(true, Ordering::Release);
        }
        self.entries
            .lock()
            .expect("writer cache poisoned")
            .retain(|entry| entry.base != base);
        self.readers
            .lock()
            .expect("reader pool poisoned")
            .retain(|reader| reader.base != base);
    }
    pub(super) fn read<T>(
        &self,
        base: &Path,
        generation: &Generation,
        opened: Option<Reader>,
        f: impl FnOnce(&mut Connection, &mut Observation) -> Result<T>,
    ) -> Result<T> {
        database::check_paths(base)?;
        let identity = || -> Result<(u64, u64)> {
            let md = fs::symlink_metadata(base.join(database::NAME))?;
            Ok((md.dev(), md.ino()))
        };
        let id = identity()?;
        let lock = || {
            self.readers
                .lock()
                .map_err(|_| anyhow::anyhow!("reader pool poisoned"))
        };
        let existing = {
            let mut pool = lock()?;
            pool.retain(|r| r.idle.elapsed() < IDLE && (r.base != base || r.id == id));
            pool.iter()
                .rposition(|r| r.base == base)
                .map(|i| pool.remove(i).unwrap())
        };
        if let Some(reader) = &opened {
            ensure!(reader.id == id, "database replaced while opening");
        }
        let mut reader = match existing.or(opened) {
            Some(reader) => reader,
            None => {
                let db = database::open(base, Role::Project, false, false)?;
                ensure!(id == identity()?, "database replaced while opening");
                Reader::new(base, id, db)
            }
        };
        let result = f(&mut reader.db, &mut reader.observation);
        if reader.db.is_autocommit() {
            reader.idle = std::time::Instant::now();
            let mut pool = lock()?;
            if generation.evicted() {
                return result;
            }
            if pool.len() == MAX_IDLE {
                pool.pop_front();
            }
            pool.push_back(reader);
        }
        result
    }
    pub(super) fn writer(
        &self,
        base: &Path,
        generation: &Generation,
    ) -> Result<Arc<Mutex<Connection>>> {
        self.connection(base, Role::Project, true, generation)
    }
    pub(super) fn reader(&self, base: &Path, role: Role) -> Result<Arc<Mutex<Connection>>> {
        self.connection(base, role, false, &self.generation(base))
    }
    fn connection(
        &self,
        base: &Path,
        role: Role,
        write: bool,
        generation: &Generation,
    ) -> Result<Arc<Mutex<Connection>>> {
        let identity = || -> Result<(u64, u64)> {
            let md =
                fs::symlink_metadata(base.join(database::NAME)).context("open ledger database")?;
            ensure!(md.is_file() && md.nlink() == 1, "unsafe database path");
            Ok((md.dev(), md.ino()))
        };
        let id = identity()?;
        let now = std::time::Instant::now();
        {
            let mut pool = self
                .entries
                .lock()
                .map_err(|_| anyhow::anyhow!("writer cache poisoned"))?;
            pool.retain(|e| now.duration_since(e.last_used) < IDLE);
            if let Some(i) = pool
                .iter()
                .position(|e| e.base == base && e.role == role && e.write == write && e.id == id)
            {
                let mut entry = pool.remove(i).unwrap();
                entry.last_used = now;
                let connection = entry.connection.clone();
                pool.push_back(entry);
                return Ok(connection);
            }
            pool.retain(|e| e.base != base || e.role != role || e.write != write);
        }
        let connection = Arc::new(Mutex::new(database::open(base, role, write, false)?));
        ensure!(id == identity()?, "database replaced while opening");
        let mut pool = self
            .entries
            .lock()
            .map_err(|_| anyhow::anyhow!("writer cache poisoned"))?;
        if generation.evicted() {
            return Ok(connection);
        }
        if let Some(other) = pool
            .iter()
            .find(|e| e.base == base && e.role == role && e.write == write && e.id == id)
        {
            return Ok(other.connection.clone());
        }
        if pool.len() >= MAX_IDLE {
            pool.pop_front();
        }
        pool.push_back(Entry {
            base: base.into(),
            id,
            role,
            write,
            connection: connection.clone(),
            last_used: std::time::Instant::now(),
        });
        Ok(connection)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eviction_during_base_resolution_does_not_repool_project_writers() -> Result<()> {
        let (_tmp, ledger, id) = crate::ledger::tests::registered_project("project")?;
        let base = crate::ledger::project_data(Path::new(&id));
        let mut home = ledger.home(true)?;
        let writer_cached = || {
            let entries = ledger.writers.entries.lock().unwrap();
            entries
                .iter()
                .any(|entry| entry.base == base && entry.write)
        };
        for stage in [true, false] {
            // Force base resolution to repair the registration, then hold it at the registry write.
            ledger.verified.lock().unwrap().clear();
            home.execute("DELETE FROM project_files WHERE project=?", [&id])?;
            let ignore = base.join(".gitignore");
            fs::remove_file(&ignore)?;
            let tx = home.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            std::thread::scope(|scope| -> Result<()> {
                let operation = scope.spawn(|| {
                    if stage {
                        ledger.stage_native(&id, |_| Ok(()))
                    } else {
                        ledger.write_native(&id, |_| Ok(()))
                    }
                });
                let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
                while !ignore.exists() {
                    ensure!(std::time::Instant::now() < until, "repair did not begin");
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                ledger.writers.evict(&base);
                tx.commit()?;
                operation.join().unwrap()
            })?;
            assert!(!writer_cached(), "evicted writer returned to the pool");
            ledger.write_native(&id, |_| Ok(()))?;
            assert!(writer_cached(), "a fresh checkout should be cached");
        }
        Ok(())
    }

    #[test]
    fn project_remove_drops_reader_checked_out_before_eviction() -> Result<()> {
        let (_tmp, ledger, id) = crate::ledger::tests::registered_project("project")?;
        let base = crate::ledger::project_data(Path::new(&id));
        let pool = &ledger.writers;
        pool.read(&base, &pool.generation(&base), None, |_, _| {
            pool.evict(&base);
            Ok(())
        })?;
        assert!(pool.readers.lock().unwrap().is_empty());
        pool.read(&base, &pool.generation(&base), None, |_, _| Ok(()))?;
        assert_eq!(pool.readers.lock().unwrap().len(), 1);
        Ok(())
    }
}
