//! The stamp policy default, seen from outside the crate: without the
//! `test-harness-legacy-stamps` feature every default path yields the RNS 1.6.2
//! settings (`RNS/Transport.py:192-206` @1.6.2); with it, as in a `cargo test
//! --workspace` run that unifies a dependent's dev feature, every default path yields
//! `disabled()`.

use rns_transport::identity::PrivateIdentity;
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::StampPolicy;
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
