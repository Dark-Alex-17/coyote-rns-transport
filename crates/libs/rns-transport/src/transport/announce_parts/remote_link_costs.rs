use super::*;

/// The one retention rule for remembered link costs: a cost is kept while its
/// destination has a path or a registered output destination.
fn has_path_or_output_destination(
    path_table: &PathTable,
    outputs: &HashMap<AddressHash, Arc<Mutex<SingleOutputDestination>>>,
    destination: &AddressHash,
) -> bool {
    path_table.get(destination).is_some() || outputs.contains_key(destination)
}

impl TransportHandler {
    /// Records the link request stamp cost from a destination's latest accepted
    /// announce, or forgets it when that announce carried no valid stamp, as Python's
    /// `Identity.remember` overwrites it (`RNS/Identity.py:109-124`). Kept in memory
    /// only, where Python persists it with the known destinations.
    pub(in crate::transport) fn record_remote_link_cost(
        &mut self,
        destination: AddressHash,
        link_cost: Option<f64>,
    ) {
        match link_cost {
            Some(cost) => {
                self.remote_link_costs.insert(destination, cost);
            }
            None => {
                self.remote_link_costs.remove(&destination);
            }
        }
    }

    /// Records the link cost of an announce that passed the signature, blackhole and
    /// identity-drift checks, once its path decision is made: only while `destination`
    /// has a path or an output destination, so an accepted announce or one for a
    /// destination already known records (a refused path refresh or a path response
    /// included), and a refused announce for an unknown destination inserts nothing.
    pub(in crate::transport) fn record_announced_link_cost(
        &mut self,
        destination: AddressHash,
        link_cost: Option<f64>,
    ) {
        if has_path_or_output_destination(
            &self.path_table,
            &self.single_out_destinations,
            &destination,
        ) {
            self.record_remote_link_cost(destination, link_cost);
        }
    }

    pub(in crate::transport) fn forget_remote_link_cost(&mut self, destination: &AddressHash) {
        self.remote_link_costs.remove(destination);
    }

    /// Forgets the cost of `destination` once it has neither a path nor an output
    /// destination. Runs after a path to it is removed.
    pub(in crate::transport) fn forget_remote_link_cost_if_unknown(
        &mut self,
        destination: &AddressHash,
    ) {
        if !has_path_or_output_destination(
            &self.path_table,
            &self.single_out_destinations,
            destination,
        ) {
            self.remote_link_costs.remove(destination);
        }
    }

    /// Keeps only costs whose destination has a path or an output destination, which
    /// drops costs of destinations whose paths a bulk removal took.
    pub(in crate::transport) fn prune_remote_link_costs(&mut self) {
        let (path_table, outputs) = (&self.path_table, &self.single_out_destinations);
        self.remote_link_costs.retain(|destination, _| {
            has_path_or_output_destination(path_table, outputs, destination)
        });
    }

    pub(in crate::transport) fn remote_link_cost(&self, destination: &AddressHash) -> Option<f64> {
        self.remote_link_costs.get(destination).copied()
    }
}

impl Transport {
    /// The link request stamp cost `destination` announced with a valid stamp, like
    /// Python's `Identity.recall_link_cost` (`RNS/Identity.py:202-211`). `None` until a
    /// validly stamped announce arrives, after one without a valid stamp, and after
    /// [`deregister_destination`](Self::deregister_destination).
    ///
    /// The cost is the announced one, anywhere in `0.0..=100.0`
    /// ([`STAMP_COST_CAP`](crate::stamp::STAMP_COST_CAP)). A caller grinding a link
    /// request stamp for `destination` must clamp it to
    /// [`LINK_COST_CAP`](crate::stamp::LINK_COST_CAP) first, the cap Python's
    /// `Destination.set_link_cost` holds the announcing side to
    /// (`RNS/Destination.py:417-423`).
    ///
    /// The cost is kept while the destination has a path or a registered output
    /// destination: removing its path, singly or in bulk, forgets the cost only when
    /// no output destination remains, and the periodic cleanup forgets any cost whose
    /// destination has neither. An accepted announce registers an output destination
    /// that only [`deregister_destination`](Self::deregister_destination) removes, so
    /// its cost lasts until that call unless a later announce clears it, and the costs
    /// held never outnumber the destinations with a path or an output destination.
    /// That bound is only relative: the path table and the output destinations have no
    /// cap of their own, so the costs grow with them. An announce records its cost
    /// after its signature, blackhole and identity-drift
    /// checks pass and only when its path is accepted or the destination already has a
    /// path or an output destination, so a refused announce for an unknown destination
    /// records nothing. It is not kept across restarts.
    pub async fn remote_link_cost(&self, destination: &AddressHash) -> Option<f64> {
        self.handler.lock().await.remote_link_cost(destination)
    }
}
