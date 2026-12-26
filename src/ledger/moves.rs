use super::{
    Ledger,
    database::{self, Role},
    project_data, search, work,
};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::Value;
use std::{fs::File, path::Path};

const UNCLAIMED_RECEIPT: i64 = 2;
const PARTICIPANT: &str = "CREATE TABLE subtree_move(slot INTEGER PRIMARY KEY CHECK(slot=1),job TEXT NOT NULL,phase TEXT NOT NULL,result TEXT)";
pub(super) const JOURNAL: &str = "CREATE TABLE subtree_moves(id TEXT PRIMARY KEY,source TEXT NOT NULL,destination TEXT NOT NULL,arguments TEXT NOT NULL,request_key TEXT,committed INTEGER NOT NULL DEFAULT 0,source_generation INTEGER,dest_generation INTEGER,done INTEGER NOT NULL DEFAULT 0,UNIQUE(source,request_key))";

pub(super) fn schema(db: &Connection) -> Result<()> {
    db.execute_batch(PARTICIPANT)?;
    db.execute_batch(
        "CREATE TABLE subtree_move_receipts(job TEXT PRIMARY KEY,result TEXT NOT NULL)",
    )?;
    Ok(())
}
#[derive(Debug)]
pub(super) struct PendingMove(String);

impl std::fmt::Display for PendingMove {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "move_in_progress: {}", self.0)
    }
}

impl std::error::Error for PendingMove {}

pub(super) fn available(db: &Connection) -> Result<()> {
    let id: Option<String> = db
        .query_row("SELECT job FROM subtree_move WHERE slot=1", [], |r| {
            r.get(0)
        })
        .optional()?;
    if let Some(id) = id {
        return Err(PendingMove(id).into());
    }
    Ok(())
}
fn reserve(db: &mut Connection, id: &str, project: &str, minimum: i64) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;

    let existing: Option<String> = tx
        .query_row("SELECT job FROM subtree_move WHERE slot=1", [], |r| {
            r.get(0)
        })
        .optional()?;
    if let Some(existing) = existing {
        ensure!(existing == id, "move_in_progress: {existing}");
    } else {
        database::registered_generation(&tx, project, minimum)?;
        tx.execute("INSERT INTO subtree_move VALUES(1,?,'prepared',NULL)", [id])?;
    }
    tx.commit()?;
    Ok(())
}

fn generation(db: &Connection) -> Result<()> {
    search::advance_generation(db)?;
    Ok(())
}

fn saved(db: &Connection, id: &str) -> Result<Value> {
    let data: String = db.query_row(
        "SELECT result FROM subtree_move_receipts WHERE job=?",
        [id],
        |r| r.get(0),
    )?;
    Ok(serde_json::from_str(&data)?)
}

impl Ledger {
    pub(super) fn recover_moves(&self) -> Result<()> {
        let home = self.home(false)?;
        let mut q = home.prepare("SELECT id FROM subtree_moves WHERE done=0 ORDER BY rowid")?;
        let jobs = q
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for id in jobs {
            if let Err(e) = self.resume_move(&id) {
                eprintln!("Move {id} recovery: {e:#}");
            }
        }
        Ok(())
    }

    fn resume_move(&self, id: &str) -> Result<()> {
        let home = self.home(true)?;
        let row = home
            .query_row(
                "SELECT source,destination,arguments FROM subtree_moves WHERE id=? AND done=0",
                [id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()?;
        if let Some((src, dst, args)) = row {
            let _guards = self.move_guards(&src, &dst)?;
            if home.query_row(
                "SELECT EXISTS(SELECT 1 FROM subtree_moves WHERE id=? AND done=0)",
                [id],
                |r| r.get::<_, bool>(0),
            )? {
                self.finish_move(&home, id, &src, &dst, &serde_json::from_str(&args)?, false)?;
            }
        }
        Ok(())
    }

    pub(super) fn with_move_recovery<T, F>(
        &self,
        f: F,
        mut access: impl FnMut(&mut Option<F>) -> Result<T>,
    ) -> Result<T> {
        let mut f = Some(f);
        match access(&mut f) {
            Err(error) if f.is_some() && self.resume_blocked(&error) => access(&mut f),
            result => result,
        }
    }

    fn resume_blocked(&self, error: &anyhow::Error) -> bool {
        let Some(pending) = error.downcast_ref::<PendingMove>() else {
            return false;
        };
        match self.resume_move(&pending.0) {
            Ok(()) => true,
            Err(reason) => {
                eprintln!("Move {} recovery: {reason:#}", pending.0);
                false
            }
        }
    }

    fn move_guards(&self, src: &str, dst: &str) -> Result<Vec<File>> {
        let mut participants = [self.base(src)?, self.base(dst)?];
        participants.sort();
        let mut guards = Vec::new();
        for base in participants {
            let guard = File::options()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .custom_flags(libc::O_NOFOLLOW)
                .open(base.join(".ori-move.lock"))?;
            guard.lock()?;
            guards.push(guard);
        }
        Ok(guards)
    }

    pub(super) fn move_project(&self, src: &str, dst: &str, args: &Value) -> Result<Value> {
        match self.try_move_project(src, dst, args) {
            Err(error) if self.resume_blocked(&error) => self.try_move_project(src, dst, args),
            result => result,
        }
    }

    fn try_move_project(&self, src: &str, dst: &str, args: &Value) -> Result<Value> {
        self.known(src)?;
        self.known(dst)?;
        let _guards = self.move_guards(src, dst)?;
        let mut home = self.home(true)?;

        let key = super::native::check_request_key(args["request_key"].as_str())?;
        let args_text = args.to_string();
        let job = home
            .query_row(
                "SELECT id,arguments,done FROM subtree_moves WHERE source=?1 AND
                   (request_key=?2 OR (?2 IS NULL AND request_key IS NULL AND done IN (0,?4) AND arguments=?3))",
                params![src, key, args_text,UNCLAIMED_RECEIPT],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                    ))
                },
            )
            .optional()?;
        let id = if let Some((id, prior, done)) = job {
            ensure!(
                prior == args_text,
                "conflict: request key reused with different arguments"
            );
            if done != 0 {
                let db =
                    database::open(&project_data(Path::new(dst)), Role::Project, false, false)?;
                let receipt = saved(&db, &id)?;
                if done == UNCLAIMED_RECEIPT {
                    home.execute("UPDATE subtree_moves SET done=1 WHERE id=?", [&id])?;
                }
                return Ok(receipt);
            }
            id
        } else {
            let id = crate::records::random_token();
            let tx = home.transaction_with_behavior(TransactionBehavior::Immediate)?;
            for project in [src, dst] {
                ensure!(
                    database::home_generation(&tx, project)?.is_some_and(|n| n > 0),
                    "unregistered_project: {project}"
                );
            }
            tx.execute("INSERT INTO subtree_moves(id,source,destination,arguments,request_key) VALUES(?,?,?,?,?)",params![id,src,dst,args_text,key])?;
            tx.commit()?;
            id
        };
        self.finish_move(&home, &id, src, dst, args, true)
    }

    fn finish_move(
        &self,
        home: &Connection,
        id: &str,
        src: &str,
        dst: &str,
        args: &Value,
        claimed: bool,
    ) -> Result<Value> {
        let source = project_data(Path::new(src));
        let target = project_data(Path::new(dst));
        let mut a = database::open(&source, Role::Project, true, false).map_err(|error| {
            crate::error::OriError::project_storage(error, src, crate::error::Access::Write)
        })?;
        let mut b = database::open(&target, Role::Project, true, false).map_err(|error| {
            crate::error::OriError::project_storage(error, dst, crate::error::Access::Write)
        })?;
        let committed: bool = home.query_row(
            "SELECT committed FROM subtree_moves WHERE id=?",
            [id],
            |r| r.get(0),
        )?;
        if !committed {
            let prepare = (|| -> Result<String> {
                if let Some(installed) = b
                    .query_row("SELECT result FROM subtree_move WHERE job=?", [id], |r| {
                        r.get::<_, Option<String>>(0)
                    })
                    .optional()?
                    .flatten()
                {
                    return Ok(installed);
                }
                // An interrupted preparation has made no authoritative changes.
                for db in [&a, &b] {
                    db.execute(
                        "DELETE FROM subtree_move WHERE job=? AND phase='prepared'",
                        [id],
                    )?;
                }
                // The participant locks are already held. Inspect each project in its own snapshot.
                let tx = a.transaction()?;
                database::registered_generation(&tx, src, self.known(src)?)?;
                let staged = work::transfer::source(&tx, args)?;
                tx.commit()?;
                let tx = b.transaction()?;
                database::registered_generation(&tx, dst, self.known(dst)?)?;
                work::transfer::validate_destination(&tx, args)?;
                tx.commit()?;

                work::transfer::objects(&source, &target, &staged)?;
                for (conn, project) in if src < dst {
                    [(&mut a, src), (&mut b, dst)]
                } else {
                    [(&mut b, dst), (&mut a, src)]
                } {
                    reserve(conn, id, project, self.known(project)?)?;
                }
                let branch = work::transfer::source(&a, args)?;
                ensure!(
                    staged == branch,
                    "conflict: source subtree changed during transfer"
                );
                work::transfer::validate_destination(&b, args)?;

                // Exercise source projection and referential checks before the destination decision.
                let preflight = a.transaction_with_behavior(TransactionBehavior::Immediate)?;
                work::transfer::remove(&preflight)?;
                preflight.rollback()?;
                b.execute(
                    "ATTACH DATABASE ? AS prior",
                    [source
                        .join(database::NAME)
                        .to_str()
                        .context("invalid source path")?],
                )?;
                let tx = b.transaction_with_behavior(TransactionBehavior::Immediate)?;
                let moved = work::transfer::install(&tx, src, dst, args, &branch)?.to_string();

                tx.execute(
                    "INSERT INTO subtree_move_receipts VALUES(?,?)",
                    params![id, moved],
                )?;
                generation(&tx)?;
                tx.execute(
                    "UPDATE subtree_move SET phase='installed',result=? WHERE job=?",
                    params![moved, id],
                )?;
                tx.commit()?;
                b.execute_batch("DETACH DATABASE prior")?;
                Ok(moved)
            })();
            match prepare {
                Ok(_) => (),
                Err(error) => {
                    let installed = b
                        .query_row("SELECT result FROM subtree_move WHERE job=?", [id], |r| {
                            r.get::<_, Option<String>>(0)
                        })
                        .optional();
                    if !matches!(installed, Ok(Some(Some(_)))) {
                        for db in [&a, &b] {
                            db.execute("DELETE FROM subtree_move WHERE job=?", [id])?;
                        }
                        home.execute("DELETE FROM subtree_moves WHERE id=?", [id])?;
                    }
                    return Err(error);
                }
            }
            let phase: String =
                a.query_row("SELECT phase FROM subtree_move WHERE job=?", [id], |r| {
                    r.get(0)
                })?;
            if phase != "removed" {
                let tx = a.transaction_with_behavior(TransactionBehavior::Immediate)?;
                work::transfer::source(&tx, args)?;
                work::transfer::remove(&tx)?;
                generation(&tx)?;
                tx.execute("UPDATE subtree_move SET phase='removed' WHERE job=?", [id])?;
                tx.commit()?;
            }
            let sg = database::state(&a, src)?.context("missing source state")?;
            let dg = database::state(&b, dst)?.context("missing destination state")?;
            home.execute("UPDATE subtree_moves SET committed=1,source_generation=?,dest_generation=? WHERE id=?",params![sg,dg,id])?;
        }
        for db in [&a, &b] {
            db.execute("DELETE FROM subtree_move WHERE job=?", [id])?;
        }
        // Recovery may finish before the client retries its interrupted keyless request.
        let done = if !claimed && args["request_key"].is_null() {
            UNCLAIMED_RECEIPT
        } else {
            1
        };
        let (sg,dg): (i64,i64) = home.query_row("UPDATE subtree_moves SET done=? WHERE id=? RETURNING source_generation,dest_generation", params![done,id], |r| Ok((r.get(0)?,r.get(1)?)))?;
        self.notify(src, sg);
        self.notify(dst, dg);
        saved(&b, id)
    }
}
use std::os::unix::fs::OpenOptionsExt;
