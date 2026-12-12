use super::*;
use super::wire::*;
use crate::stamp::{quantize_cost, stamp_valid, stamp_value_legacy, stamp_workblock, CancelToken};
use rmpv::Value;

fn backbone() -> DiscoverableInterface {
    DiscoverableInterface {
        interface_type: "BackboneInterface".to_string(),
        transport: true,
        transport_id: [0x11; 16],
        name: "  Test\nBackbone  ".to_string(),
        latitude: Some(44.0),
        longitude: Some(-63.0),
        height: Some(10.0),
        operator_lxmf_address: None,
        reachable_on: Some("relay.example".to_string()),
        port: Some(4242),
        ifac_netname: Some("field-net".to_string()),
        ifac_netkey: Some("shared-key".to_string()),
        frequency: None,
        bandwidth: None,
        spreading_factor: None,
        coding_rate: None,
        modulation: None,
        channel: None,
        destination_cost: 23.5,
        pr_cost: 15.8,
    }
}

fn found(outcome: GrindOutcome<Vec<u8>>) -> Vec<u8> {
    match outcome {
        GrindOutcome::Found(payload) => payload,
        other => panic!("grind without a deadline or cancel ended early: {other:?}"),
    }
}

fn plain(interface: &DiscoverableInterface, stamp_cost: f64) -> Vec<u8> {
    found(encode_plain_announce(interface, stamp_cost, &GrindOptions::default()).expect("encode"))
}

fn fixture_discovery() -> serde_json::Value {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../test-support/fixtures/rns_1_6_2_stamps.json"))
            .expect("reference fixture");
    fixture["discovery"].clone()
}

fn fixture_f64(format: &serde_json::Value, key: &str) -> f64 {
    format[key].as_f64().unwrap_or_else(|| panic!("fixture {key}"))
}

fn packed_fields(interface: &DiscoverableInterface) -> Vec<(Value, Value)> {
    let packed = encode_interface(interface).expect("encode interface");
    let decoded = rmpv::decode::read_value(&mut std::io::Cursor::new(packed))
        .expect("decode interface map");
    decoded.as_map().expect("interface map").to_vec()
}

fn with_field(mut fields: Vec<(Value, Value)>, key: i64, value: Option<Value>) -> Vec<u8> {
    fields.retain(|(candidate, _)| candidate.as_i64() != Some(key));
    if let Some(value) = value {
        fields.push((Value::from(key), value));
    }
    let mut packed = Vec::new();
    rmpv::encode::write_value(&mut packed, &Value::Map(fields)).expect("encode map");
    packed
}

fn decode_packed(packed: &[u8]) -> Result<DiscoveredInterface, DiscoveryAnnounceError> {
    decode_interface(packed, &[0; STAMP_SIZE], 4.0, "22", 1, 1.0)
}

#[test]
fn stamp_workblock_matches_pinned_python_lxstamper_vector() {
    let workblock = stamp_workblock(b"discovery-vector", WORKBLOCK_EXPAND_ROUNDS_LEGACY);
    assert_eq!(
        hex::encode(Sha256::digest(&workblock)),
        "3973a6e49267a6acbeacade2e3babd7f9fd88250876ca873d750fc1b71cfc9ef"
    );
    assert_eq!(stamp_value_legacy(&workblock, &[0; STAMP_SIZE]), 1);
}

#[test]
fn pinned_python_unexpanded_discovery_payload_decodes_with_its_fractional_value() {
    let discovery = fixture_discovery();
    let format = &discovery["formats"]["unexpanded"];
    assert_eq!(format["expand_rounds"].as_u64(), Some(u64::from(WORKBLOCK_EXPAND_ROUNDS)));
    let required = fixture_f64(&discovery, "required_value");
    assert_eq!(required, DEFAULT_STAMP_VALUE);
    let payload = hex::decode(format["payload"].as_str().expect("payload")).expect("payload hex");

    let decoded = decode_plain_announce(&payload, "network", &[], 1, 1.0, required)
        .expect("the Python unexpanded payload is accepted at the default required value");
    assert_eq!(decoded.value, fixture_f64(format, "value"));
    assert_eq!(decoded.value, 16.2421875);
    assert_eq!(decoded.dst_cost, Some(fixture_f64(format, "dst_cost")));
    assert_eq!(decoded.pr_cost, Some(fixture_f64(format, "pr_cost")));
    assert_eq!(decoded.dst_cost, Some(23.5));
    assert_eq!(decoded.pr_cost, Some(15.80078125));
    assert_eq!(decoded.transport_id, format["transport_id"].as_str().expect("transport_id"));
    assert_eq!(decoded.name, format["name"].as_str().expect("name"));
    assert_eq!(decoded.impl_name.as_deref(), format["impl_name"].as_str());
    assert_eq!(decoded.version.as_deref(), format["version"].as_str());

    let info_hash = hex::decode(format["info_hash"].as_str().expect("info_hash")).expect("hex");
    let stamp = hex::decode(format["stamp"].as_str().expect("stamp")).expect("stamp hex");
    let legacy = stamp_workblock(&info_hash, WORKBLOCK_EXPAND_ROUNDS_LEGACY);
    assert!(
        !stamp_valid(&stamp, required, &legacy),
        "the unexpanded stamp must not also pass over the legacy workblock"
    );
}

#[test]
fn pinned_python_legacy_discovery_payload_falls_back_to_the_expanded_workblock() {
    let discovery = fixture_discovery();
    let format = &discovery["formats"]["legacy"];
    assert_eq!(
        format["expand_rounds"].as_u64(),
        Some(u64::from(WORKBLOCK_EXPAND_ROUNDS_LEGACY))
    );
    let required = fixture_f64(&discovery, "required_value");
    let payload = hex::decode(format["payload"].as_str().expect("payload")).expect("payload hex");

    let decoded = decode_plain_announce(&payload, "network", &[], 1, 1.0, required)
        .expect("the Python legacy payload is accepted at the default required value");
    assert_eq!(decoded.value, fixture_f64(format, "value"));
    assert_eq!(decoded.value, 17.1875);
    assert_eq!(decoded.dst_cost, Some(23.5));
    assert_eq!(decoded.pr_cost, Some(15.80078125));
    assert_eq!(decoded.name, format["name"].as_str().expect("name"));
    assert!(matches!(
        decode_plain_announce(&payload, "network", &[], 1, 1.0, 18.0),
        Err(DiscoveryAnnounceError::InvalidStamp)
    ));
}

#[test]
fn encode_grinds_over_the_unexpanded_workblock_and_emits_quantized_costs() {
    let mut interface = backbone();
    interface.destination_cost = 23.51;
    interface.pr_cost = 15.8;
    let payload = plain(&interface, 6.0);
    let (packed, stamp) = payload[1..].split_at(payload.len() - 1 - STAMP_SIZE);
    let workblock = stamp_workblock(Sha256::digest(packed).as_slice(), WORKBLOCK_EXPAND_ROUNDS);
    assert!(stamp_valid(stamp, 6.0, &workblock));

    let map = rmpv::decode::read_value(&mut std::io::Cursor::new(packed)).expect("map");
    let map = map.as_map().expect("interface map");
    let entry = |key: i64| {
        map.iter().find(|(candidate, _)| candidate.as_i64() == Some(key)).map(|(_, v)| v.clone())
    };
    assert_eq!(entry(DST_COST), Some(Value::F64(quantize_cost(23.51))));
    assert_eq!(entry(PR_COST), Some(Value::F64(15.80078125)));

    let decoded = decode_plain_announce(&payload, "22", &[], 1, 1.0, 6.0).expect("decode");
    assert!(decoded.value >= 6.0);
    assert_eq!(decoded.dst_cost, Some(quantize_cost(23.51)));
}

#[test]
fn encode_returns_the_grind_outcome_and_errors() {
    let cancel = CancelToken::new();
    cancel.cancel();
    let options = GrindOptions::default().with_cancel(cancel);
    assert!(matches!(
        encode_plain_announce(&backbone(), 4.0, &options),
        Ok(GrindOutcome::Cancelled)
    ));
    assert!(matches!(
        encode_plain_announce(&backbone(), 101.0, &GrindOptions::default()),
        Err(DiscoveryAnnounceError::Grind(GrindError::InvalidCost(_)))
    ));
    assert!(matches!(
        encode_announce(&backbone(), 1.0, &GrindOptions::default(), Some(|_: &[u8]| None)),
        Err(DiscoveryAnnounceError::EncryptionFailed)
    ));
}

#[test]
fn cost_keys_are_optional_and_quantized_but_nil_or_non_numeric_is_invalid() {
    let fields = packed_fields(&backbone());
    let decoded = decode_packed(&with_field(fields.clone(), DST_COST, None)).expect("no DST_COST");
    assert_eq!(decoded.dst_cost, None);
    assert_eq!(decoded.pr_cost, Some(15.80078125));
    let decoded = decode_packed(&with_field(fields.clone(), PR_COST, None)).expect("no PR_COST");
    assert_eq!(decoded.pr_cost, None);

    let decoded = decode_packed(&with_field(fields.clone(), DST_COST, Some(Value::F64(23.51))))
        .expect("fractional DST_COST");
    assert_eq!(decoded.dst_cost, Some(quantize_cost(23.51)));
    let decoded = decode_packed(&with_field(fields.clone(), PR_COST, Some(Value::from(12))))
        .expect("integer PR_COST");
    assert_eq!(decoded.pr_cost, Some(12.0));

    assert!(matches!(
        decode_packed(&with_field(fields.clone(), DST_COST, Some(Value::Nil))),
        Err(DiscoveryAnnounceError::InvalidField(DST_COST))
    ));
    assert!(matches!(
        decode_packed(&with_field(fields, PR_COST, Some(Value::from("15.8")))),
        Err(DiscoveryAnnounceError::InvalidField(PR_COST))
    ));
}

#[test]
fn decode_rejects_a_transport_id_that_is_not_sixteen_bytes() {
    let fields = packed_fields(&backbone());
    for length in [0, 15, 17, 32] {
        let packed = with_field(fields.clone(), TRANSPORT_ID, Some(Value::Binary(vec![1; length])));
        assert!(
            matches!(decode_packed(&packed), Err(DiscoveryAnnounceError::InvalidField(TRANSPORT_ID))),
            "transport id of {length} bytes"
        );
    }
}

#[test]
fn decode_accepts_only_announceable_interface_types() {
    let fields = packed_fields(&backbone());
    for interface_type in ["AutoInterface", "LocalInterface", ""] {
        let packed =
            with_field(fields.clone(), INTERFACE_TYPE, Some(Value::from(interface_type)));
        assert!(
            matches!(
                decode_packed(&packed),
                Err(DiscoveryAnnounceError::InvalidField(INTERFACE_TYPE))
            ),
            "{interface_type:?}"
        );
    }
    let packed =
        with_field(fields, INTERFACE_TYPE, Some(Value::from("TCPClientInterface")));
    assert_eq!(decode_packed(&packed).expect("TCP client").interface_type, "TCPClientInterface");
}

#[test]
fn announceable_interface_types_match_python() {
    assert_eq!(
        ANNOUNCEABLE_INTERFACE_TYPES,
        [
            "BackboneInterface",
            "TCPServerInterface",
            "TCPClientInterface",
            "RNodeInterface",
            "WeaveInterface",
            "I2PInterface",
            "KISSInterface",
        ]
    );
}

#[test]
fn decode_never_panics_on_truncated_or_corrupted_payloads() {
    let discovery = fixture_discovery();
    let payload = hex::decode(
        discovery["formats"]["unexpanded"]["payload"].as_str().expect("payload"),
    )
    .expect("payload hex");
    for end in 0..payload.len() {
        let _ = decode_plain_announce(&payload[..end], "22", &[], 1, 1.0, 0.0);
    }
    for index in 0..payload.len() {
        let mut corrupted = payload.clone();
        corrupted[index] ^= 0x5a;
        let _ = decode_plain_announce(&corrupted, "22", &[], 1, 1.0, 0.0);
        let _ = decode_announce(&corrupted, "22", &[], 1, 1.0, 0.0, Some(|b: &[u8]| Some(b.to_vec())));
    }
}

#[test]
fn plain_announce_roundtrip_validates_stamp_and_python_fields() {
    let payload = plain(&backbone(), 5.0);
    let decoded = decode_plain_announce(
        &payload,
        "22222222222222222222222222222222",
        &["22222222222222222222222222222222".to_string()],
        2,
        1234.5,
        5.0,
    )
    .expect("decode");
    assert_eq!(decoded.interface_type, "BackboneInterface");
    assert_eq!(decoded.name, "TestBackbone");
    assert_eq!(decoded.transport_id, "11".repeat(16));
    assert_eq!(decoded.reachable_on.as_deref(), Some("relay.example"));
    assert_eq!(decoded.port, Some(4242));
    assert_eq!(decoded.hops, 2);
    assert!(decoded.value >= 5.0);
    assert_eq!(decoded.impl_name.as_deref(), Some("LXMF-rs"));
    assert_eq!(decoded.version.as_deref(), Some(env!("CARGO_PKG_VERSION")));
}

#[test]
fn rns_1_5_5_ifac_announcement_omits_empty_and_ambiguous_values() {
    let mut interface = backbone();
    interface.ifac_netname = Some("None".to_string());
    interface.ifac_netkey = Some("  ".to_string());
    let fields = packed_fields(&interface);
    assert!(!fields.iter().any(|(key, _)| key.as_i64() == Some(IFAC_NETNAME)));
    assert!(!fields.iter().any(|(key, _)| key.as_i64() == Some(IFAC_NETKEY)));

    let mut legacy = fields;
    legacy.push((Value::from(IFAC_NETNAME), Value::from("None")));
    legacy.push((Value::from(IFAC_NETKEY), Value::from(42)));
    let mut legacy_packed = Vec::new();
    rmpv::encode::write_value(&mut legacy_packed, &Value::Map(legacy)).expect("encode legacy");
    let record =
        decode_packed(&legacy_packed).expect("legacy IFAC fields must not invalidate discovery");
    assert_eq!(record.ifac_netname, None);
    assert_eq!(record.ifac_netkey, None);
}

#[test]
fn rns_1_5_5_python_discovery_map_decodes_verified_metadata_and_legacy_none() {
    // Packed with msgpack and RNS.Discovery constants from the exact Python
    // 1.5.5 tag (7f2b3b9b524c9386316379af1313b43a5e4f7a5d).
    let packed = hex::decode(concat!(
        "8c00b14261636b626f6e65496e7465726661636501c3ccfec410",
        "11111111111111111111111111111111ccfda3524e53ccfca5312e352e35",
        "ccffac507974686f6e20312e352e3503c004c005c002ad72656c61792e",
        "6578616d706c6506cd109207a44e6f6e65"
    ))
    .expect("pinned Python discovery map hex");
    let decoded = decode_packed(&packed).expect("decode Python discovery map");
    assert_eq!(decoded.impl_name.as_deref(), Some("RNS"));
    assert_eq!(decoded.version.as_deref(), Some("1.5.5"));
    assert_eq!(decoded.interface_type, "BackboneInterface");
    assert_eq!(decoded.ifac_netname, None);
    assert_eq!(decoded.dst_cost, None);
    assert_eq!(decoded.pr_cost, None);
    assert!(!crate::discovery::lifecycle::autoconnect_qualified(&decoded, false));
    assert!(crate::discovery::lifecycle::autoconnect_qualified(&decoded, true));
}

#[test]
fn rns_1_5_operator_lxmf_address_roundtrips() {
    let mut interface = backbone();
    interface.operator_lxmf_address = Some([0x42; 16]);
    let payload = plain(&interface, 4.0);
    let decoded = decode_plain_announce(&payload, "22", &[], 1, 1.0, 4.0).expect("decode");
    assert_eq!(decoded.operator_lxmf_address.as_deref(), Some("42424242424242424242424242424242"));
}

#[test]
fn rns_1_5_wrong_length_operator_address_is_ignored_like_python() {
    let malformed_optional = with_field(
        packed_fields(&backbone()),
        OPERATOR_LXMF_ADDRESS,
        Some(Value::Binary(vec![0x42; 15])),
    );
    let record = decode_packed(&malformed_optional)
        .expect("wrong-length optional address must not invalidate the announce");
    assert_eq!(record.operator_lxmf_address, None);
}

#[test]
fn wrong_length_operator_address_logs_its_length_and_short_network_id_at_debug() {
    crate::transport::tests::install_test_logger();
    let malformed_optional = with_field(
        packed_fields(&backbone()),
        OPERATOR_LXMF_ADDRESS,
        Some(Value::Binary(vec![0x42; 15])),
    );
    let record =
        decode_interface(&malformed_optional, &[0; STAMP_SIZE], 4.0, "0b5e7a1d9c3f2e48", 1, 1.0)
            .expect("wrong-length optional address must not invalidate the announce");
    assert_eq!(record.operator_lxmf_address, None);
    let records = crate::transport::tests::discovery_announce_wire_records_for("0b5e7a1d");
    assert!(
        records.iter().any(|(level, message)| *level == log::Level::Debug
            && message.contains("15-byte operator LXMF address")
            && !message.contains("0b5e7a1d9c")),
        "expected one debug record naming the 15-byte address and the short network id: {records:?}"
    );
}

#[test]
fn decode_refuses_a_port_above_u16_instead_of_wrapping() {
    let fields = packed_fields(&backbone());
    let decoded = decode_packed(&with_field(fields.clone(), PORT, Some(Value::from(65_535))))
        .expect("the largest port");
    assert_eq!(decoded.port, Some(65_535));
    for port in [65_536_u64, 65_536 + 4242, u64::MAX] {
        assert!(
            matches!(
                decode_packed(&with_field(fields.clone(), PORT, Some(Value::from(port)))),
                Err(DiscoveryAnnounceError::InvalidField(PORT))
            ),
            "port {port}"
        );
    }
}

#[test]
fn announce_rejects_unauthorized_source_and_tampered_stamp() {
    let mut payload = plain(&backbone(), 4.0);
    assert!(matches!(
        decode_plain_announce(
            &payload,
            "22222222222222222222222222222222",
            &["33333333333333333333333333333333".to_string()],
            1,
            1.0,
            4.0,
        ),
        Err(DiscoveryAnnounceError::UnauthorizedSource)
    ));
    let last = payload.len() - 1;
    payload[last] ^= 0xff;
    assert!(matches!(
        decode_plain_announce(&payload, "22222222222222222222222222222222", &[], 1, 1.0, 32.0),
        Err(DiscoveryAnnounceError::InvalidStamp)
    ));
}

#[test]
fn encrypted_announce_requires_and_uses_decryptor() {
    let payload = found(
        encode_announce(
            &backbone(),
            4.0,
            &GrindOptions::default(),
            Some(|body: &[u8]| Some(body.iter().map(|byte| byte ^ 0xaa).collect())),
        )
        .expect("encrypted encode"),
    );
    assert_eq!(payload[0], FLAG_ENCRYPTED);
    assert!(matches!(
        decode_plain_announce(&payload, "22", &[], 1, 1.0, 4.0),
        Err(DiscoveryAnnounceError::EncryptedWithoutDecryptor)
    ));
    let decoded = decode_announce(
        &payload,
        "22",
        &[],
        1,
        1.0,
        4.0,
        Some(|body: &[u8]| Some(body.iter().map(|byte| byte ^ 0xaa).collect())),
    )
    .expect("encrypted decode");
    assert_eq!(decoded.name, "TestBackbone");
}
