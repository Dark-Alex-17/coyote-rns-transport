async fn local_path_request_answer(
    configure: impl FnOnce(&mut SingleInputDestination),
    app_data: Option<Vec<u8>>,
) -> Option<TxMessage> {
    let local_identity = PrivateIdentity::new_from_rand(OsRng);
    let transport = Transport::new(TransportConfig::new("test", &local_identity, true));
    let local_destination = transport
        .add_destination(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("lxmf", "delivery"),
        )
        .await;
    configure(&mut *local_destination.lock().await);
    transport.set_destination_announce_app_data(&local_destination, app_data).await;
    let destination = local_destination.lock().await.desc.address_hash;

    let mut iface_channel = transport.iface_manager().lock().await.new_channel(16);
    let iface = *iface_channel.address();
    let mut sender = super::path_requests::PathRequests::new(
        "",
        AddressHash::new_from_rand(OsRng),
        true,
        16,
        16,
        30,
    );
    let request = sender.generate(&destination, Some(vec![0x5a; crate::hash::ADDRESS_HASH_SIZE]), None);

    {
        let handler = transport.get_handler();
        let mut guard = handler.lock().await;
        handle_path_request(&request, &mut guard, iface).await;
    }
    timeout(Duration::from_millis(200), iface_channel.tx_channel.recv()).await.ok().flatten()
}

#[tokio::test]
async fn path_request_for_a_stampless_emitting_destination_sends_nothing() {
    let answer =
        local_path_request_answer(|destination| destination.set_emit_stamp(true), None).await;

    assert!(answer.is_none());
}

#[tokio::test]
async fn path_request_with_oversize_announce_app_data_sends_nothing() {
    let answer = local_path_request_answer(|_| {}, Some(vec![0x41; 318])).await;

    assert!(answer.is_none());
}

#[tokio::test]
async fn path_request_with_the_largest_announce_app_data_is_answered() {
    let answer = local_path_request_answer(|_| {}, Some(vec![0x41; 317])).await;

    let message = answer.expect("a local path response");
    assert_eq!(message.packet.context, PacketContext::PathResponse);
}
