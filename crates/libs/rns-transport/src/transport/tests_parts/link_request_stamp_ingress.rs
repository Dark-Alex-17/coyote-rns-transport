// Received link requests against the stamp policy, fed with the requests the pinned
// Python 1.6.2 generator wrote: under enforcement the X25519 key must be a stamp at the
// destination's link cost over `destination hash || Ed25519 key` (`RNS/Link.py:189-198`).

/// The names the generator gives the link request fixture's destination.
const LINK_FIXTURE_NAME: (&str, &str) = ("rns16vectors", "link");
/// How long a refused request is watched for a proof.
const REFUSED_WINDOW: Duration = Duration::from_millis(100);

fn link_fixture_destination() -> SingleInputDestination {
    let link_request = &stamp_fixture()["link_request"];
    let identity = PrivateIdentity::from_private_key_bytes(&stamp_fixture_hex(
        &link_request["identity_private_key"],
    ))
    .expect("fixture identity");
    let destination =
        SingleInputDestination::new(identity, DestinationName::new(LINK_FIXTURE_NAME.0, LINK_FIXTURE_NAME.1));
    assert_eq!(
        hex::encode(destination.desc.address_hash.as_slice()),
        link_request["destination_hash"],
        "the fixture destination"
    );
    destination
}

fn link_fixture_request(destination: &AddressHash, case: &str) -> Packet {
    let cases = stamp_fixture()["link_request"]["cases"].clone();
    let case = cases
        .as_array()
        .expect("link request cases")
        .iter()
        .find(|entry| entry["name"] == case)
        .unwrap_or_else(|| panic!("no link request case {case}"))
        .clone();
    Packet {
        header: Header { packet_type: PacketType::LinkRequest, ..Default::default() },
        destination: *destination,
        data: PacketDataBuffer::new_from_slice(&stamp_fixture_hex(&case["request_data_with_mtu"])),
        ..Default::default()
    }
}

/// Feeds the fixture request `case` to a transport on `policy` hosting the fixture
/// destination, at `link_cost` when given. Returns whether an in-link was registered
/// for the request and the proof sent for it, if any.
async fn feed_link_fixture(
    policy: StampPolicy,
    link_cost: Option<f64>,
    case: &str,
) -> (bool, Option<Packet>) {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new("lr-stamp-ingress", &identity, false);
    config.set_stamp_policy(policy);
    let transport = Transport::new(config);
    let mut channel =
        transport.iface_manager().lock().await.new_channel_with_role(8, IfaceRole::Unicast);
    let iface = *channel.address();
    let mut destination = link_fixture_destination();
    if let Some(cost) = link_cost {
        destination.set_link_cost(cost).expect("a link cost");
    }
    let address = destination.desc.address_hash;
    let handler = transport.get_handler();
    handler.lock().await.single_in_destinations.insert(address, Arc::new(Mutex::new(destination)));
    let request = link_fixture_request(&address, case);

    handle_link_request(&request, iface, handler.lock().await).await;

    let registered = handler.lock().await.in_links.contains_key(&LinkId::from(&request));
    let window = if registered { Duration::from_secs(2) } else { REFUSED_WINDOW };
    let proof = timeout(window, channel.tx_channel.recv()).await.ok().flatten().map(|sent| sent.packet);
    (registered, proof)
}

fn assert_proven(case: &str, (registered, proof): (bool, Option<Packet>), request: &Packet) {
    assert!(registered, "{case}: the request registers an in-link");
    let proof = proof.unwrap_or_else(|| panic!("{case}: the request is proven"));
    assert_eq!(proof.context, PacketContext::LinkRequestProof, "{case}");
    assert_eq!(proof.destination, LinkId::from(request), "{case}: the proof names the link");
}

#[tokio::test]
async fn a_python_stamped_link_request_is_proven_under_enforcement() {
    let address = link_fixture_destination().desc.address_hash;
    let fed = feed_link_fixture(StampPolicy::python_1_6_2(), None, "valid").await;
    assert_proven("valid", fed, &link_fixture_request(&address, "valid"));
}

#[tokio::test]
async fn an_understamped_link_request_gets_no_proof_under_enforcement() {
    let (registered, proof) =
        feed_link_fixture(StampPolicy::python_1_6_2(), None, "understamped").await;
    assert!(!registered, "a refused request registers no in-link");
    assert!(proof.is_none(), "a refused request is not proven: {proof:?}");
}

#[tokio::test]
async fn an_understamped_link_request_is_proven_when_stamps_are_not_required() {
    let address = link_fixture_destination().desc.address_hash;
    let request = link_fixture_request(&address, "understamped");
    let not_enforcing = StampPolicy::python_1_6_2().with_enforce_link_requests(false);
    assert_proven(
        "not enforcing",
        feed_link_fixture(not_enforcing, None, "understamped").await,
        &request,
    );
    assert_proven(
        "disabled",
        feed_link_fixture(StampPolicy::disabled(), None, "understamped").await,
        &request,
    );
    assert_proven(
        "link cost 0",
        feed_link_fixture(StampPolicy::python_1_6_2(), Some(0.0), "understamped").await,
        &request,
    );
}

#[tokio::test]
async fn a_python_stamped_link_request_is_proven_when_stamps_are_not_required() {
    let address = link_fixture_destination().desc.address_hash;
    let request = link_fixture_request(&address, "valid");
    let not_enforcing = StampPolicy::python_1_6_2().with_enforce_link_requests(false);
    assert_proven("not enforcing", feed_link_fixture(not_enforcing, None, "valid").await, &request);
    assert_proven(
        "disabled",
        feed_link_fixture(StampPolicy::disabled(), None, "valid").await,
        &request,
    );
    assert_proven(
        "link cost 0",
        feed_link_fixture(StampPolicy::python_1_6_2(), Some(0.0), "valid").await,
        &request,
    );
}
