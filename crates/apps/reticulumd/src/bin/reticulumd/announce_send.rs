use rns_transport::destination::SingleInputDestination;
use rns_transport::error::RnsError;
use rns_transport::transport::Transport;
use std::sync::Arc;
use std::time::Duration;

/// How long a daemon announce waits for the transport before its caller moves on.
/// Dropping the wait does not cancel the announce or a pending grind
/// (`Transport::try_send_announce`); the transport finishes the send and logs a failure.
pub(crate) const ANNOUNCE_SEND_WAIT: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub(crate) enum AnnounceSendOutcome {
    /// Sent, or deferred by the same-second throttle, which sends it later.
    Queued,
    /// Dropped by the throttle because an announce of the destination is already deferred.
    Throttled,
    /// No stamp, because the grind ended without one or the transport stopped; the
    /// transport logs this at debug too, so a shutdown does not warn once per announce.
    StampUnavailable,
    /// Not finished when the wait ended, so whether it is sent is not known yet.
    Pending,
    Failed(RnsError),
}

impl AnnounceSendOutcome {
    /// Classifies a `try_send_announce` result, `None` when the wait ended first.
    pub(crate) fn of(result: Option<Result<(), RnsError>>) -> Self {
        match result {
            Some(Ok(())) => Self::Queued,
            Some(Err(RnsError::AnnounceThrottled)) => Self::Throttled,
            Some(Err(RnsError::StampUnavailable)) => Self::StampUnavailable,
            Some(Err(error)) => Self::Failed(error),
            None => Self::Pending,
        }
    }
}

/// Announces `destination`, waiting at most [`ANNOUNCE_SEND_WAIT`], and logs an outcome
/// other than a queued announce under `what`.
pub(crate) async fn try_announce_logged(
    transport: &Transport,
    destination: &Arc<tokio::sync::Mutex<SingleInputDestination>>,
    app_data: Option<&[u8]>,
    what: &str,
) {
    let result = tokio::time::timeout(
        ANNOUNCE_SEND_WAIT,
        transport.try_send_announce(destination, app_data),
    )
    .await
    .ok();
    match AnnounceSendOutcome::of(result) {
        AnnounceSendOutcome::Queued => {}
        AnnounceSendOutcome::Throttled => log::debug!(
            "[daemon] {what} not sent: an announce of the destination is already deferred"
        ),
        AnnounceSendOutcome::StampUnavailable => {
            log::debug!("[daemon] {what} not sent: {}", RnsError::StampUnavailable)
        }
        AnnounceSendOutcome::Pending => log::debug!(
            "[daemon] {what} outcome unknown after {ANNOUNCE_SEND_WAIT:?}; the transport finishes it in the background"
        ),
        AnnounceSendOutcome::Failed(error) => log::warn!("[daemon] {what} not sent: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sent_or_deferred_announce_is_queued() {
        assert!(matches!(AnnounceSendOutcome::of(Some(Ok(()))), AnnounceSendOutcome::Queued));
    }

    #[test]
    fn a_throttled_announce_is_not_a_failure() {
        assert!(matches!(
            AnnounceSendOutcome::of(Some(Err(RnsError::AnnounceThrottled))),
            AnnounceSendOutcome::Throttled
        ));
    }

    #[test]
    fn an_elapsed_wait_is_pending() {
        assert!(matches!(AnnounceSendOutcome::of(None), AnnounceSendOutcome::Pending));
    }

    #[test]
    fn a_stampless_announce_is_not_a_failure() {
        assert!(matches!(
            AnnounceSendOutcome::of(Some(Err(RnsError::StampUnavailable))),
            AnnounceSendOutcome::StampUnavailable
        ));
    }

    #[test]
    fn other_errors_are_failures() {
        assert!(matches!(
            AnnounceSendOutcome::of(Some(Err(RnsError::NoPath))),
            AnnounceSendOutcome::Failed(RnsError::NoPath)
        ));
    }
}
