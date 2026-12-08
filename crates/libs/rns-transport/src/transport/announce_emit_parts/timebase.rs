use super::*;

/// How long an announce built in the same second as the last one waits
/// (`RNS/Destination.py:305`).
pub(in crate::transport) const TIMEBASE_DEFER: Duration = Duration::from_millis(2500);

/// What the same-second throttle does with an announce (`RNS/Destination.py:299-311`).
#[derive(Debug, PartialEq, Eq)]
pub(in crate::transport) enum TimebaseGate {
    Emit,
    Defer,
    Drop,
}

/// An announce is sent once the clock has passed the second of the last one built, so
/// peers see a newer emission time; otherwise the first is deferred and any other while
/// it waits is dropped.
pub(in crate::transport) fn timebase_gate(
    now_secs: u64,
    last_timebase: u64,
    deferred_pending: bool,
) -> TimebaseGate {
    if now_secs > last_timebase {
        TimebaseGate::Emit
    } else if deferred_pending {
        TimebaseGate::Drop
    } else {
        TimebaseGate::Defer
    }
}

/// Clears a destination's deferred mark when its deferred announce ends, however it ends,
/// as Python's `finally` does (`RNS/Destination.py:308`). It is made with the mark, before
/// the task is spawned, so a task dropped before its first poll still clears it.
struct DeferredMark {
    emitter: Arc<AnnounceEmitter>,
    address: AddressHash,
}

impl Drop for DeferredMark {
    fn drop(&mut self) {
        let mut deferred = self.emitter.deferred.lock().unwrap_or_else(PoisonError::into_inner);
        deferred.remove(&self.address);
    }
}

impl AnnounceEmitter {
    /// Builds and sends `destination`'s announce through the same-second throttle. A
    /// deferred announce returns `Ok(())` at once; its later outcome is logged.
    ///
    /// The gate runs once the stamp is ready, where Python's runs before the announce is
    /// queued for its stamp (`RNS/Destination.py:299`).
    #[deny(clippy::await_holding_invalid_type)]
    pub(super) async fn emit(
        self: &Arc<Self>,
        destination: &Arc<Mutex<SingleInputDestination>>,
        app_data: Option<&[u8]>,
    ) -> Result<(), RnsError> {
        let packet = {
            let mut guard = destination.lock().await;
            let address = guard.desc.address_hash;
            let gate = {
                let mut deferred = self.deferred.lock().unwrap_or_else(PoisonError::into_inner);
                let gate = timebase_gate(
                    now_secs().floor() as u64,
                    guard.announce_timebase(),
                    deferred.contains(&address),
                );
                if gate == TimebaseGate::Defer {
                    deferred.insert(address);
                }
                gate
            };
            match gate {
                TimebaseGate::Emit => {
                    log::trace!(
                        "[tp] announce_tx dst={} app_data_len={}",
                        address,
                        app_data.map(<[u8]>::len).unwrap_or(0)
                    );
                    guard.announce(OsRng, app_data)?
                }
                TimebaseGate::Defer => {
                    let mark = DeferredMark { emitter: Arc::clone(self), address };
                    drop(guard);
                    self.defer(destination.clone(), mark, app_data);
                    return Ok(());
                }
                TimebaseGate::Drop => return Err(RnsError::AnnounceThrottled),
            }
        };
        super::links::send_packet(&self.handler, packet).await;
        Ok(())
    }

    fn defer(
        self: &Arc<Self>,
        destination: Arc<Mutex<SingleInputDestination>>,
        mark: DeferredMark,
        app_data: Option<&[u8]>,
    ) {
        let address = mark.address;
        if self.cancel.is_cancelled() {
            log::debug!(
                "tp({}): deferred announce dst={} dropped, transport stopping",
                self.name,
                address.short()
            );
            return;
        }
        log::debug!(
            "tp({}): timebase-equivalent announce dst={}, deferring",
            self.name,
            address.short()
        );
        let emitter = Arc::clone(self);
        let app_data = app_data.map(<[u8]>::to_vec);
        self.spawn_task(async move {
            let _mark = mark;
            tokio::select! {
                biased;
                _ = emitter.cancel.cancelled() => {
                    log::debug!(
                        "tp({}): deferred announce dst={} dropped, transport stopping",
                        emitter.name,
                        address.short()
                    );
                    return;
                }
                _ = tokio::time::sleep(TIMEBASE_DEFER) => {}
            }
            let result = emitter.announce(&destination, app_data.as_deref()).await;
            emitter.log_unsent(address, result);
        });
    }

    /// Logs an announce outcome no caller receives: a missing stamp or the throttle at
    /// debug, since both are expected while a grind runs, after a stop or when announces
    /// come faster than one a second, anything else at warn.
    pub(in crate::transport) fn log_unsent(
        &self,
        address: AddressHash,
        result: Result<(), RnsError>,
    ) {
        match result {
            Ok(()) => {}
            Err(error @ (RnsError::StampUnavailable | RnsError::AnnounceThrottled)) => log::debug!(
                "tp({}): announce not sent dst={}: {error:?}",
                self.name,
                address.short()
            ),
            Err(error) => log::warn!(
                "tp({}): announce not sent dst={}: {error:?}",
                self.name,
                address.short()
            ),
        }
    }
}
