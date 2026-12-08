impl Transport {
    /// Registers a new destination for `identity` and `name`, as
    /// [`Self::register_destination`] does.
    pub async fn add_destination(
        &self,
        identity: PrivateIdentity,
        name: DestinationName,
    ) -> Arc<Mutex<SingleInputDestination>> {
        let destination = SingleInputDestination::new(identity, name);
        self.register_destination(destination).await
    }

    /// Registers `destination` as an input destination. When the transport's
    /// [`StampPolicy::emits`], its stamping is turned on, its target value raised to the
    /// policy's, and a missing stamp is ground in the background, one grind at a time and
    /// off the async workers, until it is found or the transport stops. Deregistering the
    /// destination does not cancel that grind.
    pub async fn register_destination(
        &self,
        mut destination: SingleInputDestination,
    ) -> Arc<Mutex<SingleInputDestination>> {
        let address_hash = destination.desc.address_hash;

        log::debug!("tp({}): add destination {}", self.name, address_hash);

        let needs_stamp = self.announce_emitter.prepare(&mut destination);
        let destination = Arc::new(Mutex::new(destination));

        let connected_to_shared_instance = {
            let mut handler = self.handler.lock().await;
            handler.single_in_destinations.insert(address_hash, destination.clone());
            handler.config.connected_to_shared_instance
        };
        if needs_stamp {
            self.announce_emitter.start_grind(&destination, address_hash);
        }
        if connected_to_shared_instance {
            self.spawn_shared_instance_registration_announce(destination.clone(), address_hash);
        }

        destination
    }
}
