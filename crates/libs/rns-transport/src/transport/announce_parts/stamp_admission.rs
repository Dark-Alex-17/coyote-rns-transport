use super::invalid_announces::{InvalidAnnounce, InvalidAnnounceKey};
use super::*;
use crate::destination::{AnnounceInfo, AnnounceStampStatus};
use crate::stamp::{cost_in_range, STAMP_COST_CAP};

/// An announce that passed validation, or one the policy drops for its stamp.
pub(in crate::transport) enum Admitted<'a> {
    Announce(Box<AnnounceInfo<'a>>),
    StampDropped(InvalidAnnounce),
}

/// The stamp policy, the interface manager and any cached reason to refuse `key`,
/// read under one handler lock that is released before the announce is validated.
pub(in crate::transport) async fn admission_context(
    handler_arc: &Arc<Mutex<TransportHandler>>,
    key: &InvalidAnnounceKey,
) -> (StampPolicy, Arc<Mutex<InterfaceManager>>, Option<InvalidAnnounce>) {
    let mut handler = handler_arc.lock().await;
    let policy = handler.config.stamp_policy().clone();
    let cached = handler.invalid_announces.rejection(key, policy.destination_cost());
    (policy, handler.iface_manager.clone(), cached)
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
    let fault = matches!(err, RnsError::InvalidArgument) && !cost_in_range(cost);
    if fault {
        log::error!(
            "stamp policy announce cost {cost} is outside 0..={STAMP_COST_CAP}; \
             received announces cannot be validated until the configuration is fixed"
        );
    }
    fault
}

/// Validates `packet` at the policy's announce stamp cost and applies the policy's
/// stamp enforcement (`RNS/Identity.py:891-897`). A stamp drop is already logged; an
/// unstamped or under-stamped announce the policy does not enforce is returned with
/// its app data unchanged.
pub(in crate::transport) fn validate_admitted_announce<'a>(
    policy: &StampPolicy,
    packet: &'a Packet,
) -> Result<Admitted<'a>, RnsError> {
    let announce =
        DestinationAnnounce::validate_with_cost(packet, Some(policy.destination_cost()))?;
    if !policy.enforces() {
        return Ok(Admitted::Announce(Box::new(announce)));
    }
    match announce.stamp_status() {
        AnnounceStampStatus::Valid => Ok(Admitted::Announce(Box::new(announce))),
        AnnounceStampStatus::Unstamped => {
            log::debug!("dropping announce for {}: no stamp", packet.destination);
            Ok(Admitted::StampDropped(InvalidAnnounce::NoStamp))
        }
        AnnounceStampStatus::Insufficient(value) => {
            log::debug!(
                "dropping announce for {}: invalid stamp value {value} below {}",
                packet.destination,
                policy.destination_cost()
            );
            Ok(Admitted::StampDropped(InvalidAnnounce::InsufficientStamp(value)))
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
