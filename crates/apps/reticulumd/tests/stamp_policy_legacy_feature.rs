//! `reticulumd` enables rns-transport's `test-harness-legacy-stamps` feature from its
//! `[dev-dependencies]`, so its tests see the feature's branch of the stamp policy
//! default: no stamps emitted or required by a transport that sets no policy.

use rns_transport::identity::PrivateIdentity;
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::TransportConfig;

#[test]
fn legacy_stamp_feature_makes_the_default_policy_disabled() {
    let disabled = StampPolicy::disabled();
    assert_eq!(StampPolicy::default(), disabled);
    assert_eq!(TransportConfig::default().stamp_policy(), &disabled);
    let identity = PrivateIdentity::new_from_rand(OsRng);
    assert_eq!(TransportConfig::new("legacy-default", &identity, false).stamp_policy(), &disabled);
}
