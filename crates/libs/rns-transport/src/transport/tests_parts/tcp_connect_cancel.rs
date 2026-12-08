/// A local endpoint whose SYNs get no answer, so a connect to it stays in flight
/// without depending on any route. The listener and fillers must outlive the connect
/// under test.
struct UnansweredEndpoint {
    address: std::net::SocketAddr,
    _listener: Option<tokio::net::TcpListener>,
    _fillers: Vec<tokio::net::TcpStream>,
}

const UNANSWERED_PROBE: Duration = Duration::from_millis(250);

/// A loopback listener that never accepts, with its accept queue filled until the kernel
/// drops further SYNs. Linux takes this branch: it drops SYNs to a full queue, and it
/// refuses a connect to 127.0.0.2 at once because the whole of 127.0.0.0/8 is local
/// there. macOS resets a connect to a full queue, so it takes the other branch: 127.0.0.2
/// is not configured on its `lo0`, and a SYN sent there gets no answer. Windows and the
/// BSDs may refuse a full queue too; the fallback is checked to leave a connect
/// unanswered, so a platform where neither branch holds fails here rather than later.
async fn unanswered_loopback_endpoint() -> UnansweredEndpoint {
    let socket = tokio::net::TcpSocket::new_v4().expect("loopback socket");
    socket.bind(std::net::SocketAddr::from(([127, 0, 0, 1], 0))).expect("bind loopback");
    let listener = socket.listen(1).expect("listen");
    let address = listener.local_addr().expect("listener address");
    let mut fillers = Vec::new();
    let mut full_queue_error = None;
    let mut previous_timed_out = false;
    for _ in 0..64 {
        match timeout(UNANSWERED_PROBE, tokio::net::TcpStream::connect(address)).await {
            Ok(Ok(filler)) => {
                previous_timed_out = false;
                fillers.push(filler);
            }
            Ok(Err(err))
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionRefused
                ) =>
            {
                full_queue_error = Some(err.kind());
                break
            }
            Ok(Err(err)) => panic!("filler connect to {address} failed: {err}"),
            // A stalled host can time out one filler the queue still had room for, so the
            // queue counts as full only after a second timeout in a row.
            Err(_) if !previous_timed_out => previous_timed_out = true,
            Err(_) => {
                return UnansweredEndpoint { address, _listener: Some(listener), _fillers: fillers }
            }
        }
    }
    let unconfigured = std::net::SocketAddr::from(([127, 0, 0, 2], address.port()));
    let probe = timeout(UNANSWERED_PROBE, tokio::net::TcpStream::connect(unconfigured)).await;
    let fallback_cause = match full_queue_error {
        Some(kind) => format!(
            "a filler connect to {address} failed with {kind:?} once the queue filled; on Linux \
             this is likely net.ipv4.tcp_abort_on_overflow=1, which resets a full queue while \
             127.0.0.0/8 stays local and refuses {unconfigured}"
        ),
        None => format!(
            "the accept queue of {address} never filled after {} fillers, so the kernel likely \
             does not cap it at the backlog, and {unconfigured} is not blackholed on this host",
            fillers.len()
        ),
    };
    assert!(
        probe.is_err(),
        "the fallback to {unconfigured} answered at once: {fallback_cause}: {probe:?}"
    );
    UnansweredEndpoint { address: unconfigured, _listener: None, _fillers: Vec::new() }
}

/// A `TcpClient` whose connect is still in flight must not hold `stop` for its connect
/// timeout. The endpoint never answers the SYN, so only cancellation or the 30 s timeout
/// ends the connect.
#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn transport_stop_cancels_a_client_connect_still_in_flight() {
    let endpoint = unanswered_loopback_endpoint().await;
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let transport = Transport::new(TransportConfig::new("black-hole-connect", &identity, false));
    let client =
        TcpClient::new(endpoint.address.to_string()).with_connect_timeout(Duration::from_secs(30));
    let status = client.runtime_status_handle();
    transport.iface_manager().lock().await.spawn(client, TcpClient::spawn);

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        status.to_json()["stream_state"].as_str(),
        Some("connecting"),
        "the connect to the unanswered endpoint must still be in flight (a fast failure would not exercise the cancel arm)"
    );
    assert_eq!(transport.interface_hashes().await.len(), 1, "client is attached before stop");

    timeout(Duration::from_secs(4), transport.stop())
        .await
        .expect("stop returns before the connect timeout and the stop budget");

    assert!(transport.interface_hashes().await.is_empty(), "stop detaches the client");
    assert_eq!(status.to_json()["stream_state"].as_str(), Some("closed"));
}
