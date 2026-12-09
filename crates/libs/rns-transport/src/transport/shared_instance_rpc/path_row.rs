//! The `path_table` reply as `get_path_table` builds it
//! (`RNS/Reticulum.py:1638-1648`): an array of one map per known
//! destination, `{"hash": dst_hash, "timestamp": path_table[dst][0], "via":
//! path_table[dst][1], "hops": path_hops, "expires": path_table[dst][3],
//! "interface": str(path_table[dst][5])}`. RNS 1.6.2 adds `value`, `used`,
//! `lr_cost`, `interface_hash` and `state` (RNS 1.6.2
//! `RNS/Reticulum.py:2051-2057`).

use rmpv::Value;

use super::decode::{
    optional_bin, optional_f64, optional_u64, required, required_hash, required_str, required_u64,
    wrong_type, Map,
};
use super::RpcError;
use crate::hash::AddressHash;

/// One row of the shared instance's path table (`RNS/Reticulum.py:1638-1648`).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub struct PathRow {
    /// The destination hash, the `path_table` key (`RNS/Reticulum.py:1642`).
    pub hash: AddressHash,
    /// `path_table[dst][0]`, when the path was learned, as a Unix time
    /// (`RNS/Reticulum.py:1642`). A path dropped through `expire_path` but
    /// not yet culled carries `0` here (`RNS/Transport.py:3219-3226`).
    pub timestamp: f64,
    /// `path_table[dst][1]`, the `received_from` of the announce that
    /// taught the path (`RNS/Reticulum.py:1643`): the transport identity
    /// of the relaying node when the announce carried a transport header,
    /// and the destination hash itself when it was heard directly
    /// (`RNS/Transport.py:2177-2178`, `:2202`), so a direct one-hop row
    /// has `via == hash`.
    pub via: AddressHash,
    /// `path_table[dst][2]`, the hop count to the destination
    /// (`RNS/Reticulum.py:1643`).
    pub hops: u8,
    /// `path_table[dst][3]`, when the path expires, as a Unix time
    /// (`RNS/Reticulum.py:1644`).
    pub expires: f64,
    /// `str(path_table[dst][5])`, the receiving interface in its
    /// `Type[name]` form (`RNS/Reticulum.py:1645`).
    pub interface: String,
    /// The stamp value of the destination's last announce,
    /// `known_destinations[dst][6]` (RNS 1.6.2 `RNS/Reticulum.py:2049`,
    /// `:2053`), `0` for an unstamped announce (RNS 1.6.2
    /// `RNS/Identity.py:110`). `None` from a server that predates the key or
    /// when the destination is not known.
    pub value: Option<f64>,
    /// `path_table[dst][7]`, when the path last carried traffic, as a Unix
    /// time (RNS 1.6.2 `RNS/Reticulum.py:2054`, `RNS/Transport.py:1692`,
    /// `:2492`), `0` while unused (RNS 1.6.2 `RNS/Transport.py:3768`).
    pub used: Option<f64>,
    /// The link establishment cost the destination announced,
    /// `known_destinations[dst][7]` (RNS 1.6.2 `RNS/Reticulum.py:2050`,
    /// `:2054`); `None` when it announced none.
    pub lr_cost: Option<f64>,
    /// `path_table[dst][5].get_hash()`, the receiving interface's SHA-256
    /// over its `str()` (RNS 1.6.2 `RNS/Reticulum.py:2056`,
    /// `RNS/Interfaces/Interface.py:208-210`), equal to that interface's
    /// `hash` in the `interface_stats` reply.
    pub interface_hash: Option<Vec<u8>>,
    /// `Transport.get_path_state(dst)` (RNS 1.6.2 `RNS/Reticulum.py:2057`,
    /// `RNS/Transport.py:3884-3885`). A non-negative integer outside 0, 1
    /// and 2, a state a newer server may define, reads `None` and is logged
    /// at warn with the destination hash and the value, which `raw` keeps.
    /// A value that is not a non-negative integer is `RpcError::Decode`.
    pub state: Option<PathState>,
    /// This entry's whole map as received (`RNS/Reticulum.py:1642-1645`),
    /// any key a newer server adds included.
    pub raw: Value,
}

/// Whether the destination answers on this path, the `STATE_*` constants
/// of RNS 1.6.2 `RNS/Transport.py:220-222`. A destination Python has not
/// marked reads [`PathState::Unknown`] (RNS 1.6.2
/// `RNS/Transport.py:3884-3885`).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathState {
    /// `STATE_UNKNOWN`, `0` (RNS 1.6.2 `RNS/Transport.py:220`).
    Unknown,
    /// `STATE_UNRESPONSIVE`, `1` (RNS 1.6.2 `RNS/Transport.py:221`).
    Unresponsive,
    /// `STATE_RESPONSIVE`, `2` (RNS 1.6.2 `RNS/Transport.py:222`).
    Responsive,
}

pub(super) fn path_table(value: Value) -> Result<Vec<PathRow>, RpcError> {
    value
        .as_array()
        .ok_or_else(|| RpcError::Decode("reply is not an array".to_string()))?
        .iter()
        .map(path_row)
        .collect()
}

fn path_row(entry: &Value) -> Result<PathRow, RpcError> {
    let map = entry
        .as_map()
        .ok_or_else(|| RpcError::Decode("path_table entry is not a map".to_string()))?;
    let hash = required_hash(map, "hash")?;
    Ok(PathRow {
        hash,
        timestamp: required_f64(map, "timestamp")?,
        via: required_hash(map, "via")?,
        hops: u8::try_from(required_u64(map, "hops")?)
            .map_err(|_| wrong_type("hops", "a hop count"))?,
        expires: required_f64(map, "expires")?,
        interface: required_str(map, "interface")?,
        value: optional_f64(map, "value")?,
        used: optional_f64(map, "used")?,
        lr_cost: optional_f64(map, "lr_cost")?,
        interface_hash: optional_bin(map, "interface_hash")?,
        state: optional_u64(map, "state")?.and_then(|state| path_state(&hash, state)),
        raw: entry.clone(),
    })
}

/// A state outside the three Python defines reads `None` rather than failing
/// the whole reply, so a server that adds a state keeps its path table
/// readable.
fn path_state(hash: &AddressHash, state: u64) -> Option<PathState> {
    match state {
        0 => Some(PathState::Unknown),
        1 => Some(PathState::Unresponsive),
        2 => Some(PathState::Responsive),
        _ => {
            log::warn!(
                "shared instance rpc path state unrecognized hash={} state={}",
                hash.to_hex_string(),
                state
            );
            None
        }
    }
}

/// A Python float arrives as msgpack float, but `expire_path` writes the
/// int `0` into the timestamp slot (`RNS/Transport.py:3219-3226`), so both
/// read as a number.
fn required_f64(map: &Map, key: &str) -> Result<f64, RpcError> {
    required(map, key)?.as_f64().ok_or_else(|| wrong_type(key, "a number"))
}
