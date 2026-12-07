use super::*;
use crate::destination::{AnnounceInfo, AnnounceStampStatus};
use crate::stamp::STAMP_COST_CAP;

/// The stamp policy and interface manager, read under one handler lock that is
/// released before the announce is validated.
pub(in crate::transport) async fn admission_context(
    handler_arc: &Arc<Mutex<TransportHandler>>,
) -> (StampPolicy, Arc<Mutex<InterfaceManager>>) {
    let handler = handler_arc.lock().await;
    (handler.config.stamp_policy().clone(), handler.iface_manager.clone())
}

/// Whether `err` from [`validate_admitted_announce`] is the validator refusing our own
/// announce stamp cost rather than anything the peer sent, logged as a configuration
/// fault when it is. Such an announce is dropped without blaming its interface.
pub(in crate::transport) fn is_policy_cost_fault(policy: &StampPolicy, err: &RnsError) -> bool {
    is_cost_fault(policy.destination_cost(), err)
}

/// `StampPolicy`'s builders keep its costs in range, so this holds only if that check
/// and the validator's ever disagree.
fn is_cost_fault(cost: f64, err: &RnsError) -> bool {
    let fault = matches!(err, RnsError::InvalidArgument)
        && !(0.0..=f64::from(STAMP_COST_CAP)).contains(&cost);
    if fault {
        log::error!(
            "stamp policy announce cost {cost} is outside 0..={STAMP_COST_CAP}; \
             received announces cannot be validated until the configuration is fixed"
        );
    }
    fault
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stamp::DESTINATION_COST;

    #[test]
    fn only_an_out_of_range_cost_refused_as_an_argument_is_a_policy_fault() {
        for cost in [f64::NAN, -1.0, f64::from(STAMP_COST_CAP) + 1.0, f64::INFINITY] {
            assert!(is_cost_fault(cost, &RnsError::InvalidArgument), "{cost}");
            assert!(!is_cost_fault(cost, &RnsError::IncorrectSignature), "{cost}");
        }
        for cost in [0.0, DESTINATION_COST, f64::from(STAMP_COST_CAP)] {
            assert!(!is_cost_fault(cost, &RnsError::InvalidArgument), "{cost}");
        }
        assert!(!is_policy_cost_fault(&StampPolicy::python_1_6_2(), &RnsError::InvalidArgument));
    }
}
