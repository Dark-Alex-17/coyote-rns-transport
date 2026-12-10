//! Consumer-side regression tests of the public `rate_table`/`blocked_until`/`NotServed`
//! contract described in the README section "Reading rnsd's announce rate table", run
//! through `rns_transport::transport::shared_instance_rpc` against loopback servers that
//! complete the stdlib handshake honestly. The request is `{"get": "rate_table"}`; each
//! entry is `hash`/`last`/`rate_violations`/`blocked_until`/`timestamps` with the whole
//! map kept as `raw`; an extra key is tolerated, a wrong type is `Decode`;
//! `blocked_until` is `Some` only for a time later than now; a server that closes before
//! a reply byte, or answers with anything but an array, is `NotServed` (not transient, no
//! io kind); a cut reply stays `Io`, a bad frame stays `Decode`, a wrong key stays
//! `Authentication`, silence is `Timeout` and a refused dial is `Connect`. The real rnsd
//! reply bytes in the committed fixtures are served over the wire byte for byte.

use std::io::Cursor;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rmpv::Value;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;

use rns_transport::hash::AddressHash;
use rns_transport::transport::shared_instance_rpc::{
    blocked_until, rate_table, RateEntry, RpcEndpoint, RpcError, RpcKey,
};

#[path = "support/msgpack_value.rs"]
mod msgpack_value;
#[path = "support/stdlib_rpc_frame.rs"]
mod stdlib_rpc_frame;
#[path = "support/stdlib_rpc_handshake.rs"]
mod stdlib_rpc_handshake;
use msgpack_value::{map, pack};
use stdlib_rpc_frame::frame;
use stdlib_rpc_handshake::serve_handshake;

const WAIT: Duration = Duration::from_secs(5);
const KEY_HEX: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const RATE_TABLE_REQUEST: &[u8] = b"\x81\xa3get\xaarate_table";
const BLOCKED: [u8; 16] = [0xb1; 16];
const UNBLOCKED: [u8; 16] = [0x0b; 16];

fn key() -> RpcKey {
    RpcKey::from_hex(KEY_HEX).expect("hex key")
}

fn authkey() -> Vec<u8> {
    (0..KEY_HEX.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&KEY_HEX[i..i + 2], 16).expect("hex byte"))
        .collect()
}

fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).expect("after epoch").as_secs_f64()
}

/// What the server does after reading the request.
#[derive(Clone)]
enum Reply {
    /// One frame holding these payload bytes, then FIN.
    Payload(Vec<u8>),
    /// FIN without a single reply byte.
    Hangup,
    /// These raw bytes (no framing), then FIN.
    Raw(Vec<u8>),
    /// Never answer.
    Silent,
}

fn value(v: &Value) -> Reply {
    Reply::Payload(pack(v))
}

struct Served {
    endpoint: RpcEndpoint,
    task: tokio::task::JoinHandle<Vec<Vec<u8>>>,
}

impl Drop for Served {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Served {
    async fn requests(mut self) -> Vec<Vec<u8>> {
        (&mut self.task).await.expect("server task")
    }
}

/// One connection per reply, in order; `authkey` is the server's key.
async fn serve(replies: Vec<Reply>, authkey: Vec<u8>) -> Served {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let endpoint = RpcEndpoint::Tcp(listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let mut requests = Vec::new();
        for reply in replies {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let Some(request) = serve_handshake(&mut stream, &authkey).await else {
                continue;
            };
            requests.push(request);
            match reply {
                Reply::Payload(bytes) => {
                    stream.write_all(&frame(&bytes)).await.expect("reply");
                }
                Reply::Raw(bytes) => stream.write_all(&bytes).await.expect("raw"),
                Reply::Hangup => {}
                Reply::Silent => {
                    tokio::time::sleep(Duration::from_secs(30)).await;
                }
            }
            let _ = stream.flush().await;
            let _ = stream.shutdown().await;
        }
        requests
    });
    Served { endpoint, task }
}

fn entry(hash: [u8; 16], last: f64, violations: u64, blocked: Value, stamps: &[f64]) -> Value {
    map(vec![
        ("hash", Value::Binary(hash.to_vec())),
        ("last", Value::F64(last)),
        ("rate_violations", Value::from(violations)),
        ("blocked_until", blocked),
        ("timestamps", Value::Array(stamps.iter().map(|t| Value::F64(*t)).collect())),
    ])
}

/// The entry with field `idx` replaced, or removed for `None`.
fn with_field(entry: Value, idx: usize, new: Option<Value>) -> Value {
    let Value::Map(mut pairs) = entry else { panic!("entry is a map") };
    match new {
        Some(v) => pairs[idx].1 = v,
        None => {
            pairs.remove(idx);
        }
    }
    Value::Map(pairs)
}

fn assert_not_served<T: std::fmt::Debug>(result: &Result<T, RpcError>, what: &str) {
    match result {
        Err(err @ RpcError::NotServed) => {
            assert!(!err.is_transient(), "{what}: NotServed must not be transient");
            assert_eq!(err.io_kind(), None, "{what}");
        }
        other => panic!("{what}: expected NotServed, got {other:?}"),
    }
}

fn assert_decode<T: std::fmt::Debug>(result: &Result<T, RpcError>, what: &str) {
    assert!(matches!(result, Err(RpcError::Decode(_))), "{what}: expected Decode, got {result:?}");
}

#[tokio::test]
async fn rate_table_sends_the_python_request_and_reads_every_field_by_name() {
    let t = now();
    let extra = {
        let Value::Map(mut pairs) = entry(UNBLOCKED, t - 5.0, 0, Value::from(0), &[t - 5.0]) else {
            unreachable!()
        };
        // Keys reversed and an unknown key added: read by name, extra kept in raw.
        pairs.reverse();
        pairs.push((Value::from("future_key"), Value::from("x")));
        Value::Map(pairs)
    };
    let reply = Value::Array(vec![
        entry(BLOCKED, t - 1.0, 2, Value::F64(t + 3600.0), &[t - 2.5, t - 1.0]),
        extra,
    ]);
    let served = serve(vec![value(&reply)], authkey()).await;
    let entries = rate_table(&served.endpoint, &key(), WAIT).await.expect("rate_table");
    assert_eq!(served.requests().await, vec![RATE_TABLE_REQUEST.to_vec()]);
    assert_eq!(entries.len(), 2);
    let RateEntry { hash, last, rate_violations, blocked_until, timestamps, raw, .. } = &entries[0];
    assert_eq!(*hash, AddressHash::new(BLOCKED));
    assert_eq!(*last, t - 1.0);
    assert_eq!(*rate_violations, 2);
    assert_eq!(*blocked_until, t + 3600.0);
    assert_eq!(timestamps, &vec![t - 2.5, t - 1.0]);
    assert_eq!(raw, &reply.as_array().expect("reply is an array")[0]);
    let second = &entries[1];
    assert_eq!(second.hash, AddressHash::new(UNBLOCKED));
    assert_eq!(second.blocked_until, 0.0, "1.5.2 int 0 reads as 0.0");
    let extra_kept = second
        .raw
        .as_map()
        .expect("raw is the map")
        .iter()
        .any(|(k, v)| k.as_str() == Some("future_key") && v.as_str() == Some("x"));
    assert!(extra_kept, "extra key must stay in raw: {:?}", second.raw);
}

#[tokio::test]
async fn empty_table_is_ok_empty_and_nothing_is_blocked() {
    let served =
        serve(vec![value(&Value::Array(vec![])), value(&Value::Array(vec![]))], authkey()).await;
    let entries = rate_table(&served.endpoint, &key(), WAIT).await.expect("empty table");
    assert!(entries.is_empty());
    let b = blocked_until(&served.endpoint, &key(), &AddressHash::new(BLOCKED), WAIT).await;
    assert_eq!(b.expect("blocked_until"), None);
}

#[tokio::test]
async fn blocked_until_is_some_only_for_a_future_block_of_that_destination() {
    let t = now();
    let past = [0x9a; 16];
    let int_int = [0x77; 16];
    let reply = Value::Array(vec![
        entry(BLOCKED, t, 3, Value::F64(t + 600.0), &[t]),
        entry(UNBLOCKED, t, 0, Value::F64(0.0), &[t]),
        entry(past, t - 100.0, 1, Value::F64(t - 10.0), &[t - 100.0]),
        // A future block written as an int (Python can hand an int through).
        entry(int_int, t, 1, Value::from((t + 600.0) as u64), &[t]),
    ]);
    let cases: Vec<([u8; 16], bool)> = vec![
        (BLOCKED, true),
        (UNBLOCKED, false),
        (past, false),
        ([0x01; 16], false),
        (int_int, true),
    ];
    let served = serve(vec![value(&reply); cases.len()], authkey()).await;
    for (dest, expect_blocked) in cases {
        let got = blocked_until(&served.endpoint, &key(), &AddressHash::new(dest), WAIT)
            .await
            .expect("blocked_until");
        match (expect_blocked, got) {
            (true, Some(until)) => assert!(until > t, "{dest:02x?}: {until} not in the future"),
            (false, None) => {}
            other => panic!("{dest:02x?}: expected blocked={expect_blocked}, got {other:?}"),
        }
    }
}

#[tokio::test]
async fn hangup_and_non_array_replies_are_not_served_for_both_calls() {
    let non_arrays = vec![
        Value::Nil,
        Value::Boolean(false),
        Value::from("rate_table"),
        map(vec![("rate_table", Value::Array(vec![]))]),
        Value::from(0),
    ];
    let mut replies = vec![Reply::Hangup, Reply::Hangup];
    for v in &non_arrays {
        replies.push(value(v));
        replies.push(value(v));
    }
    let served = serve(replies, authkey()).await;
    let dest = AddressHash::new(BLOCKED);
    assert_not_served(&rate_table(&served.endpoint, &key(), WAIT).await, "rate_table hangup");
    assert_not_served(
        &blocked_until(&served.endpoint, &key(), &dest, WAIT).await,
        "blocked_until hangup",
    );
    for v in &non_arrays {
        assert_not_served(&rate_table(&served.endpoint, &key(), WAIT).await, &format!("{v:?}"));
        assert_not_served(
            &blocked_until(&served.endpoint, &key(), &dest, WAIT).await,
            &format!("blocked_until {v:?}"),
        );
    }
}

#[tokio::test]
async fn a_cut_reply_is_io_not_not_served() {
    // Two of the four header bytes, then FIN; and a full header promising more than sent.
    let mut promised = 100i32.to_be_bytes().to_vec();
    promised.extend_from_slice(&[0x91, 0x80]);
    let served = serve(vec![Reply::Raw(vec![0, 0]), Reply::Raw(promised)], authkey()).await;
    for what in ["cut header", "cut payload"] {
        match rate_table(&served.endpoint, &key(), WAIT).await {
            Err(RpcError::Io(err)) => {
                assert_eq!(err.kind(), std::io::ErrorKind::UnexpectedEof, "{what}")
            }
            other => panic!("{what}: expected Io(UnexpectedEof), got {other:?}"),
        }
    }
}

#[tokio::test]
async fn bad_msgpack_and_bad_entries_are_decode_not_not_served() {
    let t = now();
    let mut short_hash = entry(BLOCKED, t, 0, Value::F64(0.0), &[]);
    short_hash = with_field(short_hash, 0, Some(Value::Binary(vec![0xb1; 15])));
    let mut str_hash = entry(BLOCKED, t, 0, Value::F64(0.0), &[]);
    str_hash = with_field(str_hash, 0, Some(Value::from("b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1")));
    let mut str_last = entry(BLOCKED, t, 0, Value::F64(0.0), &[]);
    str_last = with_field(str_last, 1, Some(Value::from("now")));
    let mut neg_violations = entry(BLOCKED, t, 0, Value::F64(0.0), &[]);
    neg_violations = with_field(neg_violations, 2, Some(Value::from(-1)));
    let mut stamps_not_list = entry(BLOCKED, t, 0, Value::F64(0.0), &[]);
    stamps_not_list = with_field(stamps_not_list, 4, Some(Value::F64(t)));
    let mut stamp_str = entry(BLOCKED, t, 0, Value::F64(0.0), &[]);
    stamp_str = with_field(stamp_str, 4, Some(Value::Array(vec![Value::from("t")])));
    let mut missing = entry(BLOCKED, t, 0, Value::F64(0.0), &[]);
    missing = with_field(missing, 3, None);
    let bad_entries = vec![
        ("15-byte hash", short_hash),
        ("str hash", str_hash),
        ("str last", str_last),
        ("negative violations", neg_violations),
        ("timestamps not a list", stamps_not_list),
        ("str timestamp", stamp_str),
        ("missing blocked_until", missing),
        ("entry not a map", Value::from(1)),
    ];
    // An array header promising one element and carrying none: not a msgpack value at all.
    // (A lone reserved 0xc1 is NOT used: rmpv reads it as nil, which is then NotServed.)
    let mut replies = vec![Reply::Payload(vec![0x91])];
    for (_, e) in &bad_entries {
        let good = entry(UNBLOCKED, t, 0, Value::F64(0.0), &[]);
        replies.push(value(&Value::Array(vec![good, e.clone()])));
    }
    let served = serve(replies, authkey()).await;
    assert_decode(&rate_table(&served.endpoint, &key(), WAIT).await, "truncated msgpack payload");
    for (what, _) in &bad_entries {
        assert_decode(&rate_table(&served.endpoint, &key(), WAIT).await, what);
    }
}

#[tokio::test]
async fn wrong_key_is_authentication_and_silence_is_timeout() {
    let served = serve(vec![Reply::Hangup], vec![0x77; 32]).await;
    let result = rate_table(&served.endpoint, &key(), WAIT).await;
    assert!(matches!(result, Err(RpcError::Authentication)), "wrong key: {result:?}");
    let served = serve(vec![Reply::Silent], authkey()).await;
    let result = blocked_until(
        &served.endpoint,
        &key(),
        &AddressHash::new(BLOCKED),
        Duration::from_millis(300),
    )
    .await;
    assert!(matches!(result, Err(RpcError::Timeout)), "silent: {result:?}");
}

#[tokio::test]
async fn connect_refused_keeps_connect() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let endpoint = RpcEndpoint::Tcp(listener.local_addr().expect("addr"));
    drop(listener);
    let result = rate_table(&endpoint, &key(), WAIT).await;
    assert!(matches!(result, Err(RpcError::Connect(_))), "refused: {result:?}");
}

/// The `rate_table` reply bytes exactly as they sit in a capture's fixmap.
fn rate_table_bytes(capture: &[u8]) -> Vec<u8> {
    let mut cursor = Cursor::new(capture);
    let len = rmp::decode::read_map_len(&mut cursor).expect("fixmap");
    for _ in 0..len {
        let name = rmpv::decode::read_value(&mut cursor).expect("name");
        let start = cursor.position() as usize;
        rmpv::decode::read_value(&mut cursor).expect("reply");
        if name.as_str() == Some("rate_table") {
            return capture[start..cursor.position() as usize].to_vec();
        }
    }
    panic!("capture has no rate_table reply");
}

#[tokio::test]
async fn real_rnsd_rate_table_bytes_decode_with_a_blocked_and_an_unblocked_entry() {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../test-support/fixtures");
    for path in [fixtures.join("rnsd_rpc_1_6_2.msgpack"), fixtures.join("rnsd_rpc_1_5_2.msgpack")] {
        let bytes = rate_table_bytes(&std::fs::read(&path).expect("capture"));
        let served = serve(vec![Reply::Payload(bytes.clone()); 3], authkey()).await;
        let entries = rate_table(&served.endpoint, &key(), WAIT).await.expect("decode");
        let blocked: Vec<&RateEntry> =
            entries.iter().filter(|e| e.blocked_until > e.last).collect();
        let unblocked: Vec<&RateEntry> =
            entries.iter().filter(|e| e.blocked_until == 0.0).collect();
        assert!(!blocked.is_empty() && !unblocked.is_empty(), "{path:?}: {entries:?}");
        for e in &entries {
            assert!(!e.timestamps.is_empty(), "{path:?}: {e:?}");
            assert!(e.last > 1.6e9, "{path:?}: last {} is not unix seconds", e.last);
            assert!(e.raw.is_map());
        }
        let b = blocked_until(&served.endpoint, &key(), &blocked[0].hash, WAIT)
            .await
            .expect("blocked entry");
        let u = blocked_until(&served.endpoint, &key(), &unblocked[0].hash, WAIT)
            .await
            .expect("unblocked entry");
        assert_eq!(u, None, "{path:?}: unblocked entry");
        let until = blocked[0].blocked_until;
        let expected = (until > now()).then_some(until);
        assert_eq!(b, expected, "{path:?}: blocked entry against the clock");
    }
}
