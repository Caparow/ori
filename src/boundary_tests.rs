use crate::client_transfer::{FileTransfer, OperationClient, transfer_file};
use anyhow::Result;
use serde_json::{Map, Value, json};

#[test]
fn physical_paths() -> Result<()> {
    use crate::filesystem::{directory, physical_directory, physical_file};
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let missing = root.join("absent");
    directory(&missing, true)?;
    assert!(directory(&missing, false).is_err());
    assert!(physical_directory(&missing).is_err());
    std::fs::write(root.join("file"), b"ok")?;
    symlink(&root, root.join("alias"))?;
    symlink(root.join("file"), root.join("link"))?;
    assert!(directory(&root.join("alias"), true).is_err());
    assert!(physical_file(&root.join("alias/file")).is_err());
    assert!(physical_file(&root.join("link")).is_err());
    assert_eq!(physical_file(&root.join("file"))?.metadata()?.len(), 2);
    Ok(())
}

#[tokio::test]
async fn download_failure_preserves_destination_and_removes_temporary_file() -> Result<()> {
    struct Source<'a>(&'a std::path::Path, bool);
    impl OperationClient for Source<'_> {
        async fn operation(&self, name: &str, args: Map<String, Value>) -> Result<Value> {
            use sha2::{Digest, Sha256};
            let digest = crate::records::hex(&Sha256::digest(b"ok"));
            match name {
                "artifact_show" => {
                    Ok(json!({"project":"/project","sha256":digest,"size":2,"revision":1}))
                }
                "artifact_read" if self.1 && args["offset"] == 0 => Ok(
                    json!({"project":"/project","offset":0,"size":2,"sha256":digest,"bytes_base64":"bw==","next_offset":1}),
                ),
                "artifact_read" if self.1 => anyhow::bail!("interrupted"),
                "artifact_read" => {
                    std::fs::write(self.0, b"existing")?;
                    Ok(
                        json!({"project":"/project","offset":0,"size":2,"sha256":digest,"bytes_base64":"b2s=","eof":true}),
                    )
                }
                _ => unreachable!(),
            }
        }
    }
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let path = root.join("copy");
    for interrupted in [true, false] {
        let err = transfer_file(
            &Source(&path, interrupted),
            "/project".into(),
            FileTransfer::SaveArtifact,
            Map::new(),
            &path,
        )
        .await
        .unwrap_err();
        if interrupted {
            assert_eq!(err.to_string(), "interrupted");
            assert_eq!(root.read_dir()?.count(), 0);
        } else {
            assert_eq!(
                err.to_string(),
                format!("publish verified download {}", path.display())
            );
            assert_eq!(std::fs::read(&path)?, b"existing");
            assert_eq!(root.read_dir()?.count(), 1);
        }
    }
    Ok(())
}

#[test]
fn tag_length_and_syntax() -> Result<()> {
    use crate::vocabulary::normalize_tags;
    assert_eq!(normalize_tags(&["A".repeat(48)])?, ["a".repeat(48)]);
    assert!(normalize_tags(&["A".repeat(49)]).is_err());
    assert!(normalize_tags(&["#API".into()]).is_err());
    Ok(())
}

#[test]
fn project_read_and_connection_envelopes() {
    use crate::error::OriError;
    let raw = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CANTOPEN),
        Some("unreadable".into()),
    );
    let error = OriError::project_read(raw.into());
    assert_eq!(error.status().as_u16(), 503);
    assert_eq!(
        json!(error),
        json!({"code":"project_unavailable","message":"Cannot read the project: unreadable: Error code 14: unable to open database file","cause":"unreadable: Error code 14: unable to open database file","fix":"Check the project folder, restore access and refresh."})
    );
    let error = OriError::unreachable(12345);
    assert_eq!(error.status().as_u16(), 503);
    assert_eq!(
        json!(error),
        json!({"code":"daemon_unreachable","message":"Cannot connect to Ori at 127.0.0.1:12345.","fix":"Start the daemon with `ori serve` and check the selected port."})
    );
}
