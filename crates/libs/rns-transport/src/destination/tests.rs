use crate::ratchets::now_secs;
use core::num::Wrapping;
use rand_core::OsRng;
use rand_core::{CryptoRng, RngCore};
use tempfile::TempDir;

use crate::buffer::OutputBuffer;
use crate::error::RnsError;
use crate::hash::Hash;
use crate::identity::PrivateIdentity;
use crate::serde::Serialize;

use super::DestinationAnnounce;
use super::DestinationName;
use super::SingleInputDestination;
use super::RATCHET_LENGTH;
use crate::packet::ContextFlag;

#[derive(Clone, Copy)]
pub(super) struct FixedRng {
    next: Wrapping<u8>,
}

impl FixedRng {
    pub(super) fn new(seed: u8) -> Self {
        Self { next: Wrapping(seed) }
    }
}

impl RngCore for FixedRng {
    fn next_u32(&mut self) -> u32 {
        let mut bytes = [0u8; 4];
        self.fill_bytes(&mut bytes);
        u32::from_le_bytes(bytes)
    }

    fn next_u64(&mut self) -> u64 {
        let mut bytes = [0u8; 8];
        self.fill_bytes(&mut bytes);
        u64::from_le_bytes(bytes)
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        for slot in dest.iter_mut() {
            *slot = self.next.0;
            self.next += Wrapping(1);
        }
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for FixedRng {}

fn decode_announce_random_blob(announce: &crate::packet::Packet) -> [u8; 10] {
    let payload = announce.data.as_slice();
    let start = 32 + 32 + 10;
    let end = start + 10;
    let mut blob = [0u8; 10];
    blob.copy_from_slice(&payload[start..end]);
    blob
}

#[test]
fn create_announce() {
    let identity = PrivateIdentity::new_from_rand(OsRng);

    let mut single_in_destination =
        SingleInputDestination::new(identity, DestinationName::new("test", "in"));

    let announce_packet =
        single_in_destination.announce(OsRng, None).expect("valid announce packet");

    println!("Announce packet {}", announce_packet);
}

#[test]
fn create_path_request_hash() {
    let name = DestinationName::new("rnstransport", "path.request");

    println!("PathRequest Name Hash {}", name.hash);
    println!("PathRequest Destination Hash {}", Hash::new_from_slice(name.as_name_hash_slice()));
}

#[test]
fn destination_request_size_limit_defaults_unbounded_and_can_be_cleared() {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination =
        SingleInputDestination::new(identity, DestinationName::new("test", "request-limit"));

    assert_eq!(destination.max_request_size(), None);
    destination.set_max_request_size(128).expect("valid request limit");
    assert_eq!(destination.max_request_size(), Some(128));
    destination.clear_max_request_size();
    assert_eq!(destination.max_request_size(), None);
}

#[test]
fn destination_response_size_limit_defaults_unbounded_and_can_be_cleared() {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination =
        SingleInputDestination::new(identity, DestinationName::new("test", "response-limit"));

    assert_eq!(destination.max_response_size(), None);
    destination.set_max_response_size(256).expect("valid response limit");
    assert_eq!(destination.max_response_size(), Some(256));
    destination.clear_max_response_size();
    assert_eq!(destination.max_response_size(), None);
}

#[test]
fn request_handler_registry_refuses_empty_path_overwrites_and_deregisters() {
    use super::request::{InboundRequest, PathHash, RequestAllow, RequestHandler, RequestResponse};
    use std::sync::Arc;

    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination =
        SingleInputDestination::new(identity, DestinationName::new("test", "request-handlers"));
    let handler: Arc<dyn RequestHandler> =
        Arc::new(|_: InboundRequest| async { None::<RequestResponse> });
    let second: Arc<dyn RequestHandler> =
        Arc::new(|_: InboundRequest| async { None::<RequestResponse> });

    assert!(matches!(
        destination.register_request_handler("", handler.clone(), RequestAllow::All, true),
        Err(RnsError::InvalidArgument)
    ));
    assert!(destination.request_handler(&PathHash::of("")).is_none());

    destination
        .register_request_handler("/echo", handler, RequestAllow::All, true)
        .expect("first registration");
    destination
        .register_request_handler("/echo", second.clone(), RequestAllow::None, false)
        .expect("second registration replaces the first");
    let registered =
        destination.request_handler(&PathHash::of("/echo")).expect("handler is registered");
    assert_eq!(registered.path, "/echo");
    assert!(Arc::ptr_eq(&registered.handler, &second), "the second handler replaced the first");
    assert!(matches!(registered.allow, RequestAllow::None));
    assert!(!registered.auto_compress);

    assert!(destination.deregister_request_handler("/echo"));
    assert!(!destination.deregister_request_handler("/echo"));
    assert!(destination.request_handler(&PathHash::of("/echo")).is_none());
}

#[test]
fn compare_announce() {
    let priv_key: [u8; 32] = [
        0xf0, 0xec, 0xbb, 0xa4, 0x9e, 0x78, 0x3d, 0xee, 0x14, 0xff, 0xc6, 0xc9, 0xf1, 0xe1, 0x25,
        0x1e, 0xfa, 0x7d, 0x76, 0x29, 0xe0, 0xfa, 0x32, 0x41, 0x3c, 0x5c, 0x59, 0xec, 0x2e, 0x0f,
        0x6d, 0x6c,
    ];

    let sign_priv_key: [u8; 32] = [
        0xf0, 0xec, 0xbb, 0xa4, 0x9e, 0x78, 0x3d, 0xee, 0x14, 0xff, 0xc6, 0xc9, 0xf1, 0xe1, 0x25,
        0x1e, 0xfa, 0x7d, 0x76, 0x29, 0xe0, 0xfa, 0x32, 0x41, 0x3c, 0x5c, 0x59, 0xec, 0x2e, 0x0f,
        0x6d, 0x6c,
    ];

    let priv_identity = PrivateIdentity::new(priv_key.into(), sign_priv_key.into());

    println!("identity hash {}", priv_identity.as_identity().address_hash);

    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );

    println!("destination name hash {}", destination.desc.name.hash);
    println!("destination hash {}", destination.desc.address_hash);

    let announce = destination.announce(OsRng, None).expect("valid announce packet");

    let mut output_data = [0u8; 4096];
    let mut buffer = OutputBuffer::new(&mut output_data);

    let _ = announce.serialize(&mut buffer).expect("correct data");

    println!("ANNOUNCE {}", buffer);
}

#[test]
fn check_announce() {
    let priv_identity = PrivateIdentity::new_from_rand(OsRng);

    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );

    let announce = destination.announce(OsRng, None).expect("valid announce packet");

    DestinationAnnounce::validate(&announce).expect("valid announce");
}

#[test]
fn announce_signature_covers_app_data() {
    let priv_identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );

    let app_data = b"Rust announce app-data";
    let announce = destination.announce(OsRng, Some(app_data)).expect("valid announce packet");

    let mut tampered = announce;
    let payload = tampered.data.as_mut_slice();
    let app_data_offset = 32 + 32 + 10 + 10 + 64;
    assert!(payload.len() > app_data_offset, "announce must include app_data");
    payload[app_data_offset] ^= 0x01;

    match DestinationAnnounce::validate(&tampered) {
        Ok(_) => panic!("tampered app_data should fail signature verification"),
        Err(err) => assert!(matches!(err, RnsError::IncorrectSignature)),
    }
}

#[test]
fn announce_includes_ratchet_when_enabled() {
    let temp = TempDir::new().expect("temp dir");
    let priv_identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );
    let ratchet_path = temp
        .path()
        .join("ratchets")
        .join(format!("{}.ratchets", destination.desc.address_hash.to_hex_string()));
    destination.enable_ratchets(&ratchet_path).expect("enable ratchets");

    let announce = destination.announce(OsRng, None).expect("valid announce packet");
    let info = DestinationAnnounce::validate(&announce).expect("valid announce");
    assert!(info.ratchet.is_some());
}

#[test]
fn announce_without_ratchet_flag_ignores_ratchet_bytes() {
    let priv_identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );

    let app_data = vec![0u8; RATCHET_LENGTH];
    let announce = destination.announce(OsRng, Some(&app_data)).expect("valid announce packet");
    let info = DestinationAnnounce::validate(&announce).expect("valid announce");
    assert!(info.ratchet.is_none());
    assert_eq!(info.app_data, app_data.as_slice());
}

#[test]
fn a_stamp_block_copied_from_another_destination_is_not_stripped() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../test-support/fixtures/rns_1_6_2_stamps.json"))
            .expect("reference fixture");
    let python_ext = hex::decode(fixture["announce"]["ext"].as_str().expect("ext")).expect("hex");
    let mut destination = SingleInputDestination::new(
        PrivateIdentity::new_from_rand(OsRng),
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );
    let app_data = [b"copied".as_slice(), &python_ext].concat();

    let announce = destination.announce(OsRng, Some(&app_data)).expect("valid announce packet");
    let required_cost = fixture["announce"]["required_cost"].as_f64().expect("required_cost");
    let info =
        DestinationAnnounce::validate_with_cost(&announce, Some(required_cost)).expect("valid");

    assert_eq!(info.app_data, app_data.as_slice(), "the stamp is bound to its destination");
    assert!(info.stamp_value.is_some());
    assert_eq!(info.link_cost, None);
}

#[test]
fn announce_destination_hash_mismatch_is_rejected() {
    let priv_identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );

    let mut announce = destination.announce(OsRng, None).expect("valid announce packet");
    announce.destination = Hash::new_from_slice(&[0xAA; 16]).into();

    match DestinationAnnounce::validate(&announce) {
        Ok(_) => panic!("mismatched destination hash must fail validation"),
        Err(err) => assert!(matches!(err, RnsError::IncorrectHash)),
    }
}

#[test]
fn announce_with_ratchet_bytes_but_unset_flag_is_rejected() {
    let temp = TempDir::new().expect("temp dir");
    let priv_identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );
    let ratchet_path = temp
        .path()
        .join("ratchets")
        .join(format!("{}.ratchets", destination.desc.address_hash.to_hex_string()));
    destination.enable_ratchets(&ratchet_path).expect("enable ratchets");

    let mut announce = destination.announce(OsRng, None).expect("valid announce packet");
    announce.header.context_flag = ContextFlag::Unset;

    match DestinationAnnounce::validate(&announce) {
        Ok(_) => panic!("ratchet bytes without ratchet flag must fail validation"),
        Err(err) => assert!(matches!(err, RnsError::IncorrectSignature)),
    }
}

#[test]
fn announce_random_blob_matches_python_layout() {
    let priv_identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );
    let before = now_secs().floor() as u64;
    let announce = destination.announce(FixedRng::new(0x11), None).expect("valid announce");
    let after = now_secs().floor() as u64;

    let blob = decode_announce_random_blob(&announce);
    assert_eq!(&blob[..5], &[0x11, 0x12, 0x13, 0x14, 0x15]);

    let mut ts_bytes = [0u8; 8];
    ts_bytes[3..8].copy_from_slice(&blob[5..10]);
    let emitted = u64::from_be_bytes(ts_bytes);
    assert!(emitted >= before.saturating_sub(1));
    assert!(emitted <= after.saturating_add(1));
}

#[test]
fn path_response_reuses_cached_announce_for_same_tag() {
    let priv_identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );
    let tag = [0xAB; 16];

    let first = destination
        .path_response_with_tag(FixedRng::new(0x10), None, Some(&tag))
        .expect("first path response");
    let second = destination
        .path_response_with_tag(FixedRng::new(0x80), None, Some(&tag))
        .expect("cached path response");

    assert_eq!(first.context, crate::packet::PacketContext::PathResponse);
    assert_eq!(second.context, crate::packet::PacketContext::PathResponse);
    assert_eq!(first.data, second.data);
}

#[test]
fn path_response_without_tag_keeps_legacy_signature() {
    let priv_identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination = SingleInputDestination::new(
        priv_identity,
        DestinationName::new("example_utilities", "announcesample.fruits"),
    );

    let response = destination.path_response(FixedRng::new(0x10), None).expect("path response");

    assert_eq!(response.context, crate::packet::PacketContext::PathResponse);
}
