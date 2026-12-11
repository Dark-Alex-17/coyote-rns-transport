//! The stamp policy default, seen from outside the crate: without the
//! `test-harness-legacy-stamps` feature every default path yields the RNS 1.6.2
//! settings (`RNS/Transport.py:192-206` @1.6.2); with it, as in a `cargo test
//! --workspace` run that unifies a dependent's dev feature, every default path yields
//! `disabled()`.

use rns_transport::identity::PrivateIdentity;
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::{StampCostSetting, StampPolicy, StampPolicyError};
use rns_transport::transport::TransportConfig;

#[test]
fn policy_default_follows_the_legacy_feature() {
    let expected = if cfg!(feature = "test-harness-legacy-stamps") {
        StampPolicy::disabled()
    } else {
        StampPolicy::python_1_6_2()
    };
    assert_eq!(StampPolicy::default(), expected);
    assert_eq!(TransportConfig::default().stamp_policy(), &expected);
    let identity = PrivateIdentity::new_from_rand(OsRng);
    assert_eq!(TransportConfig::new("default", &identity, false).stamp_policy(), &expected);
}

#[test]
fn a_rejected_cost_names_its_setting_outside_the_crate() {
    let error = StampPolicy::python_1_6_2().with_pr_value(-1.0).expect_err("-1 is below 0");
    let StampPolicyError::InvalidCost { setting, value, .. } = error else {
        panic!("expected InvalidCost, got {error:?}");
    };
    assert_eq!(setting, StampCostSetting::PathRequestValue);
    assert_eq!(value, -1.0);
}
