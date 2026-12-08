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
    /// off the async workers. Raising the target value drops a stamp the caller set below
    /// the policy's value; at the default policy value of 25, the floor, nothing is
    /// dropped. Under a policy that does not emit nothing is ground.
    ///
    /// The grind ends when a stamp is set, when the transport stops or is dropped, or
    /// without a stamp when the grind fails, its task fails, it returns a stamp of the
    /// wrong length, or the stamp no longer reaches a target value changed meanwhile. A
    /// grind that ends without a stamp is not retried: the destination announces nothing
    /// until a later `send_announce`, `try_send_announce` or shared-instance announce
    /// starts a new one. Deregistering the destination does not cancel the grind.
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
