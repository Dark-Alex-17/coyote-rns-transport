//! The `interface_stats` reply as `get_interface_stats` builds it
//! (`RNS/Reticulum.py:1405-1628`): a map with an `interfaces` array of
//! per-interface maps. Keys arrive as msgpack str (`RNS.vendor.umsgpack`).
//! The map helpers below also serve the path-table and rate-table decoders.

use rmpv::Value;

use super::{InterfaceStat, InterfaceStats, RpcError};
use crate::hash::{AddressHash, ADDRESS_HASH_SIZE};

pub(super) type Map = [(Value, Value)];

pub(super) fn interface_stats(value: Value) -> Result<InterfaceStats, RpcError> {
    let map = value.as_map().ok_or_else(|| RpcError::Decode("reply is not a map".to_string()))?;
    let interfaces = required(map, "interfaces")?
        .as_array()
        .ok_or_else(|| wrong_type("interfaces", "array"))?
        .iter()
        .map(interface_stat)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(InterfaceStats { interfaces, raw: value })
}

/// One `ifstats` dict (`RNS/Reticulum.py:1409-1410`, `:1501-1503`,
/// `:1527-1566`; RNS 1.6.2 `RNS/Reticulum.py:1933-1947`).
fn interface_stat(entry: &Value) -> Result<InterfaceStat, RpcError> {
    let map = entry
        .as_map()
        .ok_or_else(|| RpcError::Decode("interfaces entry is not a map".to_string()))?;
    Ok(InterfaceStat {
        name: required_str(map, "name")?,
        short_name: required_str(map, "short_name")?,
        kind: required_str(map, "type")?,
        online: required(map, "status")?.as_bool().ok_or_else(|| wrong_type("status", "bool"))?,
        peers: optional_u64(map, "peers")?,
        clients: optional_u64(map, "clients")?,
        rxb: required_u64(map, "rxb")?,
        txb: required_u64(map, "txb")?,
        tunnel_id: optional_bin(map, "tunnel_id")?,
        remote_transport_id: optional_hash(map, "remote_transport_id")?,
        rem_impl: optional_str(map, "rem_impl")?,
        rem_vers: optional(map, "rem_vers", "array of non-negative integers or nil", |value| {
            value.as_array()?.iter().map(Value::as_u64).collect()
        })?,
        rem_is_tn: optional(map, "rem_is_tn", "bool or nil", Value::as_bool)?,
        rem_dst_cost: optional_f64(map, "rem_dst_cost")?,
        rem_pr_cost: optional_f64(map, "rem_pr_cost")?,
        raw: entry.clone(),
    })
}

pub(super) fn field<'a>(map: &'a Map, key: &str) -> Option<&'a Value> {
    map.iter().find(|(name, _)| name.as_str() == Some(key)).map(|(_, value)| value)
}

pub(super) fn required<'a>(map: &'a Map, key: &str) -> Result<&'a Value, RpcError> {
    field(map, key).ok_or_else(|| RpcError::Decode(format!("missing key {key:?}")))
}

pub(super) fn required_str(map: &Map, key: &str) -> Result<String, RpcError> {
    required(map, key)?.as_str().map(str::to_owned).ok_or_else(|| wrong_type(key, "str"))
}

pub(super) fn required_u64(map: &Map, key: &str) -> Result<u64, RpcError> {
    required(map, key)?.as_u64().ok_or_else(|| wrong_type(key, "non-negative integer"))
}

/// A Python float arrives as msgpack float, but `expire_path` writes the
/// int `0` into the path timestamp slot (`RNS/Transport.py:3219-3226`) and
/// RNS 1.5.2 starts `blocked_until` at the int `0`
/// (`RNS/Transport.py:2306`), so both read as a number.
pub(super) fn required_f64(map: &Map, key: &str) -> Result<f64, RpcError> {
    required(map, key)?.as_f64().ok_or_else(|| wrong_type(key, "a number"))
}

/// Python packs `bytes` as msgpack bin (`RNS/vendor/umsgpack.py:505-506`).
pub(super) fn required_hash(map: &Map, key: &str) -> Result<AddressHash, RpcError> {
    address_hash(required(map, key)?).ok_or_else(|| wrong_type(key, "a 16-byte bin"))
}

/// Absent and nil both read `None`; any other value `read` turns down is a
/// decode error saying `expected`.
pub(super) fn optional<T>(
    map: &Map,
    key: &str,
    expected: &str,
    read: impl FnOnce(&Value) -> Option<T>,
) -> Result<Option<T>, RpcError> {
    match field(map, key) {
        None | Some(Value::Nil) => Ok(None),
        Some(value) => read(value).map(Some).ok_or_else(|| wrong_type(key, expected)),
    }
}

/// Absent and nil both read `None`: Python writes `None` for a `clients`
/// attribute an interface lacks and omits `peers` for one without the
/// attribute (`RNS/Reticulum.py:1409-1410`, `:1501-1503`).
pub(super) fn optional_u64(map: &Map, key: &str) -> Result<Option<u64>, RpcError> {
    optional(map, key, "non-negative integer or nil", Value::as_u64)
}

/// Reads an int as well as a float, since Python fills some float slots
/// with an int default (`RNS/Identity.py:110`, RNS 1.6.2).
pub(super) fn optional_f64(map: &Map, key: &str) -> Result<Option<f64>, RpcError> {
    optional(map, key, "a number or nil", Value::as_f64)
}

fn optional_str(map: &Map, key: &str) -> Result<Option<String>, RpcError> {
    optional(map, key, "str or nil", |value| value.as_str().map(str::to_owned))
}

pub(super) fn optional_bin(map: &Map, key: &str) -> Result<Option<Vec<u8>>, RpcError> {
    optional(map, key, "bin or nil", |value| match value {
        Value::Binary(bytes) => Some(bytes.clone()),
        _ => None,
    })
}

fn optional_hash(map: &Map, key: &str) -> Result<Option<AddressHash>, RpcError> {
    optional(map, key, "a 16-byte bin or nil", address_hash)
}

fn address_hash(value: &Value) -> Option<AddressHash> {
    match value {
        Value::Binary(bytes) => {
            <[u8; ADDRESS_HASH_SIZE]>::try_from(bytes.as_slice()).ok().map(AddressHash::new)
        }
        _ => None,
    }
}

pub(super) fn wrong_type(key: &str, expected: &str) -> RpcError {
    RpcError::Decode(format!("key {key:?} is not {expected}"))
}
