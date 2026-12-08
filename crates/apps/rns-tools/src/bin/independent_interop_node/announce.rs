use super::node::optional_bytes;
use rns_transport::destination::SingleInputDestination;
use rns_transport::error::RnsError;
use rns_transport::transport::Transport;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

/// How long the announce call waits before it replies, kept under the harness client's
/// 5 s socket timeout (`tools/scripts/independent_interop_support.py`). Dropping the wait
/// does not cancel the announce or a pending grind (`Transport::try_send_announce`).
const ANNOUNCE_RPC_WAIT: Duration = Duration::from_secs(3);

pub async fn announce(
    transport: &Transport,
    destination: &Arc<Mutex<SingleInputDestination>>,
    params: &Value,
) -> Result<Value, String> {
    let app_data = optional_bytes(params, "app_data")?;
    let sent = tokio::time::timeout(
        ANNOUNCE_RPC_WAIT,
        transport.try_send_announce(destination, app_data.as_deref()),
    )
    .await
    .ok();
    announce_reply(sent)
}

/// The reply to an announce call, from its `try_send_announce` result or `None` when
/// the wait ended first, which replies `pending` because the outcome is not known yet.
/// A sent announce and one the same-second throttle deferred are both queued.
fn announce_reply(sent: Option<Result<(), RnsError>>) -> Result<Value, String> {
    match sent {
        Some(Ok(())) => Ok(json!({"announced": true, "status": "queued"})),
        Some(Err(RnsError::AnnounceThrottled)) => {
            log::debug!("announce not sent: an announce of the destination is already deferred");
            Ok(json!({"announced": false, "status": "throttled"}))
        }
        Some(Err(error)) => Err(format!("announce not sent: {error}")),
        None => {
            log::debug!(
                "announce outcome unknown after {ANNOUNCE_RPC_WAIT:?}; the transport finishes it in the background"
            );
            Ok(json!({"announced": false, "status": "pending"}))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sent_or_deferred_announce_replies_queued() {
        assert_eq!(
            announce_reply(Some(Ok(()))),
            Ok(json!({"announced": true, "status": "queued"}))
        );
    }

    #[test]
    fn a_throttled_announce_replies_throttled() {
        assert_eq!(
            announce_reply(Some(Err(RnsError::AnnounceThrottled))),
            Ok(json!({"announced": false, "status": "throttled"}))
        );
    }

    #[test]
    fn an_elapsed_wait_replies_pending() {
        assert_eq!(announce_reply(None), Ok(json!({"announced": false, "status": "pending"})));
    }

    #[test]
    fn other_errors_fail_the_call() {
        let reply = announce_reply(Some(Err(RnsError::StampUnavailable)));
        assert!(
            matches!(&reply, Err(message) if message.starts_with("announce not sent: ")),
            "{reply:?}"
        );
    }
}
