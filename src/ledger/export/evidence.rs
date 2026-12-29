use super::archive;
use super::read::{Selection, Source};
use crate::{
    error::OriError,
    export::ExportFormat,
    filesystem::project_data,
    ledger::{
        Containing, Ledger,
        artifacts::{self, files},
        containing_project,
    },
};
use anyhow::{Context, Result, ensure};
use rusqlite::Connection;
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    io::Write,
    os::unix::fs::MetadataExt,
    path::Path,
};
use zip::ZipWriter;

#[derive(Default)]
pub(super) struct Inventory {
    pub files: BTreeMap<i64, Evidence>,
    pub findings: HashMap<i64, i64>,
    pub events: HashMap<i64, i64>,
    pub unavailable: Vec<String>,
}

#[derive(Serialize)]
pub(super) struct Evidence {
    pub id: String,
    pub owner: Option<String>,
    pub name: String,
    pub revision: i64,
    pub current: bool,
    pub source: String,
    pub location: String,
    pub size: Option<u64>,
    pub sha256: Option<String>,
    pub author: Value,
    pub recorded_at: Value,
    pub pins: Vec<Pin>,
    pub path: Option<String>,
}

#[derive(Serialize)]
pub(super) struct Pin {
    pub task: String,
    pub event: Option<i64>,
}

impl Source<'_> {
    pub fn evidence(&self, selection: &Selection, format: ExportFormat) -> Result<Inventory> {
        let mut inventory = Inventory::default();
        let mut names = self
            .db
            .prepare("SELECT revision FROM artifact_names WHERE owner=? ORDER BY name")?;
        let mut pins = self.db.prepare(
            "SELECT e.id,coalesce(json_extract(m.pin,'$.name'),json_extract(e.event,'$.artifact.name')),
                    min(a.version),count(a.version)
             FROM work_events e LEFT JOIN moved_event_pins m ON m.event=e.id
             LEFT JOIN event_artifacts a ON a.event=e.id
             WHERE e.owner=?1 GROUP BY e.id HAVING count(a.version)>0 OR
                    coalesce(m.pin,json_extract(e.event,'$.artifact')) IS NOT NULL
             UNION ALL
             SELECT NULL,json_extract(n.data,'$.finding.artifact.name'),min(a.version),count(a.version)
             FROM work_nodes n LEFT JOIN finding_artifacts a ON a.owner=n.id WHERE n.id=?1
             GROUP BY n.id HAVING count(a.version)>0 OR json_extract(n.data,'$.finding.artifact') IS NOT NULL"
        )?;
        for task in &selection.nodes {
            self.check()?;
            for revision in names.query_map([task.owner], |row| row.get(0))? {
                self.check()?;
                inventory.include(self.db, revision?)?;
            }
            let mut rows = pins.query([task.owner])?;
            while let Some(row) = rows.next()? {
                self.check()?;
                let event: Option<i64> = row.get(0)?;
                let name: Option<String> = row.get(1)?;
                if row.get::<_, usize>(3)? != 1 {
                    let message = format!(
                        "{} has unavailable or ambiguous evidence for {}.",
                        task.id,
                        name.as_deref().unwrap_or("an unnamed file")
                    );
                    ensure!(
                        format == ExportFormat::Summary,
                        OriError::invalid_input(
                            message,
                            "Restore the original project evidence or choose Summary."
                        )
                    );
                    inventory.unavailable.push(message);
                    continue;
                }
                let version = row.get(2)?;
                let file = inventory.include(self.db, version)?;
                ensure!(
                    format != ExportFormat::Snapshot || file.source == "stored",
                    OriError::invalid_input(
                        format!(
                            "{} pins linked file {}. Its original bytes cannot be verified.",
                            task.id, file.name
                        ),
                        "Choose Handoff for current linked content or attach stored evidence."
                    )
                );
                file.pins.push(Pin {
                    task: task.id.clone(),
                    event,
                });
                if let Some(id) = event {
                    inventory.events.insert(id, version);
                } else {
                    inventory.findings.insert(task.owner, version);
                }
            }
        }
        Ok(inventory)
    }
}

impl Inventory {
    fn include(&mut self, db: &Connection, version: i64) -> Result<&mut Evidence> {
        use std::collections::btree_map::Entry;
        let number = self.files.len() + 1;
        let vacant = match self.files.entry(version) {
            Entry::Occupied(row) => return Ok(row.into_mut()),
            Entry::Vacant(vacant) => vacant,
        };
        let mut query = db.prepare_cached(
            "SELECT v.owner,t.public_id,v.name,coalesce(m.number,v.revision),v.source,v.location,
                    v.size,v.sha256,n.revision IS NOT NULL FROM artifact_versions v
             LEFT JOIN artifact_move_ids m ON m.revision=v.revision
             LEFT JOIN task_ids t ON t.owner=v.owner
             LEFT JOIN artifact_names n ON n.owner=v.owner AND n.name=v.name AND n.revision=v.revision
             WHERE v.revision=?",
        )?;
        let mut rows = query.query([version])?;
        let row = rows
            .next()?
            .context("conflict: missing evidence revision")?;
        let owner: i64 = row.get(0)?;
        let public: Option<String> = row.get(1)?;
        let name: String = row.get(2)?;
        ensure!(
            owner == 0 || public.is_some(),
            "conflict: missing owner of {name}"
        );
        let revision = row.get(3)?;
        let (author, recorded_at) = artifacts::change_author(db, owner, &name, revision)?;
        Ok(vacant.insert(Evidence {
            id: format!("file-{number}"),
            owner: public,
            name,
            revision,
            source: row.get(4)?,
            location: row.get(5)?,
            size: row.get(6)?,
            sha256: row.get(7)?,
            current: row.get(8)?,
            author,
            recorded_at,
            pins: Vec::new(),
            path: None,
        }))
    }

    pub fn capture(
        &mut self,
        ledger: &Ledger,
        project: &str,
        zip: &mut ZipWriter<impl Write + std::io::Seek>,
        source: &Source<'_>,
    ) -> Result<()> {
        for (index, file) in self.files.values_mut().enumerate() {
            source.check()?;
            if file.source == "linked" && url::Url::parse(&file.location).is_ok() {
                continue;
            }
            let path = format!("files/{:06}/data.bin", index + 1);
            zip.start_file(&path, archive::options(file.size))?;
            let (size, sha256) = file.copy(ledger, project, zip, source).map_err(|error| {
                archive::input_error(
                    error,
                    format_args!(
                        "Cannot export {} revision {} for {}.",
                        file.name, file.revision, file.owner.as_deref().unwrap_or("project")
                    ),
                    "Restore the file, check that linked files are regular files inside this project, or choose Summary.",
                )
            })?;
            file.path = Some(path);
            file.size = Some(size);
            file.sha256 = Some(sha256);
        }
        Ok(())
    }
}

impl Evidence {
    fn copy(
        &self,
        ledger: &Ledger,
        project: &str,
        out: &mut impl Write,
        source: &Source<'_>,
    ) -> Result<(u64, String)> {
        let mut write = |_, chunk: &[u8]| {
            source.check()?;
            out.write_all(chunk).map_err(archive::write_error)?;
            Ok(())
        };
        if self.source == "stored" {
            let size = self.size.context("missing stored size")?;
            let digest = self.sha256.as_deref().context("missing stored hash")?;
            let base = project_data(Path::new(project));
            let storage = files::Files::open(&base, false)?;
            storage
                .root
                .try_lock_shared()
                .context("storage cleanup in progress")?;
            let mut file = artifacts::open_object(&base, &self.location, digest)?;
            let result = files::scan_declared(&mut file, size, &mut write)?;
            ensure!(
                result.0 == size && result.1 == digest,
                "stored file size or SHA-256 mismatch"
            );
            return Ok(result);
        }
        ensure!(self.source == "linked", "unknown artifact source");
        let location = files::absolute(Path::new(project), &self.location, false);
        let open = || -> Result<File> {
            let path = ledger.artifact_source(project, &location)?;
            ensure!(
                path.starts_with(project),
                "linked file is outside the project"
            );
            let file = ledger.open_artifact_source(path)?;
            ensure!(
                containing_project(
                    path.parent().context("missing parent directory")?,
                    &ledger.projects()?
                )? == Containing::Registered(project),
                "linked file belongs to a different project"
            );
            ensure!(file.metadata()?.nlink() == 1, "hard-linked file");
            Ok(file)
        };
        let mut file = open()?;
        let before = file.metadata()?;
        let stamp = |m: &std::fs::Metadata| {
            (
                m.dev(),
                m.ino(),
                m.len(),
                m.mtime(),
                m.mtime_nsec(),
                m.ctime(),
                m.ctime_nsec(),
            )
        };
        let result = files::scan_declared(&mut file, before.len(), write)?;
        ensure!(
            result.0 == before.len()
                && stamp(&before) == stamp(&file.metadata()?)
                && stamp(&before) == stamp(&open()?.metadata()?),
            "linked file changed during export"
        );
        Ok(result)
    }
}
