/// What a receiver made of a hashmap update.
enum HashUpdateOutcome {
    /// The update names another resource.
    Ignored,
    Applied,
    /// The update cannot belong to this transfer, which has to be cancelled.
    Invalid(&'static str),
}

impl ResourceReceiver {
    fn apply_hashmap_segment(&mut self, segment: usize, bytes: &[u8]) {
        let Some(base) = segment.checked_mul(self.hashmap_segment_len) else {
            return;
        };
        let (hashes, _) = bytes.as_chunks::<MAPHASH_LEN>();
        for (i, entry) in hashes.iter().enumerate() {
            let idx = base.saturating_add(i);
            if idx < self.hashmap.len() && self.hashmap[idx].is_none() {
                self.hashmap[idx] = Some(*entry);
                self.hashmap_height += 1;
                self.request_queue.push_back(idx);
            }
        }
    }

    /// Applies `update` as the reference's `hashmap_update` does
    /// (`RNS/Resource.py:500-516`): no hashes for a later segment cancels
    /// the transfer, and no hashes for segment zero leaves the hashmap empty
    /// so the next request asks for it again.
    fn handle_hash_update(&mut self, update: &ResourceHashUpdate) -> HashUpdateOutcome {
        if update.resource_hash != self.resource_hash {
            return HashUpdateOutcome::Ignored;
        }
        let hashes = update.hashmap.len() / MAPHASH_LEN;
        if hashes == 0 && update.segment != 0 {
            return HashUpdateOutcome::Invalid("empty_hashmap_update");
        }
        // After an advertisement without a hashmap, segment zero is the first
        // sight of the sender's stride. A full-length segment zero shorter
        // than the resource is exactly one stride long.
        if update.segment == 0
            && self.hashmap_height == 0
            && (1..self.parts.len()).contains(&hashes)
        {
            self.hashmap_segment_len = hashes;
        }
        self.apply_hashmap_segment(update.segment as usize, &update.hashmap);
        self.waiting_for_hashmap_update = false;
        HashUpdateOutcome::Applied
    }
}
