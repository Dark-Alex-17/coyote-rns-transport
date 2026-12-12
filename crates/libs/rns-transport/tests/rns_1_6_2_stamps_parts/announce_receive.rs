//! Received 1.6 announces against the pinned Python 1.6.2 validator: every fixture case
//! is validated at Python's required cost and must yield the app data, stamp value and
//! link cost Python's `Identity.validate_announce` returned without stamp enforcement
//! (`RNS/Identity.py:840-931` @1.6.2).

use rns_transport::destination::{AnnounceInfo, AnnounceStampStatus, DestinationAnnounce};
use rns_transport::error::RnsError;
use rns_transport::packet::{ContextFlag, Packet};
use rns_transport::stamp::{
    DEFAULT_LINK_COST, DESTINATION_COST, DESTINATION_VALUE, STAMP_COST_CAP,
};
use serde_json::Value;

use super::{bytes, fixture, number};

/// App data as the fixture records it: `null` is Python's `None` and `""` is `b""`; the
/// crate hands on either as empty app data.
fn optional_bytes(value: &Value) -> Vec<u8> {
    match value {
        Value::Null => Vec::new(),
        Value::String(text) => hex::decode(text).expect("app_data hex"),
        other => panic!("app_data is null or a hex string, got {other}"),
    }
}

/// The status the crate reports for the verdict Python's enforcing `validate_announce`
/// returned, with the value Python measured when it rejected the stamp as insufficient.
fn expected_status(case: &Value) -> AnnounceStampStatus {
    let verdict = &case["python_validate_announce"];
    if *verdict == Value::Bool(true) {
        return AnnounceStampStatus::Valid;
    }
    match verdict.as_str() {
        Some("no_stamp") => AnnounceStampStatus::Unstamped,
        Some("invalid_stamp") => AnnounceStampStatus::Insufficient(
            case["python_unenforced"]["stamp_value"].as_f64().expect("insufficient stamp value"),
        ),
        _ => panic!("unexpected python_validate_announce {verdict} in {}", case["name"]),
    }
}

fn case<'a>(announce: &'a Value, name: &str) -> &'a Value {
    announce["cases"]
        .as_array()
        .expect("announce cases")
        .iter()
        .find(|case| case["name"] == name)
        .unwrap_or_else(|| panic!("no announce case {name}"))
}

fn announce_packet(case: &Value) -> Packet {
    Packet::from_bytes(&bytes(case, "raw")).expect("Python announce packet")
}

#[test]
fn received_announces_match_python_validate_announce() {
    let fixture = fixture();
    let announce = &fixture["announce"];
    let required_cost = number(announce, "required_cost");
    assert_eq!(required_cost, DESTINATION_COST, "the fixture validates at Python's default");
    assert_eq!(number(announce, "emit_value"), DESTINATION_VALUE, "Python's DESTINATION_VALUE");
    assert_eq!(number(announce, "lr_cost"), DEFAULT_LINK_COST, "Python's LR_COST");
    for case in announce["cases"].as_array().expect("announce cases") {
        let name = case["name"].as_str().expect("announce case name");
        let packet = announce_packet(case);
        let info = DestinationAnnounce::validate_with_cost(&packet, Some(required_cost))
            .unwrap_or_else(|err| panic!("{name}: {err:?}"));
        let python = &case["python_unenforced"];
        assert_eq!(info.app_data, optional_bytes(&python["app_data"]), "{name} app_data");
        assert_eq!(info.stamp_value, python["stamp_value"].as_f64(), "{name} stamp_value");
        assert_eq!(info.link_cost, python["lr_cost"].as_f64(), "{name} link_cost");
        assert_eq!(info.stamp_status(), expected_status(case), "{name} status");
        let ratchet = match &case["ratchet"] {
            Value::Null => None,
            Value::String(text) => Some(hex::decode(text).expect("ratchet hex")),
            other => panic!("{name}: ratchet is null or a hex string, got {other}"),
        };
        assert_eq!(info.ratchet.map(Vec::from), ratchet, "{name} ratchet");

        let default = DestinationAnnounce::validate(&packet).expect("default cost validates");
        let at_default = DestinationAnnounce::validate_with_cost(&packet, Some(DESTINATION_COST))
            .expect("DESTINATION_COST validates");
        let unset = DestinationAnnounce::validate_with_cost(&packet, None).expect("None validates");
        let outcome = stamp_outcome(&at_default);
        assert_eq!(stamp_outcome(&default), outcome, "{name}: validate uses DESTINATION_COST");
        assert_eq!(stamp_outcome(&unset), outcome, "{name}: None is DESTINATION_COST");
    }
}

fn stamp_outcome(
    info: &AnnounceInfo<'_>,
) -> (Vec<u8>, Option<f64>, Option<f64>, AnnounceStampStatus) {
    (info.app_data.to_vec(), info.stamp_value, info.link_cost, info.stamp_status())
}

#[test]
fn a_valid_stamp_is_stripped_back_to_the_signed_app_data() {
    let fixture = fixture();
    let announce = &fixture["announce"];
    let required_cost = Some(number(announce, "required_cost"));
    for name in ["stamped", "stamped-no-app-data", "lxmf-msgpack", "ratcheted-stamped"] {
        let case = case(announce, name);
        let packet = announce_packet(case);
        let info = DestinationAnnounce::validate_with_cost(&packet, required_cost).expect(name);
        assert_eq!(info.app_data, optional_bytes(&case["app_data"]), "{name}");
        assert_eq!(info.stamp_value, announce["stamp_value"].as_f64(), "{name}");
        assert_eq!(info.link_cost, announce["lr_cost"].as_f64(), "{name}");
    }
}

#[test]
fn a_ratcheted_stamped_announce_parses_the_ratchet_before_the_ext_block() {
    let fixture = fixture();
    let announce = &fixture["announce"];
    let case = case(announce, "ratcheted-stamped");
    let packet = announce_packet(case);
    assert_eq!(packet.header.context_flag, ContextFlag::Set);

    let info =
        DestinationAnnounce::validate_with_cost(&packet, Some(number(announce, "required_cost")))
            .expect("ratcheted announce");
    assert_eq!(info.ratchet.map(Vec::from), Some(bytes(case, "ratchet")));
    assert_eq!(info.app_data, optional_bytes(&case["app_data"]), "the ext block is stripped");
    assert_eq!(info.stamp_status(), AnnounceStampStatus::Valid);
    assert_eq!(info.link_cost, announce["lr_cost"].as_f64());
}

#[test]
fn lxmf_msgpack_app_data_survives_the_strip() {
    let fixture = fixture();
    let announce = &fixture["announce"];
    let case = case(announce, "lxmf-msgpack");
    let packet = announce_packet(case);
    let info =
        DestinationAnnounce::validate_with_cost(&packet, Some(number(announce, "required_cost")))
            .expect("stamped LXMF announce");
    let decoded = rmpv::decode::read_value(&mut &info.app_data[..]).expect("msgpack app data");
    let fields = decoded.as_array().expect("LXMF announce data is an array");
    assert_eq!(fields.len(), 2);
    assert!(fields[0].as_slice().is_some(), "display name is binary");
    assert!(fields[1].as_u64().is_some(), "stamp cost is an integer");
}

#[test]
fn the_required_cost_decides_whether_a_stamp_is_stripped() {
    let fixture = fixture();
    let announce = &fixture["announce"];
    let understamped = case(announce, "understamped");
    let packet = announce_packet(understamped);
    let value = understamped["python_unenforced"]["stamp_value"].as_f64().expect("value");

    let at_its_value =
        DestinationAnnounce::validate_with_cost(&packet, Some(value)).expect("validates");
    assert_eq!(at_its_value.stamp_status(), AnnounceStampStatus::Valid);
    assert_eq!(at_its_value.app_data, optional_bytes(&understamped["app_data"]));

    let stamped_case = case(announce, "stamped");
    let stamped = announce_packet(stamped_case);
    let above = DestinationAnnounce::validate_with_cost(
        &stamped,
        Some(number(announce, "stamp_value") + 1.0 / 256.0),
    )
    .expect("validates");
    assert!(matches!(above.stamp_status(), AnnounceStampStatus::Insufficient(_)));
    let signed = [optional_bytes(&stamped_case["app_data"]), bytes(announce, "ext")].concat();
    assert_eq!(above.app_data, signed, "an insufficient stamp stays in the app data");
}

#[test]
fn a_zero_required_cost_accepts_any_known_format_block() {
    let fixture = fixture();
    let announce = &fixture["announce"];
    for name in ["stamped", "understamped", "lxmf-msgpack", "ratcheted-stamped"] {
        let case = case(announce, name);
        let packet = announce_packet(case);
        let info = DestinationAnnounce::validate_with_cost(&packet, Some(0.0)).expect(name);
        assert_eq!(info.stamp_status(), AnnounceStampStatus::Valid, "{name}");
        assert_eq!(info.app_data, optional_bytes(&case["app_data"]), "{name}");
    }
    for name in ["unstamped", "extended-flag", "over-cap"] {
        let packet = announce_packet(case(announce, name));
        let info = DestinationAnnounce::validate_with_cost(&packet, Some(0.0)).expect(name);
        assert_eq!(info.stamp_status(), AnnounceStampStatus::Unstamped, "{name}");
        assert_eq!(info.link_cost, None, "{name}");
    }
}

#[test]
fn an_invalid_required_cost_is_refused() {
    let fixture = fixture();
    let packet = announce_packet(case(&fixture["announce"], "stamped"));
    let above_cap = f64::from_bits(f64::from(STAMP_COST_CAP).to_bits() + 1);
    for cost in [f64::NAN, -1.0, above_cap, f64::INFINITY] {
        let result = DestinationAnnounce::validate_with_cost(&packet, Some(cost));
        assert!(matches!(result, Err(RnsError::InvalidArgument)), "cost {cost}");
    }
    let at_cap = DestinationAnnounce::validate_with_cost(&packet, Some(f64::from(STAMP_COST_CAP)));
    assert!(at_cap.is_ok(), "the cap is a legal required cost");
}
