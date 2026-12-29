mod archive;
mod evidence;
mod markdown;
mod read;
mod snapshot;
#[cfg(test)]
mod tests;

use super::Ledger;
use crate::export::{ExportFormat, ExportRequest};
use anyhow::{Context, Result, ensure};
use read::Source;
use std::{
    fs::File,
    io::{BufWriter, Seek, Write},
};
use zip::ZipWriter;

impl Ledger {
    pub(crate) fn export_tasks(
        &self,
        request: &ExportRequest,
        cancelled: impl Fn() -> bool,
    ) -> Result<File> {
        ensure!(
            !request.items.is_empty(),
            "invalid_argument: select at least one task"
        );
        let project = &request.project;
        ensure!(
            Self::canonical_project(project)? == *project,
            "invalid_argument: use the registered project path"
        );
        let file = self.read_native(project, |db| {
            let source = Source {
                db,
                cancelled: &cancelled,
            };
            let selection = source.selection(request)?;
            let mut inventory = source.evidence(&selection, request.format)?;
            let mut out = tempfile::tempfile().context("cannot create export file")?;
            if request.format == ExportFormat::Summary {
                let mut text = BufWriter::new(&mut out);
                markdown::write(&mut text, request, &source, &selection, &inventory)?;
                text.flush()?;
            } else {
                let mut zip = ZipWriter::new(&mut out);
                inventory.capture(self, project, &mut zip, &source)?;
                let snapshot = request.format == ExportFormat::Snapshot;
                let name = if snapshot {
                    "snapshot.jsonl"
                } else {
                    "handoff.md"
                };
                zip.start_file(name, archive::options(None))?;
                {
                    let mut text = BufWriter::new(&mut zip);
                    if snapshot {
                        snapshot::write(&mut text, project, &source, &selection, &inventory)?;
                    } else {
                        markdown::write(&mut text, request, &source, &selection, &inventory)?;
                    }
                    text.flush()?;
                }
                zip.finish()?;
            }
            out.flush()?;
            out.rewind()?;
            Ok(out)
        })?;
        ensure!(!cancelled(), "conflict: export cancelled");
        Ok(file)
    }
}
