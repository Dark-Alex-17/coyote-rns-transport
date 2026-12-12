//! Replies a real Python rnsd sent, captured by
//! `tools/scripts/capture_rnsd_rpc_replies.py`: a peer rnsd dials the
//! captured one over TCP and announces a destination with a link cost, so the
//! 1.6.2 capture carries a tunnel on the spawned interface and a costed path.

use rmpv::Value;
use sha2::{Digest as _, Sha256};

use super::asserts::assert_decode;
use super::*;
use crate::hash::AddressHash;
use crate::transport::shared_instance_rpc::PathState;

pub(super) const RNSD_1_6_2: &[u8] =
    include_bytes!("../../../../../test-support/fixtures/rnsd_rpc_1_6_2.msgpack");
pub(super) const RNSD_1_5_2: &[u8] =
    include_bytes!("../../../../../test-support/fixtures/rnsd_rpc_1_5_2.msgpack");

const PATH_ROW_KEYS: [&str; 5] = ["value", "used", "lr_cost", "interface_hash", "state"];
const INTERFACE_KEYS: [&str; 7] = [
    "tunnel_id",
    "remote_transport_id",
    "rem_impl",
    "rem_vers",
    "rem_is_tn",
    "rem_dst_cost",
    "rem_pr_cost",
];

pub(super) fn reply(capture: &[u8], call: &str) -> Value {
    let calls = rmpv::decode::read_value(&mut &capture[..]).expect("captured msgpack");
    calls.as_map().and_then(|map| decode::field(map, call)).cloned().expect(call)
}

/// `call`'s reply bytes exactly as they sit in the capture's top-level map.
fn reply_bytes<'a>(capture: &'a [u8], call: &str) -> &'a [u8] {
    let mut rest = capture;
    let calls = rmp::decode::read_map_len(&mut rest).expect("captured map");
    for _ in 0..calls {
        let name = rmpv::decode::read_value(&mut rest).expect("call name");
        let start = capture.len() - rest.len();
        rmpv::decode::read_value(&mut rest).expect("reply");
        if name.as_str() == Some(call) {
            return &capture[start..capture.len() - rest.len()];
        }
    }
    panic!("the capture has no {call} reply");
}

fn rows(capture: &[u8]) -> Vec<PathRow> {
    path_row::path_table(reply(capture, "path_table")).expect("path_table decodes")
}

fn stats(capture: &[u8]) -> InterfaceStats {
    decode::interface_stats(reply(capture, "interface_stats")).expect("interface_stats decodes")
}

fn raw_field<'a>(raw: &'a Value, key: &str) -> Option<&'a Value> {
    raw.as_map().and_then(|map| decode::field(map, key))
}

/// `entry` with `key` removed, then set to `value` when there is one.
pub(super) fn with(entry: &Value, key: &str, value: Option<Value>) -> Value {
    let mut pairs: Vec<_> = entry
        .as_map()
        .expect("map")
        .iter()
        .filter(|(name, _)| name.as_str() != Some(key))
        .cloned()
        .collect();
    if let Some(value) = value {
        pairs.push((Value::from(key), value));
    }
    Value::Map(pairs)
}

fn costed_row() -> PathRow {
    rows(RNSD_1_6_2).into_iter().find(|row| row.lr_cost.is_some()).expect("a row with lr_cost")
}

fn tunnel_interface() -> InterfaceStat {
    stats(RNSD_1_6_2)
        .interfaces
        .into_iter()
        .find(|stat| stat.tunnel_id.is_some())
        .expect("an interface with a tunnel")
}

fn decode_row(entry: Value) -> Result<Vec<PathRow>, RpcError> {
    path_row::path_table(Value::Array(vec![entry]))
}

fn decode_interface(entry: Value) -> Result<InterfaceStats, RpcError> {
    decode::interface_stats(map(vec![("interfaces", Value::Array(vec![entry]))]))
}

/// These replies are rnsd's bytes as first captured, and `--merge` splices new calls in
/// beside them without touching them. A deliberate re-capture of either call updates its pins.
#[test]
fn path_table_and_interface_stats_replies_keep_the_bytes_rnsd_sent() {
    for (label, capture, call, len, sha256) in [
        (
            "1.6.2",
            RNSD_1_6_2,
            "path_table",
            253,
            "e672807f23c93b5444ec64f057340c3a6e3e5be9bc3c87af4679d5cf529a6285",
        ),
        (
            "1.6.2",
            RNSD_1_6_2,
            "interface_stats",
            4640,
            "83add143c4b4999fc15218cc2ca71ceb210e550289544b9c8c830d8d4bbb53b8",
        ),
        (
            "1.5.2",
            RNSD_1_5_2,
            "path_table",
            159,
            "1bf284c10995e519088f9ff3dc5de3a4b49be6c1f619e07b6ef87131e7f00ba9",
        ),
        (
            "1.5.2",
            RNSD_1_5_2,
            "interface_stats",
            3787,
            "3c311824647ef99f9fbd7c1bbbdee457e920bc00c5d0326410294ddbefb7032e",
        ),
    ] {
        let bytes = reply_bytes(capture, call);
        assert_eq!(bytes.len(), len, "{label} {call}");
        assert_eq!(hex::encode(Sha256::digest(bytes)), sha256, "{label} {call}");
    }
}

#[test]
fn rnsd_1_6_2_path_rows_carry_the_additive_fields() {
    let row = costed_row();
    assert_eq!(row.lr_cost, Some(5.25));
    assert!(row.value.is_some_and(|value| value > 0.0), "stamp value {:?}", row.value);
    assert_eq!(row.used, Some(0.0));
    assert_eq!(row.state, Some(PathState::Unknown));
    assert_eq!(row.interface_hash.as_ref().map(Vec::len), Some(32));
    assert_eq!(row.hops, 1);
    assert_eq!(row.via, row.hash);
    assert!(row.interface.starts_with("TCPInterface[Client on Capture TCP Server/"));
}

#[test]
fn rnsd_1_6_2_interface_hash_names_the_receiving_interface() {
    let row = costed_row();
    let tunnel = tunnel_interface();
    assert_eq!(row.interface, tunnel.name);
    assert_eq!(raw_field(&tunnel.raw, "hash"), row.interface_hash.map(Value::Binary).as_ref());
}

#[test]
fn rnsd_1_6_2_spawned_interface_carries_the_tunnel_fields() {
    let tunnel = tunnel_interface();
    assert_eq!(tunnel.kind, "TCPClientInterface");
    assert_eq!(tunnel.tunnel_id.as_ref().map(Vec::len), Some(32));
    assert!(tunnel.remote_transport_id.is_some());
    assert_eq!(tunnel.rem_impl.as_deref(), Some("RNS"));
    assert_eq!(tunnel.rem_vers, Some(vec![1, 6, 2]));
    assert_eq!(tunnel.rem_is_tn, Some(true));
    assert_eq!(tunnel.rem_dst_cost, Some(12.0));
    assert_eq!(tunnel.rem_pr_cost, Some(15.80078125));
}

#[test]
fn rnsd_1_6_2_interfaces_without_a_tunnel_send_nil_for_every_tunnel_field() {
    let stats = stats(RNSD_1_6_2);
    let server = stats
        .interfaces
        .iter()
        .find(|stat| stat.kind == "TCPServerInterface")
        .expect("the TCP server interface");
    for key in INTERFACE_KEYS {
        assert_eq!(raw_field(&server.raw, key), Some(&Value::Nil), "{key}");
    }
    assert_eq!(server.tunnel_id, None);
    assert_eq!(server.remote_transport_id, None);
    assert_eq!(server.rem_impl, None);
    assert_eq!(server.rem_vers, None);
    assert_eq!(server.rem_is_tn, None);
    assert_eq!(server.rem_dst_cost, None);
    assert_eq!(server.rem_pr_cost, None);
}

#[test]
fn rnsd_1_5_2_replies_decode_with_every_additive_field_none() {
    let rows = rows(RNSD_1_5_2);
    assert!(!rows.is_empty());
    for row in &rows {
        for key in PATH_ROW_KEYS {
            assert_eq!(raw_field(&row.raw, key), None, "{key}");
        }
        assert_eq!(
            (row.value, row.used, row.lr_cost, &row.interface_hash, row.state),
            (None, None, None, &None, None)
        );
        assert_eq!(row.hops, 1);
        assert!(row.timestamp > 0.0 && row.expires > row.timestamp);
        assert!(row.interface.starts_with("TCPInterface[Client on Capture TCP Server/"));
    }

    let stats = stats(RNSD_1_5_2);
    let kinds: Vec<_> = stats.interfaces.iter().map(|stat| stat.kind.as_str()).collect();
    assert!(
        kinds.contains(&"TCPServerInterface") && kinds.contains(&"TCPClientInterface"),
        "{kinds:?}"
    );
    for stat in &stats.interfaces {
        for key in INTERFACE_KEYS {
            assert_eq!(raw_field(&stat.raw, key), None, "{key}");
        }
        assert_eq!(
            (&stat.tunnel_id, &stat.remote_transport_id, &stat.rem_impl, &stat.rem_vers),
            (&None, &None, &None, &None)
        );
        assert_eq!((stat.rem_is_tn, stat.rem_dst_cost, stat.rem_pr_cost), (None, None, None));
        assert!(stat.online);
    }
    let server =
        stats.interfaces.iter().find(|stat| stat.kind == "TCPServerInterface").expect("server");
    assert_eq!(server.short_name, "Capture TCP Server");
    assert_eq!(server.clients, Some(1));
}

#[test]
fn path_state_reads_python_states_skips_unknown_numbers_and_rejects_wrong_types() {
    let entry = costed_row().raw;
    for (number, state) in
        [(0, PathState::Unknown), (1, PathState::Unresponsive), (2, PathState::Responsive)]
    {
        let rows = decode_row(with(&entry, "state", Some(Value::from(number)))).expect("decodes");
        assert_eq!(rows[0].state, Some(state), "state {number}");
    }
    let rows = decode_row(with(&entry, "state", Some(Value::from(7)))).expect("decodes");
    assert_eq!(rows[0].state, None);
    let raw_state = rows[0].raw.as_map().and_then(|map| {
        map.iter().find(|(key, _)| key.as_str() == Some("state")).map(|(_, value)| value.as_u64())
    });
    assert_eq!(raw_state, Some(Some(7)));
    assert_decode(&decode_row(with(&entry, "state", Some(Value::from("x")))), "state");
    assert_decode(&decode_row(with(&entry, "state", Some(Value::from(-1)))), "state");
    assert_decode(&decode_row(with(&entry, "state", Some(Value::from(2.0)))), "state");
}

/// Each destination is unique to this test, so the process-wide record store
/// holds nothing for it from any other test.
#[test]
fn path_state_warns_once_naming_the_hash_and_value_only_for_an_unrecognized_number() {
    crate::transport::tests::install_test_logger();
    let entry = costed_row().raw;
    let unknown = AddressHash::new([0x7a; 16]);
    let known = AddressHash::new([0x7b; 16]);
    let for_destination = |destination: AddressHash, state: Value| {
        with(&with(&entry, "hash", Some(Value::from(destination.as_slice()))), "state", Some(state))
    };

    decode_row(for_destination(unknown, Value::from(7))).expect("decodes");
    let warnings = crate::transport::tests::path_state_warnings_for(unknown);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].0, log::Level::Warn);
    assert!(warnings[0].1.contains(&unknown.to_hex_string()), "{warnings:?}");
    assert!(warnings[0].1.contains("state=7"), "{warnings:?}");

    for number in [0, 1, 2] {
        decode_row(for_destination(known, Value::from(number))).expect("decodes");
    }
    assert_decode(&decode_row(for_destination(known, Value::from("x"))), "state");
    let warnings = crate::transport::tests::path_state_warnings_for(known);
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn path_row_additive_fields_read_absent_and_nil_as_none_and_reject_wrong_types() {
    let entry = costed_row().raw;
    for key in PATH_ROW_KEYS {
        for missing in [None, Some(Value::Nil)] {
            let rows = decode_row(with(&entry, key, missing.clone())).expect("decodes");
            let row = &rows[0];
            let read = match key {
                "value" => row.value.is_some(),
                "used" => row.used.is_some(),
                "lr_cost" => row.lr_cost.is_some(),
                "interface_hash" => row.interface_hash.is_some(),
                _ => row.state.is_some(),
            };
            assert!(!read, "{key} as {missing:?}");
        }
    }
    for (key, wrong) in [
        ("value", Value::from("26.0")),
        ("used", Value::from(true)),
        ("lr_cost", Value::Binary(vec![5])),
        ("interface_hash", Value::from("acdc")),
    ] {
        assert_decode(&decode_row(with(&entry, key, Some(wrong))), key);
    }
    let int_value = decode_row(with(&entry, "value", Some(Value::from(0)))).expect("decodes");
    assert_eq!(int_value[0].value, Some(0.0));
}

#[test]
fn interface_additive_fields_read_absent_and_nil_as_none_and_reject_wrong_types() {
    let entry = tunnel_interface().raw;
    for key in INTERFACE_KEYS {
        for missing in [None, Some(Value::Nil)] {
            let stats = decode_interface(with(&entry, key, missing.clone())).expect("decodes");
            let stat = &stats.interfaces[0];
            let read = match key {
                "tunnel_id" => stat.tunnel_id.is_some(),
                "remote_transport_id" => stat.remote_transport_id.is_some(),
                "rem_impl" => stat.rem_impl.is_some(),
                "rem_vers" => stat.rem_vers.is_some(),
                "rem_is_tn" => stat.rem_is_tn.is_some(),
                "rem_dst_cost" => stat.rem_dst_cost.is_some(),
                _ => stat.rem_pr_cost.is_some(),
            };
            assert!(!read, "{key} as {missing:?}");
        }
    }
    for (key, wrong) in [
        ("tunnel_id", Value::from("7c0f")),
        ("remote_transport_id", Value::Binary(vec![0x35; 15])),
        ("rem_impl", Value::from(1)),
        ("rem_vers", Value::from("1.6.2")),
        ("rem_vers", Value::Array(vec![Value::from(1), Value::from("6")])),
        ("rem_is_tn", Value::from(1)),
        ("rem_dst_cost", Value::from("23.5")),
        ("rem_pr_cost", Value::from(false)),
    ] {
        assert_decode(&decode_interface(with(&entry, key, Some(wrong))), key);
    }
    let hash = AddressHash::new([0x35; 16]);
    let stats =
        decode_interface(with(&entry, "remote_transport_id", Some(Value::Binary(vec![0x35; 16]))))
            .expect("decodes");
    assert_eq!(stats.interfaces[0].remote_transport_id, Some(hash));
}
