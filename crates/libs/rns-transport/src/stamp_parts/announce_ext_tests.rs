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
