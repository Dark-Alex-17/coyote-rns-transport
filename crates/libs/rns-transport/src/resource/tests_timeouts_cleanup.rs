#[test]
fn resource_manager_removes_link_scoped_state_on_link_close() {
    let signer = PrivateIdentity::new_from_rand(OsRng);
    let identity = *signer.as_identity();
    let destination = DestinationDesc {
        identity,
        address_hash: identity.address_hash,
        name: DestinationName::new("lxmf", "resource"),
    };
    let (tx, _) = tokio::sync::broadcast::channel(1);
    let mut link = Link::new(destination, tx);
    link.request();

    let mut manager = ResourceManager::new_with_config(Duration::from_secs(1), 2);
    let (resource_hash, _) =
        manager.start_send(&link, b"cleanup".to_vec(), None).expect("start sender");
    manager.confirm_outbound_dispatch(resource_hash, true);

    let adv = ResourceAdvertisement {
        transfer_size: 1,
        data_size: 1,
        parts: 1,
        hash: Hash::new_from_slice(&[0x33; 32]),
        random_hash: [0u8; RANDOM_HASH_SIZE],
        original_hash: Hash::new_from_slice(&[0x33; 32]),
        segment_index: 1,
        total_segments: 1,
        request_id: None,
        flags: 0,
        hashmap: vec![0u8; MAPHASH_LEN],
    };
    let packet =
        resource_packet(PacketContext::ResourceAdvrtisement, &adv.pack().expect("advertisement"), *link.id());
    let _ = manager.handle_packet(&packet, &mut link);

    manager.remove_link_state(*link.id());

    assert!(manager.outgoing.is_empty());
    assert!(manager.incoming.is_empty());
    let events = manager.drain_events();
    assert_eq!(events.len(), 2);
    assert!(events.iter().any(|event| {
        event.hash == resource_hash
            && matches!(event.kind, ResourceEventKind::OutboundFailed)
    }));
    assert!(events.iter().any(|event| {
        event.hash == adv.hash
            && matches!(event.kind, ResourceEventKind::InboundFailed(_))
    }));
}

#[test]
fn resource_manager_exhausts_missing_fragment_retries_after_partial_progress() {
    let signer = PrivateIdentity::new_from_rand(OsRng);
    let identity = *signer.as_identity();
    let destination = DestinationDesc {
        identity,
        address_hash: identity.address_hash,
        name: DestinationName::new("lxmf", "resource"),
    };
    let (tx, _) = tokio::sync::broadcast::channel(1);
    let mut link = Link::new(destination, tx);
    link.request();

    let parts = [b"received-part".as_slice(), b"missing-part".as_slice()];
    let random_hash = [0x6D; RANDOM_HASH_SIZE];
    let mut hashmap = Vec::with_capacity(parts.len() * MAPHASH_LEN);
    for part in parts {
        hashmap.extend_from_slice(&map_hash(part, &random_hash));
    }
    let resource_hash = Hash::new_from_slice(&[0x71; HASH_SIZE]);
    let advertisement = ResourceAdvertisement {
        transfer_size: parts.iter().map(|part| part.len() as u64).sum(),
        data_size: parts.iter().map(|part| part.len() as u64).sum(),
        parts: parts.len() as u32,
        hash: resource_hash,
        random_hash,
        original_hash: resource_hash,
        segment_index: 1,
        total_segments: 1,
        request_id: None,
        flags: 0,
        hashmap,
    };
    let advertisement_packet = resource_packet(
        PacketContext::ResourceAdvrtisement,
        &advertisement.pack().expect("pack advertisement"),
        *link.id(),
    );
    let mut manager = ResourceManager::new_with_config(Duration::from_secs(1), 1);
    assert!(!manager.handle_packet(&advertisement_packet, &mut link).is_empty());

    let received_packet = resource_packet(PacketContext::Resource, parts[0], *link.id());
    let _ = manager.handle_packet(&received_packet, &mut link);
    assert!(manager.incoming.contains_key(&resource_hash));

    // Python RNS/Resource.py cancels a receiver once its missing-part retry
    // budget is exhausted. The received part restored the one-retry budget,
    // so the first timeout spends it on the missing part and fails the
    // receiver. Advance the deterministic manager clock past the retry
    // interval; no wall-clock sleeps or relaxed outcome matching.
    let requests = manager.retry_requests(Instant::now() + Duration::from_secs(2));
    assert_eq!(requests.len(), 1, "the restored budget re-requests the missing part");
    assert!(!manager.incoming.contains_key(&resource_hash));
    let events = manager.drain_events();
    let failures: Vec<_> = events
        .iter()
        .filter(|event| matches!(event.kind, ResourceEventKind::InboundFailed(_)))
        .collect();
    assert_eq!(failures.len(), 1, "exactly one terminal failure is emitted");
    let failure_event = failures[0];
    assert_eq!(failure_event.hash, resource_hash);
    assert_eq!(failure_event.link_id, *link.id());
    let ResourceEventKind::InboundFailed(failure) = &failure_event.kind else {
        unreachable!("filtered to inbound failure events");
    };
    assert_eq!(failure.reason, "retry_limit_exhausted");
    assert_eq!(failure.progress.received_parts, 1);
}

#[test]
fn resource_receiver_retry_budget_resets_when_a_new_part_arrives() {
    let signer = PrivateIdentity::new_from_rand(OsRng);
    let identity = *signer.as_identity();
    let destination = DestinationDesc {
        identity,
        address_hash: identity.address_hash,
        name: DestinationName::new("lxmf", "resource"),
    };
    let (tx, _) = tokio::sync::broadcast::channel(1);
    let mut link = Link::new(destination, tx);
    link.request();

    const RETRY_LIMIT: u8 = 3;
    const TOTAL_PARTS: usize = 20;
    const LOSSY_ROUNDS: usize = 2 * RETRY_LIMIT as usize;
    let mut manager = ResourceManager::new_with_config(Duration::from_secs(1), RETRY_LIMIT);

    let random_hash = [0xAB; RANDOM_HASH_SIZE];
    let parts: Vec<Vec<u8>> = (0..TOTAL_PARTS).map(|i| vec![i as u8; PACKET_MDU]).collect();
    let mut hashmap_bytes = Vec::with_capacity(TOTAL_PARTS * MAPHASH_LEN);
    for part in &parts {
        hashmap_bytes.extend_from_slice(&map_hash(part, &random_hash));
    }
    let transfer_size = (TOTAL_PARTS * PACKET_MDU) as u64;
    let resource_hash = Hash::new_from_slice(&[0xCD; HASH_SIZE]);
    let adv = ResourceAdvertisement {
        transfer_size,
        data_size: transfer_size,
        parts: TOTAL_PARTS as u32,
        hash: resource_hash,
        random_hash,
        original_hash: resource_hash,
        segment_index: 1,
        total_segments: 1,
        request_id: None,
        flags: 0,
        hashmap: hashmap_bytes,
    };
    let adv_packet = resource_packet(
        PacketContext::ResourceAdvrtisement,
        &adv.pack().expect("pack advertisement"),
        *link.id(),
    );
    let _ = manager.handle_packet(&adv_packet, &mut link);
    assert!(manager.incoming.contains_key(&resource_hash));

    // Every tick lands a full retry interval after the previous one, so each
    // sweep counts a timeout. A part accepted between two sweeps must restore
    // the whole budget, otherwise a long lossy transfer that is still
    // progressing is failed once its scattered timeouts add up.
    let mut tick = Instant::now();
    let mut next_tick = || {
        tick += Duration::from_secs(2);
        tick
    };
    for part in parts.iter().take(LOSSY_ROUNDS) {
        assert!(!manager.retry_requests(next_tick()).is_empty(), "timed-out receiver re-requests");
        assert!(
            manager.incoming.contains_key(&resource_hash),
            "receiver failed while parts were still arriving"
        );
        let part_packet = resource_packet(PacketContext::Resource, part, *link.id());
        manager.handle_packet(&part_packet, &mut link);
    }
    assert!(!manager
        .drain_events()
        .iter()
        .any(|event| matches!(event.kind, ResourceEventKind::InboundFailed(_))));

    for _ in 1..RETRY_LIMIT {
        manager.retry_requests(next_tick());
        assert!(manager.incoming.contains_key(&resource_hash));
    }
    manager.retry_requests(next_tick());
    assert!(
        !manager.incoming.contains_key(&resource_hash),
        "receiver fails after retry_limit consecutive timeouts without a new part"
    );
    let events = manager.drain_events();
    let failure = events
        .iter()
        .find_map(|event| match &event.kind {
            ResourceEventKind::InboundFailed(failure) => Some(failure),
            _ => None,
        })
        .expect("inbound failure event");
    assert_eq!(failure.reason, "retry_limit_exhausted");
    assert_eq!(failure.progress.received_parts, LOSSY_ROUNDS);
}

#[test]
fn resource_receiver_retry_budget_ignores_duplicate_and_out_of_window_parts() {
    let signer = PrivateIdentity::new_from_rand(OsRng);
    let identity = *signer.as_identity();
    let destination = DestinationDesc {
        identity,
        address_hash: identity.address_hash,
        name: DestinationName::new("lxmf", "resource"),
    };
    let (tx, _) = tokio::sync::broadcast::channel(1);
    let mut link = Link::new(destination, tx);
    link.request();

    const RETRY_LIMIT: u8 = 4;
    const TIMEOUTS_BEFORE_STRAY_PARTS: u8 = 2;
    const TOTAL_PARTS: usize = 20;
    let mut manager = ResourceManager::new_with_config(Duration::from_secs(1), RETRY_LIMIT);

    let random_hash = [0xAB; RANDOM_HASH_SIZE];
    let parts: Vec<Vec<u8>> = (0..TOTAL_PARTS).map(|i| vec![i as u8; PACKET_MDU]).collect();
    let mut hashmap_bytes = Vec::with_capacity(TOTAL_PARTS * MAPHASH_LEN);
    for part in &parts {
        hashmap_bytes.extend_from_slice(&map_hash(part, &random_hash));
    }
    let transfer_size = (TOTAL_PARTS * PACKET_MDU) as u64;
    let resource_hash = Hash::new_from_slice(&[0xCE; HASH_SIZE]);
    let adv = ResourceAdvertisement {
        transfer_size,
        data_size: transfer_size,
        parts: TOTAL_PARTS as u32,
        hash: resource_hash,
        random_hash,
        original_hash: resource_hash,
        segment_index: 1,
        total_segments: 1,
        request_id: None,
        flags: 0,
        hashmap: hashmap_bytes,
    };
    let adv_packet = resource_packet(
        PacketContext::ResourceAdvrtisement,
        &adv.pack().expect("pack advertisement"),
        *link.id(),
    );
    let _ = manager.handle_packet(&adv_packet, &mut link);
    // Part 1 never arrives, so part 2 stays inside the receive window and a
    // second copy of it reaches the duplicate check instead of missing the
    // window search.
    manager.handle_packet(&resource_packet(PacketContext::Resource, &parts[0], *link.id()), &mut link);
    let accepted_part = resource_packet(PacketContext::Resource, &parts[2], *link.id());
    manager.handle_packet(&accepted_part, &mut link);
    assert_eq!(manager.incoming[&resource_hash].retry_count, 0);

    let mut tick = Instant::now();
    let mut next_tick = || {
        tick += Duration::from_secs(2);
        tick
    };
    for _ in 0..TIMEOUTS_BEFORE_STRAY_PARTS {
        assert!(!manager.retry_requests(next_tick()).is_empty(), "timed-out receiver re-requests");
    }
    assert_eq!(manager.incoming[&resource_hash].retry_count, TIMEOUTS_BEFORE_STRAY_PARTS);

    // The last part's hash is in the hashmap but far past the receive window,
    // so the receiver must not admit it.
    let receiver = &manager.incoming[&resource_hash];
    assert!(receiver.consecutive_completed_height + receiver.window < TOTAL_PARTS - 1);
    let out_of_window = resource_packet(PacketContext::Resource, &parts[TOTAL_PARTS - 1], *link.id());
    manager.handle_packet(&out_of_window, &mut link);
    assert_eq!(
        manager.incoming[&resource_hash].retry_count, TIMEOUTS_BEFORE_STRAY_PARTS,
        "an out-of-window part leaves retry_count alone"
    );

    let receiver = &manager.incoming[&resource_hash];
    assert!(receiver.consecutive_completed_height + receiver.window > 2);
    manager.handle_packet(&accepted_part, &mut link);
    assert_eq!(
        manager.incoming[&resource_hash].retry_count, TIMEOUTS_BEFORE_STRAY_PARTS,
        "a duplicate part leaves retry_count alone"
    );
    assert_eq!(manager.incoming[&resource_hash].received, 2);

    for _ in (TIMEOUTS_BEFORE_STRAY_PARTS + 1)..RETRY_LIMIT {
        manager.retry_requests(next_tick());
        assert!(manager.incoming.contains_key(&resource_hash));
    }
    manager.retry_requests(next_tick());
    assert!(
        !manager.incoming.contains_key(&resource_hash),
        "stray parts must not extend the budget past retry_limit consecutive timeouts"
    );
    let events = manager.drain_events();
    let failure = events
        .iter()
        .find_map(|event| match &event.kind {
            ResourceEventKind::InboundFailed(failure) => Some(failure),
            _ => None,
        })
        .expect("inbound failure event");
    assert_eq!(failure.reason, "retry_limit_exhausted");
    assert_eq!(failure.progress.received_parts, 2);
}

#[test]
fn resource_receiver_slides_window_without_redundant_requests() {
    // With adaptive in-flight tracking the receiver keeps at most WINDOW fragments
    // in flight at any time. Each received part opens one slot, so exactly one new
    // fragment is requested per arrived part once the pipeline is full — never the
    // same fragment twice while it is still in flight.
    let signer = PrivateIdentity::new_from_rand(OsRng);
    let identity = *signer.as_identity();
    let destination = DestinationDesc {
        identity,
        address_hash: identity.address_hash,
        name: DestinationName::new("lxmf", "resource"),
    };
    let (tx, _) = tokio::sync::broadcast::channel(1);
    let mut link = Link::new(destination, tx);
    link.request();

    let mut manager = ResourceManager::new();

    const TOTAL_PARTS: usize = 10;
    let random_hash = [0xAB; RANDOM_HASH_SIZE];
    let parts: Vec<Vec<u8>> = (0..TOTAL_PARTS)
        .map(|i| vec![i as u8; PACKET_MDU])
        .collect();
    let mut hashmap_bytes = Vec::with_capacity(TOTAL_PARTS * MAPHASH_LEN);
    for part in &parts {
        hashmap_bytes.extend_from_slice(&map_hash(part, &random_hash));
    }

    let adv = ResourceAdvertisement {
        transfer_size: (TOTAL_PARTS * PACKET_MDU) as u64,
        data_size: (TOTAL_PARTS * PACKET_MDU) as u64,
        parts: TOTAL_PARTS as u32,
        hash: Hash::new_from_slice(&[0xCC; 32]),
        random_hash,
        original_hash: Hash::new_from_slice(&[0xCC; 32]),
        segment_index: 1,
        total_segments: 1,
        request_id: None,
        flags: 0,
        hashmap: hashmap_bytes,
    };

    let adv_packet = resource_packet(
        PacketContext::ResourceAdvrtisement,
        &adv.pack().expect("pack"),
        *link.id(),
    );
    let _ = manager.handle_packet(&adv_packet, &mut link);
    assert!(manager.incoming.contains_key(&adv.hash));

    // Feed 9 of 10 parts. Verify window-sliding behaviour:
    // at most 1 new request per received part (window opens by 1 slot each time),
    // and the total number of request packets is bounded by TOTAL_PARTS - WINDOW
    // (WINDOW fragments were already requested in the advertisement response).
    let mut total_request_packets = 0usize;
    for part in parts.iter().take(TOTAL_PARTS - 1) {
        let p = resource_packet(PacketContext::Resource, part, *link.id());
        let responses = manager.handle_packet(&p, &mut link);
        let req_packets: Vec<_> = responses
            .iter()
            .filter(|p| p.context == PacketContext::ResourceRequest)
            .collect();
        assert!(
            req_packets.len() <= 1,
            "expected at most 1 request per received part, got {}",
            req_packets.len()
        );
        total_request_packets += req_packets.len();
    }

    assert!(
        total_request_packets <= TOTAL_PARTS - WINDOW,
        "total request packets {} exceeds TOTAL_PARTS - WINDOW = {}",
        total_request_packets,
        TOTAL_PARTS - WINDOW
    );
}
