#[path = "announce_parts/fields.rs"]
mod fields;
#[path = "announce_parts/stamp_check.rs"]
mod stamp_check;
#[path = "announce_parts/wire.rs"]
mod wire;

use super::DiscoveredInterface;
use crate::stamp::{generate_stamp, GrindError, GrindOptions, GrindOutcome, StampLength};
use sha2::{Digest, Sha256};
use stamp_check::verified_stamp_value;
use wire::{decode_interface, encode_interface};

/// Stamp value announced and required when none is configured
/// (`InterfaceAnnouncer.DEFAULT_STAMP_VALUE`, `RNS/Discovery.py:77`).
pub const DEFAULT_STAMP_VALUE: f64 = 16.0;
/// Workblock rounds a discovery stamp is ground over
/// (`InterfaceAnnouncer.WORKBLOCK_EXPAND_ROUNDS`, `RNS/Discovery.py:78`).
pub const WORKBLOCK_EXPAND_ROUNDS: u32 = 0;
/// Workblock rounds of announcers older than RNS 1.6.2, still accepted on receive
/// (`InterfaceAnnouncer.WORKBLOCK_EXPAND_ROUNDS_LEGACY`, `RNS/Discovery.py:79`).
pub const WORKBLOCK_EXPAND_ROUNDS_LEGACY: u32 = 20;
pub const STAMP_SIZE: usize = 32;
pub const FLAG_SIGNED: u8 = 0b0000_0001;
pub const FLAG_ENCRYPTED: u8 = 0b0000_0010;

/// Interface types a discovery announce may carry, on send and receive
/// (`InterfaceAnnouncer.DISCOVERABLE_INTERFACE_TYPES`, `RNS/Discovery.py:81-82`).
pub const ANNOUNCEABLE_INTERFACE_TYPES: &[&str] = &[
    "BackboneInterface",
    "TCPServerInterface",
    "TCPClientInterface",
    "RNodeInterface",
    "WeaveInterface",
    "I2PInterface",
    "KISSInterface",
];

#[derive(Debug, Clone, PartialEq)]
pub struct DiscoverableInterface {
    pub interface_type: String,
    pub transport: bool,
    pub transport_id: [u8; 16],
    pub name: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub height: Option<f64>,
    pub operator_lxmf_address: Option<[u8; 16]>,
    pub reachable_on: Option<String>,
    pub port: Option<u16>,
    pub ifac_netname: Option<String>,
    pub ifac_netkey: Option<String>,
    pub frequency: Option<u64>,
    pub bandwidth: Option<u64>,
    pub spreading_factor: Option<u8>,
    pub coding_rate: Option<u8>,
    pub modulation: Option<String>,
    pub channel: Option<u64>,
    /// Announce stamp cost this transport requires, announced quantized.
    pub destination_cost: f64,
    /// Path request stamp cost this transport requires, announced quantized.
    pub pr_cost: f64,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DiscoveryAnnounceError {
    #[error("interface type cannot be announced for discovery")]
    UnsupportedInterface,
    #[error("discovery announce has no reachable endpoint")]
    MissingEndpoint,
    #[error("discovery announce endpoint is not an IP address or hostname")]
    InvalidEndpoint,
    #[error("discovery announce is missing radio field {0}")]
    MissingRadioField(&'static str),
    #[error(transparent)]
    Grind(#[from] GrindError),
    #[error("discovery announce payload is too short")]
    PayloadTooShort,
    #[error("discovery announce source is not an allowed network")]
    UnauthorizedSource,
    #[error("discovery encryption requires a network identity")]
    MissingNetworkIdentity,
    #[error("encrypted discovery announce received without a decryptor")]
    EncryptedWithoutDecryptor,
    #[error("discovery announce could not be decrypted")]
    DecryptionFailed,
    #[error("discovery announce could not be encrypted")]
    EncryptionFailed,
    #[error("discovery announce stamp is below the required value")]
    InvalidStamp,
    #[error("discovery announce is not a valid msgpack map")]
    InvalidMessagePack,
    #[error("discovery announce is missing field {0:#04x}")]
    MissingField(i64),
    #[error("discovery announce has an invalid field {0:#04x}")]
    InvalidField(i64),
}

pub fn sanitize(value: &str) -> String {
    value.replace(['\n', '\r'], "").trim().to_string()
}

/// Packs `interface` and grinds its stamp at `stamp_cost` over the unexpanded workblock
/// (`RNS/Discovery.py:239-257`).
///
/// Blocks until the grind ends; run it from `tokio::task::spawn_blocking` or a
/// dedicated thread, never on an async worker. `options` carries the cancel token and
/// deadline the grind honours.
///
/// # Errors
///
/// An interface that cannot be announced, a cost [`generate_stamp`] refuses, or an
/// `encrypt` that returns `None`.
pub fn encode_announce<F>(
    interface: &DiscoverableInterface,
    stamp_cost: f64,
    options: &GrindOptions,
    encrypt: Option<F>,
) -> Result<GrindOutcome<Vec<u8>>, DiscoveryAnnounceError>
where
    F: FnOnce(&[u8]) -> Option<Vec<u8>>,
{
    let packed = encode_interface(interface)?;
    let info_hash = Sha256::digest(&packed);
    let stamp = match generate_stamp(
        info_hash.as_slice(),
        stamp_cost,
        WORKBLOCK_EXPAND_ROUNDS,
        StampLength::Discovery,
        options,
    )? {
        GrindOutcome::Found((stamp, _)) => stamp,
        GrindOutcome::Cancelled => return Ok(GrindOutcome::Cancelled),
        GrindOutcome::DeadlineExpired => return Ok(GrindOutcome::DeadlineExpired),
    };
    let mut body = packed;
    body.extend_from_slice(&stamp);
    let (flags, body) = match encrypt {
        Some(encrypt) => {
            (FLAG_ENCRYPTED, encrypt(&body).ok_or(DiscoveryAnnounceError::EncryptionFailed)?)
        }
        None => (0, body),
    };
    let mut payload = Vec::with_capacity(body.len() + 1);
    payload.push(flags);
    payload.extend_from_slice(&body);
    Ok(GrindOutcome::Found(payload))
}

/// [`encode_announce`] without encryption; it blocks the same way.
///
/// # Errors
///
/// As [`encode_announce`].
pub fn encode_plain_announce(
    interface: &DiscoverableInterface,
    stamp_cost: f64,
    options: &GrindOptions,
) -> Result<GrindOutcome<Vec<u8>>, DiscoveryAnnounceError> {
    encode_announce(interface, stamp_cost, options, None::<fn(&[u8]) -> Option<Vec<u8>>>)
}

pub fn decode_announce<F>(
    payload: &[u8],
    network_id: &str,
    allowed_network_ids: &[String],
    hops: u8,
    received: f64,
    required_value: f64,
    decrypt: Option<F>,
) -> Result<DiscoveredInterface, DiscoveryAnnounceError>
where
    F: FnOnce(&[u8]) -> Option<Vec<u8>>,
{
    if !allowed_network_ids.is_empty()
        && !allowed_network_ids.iter().any(|allowed| allowed == network_id)
    {
        return Err(DiscoveryAnnounceError::UnauthorizedSource);
    }
    let (&flags, body) = payload.split_first().ok_or(DiscoveryAnnounceError::PayloadTooShort)?;
    let decrypted;
    let body = if flags & FLAG_ENCRYPTED != 0 {
        let decrypt = decrypt.ok_or(DiscoveryAnnounceError::EncryptedWithoutDecryptor)?;
        decrypted = decrypt(body).ok_or(DiscoveryAnnounceError::DecryptionFailed)?;
        decrypted.as_slice()
    } else {
        body
    };
    if body.len() <= STAMP_SIZE {
        return Err(DiscoveryAnnounceError::PayloadTooShort);
    }
    let (packed, stamp) = body.split_at(body.len() - STAMP_SIZE);
    let value = verified_stamp_value(packed, stamp, required_value)
        .ok_or(DiscoveryAnnounceError::InvalidStamp)?;
    decode_interface(packed, stamp, value, network_id, hops, received)
}

pub fn decode_plain_announce(
    payload: &[u8],
    network_id: &str,
    allowed_network_ids: &[String],
    hops: u8,
    received: f64,
    required_value: f64,
) -> Result<DiscoveredInterface, DiscoveryAnnounceError> {
    decode_announce(
        payload,
        network_id,
        allowed_network_ids,
        hops,
        received,
        required_value,
        None::<fn(&[u8]) -> Option<Vec<u8>>>,
    )
}

#[cfg(test)]
mod tests {
    include!("announce_tests.rs");
}
