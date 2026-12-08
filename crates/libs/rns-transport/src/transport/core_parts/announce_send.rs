impl Transport {
    /// Sends an announce for `destination` as [`Self::try_send_announce`] does, logging a
    /// failure instead of returning it: a missing stamp at debug, anything else at warn.
    #[deny(clippy::await_holding_invalid_type)]
    pub async fn send_announce(
        &self,
        destination: &Arc<Mutex<SingleInputDestination>>,
        app_data: Option<&[u8]>,
    ) {
        let Err(error) = self.try_send_announce(destination, app_data).await else {
            return;
        };
        let address = destination.lock().await.desc.address_hash;
        match error {
            RnsError::StampUnavailable => log::debug!(
                "[tp] announce not sent dst={} error={:?}",
                address.short(),
                RnsError::StampUnavailable
            ),
            error => log::warn!(
                "[tp] announce not sent dst={} error={:?}",
                address.short(),
                error
            ),
        }
    }

    /// Builds and sends an announce for `destination`, returning the failure instead of
    /// logging it. `Ok(())` means the announce was handed to the transport, possibly
    /// deferred, not that an interface accepted it.
    ///
    /// When the transport's [`StampPolicy::emits`], the destination's stamping is turned on
    /// and its target value raised to the policy's, and an announce without a stamp waits
    /// for the transport to grind one, off the async workers and one grind at a time.
    /// Dropping the future does not cancel that: the stamp is still set on the destination
    /// and the announce still sent. The destination need not be registered.
    ///
    /// An announce built in the same second as the destination's last announce or path
    /// response is deferred by 2.5 s and returns `Ok(())`; a deferred announce that later
    /// fails is logged (`RNS/Destination.py:299-311`).
    ///
    /// # Errors
    ///
    /// [`RnsError::AnnounceThrottled`] while an announce of the destination is already
    /// deferred; [`RnsError::StampUnavailable`] when the grind failed or the transport
    /// stopped first; [`RnsError::AnnounceTooLarge`] when the packet would not fit.
    #[deny(clippy::await_holding_invalid_type)]
    pub async fn try_send_announce(
        &self,
        destination: &Arc<Mutex<SingleInputDestination>>,
        app_data: Option<&[u8]>,
    ) -> Result<(), RnsError> {
        self.announce_emitter.announce(destination, app_data).await
    }
}
