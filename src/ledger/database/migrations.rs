use super::{
    HOME_FORMAT, MIN_PROJECT_FORMAT, PROJECT_FORMAT, Role, init_reclamation, migrate_v1_to_v2,
    validate, validate_header,
};
use anyhow::{Result, ensure};
use rusqlite::{Connection, Transaction, TransactionBehavior};

type Step = fn(&Connection) -> Result<()>;

pub(super) struct Chain {
    first: i64,
    pub(super) current: i64,
    steps: &'static [Step],
}

impl Chain {
    const fn new(first: i64, current: i64, steps: &'static [Step]) -> Self {
        assert!(first + steps.len() as i64 == current);
        Self {
            first,
            current,
            steps,
        }
    }

    pub(super) fn supports(&self, version: i64) -> bool {
        (self.first..=self.current).contains(&version)
    }

    fn apply(
        &self,
        tx: &Transaction<'_>,
        mut version: i64,
        prepare: impl FnOnce(&Connection, i64) -> Result<()>,
    ) -> Result<()> {
        ensure!(
            self.supports(version),
            "unsupported migration source {version}"
        );
        let pending = &self.steps[(version - self.first) as usize..];
        if !pending.is_empty() {
            prepare(tx, version)?;
        }
        for step in pending {
            step(tx)?;
            version += 1;
            tx.pragma_update(None, "user_version", version)?;
        }
        Ok(())
    }
}

impl Role {
    pub(super) fn migrations(self) -> &'static Chain {
        const HOME: Chain = Chain::new(1, HOME_FORMAT, &[]);
        const PROJECT: Chain = Chain::new(
            MIN_PROJECT_FORMAT,
            PROJECT_FORMAT,
            &[migrate_v1_to_v2, init_reclamation],
        );
        match self {
            Self::Home => &HOME,
            Self::Project => &PROJECT,
        }
    }

    pub(in crate::ledger) fn migrate(
        self,
        db: &mut Connection,
        version: i64,
        prepare: impl FnOnce(&Connection, i64) -> Result<()>,
    ) -> Result<()> {
        let chain = self.migrations();
        if version == chain.current {
            return Ok(());
        }
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version = validate_header(&tx, self, tx.path().unwrap_or(""), true)?;
        chain.apply(&tx, version, prepare)?;
        validate(&tx, self)?;
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_select_only_the_remaining_steps() -> Result<()> {
        fn record<const STEP: i64>(db: &Connection) -> Result<()> {
            db.execute(
                "INSERT INTO calls SELECT ?,user_version FROM pragma_user_version",
                [STEP],
            )?;
            Ok(())
        }
        const CHAIN: Chain = Chain::new(4, 7, &[record::<1>, record::<2>, record::<3>]);
        let mut db = Connection::open_in_memory()?;
        db.execute("CREATE TABLE calls(step,version)", [])?;
        for source in 3..=8 {
            let tx = db.transaction()?;
            tx.pragma_update(None, "user_version", source)?;
            let result = CHAIN.apply(&tx, source, |db, version| {
                assert_eq!(version, source);
                record::<0>(db)
            });
            let expected: &[(i64, i64)] = match source {
                4 => &[(0, 4), (1, 4), (2, 5), (3, 6)],
                5 => &[(0, 5), (2, 5), (3, 6)],
                6 => &[(0, 6), (3, 6)],
                _ => &[],
            };
            let version = tx.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?;
            if (4..=7).contains(&source) {
                result?;
                assert_eq!(version, 7);
                CHAIN.apply(&tx, version, |_, _| panic!("already current"))?;
            } else {
                assert!(
                    result
                        .unwrap_err()
                        .to_string()
                        .contains("unsupported migration source")
                );
                assert_eq!(version, source);
            }
            let calls = tx
                .prepare("SELECT step,version FROM calls ORDER BY rowid")?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Vec<(i64, i64)>>>()?;
            assert_eq!(calls, expected);
            tx.rollback()?;
        }
        Ok(())
    }

    #[test]
    fn home_migrations_accept_only_the_current_registry() -> Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.pragma_update(None, "application_id", super::super::HOME_ID)?;
        assert!(Role::Home.migrations().steps.is_empty());
        for source in [0, 2, 1] {
            db.pragma_update(None, "user_version", source)?;
            let admission = validate_header(&db, Role::Home, "registry", true);
            if source == 1 {
                Role::Home.migrate(&mut db, admission?, |_, _| panic!("empty chain"))?;
            } else {
                assert!(
                    admission
                        .unwrap_err()
                        .to_string()
                        .contains("unsupported Home database")
                );
            }
        }
        Ok(())
    }
}
