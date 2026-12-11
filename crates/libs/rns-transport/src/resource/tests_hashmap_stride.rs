/// The link MTU at which old Rust senders strode their hashmap by 54, which
/// still carries a full 74-hash update.
const MID_MTU: usize = 420;
/// LoRa-sized: too small for a full 74-hash update in either implementation.
const SMALL_MTU: usize = 220;

fn resource_hashmap_fixture() -> serde_json::Value {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../test-support/fixtures/rns_1_6_2_stamps.json"))
            .expect("reference fixture");
    fixture["resource_hashmap"].clone()
}

/// The Python reference's own figure for `key`, as a `usize`.
fn python_figure(key: &str) -> usize {
    let value = resource_hashmap_fixture()[key].as_u64().unwrap_or_else(|| panic!("{key}"));
    usize::try_from(value).expect("fits usize")
}

/// A sender for `len` random bytes on `link`, and those bytes. Compression is
/// off so the part count follows from the length.
fn prepare_random(link: &Link, len: usize, interface_mtu: usize) -> (PreparedSend, Vec<u8>) {
    let payload = random_payload(len);
    let prepared = ResourceManager::prepare_send_with_compression(
        link,
        payload.clone(),
        None,
        None,
        false,
        interface_mtu,
        false,
    )
    .expect("prepare resource");
    (prepared, payload)
}

/// Recuts `prepared`'s hashmap at the MTU-derived stride 0.18 senders used on
/// every link.
fn with_mtu_derived_stride(mut prepared: PreparedSend, link: &Link, mtu: usize) -> PreparedSend {
    let sender = &mut prepared.first;
    sender.hashmap_segment_len = resource_hashmap_segment_len_for_mtu(mtu).expect("stride");
    sender.advertisement.hashmap =
        slice_hashmap_segment(&sender.map_hashes, 0, sender.hashmap_segment_len);
    sender.advertisement_packet =
        build_advertisement_packet(link, &sender.advertisement, sender.link_mdu).expect("advert");
    prepared
}

/// Runs `prepared` into a receiver at `mtu` and checks it delivers `payload`,
/// returning the advertisement and every hashmap update the sender served.
fn transfer(
    (prepared, payload): (PreparedSend, Vec<u8>),
    links: &mut (Link, Link),
    mtu: usize,
) -> (ResourceAdvertisement, Vec<ResourceHashUpdate>) {
    let advertised = decrypt_advertisement(&links.0, &prepared.first.advertisement_packet());
    let transcript = run_transfer(prepared, &mut links.0, &mut links.1, mtu);
    assert_eq!(transcript.delivered.as_ref().map(|complete| &complete.data), Some(&payload));
    (advertised, transcript.hash_updates())
}

fn hashes_in(bytes: &[u8]) -> usize {
    bytes.len() / MAPHASH_LEN
}

#[test]
fn the_fixed_stride_and_its_smallest_link_match_pinned_python() {
    assert_eq!(python_figure("hashmap_max_len"), HASHMAP_MAX_LEN);
    let full_update = ResourceHashUpdate {
        resource_hash: Hash::new([0; HASH_SIZE]),
        segment: 0,
        hashmap: vec![0; HASHMAP_MAX_LEN * MAPHASH_LEN],
    };
    assert_eq!(
        full_update.encode().expect("encode").len(),
        python_figure("full_update_plaintext_len")
    );
    assert_eq!(
        largest_fixed_stride_update_packet_len(HASHMAP_MAX_LEN + 1).expect("length"),
        python_figure("full_update_packet_len")
    );

    let min_mtu = python_figure("full_update_min_mtu");
    for parts in [HASHMAP_MAX_LEN, HASHMAP_MAX_LEN + 1, 4 * HASHMAP_MAX_LEN] {
        assert_eq!(resource_hashmap_segment_len(min_mtu, parts).expect("stride"), HASHMAP_MAX_LEN);
        let below = resource_hashmap_segment_len(min_mtu - 1, parts).expect("stride");
        assert_eq!(below, resource_hashmap_segment_len_for_mtu(min_mtu - 1).expect("stride"));
        assert!(below < HASHMAP_MAX_LEN);
    }
    assert_eq!(
        resource_hashmap_segment_len(DEFAULT_RESOURCE_INTERFACE_MTU, 1).expect("stride"),
        HASHMAP_MAX_LEN
    );
}

#[test]
fn the_fixed_stride_holds_while_the_largest_update_the_resource_needs_fits_the_link() {
    let fixed_stride_on_300 =
        |parts| resource_hashmap_segment_len(300, parts).expect("stride") == HASHMAP_MAX_LEN;
    let largest_on_300 = (1..=HASHMAP_MAX_LEN).take_while(|parts| fixed_stride_on_300(*parts)).last();
    assert_eq!(largest_on_300, Some(46));
    assert!(largest_fixed_stride_update_packet_len(46).expect("length") <= 300);
    assert!(largest_fixed_stride_update_packet_len(47).expect("length") > 300);
    let mtu_300_stride = resource_hashmap_segment_len_for_mtu(300).expect("stride");
    for parts in [47, HASHMAP_MAX_LEN, HASHMAP_MAX_LEN + 1, 200] {
        assert_eq!(resource_hashmap_segment_len(300, parts).expect("stride"), mtu_300_stride);
    }

    for parts in [1, 46, 47, HASHMAP_MAX_LEN, HASHMAP_MAX_LEN + 1, 8_192] {
        assert_eq!(
            resource_hashmap_segment_len(DEFAULT_RESOURCE_INTERFACE_MTU, parts).expect("stride"),
            HASHMAP_MAX_LEN,
            "{parts} parts"
        );
    }
}

#[test]
fn a_single_segment_resource_on_a_300_byte_link_takes_its_hashmap_in_one_update() {
    let mut links = resource_link_pair();
    let prepared = prepare_random(&links.0, 8 * 1024, 300);
    let parts = prepared.0.first.parts.len();
    assert!((resource_hashmap_segment_len_for_mtu(300).expect("stride") + 1..=46).contains(&parts));
    assert_eq!(prepared.0.first.hashmap_segment_len, HASHMAP_MAX_LEN);

    let (advertised, updates) = transfer(prepared, &mut links, 300);

    assert!(advertised.hashmap.is_empty());
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].segment, 0);
    assert_eq!(hashes_in(&updates[0].hashmap), parts);
}

#[test]
fn a_full_hashmap_update_on_the_smallest_link_that_takes_one_fills_it_exactly() {
    let mtu = python_figure("full_update_min_mtu");
    let (link, _) = resource_link_pair();
    let mut sender = ResourceSender::new_with_options_mtu_and_compression(
        &link,
        random_payload(30_000),
        None,
        None,
        false,
        mtu,
        false,
    )
    .expect("resource sender");
    assert!(sender.parts.len() > HASHMAP_MAX_LEN);
    assert_eq!(sender.hashmap_segment_len, HASHMAP_MAX_LEN);
    let request = ResourceRequest {
        hashmap: HashmapStatus::Empty,
        resource_hash: sender.resource_hash,
        requested_hashes: Vec::new(),
    };
    let mut responses = Vec::new();
    sender.handle_request_into(&request, &link, &mut responses);
    let update = responses
        .iter()
        .find(|packet| packet.context == PacketContext::ResourceHashUpdate)
        .expect("a hashmap update");
    assert_eq!(update.to_bytes().expect("update wire").len(), mtu);
}

#[test]
fn rust_hashmap_updates_never_reach_past_a_python_receivers_hashmap() {
    for (mtu, len) in [
        (python_figure("full_update_min_mtu"), 40_000),
        (MID_MTU, 40_000),
        (DEFAULT_RESOURCE_INTERFACE_MTU, 70_000),
    ] {
        let mut links = resource_link_pair();
        let prepared = prepare_random(&links.0, len, mtu);
        let parts = prepared.0.first.parts.len();
        assert!(parts > HASHMAP_MAX_LEN, "mtu {mtu}: {parts} parts");

        let (advertised, updates) = transfer(prepared, &mut links, mtu);

        if mtu < DEFAULT_RESOURCE_INTERFACE_MTU {
            assert!(advertised.hashmap.is_empty(), "mtu {mtu}: 74 hashes do not fit the advert");
        } else {
            assert_eq!(hashes_in(&advertised.hashmap), HASHMAP_MAX_LEN);
        }
        assert!(!updates.is_empty());
        for update in &updates {
            let start = update.segment as usize * HASHMAP_MAX_LEN;
            assert_eq!(hashes_in(&update.hashmap), HASHMAP_MAX_LEN.min(parts - start), "mtu {mtu}");
            assert!(
                start + hashes_in(&update.hashmap) <= parts,
                "mtu {mtu}: segment {}",
                update.segment
            );
        }
    }
}

#[test]
fn rust_peers_still_move_multi_segment_resources_below_the_fixed_stride_link() {
    for (mtu, len) in [(300, 24 * 1024), (SMALL_MTU, 12_000)] {
        let stride = resource_hashmap_segment_len_for_mtu(mtu).expect("stride");
        let mut links = resource_link_pair();
        let prepared = prepare_random(&links.0, len, mtu);
        assert!(prepared.0.first.parts.len() > 2 * stride, "mtu {mtu}");
        assert_eq!(prepared.0.first.hashmap_segment_len, stride, "mtu {mtu}");

        let (advertised, updates) = transfer(prepared, &mut links, mtu);

        assert_eq!(hashes_in(&advertised.hashmap), stride, "mtu {mtu}");
        assert!(updates.len() >= 2, "mtu {mtu}");
        assert!(updates.iter().all(|update| hashes_in(&update.hashmap) <= stride));
    }
}

#[test]
fn a_receiver_completes_from_a_sender_on_the_old_mtu_derived_stride() {
    for (mtu, len) in [(MID_MTU, 40_000), (300, 16_000)] {
        let old_stride = resource_hashmap_segment_len_for_mtu(mtu).expect("stride");
        assert_ne!(old_stride, HASHMAP_MAX_LEN, "mtu {mtu}");
        let mut links = resource_link_pair();
        let (prepared, payload) = prepare_random(&links.0, len, mtu);
        let prepared = with_mtu_derived_stride(prepared, &links.0, mtu);
        assert!(prepared.first.parts.len() > old_stride, "mtu {mtu}");

        let (advertised, updates) = transfer((prepared, payload), &mut links, mtu);

        assert_eq!(hashes_in(&advertised.hashmap), old_stride, "mtu {mtu}");
        assert!(updates.iter().all(|update| hashes_in(&update.hashmap) <= old_stride));
    }
}

fn receiver_at(mtu: usize, parts: u32, advertised_hashes: usize) -> ResourceReceiver {
    let mut advertisement =
        advertisement_with(u64::from(parts) * 400, u64::from(parts) * 400, parts);
    advertisement.hashmap = vec![0x11; advertised_hashes * MAPHASH_LEN];
    ResourceReceiver::new_with_mtu(
        &advertisement,
        AddressHash::new_from_slice(&[6u8; ADDRESS_HASH_SIZE]),
        mtu,
    )
    .expect("receiver")
}

#[test]
fn a_receiver_takes_its_stride_from_a_short_advert_then_a_short_segment_zero_then_the_link() {
    let mtu_300_stride = resource_hashmap_segment_len_for_mtu(300).expect("stride");
    assert_eq!(
        receiver_at(DEFAULT_RESOURCE_INTERFACE_MTU, 200, mtu_300_stride).hashmap_segment_len,
        mtu_300_stride
    );
    assert_eq!(receiver_at(MID_MTU, 200, HASHMAP_MAX_LEN).hashmap_segment_len, HASHMAP_MAX_LEN);
    assert_eq!(receiver_at(MID_MTU, 200, 0).hashmap_segment_len, HASHMAP_MAX_LEN);
    assert_eq!(receiver_at(300, 200, 0).hashmap_segment_len, mtu_300_stride);

    for (mtu, segment_zero) in
        [(300, HASHMAP_MAX_LEN), (DEFAULT_RESOURCE_INTERFACE_MTU, mtu_300_stride)]
    {
        let mut receiver = receiver_at(mtu, 200, 0);
        let update = ResourceHashUpdate {
            resource_hash: receiver.resource_hash,
            segment: 0,
            hashmap: vec![0x22; segment_zero * MAPHASH_LEN],
        };
        assert!(matches!(receiver.handle_hash_update(&update), HashUpdateOutcome::Applied));
        assert_eq!(receiver.hashmap_segment_len, segment_zero, "mtu {mtu}");
    }
}

#[test]
fn a_hashmap_update_past_the_hashmap_is_dropped_without_failing_the_transfer() {
    let mut receiver = receiver_at(MID_MTU, 100, HASHMAP_MAX_LEN);
    for (segment, applied) in [(1, 100 - HASHMAP_MAX_LEN), (u32::MAX, 0)] {
        let before = receiver.hashmap_height;
        let update = ResourceHashUpdate {
            resource_hash: receiver.resource_hash,
            segment,
            hashmap: vec![0x33; HASHMAP_MAX_LEN * MAPHASH_LEN],
        };
        assert!(matches!(receiver.handle_hash_update(&update), HashUpdateOutcome::Applied));
        assert_eq!(receiver.hashmap_height - before, applied, "segment {segment}");
        assert!(receiver.is_active());
    }
}
