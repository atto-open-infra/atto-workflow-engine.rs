//! In-memory reference state machine; callers MUST authenticate ingress, workers,
//! and clock observations outside this library. Not a durable scheduler or sandbox.
#![forbid(unsafe_code)]
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobSpec {
    pub installation: u64,
    pub repository: u64,
    pub revision: [u8; 20],
    pub pipeline_digest: [u8; 32],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub id: String,
    pub spec: JobSpec,
}
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Lease {
    pub job: u64,
    pub epoch: u64,
    pub worker: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Built { artifact_digest: [u8; 32] },
    Failed,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Queued,
    Running { lease: Lease, expires_at: u64 },
    Finished(Outcome),
    Cancelled,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidIdentity,
    ConflictingDelivery,
    UnknownJob,
    InvalidDuration,
    Exhausted,
    NotClaimable,
    StaleLease,
    Terminal,
}
struct Job {
    spec: JobSpec,
    epoch: u64,
    state: State,
}
#[derive(Default)]
pub struct Engine {
    last_job: u64,
    deliveries: BTreeMap<(u64, String), u64>,
    jobs: BTreeMap<u64, Job>,
}
impl Engine {
    /// Deduplicates authenticated deliveries scoped by installation.
    /// A duplicate with different content is rejected, never silently overwritten.
    pub fn submit(&mut self, delivery: Delivery) -> Result<u64, Error> {
        if delivery.spec.installation == 0
            || delivery.spec.repository == 0
            || delivery.id.is_empty()
            || delivery.id.len() > 128
            || delivery.spec.revision == [0; 20]
            || delivery.spec.pipeline_digest == [0; 32]
        {
            return Err(Error::InvalidIdentity);
        }
        let key = (delivery.spec.installation, delivery.id);
        if let Some(id) = self.deliveries.get(&key) {
            return if self.jobs[id].spec == delivery.spec {
                Ok(*id)
            } else {
                Err(Error::ConflictingDelivery)
            };
        }
        let id = self.last_job.checked_add(1).ok_or(Error::Exhausted)?;
        self.jobs.insert(
            id,
            Job {
                spec: delivery.spec,
                epoch: 0,
                state: State::Queued,
            },
        );
        self.deliveries.insert(key, id);
        self.last_job = id;
        Ok(id)
    }
    /// Claims a queued job or takes over an expired lease. Time must be trusted
    /// and monotonic; a production store must transact lease and epoch together.
    pub fn claim(&mut self, id: u64, worker: u64, now: u64, ttl: u64) -> Result<Lease, Error> {
        if worker == 0 {
            return Err(Error::InvalidIdentity);
        }
        if ttl == 0 {
            return Err(Error::InvalidDuration);
        }
        let expires_at = now.checked_add(ttl).ok_or(Error::Exhausted)?;
        let job = self.jobs.get_mut(&id).ok_or(Error::UnknownJob)?;
        match &job.state {
            State::Queued => (),
            State::Running { expires_at, .. } if now >= *expires_at => (),
            _ => return Err(Error::NotClaimable),
        }
        let epoch = job.epoch.checked_add(1).ok_or(Error::Exhausted)?;
        let lease = Lease {
            job: id,
            epoch,
            worker,
        };
        job.epoch = epoch;
        job.state = State::Running { lease, expires_at };
        Ok(lease)
    }
    /// Only the current unexpired lease can complete a job. The transport
    /// must bind worker identity to the authenticated connection.
    pub fn complete(&mut self, lease: Lease, now: u64, outcome: Outcome) -> Result<(), Error> {
        let job = self.jobs.get_mut(&lease.job).ok_or(Error::UnknownJob)?;
        match &job.state {
            State::Running {
                lease: current,
                expires_at,
            } if *current == lease && now < *expires_at => (),
            _ => return Err(Error::StaleLease),
        }
        job.state = State::Finished(outcome);
        Ok(())
    }
    pub fn cancel(&mut self, id: u64) -> Result<(), Error> {
        let job = self.jobs.get_mut(&id).ok_or(Error::UnknownJob)?;
        match &job.state {
            State::Cancelled => return Ok(()),
            State::Finished(_) => return Err(Error::Terminal),
            _ => (),
        }
        job.state = State::Cancelled;
        Ok(())
    }
    pub fn inspect(&self, id: u64) -> Option<(&JobSpec, &State)> {
        self.jobs.get(&id).map(|j| (&j.spec, &j.state))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn delivery() -> Delivery {
        Delivery {
            id: "delivery-1".into(),
            spec: JobSpec {
                installation: 1,
                repository: 2,
                revision: [3; 20],
                pipeline_digest: [4; 32],
            },
        }
    }
    #[test]
    fn duplicate_delivery_is_idempotent_and_mismatch_is_rejected() {
        let mut e = Engine::default();
        let d = delivery();
        let id = e.submit(d.clone()).unwrap();
        assert_eq!(e.submit(d.clone()), Ok(id));
        let mut mismatch = d.clone();
        mismatch.spec.revision = [5; 20];
        assert_eq!(e.submit(mismatch), Err(Error::ConflictingDelivery));
        let mut other = d;
        other.spec.installation = 2;
        assert_ne!(e.submit(other).unwrap(), id);
    }
    #[test]
    fn expired_lease_and_stale_worker_cannot_complete() {
        let mut e = Engine::default();
        let id = e.submit(delivery()).unwrap();
        let old = e.claim(id, 1, 10, 5).unwrap();
        assert_eq!(e.claim(id, 2, 14, 5), Err(Error::NotClaimable));
        assert_eq!(e.complete(old, 15, Outcome::Failed), Err(Error::StaleLease));
        let new = e.claim(id, 2, 15, 5).unwrap();
        assert!(new.epoch > old.epoch);
        assert_eq!(e.complete(old, 16, Outcome::Failed), Err(Error::StaleLease));
        assert_eq!(
            e.complete(Lease { worker: 9, ..new }, 16, Outcome::Failed),
            Err(Error::StaleLease)
        );
        assert_eq!(
            e.complete(
                new,
                16,
                Outcome::Built {
                    artifact_digest: [8; 32]
                }
            ),
            Ok(())
        );
        assert_eq!(e.complete(new, 16, Outcome::Failed), Err(Error::StaleLease));
        assert_eq!(e.inspect(id).unwrap().0.revision, [3; 20]);
        assert_eq!(e.cancel(id), Err(Error::Terminal));
    }
    #[test]
    fn cancellation_is_terminal_and_idempotent() {
        let mut e = Engine::default();
        let id = e.submit(delivery()).unwrap();
        let lease = e.claim(id, 1, 0, 5).unwrap();
        assert_eq!(e.cancel(id), Ok(()));
        assert_eq!(e.cancel(id), Ok(()));
        assert_eq!(
            e.complete(lease, 1, Outcome::Failed),
            Err(Error::StaleLease)
        );
        assert_eq!(e.claim(id, 2, 5, 5), Err(Error::NotClaimable));
    }
    #[test]
    fn invalid_claims_do_not_mutate_state() {
        let mut e = Engine::default();
        let id = e.submit(delivery()).unwrap();
        assert_eq!(e.claim(id, 0, 0, 1), Err(Error::InvalidIdentity));
        assert_eq!(e.claim(id, 1, 0, 0), Err(Error::InvalidDuration));
        assert_eq!(e.claim(id, 1, u64::MAX, 1), Err(Error::Exhausted));
        assert_eq!(e.inspect(id).unwrap().1, &State::Queued);
    }
}
