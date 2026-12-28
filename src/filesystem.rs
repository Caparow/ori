use anyhow::{Context, Result, ensure};
use rustix::fs::{self, Mode, OFlags};
use std::{
    fs::File,
    path::{Path, PathBuf},
};

pub(crate) fn project_data(project: &Path) -> PathBuf {
    project.join(".ori")
}

pub(crate) fn directory(path: &std::path::Path, missing_ok: bool) -> Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(md) => ensure!(
            md.is_dir(),
            "expected a physical directory: {}",
            path.display()
        ),
        Err(e) if missing_ok && e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

pub(crate) fn physical_directory(path: &Path) -> Result<File> {
    walk_directory(path, |_| Ok(()))
}

pub(crate) fn walk_directory(path: &Path, check: impl Fn(&File) -> Result<()>) -> Result<File> {
    let mut dir = File::open(if path.is_absolute() { "/" } else { "." })?;
    check(&dir)?;
    for component in path.components() {
        match component {
            std::path::Component::Normal(name) => {
                dir = fs::openat(
                    &dir,
                    name,
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .with_context(|| {
                    format!(
                        "cannot open directory without following links: {}",
                        path.display()
                    )
                })?
                .into();
                check(&dir)?;
            }
            std::path::Component::CurDir | std::path::Component::RootDir => (),
            _ => anyhow::bail!("invalid directory path: {}", path.display()),
        }
    }
    Ok(dir)
}

pub(crate) fn physical_file(path: &Path) -> Result<File> {
    let dir = physical_directory(path.parent().context("missing file directory")?)?;
    let file = open_file(dir, path)?;
    ensure!(
        file.metadata()?.is_file(),
        "expected regular file: {}",
        path.display()
    );
    Ok(file)
}

pub(crate) fn open_file(dir: File, path: &Path) -> Result<File> {
    let file: File = fs::openat(
        &dir,
        path.file_name().context("missing filename")?,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .with_context(|| {
        format!(
            "cannot open regular file without following links: {}",
            path.display()
        )
    })?
    .into();
    Ok(file)
}
