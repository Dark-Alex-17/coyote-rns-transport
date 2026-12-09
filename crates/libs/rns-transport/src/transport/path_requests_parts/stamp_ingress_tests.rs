// Path request bodies and stamps against the requests the pinned Python 1.6.2
// `Transport.request_path` wrote (`RNS/Transport.py:3919-3945`, `:4197-4232`).
#[cfg(test)]
mod stamp_ingress_tests {
    use super::*;
    use crate::stamp::PATH_REQUEST_LENGTH;

    fn fixture() -> serde_json::Value {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../test-support/fixtures/rns_1_6_2_stamps.json"
        ))
        .expect("reference fixture");
        fixture["path_request"].clone()
    }

    fn hex_of(value: &serde_json::Value) -> Vec<u8> {
        hex::decode(value.as_str().expect("hex string")).expect("hex")
    }

    fn form(length: usize) -> serde_json::Value {
        fixture()["forms"]
            .as_array()
            .expect("forms")
            .iter()
            .find(|form| form["length"].as_u64() == Some(length as u64))
            .unwrap_or_else(|| panic!("no {length}-byte form"))
            .clone()
    }

    fn address(value: &serde_json::Value) -> AddressHash {
        AddressHash::new_from_hex_string(value.as_str().expect("hex string")).expect("address")
    }

    fn fixture_ext() -> PathRequestStampExt {
        PathRequestStampExt::new(hex_of(&fixture()["stamp"]).try_into().expect("14-byte stamp"))
    }

    /// A non-transport requester whose identity is the Python fixture's transport identity.
    fn python_requester() -> PathRequests {
        PathRequests::new("", address(&fixture()["transport_id"]), false, 16, 16, 30)
    }

    fn enforcing_receiver(cost: f64) -> PathRequests {
        let mut receiver =
            PathRequests::new("", AddressHash::new_from_rand(OsRng), false, 16, 16, 30);
        receiver.set_required_stamp_cost(Some(cost));
        receiver
    }

    fn required_cost() -> f64 {
        fixture()["required_cost"].as_f64().expect("required_cost")
    }

    #[test]
    fn stamped_request_equals_the_python_64_byte_request() {
        let pr = fixture();
        let python = form(64);

        let packet = python_requester().generate(
            &address(&pr["destination_hash"]),
            Some(hex_of(&pr["tag"])),
            Some(fixture_ext()),
        );

        assert_eq!(packet.data.as_slice(), hex_of(&python["data"]));
        assert_eq!(packet.to_bytes().expect("packet bytes"), hex_of(&python["raw"]));
    }

    #[test]
    fn unstamped_request_equals_the_python_48_byte_request() {
        let pr = fixture();
        let python = form(48);

        let packet = python_requester().generate(
            &address(&pr["destination_hash"]),
            Some(hex_of(&python["parsed_tag"])),
            None,
        );

        assert_eq!(packet.data.as_slice(), hex_of(&python["data"]));
        assert_eq!(packet.to_bytes().expect("packet bytes"), hex_of(&python["raw"]));
    }

    #[test]
    fn the_header_names_the_identity_only_when_transport_is_enabled() {
        let identity = AddressHash::new_from_rand(OsRng);
        let destination = AddressHash::new_from_rand(OsRng);
        let tag = vec![0x31; ADDRESS_HASH_SIZE];

        let plain = PathRequests::new("", identity, false, 16, 16, 30).generate(
            &destination,
            Some(tag.clone()),
            None,
        );
        let transport =
            PathRequests::new("", identity, true, 16, 16, 30).generate(&destination, Some(tag), None);

        assert_eq!(plain.transport, None);
        assert_eq!(transport.transport, Some(identity));
        assert_eq!(plain.data.as_slice(), transport.data.as_slice());
        assert_eq!(&plain.data.as_slice()[ADDRESS_HASH_SIZE..2 * ADDRESS_HASH_SIZE], identity.as_slice());
    }

    #[test]
    fn an_oversized_tag_is_cut_to_a_hash() {
        let destination = AddressHash::new_from_rand(OsRng);
        let tag: Vec<u8> = (0..24).collect();

        let packet = python_requester().generate(&destination, Some(tag.clone()), None);

        assert_eq!(packet.data.as_slice().len(), PATH_REQUEST_LENGTH);
        assert_eq!(&packet.data.as_slice()[2 * ADDRESS_HASH_SIZE..], &tag[..ADDRESS_HASH_SIZE]);
    }

    #[test]
    fn python_forms_decode_to_their_parsed_fields() {
        let pr = fixture();
        for length in [64, 48, 32] {
            let python = form(length);
            let request =
                PathRequest::decode(&hex_of(&python["data"]), "").expect("python form decodes");
            assert_eq!(request.destination, address(&pr["destination_hash"]), "{length}");
            let transport = match &python["parsed_transport_id"] {
                serde_json::Value::Null => None,
                value => Some(address(value)),
            };
            assert_eq!(request.requesting_transport, transport, "{length}");
            assert_eq!(request.tag_bytes, hex_of(&python["parsed_tag"]), "{length}");
            assert_eq!(request.stamp_ext.is_some(), length == 64, "{length}");
        }
        let stamped = PathRequest::decode(&hex_of(&form(64)["data"]), "").expect("stamped");
        assert_eq!(stamped.stamp_ext, Some(fixture_ext()));
    }

    #[test]
    fn other_lengths_do_not_decode() {
        let data = [0x42_u8; 80];
        for length in [0, 16, 17, 31, 33, 47, 49, 63, 65, 80] {
            assert!(PathRequest::decode(&data[..length], "").is_none(), "length {length}");
        }
    }

    #[test]
    fn an_enforcing_receiver_accepts_the_python_stamped_request() {
        let mut receiver = enforcing_receiver(required_cost());
        let iface = AddressHash::new_from_rand(OsRng);

        let request = receiver
            .decode_at(&hex_of(&form(64)["data"]), iface, Instant::now())
            .expect("a valid stamp is accepted");

        assert_eq!(request.tag_bytes, hex_of(&fixture()["tag"]));
    }

    #[test]
    fn an_enforcing_receiver_drops_unstamped_and_badly_stamped_requests() {
        let iface = AddressHash::new_from_rand(OsRng);
        let stamped = hex_of(&form(64)["data"]);
        let mut wrong_marker = stamped.clone();
        wrong_marker[PATH_REQUEST_LENGTH] = 0xC2;
        let mut above_value = enforcing_receiver(
            fixture()["stamp_value"].as_f64().expect("stamp_value") + 1.0 / 256.0,
        );

        for (name, data) in [
            ("unstamped", hex_of(&form(48)["data"])),
            ("legacy", hex_of(&form(32)["data"])),
            ("unrecognized marker", wrong_marker),
        ] {
            let mut receiver = enforcing_receiver(required_cost());
            assert!(receiver.decode_at(&data, iface, Instant::now()).is_none(), "{name}");
        }
        assert!(
            above_value.decode_at(&stamped, iface, Instant::now()).is_none(),
            "a stamp below the required cost"
        );
    }

    #[test]
    fn a_request_that_failed_its_stamp_keeps_its_tag_a_duplicate() {
        let mut receiver = enforcing_receiver(required_cost());
        let iface = AddressHash::new_from_rand(OsRng);
        let stamped = hex_of(&form(64)["data"]);
        let now = Instant::now();

        assert!(receiver.decode_at(&stamped[..PATH_REQUEST_LENGTH], iface, now).is_none());
        assert!(
            receiver.decode_at(&stamped, iface, now).is_none(),
            "the tag of the dropped request is not rolled back"
        );
    }

    #[test]
    fn a_receiver_without_a_required_cost_accepts_unstamped_requests() {
        let iface = AddressHash::new_from_rand(OsRng);

        for length in [48, 32] {
            let mut receiver =
                PathRequests::new("", AddressHash::new_from_rand(OsRng), false, 16, 16, 30);
            let data = hex_of(&form(length)["data"]);
            let request = receiver.decode_at(&data, iface, Instant::now());
            assert!(request.is_some_and(|request| request.stamp_ext.is_none()), "{length}");
        }
    }
}
