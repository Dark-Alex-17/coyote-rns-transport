//! The `rate_table` reply as `get_rate_table` builds it: an array of one map
//! per destination whose announces were rate checked, `{"hash": dst_hash,
//! "last": ..., "rate_violations": ..., "blocked_until": ..., "timestamps":
//! [...]}` (RNS 1.6.2 `RNS/Reticulum.py:2073-2080`, the entry from
//! `AnnounceRateTable.items`, RNS 1.6.2 `RNS/Storage.py:157-165`; the same
//! five keys in RNS 1.5.2 `RNS/Reticulum.py:1657-1669`). Only an announce received on
//! an interface with an `announce_rate_target` is checked, and never a path
//! response (RNS 1.6.2 `RNS/Transport.py:2703-2708`), so a destination heard
//! only from a shared-instance client, whose `LocalInterface` has no target
//! (RNS 1.6.2 `RNS/Interfaces/LocalInterface.py:120`, `:405`), has no entry.

use rmpv::Value;

use super::decode::{required, required_f64, required_hash, required_u64, wrong_type};
use super::RpcError;
use crate::hash::AddressHash;

/// One entry of the shared instance's announce rate table. Every time is a
/// Unix time in seconds, Python's `time.time()` (RNS 1.6.2
/// `RNS/Transport.py:2699`).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub struct RateEntry {
    /// The destination hash, the `announce_rate_table` key (RNS 1.6.2
    /// `RNS/Reticulum.py:2077`).
    pub hash: AddressHash,
    /// The announce the current rate is measured from: the first one, moved
    /// on by each announce that does not block (RNS 1.6.2
    /// `RNS/Storage.py:94-103`).
    pub last: f64,
    /// Announces that came sooner than the interface's target after `last`,
    /// less one for each that came later (RNS 1.6.2 `RNS/Storage.py:95-98`).
    pub rate_violations: u64,
    /// Until when the destination's announces are not rebroadcast and
    /// update only the routing data of its path (RNS 1.6.2
    /// `RNS/Transport.py:2725`, `:2839-2845`): `last + target + penalty`
    /// once the violations pass the grace (RNS 1.6.2
    /// `RNS/Storage.py:100-101`). `0` for a destination that was
    /// never blocked, the float `0.0` from RNS 1.6.2 (`RNS/Storage.py:77`)
    /// and the int `0` from 1.5.2 (`RNS/Transport.py:2306`), so both read as
    /// a number. A past time means the block has run out.
    pub blocked_until: f64,
    /// When the most recent announces arrived, oldest first, at most
    /// `MAX_RATE_TIMESTAMPS = 16` of them (RNS 1.6.2 `RNS/Transport.py:241`,
    /// `RNS/Storage.py:162-163`).
    pub timestamps: Vec<f64>,
    /// This entry's whole map as received, any key a newer server adds
    /// included.
    pub raw: Value,
}

/// The entries of a reply already known to be an array; the not-an-array
/// case is the caller's, since it reads as `RpcError::NotServed`.
pub(super) fn rate_table(entries: &[Value]) -> Result<Vec<RateEntry>, RpcError> {
    entries.iter().map(rate_entry).collect()
}

fn rate_entry(entry: &Value) -> Result<RateEntry, RpcError> {
    let map = entry
        .as_map()
        .ok_or_else(|| RpcError::Decode("rate_table entry is not a map".to_string()))?;
    Ok(RateEntry {
        hash: required_hash(map, "hash")?,
        last: required_f64(map, "last")?,
        rate_violations: required_u64(map, "rate_violations")?,
        blocked_until: required_f64(map, "blocked_until")?,
        timestamps: required(map, "timestamps")?
            .as_array()
            .and_then(|stamps| stamps.iter().map(Value::as_f64).collect())
            .ok_or_else(|| wrong_type("timestamps", "an array of numbers"))?,
        raw: entry.clone(),
    })
}

/// The `blocked_until` of `destination`'s entry when it is later than `now`,
/// the test rnpath applies (RNS 1.6.2 `RNS/Utilities/rnpath.py:391`).
/// Python's never-blocked `0` stays `None` even for a `now` before 1970.
pub(super) fn blocked_until_at(
    entries: &[RateEntry],
    destination: &AddressHash,
    now: f64,
) -> Option<f64> {
    entries
        .iter()
        .find(|entry| entry.hash == *destination)
        .map(|entry| entry.blocked_until)
        .filter(|until| *until > now.max(0.0))
}
