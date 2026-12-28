use super::*;
use std::os::unix::fs::symlink;

fn cache_paths() -> Result<(tempfile::TempDir, std::path::PathBuf, std::path::PathBuf)> {
    let root = tempfile::tempdir()?;
    let home = root.path().canonicalize()?;
    let dir = home.join("search");
    Ok((root, home, dir))
}

#[test]
fn existing_search_meta_is_reused_in_both_vector_modes() -> Result<()> {
    for (mode, vectors) in [("off", Vectors::Off), ("usearch", Vectors::Usearch)] {
        let (_root, home, dir) = cache_paths()?;
        let marker = home.join("search.meta");
        let bytes = format!(
            r#"{{"meta_version":1,"ori_version":"0.0.9","engine":"sqlite","vectors":"{mode}","format":3,"generation":"0123456789abcdef0123456789abcdef"}}
"#
        );
        fs::write(&marker, &bytes)?;
        let options = SearchOptions {
            engine: Backend::Sqlite,
            vectors,
        };
        assert_eq!(options.semantic(), mode == "usearch");
        let metadata = Metadata::read(&marker)?.unwrap();
        initialize(&dir, &metadata)?;
        let (db, generation) = prepare(&dir, options)?;
        assert_eq!(generation, metadata.generation);
        assert_eq!(fs::read_to_string(&marker)?, bytes);
        assert_eq!(
            db.query_row("SELECT metadata FROM cache_identity", [], |row| row
                .get::<_, String>(0))?,
            bytes.trim_end()
        );
    }
    Ok(())
}

#[test]
fn interrupted_initialization_does_not_block_reuse_or_delete_unknown_files() -> Result<()> {
    let (_root, home, dir) = cache_paths()?;
    let options = SearchOptions::default();
    let (db, generation) = prepare(&dir, options)?;
    drop(db);
    let pending = home.join(format!("{INACTIVE}{}", "c".repeat(32)));
    fs::create_dir(&pending)?;
    let path = pending.join(DATABASE);
    Connection::open(&path)?.execute_batch("CREATE TABLE projects(project TEXT)")?;
    let original = fs::read(&path)?;
    for _ in 0..2 {
        assert_eq!(prepare(&dir, options)?.1, generation);
        assert_eq!(fs::read(&path)?, original);
    }
    Ok(())
}

#[test]
fn index_written_by_another_package_version_is_reused() -> Result<()> {
    let (_root, home, dir) = cache_paths()?;
    let options = SearchOptions::default();
    let written = Metadata {
        ori_version: "0.0.9".into(),
        ..Metadata::current(options, "b".repeat(32))
    };
    initialize(&dir, &written)?;
    written.publish(&home, &None)?;
    Connection::open(dir.join(DATABASE))?
        .execute("INSERT INTO projects(project,seq) VALUES('resume',42)", [])?;
    let (db, generation) = prepare(&dir, options)?;
    assert_eq!(generation, written.generation);
    assert!(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM projects WHERE seq=42)",
        [],
        |row| row.get::<_, bool>(0)
    )?);
    Ok(())
}

#[test]
fn interrupted_publication_restarts_only_from_matching_identities() -> Result<()> {
    for stage in 0..=3 {
        let (_root, home, dir) = cache_paths()?;
        let options = SearchOptions::default();
        let (db, original) = prepare(&dir, options)?;
        db.execute("INSERT INTO projects(project,seq) VALUES('resume',42)", [])?;
        drop(db);
        let marker = Metadata::read(&home.join(MARKER))?;
        let next = Metadata::current(options, "a".repeat(32));
        let staged = home.join(format!("{INACTIVE}{}", next.generation));
        initialize(&staged, &next)?;
        if stage >= 1 {
            move_directory(&dir, &home.join(format!("{INACTIVE}{original}")))?;
        }
        if stage >= 2 {
            move_directory(&staged, &dir)?;
        }
        if stage >= 3 {
            next.publish(&home, &marker)?;
        }
        let (db, generation) = prepare(&dir, options)?;
        assert_eq!(generation == original, stage == 0);
        assert_eq!(generation == next.generation, stage == 3);
        assert_eq!(
            db.query_row(
                "SELECT EXISTS(SELECT 1 FROM projects WHERE seq=42)",
                [],
                |row| row.get::<_, bool>(0)
            )?,
            stage == 0
        );
        assert_eq!(Metadata::read(&home.join(MARKER))?, inspect(&dir, true)?);
        assert!(!staged.exists());
        assert!(!home.join(format!("{INACTIVE}{original}")).exists());
    }
    Ok(())
}

#[test]
fn foreign_databases_and_unsafe_paths_are_preserved() -> Result<()> {
    let (_root, home, dir) = cache_paths()?;
    let options = SearchOptions::default();
    fs::create_dir(&dir)?;
    let db = dir.join(DATABASE);
    Connection::open(&db)?
        .execute_batch("PRAGMA application_id=100; CREATE TABLE important(data);")?;
    let original = fs::read(&db)?;
    assert!(prepare(&dir, options).is_err());
    assert_eq!(fs::read(&db)?, original);
    let protected = home.join("ledger.db");
    fs::rename(&db, &protected)?;
    for path in [
        db,
        dir.join("text"),
        dir.join("corpus.db-wal"),
        home.join(MARKER),
    ] {
        symlink(&protected, &path)?;
        assert!(prepare(&dir, options).is_err());
        assert!(path.is_symlink());
        fs::remove_file(&path)?;
        fs::hard_link(&protected, &path)?;
        assert!(prepare(&dir, options).is_err());
        fs::remove_file(path)?;
        assert_eq!(fs::read(&protected)?, original);
    }
    Ok(())
}

#[test]
fn incompatible_active_schemas_are_preserved() -> Result<()> {
    for (vectors, change) in [
        (
            Vectors::Off,
            "ALTER TABLE search_owners ADD COLUMN unexpected TEXT",
        ),
        (Vectors::Off, "DROP INDEX files_pending"),
        (
            Vectors::Off,
            "PRAGMA application_id=0; PRAGMA user_version=0",
        ),
        (Vectors::Usearch, "DROP TABLE semantic_jobs"),
        (Vectors::Usearch, "DROP TRIGGER embedding_removed"),
        (Vectors::Usearch, "DROP TABLE graph_checkpoint"),
    ] {
        let (_root, home, dir) = cache_paths()?;
        let options = SearchOptions {
            vectors,
            ..SearchOptions::default()
        };
        let (db, _) = prepare(&dir, options)?;
        db.execute_batch(change)?;
        drop(db);
        let path = dir.join(DATABASE);
        let before = fs::read(&path)?;
        let marker = fs::read(home.join(MARKER))?;
        assert!(prepare(&dir, options).is_err(), "{change}");
        assert_eq!(fs::read(path)?, before);
        assert_eq!(fs::read(home.join(MARKER))?, marker);
    }
    Ok(())
}

#[test]
fn tags_retire_only_matching_format_two_caches() -> Result<()> {
    for (version, format, tampered) in [
        (2, 2, false),
        (2, 2, true),
        (2, 3, false),
        (3, 2, false),
        (4, 4, false),
    ] {
        let (_root, home, dir) = cache_paths()?;
        let options = SearchOptions::default();
        let (db, old) = prepare(&dir, options)?;
        let previous = Metadata::read(&home.join(MARKER))?;
        let marker = Metadata {
            format,
            ..Metadata::current(options, old.clone())
        };
        marker.publish(&home, &previous)?;
        db.execute(
            "UPDATE cache_identity SET metadata=?",
            [serde_json::to_string(&marker)?],
        )?;
        db.pragma_update(None, "user_version", version)?;
        if version == 2 {
            db.execute_batch("DROP TABLE IF EXISTS search_owner_tags")?;
        }
        if tampered {
            db.execute_batch("DROP INDEX files_pending")?;
        }
        drop(db);
        if version == 2 && format == 2 && !tampered {
            let (db, new) = prepare(&dir, options)?;
            assert_ne!(old, new);
            assert!(!home.join(format!("{INACTIVE}{old}")).exists());
            assert_eq!(
                db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?,
                3
            );
        } else {
            let before = fs::read(dir.join(DATABASE))?;
            assert!(prepare(&dir, options).is_err());
            assert_eq!(fs::read(dir.join(DATABASE))?, before);
        }
    }
    Ok(())
}

#[test]
fn existing_connections_reject_missing_or_redirected_files() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let folder = tmp.path();
    let db = folder.join(DATABASE);
    let other = folder.join("other.db");
    assert!(connection::writer(folder).is_err());
    assert!(!db.exists());
    Connection::open(&other)?.execute_batch("CREATE TABLE untouched(data)")?;
    let before = fs::read(&other)?;
    symlink(&other, &db)?;
    assert!(connection::writer(folder).is_err());
    assert!(connection::reader(folder).is_err());
    assert_eq!(fs::read(&other)?, before);
    Ok(())
}
