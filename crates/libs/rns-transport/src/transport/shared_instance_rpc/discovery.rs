//! The destination type registration a shared-instance client sends so that a shared
//! instance filtering on `required_only` lets the announces of that type through to it
//! (RNS 1.6.2 `RNS/Reticulum.py:2409-2422`, served at `RNS/Reticulum.py:1638-1642`).

use std::time::Duration;

use rmpv::Value;

use super::paths::request;
use super::{decode_reply, framing, open, RpcEndpoint, RpcError, RpcKey, REPLY_MAX_LEN};
use crate::hash::AddressHash;

/// Asks the shared instance to pass announces of `full_name`, such as
/// `rnstransport.discovery.interface`, on to this client even when it only admits
/// required destination types (`[filter] required_only`, RNS 1.6.2
/// `RNS/Transport.py:2124-2130`). The request is the map
/// `{"wants_destination_type": full_name, "requester": <16-byte bin>, "signature": nil}`
/// Python sends (RNS 1.6.2 `RNS/Reticulum.py:2415`); `requester` keys the registration
/// on the server, which does not check the absent signature
/// (RNS 1.6.2 `RNS/Transport.py:4916-4927`). Python uses a random per-process
/// application identity there, never the transport identity.
///
/// `Ok(true)` when the server registered the type, `Ok(false)` when it refused, as it
/// does for a blocked type. An rnsd older than this call closes without a reply, which is
/// [`RpcError::NotServed`]; a reply that is not a bool is [`RpcError::Decode`]. The
/// whole call runs under `timeout`; outrunning it is [`RpcError::Timeout`].
pub async fn wants_destination_type(
    endpoint: &RpcEndpoint,
    key: &RpcKey,
    full_name: &str,
    requester: &AddressHash,
    timeout: Duration,
) -> Result<bool, RpcError> {
    tokio::time::timeout(timeout, async {
        let request = request([
            ("wants_destination_type", Value::from(full_name)),
            ("requester", Value::Binary(requester.as_slice().to_vec())),
            ("signature", Value::Nil),
        ])?;
        let mut stream = open(endpoint, key, &request).await?;
        let reply = framing::recv_reply_frame(&mut stream, REPLY_MAX_LEN)
            .await?
            .ok_or(RpcError::NotServed)?;
        decode_reply(&reply)?
            .as_bool()
            .ok_or_else(|| RpcError::Decode("reply is not a bool".to_string()))
    })
    .await
    .map_err(|_| RpcError::Timeout)?
}
