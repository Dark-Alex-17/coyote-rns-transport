//! The `rate_table` call: the replies real rnsd 1.6.2 and 1.5.2 sent, the
//! entry decoder's edge cases, the [`RpcError::NotServed`] contract and the
//! `blocked_until` comparison.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rmpv::Value;

use super::asserts::assert_decode;
use super::captured::{reply, with, RNSD_1_5_2, RNSD_1_6_2};
use super::paths::{answering, destination, endpoint, request, served};
use super::*;
use crate::hash::AddressHash;

/// `mp.packb({"get": "rate_table"})` (RNS 1.6.2 `RNS/Reticulum.py:2066`).
const RATE_TABLE_REQUEST: &[u8] = b"\x81\xa3get\xaarate_table";
const KEYS: [&str; 5] = ["hash", "last", "rate_violations", "blocked_until", "timestamps"];
/// The capture's `announce_rate_target`, with no penalty.
const CAPTURE_RATE_TARGET: f64 = 3600.0;

fn captured_entries(capture: &[u8]) -> (Vec<Value>, Vec<RateEntry>) {
    let raw = reply(capture, "rate_table").as_array().cloned().expect("rate_table is an array");
    let entries = rate_row::rate_table(&raw).expect("rate_table decodes");
    (raw, entries)
}

fn blocked_entry() -> Value {
    let (raw, entries) = captured_entries(RNSD_1_6_2);
    raw.into_iter()
        .zip(entries)
        .find_map(|(raw, entry)| (entry.blocked_until > entry.last).then_some(raw))
        .expect("a blocked entry")
}

fn decode_entry(entry: Value) -> Result<Vec<RateEntry>, RpcError> {
    rate_row::rate_table(&[entry])
}

fn entry_for(hash: AddressHash, blocked_until: f64) -> RateEntry {
    let raw = with(&blocked_entry(), "hash", Some(Value::Binary(hash.as_slice().to_vec())));
    let raw = with(&raw, "blocked_until", Some(Value::F64(blocked_until)));
    decode_entry(raw).expect("decodes").remove(0)
}

fn assert_not_served<T: std::fmt::Debug>(result: &Result<T, RpcError>) {
    assert!(matches!(result, Err(RpcError::NotServed)), "{result:?}");
}

fn hangup() -> Script {
    Script::Exchange {
        form: ServerForm::Modern(Digest::Sha256),
        key: key().as_bytes().to_vec(),
        answer: Answer::Correct,
        reply: Reply::Hangup,
    }
}

#[test]
fn rnsd_rate_tables_hold_a_blocked_and_an_unblocked_entry() {
    for capture in [RNSD_1_6_2, RNSD_1_5_2] {
        let (raw, entries) = captured_entries(capture);
        assert_eq!(raw.len(), entries.len());
        for (raw, entry) in raw.iter().zip(&entries) {
            assert_eq!(&entry.raw, raw);
            let hash = raw.as_map().and_then(|map| decode::field(map, "hash"));
            assert_eq!(hash, Some(&Value::Binary(entry.hash.as_slice().to_vec())));
            assert_eq!(entry.hash.as_slice().len(), 16);
            assert!(!entry.timestamps.is_empty(), "{entry:?}");
            assert!(entry.timestamps.iter().all(|stamp| *stamp >= entry.last), "{entry:?}");
        }
        let blocked =
            entries.iter().find(|entry| entry.blocked_until > entry.last).expect("blocked");
        assert!((blocked.blocked_until - blocked.last - CAPTURE_RATE_TARGET).abs() < 1e-3);
        assert_eq!(blocked.rate_violations, 1);
        assert_eq!(blocked.timestamps.len(), 2);
        let unblocked = entries.iter().find(|entry| entry.blocked_until == 0.0).expect("unblocked");
        assert_eq!(unblocked.rate_violations, 0);
        assert_eq!(unblocked.timestamps, vec![unblocked.last]);
    }
}

/// RNS 1.5.2 starts `blocked_until` at the int `0` (`RNS/Transport.py:2306`),
/// RNS 1.6.2 at the float (RNS 1.6.2 `RNS/Storage.py:77`).
#[test]
fn rnsd_unblocked_entries_send_an_int_zero_from_1_5_2_and_a_float_from_1_6_2() {
    for (capture, zero) in [(RNSD_1_5_2, Value::from(0)), (RNSD_1_6_2, Value::F64(0.0))] {
        let (_, entries) = captured_entries(capture);
        let unblocked = entries.iter().find(|entry| entry.blocked_until == 0.0).expect("unblocked");
        let raw = unblocked.raw.as_map().and_then(|map| decode::field(map, "blocked_until"));
        assert_eq!(raw, Some(&zero));
    }
}

#[test]
fn rate_entry_tolerates_an_extra_key_and_reads_ints_as_numbers() {
    let entry = with(&blocked_entry(), "future", Some(Value::from("kept")));
    let decoded = decode_entry(entry.clone()).expect("decodes");
    assert_eq!(decoded[0].raw, entry);

    let ints = with(&blocked_entry(), "blocked_until", Some(Value::from(0)));
    let ints = with(&ints, "last", Some(Value::from(1_700_000_000)));
    let ints = with(&ints, "timestamps", Some(Value::Array(vec![Value::from(1_700_000_000)])));
    let decoded = decode_entry(ints).expect("decodes");
    assert_eq!(decoded[0].blocked_until, 0.0);
    assert_eq!(decoded[0].last, 1_700_000_000.0);
    assert_eq!(decoded[0].timestamps, vec![1_700_000_000.0]);
}

#[test]
fn rate_entry_rejects_a_missing_key_a_wrong_type_and_a_non_map_entry() {
    let entry = blocked_entry();
    for key in KEYS {
        assert_decode(&decode_entry(with(&entry, key, None)), key);
        assert_decode(&decode_entry(with(&entry, key, Some(Value::Nil))), key);
    }
    for (key, wrong) in [
        ("hash", Value::from("b192352b1454478ab63d91d5ad7d8386")),
        ("hash", Value::Binary(vec![0xb1; 15])),
        ("last", Value::from("1796864928.4")),
        ("rate_violations", Value::from(-1)),
        ("rate_violations", Value::F64(1.0)),
        ("blocked_until", Value::from(false)),
        ("timestamps", Value::F64(1_796_864_928.4)),
        ("timestamps", Value::Array(vec![Value::F64(1.0), Value::from("2.0")])),
    ] {
        assert_decode(&decode_entry(with(&entry, key, Some(wrong))), key);
    }
    assert_decode(&decode_entry(Value::Array(vec![])), "rate_table entry is not a map");
    assert_decode(&decode_entry(Value::Nil), "rate_table entry is not a map");
}

#[test]
fn blocked_until_at_is_some_only_for_a_block_later_than_now() {
    let now = 1_796_864_930.0;
    let blocked = destination();
    let lapsed = AddressHash::new([0x21; 16]);
    let never = AddressHash::new([0x22; 16]);
    let entries =
        [entry_for(blocked, now + 3600.0), entry_for(lapsed, now - 1.0), entry_for(never, 0.0)];
    assert_eq!(rate_row::blocked_until_at(&entries, &blocked, now), Some(now + 3600.0));
    assert_eq!(rate_row::blocked_until_at(&entries, &lapsed, now), None);
    assert_eq!(rate_row::blocked_until_at(&entries, &never, now), None);
    assert_eq!(rate_row::blocked_until_at(&entries, &AddressHash::new([0x23; 16]), now), None);
    assert_eq!(rate_row::blocked_until_at(&entries, &never, -5.0), None);
    assert_eq!(rate_row::blocked_until_at(&[], &blocked, now), None);
}

#[test]
fn unix_seconds_reads_negative_before_the_epoch() {
    let after = UNIX_EPOCH + Duration::from_millis(1_500);
    assert_eq!(super::super::paths::unix_seconds(after), 1.5);
    let before = UNIX_EPOCH - Duration::from_secs(5);
    assert_eq!(super::super::paths::unix_seconds(before), -5.0);
    assert!(super::super::paths::unix_seconds(SystemTime::now()) > 1_700_000_000.0);
}

#[tokio::test]
async fn rate_table_sends_the_python_request_and_decodes_the_reply() {
    let server = served(Value::Array(vec![blocked_entry()])).await;
    let entries = rate_table(&endpoint(&server), &key(), WAIT).await.expect("rate_table");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].raw, blocked_entry());
    assert_eq!(request(&server.finish().await), RATE_TABLE_REQUEST);
}

#[tokio::test]
async fn rate_table_from_a_server_that_closes_without_a_reply_is_not_served() {
    let server = MockServer::spawn(hangup()).await;
    assert_not_served(&rate_table(&endpoint(&server), &key(), WAIT).await);
    assert_eq!(request(&server.finish().await), RATE_TABLE_REQUEST);
}

#[tokio::test]
async fn rate_table_reply_that_is_not_an_array_is_not_served() {
    for reply in [Value::Nil, Value::from(false), map(vec![("rate_table", Value::Array(vec![]))])] {
        let server = served(reply.clone()).await;
        assert_not_served(&rate_table(&endpoint(&server), &key(), WAIT).await);
        server.finish().await;
    }
}

#[tokio::test]
async fn rate_table_keeps_decode_for_a_bad_entry_and_io_for_a_cut_reply() {
    let server = served(Value::Array(vec![Value::from(1)])).await;
    assert_decode(&rate_table(&endpoint(&server), &key(), WAIT).await, "not a map");
    server.finish().await;

    let server = MockServer::spawn(Script::Exchange {
        form: ServerForm::Modern(Digest::Sha256),
        key: key().as_bytes().to_vec(),
        answer: Answer::Correct,
        reply: Reply::BareHeader(48),
    })
    .await;
    assert_io_unexpected_eof(&rate_table(&endpoint(&server), &key(), WAIT).await);
    server.finish().await;

    let server = MockServer::spawn(Script::Close).await;
    assert_io_unexpected_eof(&rate_table(&endpoint(&server), &key(), WAIT).await);
    server.finish().await;
}

/// A zero-length reply frame is a malformed reply, not an absent one, so it
/// stays a decode error rather than [`RpcError::NotServed`].
#[tokio::test]
async fn rate_table_with_a_zero_length_reply_frame_is_decode() {
    let server = MockServer::spawn(Script::Exchange {
        form: ServerForm::Modern(Digest::Sha256),
        key: key().as_bytes().to_vec(),
        answer: Answer::Correct,
        reply: Reply::Frame(Vec::new()),
    })
    .await;
    let result = rate_table(&endpoint(&server), &key(), WAIT).await;
    assert!(matches!(result, Err(RpcError::Decode(_))), "{result:?}");
    assert_eq!(request(&server.finish().await), RATE_TABLE_REQUEST);
}

#[tokio::test]
async fn rate_table_outrunning_its_budget_is_timeout() {
    let server = MockServer::spawn(Script::Silent).await;
    let budget = Duration::from_millis(100);
    let result = rate_table(&endpoint(&server), &key(), budget).await;
    assert!(matches!(result, Err(RpcError::Timeout)), "{result:?}");
}

/// A close without a reply is [`RpcError::NotServed`] only for `rate_table`;
/// the other calls read it as an `UnexpectedEof` I/O error.
#[tokio::test]
async fn other_calls_read_a_close_without_a_reply_as_io_unexpected_eof() {
    let server = MockServer::spawn(hangup()).await;
    assert_io_unexpected_eof(&path_table(&endpoint(&server), &key(), None, WAIT).await);
    server.finish().await;

    let server = MockServer::spawn(hangup()).await;
    assert_io_unexpected_eof(&interface_stats(&endpoint(&server), &key(), WAIT).await);
    server.finish().await;

    let server = MockServer::spawn(hangup()).await;
    let result = first_hop_timeout(&endpoint(&server), &key(), &destination(), WAIT).await;
    assert_io_unexpected_eof(&result);
    server.finish().await;

    let server = served(Value::Nil).await;
    assert_decode(&path_table(&endpoint(&server), &key(), None, WAIT).await, "array");
    server.finish().await;
}

#[tokio::test]
async fn blocked_until_reads_the_destination_against_the_clock() {
    let now = super::super::paths::unix_seconds(SystemTime::now());
    let lapsed = AddressHash::new([0x31; 16]);
    let table = Value::Array(vec![
        entry_for(destination(), now + 3600.0).raw,
        entry_for(lapsed, now - 60.0).raw,
    ]);
    let server = MockServer::spawn_sequence(vec![
        answering(table.clone()),
        answering(table.clone()),
        answering(table),
        hangup(),
    ])
    .await;
    let endpoint = endpoint(&server);
    let until = blocked_until(&endpoint, &key(), &destination(), WAIT).await.expect("blocked");
    assert!(until.is_some_and(|until| until > now), "{until:?}");
    assert_eq!(blocked_until(&endpoint, &key(), &lapsed, WAIT).await.expect("lapsed"), None);
    let absent = AddressHash::new([0x32; 16]);
    assert_eq!(blocked_until(&endpoint, &key(), &absent, WAIT).await.expect("absent"), None);
    assert_not_served(&blocked_until(&endpoint, &key(), &destination(), WAIT).await);
    for observed in server.finish_all().await {
        assert_eq!(request(&observed), RATE_TABLE_REQUEST);
    }
}

#[test]
fn not_served_is_not_transient_and_has_no_io_kind() {
    assert!(!RpcError::NotServed.is_transient());
    assert_eq!(RpcError::NotServed.io_kind(), None);
}
