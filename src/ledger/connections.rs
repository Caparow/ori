use super::database::{self, Role};
use anyhow::{Context, Result, ensure};
use rusqlite::Connection;
use std::{
    collections::VecDeque,
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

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
    dashboard: super::dashboard::Observation,
    idle: std::time::Instant,
}
impl Reader {
    pub(super) fn new(base: &Path, id: (u64, u64), db: Connection) -> Self {
        Self {
            base: base.into(),
            id,
            db,
            dashboard: super::dashboard::Observation::new(id),
            idle: std::time::Instant::now(),
        }
    }
}
type Entries = Mutex<VecDeque<Entry>>;
pub(super) struct Writers {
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
    pub(super) fn read<T>(
        &self,
        base: &Path,
        opened: Option<Reader>,
        f: impl FnOnce(&mut Connection, &mut super::dashboard::Observation) -> Result<T>,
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
        let result = f(&mut reader.db, &mut reader.dashboard);
        if reader.db.is_autocommit() {
            reader.idle = std::time::Instant::now();
            let mut pool = lock()?;
            if pool.len() == MAX_IDLE {
                pool.pop_front();
            }
            pool.push_back(reader);
        }
        result
    }
    pub(super) fn get(&self, base: &Path, role: Role) -> Result<Arc<Mutex<Connection>>> {
        self.connection(base, role, true)
    }
    pub(super) fn reader(&self, base: &Path, role: Role) -> Result<Arc<Mutex<Connection>>> {
        self.connection(base, role, false)
    }
    fn connection(&self, base: &Path, role: Role, write: bool) -> Result<Arc<Mutex<Connection>>> {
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
