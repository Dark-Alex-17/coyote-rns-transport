use std::collections::HashMap;
use std::sync::PoisonError;

use tokio::sync::watch;

use super::announce_emit::CancelGrindOnDrop;
use super::*;
use crate::stamp::{
    generate_stamped_key, stamp_valid, CancelToken, GrindOptions, GrindOutcome, StampedKey,
    LINK_COST_CAP,
};

#[cfg(test)]
#[path = "link_stamp_parts/probe.rs"]
mod probe;
#[cfg(test)]
#[path = "link_stamp_parts/tests.rs"]
mod tests;

/// Where a destination's link request grind stands.
#[derive(Clone)]
enum LinkGrindState {
    Running,
    /// The link the grind ended with, `None` when it failed or was cancelled.
    Finished(Option<Arc<Mutex<Link>>>),
}

/// The link request grinds in flight, at most one per destination. Callers of `link` for
/// one destination at the same time share one grind and one link; a `restart_link` waits
/// for the grind in flight to end and then runs its own. A failed `restart_link` drops
/// its slot unfinished, so a `link` waiting on it runs its own grind.
///
/// The mutex is a leaf lock, never held across an `.await`.
#[derive(Default)]
pub(super) struct LinkGrinds {
    jobs: std::sync::Mutex<HashMap<AddressHash, watch::Receiver<LinkGrindState>>>,
    #[cfg(test)]
    pub(super) probe: probe::GrindProbe,
}

/// What [`LinkGrinds::claim_or_wait`] got for a destination.
pub(super) enum LinkGrindTurn<'a> {
    /// No grind is in flight and this caller runs the next one.
    Owner(LinkGrindSlot<'a>),
    /// The grind another caller ran ended with this link, `None` when it failed.
    Finished(Option<Arc<Mutex<Link>>>),
    /// The transport stopped while another caller's grind ran.
    Cancelled,
}

/// A destination's claim on its grind. Dropped unfinished, as when the future holding it
/// is dropped, it removes the entry and closes the channel, so a waiting caller claims
/// the destination itself.
pub(super) struct LinkGrindSlot<'a> {
    grinds: &'a LinkGrinds,
    address: AddressHash,
    done: watch::Sender<LinkGrindState>,
    finished: bool,
}

impl LinkGrinds {
    /// Claims `address` for a grind, or waits for the grind in flight for it to end. A
    /// grind whose owner was dropped before it finished is claimed in its place.
    #[deny(clippy::await_holding_invalid_type)]
    pub(super) async fn claim_or_wait(
        &self,
        address: AddressHash,
        cancel: &CancellationToken,
    ) -> LinkGrindTurn<'_> {
        loop {
            let mut done = {
                let mut jobs = self.jobs.lock().unwrap_or_else(PoisonError::into_inner);
                match jobs.get(&address) {
                    Some(done) => done.clone(),
                    None => {
                        let (done, receiver) = watch::channel(LinkGrindState::Running);
                        jobs.insert(address, receiver);
                        return LinkGrindTurn::Owner(LinkGrindSlot {
                            grinds: self,
                            address,
                            done,
                            finished: false,
                        });
                    }
                }
            };
            let finished = |state: &LinkGrindState| matches!(state, LinkGrindState::Finished(_));
            let state = tokio::select! {
                biased;
                _ = cancel.cancelled() => return LinkGrindTurn::Cancelled,
                state = done.wait_for(finished) => state.map(|state| state.clone()),
            };
            if let Ok(LinkGrindState::Finished(link)) = state {
                return LinkGrindTurn::Finished(link);
            }
        }
    }

    fn remove(&self, address: &AddressHash) {
        self.jobs.lock().unwrap_or_else(PoisonError::into_inner).remove(address);
    }
}

impl LinkGrindSlot<'_> {
    /// Ends the grind with `link`, handing it to every caller waiting on it. The entry
    /// goes first, so a caller that claims the destination afterwards finds the link the
    /// owner stored rather than a finished grind.
    pub(super) fn finish(mut self, link: Option<Arc<Mutex<Link>>>) {
        self.finished = true;
        self.grinds.remove(&self.address);
        self.done.send_replace(LinkGrindState::Finished(link));
    }
}

impl Drop for LinkGrindSlot<'_> {
    fn drop(&mut self) {
        if !self.finished {
            self.grinds.remove(&self.address);
        }
    }
}

/// The cost a link request key to a destination is ground at, `None` for a plain key.
///
/// The cost is the one the destination announced, else the policy's default link cost,
/// and a cost of 0 or a policy that does not emit sends a plain key, as Python's
/// `stamp_cost and STAMP_LRS` (`RNS/Link.py:319-325`). The cost is clamped to
/// [`LINK_COST_CAP`], the highest cost a destination may set
/// (`RNS/Destination.py:417-423`), where Python grinds the announced cost up to
/// `STAMP_COST_CAP` (`RNS/Stamps.py:397`). A grind at the cap rarely ends within the link
/// stamp timeout, so a destination announcing that much still gets
/// [`RnsError::StampUnavailable`] once the timeout passes.
pub(super) fn link_request_cost(remote: Option<f64>, policy: &StampPolicy) -> Option<f64> {
    if !policy.emits() {
        return None;
    }
    let cost = remote.unwrap_or_else(|| policy.default_link_cost());
    (cost > 0.0).then(|| cost.min(f64::from(LINK_COST_CAP)))
}

/// An X25519 key whose public half is a stamp at `cost` over `material`, the destination
/// hash and the link's Ed25519 public key (`RNS/Link.py:363-372`).
///
/// The grind runs on the blocking pool and gives up after the policy's link stamp
/// timeout (`Transport.LINK_STAMP_TIMEOUT`, `RNS/Link.py:357-362`); a timeout too long
/// for the clock sets no deadline. A transport cancel stops it. Every failure is
/// [`RnsError::StampUnavailable`], and the request must not be sent, as Python closes the
/// link with `STAMP_FAILURE` (`RNS/Link.py:346-351`, `:388-390`). A key found as the
/// transport stops is dropped too, so nothing is sent on a stopped transport.
#[deny(clippy::await_holding_invalid_type)]
pub(super) async fn ground_link_key(
    policy: &StampPolicy,
    cancel: &CancellationToken,
    destination: &AddressHash,
    material: Vec<u8>,
    cost: f64,
    name: &str,
) -> Result<StampedKey, RnsError> {
    let timeout = policy.link_stamp_timeout();
    let grind_cancel = CancelToken::new();
    let _cancel_grind = CancelGrindOnDrop(grind_cancel.clone());
    let mut options = GrindOptions::default()
        .with_max_workers(policy.max_workers().get())
        .with_cancel(grind_cancel.clone());
    if let Some(deadline) = std::time::Instant::now().checked_add(timeout) {
        options = options.with_deadline(deadline);
    }
    let grind_material = material.clone();
    let mut handle =
        tokio::task::spawn_blocking(move || generate_stamped_key(&grind_material, cost, &options));
    let finished = tokio::select! {
        biased;
        _ = cancel.cancelled() => None,
        joined = &mut handle => Some(joined),
    };
    let joined = match finished {
        Some(joined) => joined,
        None => {
            grind_cancel.cancel();
            handle.await
        }
    };
    if cancel.is_cancelled() {
        log::debug!(
            "tp({name}): link request key dst={} cancelled, link request not sent",
            destination.short()
        );
        return Err(RnsError::StampUnavailable);
    }
    let key = match joined {
        Ok(Ok(GrindOutcome::Found(key))) => key,
        Ok(Ok(GrindOutcome::Cancelled)) => {
            log::debug!(
                "tp({name}): link request key dst={} cancelled, link request not sent",
                destination.short()
            );
            return Err(RnsError::StampUnavailable);
        }
        Ok(Ok(GrindOutcome::DeadlineExpired)) => {
            log::warn!(
                "tp({name}): link request key dst={} at cost {cost} not generated within {timeout:?}, link request not sent",
                destination.short()
            );
            return Err(RnsError::StampUnavailable);
        }
        Ok(Err(error)) => {
            log::warn!(
                "tp({name}): link request key dst={} at cost {cost} failed, link request not sent: {error}",
                destination.short()
            );
            return Err(RnsError::StampUnavailable);
        }
        Err(error) => {
            log::warn!(
                "tp({name}): link request key task dst={} failed, link request not sent: {error}",
                destination.short()
            );
            return Err(RnsError::StampUnavailable);
        }
    };
    // Python's key generation mismatch check (`RNS/Link.py:382-384`).
    if PublicKey::from(key.secret()) != *key.public_key()
        || !stamp_valid(key.public_key().as_bytes(), cost, &material)
    {
        log::warn!(
            "tp({name}): link request key dst={} does not match its stamp at cost {cost}, link request not sent",
            destination.short()
        );
        return Err(RnsError::StampUnavailable);
    }
    log::debug!(
        "tp({name}): link request key dst={} ground at cost {cost} with value {}",
        destination.short(),
        key.value()
    );
    Ok(key)
}
