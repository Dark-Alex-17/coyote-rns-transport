/// Packs `advertisement` to fit one link packet of `link_mdu` bytes. One too
/// large goes without its hashmap, which the receiver then asks for with a
/// `0xFE` request (`RNS/Resource.py:1375-1379`).
fn pack_advertisement_within(
    advertisement: &ResourceAdvertisement,
    link_mdu: usize,
) -> Result<Vec<u8>, RnsError> {
    let packed = advertisement.pack()?;
    if packed.len() <= link_mdu {
        return Ok(packed);
    }
    log::debug!(
        "resource outbound: deferring initial HMU hash={} size={} mdu={link_mdu}",
        advertisement.hash,
        packed.len()
    );
    let deferred = ResourceAdvertisement { hashmap: Vec::new(), ..advertisement.clone() };
    let packed = deferred.pack()?;
    if packed.len() > link_mdu {
        log::debug!(
            "resource outbound: advertisement exceeds link MDU without its hashmap hash={} size={} mdu={link_mdu}",
            advertisement.hash,
            packed.len()
        );
        return Err(RnsError::InvalidArgument);
    }
    Ok(packed)
}

fn build_advertisement_packet(
    link: &Link,
    advertisement: &ResourceAdvertisement,
    link_mdu: usize,
) -> Result<Packet, RnsError> {
    build_link_packet(
        link,
        PacketType::Data,
        PacketContext::ResourceAdvrtisement,
        &pack_advertisement_within(advertisement, link_mdu)?,
    )
}

impl ResourceSender {
    /// Sets or clears the application flag and rebuilds the advertisement
    /// packet to carry it. Left unchanged when the rebuild fails.
    fn set_app_flag(&mut self, link: &Link, on: bool) -> Result<(), RnsError> {
        let mut advertisement = self.advertisement.clone();
        if on {
            advertisement.flags |= FLAG_APP;
        } else {
            advertisement.flags &= !FLAG_APP;
        }
        self.advertisement_packet = build_advertisement_packet(link, &advertisement, self.link_mdu)?;
        self.advertisement = advertisement;
        Ok(())
    }
}
