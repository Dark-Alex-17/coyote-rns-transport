use serde_json::Value;

use super::*;

fn path_request_fixture() -> Value {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../test-support/fixtures/rns_1_6_2_stamps.json"))
            .expect("reference fixture");
    fixture["path_request"].clone()
}

fn fixture_bytes(group: &Value, key: &str) -> Vec<u8> {
    hex::decode(group[key].as_str().expect("hex string")).expect("hex")
}

fn form(length: usize) -> Value {
    path_request_fixture()["forms"]
        .as_array()
        .expect("forms")
        .iter()
        .find(|form| form["length"].as_u64() == Some(length as u64))
        .unwrap_or_else(|| panic!("no {length}-byte form"))
        .clone()
}

fn fixture_stamp() -> [u8; 14] {
    fixture_bytes(&path_request_fixture(), "stamp").try_into().expect("14-byte stamp")
}

#[test]
fn lengths_are_python_path_request_lengths() {
    assert_eq!(PATH_REQUEST_LEGACY_LENGTH, 32);
    assert_eq!(PATH_REQUEST_LENGTH, 48);
    assert_eq!(PATH_REQUEST_STAMPED_LENGTH, 64);
    assert_eq!(PATH_REQUEST_EXT_LENGTH, 16);
    assert_eq!(PATH_REQUEST_EXT_MARKER, 0xC1);
}

#[test]
fn split_request_accepts_only_python_lengths() {
    let data = [0x5a_u8; 80];
    for length in [0, 15, 16, 17, 31, 33, 47, 49, 63, 65, 80] {
        assert_eq!(PathRequestStampExt::split_request(&data[..length]), None, "length {length}");
    }
    for length in [PATH_REQUEST_LEGACY_LENGTH, PATH_REQUEST_LENGTH] {
        let (request, ext) =
            PathRequestStampExt::split_request(&data[..length]).expect("accepted length");
        assert_eq!(request.len(), length);
        assert_eq!(ext, None, "length {length} carries no block");
    }
    let (request, ext) = PathRequestStampExt::split_request(&data[..PATH_REQUEST_STAMPED_LENGTH])
        .expect("stamped length");
    assert_eq!(request.len(), PATH_REQUEST_LENGTH);
    assert_eq!(ext.expect("a block").to_bytes(), [0x5a; PATH_REQUEST_EXT_LENGTH]);
}

#[test]
fn python_stamped_request_splits_into_request_and_block() {
    let data = fixture_bytes(&form(64), "data");

    let (request, ext) = PathRequestStampExt::split_request(&data).expect("stamped request");
    let ext = ext.expect("a block");

    assert_eq!(request, &data[..PATH_REQUEST_LENGTH]);
    assert_eq!(ext.to_bytes()[..], data[PATH_REQUEST_LENGTH..]);
    assert_eq!(ext.stamp(), Some(&fixture_stamp()));
}

#[test]
fn python_unstamped_and_legacy_requests_carry_no_block() {
    for length in [48, 32] {
        let data = fixture_bytes(&form(length), "data");
        let (request, ext) = PathRequestStampExt::split_request(&data).expect("accepted form");
        assert_eq!(request, &data[..], "{length}-byte form");
        assert_eq!(ext, None, "{length}-byte form");
    }
}

#[test]
fn encoder_writes_the_python_block() {
    let data = fixture_bytes(&form(64), "data");

    let ext = PathRequestStampExt::new(fixture_stamp());

    assert_eq!(ext.to_bytes()[..], data[PATH_REQUEST_LENGTH..]);
    assert_eq!(ext.to_bytes()[..2], [PATH_REQUEST_EXT_MARKER, 0x00]);
}

#[test]
fn another_marker_carries_no_stamp() {
    let mut block = PathRequestStampExt::new(fixture_stamp()).to_bytes();
    block[0] = 0xC2;
    let data = [[0x11_u8; PATH_REQUEST_LENGTH].as_slice(), &block].concat();

    let (_, ext) = PathRequestStampExt::split_request(&data).expect("stamped length");
    let ext = ext.expect("a block");

    assert_eq!(ext.stamp(), None);
    assert!(!ext.validate(&[0; 16], &[0; 16], 0.0), "no stamp validates at no cost");
}

#[test]
fn relay_flags_still_carry_a_stamp_that_validates() {
    let pr = path_request_fixture();
    let destination = fixture_bytes(&pr, "destination_hash");
    let tag = fixture_bytes(&pr, "tag");
    let required = pr["required_cost"].as_f64().expect("required_cost");
    let mut data = fixture_bytes(&form(64), "data");
    data[PATH_REQUEST_LENGTH + 1] = 0xFF;

    let (_, ext) = PathRequestStampExt::split_request(&data).expect("stamped length");
    let ext = ext.expect("a block");

    assert_eq!(ext.to_bytes()[..2], [PATH_REQUEST_EXT_MARKER, 0xFF]);
    assert_eq!(ext.stamp(), Some(&fixture_stamp()));
    assert!(ext.validate(&destination, &tag, required));
}

#[test]
fn python_stamp_validates_at_the_required_cost_only_for_its_request() {
    let pr = path_request_fixture();
    let destination = fixture_bytes(&pr, "destination_hash");
    let tag = fixture_bytes(&pr, "tag");
    let required = pr["required_cost"].as_f64().expect("required_cost");
    let value = pr["stamp_value"].as_f64().expect("stamp_value");
    let ext = PathRequestStampExt::new(fixture_stamp());

    assert!(ext.validate(&destination, &tag, required));
    assert!(ext.validate(&destination, &tag, value));
    assert!(!ext.validate(&destination, &tag, value + 1.0 / 256.0));
    let other_tag = fixture_bytes(&form(48), "data")[32..].to_vec();
    assert!(!ext.validate(&destination, &other_tag, required));
}

/// The `path_request_stamp_ext_decode` fuzz target's oracle.
fn check_path_request_stamp_ext(bytes: &[u8]) {
    const STAMP_START: usize = PATH_REQUEST_LENGTH + 2;
    let accepted = matches!(
        bytes.len(),
        PATH_REQUEST_LEGACY_LENGTH | PATH_REQUEST_LENGTH | PATH_REQUEST_STAMPED_LENGTH
    );
    match PathRequestStampExt::split_request(bytes) {
        Some((request, ext)) => {
            assert!(accepted, "a {}-byte request was split", bytes.len());
            match ext {
                Some(ext) => {
                    assert_eq!(bytes.len(), PATH_REQUEST_STAMPED_LENGTH);
                    assert_eq!(request, &bytes[..PATH_REQUEST_LENGTH]);
                    assert_eq!(ext.to_bytes()[..], bytes[PATH_REQUEST_LENGTH..]);
                    let marked = bytes[PATH_REQUEST_LENGTH] == PATH_REQUEST_EXT_MARKER;
                    assert_eq!(
                        ext.stamp().map(|stamp| &stamp[..]),
                        marked.then(|| &bytes[STAMP_START..])
                    );
                }
                None => {
                    assert_ne!(bytes.len(), PATH_REQUEST_STAMPED_LENGTH);
                    assert_eq!(request, bytes);
                }
            }
        }
        None => assert!(!accepted, "a {}-byte request was refused", bytes.len()),
    }
}

#[test]
fn fuzz_smoke_path_request_stamp_ext_decoder_does_not_panic() {
    for fill in [0x00, PATH_REQUEST_EXT_MARKER, 0xFF] {
        for len in 0..=80 {
            check_path_request_stamp_ext(&vec![fill; len]);
            for (marker, flags) in
                [(PATH_REQUEST_EXT_MARKER, 0x00), (PATH_REQUEST_EXT_MARKER, 0xFF), (0xC2, 0x00)]
            {
                let mut bytes = vec![fill; len];
                if let Some(start) = len.checked_sub(PATH_REQUEST_EXT_LENGTH) {
                    bytes[start] = marker;
                    bytes[start + 1] = flags;
                }
                check_path_request_stamp_ext(&bytes);
            }
        }
    }
}
