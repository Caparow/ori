mod artifacts;
mod connections;
mod continuations;
mod corpus;
mod paging;
mod receipts;
use crate::filesystem::{self, physical_directory, project_data};
mod dashboard;
mod database;
mod events;
mod import;
mod metadata;
mod moves;
mod native;
mod operation;
mod owners;
mod snapshot_schema;
use crate::records::REMOVED_GENERATION;
mod parallel;
mod search;
mod task_order;
mod timeline;
mod work;
enum ProjectWrite {
    Stage,
    Publish,
}

/// Fix for a registration path that is not an existing directory.
const REGISTRATION_FIX: &str = "Give the absolute path of an existing directory.";
#[derive(Debug, PartialEq, Eq)]
enum Containing<'a> {
    Registered(&'a str),
    UnregisteredRoot(PathBuf),
    Outside,
}
fn containing_project<'a>(
    directory: &Path,
    projects: &'a [String],
) -> std::io::Result<Containing<'a>> {
    for dir in directory.ancestors() {
        if let Some(project) = projects.iter().find(|p| Path::new(p.as_str()) == dir) {
            return Ok(Containing::Registered(project));
        }
        match fs::symlink_metadata(project_data(dir).join(database::NAME)) {
            Ok(_) => return Ok(Containing::UnregisteredRoot(dir.to_owned())),
            Err(error)
                if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(Containing::Outside)
}
#[cfg(test)]
mod projection_tests;
#[cfg(test)]
mod tests;
use anyhow::{Context, Result, ensure};
use database::Role;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
#[cfg(test)]
use serde_json::json;
use std::{
    env,
    fs::{self, File},
    io::ErrorKind,
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};
#[derive(Clone, serde::Serialize)]
pub(crate) struct Change {
    pub project: String,
    pub generation: i64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Registration {
    Explicit,
    Repair,
}

pub struct Ledger {
    changes: tokio::sync::broadcast::Sender<Change>,
    search_listener: std::sync::Mutex<Option<std::sync::Weak<dyn crate::search::ChangeListener>>>,
    overview_reads: dashboard::OverviewReads,
    pub(crate) cache: PathBuf,
    artifact_roots: Vec<PathBuf>,
    _daemon: File,
    verified: std::sync::Mutex<std::collections::HashMap<PathBuf, (u64, u64)>>,

    writers: connections::Writers,
    pub(crate) workers: parallel::BulkWorkers,
    #[cfg(test)]
    source_change: std::sync::Mutex<Option<artifacts::tests::SourceChange>>,
    #[cfg(test)]
    pub(crate) after_read: std::sync::Mutex<Option<tests::ProjectAction>>,
    #[cfg(test)]
    after_copy: std::sync::Mutex<Option<tests::ProjectAction>>,
}

pub fn state_dir() -> Result<PathBuf> {
    if let Some(value) = env::var_os("ORI_HOME") {
        let path = PathBuf::from(value);
        ensure!(path.is_absolute(), "ORI_HOME must be absolute");
        return Ok(path);
    }
    let root = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute());
    Ok(match root {
        Some(p) => p,
        None => {
            let home = PathBuf::from(env::var_os("HOME").context("HOME is unset")?);
            ensure!(home.is_absolute(), "HOME must be absolute");
            home.join(".local/state")
        }
    }
    .join("ori"))
}

fn init_project(tx: &Connection, id: &str, key: Option<&str>) -> Result<()> {
    tx.execute(
        "INSERT INTO project_state VALUES(?,1,lower(hex(randomblob(16))))",
        [id],
    )?;
    tx.execute_batch(&database::project_events())?;
    tx.execute_batch(database::PROJECT_IMPORT)?;
    artifacts::init(tx)?;
    database::init_reclamation(tx)?;
    receipts::init(tx)?;
    work::init(tx)?;
    work::tasks::init(tx, id, key)?;
    work::transfer::pass_schema(tx)?;
    database::schema::init_moves(tx)?;
    search::install_commits(tx)?;
    corpus::collect::install(tx)?;
    tx.execute_batch(include_str!("ledger/timeline/schema.sql"))?;
    Ok(())
}

impl Ledger {
    pub fn open(cache: PathBuf) -> Result<Self> {
        filesystem::directory(&cache, true)?;
        fs::create_dir_all(&cache)?;
        let cache = cache.canonicalize()?;
        fs::set_permissions(&cache, fs::Permissions::from_mode(0o700))?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(cache.join("daemon.lock"))?;
        let stat = lock.metadata()?;
        ensure!(stat.is_file() && stat.nlink() == 1, "unsafe daemon.lock");
        lock.try_lock()
            .context("another Ori daemon uses this home")?;
        let home = database::open(&cache, Role::Home, true, true)?;
        drop(home);
        let ledger = Self {
            cache,
            artifact_roots: Vec::new(),
            _daemon: lock,
            changes: tokio::sync::broadcast::channel(256).0,
            search_listener: Default::default(),
            overview_reads: Default::default(),
            verified: Default::default(),

            writers: Default::default(),
            workers: parallel::BulkWorkers::from_env()?,
            #[cfg(test)]
            source_change: Default::default(),
            #[cfg(test)]
            after_read: Default::default(),
            #[cfg(test)]
            after_copy: Default::default(),
        };
        ledger.recover_moves()?;
        for project in ledger.projects()? {
            ledger.recover_artifacts(&project);
        }
        Ok(ledger)
    }
    fn home(&self, write: bool) -> Result<Connection> {
        database::open(&self.cache, Role::Home, write, false)
    }
    fn read_registry<T>(&self, read: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        database::check_paths(&self.cache)?;
        let reader = self.writers.reader(&self.cache, Role::Home)?;
        let mut db = reader
            .lock()
            .map_err(|_| anyhow::anyhow!("registry connection poisoned"))?;
        let snapshot = db.transaction()?;
        database::validate(&snapshot, Role::Home)?;
        database::require_wal(&snapshot, false)?;
        let result = read(&snapshot)?;
        snapshot.commit()?;
        Ok(result)
    }
    fn registration_details(&self, project: &str) -> Result<serde_json::Value> {
        self.read_native(project, |db| {
            let key: String =
                db.query_row("SELECT key FROM task_project WHERE slot=1", [], |r| {
                    r.get(0)
                })?;
            Ok(serde_json::json!({"project": project, "key": key}))
        })
    }
    pub fn projects(&self) -> Result<Vec<String>> {
        self.read_registry(database::projects)
    }
    pub(crate) fn subscribe(&self) -> tokio::sync::broadcast::Receiver<Change> {
        self.changes.subscribe()
    }

    fn notify(&self, project: &str, generation: i64) {
        let listener = self
            .search_listener
            .lock()
            .unwrap()
            .as_ref()
            .and_then(std::sync::Weak::upgrade);
        if let Some(listener) = listener {
            if generation == REMOVED_GENERATION {
                listener.registry_changed();
            } else {
                listener.changed(project);
            }
        }
        if self.changes.receiver_count() != 0 {
            let _ = self.changes.send(Change {
                project: project.to_owned(),
                generation,
            });
        }
    }

    pub(crate) fn canonical_project(project: &str) -> Result<String> {
        let path = Path::new(project);
        ensure!(
            path.is_absolute(),
            "invalid_argument: project must be an absolute directory"
        );
        let path = match path.canonicalize() {
            Ok(path) => path,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(crate::error::OriError::new(
                    crate::error::ErrorCode::UnregisteredProject,
                    project,
                )
                .into());
            }
            Err(error) => {
                return Err(crate::error::OriError::project_storage(
                    error.into(),
                    project,
                    crate::storage_error::Access::Read,
                ));
            }
        };
        path.into_os_string()
            .into_string()
            .map_err(|_| anyhow::anyhow!("invalid_argument: non-UTF-8 project path"))
    }

    pub(crate) fn canonical_registered(project: &str, projects: &[String]) -> Result<String> {
        Self::canonical_project(project).map_err(|error| {
            let unregistered = error
                .downcast_ref::<crate::error::OriError>()
                .is_some_and(|typed| typed.code == crate::error::ErrorCode::UnregisteredProject);
            match containing_project(Path::new(project), projects) {
                Ok(Containing::Registered(root)) if unregistered && !Path::new(root).exists() => {
                    crate::error::OriError::project_missing(root, "the project folder is missing")
                        .into()
                }
                _ => error,
            }
        })
    }

    pub(crate) fn resolve_project(&self, project: &str) -> Result<String> {
        let projects = self.projects()?;
        let canonical = Self::canonical_registered(project, &projects)?;
        let containing = containing_project(Path::new(&canonical), &projects).map_err(|error| {
            crate::error::OriError::project_storage(
                error.into(),
                project,
                crate::storage_error::Access::Read,
            )
        })?;
        match containing {
            Containing::Registered(root) => Ok(root.to_owned()),
            Containing::UnregisteredRoot(dir) => {
                anyhow::bail!("unregistered_project: {}", dir.display())
            }
            Containing::Outside => anyhow::bail!("unregistered_project: {project}"),
        }
    }

    pub(crate) fn generation_snapshot(&self, filter: Option<&str>) -> Result<serde_json::Value> {
        let mut projects = Vec::new();
        for project in filter.map_or_else(|| self.projects(), |path| Ok(vec![path.to_owned()]))? {
            let generation = self.read_native(&project, database::project_generation);
            match generation {
                Ok(generation) => projects.push(serde_json::json!(Change {project,generation})),
                Err(error) if filter.is_none() => projects.push(serde_json::json!({"project":project,"error":crate::error::OriError::project_read(error)})),
                Err(error) => return Err(error),
            }
        }
        let mut snapshot = serde_json::json!({"projects":[]});
        snapshot["projects"] = serde_json::Value::Array(projects);
        Ok(snapshot)
    }

    fn known(&self, id: &str) -> Result<i64> {
        let conn = self.writers.reader(&self.cache, Role::Home)?;
        let db = conn
            .lock()
            .map_err(|_| anyhow::anyhow!("registry connection poisoned"))?;
        database::home_generation(&db, id)?
            .filter(|n| *n > 0)
            .with_context(|| format!("unregistered project: {id}"))
    }
    fn base(&self, id: &str) -> Result<PathBuf> {
        self.checked_base(id).map(|(path, _)| path)
    }
    fn checked_base(&self, id: &str) -> Result<(PathBuf, Option<connections::Reader>)> {
        self.locate_base(id).map_err(|error| {
            crate::error::OriError::project_storage(error, id, crate::storage_error::Access::Read)
        })
    }
    fn locate_base(&self, id: &str) -> Result<(PathBuf, Option<connections::Reader>)> {
        let path = Path::new(id);
        ensure!(
            path.is_absolute()
                && path.canonicalize().map_err(|error| match error.kind() {
                    std::io::ErrorKind::NotFound => {
                        crate::error::OriError::project_missing(id, "the project folder is missing")
                            .into()
                    }
                    _ => anyhow::Error::from(error),
                })? == path,
            "registered project path has been redirected"
        );
        let data = self.project_directory(path)?;
        let metadata = filesystem::directory(&data, false)
            .and_then(|()| Ok(fs::symlink_metadata(data.join(database::NAME))?))
            .map_err(|error| match error.downcast_ref::<std::io::Error>() {
                Some(io) if io.kind() == std::io::ErrorKind::NotFound => {
                    crate::error::OriError::project_missing(id, "the ledger is missing").into()
                }
                _ => error,
            })?;
        let identity = (metadata.dev(), metadata.ino());
        let mut reader = None;
        if self
            .verified
            .lock()
            .expect("registration cache poisoned")
            .get(&data)
            != Some(&identity)
        {
            if let Some(db) = self.current_registration(id, &data, None)? {
                reader = Some(connections::Reader::new(&data, identity, db));
            } else {
                self.repair_project(id)?;
            }
            self.verified
                .lock()
                .expect("registration cache poisoned")
                .insert(data.clone(), identity);
        }
        Ok((data, reader))
    }
    fn registration_path(&self, root: &str) -> Result<(String, PathBuf)> {
        ensure!(
            Path::new(root).is_absolute(),
            "project must be an absolute directory"
        );
        let not_directory = || {
            crate::error::OriError::invalid_input(
                format!("{root} is not an existing directory."),
                REGISTRATION_FIX,
            )
        };
        let path = match Path::new(root).canonicalize() {
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                return Err(not_directory().into());
            }
            path => path?,
        };
        if !std::fs::symlink_metadata(&path)?.is_dir() {
            return Err(not_directory().into());
        }
        let id = path.to_str().context("non-UTF-8 project")?;
        ensure!(!id.chars().any(char::is_control), "invalid project path");
        Ok((id.to_owned(), self.project_directory(&path)?))
    }
    fn project_directory(&self, project: &Path) -> Result<PathBuf> {
        let data = project_data(project);
        ensure!(
            self.cache != project && !self.cache.starts_with(&data),
            "invalid_argument: ORI_HOME overlaps the project ledger"
        );
        filesystem::directory(&data, true).map_err(|error| {
            let error = crate::error::OriError::project_storage(
                error,
                &project.display().to_string(),
                crate::storage_error::Access::Read,
            );
            if error.is::<crate::error::OriError>() {
                error
            } else {
                crate::error::OriError::invalid_input(
                    error,
                    "Ensure .ori is a physical directory in the project.",
                )
                .into()
            }
        })?;
        Ok(data)
    }
    fn registration_identity(base: &Path) -> Result<String> {
        let directory = fs::symlink_metadata(base)?;
        let database = fs::symlink_metadata(base.join(database::NAME))?;
        Ok(format!(
            "{}:{}:{}:{}",
            directory.dev(),
            directory.ino(),
            database.dev(),
            database.ino()
        ))
    }
    fn current_registration(
        &self,
        id: &str,
        base: &Path,
        key: Option<&str>,
    ) -> Result<Option<Connection>> {
        if let Some(db) = self.registered_db(id, base, key)?
            && metadata::Preflight::inspect(base)?.current(&db)?
            && metadata::ignore_present(base)?
        {
            return Ok(Some(db));
        }
        Ok(None)
    }
    fn registered_db(
        &self,
        id: &str,
        base: &Path,
        key: Option<&str>,
    ) -> Result<Option<Connection>> {
        let registration = self.read_registry(|db| {
            Ok(db.query_row(
                "SELECT p.generation,f.identity FROM projects p LEFT JOIN project_files f ON f.project=p.project
                 WHERE p.project=?1 AND p.generation>0",
                [id],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?)),
            ).optional()?)
        })?;
        if let Some((generation, identity)) = registration {
            if !base.join(database::NAME).try_exists()? {
                return Err(crate::error::OriError {
                    fix: "Restore the database and managed files from a consistent backup to .ori/ and retry project add.".into(),
                    ..crate::error::OriError::new(
                        crate::error::ErrorCode::ProjectUnavailable,
                        format!("Registered database is missing at {}", base.join(database::NAME).display()),
                    )
                }.into());
            }
            filesystem::directory(base, false)?;
            if database::validate_path_migratable(&base.join(database::NAME), Role::Project)?
                < database::PROJECT_FORMAT
            {
                return Ok(None);
            }
            let db = database::open(base, Role::Project, false, false)?;
            let state = database::state(&db, id)?
                .context("registered project database unexpectedly empty")?;
            ensure!(
                state >= generation,
                "registered project database is older than its registration"
            );
            if identity.as_deref() == Some(&Self::registration_identity(base)?) {
                work::tasks::check_key(&db, key)?;
                return Ok(Some(db));
            }
        }
        Ok(None)
    }
    pub(crate) fn unregister(&self, root: &str) -> Result<String> {
        let path = Path::new(root);
        ensure!(
            path.is_absolute(),
            "invalid_argument: project must be an absolute directory"
        );
        // A registered path is authoritative even if it is missing or now redirects elsewhere.
        let mut normalized = PathBuf::new();
        let mut traversed_parent = false;
        for component in path.components() {
            match component {
                std::path::Component::ParentDir => {
                    traversed_parent = true;
                    normalized.pop();
                }
                std::path::Component::CurDir => (),
                _ => normalized.push(component),
            }
        }
        let lexical = normalized
            .to_str()
            .context("invalid_argument: non-UTF-8 project path")?;
        let mut home = self.home(true)?;
        let tx = home.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let id = if database::home_generation(&tx, lexical)?.is_some() {
            if traversed_parent {
                match path.canonicalize() {
                    Ok(physical) => ensure!(
                        physical == normalized,
                        "invalid_argument: ambiguous project path"
                    ),
                    Err(e) if e.kind() == ErrorKind::NotFound => (),
                    Err(e) => return Err(e.into()),
                }
            }
            lexical.to_owned()
        } else {
            // Allow canonical prefixes such as /tmp, but not a redirected final component
            // or a symlink followed by '..' that changes the selected project.
            let canonical = Self::canonical_project(root)?;
            let parent = normalized.parent().context("unregistered_project: /")?;
            let leaf = normalized.file_name().context("unregistered_project: /")?;
            ensure!(
                parent.canonicalize()?.join(leaf) == Path::new(&canonical)
                    && database::home_generation(&tx, &canonical)?.is_some(),
                "unregistered_project: {lexical}"
            );
            canonical
        };
        let moving: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM subtree_moves WHERE done=0 AND (source=?1 OR destination=?1))",
            [&id],
            |r| r.get(0),
        )?;
        ensure!(!moving, "move_in_progress: {id}");
        tx.execute("DELETE FROM project_files WHERE project=?", [&id])?;
        tx.execute("DELETE FROM projects WHERE project=?", [&id])?;
        tx.commit()?;
        let base = project_data(Path::new(&id));
        self.verified
            .lock()
            .expect("registration cache poisoned")
            .remove(&base);
        self.overview_reads.remove(&id);
        self.writers.evict(&base);
        self.notify(&id, REMOVED_GENERATION);
        Ok(id)
    }
    #[cfg(test)]
    pub fn register(&self, root: &str) -> Result<String> {
        self.register_project(root, None)
    }
    pub(crate) fn register_project(&self, root: &str, key: Option<&str>) -> Result<String> {
        let project = self.prepare_project(root, key, Registration::Explicit)?;
        self.recover_artifacts(&project);
        Ok(project)
    }
    fn recover_artifacts(&self, project: &str) {
        let pending = self.registration_path(project).and_then(|(id, base)| {
            ensure!(id == project, "registered project path has been redirected");
            database::probe_reclamation(&base)
        });
        match pending {
            Ok(true) => {
                self.drain_artifacts(project);
            }
            Ok(false) => (),
            Err(error) => {
                eprintln!("Cannot check pending artifact cleanup in {project}: {error:#}")
            }
        }
    }
    // A committed deletion remains successful even if the project goes offline before cleanup.
    fn drain_artifacts(&self, project: &str) -> bool {
        let base = project_data(Path::new(project));
        match self.stage_native(project, |db| artifacts::cleanup::drain(db, &base)) {
            Ok(pending) => pending,
            Err(error) => {
                eprintln!("Artifact cleanup pending in {project}: {error:#}");
                true
            }
        }
    }
    fn repair_project(&self, id: &str) -> Result<()> {
        self.known(id)?;
        self.prepare_project(id, None, Registration::Repair)?;
        Ok(())
    }
    fn prepare_project(&self, root: &str, key: Option<&str>, mode: Registration) -> Result<String> {
        let (id, base) = self.registration_path(root)?;
        ensure!(
            mode == Registration::Explicit || root == id,
            "conflict: registered project path has been redirected"
        );
        if self.current_registration(&id, &base, key)?.is_some() {
            return Ok(id);
        }
        let guard = physical_directory(Path::new(&id))?;
        guard.lock()?;
        let locked = guard.metadata()?;
        let check_root = || -> Result<()> {
            let root = Path::new(&id);
            let changed =
                || format!("conflict: project directory changed during registration: {id}");
            let current = physical_directory(root)
                .and_then(|dir| Ok(dir.metadata()?))
                .with_context(changed)?;
            ensure!(
                root.canonicalize().with_context(changed)? == root
                    && (current.dev(), current.ino()) == (locked.dev(), locked.ino()),
                changed()
            );
            Ok(())
        };
        check_root()?;
        filesystem::directory(&base, true)?;
        database::check_paths(&base)?;
        let existing = base.join(database::NAME).try_exists()?;
        let migrate = existing
            && database::validate_path_migratable(&base.join(database::NAME), Role::Project)?
                < database::PROJECT_FORMAT;
        let meta = metadata::Preflight::inspect(&base)?;
        if let Some(db) = self.registered_db(&id, &base, key)? {
            check_root()?;
            metadata::install_ignore(&base)?;
            meta.publish(&db)?;
            return Ok(id);
        }
        let minimum = database::home_generation(&self.home(false)?, &id)?.unwrap_or(0);
        ensure!(
            mode == Registration::Explicit || minimum > 0,
            "unregistered_project: {id}"
        );
        ensure!(
            existing || minimum == 0,
            "registered project database is missing"
        );
        if !existing {
            let storage = base.join("storage");
            match fs::symlink_metadata(&storage) {
                Ok(_) => return Err(crate::error::OriError::invalid_input(
                    format!("pre-existing reserved project storage: {}",storage.display()),
                    "Move the existing storage entry to a separate location before retrying project add."
                ).into()),
                Err(e) if e.kind() == ErrorKind::NotFound => (),
                Err(e) => return Err(e.into()),
            }
            let mut template = database::Template::new(Role::Project)?;
            database::project_functions(&template.db)?;
            let tx = template.db.transaction()?;
            init_project(&tx, &id, key)?;
            tx.commit()?;
            check_root()?;
            if !base.try_exists()? {
                fs::create_dir(&base)?;
                guard.sync_all()?;
            }
            filesystem::directory(&base, false)?;
            metadata::install_ignore(&base)?;
            check_root()?;
            template.publish(&base)?;
        } else {
            check_root()?;
            metadata::install_ignore(&base)?;
        }
        let mut db = if migrate {
            database::open_for_migration(&base)?
        } else {
            database::open(&base, Role::Project, true, false)?
        };
        let (owner, generation): (String, i64) = db
            .query_row("SELECT project,generation FROM project_state", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .context("registered project database unexpectedly empty")?;
        ensure!(
            generation >= minimum,
            "registered project database is older than its registration"
        );
        work::tasks::check_key(&db, key)?;
        ensure!(
            owner == id || minimum == 0,
            "cannot rebind a registered project"
        );
        let migration_guard = if migrate {
            // Admission checks the header and schema separately under this directory lock.
            // Keep them and ledger.meta consistent for concurrent first reads.
            let directory = physical_directory(&base)?;
            directory.lock()?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let version = tx.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?;
            if version < database::PROJECT_FORMAT {
                check_root()?;
                meta.reconcile_previous(&tx, version)?;
                if version == 1 {
                    database::migrate_v1_to_v2(&tx)?;
                }
                database::init_reclamation(&tx)?;
                tx.pragma_update(None, "user_version", database::PROJECT_FORMAT)?;
            }
            database::validate(&tx, Role::Project)?;
            tx.commit()?;
            Some(directory)
        } else {
            None
        };
        if owner != id {
            artifacts::verify_objects(&db, &base)?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            artifacts::uploads::invalidate_relocated(&tx)?;
            work::evidence::relocate(&tx, &id)?;
            tx.execute("UPDATE project_state SET project=?", [&id])?;
            search::advance_generation(&tx)?;
            tx.commit()?;
        }
        artifacts::uploads::reconcile(&mut db, &base)?;
        artifacts::uploads::sweep_completed(&db, &base)?;
        check_root()?;
        meta.publish(&db)?;
        drop(migration_guard);
        let generation = database::state(&db, &id)?.context("missing project identity")?;
        let mut home = self.home(true)?;
        let tx = home.transaction_with_behavior(TransactionBehavior::Immediate)?;
        check_root()?;
        Self::commit_registration(tx, &id, &base, generation, mode)?;
        if minimum != generation {
            self.notify(&id, generation);
        }
        Ok(id)
    }
    fn commit_registration(
        tx: rusqlite::Transaction<'_>,
        id: &str,
        base: &Path,
        generation: i64,
        mode: Registration,
    ) -> Result<()> {
        match mode {
            Registration::Explicit => {
                tx.execute(
                    "INSERT INTO projects(project,generation) VALUES(?1,?2)
                        ON CONFLICT(project) DO UPDATE SET generation=excluded.generation",
                    params![id, generation],
                )?;
            }
            Registration::Repair => {
                // Only an explicit registration may recreate a concurrently removed row.
                ensure!(
                    tx.execute(
                        "UPDATE projects SET generation=? WHERE project=? AND generation>0",
                        params![generation, id]
                    )? == 1,
                    "unregistered_project: {id}"
                );
            }
        }
        tx.execute(
            "INSERT INTO project_files VALUES(?1,?2)
                ON CONFLICT(project) DO UPDATE SET identity=excluded.identity",
            params![id, Self::registration_identity(base)?],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub(super) fn read_native<T>(
        &self,
        id: &str,
        f: impl FnOnce(&Connection) -> Result<T>,
    ) -> Result<T> {
        self.project_reader(id, |db, _| f(db))
    }
    fn project_reader<T>(
        &self,
        id: &str,
        f: impl FnOnce(&Connection, &mut connections::Observation) -> Result<T>,
    ) -> Result<T> {
        let minimum = self.known(id)?;
        let result = self
            .with_move_recovery(f, |f| {
                let generation = self.writers.generation(&project_data(Path::new(id)));
                let (base, opened) = self.checked_base(id)?;
                self.writers
                    .read(&base, &generation, opened, |db, dashboard| {
                        let tx = db.transaction()?;
                        database::registered_generation(&tx, id, minimum)?;
                        let out = f.take().unwrap()(&tx, dashboard)?;
                        tx.commit()?;
                        Ok(out)
                    })
            })
            .map_err(|error| {
                crate::error::OriError::project_storage(
                    error,
                    id,
                    crate::storage_error::Access::Read,
                )
            })?;
        #[cfg(test)]
        {
            let action = self.after_read.lock().unwrap().take();
            if let Some(action) = action {
                action(self, id)?;
            }
        }
        Ok(result)
    }
    pub(super) fn stage_native<T>(
        &self,
        id: &str,
        f: impl FnOnce(&Connection) -> Result<T>,
    ) -> Result<T> {
        self.project_write(id, ProjectWrite::Stage, f)
    }
    pub(super) fn write_native<T>(
        &self,
        id: &str,
        f: impl FnOnce(&Connection) -> Result<T>,
    ) -> Result<T> {
        self.project_write(id, ProjectWrite::Publish, f)
    }

    fn project_write<T>(
        &self,
        id: &str,
        mode: ProjectWrite,
        f: impl FnOnce(&Connection) -> Result<T>,
    ) -> Result<T> {
        let minimum = self.known(id)?;
        let generation = self.writers.generation(&project_data(Path::new(id)));
        let access = || {
            let base = self.base(id)?;
            self.with_move_recovery(f, |f| {
                let writer = self.writers.writer(&base, &generation)?;
                let mut db = writer
                    .lock()
                    .map_err(|_| anyhow::anyhow!("project connection poisoned"))?;
                let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                let before = database::registered_generation(&tx, id, minimum)?;
                let changes = tx.total_changes();
                let out = f.take().unwrap()(&tx)?;
                let after = match mode {
                    ProjectWrite::Stage => database::project_generation(&tx)?,
                    ProjectWrite::Publish if tx.total_changes() == changes => before,
                    ProjectWrite::Publish => {
                        search::advance_generation(&tx)?;
                        database::state(&tx, id)?.context("missing project generation")?
                    }
                };
                tx.commit()?;
                if after != before {
                    self.notify(id, after);
                }
                Ok(out)
            })
        };
        access().map_err(|error| {
            crate::error::OriError::project_storage(error, id, crate::storage_error::Access::Write)
        })
    }
}
