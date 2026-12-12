use super::*;

#[test]
fn options_default_to_python_value_any_source_and_the_transport_root() {
    let options = DiscoveryClientOptions::default();
    assert_eq!(options.required_value(), 16.0);
    assert_eq!(options.required_value(), DEFAULT_STAMP_VALUE);
    assert!(options.sources().is_empty());
    assert_eq!(options.storage_path(), None);
}

#[test]
fn zero_and_non_finite_required_values_fall_back_to_the_default() {
    for value in [0.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            DiscoveryClientOptions::default().with_required_value(value).required_value(),
            DEFAULT_STAMP_VALUE,
            "{value}"
        );
    }
    for value in [8.5, 17.25, -1.0] {
        assert_eq!(
            DiscoveryClientOptions::default().with_required_value(value).required_value(),
            value
        );
    }
}

#[test]
fn sources_become_lowercase_hex_network_ids() {
    let source = AddressHash::new([0xab; 16]);
    let other = AddressHash::new([0x01; 16]);
    let options = DiscoveryClientOptions::default()
        .with_sources([source, other])
        .with_storage_path("/var/lib/reticulum");
    assert_eq!(options.sources(), [source, other]);
    assert_eq!(options.storage_path(), Some(Path::new("/var/lib/reticulum")));

    let temp = tempfile::tempdir().expect("tempdir");
    let settings = WorkerSettings::new(&options, InterfaceDiscoveryStore::new(temp.path()));
    assert_eq!(settings.allowed_network_ids, ["ab".repeat(16), "01".repeat(16)]);
    assert_eq!(settings.required_value, DEFAULT_STAMP_VALUE);
    assert_eq!(
        settings.name_hash.as_slice(),
        DestinationName::new("rnstransport", "discovery.interface").as_name_hash_slice()
    );
}
