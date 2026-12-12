use std::collections::{HashMap, HashSet};
use std::sync::PoisonError;

use tokio::sync::{oneshot, watch, Semaphore};
use tokio::task::JoinSet;

use super::*;
use crate::stamp::{generate_stamp, GrindError, GrindOptions, GrindOutcome, StampLength};

#[path = "announce_emit_parts/stamp_job.rs"]
mod stamp_job;
#[path = "announce_emit_parts/stamp_store.rs"]
mod stamp_store;
#[path = "announce_emit_parts/timebase.rs"]
mod timebase;
pub(super) use stamp_job::{CancelGrindOnDrop, ANNOUNCE_GRIND_PERMIT_WAIT};
use stamp_job::{JobState, PendingAnnounce, StampJob};
#[cfg(test)]
pub(super) use stamp_store::encode_stamp_file;
#[cfg(test)]
pub(super) use timebase::{timebase_gate, TimebaseGate};

type AnnounceStamp = [u8; StampLength::Network.bytes()];

/// Grinds an announce stamp over `material` at `value`, returning the stamp and its value.
/// [`Transport::new`] uses [`real_announce_grind`]; tests inject one that does not burn CPU.
pub(super) type AnnounceGrind = Arc<
    dyn Fn(&[u8], f64, &GrindOptions) -> Result<GrindOutcome<(Vec<u8>, f64)>, GrindError>
        + Send
        + Sync,
>;

/// The announce stamp grind of `RNS/Destination.py:274-275`: an unexpanded workblock and a
/// 14-byte stamp.
pub(super) fn real_announce_grind() -> AnnounceGrind {
    Arc::new(|material, value, options| {
        generate_stamp(material, value, 0, StampLength::Network, options)
    })
}

/// Turns the transport's [`StampPolicy`] into stamped announces: it switches stamping on for
/// the destinations it sees, grinds each missing stamp once in the background, and holds
/// every announce until its stamp is ready. Announces that are not path responses also pass
/// the same-second throttle of `RNS/Destination.py:299-311`.
///
/// Lock order: the handler is never taken while a destination guard is held, and the std
/// mutexes here are leaf locks, never held across an `.await`.
pub(crate) struct AnnounceEmitter {
    pub(super) handler: Arc<Mutex<TransportHandler>>,
    cancel: CancellationToken,
    pub(super) name: String,
    policy: StampPolicy,
    grind: AnnounceGrind,
    /// One grind at a time, as Python's single stamper thread (`RNS/Transport.py:1520-1526`,
    /// `:1551-1563`).
    grind_permit: Semaphore,
    /// How long a grind waits for `grind_permit` before it gives up without a stamp.
    grind_permit_wait: Duration,
    /// The storage root stamps are loaded from and stored under, if any.
    storage_path: Option<PathBuf>,
    jobs: std::sync::Mutex<HashMap<AddressHash, StampJob>>,
    deferred: std::sync::Mutex<HashSet<AddressHash>>,
    tasks: std::sync::Mutex<JoinSet<()>>,
}

/// A stamp grind the caller waits on before it sends a path response.
pub(crate) struct StampWait {
    destination: Arc<Mutex<SingleInputDestination>>,
    done: watch::Receiver<JobState>,
    cancel: CancellationToken,
}

impl StampWait {
    /// Returns once the grind has finished, failed or been abandoned, or the transport has
    /// stopped; the destination then holds the stamp if one was found. Returns `false`
    /// when the transport stopped first.
    #[deny(clippy::await_holding_invalid_type)]
    pub(crate) async fn finished(mut self) -> bool {
        let finished = |state: &JobState| matches!(state, JobState::Finished(_));
        let state = tokio::select! {
            biased;
            _ = self.cancel.cancelled() => return false,
            state = self.done.wait_for(finished) => state.map(|state| *state),
        };
        // An abandoned grind drops its sender without finishing.
        let stamp = match state {
            Ok(JobState::Finished(stamp)) => stamp,
            Ok(JobState::Running) | Err(_) => None,
        };
        if let Some(stamp) = stamp {
            adopt_stamp(&self.destination, stamp).await;
        }
        true
    }
}

/// Gives `destination` a stamp ground for another handle on the same address, as when
/// an unregistered copy is announced while the registered one grinds.
#[deny(clippy::await_holding_invalid_type)]
async fn adopt_stamp(destination: &Arc<Mutex<SingleInputDestination>>, stamp: AnnounceStamp) {
    let mut destination = destination.lock().await;
    if destination.stamp().is_some() {
        return;
    }
    if let Err(error) = destination.set_stamp(stamp) {
        log::debug!(
            "destination({}): ground stamp not adopted: {error:?}",
            destination.desc.address_hash.short()
        );
    }
}

impl AnnounceEmitter {
    pub(super) fn new(
        handler: Arc<Mutex<TransportHandler>>,
        cancel: CancellationToken,
        name: String,
        policy: StampPolicy,
        grind: AnnounceGrind,
        grind_permit_wait: Duration,
        storage_path: Option<PathBuf>,
    ) -> Self {
        Self {
            handler,
            cancel,
            name,
            policy,
            grind,
            grind_permit: Semaphore::new(1),
            grind_permit_wait,
            storage_path,
            jobs: std::sync::Mutex::new(HashMap::new()),
            deferred: std::sync::Mutex::new(HashSet::new()),
            tasks: std::sync::Mutex::new(JoinSet::new()),
        }
    }

    /// Applies the policy to a destination about to be registered and returns whether it
    /// needs a stamp ground.
    pub(super) fn prepare(&self, destination: &mut SingleInputDestination) -> bool {
        self.apply_stamp_policy(destination);
        self.needs_grind(destination)
    }

    /// Switches stamping on and raises the target value to the policy's when the policy
    /// emits. It never switches stamping off, so a stamp the caller set and enabled under a
    /// policy that does not emit is still announced.
    fn apply_stamp_policy(&self, destination: &mut SingleInputDestination) {
        if !self.policy.emits() {
            return;
        }
        destination.set_emit_stamp(true);
        if self.policy.destination_value() > destination.target_value() {
            // `set_target_value` refuses only NaN, which the policy builders never store.
            if let Err(error) = destination.set_target_value(self.policy.destination_value()) {
                log::warn!(
                    "tp({}): target value of dst={} not raised to the policy's: {error:?}",
                    self.name,
                    destination.desc.address_hash.short()
                );
            }
        }
    }

    /// Whether `destination` waits on a grind before it announces. Under a policy that
    /// does not emit nothing is ground, so a destination the caller set to stamp without
    /// a stamp fails to build with [`RnsError::StampUnavailable`].
    fn needs_grind(&self, destination: &SingleInputDestination) -> bool {
        self.policy.emits() && destination.emit_stamp() && destination.stamp().is_none()
    }

    /// Starts grinding a registered destination's stamp in the background. Python loads a
    /// stored stamp at construction (`RNS/Destination.py:211-216`) and grinds only for the
    /// first announce (`:313-317`); grinding at registration has the stamp ready sooner.
    pub(super) fn start_grind(
        self: &Arc<Self>,
        destination: &Arc<Mutex<SingleInputDestination>>,
        address: AddressHash,
    ) {
        self.start_or_join(destination, address, None);
    }

    /// The grind a shared-instance path response has to wait for, or `None` when the
    /// destination already has what the policy needs.
    #[deny(clippy::await_holding_invalid_type)]
    pub(crate) async fn stamp_wait(
        self: &Arc<Self>,
        destination: &Arc<Mutex<SingleInputDestination>>,
    ) -> Option<StampWait> {
        let address = {
            let mut guard = destination.lock().await;
            self.apply_stamp_policy(&mut guard);
            if !self.needs_grind(&guard) {
                return None;
            }
            guard.desc.address_hash
        };
        let done = self.start_or_join(destination, address, None);
        Some(StampWait { destination: destination.clone(), done, cancel: self.cancel.clone() })
    }

    /// Sends `destination`'s announce once it has the stamp the policy needs, through the
    /// same-second throttle. The send runs in the emitter's task set, or is left with the
    /// grind still running, so a caller that stops waiting does not cancel it; a later
    /// announce of the same destination replaces one still waiting for its grind, which
    /// then returns `Ok(())`. A caller still waiting when the transport stops gets
    /// [`RnsError::StampUnavailable`] unless its result had already arrived, so a send
    /// whose result is still in flight is reported as unsent; one that announces after
    /// the stop gets it without anything spawned or sent.
    #[deny(clippy::await_holding_invalid_type)]
    pub(crate) async fn announce(
        self: &Arc<Self>,
        destination: &Arc<Mutex<SingleInputDestination>>,
        app_data: Option<&[u8]>,
    ) -> Result<(), RnsError> {
        let (address, needs) = {
            let mut guard = destination.lock().await;
            self.apply_stamp_policy(&mut guard);
            (guard.desc.address_hash, self.needs_grind(&guard))
        };
        let (reply, mut sent) = oneshot::channel();
        if needs {
            let announce = PendingAnnounce {
                destination: destination.clone(),
                address,
                app_data: app_data.map(<[u8]>::to_vec),
                reply,
            };
            self.start_or_join(destination, address, Some(announce));
        } else {
            // A task spawned after the stop would land in a set join_tasks never joins.
            if self.cancel.is_cancelled() {
                return Err(RnsError::StampUnavailable);
            }
            let emitter = Arc::clone(self);
            let destination = destination.clone();
            let app_data = app_data.map(<[u8]>::to_vec);
            self.spawn_task(async move {
                let result = emitter.emit(&destination, app_data.as_deref()).await;
                if let Err(result) = reply.send(result) {
                    emitter.log_unsent(address, result);
                }
            });
        }
        // A stop that lands after the announce went out still reports the send.
        tokio::select! {
            biased;
            _ = self.cancel.cancelled() => sent.try_recv().unwrap_or(Err(RnsError::StampUnavailable)),
            sent = &mut sent => sent.unwrap_or(Err(RnsError::StampUnavailable)),
        }
    }

    /// Spawns `future` into the emitter's task set, reaping the finished ones first. The
    /// std guard is released before the caller awaits anything.
    fn spawn_task<F>(&self, future: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        let mut tasks = self.tasks.lock().unwrap_or_else(PoisonError::into_inner);
        while let Some(finished) = tasks.try_join_next() {
            if let Err(err) = finished {
                log::warn!("tp({}): announce task did not finish cleanly: {err}", self.name);
            }
        }
        tasks.spawn(future);
    }

    /// Waits for the grinds and deferred announces, which by now have seen the cancel and
    /// stop within milliseconds. The set is taken out of its std guard first, so a spawn
    /// that races the stop lands in a fresh set. What is still running at `deadline` is
    /// aborted and logged.
    #[deny(clippy::await_holding_invalid_type)]
    pub(super) async fn join_tasks(&self, deadline: Instant) {
        let mut tasks = {
            let mut set = self.tasks.lock().unwrap_or_else(PoisonError::into_inner);
            std::mem::take(&mut *set)
        };
        loop {
            match time::timeout_at(deadline, tasks.join_next()).await {
                Ok(None) => break,
                Ok(Some(Ok(()))) => {}
                Ok(Some(Err(err))) => {
                    log::warn!("tp({}): announce task did not finish cleanly: {err}", self.name);
                }
                Err(_) => {
                    let running = tasks.len();
                    tasks.abort_all();
                    log::warn!(
                        "tp({}): {running} announce task(s) still running after stop budget, aborted",
                        self.name
                    );
                    break;
                }
            }
        }
    }
}
