// Python rate-limits announces only on an interface with
// `announce_rate_target` set (RNS/Transport.py:2703), which a local client
// interface never has (RNS/Interfaces/LocalInterface.py:120), so the Rust
// transport comes in over the TCP server.
const ANNOUNCE_RATE_LINES: &str =
    "announce_rate_target = 10\nannounce_rate_grace = 1\nannounce_rate_penalty = 5\n";
const RATE_ANNOUNCES: usize = 4;
const RATE_POLL: Duration = Duration::from_secs(10);

/// Each announce lands within the 10 s target of the last, a violation; the
/// second violation passes the grace of 1 and blocks the destination until
/// `last + target + penalty` (RNS/Storage.py:94-104), which
/// `shared_instance_rpc::blocked_until` reports while it lies ahead.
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

    let blocked = tokio::time::timeout(RATE_POLL, async {
        loop {
            let blocked = blocked_until(&endpoint, &key, &rust.hash, RPC_CALL)
                .await
                .expect("blocked_until");
            if let Some(blocked) = blocked {
                return blocked;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("rnsd never reported {} as rate blocked", rust.hex));
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock after the epoch");
    assert!(blocked > now.as_secs_f64(), "blocked_until {blocked} is not in the future");

    let rows = rate_table(&endpoint, &key, RPC_CALL).await.expect("rate_table");
    let row = rows.iter().find(|row| row.hash == rust.hash).expect("rate_table row");
    assert!(row.rate_violations > 1, "{row:?}");
    assert_eq!(row.blocked_until, blocked, "{row:?}");
}
