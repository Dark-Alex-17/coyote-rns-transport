// The initiator's link request stamp: the X25519 key of the request is itself the stamp
// (`RNS/Link.py:363-372`). `include!`d into the same module.

/// The stamp state of an outbound link whose request key was ground as a stamp.
#[derive(Default)]
struct LinkStampState {
    /// The cost the request key was ground at; `None` for a link that sends a plain key.
    cost: Option<f64>,
    /// A key ground for the next re-request, taken by the next `refresh_local_identity`.
    fresh_secret: Option<StaticSecret>,
}

impl Link {
    /// An outbound link whose request carries `identity`'s X25519 and Ed25519 keys, for
    /// a request key ground as a stamp at `stamp_cost` over
    /// `destination hash || Ed25519 public key` (`RNS/Link.py:363-372`). `stamp_cost` is
    /// `None` for keys that are not a stamp, which makes this [`Self::new`] with the
    /// given keys, as does a cost that is not finite or not above 0. The cost is
    /// trusted: nothing checks that the X25519 key is a stamp at it.
    ///
    /// A link with a stamp cost keeps its key when [`Self::restart`] or a re-request
    /// starts it over, and logs a warning: a new random key would not be a stamp, and the
    /// repeated request is byte-identical, so a Python transport may drop it as a
    /// duplicate packet (`RNS/Transport.py:1960-1970`). Re-request it with
    /// [`Transport::restart_link`](crate::transport::Transport::restart_link), which
    /// grinds a fresh key.
    pub fn new_with_identity(
        destination: DestinationDesc,
        event_tx: tokio::sync::broadcast::Sender<LinkEventData>,
        identity: PrivateIdentity,
        stamp_cost: Option<f64>,
    ) -> Self {
        let mut link = Self::new(destination, event_tx);
        link.priv_identity = identity;
        link.stamp.cost = stamp_cost.filter(|cost| cost.is_finite() && *cost > 0.0);
        link
    }

    /// The cost this link's request key was ground at, `None` when its key is not a
    /// stamp.
    pub fn stamp_cost(&self) -> Option<f64> {
        self.stamp.cost
    }

    /// Installs a key ground at `stamp_cost` for the next restart or re-request to send.
    pub(crate) fn set_ephemeral_secret(&mut self, secret: StaticSecret, stamp_cost: f64) {
        self.stamp.fresh_secret = Some(secret);
        self.stamp.cost = Some(stamp_cost);
    }

    /// Makes the next restart or re-request send a plain random key.
    pub(crate) fn clear_stamp_cost(&mut self) {
        self.stamp = LinkStampState::default();
    }

    #[cfg(test)]
    pub(crate) fn has_fresh_secret_for_test(&self) -> bool {
        self.stamp.fresh_secret.is_some()
    }

    pub(crate) fn is_initiator(&self) -> bool {
        self.is_initiator
    }

    /// `destination hash || Ed25519 public key`, the material the request key is ground
    /// over (`RNS/Link.py:366`).
    pub(crate) fn stamp_material(&self) -> Vec<u8> {
        [
            self.destination.address_hash.as_slice(),
            self.priv_identity.as_identity().verifying_key.as_bytes(),
        ]
        .concat()
    }

    fn refresh_local_identity(&mut self) {
        let secret = match (self.stamp.fresh_secret.take(), self.stamp.cost) {
            (Some(fresh), _) => fresh,
            (None, Some(cost)) => {
                log::warn!(
                    "link({}): stamped link (cost {cost}) started over without a fresh stamped key, the ground key is kept and the repeated request may be dropped as a duplicate; use Transport::restart_link",
                    self.id
                );
                return;
            }
            (None, None) => StaticSecret::random_from_rng(OsRng),
        };
        self.priv_identity = PrivateIdentity::new(secret, self.priv_identity.sign_key().clone());
    }
}
