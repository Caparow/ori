use super::reader::{Indexed, Reader};
use crate::search::StaleSource;
use anyhow::Result;
use rusqlite::{Connection, params};

pub(crate) const PREFIX_CHARS: usize = 32;
const BLOCK: usize = 256 * 1024;
// UTF-8 uses at most four bytes per character. Every prefix that crosses this boundary is in the next posting.
const OVERLAP: usize = 4 * PREFIX_CHARS;
const MAX_JOBS: usize = 96;
const BYTE_BUDGET: usize = 2 * BLOCK;
const READ_BYTES: usize = BLOCK + OVERLAP + 4;

struct Job {
    row: Indexed,
    start: usize,
    bytes: Vec<u8>,
}
impl Job {
    fn base(&self) -> usize {
        self.start.saturating_sub(OVERLAP)
    }
    fn text(&self) -> Result<(&str, usize)> {
        let begin = self
            .bytes
            .iter()
            .position(|b| b & 0xc0 != 0x80)
            .unwrap_or(self.bytes.len());
        let end = (self.start - self.base() + BLOCK).min(self.bytes.len());
        let range = &self.bytes[begin..end];
        let text = match std::str::from_utf8(range) {
            Ok(s) => s,
            Err(e) if e.error_len().is_none() => std::str::from_utf8(&range[..e.valid_up_to()])?,
            Err(e) => return Err(e.into()),
        };
        Ok((text, self.base() + begin + text.len()))
    }
}

pub(super) fn batch(db: &mut Connection, reader: &mut Reader<'_>) -> Result<bool> {
    let claims = db
        .prepare_cached(
            "SELECT j.source_id,j.next_byte FROM substring_jobs j JOIN sources s ON s.id=j.source_id JOIN projects p USING(project) WHERE p.state<>'unavailable' ORDER BY j.source_id LIMIT ?",
        )?
        .query_map([MAX_JOBS], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, usize>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut jobs = Vec::new();
    let mut total = 0;
    for (id, start) in claims {
        let row = Indexed::load(db, id)?;
        let mut job = Job {
            row,
            start,
            bytes: Vec::new(),
        };
        let cost = job.row.length.saturating_sub(job.base()).min(READ_BYTES);
        if total > 0 && total + cost > BYTE_BUDGET {
            break;
        }
        match reader.range(db, &job.row, job.base(), cost) {
            Ok(bytes) => job.bytes = bytes.into_owned(),
            Err(error) if error.is::<StaleSource>() => {
                super::publication::invalidate(db, &job.row)?;
                continue;
            }
            Err(error) => return Err(error),
        }
        total += cost;
        let resume = job.row.identity.file.is_empty()
            && job.row.length > start + BLOCK
            && job.row.identity.part != "log";
        jobs.push(job);
        if resume {
            break;
        }
    }
    if jobs.is_empty() {
        return Ok(false);
    }
    let chunks = jobs
        .iter()
        .map(|job| job.text().map(|(text, next)| (job, text, next)))
        .collect::<Result<Vec<_>>>()?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    {
        let mut claim = tx.prepare(
            "INSERT INTO substring_chunks(source_id,start_byte)
            SELECT source_id,next_byte FROM substring_jobs WHERE source_id=?1 AND next_byte=?2",
        )?;
        let mut index =
            tx.prepare("INSERT INTO substrings(rowid,text) VALUES(last_insert_rowid(),?)")?;
        let mut finish = tx.prepare("DELETE FROM substring_jobs WHERE source_id=?")?;
        let mut advance = tx.prepare("UPDATE substring_jobs SET next_byte=? WHERE source_id=?")?;
        for (job, text, next) in chunks {
            if !job.row.current(&tx)? || claim.execute(params![job.row.id, job.start])? == 0 {
                continue;
            }
            index.execute([text])?;
            if next >= job.row.length {
                finish.execute([job.row.id])?;
            } else {
                advance.execute(params![next, job.row.id])?;
            }
        }
    }
    tx.commit()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    use crate::search::{Position, Record, Source, SourceReader};
    use std::fs::File;
    struct Fixture {
        disk: String,
    }
    fn body(key: &str) -> String {
        format!("Observed retry checkpoint metadata entry {key} with Unicode π and event owner 例")
    }
    impl SourceReader for Fixture {
        fn record(&self, _: &str, _: &Position, _: &str, key: &str) -> Result<Record> {
            Ok(Record {
                task: None,
                parts: [(
                    "file".into(),
                    Source {
                        disk: self.disk.clone(),
                        part: "file".into(),
                        text: body(key),
                        ..Default::default()
                    },
                )]
                .into(),
            })
        }
        fn open(&self, _: &str, path: &str, _: &str) -> Result<File> {
            Ok(File::open(path)?)
        }
    }
    fn schema(db: &Connection) -> Result<()> {
        db.execute_batch(include_str!("schema.sql"))?;
        db.execute_batch(include_str!("substrings.sql"))?;
        db.execute("INSERT INTO projects(project) VALUES('p')", [])?;
        Ok(())
    }
    #[test]
    fn spooled_unicode_substrings_resume_across_transactions() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("index.db");
        let text = "č".repeat(BLOCK / 2 - 1) + "前缀abcdefghij終行\nregex";
        let digest = crate::records::digest(&text);
        let name = format!("{digest}.txt");
        let file = temp.path().join(&name);
        std::fs::write(&file, &text)?;
        let stamp = super::super::reader::stamp(&file.metadata()?);
        let fixture = Fixture {
            disk: file.to_str().unwrap().into(),
        };
        {
            let mut db = Connection::open(&path)?;
            schema(&db)?;
            db.execute("INSERT INTO sources(id,project,family,source_key,part,owner,kind,revision,byte_len,digest,state,disk_path,spool,snapshot_stamp,fingerprint)
                VALUES(7,'p','artifact','7','file',0,'file','',?1,?2,'ready',?3,?4,?5,?5)",params![text.len(),digest,fixture.disk,name,stamp])?;
            db.execute("INSERT INTO substring_jobs(source_id) VALUES(7)", [])?;
            assert!(batch(&mut db, &mut Reader::new(&fixture, temp.path()))?);
            let offset: usize = db.query_row(
                "SELECT next_byte FROM substring_jobs WHERE source_id=7",
                [],
                |r| r.get(0),
            )?;
            assert!(offset > 0 && offset < text.len() && text.is_char_boundary(offset));
        }
        let mut db = Connection::open(&path)?;
        assert!(batch(&mut db, &mut Reader::new(&fixture, temp.path()))?);
        assert!(!batch(&mut db, &mut Reader::new(&fixture, temp.path()))?);
        let found: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM substrings WHERE substrings MATCH ?)",
            [r#""č前缀abc""#],
            |r| r.get(0),
        )?;
        assert!(found);
        Ok(())
    }

    #[test]
    #[ignore = "fixed-work on-disk SQLite throughput benchmark"]
    fn substring_backfill_throughput() -> Result<()> {
        const ROWS: i64 = 4096;
        for trial in 1..=3 {
            let temp = tempfile::tempdir()?;
            let mut conn = Connection::open(temp.path().join("bench.db"))?;
            schema(&conn)?;
            let fixture = Fixture {
                disk: String::new(),
            };
            let tx = conn.transaction()?;
            for id in 1..=ROWS {
                let text = body(&id.to_string());
                tx.execute("INSERT INTO sources(id,project,family,source_key,part,owner,kind,revision,byte_len,digest,state)
                    VALUES(?1,'p','entry',?1,'file',0,'entry','',?2,?3,'ready')",params![id,text.len(),crate::records::digest(&text)])?;
                tx.execute("INSERT INTO substring_jobs(source_id) VALUES(?)", [id])?;
            }
            tx.commit()?;
            let start = Instant::now();
            let mut batches = 0;
            while batch(&mut conn, &mut Reader::new(&fixture, temp.path()))? {
                batches += 1;
                assert!(
                    batches <= ROWS,
                    "still indexing {ROWS} rows after {batches} batches"
                );
            }
            let elapsed = start.elapsed();
            let matches: i64 = conn.query_row(
                "SELECT count(*) FROM substrings WHERE substrings MATCH 'checkpoint'",
                [],
                |r| r.get(0),
            )?;
            assert_eq!(matches, ROWS);
            eprintln!(
                "substring_backfill trial={trial} rows={ROWS} batches={batches} seconds={:.6}",
                elapsed.as_secs_f64()
            );
        }
        Ok(())
    }
}
