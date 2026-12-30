// Stamped link requests: the grind `Transport::link` runs for a destination whose link
// requests carry a stamped key, and `Transport::restart_link`. `include!`d into the same
// module as `link_open.rs`.

use super::link_stamp::{ground_link_key, link_request_cost, LinkGrindTurn};
use crate::stamp::StampedKey;

/// What a link request to one destination needs from the handler, read under one guard.
struct LinkRoute {
    next_hop_iface: Option<AddressHash>,
    hops: u8,
    broadcast: bool,
    remote_link_cost: Option<f64>,
    policy: StampPolicy,
}

impl LinkRoute {
    fn has_way_out(&self) -> bool {
        self.next_hop_iface.is_some() || self.broadcast
    }
}

/// Sets `timeout` on `link` and builds its request, signalling `mtu` when known.
fn build_link_request(link: &mut Link, (mtu, timeout): (Option<usize>, Duration)) -> Packet {
    link.set_establishment_timeout(timeout);
    match mtu {
        Some(mtu) => link.request_with_mtu(mtu),
        None => link.request(),
    }
}

impl Transport {
    async fn link_route(&self, destination: &AddressHash) -> LinkRoute {
        let handler = self.handler.lock().await;
        LinkRoute {
            next_hop_iface: handler.path_table.next_hop_iface(destination),
            hops: handler.path_table.hops_to(destination),
            broadcast: handler.config.broadcast,
            remote_link_cost: handler.remote_link_cost(destination),
            policy: handler.config.stamp_policy().clone(),
        }
    }

    /// The next hop MTU a request to `destination` signals and its establishment timeout.
    async fn link_request_params(
        &self,
        destination: &AddressHash,
        route: &LinkRoute,
    ) -> (Option<usize>, Duration) {
        let mtu = match route.next_hop_iface {
            Some(iface) => self.iface_manager.lock().await.mtu(&iface),
            None => None,
        };
        (mtu, self.establishment_timeout_for(destination, route.hops).await)
    }

    async fn open_out_link(&self, destination: &AddressHash) -> Option<Arc<Mutex<Link>>> {
        let link = self.handler.lock().await.out_links.get(destination).cloned()?;
        let open = link.lock().await.status() != LinkStatus::Closed;
        open.then_some(link)
    }

    /// The open link `out_links` holds for `destination` in place of `link`, as when
    /// [`Self::link`] opened a new one after `link` closed.
    async fn superseding_out_link(
        &self,
        destination: &AddressHash,
        link: &Arc<Mutex<Link>>,
    ) -> Option<Arc<Mutex<Link>>> {
        let current = self.open_out_link(destination).await?;
        (!Arc::ptr_eq(&current, link)).then_some(current)
    }

    /// The route to `destination` read again once a grind is claimed or has ended, as a
    /// path can go while a caller waits or grinds. `None` when there is no way out any
    /// more, after which the caller drops its slot unfinished so a waiting caller checks
    /// the path itself.
    async fn route_still_out(&self, destination: &AddressHash, what: &str) -> Option<LinkRoute> {
        let route = self.link_route(destination).await;
        if route.has_way_out() {
            return Some(route);
        }
        log::debug!(
            "tp({}): path to {destination} went and broadcast is off, {what} not sent",
            self.name
        );
        None
    }

    /// [`ground_link_key`] on this transport. Tests see the cost of every grind and can
    /// park a grind once it ends.
    async fn grind_link_key(
        &self,
        policy: &StampPolicy,
        destination: &AddressHash,
        material: Vec<u8>,
        cost: f64,
    ) -> Result<StampedKey, RnsError> {
        #[cfg(test)]
        self.link_grinds.probe.record(cost);
        let key = ground_link_key(policy, &self.cancel, destination, material, cost, &self.name).await;
        #[cfg(test)]
        self.link_grinds.probe.pass().await;
        key
    }

    /// Opens a link to `destination` whose request key is ground at `cost`, or returns
    /// the link of the grind another caller already runs for it. The Ed25519 key comes
    /// first and the X25519 key is ground over it (`RNS/Link.py:363-372`), with no lock
    /// held, and the establishment clock starts once the key is found. The route is read
    /// again after the claim and after the grind; a key ground at `cost` is kept when the
    /// destination announced another cost meanwhile.
    #[deny(clippy::await_holding_invalid_type)]
    async fn link_stamped(
        &self,
        destination: DestinationDesc,
        cost: f64,
    ) -> Result<Arc<Mutex<Link>>, RnsError> {
        let address = destination.address_hash;
        let slot = match self.link_grinds.claim_or_wait(address, &self.cancel).await {
            LinkGrindTurn::Owner(slot) => slot,
            LinkGrindTurn::Finished(Some(link)) => return Ok(link),
            LinkGrindTurn::Finished(None) | LinkGrindTurn::Cancelled => {
                return Err(RnsError::StampUnavailable)
            }
        };
        if let Some(link) = self.open_out_link(&address).await {
            slot.finish(Some(link.clone()));
            return Ok(link);
        }
        let Some(route) = self.route_still_out(&address, "link request").await else {
            return Err(RnsError::NoPath);
        };
        let signing_key = ed25519_dalek::SigningKey::generate(&mut OsRng);
        let material = [address.as_slice(), signing_key.verifying_key().as_bytes()].concat();
        let key = match self.grind_link_key(&route.policy, &address, material, cost).await {
            Ok(key) => key,
            Err(error) => {
                slot.finish(None);
                return Err(error);
            }
        };
        let Some(route) = self.route_still_out(&address, "link request").await else {
            return Err(RnsError::NoPath);
        };
        let identity = PrivateIdentity::new(key.secret().clone(), signing_key);
        let mut link = Link::new_with_identity(
            destination,
            self.link_out_event_tx.clone(),
            identity,
            Some(cost),
        );
        let packet =
            build_link_request(&mut link, self.link_request_params(&address, &route).await);
        log::debug!(
            "tp({}): create new stamped link {} at cost {cost} for destination {}",
            self.name,
            link.id(),
            destination
        );
        let link = Arc::new(Mutex::new(link));
        if let Some(open) = self.store_out_link(&address, &link).await {
            log::debug!("tp({}): open link to {destination} stored meanwhile, request not sent", self.name);
            slot.finish(Some(open.clone()));
            return Ok(open);
        }
        self.send_packet(packet).await;
        slot.finish(Some(link.clone()));
        Ok(link)
    }

    /// Starts outbound `link` over, as [`Link::restart`] does, and sends its new request.
    ///
    /// When the destination's link requests are stamped (see [`Self::link`]) a fresh key
    /// is ground for the request first, on the blocking pool with no lock held, over the
    /// link's unchanged Ed25519 key. The new request then has a new packet hash, where
    /// the key `Link::restart` keeps would repeat the last one, which Python transports
    /// drop as a duplicate (`RNS/Transport.py:1960-1970`). Otherwise the link gets a
    /// plain random key, as `Link::restart` gives an unstamped link.
    ///
    /// While the grind runs, [`Self::link`] for the destination waits for it and returns
    /// `link`; when the restart fails, a waiting `link` claims the destination and grinds
    /// its own key. The key is ground at the cost read when the call began, and kept when
    /// the destination announces another cost meanwhile. A link that becomes active
    /// during the grind is left as it is and the key is dropped. When another open link
    /// has taken `link`'s place for the destination, `link` is left untouched, nothing
    /// is sent for it, the other link is kept and this returns `Ok(())`.
    ///
    /// # Errors
    ///
    /// [`RnsError::InvalidArgument`] for a link this side accepted, and
    /// [`RnsError::NoPath`] as [`Self::link`] returns it, also when the path goes while
    /// the call waits or grinds. [`RnsError::StampUnavailable`] when the grind times out,
    /// fails or the transport stops first. On every error `link` is left as it was and
    /// nothing is sent.
    #[deny(clippy::await_holding_invalid_type)]
    pub async fn restart_link(&self, link: &Arc<Mutex<Link>>) -> Result<(), RnsError> {
        let (destination, material, link_id, status) = {
            let link = link.lock().await;
            if !link.is_initiator() {
                return Err(RnsError::InvalidArgument);
            }
            (link.destination().address_hash, link.stamp_material(), *link.id(), link.status())
        };
        let route = self.link_route(&destination).await;
        if !route.has_way_out() {
            log::debug!(
                "tp({}): no path to {destination} and broadcast is off, link {link_id} not restarted",
                self.name
            );
            return Err(RnsError::NoPath);
        }
        let cost = link_request_cost(route.remote_link_cost, &route.policy);
        let slot = loop {
            match self.link_grinds.claim_or_wait(destination, &self.cancel).await {
                LinkGrindTurn::Owner(slot) => break slot,
                LinkGrindTurn::Finished(_) => {}
                LinkGrindTurn::Cancelled => return Err(RnsError::StampUnavailable),
            }
        };
        if let Some(newer) = self.superseding_out_link(&destination, link).await {
            log::debug!(
                "tp({}): link {link_id} to {destination} was replaced, not restarted",
                self.name
            );
            slot.finish(Some(newer));
            return Ok(());
        }
        let Some(route) = self.route_still_out(&destination, "restarted link request").await
        else {
            return Err(RnsError::NoPath);
        };
        let key = match cost {
            Some(cost) => Some((
                self.grind_link_key(&route.policy, &destination, material, cost).await?,
                cost,
            )),
            None => None,
        };
        let Some(route) = self.route_still_out(&destination, "restarted link request").await
        else {
            return Err(RnsError::NoPath);
        };
        if let Some(newer) = self.store_out_link(&destination, link).await {
            log::debug!(
                "tp({}): link {link_id} to {destination} was replaced while its new key was ground, not restarted",
                self.name
            );
            slot.finish(Some(newer));
            return Ok(());
        }
        let params = self.link_request_params(&destination, &route).await;
        let packet = {
            let mut link = link.lock().await;
            let activated = status != LinkStatus::Active
                && link.status() == LinkStatus::Active
                && *link.id() == link_id;
            if activated {
                None
            } else {
                match key {
                    Some((key, cost)) => link.set_ephemeral_secret(key.secret().clone(), cost),
                    None => link.clear_stamp_cost(),
                }
                link.restart();
                Some(build_link_request(&mut link, params))
            }
        };
        let Some(packet) = packet else {
            log::debug!(
                "tp({}): link {link_id} to {destination} activated while its new key was ground, not restarted",
                self.name
            );
            slot.finish(Some(link.clone()));
            return Ok(());
        };
        self.send_packet(packet).await;
        slot.finish(Some(link.clone()));
        Ok(())
    }

    /// Stores `link` as the out link for `destination` unless another open link holds
    /// the entry, which is returned instead. The handler guard is not held across the
    /// await on the entry's lock, so the entry is replaced only if it is still the one
    /// checked, and an open link another call stores meanwhile is never overwritten.
    async fn store_out_link(
        &self,
        destination: &AddressHash,
        link: &Arc<Mutex<Link>>,
    ) -> Option<Arc<Mutex<Link>>> {
        loop {
            let seen = self.handler.lock().await.out_links.get(destination).cloned();
            if let Some(current) = &seen {
                if !Arc::ptr_eq(current, link)
                    && current.lock().await.status() != LinkStatus::Closed
                {
                    return Some(current.clone());
                }
            }
            let mut handler = self.handler.lock().await;
            let unchanged = match (handler.out_links.get(destination), &seen) {
                (Some(now), Some(seen)) => Arc::ptr_eq(now, seen),
                (None, None) => true,
                _ => false,
            };
            if unchanged {
                handler.out_links.insert(*destination, link.clone());
                return None;
            }
        }
    }
}
