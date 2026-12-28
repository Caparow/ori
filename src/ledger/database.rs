pub(super) mod schema;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use std::{fs, io::ErrorKind, os::unix::fs::MetadataExt, path::Path, time::Duration};

pub(super) const NAME: &str = "ledger.db";
const WAL_HEADER_BYTES: u64 = 32;
const HOME_ID: i64 = 0x4f524831;
const HOME_FORMAT: i64 = 1;
pub(super) const MIN_PROJECT_FORMAT: i64 = 1;
pub(super) const PROJECT_FORMAT: i64 = 3;
const RECLAMATION: &str =
    "CREATE TABLE artifact_reclamation(location TEXT PRIMARY KEY NOT NULL,digest TEXT)";
pub(super) const PROJECT_ID: i64 = 0x4f525031;
const REGISTRY: &str = "CREATE TABLE projects(project TEXT PRIMARY KEY, generation INTEGER NOT NULL DEFAULT 0); CREATE TABLE project_files(project TEXT PRIMARY KEY REFERENCES projects(project), identity TEXT NOT NULL)";
pub(super) const PROJECT: &str = "CREATE TABLE project_state(project TEXT PRIMARY KEY,generation INTEGER NOT NULL CHECK(generation>=1),token TEXT NOT NULL)";

pub(super) const AUTHOR_CHECK: &str = "CHECK(CASE json_extract(event,'$.author.kind')
    WHEN 'owner' THEN 1
    WHEN 'agent' THEN json_type(event,'$.author.agent') IS 'text' AND json_type(event,'$.author.session') IS 'text'
        AND trim(json_extract(event,'$.author.agent'),' '||char(9,10,11,12,13))<>''
        AND trim(json_extract(event,'$.author.session'),' '||char(9,10,11,12,13))<>''
    ELSE 0 END)";

pub(super) fn work_events() -> String {
    format!(
        "CREATE TABLE work_events(
        id INTEGER PRIMARY KEY,owner INTEGER NOT NULL REFERENCES work_nodes(id),
        address TEXT NOT NULL,event TEXT NOT NULL {AUTHOR_CHECK},source TEXT UNIQUE)"
    )
}

pub(super) fn project_events() -> String {
    format!(
        "CREATE TABLE project_events(id INTEGER PRIMARY KEY,event TEXT NOT NULL {AUTHOR_CHECK})"
    )
}

pub(super) const PROJECT_IMPORT: &str =
    "CREATE TABLE project_import(digest TEXT PRIMARY KEY,result TEXT NOT NULL)";

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Role {
    Home,
    Project,
}

pub(super) fn project_generation(db: &Connection) -> Result<i64> {
    Ok(db.query_row("SELECT generation FROM project_state", [], |r| r.get(0))?)
}
pub(super) fn commit_stamp(db: &Connection) -> Result<String> {
    Ok(db.query_row("SELECT hex(stamp) FROM search_commits WHERE generation=(SELECT generation FROM project_state)", [], |r| r.get(0))?)
}
pub(super) fn has_commit(db: &Connection, generation: i64, stamp: &str) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM search_commits WHERE generation=? AND hex(stamp)=?)",
        rusqlite::params![generation, stamp],
        |r| r.get(0),
    )?)
}

pub(super) fn check_paths(base: &Path) -> Result<()> {
    for file in [NAME, "ledger.db-wal", "ledger.db-shm", "ledger.db-journal"] {
        let path = base.join(file);
        match fs::symlink_metadata(&path) {
            Ok(m) => ensure!(
                m.is_file() && m.nlink() == 1,
                "unsafe database path: {}",
                path.display()
            ),
            Err(e) if e.kind() == ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

fn format(role: Role) -> i64 {
    match role {
        Role::Home => HOME_FORMAT,
        Role::Project => PROJECT_FORMAT,
    }
}

fn application(role: Role) -> i64 {
    match role {
        Role::Home => HOME_ID,
        Role::Project => PROJECT_ID,
    }
}

pub(super) fn validate(db: &Connection, role: Role) -> Result<()> {
    validate_admission(db, role, db.path().unwrap_or(""), false).map(|_| ())
}

fn validate_header(db: &Connection, role: Role, path: &str, migratable: bool) -> Result<i64> {
    let (id, version): (i64, i64) = db.query_row(
        "SELECT application_id,user_version FROM pragma_application_id,pragma_user_version",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let expected = application(role);
    let expected_version = format(role);
    let minimum = if migratable && role == Role::Project {
        MIN_PROJECT_FORMAT
    } else {
        expected_version
    };
    if id != expected || !(minimum..=expected_version).contains(&version) {
        let mut error = crate::error::OriError::invalid_input(
            format!(
                "unsupported {role:?} database at {path}: found application {id:#010x} version {version}, expected application {expected:#010x} version {expected_version}"
            ),
            "Use a database created for this role and format, or open this database with its original Ori version.",
        );
        error.detail = Some(serde_json::json!({"path":path,"role":format!("{role:?}"),
            "found":{"application_id":id,"version":version},
            "expected":{"application_id":expected,"version":expected_version}}));
        return Err(error.into());
    }
    Ok(version)
}

fn validate_admission(db: &Connection, role: Role, path: &str, migratable: bool) -> Result<i64> {
    let version = validate_header(db, role, path, migratable)?;
    if role == Role::Project {
        let (tables, has_tags): (i64, bool) = db.query_row(
            "SELECT count(*),coalesce(max(name='task_tags'),0) FROM main.sqlite_schema WHERE type='table' AND name IN (
                'project_events','project_import','work_events','entry_status_history',
                'task_ids','work_nodes','task_log_messages','moved_event_pins',
                'corpus_origin','corpus_changes','task_tags')",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        ensure!(
            tables == 10 + i64::from(has_tags) && has_tags == (version >= 2),
            "invalid_argument: unsupported project schema at {path}"
        );
        let queue: Option<String> = db
            .query_row(
                "SELECT sql FROM main.sqlite_schema WHERE name='artifact_reclamation'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        ensure!(
            queue.as_deref() == (version >= 3).then_some(RECLAMATION),
            "invalid_argument: unsupported project schema at {path}: artifact_reclamation"
        );
        if has_tags {
            let tags: bool = db.query_row(
                r#"SELECT count(*)=2 AND min("notnull"=1 AND (
                (cid=0 AND name='owner' AND type='INTEGER' AND pk=1) OR
                (cid=1 AND name='tag' AND type='TEXT' AND pk=2)))
                FROM pragma_table_xinfo('task_tags','main')"#,
                [],
                |r| r.get(0),
            )?;
            ensure!(
                tags,
                "invalid_argument: unsupported project schema at {path}: task_tags"
            );
        }
        let questions: bool = db.query_row(
            r#"SELECT count(*)=3 AND min(
                (cid=0 AND name='owner' AND type='INTEGER' AND pk=1) OR
                (cid=1 AND name='options' AND type='TEXT' AND "notnull"=1) OR
                (cid=2 AND name='answer' AND type='TEXT' AND "notnull"=0)
            ) FROM pragma_table_xinfo('task_questions','main')"#,
            [],
            |r| r.get(0),
        )?;
        ensure!(
            questions,
            "invalid_argument: unsupported project schema at {path}: task_questions"
        );
        for (table, definition) in [
            ("work_events", work_events()),
            ("project_events", project_events()),
        ] {
            let supported: bool = db.query_row(
                "SELECT sql=?2 FROM main.sqlite_master WHERE type='table' AND name=?1",
                [table, &definition],
                |r| r.get(0),
            )?;
            ensure!(
                supported,
                "invalid_argument: unsupported project schema at {path}: {table} author CHECK or table definition"
            );
        }
        let mut columns = db.prepare(
            r#"SELECT count(*)=2 AND min(
                (cid=0 AND name=?2 AND type=?3 AND "notnull"=0 AND pk=1) OR
                (cid=1 AND name=?4 AND type='TEXT' AND "notnull"=1 AND pk=0)
            ) FROM pragma_table_xinfo(?1,'main')"#,
        )?;
        for (table, key, kind, value) in [
            ("project_events", "id", "INTEGER", "event"),
            ("project_import", "digest", "TEXT", "result"),
        ] {
            let supported: bool = columns.query_row([table, key, kind, value], |r| r.get(0))?;
            ensure!(
                supported,
                "invalid_argument: unsupported project schema at {path}: {table}"
            );
        }
    }
    Ok(version)
}

struct HeaderFile {
    path: std::path::PathBuf,
    stat: fs::Metadata,
}

impl HeaderFile {
    fn inspect(path: &Path) -> Result<Option<Self>> {
        let stat = match fs::symlink_metadata(path) {
            Ok(stat) => stat,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        ensure!(
            stat.is_file() && stat.nlink() == 1,
            "unsafe database path: {}",
            path.display()
        );
        Ok(Some(Self {
            path: path.to_owned(),
            stat,
        }))
    }

    fn copy_for_recovery(&self, dir: &Path) -> Result<()> {
        use rusqlite::ffi;
        use std::io::Write;
        // Opening and closing a raw Unix fd here would release other SQLite connections'
        // process-wide POSIX locks on this inode. Read the pinned file via SQLite's own VFS.
        let db = Connection::open_with_flags(
            &self.path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )?;
        let mut file: *mut ffi::sqlite3_file = std::ptr::null_mut();
        let check = |code| -> Result<()> {
            ensure!(
                code == ffi::SQLITE_OK,
                "SQLite header snapshot: {}",
                ffi::Error::new(code)
            );
            Ok(())
        };
        let mut dest = fs::File::create_new(
            dir.join(self.path.file_name().context("missing database filename")?),
        )?;
        // The connection owns the MAIN_DB VFS handle and stays open throughout this copy.
        unsafe {
            check(ffi::sqlite3_file_control(
                db.handle(),
                c"main".as_ptr(),
                ffi::SQLITE_FCNTL_FILE_POINTER,
                (&mut file as *mut *mut ffi::sqlite3_file).cast(),
            ))?;
            ensure!(!file.is_null(), "missing SQLite file handle");
            let methods = &*(*file).pMethods;
            let read = methods.xRead.context("missing SQLite VFS read method")?;
            let mut buffer = vec![0u8; 64 * 1024];
            let mut offset = 0;
            while offset < self.stat.len() {
                let count = buffer.len().min((self.stat.len() - offset).try_into()?);
                check(read(
                    file,
                    buffer.as_mut_ptr().cast(),
                    count.try_into()?,
                    offset.try_into()?,
                ))?;
                dest.write_all(&buffer[..count])?;
                offset += count as u64;
            }
        }
        verify_open_path(&db, &self.path)?;
        self.verify(true)
    }

    fn verify(&self, stable: bool) -> Result<()> {
        let now = fs::symlink_metadata(&self.path)?;
        ensure!(
            now.nlink() == 1
                && (now.dev(), now.ino()) == (self.stat.dev(), self.stat.ino())
                && (!stable
                    || (now.ctime(), now.ctime_nsec(), now.len())
                        == (self.stat.ctime(), self.stat.ctime_nsec(), self.stat.len())),
            "conflict: database input changed: {}",
            self.path.display()
        );
        Ok(())
    }
}

fn verify_open_path(db: &Connection, path: &Path) -> Result<()> {
    use rusqlite::ffi;
    let mut moved = 0i32;
    // HAS_MOVED compares the path with the device and inode held by SQLite's Unix VFS.
    let code = unsafe {
        ffi::sqlite3_file_control(
            db.handle(),
            c"main".as_ptr(),
            ffi::SQLITE_FCNTL_HAS_MOVED,
            (&mut moved as *mut i32).cast(),
        )
    };
    ensure!(
        code == ffi::SQLITE_OK && moved == 0,
        "conflict: database input replaced: {}",
        path.display()
    );
    Ok(())
}

fn inspect_wal<T>(db: &Connection, inspect: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    use rusqlite::ffi;
    use std::ffi::{c_int, c_void};
    #[repr(C)]
    struct ReadOnlyIndex {
        methods: ffi::sqlite3_io_methods,
        original: *const ffi::sqlite3_io_methods,
    }
    unsafe extern "C" fn map(
        file: *mut ffi::sqlite3_file,
        page: c_int,
        size: c_int,
        _extend: c_int,
        out: *mut *mut c_void,
    ) -> c_int {
        unsafe {
            let view = &*((*file).pMethods.cast::<ReadOnlyIndex>());
            let Some(map) = (*view.original).xShmMap else {
                return ffi::SQLITE_IOERR_SHMMAP;
            };
            match map(file, page, size, 0, out) {
                ffi::SQLITE_OK => ffi::SQLITE_READONLY,
                code => code,
            }
        }
    }
    struct Restore {
        file: *mut ffi::sqlite3_file,
        original: *const ffi::sqlite3_io_methods,
    }
    impl Drop for Restore {
        fn drop(&mut self) {
            unsafe {
                (*self.file).pMethods = self.original;
            }
        }
    }
    let mut file: *mut ffi::sqlite3_file = std::ptr::null_mut();
    // A live Unix VFS mapping may already belong to a writer in this process.
    // Report it read-only to this connection so SQLite cannot advance its read marks.
    let mut view = unsafe {
        ensure!(
            ffi::sqlite3_file_control(
                db.handle(),
                c"main".as_ptr(),
                ffi::SQLITE_FCNTL_FILE_POINTER,
                (&mut file as *mut *mut ffi::sqlite3_file).cast()
            ) == ffi::SQLITE_OK
                && !file.is_null(),
            "missing SQLite file handle"
        );
        let original = (*file).pMethods;
        ReadOnlyIndex {
            methods: *original,
            original,
        }
    };
    view.methods.xShmMap = Some(map);
    unsafe {
        (*file).pMethods = &view.methods;
    }
    let _restore = Restore {
        file,
        original: view.original,
    };
    inspect(db)
}

pub(super) fn validate_path_migratable(path: &Path, role: Role) -> Result<i64> {
    let directory = fs::File::open(path.parent().context("missing database directory")?)?;
    directory.lock()?;
    validate_guarded_path(path, role, true)
}

fn validate_guarded_path(path: &Path, role: Role, migratable: bool) -> Result<i64> {
    inspect_guarded_path(path, |db| {
        validate_admission(db, role, &path.display().to_string(), migratable)
    })
}

pub(super) fn pending_reclamation(db: &Connection) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM artifact_reclamation)",
        [],
        |r| r.get(0),
    )?)
}

// Probe without admitting the project. Only a pending queue warrants repair or a writer.
pub(super) fn probe_reclamation(base: &Path) -> Result<bool> {
    let directory = fs::File::open(base)?;
    directory.try_lock()?;
    let path = base.join(NAME);
    inspect_guarded_path(&path, |db| {
        let version = validate_header(db, Role::Project, &path.display().to_string(), true)?;
        Ok(version == PROJECT_FORMAT && pending_reclamation(db)?)
    })
}

fn inspect_guarded_path<T>(
    path: &Path,
    inspect: impl FnOnce(&Connection) -> Result<T>,
) -> Result<T> {
    let main = HeaderFile::inspect(path)?.context("database disappeared before validation")?;
    let wal = HeaderFile::inspect(&path.with_file_name("ledger.db-wal"))?;
    let shm = HeaderFile::inspect(&path.with_file_name("ledger.db-shm"))?;
    let journal = HeaderFile::inspect(&path.with_file_name("ledger.db-journal"))?;
    // A WAL header without any frames cannot contain a committed page.
    let has_wal = wal
        .as_ref()
        .is_some_and(|f| f.stat.len() > WAL_HEADER_BYTES);
    let has_journal = journal.as_ref().is_some_and(|f| f.stat.len() > 0);
    let private = has_journal || (has_wal && shm.is_none());
    let scratch;
    let db = if private {
        // Recovery may require writing a rollback journal or creating missing shared memory.
        scratch = tempfile::tempdir()?;
        let dir = scratch.path().canonicalize()?;
        for input in [Some(&main), wal.as_ref(), journal.as_ref()]
            .into_iter()
            .flatten()
        {
            input.copy_for_recovery(&dir)?;
        }
        Connection::open_with_flags(
            dir.join(NAME),
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )?
    } else {
        let mut uri =
            url::Url::from_file_path(path).map_err(|_| anyhow::anyhow!("invalid database path"))?;
        // The bundled Unix VFS can read a live WAL index without acquiring a writable mapping.
        uri.set_query(Some(if has_wal {
            "mode=ro&readonly_shm=1"
        } else {
            "immutable=1"
        }));
        Connection::open_with_flags(
            uri.as_str(),
            OpenFlags::SQLITE_OPEN_READ_ONLY
                | OpenFlags::SQLITE_OPEN_URI
                | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )?
    };
    let result = if has_wal && !private {
        inspect_wal(&db, inspect)
    } else {
        inspect(&db)
    };
    if !private {
        verify_open_path(&db, path)?;
    }
    main.verify(private)?;
    for (name, input) in [
        ("ledger.db-wal", wal),
        ("ledger.db-shm", shm),
        ("ledger.db-journal", journal),
    ] {
        if let Some(file) = input {
            file.verify(private || (name == "ledger.db-wal" && !has_wal))?;
        } else {
            let sidecar = path.with_file_name(name);
            ensure!(
                HeaderFile::inspect(&sidecar)?.is_none(),
                "conflict: database input appeared: {}",
                sidecar.display()
            );
        }
    }
    result
}

pub(super) struct Template {
    pub db: Connection,
    scratch: tempfile::TempDir,
}

impl Template {
    pub fn new(role: Role) -> Result<Self> {
        let scratch = tempfile::tempdir()?;
        let mut db = Connection::open(scratch.path().join(NAME))?;
        let tx = db.transaction()?;
        tx.execute_batch(if role == Role::Home {
            REGISTRY
        } else {
            PROJECT
        })?;
        if role == Role::Home {
            tx.execute_batch(schema::JOURNAL)?;
        }
        tx.pragma_update(None, "application_id", application(role))?;
        tx.pragma_update(None, "user_version", format(role))?;
        tx.commit()?;
        Ok(Self { db, scratch })
    }
    pub fn publish(self, base: &Path) -> Result<()> {
        use rustix::fs::{CWD, RenameFlags, renameat_with};
        drop(self.db);
        let image = self.scratch.path().join(NAME);
        let dest = base.join(NAME);
        check_paths(base)?;
        for sidecar in ["ledger.db-wal", "ledger.db-shm", "ledger.db-journal"] {
            ensure!(
                !base.join(sidecar).try_exists()?,
                "database sidecar without database: {sidecar}"
            );
        }
        match renameat_with(CWD, &image, CWD, &dest, RenameFlags::NOREPLACE) {
            Ok(()) => (),
            Err(rustix::io::Errno::XDEV) => {
                let mut file = tempfile::Builder::new()
                    .prefix(".ori-db-init-")
                    .rand_bytes(32)
                    .tempfile_in(base)?;
                std::io::copy(&mut fs::File::open(image)?, &mut file)?;
                file.as_file().sync_all()?;
                renameat_with(CWD, file.path(), CWD, &dest, RenameFlags::NOREPLACE)?;
                file.disable_cleanup(true);
            }
            Err(e) => return Err(e.into()),
        }
        fs::File::open(base)?.sync_all()?;
        Ok(())
    }
}

pub(super) fn require_wal(db: &Connection, write: bool) -> Result<()> {
    let mode: String = db.query_row(
        if write {
            "PRAGMA journal_mode=WAL"
        } else {
            "PRAGMA journal_mode"
        },
        [],
        |r| r.get(0),
    )?;
    ensure!(mode.eq_ignore_ascii_case("wal"), "SQLite WAL unavailable");
    Ok(())
}

pub(super) fn open(base: &Path, role: Role, write: bool, create: bool) -> Result<Connection> {
    open_database(base, role, write, create, false)
}

pub(super) fn open_for_migration(base: &Path) -> Result<Connection> {
    open_database(base, Role::Project, true, false, true)
}

pub(super) fn migrate_v1_to_v2(tx: &Connection) -> Result<()> {
    schema::init_tags(tx)?;
    schema::install_tag_triggers(tx)?;
    tx.pragma_update(None, "user_version", 2)?;
    Ok(())
}

pub(super) fn init_reclamation(tx: &Connection) -> Result<()> {
    tx.execute(RECLAMATION, [])?;
    tx.execute("CREATE INDEX artifact_versions_stored ON artifact_versions(sha256,location) WHERE source='stored'", [])?;
    Ok(())
}

fn open_database(
    base: &Path,
    role: Role,
    write: bool,
    create: bool,
    migratable: bool,
) -> Result<Connection> {
    // The Unix VFS shares a SHM mapping across connections to the same inode.
    // Finish read-only admission before another connection can inherit its mapping.
    let directory = fs::File::open(base)?;
    directory.lock()?;
    check_paths(base)?;
    let path = base.join(NAME);
    let fresh = create && !path.try_exists()?;
    if fresh {
        Template::new(role)?.publish(base)?;
    } else if create {
        validate_guarded_path(&path, role, false)?;
    }
    let flags = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let db = Connection::open_with_flags(&path, flags | OpenFlags::SQLITE_OPEN_NOFOLLOW)
        .with_context(|| format!("open {}", path.display()))?;
    if role == Role::Project {
        project_functions(&db)?;
    }
    db.busy_timeout(Duration::from_secs(5))?;
    validate_admission(&db, role, db.path().unwrap_or(""), migratable)?;
    require_wal(&db, write)?;
    if write {
        // A fresh database may have entered WAL mode in require_wal above.
        db.pragma_query_value(None, "schema_version", |r| r.get::<_, i64>(0))?;
    }
    if role == Role::Project && write {
        // Per-request connections must not checkpoint the entire WAL on their last close.
        // SQLite still performs its normal threshold-triggered automatic checkpoints.
        db.set_db_config(
            rusqlite::config::DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE,
            true,
        )?;
    }
    db.pragma_update(None, "synchronous", "FULL")?;
    db.pragma_update(None, "foreign_keys", true)?;
    Ok(db)
}

pub(super) fn recorded_instant(value: &str) -> Result<String> {
    if value.len() == 10 {
        crate::vocabulary::utc_instant(&format!("{value}T00:00:00Z"))
    } else {
        crate::vocabulary::utc_instant(value)
    }
}

pub(super) fn project_functions(db: &Connection) -> Result<()> {
    use rusqlite::functions::FunctionFlags;
    let flags = FunctionFlags::SQLITE_UTF8
        | FunctionFlags::SQLITE_DETERMINISTIC
        | FunctionFlags::SQLITE_INNOCUOUS;
    db.create_scalar_function("ori_instant", 1, flags, |args| {
        args.get::<Option<String>>(0)?
            .as_deref()
            .map(recorded_instant)
            .transpose()
            .map_err(|err| rusqlite::Error::UserFunctionError(err.into()))
    })?;
    db.create_scalar_function("ori_fold", 1, flags, |args| {
        Ok(crate::records::fold(&args.get::<String>(0)?))
    })?;
    Ok(())
}

pub(super) fn projects(db: &Connection) -> Result<Vec<String>> {
    let mut q = db.prepare("SELECT project FROM projects WHERE generation>0 ORDER BY project")?;
    Ok(q.query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
pub(super) fn home_generation(db: &Connection, id: &str) -> Result<Option<i64>> {
    Ok(db
        .query_row(
            "SELECT generation FROM projects WHERE project=?1",
            [id],
            |r| r.get(0),
        )
        .optional()?)
}
pub(super) fn registered_generation(db: &Connection, id: &str, minimum: i64) -> Result<i64> {
    validate_header(db, Role::Project, db.path().unwrap_or(""), false)?;
    schema::available(db)?;
    let generation = state(db, id)?.context("registered project database identity missing")?;
    ensure!(
        generation >= minimum,
        "registered project database is older than its registration"
    );
    Ok(generation)
}
pub(super) fn state(db: &Connection, id: &str) -> Result<Option<i64>> {
    let row = db
        .query_row("SELECT project,generation FROM project_state", [], |r| {
            Ok((r.get::<_, String>(0)?, r.get(1)?))
        })
        .optional()?;
    match row {
        Some((owner, g)) => {
            ensure!(
                owner == id,
                "database belongs to a different project: {owner}"
            );
            Ok(Some(g))
        }
        None => Ok(None),
    }
}
