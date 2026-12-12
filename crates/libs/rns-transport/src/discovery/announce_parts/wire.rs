use super::fields::{
    binary, boolean, field, option_f64, optional, optional_binary, optional_cost, optional_f64,
    optional_string, optional_u64, required_string, required_u64, required_u8, string,
};
use super::{
    sanitize, DiscoverableInterface, DiscoveryAnnounceError, ANNOUNCEABLE_INTERFACE_TYPES,
};
use crate::discovery::{normalized_ifac, valid_endpoint, DiscoveredInterface};
use crate::stamp::quantize_cost;
use rmpv::Value;
use sha2::{Digest, Sha256};
use std::io;

pub(super) const NAME: i64 = 0xff;
pub(super) const TRANSPORT_ID: i64 = 0xfe;
pub(super) const TRANSPORT_IMPL: i64 = 0xfd;
pub(super) const TRANSPORT_VERS: i64 = 0xfc;
pub(super) const DST_COST: i64 = 0xfb;
pub(super) const PR_COST: i64 = 0xfa;
pub(super) const INTERFACE_TYPE: i64 = 0x00;
pub(super) const TRANSPORT: i64 = 0x01;
pub(super) const REACHABLE_ON: i64 = 0x02;
pub(super) const LATITUDE: i64 = 0x03;
pub(super) const LONGITUDE: i64 = 0x04;
pub(super) const HEIGHT: i64 = 0x05;
pub(super) const PORT: i64 = 0x06;
pub(super) const IFAC_NETNAME: i64 = 0x07;
pub(super) const IFAC_NETKEY: i64 = 0x08;
pub(super) const FREQUENCY: i64 = 0x09;
pub(super) const BANDWIDTH: i64 = 0x0a;
pub(super) const SPREADING_FACTOR: i64 = 0x0b;
pub(super) const CODING_RATE: i64 = 0x0c;
pub(super) const MODULATION: i64 = 0x0d;
pub(super) const CHANNEL: i64 = 0x0e;
pub(super) const OPERATOR_LXMF_ADDRESS: i64 = 0xf0;

const TRANSPORT_ID_LENGTH: usize = 16;
const OPERATOR_LXMF_ADDRESS_LENGTH: usize = 16;

pub(super) fn encode_interface(
    interface: &DiscoverableInterface,
) -> Result<Vec<u8>, DiscoveryAnnounceError> {
    let interface_type = interface.interface_type.as_str();
    if !ANNOUNCEABLE_INTERFACE_TYPES.contains(&interface_type) {
        return Err(DiscoveryAnnounceError::UnsupportedInterface);
    }
    let mut fields = vec![
        field(INTERFACE_TYPE, Value::from(interface_type)),
        field(TRANSPORT, Value::from(interface.transport)),
        field(TRANSPORT_ID, Value::Binary(interface.transport_id.to_vec())),
        field(TRANSPORT_IMPL, Value::from("LXMF-rs")),
        field(TRANSPORT_VERS, Value::from(env!("CARGO_PKG_VERSION"))),
        field(DST_COST, Value::F64(quantize_cost(interface.destination_cost))),
        field(PR_COST, Value::F64(quantize_cost(interface.pr_cost))),
        field(NAME, Value::from(sanitize(&interface.name))),
        field(LATITUDE, option_f64(interface.latitude)),
        field(LONGITUDE, option_f64(interface.longitude)),
        field(HEIGHT, option_f64(interface.height)),
    ];
    if matches!(
        interface_type,
        "BackboneInterface" | "TCPServerInterface" | "TCPClientInterface" | "I2PInterface"
    ) {
        let endpoint =
            interface.reachable_on.as_deref().ok_or(DiscoveryAnnounceError::MissingEndpoint)?;
        if !valid_endpoint(endpoint) {
            return Err(DiscoveryAnnounceError::InvalidEndpoint);
        }
        fields.push(field(REACHABLE_ON, Value::from(sanitize(endpoint))));
    }
    if matches!(interface_type, "BackboneInterface" | "TCPServerInterface" | "TCPClientInterface") {
        fields.push(field(
            PORT,
            Value::from(interface.port.ok_or(DiscoveryAnnounceError::MissingEndpoint)?),
        ));
    }
    if let Some(value) = normalized_ifac(interface.ifac_netname.as_deref()) {
        fields.push(field(IFAC_NETNAME, Value::from(value)));
    }
    if let Some(value) = normalized_ifac(interface.ifac_netkey.as_deref()) {
        fields.push(field(IFAC_NETKEY, Value::from(value)));
    }
    if let Some(address) = interface.operator_lxmf_address {
        fields.push(field(OPERATOR_LXMF_ADDRESS, Value::Binary(address.to_vec())));
    }
    match interface_type {
        "RNodeInterface" => {
            fields.push(required_u64(FREQUENCY, interface.frequency, "frequency")?);
            fields.push(required_u64(BANDWIDTH, interface.bandwidth, "bandwidth")?);
            fields.push(required_u8(
                SPREADING_FACTOR,
                interface.spreading_factor,
                "spreading_factor",
            )?);
            fields.push(required_u8(CODING_RATE, interface.coding_rate, "coding_rate")?);
        }
        "WeaveInterface" => {
            fields.push(required_u64(FREQUENCY, interface.frequency, "frequency")?);
            fields.push(required_u64(BANDWIDTH, interface.bandwidth, "bandwidth")?);
            fields.push(required_u64(CHANNEL, interface.channel, "channel")?);
            fields.push(required_string(
                MODULATION,
                interface.modulation.as_deref(),
                "modulation",
            )?);
        }
        "KISSInterface" => {
            fields.push(required_u64(FREQUENCY, interface.frequency, "frequency")?);
            fields.push(required_u64(BANDWIDTH, interface.bandwidth, "bandwidth")?);
            fields.push(required_string(
                MODULATION,
                interface.modulation.as_deref(),
                "modulation",
            )?);
        }
        _ => {}
    }
    let mut packed = Vec::new();
    rmpv::encode::write_value(&mut packed, &Value::Map(fields))
        .map_err(|_| DiscoveryAnnounceError::InvalidMessagePack)?;
    Ok(packed)
}

pub(super) fn decode_interface(
    packed: &[u8],
    stamp: &[u8],
    value: f64,
    network_id: &str,
    hops: u8,
    received: f64,
) -> Result<DiscoveredInterface, DiscoveryAnnounceError> {
    let decoded = rmpv::decode::read_value(&mut io::Cursor::new(packed))
        .map_err(|_| DiscoveryAnnounceError::InvalidMessagePack)?;
    let map = decoded.as_map().ok_or(DiscoveryAnnounceError::InvalidMessagePack)?;
    let interface_type = string(map, INTERFACE_TYPE)?;
    let transport_id = binary(map, TRANSPORT_ID)?;
    if transport_id.len() != TRANSPORT_ID_LENGTH {
        return Err(DiscoveryAnnounceError::InvalidField(TRANSPORT_ID));
    }
    if !ANNOUNCEABLE_INTERFACE_TYPES.contains(&interface_type.as_str()) {
        return Err(DiscoveryAnnounceError::InvalidField(INTERFACE_TYPE));
    }
    let name = string(map, NAME)?;
    let discovery_hash =
        Sha256::digest(format!("{}{}", hex::encode(&transport_id), name).as_bytes()).to_vec();
    let reachable_on = optional_string(map, REACHABLE_ON)?;
    if reachable_on.as_deref().is_some_and(|endpoint| !valid_endpoint(endpoint)) {
        return Err(DiscoveryAnnounceError::InvalidEndpoint);
    }
    Ok(DiscoveredInterface {
        discovery_hash,
        interface_type,
        transport: boolean(map, TRANSPORT)?,
        impl_name: optional(map, TRANSPORT_IMPL).and_then(Value::as_str).map(ToOwned::to_owned),
        version: optional(map, TRANSPORT_VERS).and_then(Value::as_str).map(ToOwned::to_owned),
        name,
        received,
        stamp: stamp.to_vec(),
        value,
        transport_id: hex::encode(transport_id),
        network_id: network_id.to_string(),
        dst_cost: optional_cost(map, DST_COST)?,
        pr_cost: optional_cost(map, PR_COST)?,
        hops,
        latitude: optional_f64(map, LATITUDE)?,
        longitude: optional_f64(map, LONGITUDE)?,
        height: optional_f64(map, HEIGHT)?,
        operator_lxmf_address: operator_lxmf_address(map, network_id)?,
        reachable_on,
        port: optional_u64(map, PORT)?
            .map(|port| u16::try_from(port).map_err(|_| DiscoveryAnnounceError::InvalidField(PORT)))
            .transpose()?,
        ifac_netname: normalized_ifac(optional(map, IFAC_NETNAME).and_then(Value::as_str)),
        ifac_netkey: normalized_ifac(optional(map, IFAC_NETKEY).and_then(Value::as_str)),
        config_entry: None,
        discovered: 0.0,
        last_heard: 0.0,
        heard_count: 0,
        status: Default::default(),
        status_code: 0,
    })
}

/// The operator address as hex, or `None` when it is absent or not 16 bytes long. Python
/// keeps the record and drops only a wrong-length address (`RNS/Discovery.py:471-474`).
fn operator_lxmf_address(
    map: &[(Value, Value)],
    network_id: &str,
) -> Result<Option<String>, DiscoveryAnnounceError> {
    let Some(address) = optional_binary(map, OPERATOR_LXMF_ADDRESS)? else {
        return Ok(None);
    };
    if address.len() != OPERATOR_LXMF_ADDRESS_LENGTH {
        log::debug!(
            "discovery announce from network {} carries a {}-byte operator LXMF address, ignored",
            network_id.get(..8).unwrap_or(network_id),
            address.len()
        );
        return Ok(None);
    }
    Ok(Some(hex::encode(address)))
}
