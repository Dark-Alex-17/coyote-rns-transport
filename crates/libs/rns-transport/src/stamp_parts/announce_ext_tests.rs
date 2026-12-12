use serde_json::Value;

use super::*;

fn announce_fixture() -> Value {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../test-support/fixtures/rns_1_6_2_stamps.json"))
            .expect("reference fixture");
    fixture["announce"].clone()
}

fn fixture_bytes(group: &Value, key: &str) -> Vec<u8> {
    hex::decode(group[key].as_str().expect("hex string")).expect("hex")
}

#[test]
fn block_length_is_python_ext_payload_length() {
    assert_eq!(ANNOUNCE_EXT_LENGTH, 18);
    assert_eq!(fixture_bytes(&announce_fixture(), "ext").len(), ANNOUNCE_EXT_LENGTH);
}

#[test]
fn python_ext_block_decodes_its_stamp_and_link_cost() {
    let announce = announce_fixture();
    let mut app_data = b"leading app data".to_vec();
    app_data.extend(fixture_bytes(&announce, "ext"));

    let ext = AnnounceStampExt::from_app_data(&app_data).expect("known-format block");

    assert_eq!(ext.stamp()[..], fixture_bytes(&announce, "stamp")[..]);
    assert_eq!(Some(ext.link_cost()), announce["lr_cost"].as_f64());
}

#[test]
fn split_hands_back_the_app_data_before_the_block() {
    let block = fixture_bytes(&announce_fixture(), "ext");
    let app_data = [b"leading app data".as_slice(), &block].concat();

    let (prefix, ext) = AnnounceStampExt::split_app_data(&app_data).expect("known-format block");
    assert_eq!(prefix, b"leading app data");
    assert_eq!(Some(ext), AnnounceStampExt::from_app_data(&app_data));

    let (empty, _) = AnnounceStampExt::split_app_data(&block).expect("block alone");
    assert!(empty.is_empty());
}

#[test]
fn encoder_writes_the_python_ext_block() {
    let announce = announce_fixture();
    let stamp: [u8; 14] = fixture_bytes(&announce, "stamp").try_into().expect("14-byte stamp");
    let link_cost = announce["lr_cost"].as_f64().expect("lr_cost");

    let ext = AnnounceStampExt::new(stamp, link_cost);

    assert_eq!(ext.to_bytes()[..], fixture_bytes(&announce, "ext")[..]);
    assert_eq!(AnnounceStampExt::from_app_data(&ext.to_bytes()), Some(ext));
}

#[test]
fn encoder_quantizes_the_link_cost_it_carries() {
    let ext = AnnounceStampExt::new([0x11; 14], 7.3);

    assert_eq!(ext.link_cost(), crate::stamp::quantize_cost(7.3));
    let block = ext.to_bytes();
    assert_eq!(block[..2], [ANNOUNCE_EXT_MARKER, 0x00]);
    assert_eq!(block[16..], [0x4D, 0x07]);
    assert_eq!(AnnounceStampExt::from_app_data(&block), Some(ext));
}

#[test]
fn encoder_clamps_a_nan_negative_or_over_cap_link_cost() {
    let cap = f64::from(STAMP_COST_CAP);
    for (link_cost, expected) in [(f64::NAN, cap), (-1.0, 0.0), (101.0, cap)] {
        let ext = AnnounceStampExt::new([0x11; 14], link_cost);

        assert_eq!(ext.link_cost(), expected, "link cost {link_cost}");
        assert_eq!(AnnounceStampExt::from_app_data(&ext.to_bytes()), Some(ext));
    }
}

#[test]
fn the_flags_byte_is_ignored() {
    let block = fixture_bytes(&announce_fixture(), "ext");
    let mut flagged = block.clone();
    flagged[1] = 0xFF;
    assert_eq!(AnnounceStampExt::from_app_data(&flagged), AnnounceStampExt::from_app_data(&block));
    assert!(AnnounceStampExt::from_app_data(&flagged).is_some());
}

#[test]
fn short_unmarked_extended_and_over_cap_blocks_are_unstamped() {
    let ext = fixture_bytes(&announce_fixture(), "ext");
    assert_eq!(ext.len(), ANNOUNCE_EXT_LENGTH);
    assert!(AnnounceStampExt::from_app_data(&ext[1..]).is_none());
    assert!(AnnounceStampExt::from_app_data(&[]).is_none());

    let mut unmarked = ext.clone();
    unmarked[0] = 0x00;
    assert!(AnnounceStampExt::from_app_data(&unmarked).is_none());

    let mut extended = ext.clone();
    extended[ANNOUNCE_EXT_LENGTH - 1] |= 0x80;
    assert!(AnnounceStampExt::from_app_data(&extended).is_none());

    let mut over_cap = ext.clone();
    over_cap[ANNOUNCE_EXT_LENGTH - 2] = 0x01;
    over_cap[ANNOUNCE_EXT_LENGTH - 1] = 0x64;
    assert!(AnnounceStampExt::from_app_data(&over_cap).is_none());
    over_cap[ANNOUNCE_EXT_LENGTH - 2] = 0x00;
    let at_cap = AnnounceStampExt::from_app_data(&over_cap).expect("the cap is a known format");
    assert_eq!(at_cap.link_cost(), f64::from(STAMP_COST_CAP));
}
