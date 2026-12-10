use super::gate::{effective_maximum, endpoint_rejection, unique_name};
use super::*;
use crate::discovery::DiscoveryStatus;

fn reachable_on(endpoint: &str) -> DiscoveredInterface {
    DiscoveredInterface {
        discovery_hash: vec![1; 32],
        interface_type: "BackboneInterface".to_string(),
        transport: true,
        impl_name: Some("RNS".to_string()),
        version: Some("1.6.2".to_string()),
        name: "backbone".to_string(),
        received: 1.0,
        stamp: vec![2; 32],
        value: 16.0,
        transport_id: "11".repeat(16),
        network_id: "22".repeat(16),
        dst_cost: None,
        pr_cost: None,
        hops: 1,
        latitude: None,
        longitude: None,
        height: None,
        operator_lxmf_address: None,
        reachable_on: Some(endpoint.to_string()),
        port: Some(4242),
        ifac_netname: None,
        ifac_netkey: None,
        config_entry: None,
        discovered: 1.0,
        last_heard: 1.0,
        heard_count: 0,
        status: DiscoveryStatus::Available,
        status_code: 1000,
    }
}

#[test]
fn the_default_timing_is_pythons_monitor_interval_and_detach_threshold() {
    let timing = AutoconnectTiming::default();
    assert_eq!(timing.monitor_interval(), Duration::from_secs(5));
    assert_eq!(timing.detach_after, Duration::from_secs(12));
}

#[test]
fn an_interface_is_detached_once_offline_for_twelve_seconds_as_in_python() {
    let detach_after = millis(AutoconnectTiming::default().detach_after);
    let mut lifecycle = InterfaceDiscoveryLifecycle::default();
    lifecycle.monitor_interface("backbone");
    let spawned = Spawned {
        address: AddressHash::new([1; 16]),
        endpoint_hash: [2; 32],
        host: "localhost".to_string(),
        port: 29162,
        network_id: "00".to_string(),
        down_since: None,
    };
    let mut states = [runtime_state("backbone", &spawned, false)];

    let plan = lifecycle.monitor_at(1_000, &mut states, 2, detach_after);
    assert_eq!(plan.marked_down, ["backbone"]);
    assert_eq!(states[0].down_since, Some(1_000));
    let plan = lifecycle.monitor_at(1_000 + 11_999, &mut states, 2, detach_after);
    assert!(plan.detach.is_empty());
    let plan = lifecycle.monitor_at(1_000 + 12_000, &mut states, 2, detach_after);
    assert_eq!(plan.detach, ["backbone"]);

    states[0].online = true;
    let plan = lifecycle.monitor_at(1_000 + 60_000, &mut states, 2, detach_after);
    assert_eq!(plan.recovered, ["backbone"]);
    assert!(plan.detach.is_empty());
}

#[test]
fn the_maximum_is_capped_at_twelve_unless_caps_are_disabled() {
    for (requested, expected) in [(1, 1), (6, 6), (7, 7), (12, 12), (13, 12), (40, 12)] {
        assert_eq!(effective_maximum("caps", requested, false), expected, "{requested}");
    }
    assert_eq!(effective_maximum("caps", 40, true), 40);
}

#[test]
fn a_taken_name_gets_the_first_free_numbered_suffix() {
    let mut taken = HashSet::new();
    assert_eq!(unique_name("backbone", &taken), "backbone");
    taken.insert("backbone".to_string());
    assert_eq!(unique_name("backbone", &taken), "backbone (2)");
    taken.insert("backbone (2)".to_string());
    assert_eq!(unique_name("backbone", &taken), "backbone (3)");
}

#[test]
fn yggdrasil_onion_and_invalid_ip_endpoints_are_never_dialled() {
    for (endpoint, reason) in [
        ("200::1", "a Yggdrasil address"),
        ("3ff:1234::1", "a Yggdrasil address"),
        ("abcdefghijklmnop.onion", "an onion address"),
        ("ABCDEFGHIJKLMNOP.ONION", "an onion address"),
        ("127.0.0.1", "an invalid IP address"),
        ("0.0.0.0", "an invalid IP address"),
    ] {
        assert_eq!(endpoint_rejection(&reachable_on(endpoint)), Some(reason), "{endpoint}");
    }
    for endpoint in ["localhost", "::1", "127.0.0.2", "400::1", "relay.example", "192.0.2.7"] {
        assert_eq!(endpoint_rejection(&reachable_on(endpoint)), None, "{endpoint}");
    }
}
