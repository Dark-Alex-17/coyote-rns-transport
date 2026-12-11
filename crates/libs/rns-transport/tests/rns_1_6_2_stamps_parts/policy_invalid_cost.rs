//! `StampPolicyError::InvalidCost`, seen from outside the crate: each of the four
//! validated cost setters refuses NaN, infinite, negative and above-`STAMP_COST_CAP`
//! input with an error naming its own `StampCostSetting` and the value it was given,
//! accepts the bounds, and a chained builder reports the first setter that failed. The
//! rendered messages are pinned exactly by `src/stamp_parts/policy_tests.rs`.

use rns_transport::stamp::{StampCostSetting, StampPolicy, StampPolicyError};

type Setter = fn(StampPolicy, f64) -> Result<StampPolicy, StampPolicyError>;

const SETTERS: [(&str, Setter, StampCostSetting); 4] = [
    (
        "with_destination_cost",
        StampPolicy::with_destination_cost,
        StampCostSetting::DestinationCost,
    ),
    ("with_pr_cost", StampPolicy::with_pr_cost, StampCostSetting::PathRequestCost),
    (
        "with_destination_value",
        StampPolicy::with_destination_value,
        StampCostSetting::DestinationValue,
    ),
    ("with_pr_value", StampPolicy::with_pr_value, StampCostSetting::PathRequestValue),
];

const BAD: [f64; 6] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 100.5, 1e9];

#[test]
fn every_setter_names_its_own_setting_and_value_for_every_rejected_input() {
    for (name, setter, expected) in SETTERS {
        for bad in BAD {
            let error = setter(StampPolicy::python_1_6_2(), bad)
                .expect_err(&format!("{name}({bad}) should be refused"));
            let StampPolicyError::InvalidCost { setting, value, .. } = error else {
                panic!("{name}({bad}): expected InvalidCost, got {error:?}");
            };
            assert_eq!(setting, expected, "{name}({bad}) named the wrong setting");
            if bad.is_nan() {
                assert!(value.is_nan(), "{name}(NaN) reported {value}");
            } else {
                assert_eq!(value, bad, "{name}({bad}) reported another value");
            }
        }
    }
}

#[test]
fn the_cap_and_zero_are_accepted_by_every_setter() {
    for (name, setter, _) in SETTERS {
        for good in [0.0, 1.0, 99.9, 100.0] {
            setter(StampPolicy::python_1_6_2(), good)
                .unwrap_or_else(|error| panic!("{name}({good}) should be accepted: {error}"));
        }
    }
}

#[test]
fn a_chain_reports_the_first_setter_that_failed() {
    let error = StampPolicy::python_1_6_2()
        .with_destination_cost(8.0)
        .and_then(|policy| policy.with_pr_value(f64::INFINITY))
        .and_then(|policy| policy.with_destination_value(-3.0))
        .expect_err("the chain carries a bad pr value");
    let StampPolicyError::InvalidCost { setting, .. } = error else {
        panic!("expected InvalidCost, got {error:?}");
    };
    assert_eq!(setting, StampCostSetting::PathRequestValue);
}
