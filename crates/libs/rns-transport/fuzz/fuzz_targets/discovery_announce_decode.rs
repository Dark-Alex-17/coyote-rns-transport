#![no_main]

use libfuzzer_sys::fuzz_target;
use rns_transport::discovery::announce::{
    decode_announce, decode_plain_announce, DiscoveryAnnounceError, FLAG_ENCRYPTED,
};
use rns_transport::discovery::DiscoveredInterface;
use std::sync::OnceLock;

const FIXTURE: &str = include_str!("../../../test-support/fixtures/rns_1_6_2_stamps.json");
const NETWORK_ID: &str = "network";

fn check(
    result: Result<DiscoveredInterface, DiscoveryAnnounceError>,
    required_value: f64,
    allowed_network_ids: &[String],
) {
    if let Ok(record) = result {
        assert_eq!(record.transport_id.len(), 32);
        assert!(record.transport_id.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert!(record.value.is_finite(), "accepted value {}", record.value);
        assert!(record.value >= required_value, "{} below {required_value}", record.value);
        assert!(
            allowed_network_ids.is_empty() || allowed_network_ids.iter().any(|id| id == NETWORK_ID),
            "accepted from a network outside the allowed list"
        );
    }
}

fn hex_bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks(2)
        .map(|pair| {
            let digits = std::str::from_utf8(pair).expect("fixture hex is ASCII");
            u8::from_str_radix(digits, 16).expect("fixture hex digits")
        })
        .collect()
}

/// The Python 1.6.2 discovery payloads, the unexpanded and legacy formats, from the
/// fixture's `discovery.formats` section; the cargo-fuzz corpus directory is not committed.
fn seeds() -> &'static [Vec<u8>] {
    static SEEDS: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    SEEDS.get_or_init(|| {
        let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture JSON");
        let formats =
            fixture["discovery"]["formats"].as_object().expect("discovery.formats object");
        let seeds: Vec<_> = formats
            .values()
            .map(|format| hex_bytes(format["payload"].as_str().expect("payload hex string")))
            .collect();
        assert_eq!(seeds.len(), 2, "the unexpanded and legacy payloads");
        seeds
    })
}

fn decode_all(payload: &[u8]) {
    let allowed_lists =
        [Vec::new(), vec![NETWORK_ID.to_string()], vec!["another network".to_string()]];
    for required_value in [0.0, 16.0] {
        for allowed in &allowed_lists {
            check(
                decode_plain_announce(payload, NETWORK_ID, allowed, 1, 1.0, required_value),
                required_value,
                allowed,
            );
            check(
                decode_announce(
                    payload,
                    NETWORK_ID,
                    allowed,
                    1,
                    1.0,
                    required_value,
                    Some(|body: &[u8]| Some(body.to_vec())),
                ),
                required_value,
                allowed,
            );
            let failing = decode_announce(
                payload,
                NETWORK_ID,
                allowed,
                1,
                1.0,
                required_value,
                Some(|_: &[u8]| None),
            );
            assert!(
                !(payload.first().is_some_and(|flags| flags & FLAG_ENCRYPTED != 0)
                    && failing.is_ok()),
                "an encrypted payload was accepted although decryption failed"
            );
            check(failing, required_value, allowed);
        }
    }
}

fuzz_target!(|data: &[u8]| {
    decode_all(data);
    for seed in seeds() {
        let mut xored = seed.clone();
        for (index, byte) in data.iter().enumerate() {
            xored[index % seed.len()] ^= byte;
        }
        decode_all(&xored);
        decode_all(&seed[..data.len().min(seed.len())]);
    }
});
