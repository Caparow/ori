use crate::{
    browser::{self, shutdown},
    ledger::{Ledger, state_dir},
    store::Store,
};
use anyhow::Result;
use std::net::Ipv4Addr;

fn parse_artifact_roots(roots: &std::ffi::OsStr) -> Result<Vec<std::path::PathBuf>> {
    std::env::split_paths(roots)
        .filter(|path| !path.as_os_str().is_empty())
        .map(|path| {
            anyhow::ensure!(
                path.is_absolute(),
                "ORI_ARTIFACT_ROOTS entry {} must be an absolute path",
                path.display()
            );
            Ok(path)
        })
        .collect()
}

#[test]
fn artifact_roots_skip_empty_entries_and_reject_relative_paths() {
    let roots = parse_artifact_roots(std::ffi::OsStr::new(":/one::/two:")).unwrap();
    assert_eq!(roots, ["/one", "/two"].map(std::path::PathBuf::from));
    assert!(
        parse_artifact_roots(std::ffi::OsStr::new(""))
            .unwrap()
            .is_empty()
    );
    let error = parse_artifact_roots(std::ffi::OsStr::new("/one:relative/dir")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "ORI_ARTIFACT_ROOTS entry relative/dir must be an absolute path"
    );
}

pub async fn serve(
    port: u16,
    search: crate::search::SearchOptions,
    mut artifact_roots: Vec<std::path::PathBuf>,
) -> Result<()> {
    if let Some(roots) = std::env::var_os("ORI_ARTIFACT_ROOTS") {
        artifact_roots.extend(parse_artifact_roots(&roots)?);
    }
    let semantic_fix = (!search.semantic()).then_some(crate::search::SearchOptions::SEMANTIC_FIX);
    let factory = search.factory();
    // SAFETY: serve starts once, before opening any SQLite connection or starting ledger workers.
    // Ori does not use SQLite's process-wide allocation counters or heap limits.
    let status =
        unsafe { rusqlite::ffi::sqlite3_config(rusqlite::ffi::SQLITE_CONFIG_MEMSTATUS, 0_i32) };
    anyhow::ensure!(
        status == rusqlite::ffi::SQLITE_OK,
        "configure SQLite allocation statistics: {status}"
    );
    use tokio::signal::unix::{SignalKind, signal};
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    let port = listener.local_addr()?.port();
    let store = Store::with_search(
        Ledger::open(state_dir()?)?.with_artifact_roots(artifact_roots)?,
        factory,
    );
    store.start_search()?;
    let (shutdown, stopping) = tokio::sync::watch::channel(false);
    let listener = shutdown::ServerSocket(listener, stopping.clone());
    let app = browser::router(port, store, semantic_fix, stopping)
        .into_make_service_with_connect_info::<shutdown::Dispatched>();
    eprintln!("Ori listening on {}/", crate::daemon::origin(port));
    let drain = shutdown.clone();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = interrupt.recv() => {},
                _ = terminate.recv() => {},
            }
            shutdown.send_replace(true);
        })
        .await?;
    // Upgraded WebSockets outlive hyper and retain a receiver until admitted work finishes.
    drain.closed().await;
    Ok(())
}
