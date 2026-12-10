#![no_main]

use libfuzzer_sys::fuzz_target;
use rns_transport::discovery::announce::{
    decode_announce, decode_plain_announce, DiscoveryAnnounceError,
};
use rns_transport::discovery::DiscoveredInterface;

fn check(result: Result<DiscoveredInterface, DiscoveryAnnounceError>) {
    if let Ok(record) = result {
        assert_eq!(record.transport_id.len(), 32);
        assert!(record.transport_id.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
}

fuzz_target!(|data: &[u8]| {
    for required_value in [0.0, 16.0] {
        check(decode_plain_announce(data, "network", &[], 1, 1.0, required_value));
        check(decode_announce(
            data,
            "network",
            &[],
            1,
            1.0,
            required_value,
            Some(|body: &[u8]| Some(body.to_vec())),
        ));
    }
});
