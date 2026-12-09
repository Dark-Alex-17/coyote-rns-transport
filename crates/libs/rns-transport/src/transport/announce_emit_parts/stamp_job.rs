use super::*;
use crate::stamp::CancelToken;

/// How long a grind waits behind the grinds of other destinations before it gives up.
/// Python's single stamper has no such bound (`RNS/Transport.py:1551-1563`); this keeps
/// a grind that never ends from holding every other destination's first announce.
pub(in crate::transport) const ANNOUNCE_GRIND_PERMIT_WAIT: Duration = Duration::from_secs(300);

/// Where a destination's grind stands.
#[derive(Clone, Copy)]
pub(in crate::transport) enum JobState {
    Running,
    /// The stamp the destination now holds, `None` when the grind failed or was cancelled.
    Finished(Option<AnnounceStamp>),
}

/// An announce held until its destination's stamp is ready.
pub(in crate::transport) struct PendingAnnounce {
    pub(in crate::transport) destination: Arc<Mutex<SingleInputDestination>>,
    pub(in crate::transport) address: AddressHash,
    pub(in crate::transport) app_data: Option<Vec<u8>>,
    pub(in crate::transport) reply: oneshot::Sender<Result<(), RnsError>>,
}

/// One running grind. Only the latest announce is kept, as Python's stamp queue replaces a
/// destination's queued announce (`RNS/Transport.py:107-117`, `:1529-1531`).
pub(in crate::transport) struct StampJob {
    done: watch::Receiver<JobState>,
    announce: Option<PendingAnnounce>,
}

/// Removes a job's entry when its task ends without finishing it, as an abort at stop
/// does; the announce held there is dropped and its caller gets `StampUnavailable`. It is
/// made with the entry, before the task is spawned, so a task dropped before its first
/// poll still removes it.
struct JobSlot {
    emitter: Arc<AnnounceEmitter>,
    address: AddressHash,
    finished: bool,
}

impl JobSlot {
    fn finish(&mut self) -> Option<PendingAnnounce> {
        self.finished = true;
        let mut jobs = self.emitter.jobs.lock().unwrap_or_else(PoisonError::into_inner);
        jobs.remove(&self.address).and_then(|job| job.announce)
    }
}

impl Drop for JobSlot {
    fn drop(&mut self) {
        if !self.finished {
            let mut jobs = self.emitter.jobs.lock().unwrap_or_else(PoisonError::into_inner);
            jobs.remove(&self.address);
        }
    }
}

/// Cancels a grind's own token when the task awaiting it is dropped mid-grind, as an
/// abort, a dropped runtime or a dropped `Transport` does. The transport's cancel does not
/// reach a grind thread whose task is gone, so without this it would run on to a stamp
/// nobody waits for.
pub(in crate::transport) struct CancelGrindOnDrop(pub(in crate::transport) CancelToken);

impl Drop for CancelGrindOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

impl AnnounceEmitter {
    /// The completion of `address`'s grind, started here unless one is running. A given
    /// `announce` is sent once the grind ends, replacing one already held. Once the
    /// transport is cancelled nothing starts and `announce` is dropped.
    pub(super) fn start_or_join(
        self: &Arc<Self>,
        destination: &Arc<Mutex<SingleInputDestination>>,
        address: AddressHash,
        announce: Option<PendingAnnounce>,
    ) -> watch::Receiver<JobState> {
        if self.cancel.is_cancelled() {
            return watch::channel(JobState::Finished(None)).1;
        }
        let (done_tx, done) = {
            let mut jobs = self.jobs.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(job) = jobs.get_mut(&address) {
                if let Some(superseded) =
                    announce.and_then(|announce| job.announce.replace(announce))
                {
                    let caller_waiting = superseded.reply.send(Ok(())).is_ok();
                    log::debug!(
                        "tp({}): announce dst={} superseded by a later one while its stamp grinds, caller waiting={caller_waiting}",
                        self.name,
                        address.short()
                    );
                }
                return job.done.clone();
            }
            let (done_tx, done) = watch::channel(JobState::Running);
            jobs.insert(address, StampJob { done: done.clone(), announce });
            (done_tx, done)
        };
        let slot = JobSlot { emitter: Arc::clone(self), address, finished: false };
        self.spawn_task(Arc::clone(self).run_stamp_job(slot, destination.clone(), done_tx));
        done
    }

    #[deny(clippy::await_holding_invalid_type)]
    async fn run_stamp_job(
        self: Arc<Self>,
        mut slot: JobSlot,
        destination: Arc<Mutex<SingleInputDestination>>,
        done: watch::Sender<JobState>,
    ) {
        let grind_cancel = CancelToken::new();
        let _cancel_grind = CancelGrindOnDrop(grind_cancel.clone());
        let stamp = self.ground_stamp(&destination, &grind_cancel).await;
        let pending = slot.finish();
        done.send_replace(JobState::Finished(stamp));
        if let Some(pending) = pending {
            self.deliver(pending, stamp).await;
        }
    }

    /// The destination's stamp, loaded from the storage root or ground off the reactor
    /// and stored there, and set on it unless it already has one or no longer stamps.
    #[deny(clippy::await_holding_invalid_type)]
    async fn ground_stamp(
        &self,
        destination: &Arc<Mutex<SingleInputDestination>>,
        grind_cancel: &CancelToken,
    ) -> Option<AnnounceStamp> {
        let (address, material, value) = {
            let destination = destination.lock().await;
            if let Some(stamp) = destination.stamp() {
                return Some(*stamp);
            }
            if !destination.emit_stamp() {
                return None;
            }
            (
                destination.desc.address_hash,
                destination.stamp_material(),
                destination.target_value(),
            )
        };
        if let Some(stamp) = self.load_stored_stamp(destination, address, &material).await {
            return Some(stamp);
        }
        let (stamp, stamp_value) = self.grind(address, material, value, grind_cancel).await?;
        let stamp: AnnounceStamp = match stamp.try_into() {
            Ok(stamp) => stamp,
            Err(stamp) => {
                log::warn!(
                    "tp({}): stamp generation dst={} returned {} bytes, not a 14-byte stamp",
                    self.name,
                    address.short(),
                    stamp.len()
                );
                return None;
            }
        };
        let set = destination.lock().await.set_stamp(stamp);
        match set {
            Ok(()) => {
                log::debug!(
                    "tp({}): generated stamp with value {stamp_value} dst={}",
                    self.name,
                    address.short()
                );
                self.store_stamp(address, stamp, stamp_value).await;
                Some(stamp)
            }
            Err(error) => {
                log::debug!(
                    "tp({}): generated stamp dst={} not set, the target value changed during the grind: {error:?}",
                    self.name,
                    address.short()
                );
                None
            }
        }
    }

    /// Runs the grind on the blocking pool once the single grind permit is free. A
    /// transport cancel before the permit skips it and one during it cancels it. A grind
    /// that waits `grind_permit_wait` for the permit is skipped and not retried; the next
    /// announce of the destination starts a new one.
    #[deny(clippy::await_holding_invalid_type)]
    async fn grind(
        &self,
        address: AddressHash,
        material: Vec<u8>,
        value: f64,
        grind_cancel: &CancelToken,
    ) -> Option<(Vec<u8>, f64)> {
        let permit = tokio::select! {
            biased;
            _ = self.cancel.cancelled() => None,
            permit = time::timeout(self.grind_permit_wait, self.grind_permit.acquire()) => {
                Some(permit)
            }
        };
        let _permit = match permit {
            Some(Ok(Ok(permit))) => permit,
            // Nothing closes the permit semaphore, so only a cancel lands here.
            None | Some(Ok(Err(_))) => {
                log::debug!(
                    "tp({}): stamp generation dst={} cancelled before it started",
                    self.name,
                    address.short()
                );
                return None;
            }
            Some(Err(_elapsed)) => {
                log::warn!(
                    "tp({}): stamp generation dst={} waited {:?} behind another destination's grind, announce not sent",
                    self.name,
                    address.short(),
                    self.grind_permit_wait
                );
                return None;
            }
        };
        let grind = Arc::clone(&self.grind);
        let options = GrindOptions::default()
            .with_max_workers(self.policy.max_workers().get())
            .with_cancel(grind_cancel.clone());
        let mut handle = tokio::task::spawn_blocking(move || grind(&material, value, &options));
        let finished = tokio::select! {
            biased;
            _ = self.cancel.cancelled() => None,
            joined = &mut handle => Some(joined),
        };
        let joined = match finished {
            Some(joined) => joined,
            None => {
                grind_cancel.cancel();
                handle.await
            }
        };
        match joined {
            Ok(Ok(GrindOutcome::Found(found))) => Some(found),
            // Python logs an aborted grind at debug (`RNS/Destination.py:276-277`).
            Ok(Ok(GrindOutcome::Cancelled)) => {
                log::debug!(
                    "tp({}): stamp generation dst={} cancelled",
                    self.name,
                    address.short()
                );
                None
            }
            // Announce grinds set no deadline, as Python's have no timeout
            // (`RNS/Destination.py:268-286`), so only an injected grind returns this.
            Ok(Ok(GrindOutcome::DeadlineExpired)) => {
                log::warn!(
                    "tp({}): stamp generation dst={} ran past a deadline, announce not sent",
                    self.name,
                    address.short()
                );
                None
            }
            Ok(Err(error)) => {
                log::warn!(
                    "tp({}): stamp generation dst={} failed, announce not sent: {error}",
                    self.name,
                    address.short()
                );
                None
            }
            Err(error) => {
                log::warn!(
                    "tp({}): stamp generation task dst={} failed, announce not sent: {error}",
                    self.name,
                    address.short()
                );
                None
            }
        }
    }

    /// Sends the announce held for a finished grind and hands the result to its caller,
    /// or logs it when the caller has stopped waiting.
    #[deny(clippy::await_holding_invalid_type)]
    async fn deliver(self: &Arc<Self>, pending: PendingAnnounce, stamp: Option<AnnounceStamp>) {
        if let Some(stamp) = stamp {
            adopt_stamp(&pending.destination, stamp).await;
        }
        let stamped = !self.needs_grind(&*pending.destination.lock().await);
        let result = if stamped {
            self.emit(&pending.destination, pending.app_data.as_deref()).await
        } else {
            Err(RnsError::StampUnavailable)
        };
        if let Err(result) = pending.reply.send(result) {
            self.log_unsent(pending.address, result);
        }
    }
}
