use rns_transport::stamp::{self, Target};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[path = "rns_1_6_2_stamps_parts/python_verify.rs"]
mod python_verify;

const PINNED_RETICULUM: &str = "88bbf939a8e2a3b61f2504d011cfd685c9de290c";
const NAMED_COSTS: [f64; 8] = [0.0, 12.5, 15.8, 16.0, 23.5, 25.0, 40.0, 100.0];

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../test-support/fixtures/rns_1_6_2_stamps.json"))
        .expect("reference fixture")
}

fn bytes(case: &Value, key: &str) -> Vec<u8> {
    hex::decode(case[key].as_str().unwrap_or_else(|| panic!("{key} is a string")))
        .unwrap_or_else(|_| panic!("{key} is hex"))
}

/// The exact IEEE-754 cost Python used; the decimal `cost` field is for readers.
fn cost(case: &Value) -> f64 {
    let bits = case["cost_bits"].as_str().expect("cost_bits");
    f64::from_bits(u64::from_str_radix(bits, 16).expect("cost_bits hex"))
}

fn target_hex(target: Target) -> String {
    target.to_be_bytes().map_or_else(|| "unbounded".to_string(), hex::encode)
}

#[test]
fn stamp_vectors_match_pinned_python() {
    let fixture = fixture();
    assert_eq!(fixture["reference"], PINNED_RETICULUM);
    assert_eq!(fixture["reference_version"], "1.6.2");
    let vectors = fixture["stamps"].as_array().expect("stamps");
    assert!(vectors.len() >= 200, "{} stamp vectors", vectors.len());
    for named in NAMED_COSTS {
        assert!(vectors.iter().any(|case| cost(case) == named), "no vector at cost {named}");
    }
    assert!(vectors.iter().any(|case| case["valid"] == true && cost(case) >= 20.0));
    for case in vectors {
        let name = &case["name"];
        let rounds = u32::try_from(case["expand_rounds"].as_u64().expect("rounds")).expect("u32");
        let workblock = stamp::stamp_workblock(&bytes(case, "material"), rounds);
        assert_eq!(Some(workblock.len() as u64), case["workblock_len"].as_u64(), "{name}");
        assert_eq!(hex::encode(Sha256::digest(&workblock)), case["workblock_sha256"], "{name}");

        let cost = cost(case);
        let fp = stamp::cost_to_fp(cost);
        assert_eq!(Some(u64::from(fp)), case["cost_fp"].as_u64(), "{name}");
        assert_eq!(hex::encode(stamp::cost_to_bytes(cost)), case["cost_bytes"], "{name}");
        assert_eq!(Some(stamp::quantize_cost(cost)), case["quantized_cost"].as_f64(), "{name}");
        assert_eq!(target_hex(stamp::target_from_cost(cost)), case["target"], "{name}");
        assert_eq!(stamp::target_from_fp(fp), Some(stamp::target_from_cost(cost)), "{name}");

        let stamp_bytes = bytes(case, "stamp");
        assert_eq!(
            Some(stamp::stamp_value(&workblock, &stamp_bytes)),
            case["value"].as_f64(),
            "{name}"
        );
        assert_eq!(
            Some(u64::from(stamp::stamp_value_legacy(&workblock, &stamp_bytes))),
            case["value_legacy"].as_u64(),
            "{name}"
        );
        assert_eq!(
            Some(stamp::stamp_valid(&stamp_bytes, cost, &workblock)),
            case["valid"].as_bool(),
            "{name}"
        );
    }
}

#[test]
fn target_vectors_match_pinned_python() {
    let fixture = fixture();
    let vectors = fixture["targets"].as_array().expect("targets");
    assert!(!vectors.is_empty());
    for case in vectors {
        let fp = u16::try_from(case["fp"].as_u64().expect("fp")).expect("u16 fp");
        let target = stamp::target_from_fp(fp).expect("capped fp has a target");
        assert_eq!(target_hex(target), case["target"], "fp {fp}");
        assert_eq!(Some(stamp::cost_from_fp(fp)), case["cost"].as_f64(), "fp {fp}");
        let cost_bytes = stamp::fp_to_bytes(fp);
        assert_eq!(hex::encode(cost_bytes), case["cost_bytes"], "fp {fp}");
        assert_eq!(stamp::fp_from_bytes(cost_bytes), fp);
        assert_eq!(Some(stamp::cost_from_bytes(cost_bytes)), case["cost"].as_f64(), "fp {fp}");
    }
}

#[test]
fn vector_groups_for_later_consumers_are_well_formed() {
    let fixture = fixture();

    let announce = &fixture["announce"];
    let material = bytes(announce, "stamp_material");
    assert_eq!(material.len(), 16 + 64 + 10);
    let announce_stamp = bytes(announce, "stamp");
    assert_eq!(announce_stamp.len(), 14);
    assert!(stamp::stamp_valid(&announce_stamp, 25.0, &material));
    assert_eq!(
        Some(stamp::stamp_value(&material, &announce_stamp)),
        announce["stamp_value"].as_f64()
    );
    let ext = bytes(announce, "ext");
    assert_eq!(ext.len(), 18);
    assert_eq!(ext[..2], [0xc1, 0x00]);
    assert_eq!(ext[2..16], announce_stamp[..]);
    for case in announce["cases"].as_array().expect("announce cases") {
        let data = bytes(case, "data");
        let stamped = case["name"] != "unstamped";
        assert_eq!(data.ends_with(&ext), stamped, "{}", case["name"]);
        let expected = if stamped { Value::Bool(true) } else { Value::from("no_stamp") };
        assert_eq!(case["python_validate_announce"], expected, "{}", case["name"]);
    }

    let path_request = &fixture["path_request"];
    let forms = path_request["forms"].as_array().expect("path request forms");
    let lengths: Vec<_> = forms.iter().map(|form| bytes(form, "data").len()).collect();
    assert_eq!(lengths, [64, 48, 32]);
    let pr_stamp = bytes(path_request, "stamp");
    assert!(stamp::stamp_valid(&pr_stamp, 15.8, &bytes(path_request, "stamp_material")));
    assert_eq!(bytes(&forms[0], "data")[48..50], [0xc1, 0x00]);
    assert_eq!(bytes(&forms[0], "data")[50..], pr_stamp[..]);

    let link_request = &fixture["link_request"];
    let link_material = bytes(link_request, "stamp_material");
    for case in link_request["cases"].as_array().expect("link request cases") {
        assert_eq!(bytes(case, "request_data").len(), 64);
        assert_eq!(bytes(case, "request_data_with_mtu").len(), 67);
        let key = bytes(case, "x25519_public_key");
        assert_eq!(
            Some(stamp::stamp_valid(&key, 12.5, &link_material)),
            case["valid"].as_bool(),
            "{}",
            case["name"]
        );
    }

    assert!(!bytes(&fixture["dstamp"], "file").is_empty());
    assert_eq!(bytes(&fixture["dstamp"], "stamp"), announce_stamp);

    for (name, format) in fixture["discovery"]["formats"].as_object().expect("discovery formats") {
        let discovery_stamp = bytes(format, "stamp");
        assert_eq!(discovery_stamp.len(), 32, "{name}");
        let rounds = u32::try_from(format["expand_rounds"].as_u64().expect("rounds")).expect("u32");
        let workblock = stamp::stamp_workblock(&bytes(format, "info_hash"), rounds);
        assert_eq!(
            Some(stamp::stamp_value(&workblock, &discovery_stamp)),
            format["value"].as_f64(),
            "{name}"
        );
    }

    let resource = &fixture["resource_request"];
    let mut expected = vec![0xfe];
    expected.extend(bytes(resource, "resource_hash"));
    assert_eq!(bytes(resource, "request_data"), expected);
}
