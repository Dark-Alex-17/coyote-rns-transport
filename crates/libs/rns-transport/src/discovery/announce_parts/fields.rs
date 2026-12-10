use super::{sanitize, DiscoveryAnnounceError};
use crate::stamp::quantize_cost;
use rmpv::Value;

pub(super) fn field(key: i64, value: Value) -> (Value, Value) {
    (Value::from(key), value)
}
pub(super) fn option_f64(value: Option<f64>) -> Value {
    value.map_or(Value::Nil, Value::F64)
}
pub(super) fn required_u64(
    key: i64,
    value: Option<u64>,
    name: &'static str,
) -> Result<(Value, Value), DiscoveryAnnounceError> {
    value
        .map(|value| field(key, Value::from(value)))
        .ok_or(DiscoveryAnnounceError::MissingRadioField(name))
}
pub(super) fn required_u8(
    key: i64,
    value: Option<u8>,
    name: &'static str,
) -> Result<(Value, Value), DiscoveryAnnounceError> {
    required_u64(key, value.map(u64::from), name)
}
pub(super) fn required_string(
    key: i64,
    value: Option<&str>,
    name: &'static str,
) -> Result<(Value, Value), DiscoveryAnnounceError> {
    value
        .map(|value| field(key, Value::from(sanitize(value))))
        .ok_or(DiscoveryAnnounceError::MissingRadioField(name))
}
fn entry(map: &[(Value, Value)], key: i64) -> Option<&Value> {
    map.iter().find(|(candidate, _)| candidate.as_i64() == Some(key)).map(|(_, value)| value)
}
fn value(map: &[(Value, Value)], key: i64) -> Result<&Value, DiscoveryAnnounceError> {
    entry(map, key).ok_or(DiscoveryAnnounceError::MissingField(key))
}
pub(super) fn optional(map: &[(Value, Value)], key: i64) -> Option<&Value> {
    entry(map, key).filter(|value| !value.is_nil())
}
pub(super) fn optional_binary(
    map: &[(Value, Value)],
    key: i64,
) -> Result<Option<Vec<u8>>, DiscoveryAnnounceError> {
    optional(map, key)
        .map(|value| {
            value.as_slice().map(ToOwned::to_owned).ok_or(DiscoveryAnnounceError::InvalidField(key))
        })
        .transpose()
        .map(|value| value.filter(|bytes| bytes.len() == 16))
}
pub(super) fn string(map: &[(Value, Value)], key: i64) -> Result<String, DiscoveryAnnounceError> {
    value(map, key)?
        .as_str()
        .map(ToOwned::to_owned)
        .ok_or(DiscoveryAnnounceError::InvalidField(key))
}
pub(super) fn optional_string(
    map: &[(Value, Value)],
    key: i64,
) -> Result<Option<String>, DiscoveryAnnounceError> {
    optional(map, key)
        .map(|value| {
            value.as_str().map(ToOwned::to_owned).ok_or(DiscoveryAnnounceError::InvalidField(key))
        })
        .transpose()
}
pub(super) fn binary(map: &[(Value, Value)], key: i64) -> Result<Vec<u8>, DiscoveryAnnounceError> {
    value(map, key)?
        .as_slice()
        .map(ToOwned::to_owned)
        .ok_or(DiscoveryAnnounceError::InvalidField(key))
}
pub(super) fn boolean(map: &[(Value, Value)], key: i64) -> Result<bool, DiscoveryAnnounceError> {
    value(map, key)?.as_bool().ok_or(DiscoveryAnnounceError::InvalidField(key))
}
pub(super) fn optional_f64(
    map: &[(Value, Value)],
    key: i64,
) -> Result<Option<f64>, DiscoveryAnnounceError> {
    optional(map, key)
        .map(|value| value.as_f64().ok_or(DiscoveryAnnounceError::InvalidField(key)))
        .transpose()
}
pub(super) fn optional_u64(
    map: &[(Value, Value)],
    key: i64,
) -> Result<Option<u64>, DiscoveryAnnounceError> {
    optional(map, key)
        .map(|value| value.as_u64().ok_or(DiscoveryAnnounceError::InvalidField(key)))
        .transpose()
}
/// A quantized cost when `key` is present. Unlike the other optional fields an
/// explicit nil is invalid, because Python passes it straight to `quantize_cost`
/// (`RNS/Discovery.py:356-357`).
pub(super) fn optional_cost(
    map: &[(Value, Value)],
    key: i64,
) -> Result<Option<f64>, DiscoveryAnnounceError> {
    entry(map, key)
        .map(|value| {
            value.as_f64().map(quantize_cost).ok_or(DiscoveryAnnounceError::InvalidField(key))
        })
        .transpose()
}
