use anyhow::{Context, Result, ensure};
use std::{env, ffi::OsStr, sync::Arc, thread};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

const DEFAULT_LIMIT: usize = 4;
const MAX_LIMIT: usize = 16;

pub(crate) struct BulkWorkers {
    permits: Arc<Semaphore>,
    limit: usize,
}

pub(crate) struct WorkerLease(OwnedSemaphorePermit);

impl WorkerLease {
    pub(crate) fn count(&self) -> usize {
        self.0.num_permits()
    }
}

impl BulkWorkers {
    pub(crate) fn from_env() -> Result<Self> {
        let available = thread::available_parallelism().map_or(1, usize::from);
        Self::configured(env::var_os("ORI_WORKERS").as_deref(), available)
    }

    fn configured(value: Option<&OsStr>, available: usize) -> Result<Self> {
        let limit = match value {
            Some(raw) => {
                let text = raw
                    .to_str()
                    .context("ORI_WORKERS must be an integer from 1 to 16")?;
                ensure!(
                    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()),
                    "ORI_WORKERS must be an integer from 1 to 16"
                );
                text.parse::<usize>()
                    .context("ORI_WORKERS must be an integer from 1 to 16")?
            }
            None => available.min(DEFAULT_LIMIT),
        };
        ensure!(
            (1..=MAX_LIMIT).contains(&limit),
            "ORI_WORKERS must be an integer from 1 to 16"
        );
        Ok(Self {
            permits: Arc::new(Semaphore::new(limit)),
            limit,
        })
    }

    pub(crate) async fn acquire(&self) -> WorkerLease {
        let permit = self
            .permits
            .clone()
            .acquire_owned()
            .await
            .expect("worker semaphore is never closed");
        self.extend(permit, self.limit)
    }

    pub(crate) fn try_lease(&self, maximum: usize) -> Option<WorkerLease> {
        if maximum == 0 {
            return None;
        }
        let permit = self.permits.clone().try_acquire_owned().ok()?;
        Some(self.extend(permit, maximum.min(self.limit)))
    }

    fn extend(&self, mut permit: OwnedSemaphorePermit, maximum: usize) -> WorkerLease {
        while permit.num_permits() < maximum {
            let Ok(extra) = self.permits.clone().try_acquire_owned() else {
                break;
            };
            permit.merge(extra);
        }
        WorkerLease(permit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        future::Future,
        os::unix::ffi::OsStrExt,
        pin::pin,
        task::{self, Poll, Waker},
    };

    #[test]
    fn config_defaults_and_limits() {
        for (available, expected) in [(1, 1), (2, 2), (18, 4)] {
            assert_eq!(
                BulkWorkers::configured(None, available).unwrap().limit,
                expected
            );
        }
        for raw in ["", "0", "17", "-2", "+3", "four", " 1"] {
            assert!(BulkWorkers::configured(Some(OsStr::new(raw)), 8).is_err());
        }
        assert!(BulkWorkers::configured(Some(OsStr::from_bytes(&[255])), 8).is_err());
        assert_eq!(
            BulkWorkers::configured(Some(OsStr::new("16")), 2)
                .unwrap()
                .limit,
            16
        );
    }

    #[test]
    fn queued_registrations_receive_permits_before_opportunistic_publication() {
        let workers = BulkWorkers::configured(Some(OsStr::new("3")), 3).unwrap();
        let first = workers.try_lease(2).unwrap();
        let last = workers.try_lease(8).unwrap();
        assert_eq!((first.count(), last.count()), (2, 1));
        let mut next = pin!(workers.acquire());
        let mut context = task::Context::from_waker(Waker::noop());
        assert!(matches!(next.as_mut().poll(&mut context), Poll::Pending));
        assert!(workers.try_lease(1).is_none());
        drop(last);
        assert!(workers.try_lease(1).is_none());
        let Poll::Ready(lease) = next.as_mut().poll(&mut context) else {
            panic!("waiting registration was not admitted")
        };
        assert_eq!(lease.count(), 1);
        drop(first);
        drop(lease);
        assert_eq!(workers.try_lease(16).unwrap().count(), 3);
    }
}
