//! The request a receiver sends when an advertisement carried no hashmap,
//! against the bytes RNS 1.6.2 builds for it (`RNS/Resource.py:960-991`).

use rns_transport::hash::Hash;
use rns_transport::packet::PacketContext;
use rns_transport::resource::{HashmapStatus, ResourceRequest};

use super::{bytes, fixture};

#[test]
fn empty_hashmap_request_matches_python() {
    let fixture = fixture();
    let case = &fixture["resource_request"];
    let resource_hash: [u8; 32] =
        bytes(case, "resource_hash").try_into().expect("32-byte resource hash");
    let request_data = bytes(case, "request_data");

    let request = ResourceRequest {
        hashmap: HashmapStatus::Empty,
        resource_hash: Hash::new(resource_hash),
        requested_hashes: Vec::new(),
    };
    assert_eq!(request.encode(), request_data);
    assert_eq!(ResourceRequest::decode(&request_data).expect("decode"), request);
    assert!(request.wants_hashmap());
    assert_eq!(case["hashmap_is_empty"].as_u64(), Some(u64::from(request_data[0])));
    assert_eq!(case["context"].as_u64(), Some(u64::from(PacketContext::ResourceRequest as u8)));
}
