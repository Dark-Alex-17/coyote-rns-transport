use super::node::optional_bytes;
use rns_transport::destination::SingleInputDestination;
use rns_transport::error::RnsError;
use rns_transport::transport::Transport;
use serde_json::{json, Value};
use std::fmt;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

/// How long the announce call waits before it replies, kept under the harness client's
/// 5 s socket timeout (`tools/scripts/independent_interop_support.py`). Dropping the wait
/// does not cancel the announce or a pending grind (`Transport::try_send_announce`).
const ANNOUNCE_RPC_WAIT: Duration = Duration::from_secs(3);

#[derive(Debug)]
enum AnnounceOutcome {
    /// Sent, or deferred by the same-second throttle, which sends it later.
    Queued,
    /// Dropped by the throttle because an announce of the destination is already deferred.
    Throttled,
    /// Not finished when the wait ended, so whether it is sent is not known yet.
    Pending,
    Failed(RnsError),
}

impl AnnounceOutcome {
    /// Classifies a `try_send_announce` result, `None` when the wait ended first.
    fn of(sent: Option<Result<(), RnsError>>) -> Self {
        match sent {
            Some(Ok(())) => Self::Queued,
            Some(Err(RnsError::AnnounceThrottled)) => Self::Throttled,
            Some(Err(error)) => Self::Failed(error),
            None => Self::Pending,
        }
    }
}

impl fmt::Display for AnnounceOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Queued => write!(f, "queued"),
            Self::Throttled => {
                write!(f, "not sent: an announce of the destination is already deferred")
            }
            Self::Pending => write!(
                f,
                "outcome unknown after {ANNOUNCE_RPC_WAIT:?}; the transport finishes it in the background"
            ),
            Self::Failed(error) => write!(f, "not sent: {error}"),
        }
    }
}

/// The level an outcome is logged at. A queued announce is not logged, and a failure is
/// reported to the caller as the call's error instead.
fn level_of(outcome: &AnnounceOutcome) -> Option<log::Level> {
    match outcome {
        AnnounceOutcome::Throttled | AnnounceOutcome::Pending => Some(log::Level::Debug),
        AnnounceOutcome::Queued | AnnounceOutcome::Failed(_) => None,
    }
}

/// Runs `future` for at most `wait`, `None` when the wait ended first.
async fn bounded<F: Future>(wait: Duration, future: F) -> Option<F::Output> {
    tokio::time::timeout(wait, future).await.ok()
}

pub async fn announce(
    transport: &Transport,
    destination: &Arc<Mutex<SingleInputDestination>>,
    params: &Value,
) -> Result<Value, String> {
    let app_data = optional_bytes(params, "app_data")?;
    let address = destination.lock().await.desc.address_hash;
    let sent =
        bounded(ANNOUNCE_RPC_WAIT, transport.try_send_announce(destination, app_data.as_deref()))
            .await;
    let outcome = AnnounceOutcome::of(sent);
    if let Some(level) = level_of(&outcome) {
        log::log!(level, "announce of {address} {outcome}");
    }
    announce_reply(outcome)
}

/// The reply to an announce call; `pending` means the outcome is not known yet.
fn announce_reply(outcome: AnnounceOutcome) -> Result<Value, String> {
    match outcome {
        AnnounceOutcome::Queued => Ok(json!({"announced": true, "status": "queued"})),
        AnnounceOutcome::Throttled => Ok(json!({"announced": false, "status": "throttled"})),
        AnnounceOutcome::Pending => Ok(json!({"announced": false, "status": "pending"})),
        failed @ AnnounceOutcome::Failed(_) => Err(format!("announce {failed}")),
    }
}

#[cfg(test)]
#[path = "announce_tests.rs"]
mod tests;
