use sha2::{Digest, Sha256};

use super::tab::{PRM_DIGEST, TAB_DIGEST};
use super::value::{leading_zero_bits, value_fp};
use super::*;

#[test]
fn tab_matches_the_python_load_time_assertions() {
    assert_eq!(TAB.len(), usize::from(COST_FP));
    assert_eq!(TAB[0], 1 << MANTISSA_BITS);
    assert!(TAB.windows(2).all(|pair| pair[1] > pair[0]));
    let joined = TAB.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
    assert_eq!(hex::encode(Sha256::digest(joined.as_bytes())), TAB_DIGEST);
    let parameters =
        format!("master|{TAB_DIGEST}|{MANTISSA_BITS}|{}|{COST_FP_BITS}|{COST_FP}|", TAB.len());
    assert_eq!(hex::encode(Sha256::digest(parameters.as_bytes())), PRM_DIGEST);
}

#[test]
fn non_finite_costs_fail_closed_instead_of_panicking() {
    assert_eq!(cost_to_fp(f64::NAN), MAX_COST_FP);
    assert_eq!(cost_to_fp(f64::NEG_INFINITY), 0);
    assert_eq!(cost_to_fp(f64::INFINITY), MAX_COST_FP);
    assert_eq!(Some(target_from_cost(f64::NAN)), target_from_fp(MAX_COST_FP));
    assert_eq!(cost_to_bytes(f64::NAN), [0x64, 0x00]);
    assert_eq!(quantize_cost(f64::NAN), 100.0);
}

#[test]
fn fixed_point_costs_above_the_cap_have_no_target() {
    assert_eq!(target_from_fp(MAX_COST_FP + 1), None);
    assert_eq!(target_from_fp(fp_from_bytes([0xff, 0xff])), None);
    assert!(target_from_fp(MAX_COST_FP).is_some());
}

#[test]
fn cost_in_range_holds_costs_to_zero_through_the_cap() {
    for cost in [0.0, 23.5, f64::from(STAMP_COST_CAP)] {
        assert!(cost_in_range(cost), "{cost}");
    }
    for cost in [f64::NAN, -0.1, f64::from(STAMP_COST_CAP) + 0.1, f64::INFINITY] {
        assert!(!cost_in_range(cost), "{cost}");
    }
}

#[test]
fn integer_costs_target_a_power_of_two() {
    for cost in 1..=STAMP_COST_CAP {
        let mut expected = [0_u8; 32];
        let bit = 256 - usize::from(cost);
        expected[31 - bit / 8] = 1 << (bit % 8);
        assert_eq!(target_from_fp(cost * COST_FP), Some(Target::Bounded(expected)), "cost {cost}");
    }
}

#[test]
fn unexpanded_workblock_is_the_material() {
    assert_eq!(stamp_workblock(b"material", 0), b"material");
    assert!(stamp_workblock(&[], 0).is_empty());
}

#[test]
fn stamp_lengths_match_the_wire_sizes() {
    assert_eq!(StampLength::Network.bytes(), 14);
    assert_eq!(StampLength::Discovery.bytes(), crate::discovery::announce::STAMP_SIZE);
}

#[test]
fn chosen_products_match_pinned_python_values() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../test-support/fixtures/rns_1_6_2_stamps.json"))
            .expect("reference fixture");
    let products = fixture["products"].as_array().expect("products");
    assert!(products.len() >= 80, "{} product vectors", products.len());
    for case in products {
        let product: [u8; 32] = hex::decode(case["product"].as_str().expect("product"))
            .expect("product hex")
            .try_into()
            .expect("32-byte product");
        let cost = case["cost"].as_f64().expect("cost");
        let value = f64::from(value_fp(&product)) / f64::from(COST_FP);
        assert_eq!(Some(value), case["value"].as_f64(), "{}", case["product"]);
        assert_eq!(
            Some(u64::from(leading_zero_bits(&product))),
            case["value_legacy"].as_u64(),
            "{}",
            case["product"]
        );
        assert_eq!(
            Some(target_from_cost(cost).admits(&product)),
            case["valid"].as_bool(),
            "{}",
            case["product"]
        );
    }
}
