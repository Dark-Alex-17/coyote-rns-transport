impl Transport {
    /// Sends an announce for `destination` as [`Self::try_send_announce`] does, logging a
    /// failure instead of returning it: a missing stamp at debug, anything else at warn.
    /// Of several announces waiting on one grind only the latest is sent.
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
                "tp({}): announce not sent dst={} error={:?}",
                self.name,
                address.short(),
                RnsError::StampUnavailable
            ),
            error => log::warn!(
                "tp({}): announce not sent dst={} error={:?}",
                self.name,
                address.short(),
                error
            ),
        }
    }
}
