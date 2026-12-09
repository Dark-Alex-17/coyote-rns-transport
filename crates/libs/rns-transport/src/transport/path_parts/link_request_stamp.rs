/// Whether `destination` takes the link request in `packet` under the stamp policy. A
/// policy that enforces link request stamps requires the request's X25519 key to be a
/// stamp at the destination's link cost over `destination hash || Ed25519 key`; a
/// refused request is dropped with a debug log and gets no proof, as
/// `Link.validate_request` refuses it (`RNS/Link.py:189-198`, `:234-236`). Requests too
/// short to carry both keys are left to `Link::new_from_request`, which refuses them.
fn link_request_stamp_admits(
    handler: &TransportHandler,
    destination: &SingleInputDestination,
    packet: &Packet,
) -> bool {
    use crate::identity::PUBLIC_KEY_LENGTH;
    use crate::stamp::{stamp_valid, stamp_value};

    let data = packet.data.as_slice();
    if !handler.config.stamp_policy().enforces_link_requests()
        || data.len() < PUBLIC_KEY_LENGTH * 2
    {
        return true;
    }
    let key = &data[..PUBLIC_KEY_LENGTH];
    let material = [
        destination.desc.address_hash.as_slice(),
        &data[PUBLIC_KEY_LENGTH..PUBLIC_KEY_LENGTH * 2],
    ]
    .concat();
    let cost = destination.link_cost();
    if stamp_valid(key, cost, &material) {
        return true;
    }
    log::debug!(
        "tp({}): link request {} to dst={} dropped, its stamp value {} is below the link cost {cost}",
        handler.config.name,
        LinkId::from(packet),
        destination.desc.address_hash.short(),
        stamp_value(&material, key)
    );
    false
}
