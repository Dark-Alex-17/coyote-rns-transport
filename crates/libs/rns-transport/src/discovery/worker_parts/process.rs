use super::WorkerSettings;
use crate::discovery::announce::{decode_announce, DiscoveryAnnounceError, FLAG_ENCRYPTED};
use crate::discovery::DiscoveredInterface;
use crate::ratchets::{decrypt_with_identity, now_secs};
use crate::transport::{AnnounceEvent, TransportHandler, PATHFINDER_M};
use std::io;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

enum Refused {
    Announce(DiscoveryAnnounceError),
    Store { discovery_hash: Vec<u8>, error: io::Error },
}

/// Decodes and stores one accepted announce and returns the stored record. Events are
/// handled one at a time, so a burst queues in the announce stream rather than in the
/// blocking pool; Python drops what arrives while a stamp is being validated
/// (`RNS/Discovery.py:319-321`).
pub(super) async fn process_event(
    name: &str,
    event: AnnounceEvent,
    handler: &Arc<Mutex<TransportHandler>>,
    settings: &WorkerSettings,
    cancel: &CancellationToken,
) -> Option<DiscoveredInterface> {
    // Python's handler does not set receive_path_responses (`RNS/Transport.py:2904-2906`).
    if event.name_hash != settings.name_hash || event.is_path_response {
        return None;
    }
    let source = event.destination.lock().await.desc.identity.address_hash;
    let short = source.short();
    if usize::from(event.hops) > PATHFINDER_M - 1 {
        log::debug!("tp({name}): discovery announce from {short} ignored: {} hops", event.hops);
        return None;
    }
    let app_data = event.app_data.as_slice().to_vec();
    let identity = if app_data.first().is_some_and(|flags| flags & FLAG_ENCRYPTED != 0) {
        // Read per announce, so a network identity set after start applies.
        let identity = tokio::select! {
            biased;
            () = cancel.cancelled() => return None,
            handler = handler.lock() => handler.network_identity().cloned(),
        };
        if identity.is_none() {
            log::debug!(
                "tp({name}): discovery announce from {short} ignored: encrypted, no network identity"
            );
            return None;
        }
        identity
    } else {
        None
    };
    let network_id = hex::encode(source.as_slice());
    let allowed = settings.allowed_network_ids.clone();
    let required_value = settings.required_value;
    let hops = event.hops;
    let store = settings.store.clone();
    // Never raced against the cancel: a stop waits for a started write to finish.
    let job = tokio::task::spawn_blocking(move || -> Result<DiscoveredInterface, Refused> {
        let record = decode_announce(
            &app_data,
            &network_id,
            &allowed,
            hops,
            now_secs(),
            required_value,
            identity.map(|identity| {
                move |ciphertext: &[u8]| {
                    decrypt_with_identity(&identity, identity.address_hash().as_slice(), ciphertext)
                        .ok()
                }
            }),
        )
        .map_err(Refused::Announce)?;
        let discovery_hash = record.discovery_hash.clone();
        store.observe(record).map_err(|error| Refused::Store { discovery_hash, error })
    });
    match job.await {
        Ok(Ok(record)) => {
            log::debug!(
                "tp({name}): discovered {:?} {} hop(s) away from {short} with stamp value {}: {:?}",
                record.interface_type,
                record.hops,
                record.value,
                record.name
            );
            return Some(record);
        }
        Ok(Err(Refused::Announce(error))) => {
            log::debug!("tp({name}): discovery announce from {short} ignored: {error}");
        }
        Ok(Err(Refused::Store { error, .. })) if error.kind() == io::ErrorKind::InvalidData => {
            log::debug!("tp({name}): discovery announce from {short} not stored: {error}");
        }
        Ok(Err(Refused::Store { discovery_hash, error })) => log::warn!(
            "tp({name}): failed to store discovered interface {} from {short} in {}: {error}",
            hex::encode(&discovery_hash[..discovery_hash.len().min(4)]),
            settings.store.directory().display()
        ),
        Err(error) => {
            log::warn!("tp({name}): discovery announce from {short} not processed: {error}");
        }
    }
    None
}
