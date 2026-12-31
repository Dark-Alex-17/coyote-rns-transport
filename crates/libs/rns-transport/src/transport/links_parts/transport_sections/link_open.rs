// Kept separate from `close_channel.rs` so that section stays below the
// repository's 500-line limit. `include!`d into the same module.

impl Transport {
    /// Opens an outbound link to `destination`, reusing an existing open
    /// out-link when there is one. Calls for the same destination made at
    /// the same time share one link: a call that finds an open link stored
    /// while it built its request returns that link and drops its own
    /// request unsent.
    ///
    /// Fails with [`RnsError::NoPath`] when the path table has no next hop
    /// for the destination and this transport does not broadcast: the request
    /// would be dropped as `DroppedNoRoute` on the way out, and the caller
    /// would previously only learn that when the pending link outlived the
    /// establishment timeout `establishment_timeout_for` sizes from
    /// the path: with no path entry `hops_to` reports `PATHFINDER_M`, so that
    /// wait ran to minutes. `NoPath` sends nothing, no link request and no
    /// path request; a caller that wants to discover the destination first
    /// calls [`Self::request_path`] and [`Self::await_path`], then `link`.
    /// With `broadcast` on the request is sent on every outgoing interface,
    /// as `RNS/Transport.py:1443` does for a destination without a path
    /// entry.
    ///
    /// Under a stamp policy that emits, the request's X25519 key is ground as
    /// a stamp at the cost the destination announced, else the policy's
    /// default link cost, clamped to
    /// [`LINK_COST_CAP`](crate::stamp::LINK_COST_CAP) (`RNS/Link.py:319-325`, `:363-372`);
    /// a cost of 0 sends a plain key. The grind runs on the blocking pool
    /// with no lock held before anything is sent, and calls for the same
    /// destination made while it runs wait for it and share its outcome:
    /// the same link, or [`RnsError::StampUnavailable`] when the grind runs
    /// past the policy's link stamp timeout, fails or the transport stops,
    /// in which case no request is sent and no link is kept. Waiting calls
    /// get that error without grinding again, so they fail at the same
    /// timeout. A call waiting behind a [`Self::restart_link`] that failed
    /// grinds its own key instead. The path is checked again once the call's
    /// turn comes and once its key is found, and `NoPath` is returned with
    /// nothing sent if it went. Re-request a stamped link with
    /// [`Self::restart_link`].
    #[deny(clippy::await_holding_invalid_type)]
    pub async fn link(&self, destination: DestinationDesc) -> Result<Arc<Mutex<Link>>, RnsError> {
        let link = self.handler.lock().await.out_links.get(&destination.address_hash).cloned();

        if let Some(link) = link {
            let status = link.lock().await.status();
            log::debug!(
                "[tp-diag] reuse_out_link destination={} status={:?}",
                destination.address_hash,
                status
            );
            if status != LinkStatus::Closed {
                return Ok(link);
            } else {
                log::warn!("tp({}): link was closed", self.name);
            }
        }

        let route = self.link_route(&destination.address_hash).await;
        if !route.has_way_out() {
            log::debug!(
                "tp({}): no path to {} and broadcast is off, link request not sent",
                self.name,
                destination.address_hash
            );
            return Err(RnsError::NoPath);
        }
        if let Some(cost) = link_request_cost(route.remote_link_cost, &route.policy) {
            return self.link_stamped(destination, cost).await;
        }

        let mut link = Link::new(destination, self.link_out_event_tx.clone());
        let packet = build_link_request(
            &mut link,
            self.link_request_params(&destination.address_hash, &route).await,
        );

        log::debug!(
            "tp({}): create new link {} for destination {}",
            self.name,
            link.id(),
            destination
        );
        log::debug!(
            "[tp-diag] create_out_link destination={} link_id={}",
            destination.address_hash,
            link.id()
        );

        let link = Arc::new(Mutex::new(link));

        if let Some(open) = self.store_out_link(&destination.address_hash, &link).await {
            log::debug!(
                "tp({}): open link to {} stored meanwhile, request not sent",
                self.name,
                destination
            );
            return Ok(open);
        }

        self.send_packet(packet).await;

        Ok(link)
    }
}
