use rns_transport::destination::SingleInputDestination;
use rns_transport::error::RnsError;
use rns_transport::transport::Transport;
use std::fmt;
use std::future::Future;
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

impl fmt::Display for AnnounceSendOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Queued => write!(f, "queued"),
            Self::Throttled => {
                write!(f, "not sent: an announce of the destination is already deferred")
            }
            Self::StampUnavailable => write!(f, "not sent: {}", RnsError::StampUnavailable),
            Self::Pending => write!(
                f,
                "outcome unknown after {ANNOUNCE_SEND_WAIT:?}; the transport finishes it in the background"
            ),
            Self::Failed(error) => write!(f, "not sent: {error}"),
        }
    }
}

/// The level an outcome is logged at, `None` for a queued announce, which is not logged.
pub(crate) fn level_of(outcome: &AnnounceSendOutcome) -> Option<log::Level> {
    match outcome {
        AnnounceSendOutcome::Queued => None,
        AnnounceSendOutcome::Throttled
        | AnnounceSendOutcome::StampUnavailable
        | AnnounceSendOutcome::Pending => Some(log::Level::Debug),
        AnnounceSendOutcome::Failed(_) => Some(log::Level::Warn),
    }
}

/// Runs `future` for at most `wait`, `None` when the wait ended first.
pub(crate) async fn bounded<F: Future>(wait: Duration, future: F) -> Option<F::Output> {
    tokio::time::timeout(wait, future).await.ok()
}

/// Announces `destination`, waiting at most [`ANNOUNCE_SEND_WAIT`], and logs an outcome
/// other than a queued announce under `what`.
pub(crate) async fn try_announce_logged(
    transport: &Transport,
    destination: &Arc<tokio::sync::Mutex<SingleInputDestination>>,
    app_data: Option<&[u8]>,
    what: &str,
) {
    let result =
        bounded(ANNOUNCE_SEND_WAIT, transport.try_send_announce(destination, app_data)).await;
    let outcome = AnnounceSendOutcome::of(result);
    if let Some(level) = level_of(&outcome) {
        log::log!(level, "[daemon] {what} {outcome}");
    }
}

#[cfg(test)]
#[path = "announce_send_tests.rs"]
mod tests;
