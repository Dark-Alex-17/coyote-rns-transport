// The announce app data a destination registers is stored as given and measured
// against the announce size budget only when an announce is built from it.

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn oversized_registered_app_data_is_kept_and_refused_at_announce_time() {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let transport = Transport::new(TransportConfig::new("app-data-budget", &identity, false));
    let destination =
        transport.add_destination(identity, DestinationName::new("app", "budget")).await;
    let address = destination.lock().await.desc.address_hash;
    let oversized = vec![0u8; UNBUILDABLE_APP_DATA_LEN];

    transport.set_destination_announce_app_data(&destination, Some(oversized.clone())).await;
    let stored =
        transport.get_handler().lock().await.single_in_destination_app_data.get(&address).cloned();
    assert_eq!(stored, Some(oversized), "the app data is stored as given");

    let sent = super::links::announce_destination_as_path_response(
        &transport.announce_emitter,
        &destination,
    )
    .await;
    assert!(matches!(sent, Err(RnsError::AnnounceTooLarge { .. })), "{sent:?}");

    transport.set_destination_announce_app_data(&destination, Some(b"small".to_vec())).await;
    let sent = super::links::announce_destination_as_path_response(
        &transport.announce_emitter,
        &destination,
    )
    .await;
    assert!(sent.is_ok(), "{sent:?}");
}
