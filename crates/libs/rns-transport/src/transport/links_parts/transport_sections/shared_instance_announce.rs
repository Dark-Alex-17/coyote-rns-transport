use super::announce_emit::{AnnounceEmitter, StampWait};

pub(super) const SHARED_INSTANCE_REGISTRATION_ANNOUNCE_DELAY: Duration = Duration::from_millis(250);

impl Transport {
    /// Announces every registered single destination to the shared instance
    /// as a path response, each with its registered app data, the way a
    /// Python client re-announces when its shared instance reappears
    /// (`RNS/Transport.py:4419-4423`, at RNS 1.6.2). Destinations that already
    /// hold what the policy needs are announced first; one still waiting for its stamp is
    /// announced once the stamp is ready, so this returns after the grinds it
    /// waits on. Returns the number of announces handed to the
    /// transport; a destination whose packet fails to build is logged and
    /// skipped. The caller decides whether the transport is attached; this
    /// method announces regardless.
    #[deny(clippy::await_holding_invalid_type)]
    pub async fn announce_destinations_to_shared_instance(&self) -> usize {
        announce_all_destinations_as_path_response(&self.announce_emitter, &self.name).await
    }

    /// Python announces a single destination with `path_response=True` from
    /// a thread that sleeps 0.25 s after the registration when the node is a
    /// shared-instance client (`RNS/Transport.py:3403-3407`, at RNS 1.6.2), and
    /// its stamper sends it once the stamp is ready (`RNS/Destination.py:313-317`). The
    /// task ends with [`Self::stop`], which joins it. The announce is skipped
    /// when the destination is no longer registered at the time it is built,
    /// after the 0.25 s delay and any stamp wait; Python's thread announces
    /// whatever the registration state.
    #[deny(clippy::await_holding_invalid_type)]
    fn spawn_shared_instance_registration_announce(
        &self,
        destination: Arc<Mutex<SingleInputDestination>>,
        address_hash: AddressHash,
    ) {
        let emitter = self.announce_emitter.clone();
        let cancel = self.cancel.clone();
        let name = self.name.clone();
        let announce = async move {
            // Biased so a cancel that lands with the delay is served first.
            tokio::select! {
                biased;
                _ = cancel.cancelled() => {}
                _ = tokio::time::sleep(SHARED_INSTANCE_REGISTRATION_ANNOUNCE_DELAY) => {
                    if let Err(error) =
                        announce_destination_as_path_response(&emitter, &destination).await
                    {
                        log_shared_instance_announce_unsent(
                            &name,
                            "registration announce",
                            address_hash,
                            &error,
                        );
                    }
                }
            }
        };
        spawn_shared_instance_task(&self.shared_instance_tasks, &self.name, announce);
    }
}

/// A missing stamp is expected while a grind runs or after a stop, so it is logged at
/// debug; anything else at warn.
fn log_shared_instance_announce_unsent(
    name: &str,
    what: &str,
    address_hash: AddressHash,
    error: &RnsError,
) {
    if matches!(error, RnsError::StampUnavailable) {
        log::debug!(
            "tp({}): {} to shared instance not sent dst={} error={:?}",
            name,
            what,
            address_hash.short(),
            error
        );
    } else {
        log::warn!(
            "tp({}): {} to shared instance not sent dst={} error={:?}",
            name,
            what,
            address_hash.short(),
            error
        );
    }
}

/// Announces `destination` with the path-response context and the app data
/// registered for it, the announce a shared-instance client sends for a
/// destination it has just registered (`RNS/Transport.py:3403-3407`, at RNS
/// 1.6.2). It first
/// waits for the stamp the transport's policy needs, then builds the packet
/// under the destination guard alone and hands it to the handler afterwards.
/// Path responses skip the same-second throttle. `Ok(())` means the packet was
/// built and handed to the transport; it does not mean an interface accepted it.
/// `Ok(())` is also returned, with nothing sent and a debug log, when the
/// destination is no longer registered when the announce is built, after any
/// stamp wait. A transport
/// that stops during the stamp wait sends nothing and returns
/// [`RnsError::StampUnavailable`].
#[deny(clippy::await_holding_invalid_type)]
pub(crate) async fn announce_destination_as_path_response(
    emitter: &Arc<AnnounceEmitter>,
    destination: &Arc<Mutex<SingleInputDestination>>,
) -> Result<(), RnsError> {
    let address_hash = destination.lock().await.desc.address_hash;
    if !wait_for_stamp(emitter, destination, address_hash).await {
        return Err(RnsError::StampUnavailable);
    }
    let Some(app_data) = registered_app_data(emitter, address_hash, destination).await else {
        log::debug!(
            "tp({}): shared instance path-response announce dst={} skipped, no longer registered",
            emitter.name,
            address_hash.short()
        );
        return Ok(());
    };
    send_path_response(emitter, destination, address_hash, app_data).await
}

/// The app data registered for `address_hash`, or `None` when `destination` is no
/// longer the handle registered there.
#[deny(clippy::await_holding_invalid_type)]
async fn registered_app_data(
    emitter: &Arc<AnnounceEmitter>,
    address_hash: AddressHash,
    destination: &Arc<Mutex<SingleInputDestination>>,
) -> Option<Option<Vec<u8>>> {
    let handler = emitter.handler.lock().await;
    handler
        .single_in_destinations
        .get(&address_hash)
        .filter(|current| Arc::ptr_eq(current, destination))
        .map(|_| handler.single_in_destination_app_data.get(&address_hash).cloned())
}

/// Waits for the stamp the policy needs, returning `false` when the transport
/// stopped first.
#[deny(clippy::await_holding_invalid_type)]
async fn wait_for_stamp(
    emitter: &Arc<AnnounceEmitter>,
    destination: &Arc<Mutex<SingleInputDestination>>,
    address_hash: AddressHash,
) -> bool {
    match logged_stamp_wait(emitter, destination, address_hash).await {
        Some(wait) => wait.finished().await,
        None => true,
    }
}

/// The grind `destination` has to wait for, logged, or `None` when it already has
/// what the policy needs.
#[deny(clippy::await_holding_invalid_type)]
async fn logged_stamp_wait(
    emitter: &Arc<AnnounceEmitter>,
    destination: &Arc<Mutex<SingleInputDestination>>,
    address_hash: AddressHash,
) -> Option<StampWait> {
    let wait = emitter.stamp_wait(destination).await?;
    log::debug!(
        "tp({}): shared instance announce waits for the stamp dst={}",
        emitter.name,
        address_hash.short()
    );
    Some(wait)
}

#[deny(clippy::await_holding_invalid_type)]
async fn send_path_response(
    emitter: &Arc<AnnounceEmitter>,
    destination: &Arc<Mutex<SingleInputDestination>>,
    address_hash: AddressHash,
    app_data: Option<Vec<u8>>,
) -> Result<(), RnsError> {
    let packet = {
        let mut destination = destination.lock().await;
        log::trace!(
            "[tp] announce_tx dst={} app_data_len={} path_response=true",
            address_hash,
            app_data.as_ref().map(Vec::len).unwrap_or(0)
        );
        destination.announce_with_context(OsRng, app_data.as_deref(), true)?
    };
    send_packet(&emitter.handler, packet).await;
    Ok(())
}

/// Announces every entry of `single_in_destinations` as a path response and
/// returns how many announces were handed to the transport; `name` is the
/// transport's, for the line a packet that fails to build leaves. The
/// entries are copied out under one short handler lock, so a destination
/// registered while the loop runs is left to its own registration announce,
/// and one no longer registered when its announce is built is skipped.
/// Destinations that need no grind are sent at once and the others are each
/// sent as their stamp wait ends, so a grind no longer holds back
/// destinations that are already stamped; the grinds themselves still run one
/// at a time. A transport stop during a stamp wait ends the loop.
#[deny(clippy::await_holding_invalid_type)]
pub(crate) async fn announce_all_destinations_as_path_response(
    emitter: &Arc<AnnounceEmitter>,
    name: &str,
) -> usize {
    let destinations = {
        let handler = emitter.handler.lock().await;
        handler
            .single_in_destinations
            .iter()
            .map(|(address_hash, destination)| (*address_hash, destination.clone()))
            .collect::<Vec<_>>()
    };
    let mut announced = 0;
    let mut waits = JoinSet::new();
    let mut waiting = std::collections::HashMap::new();
    for (address_hash, destination) in destinations {
        match logged_stamp_wait(emitter, &destination, address_hash).await {
            None => {
                announced += usize::from(
                    send_registered_path_response(emitter, name, address_hash, &destination).await,
                );
            }
            Some(wait) => {
                let task = waits
                    .spawn(async move { (address_hash, destination, wait.finished().await) });
                waiting.insert(task.id(), address_hash);
            }
        }
    }
    while let Some(joined) = waits.join_next().await {
        match joined {
            Ok((_, _, false)) => return announced,
            Ok((address_hash, destination, true)) => {
                announced += usize::from(
                    send_registered_path_response(emitter, name, address_hash, &destination).await,
                );
            }
            Err(error) => {
                let destination = waiting
                    .get(&error.id())
                    .map_or_else(|| "<unknown>".to_string(), AddressHash::short);
                log::warn!(
                    "tp({}): path-response stamp wait dst={destination} did not finish cleanly: {error}",
                    name
                );
            }
        }
    }
    announced
}

/// Sends `destination`'s path response when it is still the registered handle for
/// `address_hash`, returning whether a packet was handed to the transport.
#[deny(clippy::await_holding_invalid_type)]
async fn send_registered_path_response(
    emitter: &Arc<AnnounceEmitter>,
    name: &str,
    address_hash: AddressHash,
    destination: &Arc<Mutex<SingleInputDestination>>,
) -> bool {
    let Some(app_data) = registered_app_data(emitter, address_hash, destination).await else {
        log::debug!(
            "tp({}): path-response announce dst={} skipped, no longer registered",
            name,
            address_hash.short()
        );
        return false;
    };
    match send_path_response(emitter, destination, address_hash, app_data).await {
        Ok(()) => true,
        Err(error) => {
            log_shared_instance_announce_unsent(
                name,
                "path-response announce",
                address_hash,
                &error,
            );
            false
        }
    }
}

/// Holds the handler guard across the dispatch like `Transport::send_packet`
/// and `Transport::send_broadcast`.
#[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
pub(in crate::transport) async fn send_packet(
    handler: &Arc<Mutex<TransportHandler>>,
    packet: Packet,
) {
    handler.lock().await.send_packet(packet).await;
}
