async fn send_local_path_response<'a>(
    destination: &Arc<Mutex<SingleInputDestination>>,
    app_data: Option<&[u8]>,
    tag: &[u8],
    handler: &MutexGuard<'a, TransportHandler>,
    iface: AddressHash,
) {
    let response = {
        let mut destination = destination.lock().await;
        match destination.path_response_with_tag(OsRng, app_data, Some(tag)) {
            Ok(response) => response,
            // A request that arrives while the destination's stamp still grinds is left
            // unanswered rather than held for the grind, so this case is expected and can
            // repeat at the requesters' rate. Python queues the response for its stamp
            // (`RNS/Transport.py:1530-1531`).
            Err(RnsError::StampUnavailable) => {
                log::debug!(
                    "tp({}): path response not sent: packet build failed dst={} error={:?}",
                    handler.config.name,
                    destination.desc.address_hash.short(),
                    RnsError::StampUnavailable
                );
                return;
            }
            Err(error) => {
                log::warn!(
                    "tp({}): path response not sent: packet build failed dst={} error={:?}",
                    handler.config.name,
                    destination.desc.address_hash.short(),
                    error
                );
                return;
            }
        }
    };

    handler.send(TxMessage { tx_type: TxMessageType::Direct(iface), packet: response }).await;

    log::trace!("tp({}): send direct path response over {}", handler.config.name, iface);
}
