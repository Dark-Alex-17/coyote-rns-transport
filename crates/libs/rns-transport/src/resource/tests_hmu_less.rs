/// Every packet a transfer put on the wire, decrypted, plus what it delivered.
struct Transcript {
    to_receiver: Vec<Packet>,
    to_sender: Vec<Packet>,
    receiver_events: Vec<ResourceEventKind>,
    delivered: Option<ResourceComplete>,
}

impl Transcript {
    fn requests(&self) -> Vec<ResourceRequest> {
        self.to_sender
            .iter()
            .filter(|packet| packet.context == PacketContext::ResourceRequest)
            .map(|packet| ResourceRequest::decode(packet.data.as_slice()).expect("request"))
            .collect()
    }

    fn hash_updates(&self) -> Vec<ResourceHashUpdate> {
        self.to_receiver
            .iter()
            .filter(|packet| packet.context == PacketContext::ResourceHashUpdate)
            .map(|packet| ResourceHashUpdate::decode(packet.data.as_slice()).expect("update"))
            .collect()
    }

    fn advertisements(&self) -> Vec<ResourceAdvertisement> {
        self.to_receiver
            .iter()
            .filter(|packet| packet.context == PacketContext::ResourceAdvrtisement)
            .map(|packet| ResourceAdvertisement::unpack(packet.data.as_slice()).expect("advert"))
            .collect()
    }
}

/// Tracks `prepared`, confirms its dispatch and relays packets both ways until
/// neither side has anything left to send.
fn run_transfer(
    prepared: PreparedSend,
    sender_link: &mut Link,
    receiver_link: &mut Link,
    receiver_mtu: usize,
) -> Transcript {
    let mut sender = ResourceManager::new_with_config(Duration::from_secs(30), 8);
    let mut receiver = ResourceManager::new_with_config(Duration::from_secs(30), 8);
    let (resource_hash, advertisement) = sender.track_prepared(prepared);
    sender.confirm_outbound_dispatch(resource_hash, true);
    let mut transcript = Transcript {
        to_receiver: Vec::new(),
        to_sender: Vec::new(),
        receiver_events: Vec::new(),
        delivered: None,
    };
    let mut in_flight = vec![advertisement];
    // Bounded so a stall fails the test instead of hanging it.
    for _ in 0..10_000 {
        if in_flight.is_empty() {
            break;
        }
        let mut replies = Vec::new();
        for packet in std::mem::take(&mut in_flight) {
            let plain = decrypt_link_packet(receiver_link, &packet);
            let mut responses = Vec::new();
            receiver.handle_packet_into_with_mtu(&plain, receiver_link, &mut responses, receiver_mtu);
            replies.extend(responses);
            transcript.to_receiver.push(plain);
        }
        for event in receiver.drain_events() {
            if let ResourceEventKind::Complete(complete) = &event.kind {
                transcript.delivered = Some(complete.clone());
            }
            transcript.receiver_events.push(event.kind);
        }
        for packet in replies {
            let plain = decrypt_link_packet(sender_link, &packet);
            in_flight.extend(sender.handle_packet(&plain, sender_link));
            transcript.to_sender.push(plain);
        }
        sender.drain_events();
    }
    transcript
}

fn random_payload(len: usize) -> Vec<u8> {
    let mut payload = vec![0u8; len];
    OsRng.fill_bytes(&mut payload);
    payload
}

fn prepare_with_request_id(
    link: &Link,
    payload: Vec<u8>,
    request_id_len: usize,
    interface_mtu: usize,
) -> PreparedSend {
    ResourceManager::prepare_send_with_compression(
        link,
        payload,
        None,
        Some(vec![0xAB; request_id_len]),
        false,
        interface_mtu,
        false,
    )
    .expect("prepare resource")
}

#[test]
fn an_advertisement_too_large_for_the_link_defers_its_hashmap_and_still_completes() {
    let (mut sender_link, mut receiver_link) = resource_link_pair();
    let payload = random_payload(20_000);
    let prepared =
        prepare_with_request_id(&sender_link, payload.clone(), 200, DEFAULT_RESOURCE_INTERFACE_MTU);
    let advertised = decrypt_advertisement(&sender_link, &prepared.first.advertisement_packet());
    assert!(advertised.parts as usize <= HASHMAP_MAX_LEN, "one hashmap segment covers it");
    assert!(advertised.hashmap.is_empty(), "a hashmap that does not fit is left out");
    assert!(advertised.pack().expect("pack").len() <= LINK_PACKET_MDU);

    let transcript =
        run_transfer(prepared, &mut sender_link, &mut receiver_link, DEFAULT_RESOURCE_INTERFACE_MTU);

    let delivered = transcript.delivered.as_ref().expect("transfer completes");
    assert_eq!(delivered.data, payload);
    assert_eq!(delivered.request_id.as_deref(), Some(&[0xAB; 200][..]));
    let first_request = transcript
        .to_sender
        .iter()
        .find(|packet| packet.context == PacketContext::ResourceRequest)
        .expect("a request");
    let mut expected = vec![0xFE];
    expected.extend_from_slice(advertised.hash.as_slice());
    assert_eq!(first_request.data.as_slice(), expected.as_slice());
    let updates = transcript.hash_updates();
    assert_eq!(updates[0].segment, 0, "the sender answers 0xFE with segment zero");
    assert_eq!(updates[0].hashmap.len(), advertised.parts as usize * MAPHASH_LEN);
}

#[test]
fn a_deferred_hashmap_spanning_two_segments_completes() {
    let (mut sender_link, mut receiver_link) = resource_link_pair();
    let payload = random_payload(40_000);
    let prepared =
        prepare_with_request_id(&sender_link, payload.clone(), 200, DEFAULT_RESOURCE_INTERFACE_MTU);
    let advertised = decrypt_advertisement(&sender_link, &prepared.first.advertisement_packet());
    assert!(advertised.parts as usize > HASHMAP_MAX_LEN);
    assert!(advertised.hashmap.is_empty());

    let transcript =
        run_transfer(prepared, &mut sender_link, &mut receiver_link, DEFAULT_RESOURCE_INTERFACE_MTU);

    assert_eq!(transcript.delivered.as_ref().map(|complete| &complete.data), Some(&payload));
    let requests = transcript.requests();
    assert_eq!(requests[0].hashmap, HashmapStatus::Empty);
    assert!(requests
        .iter()
        .any(|request| matches!(request.hashmap, HashmapStatus::Exhausted { .. })));
    let segments: Vec<u32> = transcript.hash_updates().iter().map(|update| update.segment).collect();
    assert_eq!(segments, [0, 1]);
}

#[test]
fn a_receiver_learns_a_smaller_sender_stride_from_the_first_hashmap_update() {
    const SENDER_MTU: usize = 300;
    let (mut sender_link, mut receiver_link) = resource_link_pair();
    let payload = random_payload(12_000);
    let prepared = prepare_with_request_id(&sender_link, payload.clone(), 100, SENDER_MTU);
    let advertised = decrypt_advertisement(&sender_link, &prepared.first.advertisement_packet());
    let sender_stride = resource_hashmap_segment_len_for_mtu(SENDER_MTU).expect("stride");
    assert!(advertised.hashmap.is_empty());
    assert!(advertised.parts as usize > 2 * sender_stride);

    let transcript =
        run_transfer(prepared, &mut sender_link, &mut receiver_link, DEFAULT_RESOURCE_INTERFACE_MTU);

    assert_eq!(transcript.delivered.as_ref().map(|complete| &complete.data), Some(&payload));
    let updates = transcript.hash_updates();
    assert_eq!(updates[0].hashmap.len(), sender_stride * MAPHASH_LEN);
    assert!(updates.len() >= 3);
}

#[test]
fn an_advertisement_too_large_even_without_its_hashmap_is_refused() {
    let (link, _) = resource_link_pair();
    let prepared = ResourceManager::prepare_send_with_compression(
        &link,
        b"payload".to_vec(),
        None,
        Some(vec![0xAB; LINK_PACKET_MDU]),
        false,
        DEFAULT_RESOURCE_INTERFACE_MTU,
        false,
    );
    assert!(matches!(prepared, Err(RnsError::InvalidArgument)));
}

#[test]
fn an_advertisement_exactly_the_link_mdu_keeps_its_hashmap() {
    // Above 255 bytes the request id is a bin16 field, so each extra byte
    // grows the packed advertisement by exactly one.
    const PROBE_LEN: usize = 256;
    let (link, _) = resource_link_pair();
    let payload = b"boundary".to_vec();
    let advertised_with = |request_id_len: usize| {
        let prepared = prepare_with_request_id(
            &link,
            payload.clone(),
            request_id_len,
            DEFAULT_RESOURCE_INTERFACE_MTU,
        );
        decrypt_advertisement(&link, &prepared.first.advertisement_packet())
    };
    let probe = advertised_with(PROBE_LEN);
    assert!(!probe.hashmap.is_empty());
    let exact_len = PROBE_LEN + LINK_PACKET_MDU - probe.pack().expect("pack").len();

    let exact = advertised_with(exact_len);
    assert_eq!(exact.pack().expect("pack").len(), LINK_PACKET_MDU);
    assert_eq!(exact.hashmap.len(), MAPHASH_LEN, "an advertisement that fits keeps its hashmap");
    assert!(advertised_with(exact_len + 1).hashmap.is_empty());
}

#[test]
fn an_exhausted_request_past_the_last_segment_fails_the_sender() {
    let (mut link, _) = resource_link_pair();
    let mut manager = ResourceManager::new_with_config(Duration::from_secs(30), 8);
    let prepared = ResourceManager::prepare_send(
        &link,
        random_payload(34_000),
        None,
        None,
        false,
        DEFAULT_RESOURCE_INTERFACE_MTU,
    )
    .expect("prepare resource");
    let advertised = decrypt_advertisement(&link, &prepared.first.advertisement_packet());
    assert_eq!(advertised.parts as usize, HASHMAP_MAX_LEN, "the hashmap fills one segment");
    let (resource_hash, _) = manager.track_prepared(prepared);
    manager.confirm_outbound_dispatch(resource_hash, true);
    let mut last_map_hash = [0u8; MAPHASH_LEN];
    last_map_hash.copy_from_slice(&advertised.hashmap[advertised.hashmap.len() - MAPHASH_LEN..]);
    let request = ResourceRequest {
        hashmap: HashmapStatus::Exhausted { last_map_hash },
        resource_hash,
        requested_hashes: Vec::new(),
    };

    let responses = manager.handle_packet(
        &resource_packet(PacketContext::ResourceRequest, &request.encode(), *link.id()),
        &mut link,
    );

    assert!(responses.is_empty(), "there is no segment past the last one to send");
    assert_eq!(
        manager.outgoing.get(&resource_hash).expect("sender").status,
        ResourceStatus::Failed
    );
}

/// An advertisement for a receiver on `link`, with `hashes` map hashes of
/// a 200-part resource.
fn deliver_partial_advertisement(
    manager: &mut ResourceManager,
    link: &mut Link,
    hashes: usize,
) -> (ResourceAdvertisement, Vec<Packet>) {
    let mut advertisement = advertisement_with(200 * 400, 200 * 400, 200);
    advertisement.hashmap = vec![0x11; hashes * MAPHASH_LEN];
    let packet = resource_packet(
        PacketContext::ResourceAdvrtisement,
        &advertisement.pack().expect("pack"),
        *link.id(),
    );
    let responses = manager.handle_packet(&packet, link);
    (advertisement, responses)
}

fn deliver_hash_update(
    manager: &mut ResourceManager,
    link: &mut Link,
    resource_hash: Hash,
    segment: u32,
) -> Vec<Packet> {
    let update = ResourceHashUpdate { resource_hash, segment, hashmap: Vec::new() };
    let packet = resource_packet(
        PacketContext::ResourceHashUpdate,
        &update.encode().expect("encode"),
        *link.id(),
    );
    manager.handle_packet(&packet, link)
}

#[test]
fn a_hashmap_update_without_hashes_for_a_later_segment_fails_the_transfer() {
    let (sender_link, mut receiver_link) = resource_link_pair();
    let mut manager = ResourceManager::new_with_config(Duration::from_secs(30), 8);
    let (advertisement, _) =
        deliver_partial_advertisement(&mut manager, &mut receiver_link, HASHMAP_MAX_LEN);

    let responses = deliver_hash_update(&mut manager, &mut receiver_link, advertisement.hash, 1);

    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0].context, PacketContext::ResourceReceiverCancel);
    let cancel = decrypt_link_packet(&sender_link, &responses[0]);
    assert_eq!(cancel.data.as_slice(), advertisement.hash.as_slice());
    assert!(manager.incoming.is_empty());
    let failures: Vec<String> = manager
        .drain_events()
        .into_iter()
        .filter_map(|event| match event.kind {
            ResourceEventKind::InboundFailed(failure) => Some(failure.reason),
            _ => None,
        })
        .collect();
    assert_eq!(failures, ["empty_hashmap_update"]);
}

#[test]
fn a_hashmap_update_without_hashes_for_a_later_segment_fails_a_split_assembly() {
    let (sender_link, mut receiver_link) = resource_link_pair();
    let mut manager = ResourceManager::new_with_config(Duration::from_secs(30), 8);
    let (original_hash, second, _, _) = link_a_has_segment_one(&mut manager, &mut receiver_link);
    let advert_packet = resource_packet(
        PacketContext::ResourceAdvrtisement,
        &second.pack().expect("pack"),
        *receiver_link.id(),
    );
    assert_eq!(manager.handle_packet(&advert_packet, &mut receiver_link).len(), 1);

    let responses = deliver_hash_update(&mut manager, &mut receiver_link, second.hash, 1);

    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0].context, PacketContext::ResourceReceiverCancel);
    let cancel = decrypt_link_packet(&sender_link, &responses[0]);
    assert_eq!(cancel.data.as_slice(), second.hash.as_slice());
    assert!(manager.incoming.is_empty());
    assert!(!manager.incoming_segments.contains_key(&original_hash));
    let failures: Vec<(Hash, String)> = manager
        .drain_events()
        .into_iter()
        .filter_map(|event| match event.kind {
            ResourceEventKind::InboundFailed(failure) => Some((event.hash, failure.reason)),
            _ => None,
        })
        .collect();
    assert_eq!(failures, [(original_hash, "empty_hashmap_update".to_string())]);
}

#[test]
fn a_hashmap_update_without_hashes_for_segment_zero_asks_for_the_hashmap_again() {
    let (sender_link, mut receiver_link) = resource_link_pair();
    let mut manager = ResourceManager::new_with_config(Duration::from_secs(30), 8);
    let (advertisement, responses) =
        deliver_partial_advertisement(&mut manager, &mut receiver_link, 0);
    let empty = ResourceRequest {
        hashmap: HashmapStatus::Empty,
        resource_hash: advertisement.hash,
        requested_hashes: Vec::new(),
    };
    let first = decrypt_link_packet(&sender_link, &responses[0]);
    assert_eq!(ResourceRequest::decode(first.data.as_slice()).expect("request"), empty);

    let responses = deliver_hash_update(&mut manager, &mut receiver_link, advertisement.hash, 0);

    assert_eq!(responses.len(), 1);
    let again = decrypt_link_packet(&sender_link, &responses[0]);
    assert_eq!(again.context, PacketContext::ResourceRequest);
    assert_eq!(ResourceRequest::decode(again.data.as_slice()).expect("request"), empty);
    assert!(manager.incoming.contains_key(&advertisement.hash));
    assert!(manager.drain_events().is_empty());
}

#[test]
fn an_empty_hashmap_request_waits_for_the_update_and_asks_again_once_the_wait_expires() {
    let mut advertisement = advertisement_with(200 * 400, 200 * 400, 200);
    advertisement.hashmap.clear();
    let mut receiver =
        ResourceReceiver::new(&advertisement, AddressHash::new_from_slice(&[6u8; ADDRESS_HASH_SIZE]))
            .expect("receiver");
    let now = receiver.last_request;
    let rtt = Duration::from_millis(50);
    let wait = hashmap_update_wait(rtt);
    let mut request_at = |at: Instant| {
        receiver.build_request(at, rtt, TEST_ARRIVAL_INTERVAL, RequestTrigger::Immediate)
    };

    assert_eq!(request_at(now).hashmap, HashmapStatus::Empty);

    let waiting = request_at(now + wait - Duration::from_millis(1));
    assert_eq!(waiting.hashmap, HashmapStatus::NotExhausted);
    assert!(waiting.requested_hashes.is_empty(), "segment zero is still on its way");

    assert_eq!(request_at(now + wait).hashmap, HashmapStatus::Empty, "a lost update is asked for again");
}

#[test]
fn set_app_flag_marks_every_segment_of_a_split_send() {
    let (mut sender_link, mut receiver_link) = resource_link_pair();
    let (other_link, _) = resource_link_pair();
    let payload = vec![0x5a; MAX_EFFICIENT_SIZE * 2 + 17];
    let mut prepared = ResourceManager::prepare_send(
        &sender_link,
        payload.clone(),
        None,
        None,
        false,
        DEFAULT_RESOURCE_INTERFACE_MTU,
    )
    .expect("prepare split resource");
    assert!(matches!(
        prepared.set_app_flag(&other_link, true),
        Err(RnsError::InvalidArgument)
    ));
    prepared.set_app_flag(&sender_link, true).expect("set app flag");

    let transcript =
        run_transfer(prepared, &mut sender_link, &mut receiver_link, DEFAULT_RESOURCE_INTERFACE_MTU);

    let advertisements = transcript.advertisements();
    assert_eq!(transcript.delivered.as_ref().map(|complete| &complete.data), Some(&payload));
    let segments: Vec<u32> = advertisements.iter().map(|adv| adv.segment_index).collect();
    assert_eq!(segments, [1, 2, 3]);
    assert!(advertisements.iter().all(|adv| adv.app_flag() && adv.encrypted()));
    assert!(!transcript
        .receiver_events
        .iter()
        .any(|event| matches!(event, ResourceEventKind::InboundFailed(_))));
}

#[test]
fn app_flag_is_clear_by_default_and_read_from_the_python_flags_bit() {
    let (link, _) = resource_link_pair();
    let mut prepared = ResourceManager::prepare_send(
        &link,
        b"plain".to_vec(),
        None,
        None,
        false,
        DEFAULT_RESOURCE_INTERFACE_MTU,
    )
    .expect("prepare resource");
    assert!(!decrypt_advertisement(&link, &prepared.first.advertisement_packet()).app_flag());
    prepared.set_app_flag(&link, true).expect("set");
    prepared.set_app_flag(&link, false).expect("clear");
    assert!(!decrypt_advertisement(&link, &prepared.first.advertisement_packet()).app_flag());

    let mut python_flags = advertisement_with(10, 10, 1);
    python_flags.flags = 0x41;
    let unpacked =
        ResourceAdvertisement::unpack(&python_flags.pack().expect("pack")).expect("unpack");
    assert!(unpacked.app_flag());
    assert!(unpacked.encrypted());
    assert!(!advertisement_with(10, 10, 1).app_flag());
}

#[test]
fn resource_request_decoding_follows_the_reference_leniency() {
    let hash = Hash::new([0x42; HASH_SIZE]);
    let mut not_exhausted = vec![0x7A];
    not_exhausted.extend_from_slice(hash.as_slice());
    not_exhausted.extend_from_slice(&[1, 2, 3, 4, 5, 6]);
    let decoded = ResourceRequest::decode(&not_exhausted).expect("unknown first byte");
    assert_eq!(decoded.hashmap, HashmapStatus::NotExhausted);
    assert_eq!(decoded.requested_hashes, [[1, 2, 3, 4]]);

    let mut exhausted = vec![0xFF, 9, 8, 7, 6];
    exhausted.extend_from_slice(hash.as_slice());
    let decoded = ResourceRequest::decode(&exhausted).expect("exhausted");
    assert_eq!(decoded.hashmap, HashmapStatus::Exhausted { last_map_hash: [9, 8, 7, 6] });
    assert!(decoded.wants_hashmap());
    assert_eq!(decoded.encode(), exhausted);
    assert!(ResourceRequest::decode(&exhausted[..exhausted.len() - 1]).is_err());
    assert!(ResourceRequest::decode(&[0xFE]).is_err());
}

/// The `resource_request_decode` fuzz target's oracle.
fn check_resource_request(bytes: &[u8]) {
    if let Ok(request) = ResourceRequest::decode(bytes) {
        assert_eq!(ResourceRequest::decode(&request.encode()).expect("re-decode"), request);
    }
}

#[test]
fn fuzz_smoke_resource_request_decoder_does_not_panic() {
    for fill in [0x00, 0x42, 0xFE, 0xFF] {
        for len in 0..=80 {
            check_resource_request(&vec![fill; len]);
            for first in [0x00, 0xFE, 0xFF] {
                let mut bytes = vec![fill; len];
                if let Some(head) = bytes.first_mut() {
                    *head = first;
                }
                check_resource_request(&bytes);
            }
        }
    }
}
