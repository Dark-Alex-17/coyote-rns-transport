// Python rate-limits announces only on an interface with
// `announce_rate_target` set (RNS/Transport.py:2703), which a local client
// interface never has (RNS/Interfaces/LocalInterface.py:120), so the Rust
// transport comes in over the TCP server.
const ANNOUNCE_RATE_LINES: &str =
    "announce_rate_target = 10\nannounce_rate_grace = 1\nannounce_rate_penalty = 5\n";
/// `announce_rate_target` and `announce_rate_penalty` in [`ANNOUNCE_RATE_LINES`].
const RATE_TARGET_AND_PENALTY: (f64, f64) = (10.0, 5.0);
const RATE_ANNOUNCES: usize = 4;
const RATE_POLL: Duration = Duration::from_secs(10);

/// Each announce lands within the 10 s target of the last, a violation; the
/// second violation passes the grace of 1 and blocks the destination until
/// `last + target + penalty` (RNS/Storage.py:94-104), which
/// `shared_instance_rpc::blocked_until` reports while it lies ahead.
/// A block is only set while none is running and `last` stays put while
/// blocked, so one row's `blocked_until` and `last` agree whatever other
/// announces arrive; across two reads the block can only be extended.
async fn run_rate_table_reports_blocked_until() {
    let rnsd =
        Rnsd16::spawn_with_server_lines("rate-table", Topology::TcpClient, ANNOUNCE_RATE_LINES)
            .await;
    let rust = RustNode::new("rns16-rate-table").await;
    rust.attach(&rnsd, Topology::TcpClient, None).await;
    let (endpoint, key) = rnsd.rpc();

    for _ in 0..RATE_ANNOUNCES {
        rust.transport.try_send_announce(&rust.destination, None).await.expect("announce sent");
        tokio::time::sleep(REANNOUNCE_GAP).await;
    }

    let row = tokio::time::timeout(RATE_POLL, async {
        loop {
            let rows = rate_table(&endpoint, &key, RPC_CALL).await.expect("rate_table");
            let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock after the epoch");
            let blocked = rows.into_iter().find(|row| {
                row.hash == rust.hash
                    && row.rate_violations > 1
                    && row.blocked_until > now.as_secs_f64()
            });
            if let Some(row) = blocked {
                return row;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("rnsd never reported {} as rate blocked", rust.hex));
    let (target, penalty) = RATE_TARGET_AND_PENALTY;
    assert_eq!(row.blocked_until, row.last + target + penalty, "{row:?}");

    let blocked = blocked_until(&endpoint, &key, &rust.hash, RPC_CALL)
        .await
        .expect("blocked_until")
        .unwrap_or_else(|| panic!("blocked_until lost the block in {row:?}"));
    assert!(blocked >= row.blocked_until, "blocked_until {blocked} is before {row:?}");
}
