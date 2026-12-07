use super::*;
use crate::destination::{AnnounceInfo, AnnounceStampStatus};

/// The stamp policy and interface manager, read under one handler lock that is
/// released before the announce is validated.
pub(in crate::transport) async fn admission_context(
    handler_arc: &Arc<Mutex<TransportHandler>>,
) -> (StampPolicy, Arc<Mutex<InterfaceManager>>) {
    let handler = handler_arc.lock().await;
    (handler.config.stamp_policy().clone(), handler.iface_manager.clone())
}

/// Validates `packet` at the policy's announce stamp cost and applies the policy's
/// stamp enforcement (`RNS/Identity.py:891-897`). `Ok(None)` is an announce the policy
/// drops for its stamp, already logged; an unstamped or under-stamped announce the policy
/// does not enforce is returned with its app data unchanged.
pub(in crate::transport) fn validate_admitted_announce<'a>(
    policy: &StampPolicy,
    packet: &'a Packet,
) -> Result<Option<AnnounceInfo<'a>>, RnsError> {
    let announce =
        DestinationAnnounce::validate_with_cost(packet, Some(policy.destination_cost()))?;
    if !policy.enforces() {
        return Ok(Some(announce));
    }
    match announce.stamp_status() {
        AnnounceStampStatus::Valid => Ok(Some(announce)),
        AnnounceStampStatus::Unstamped => {
            log::debug!("dropping announce for {}: no stamp", packet.destination);
            Ok(None)
        }
        AnnounceStampStatus::Insufficient(value) => {
            log::debug!(
                "dropping announce for {}: invalid stamp value {value} below {}",
                packet.destination,
                policy.destination_cost()
            );
            Ok(None)
        }
    }
}
