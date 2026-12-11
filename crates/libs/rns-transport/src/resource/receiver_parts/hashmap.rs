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
        let (hashes, _) = bytes.as_chunks::<MAPHASH_LEN>();
        let Some(base) = segment.checked_mul(self.hashmap_segment_len) else {
            self.log_out_of_range_segment(segment, hashes.len(), hashes.len());
            return;
        };
        let mut dropped = 0;
        for (i, entry) in hashes.iter().enumerate() {
            let idx = base.saturating_add(i);
            if idx >= self.hashmap.len() {
                dropped += 1;
            } else if self.hashmap[idx].is_none() {
                self.hashmap[idx] = Some(*entry);
                self.hashmap_height += 1;
                self.request_queue.push_back(idx);
            }
        }
        if dropped > 0 {
            self.log_out_of_range_segment(segment, hashes.len(), dropped);
        }
    }

    fn log_out_of_range_segment(&self, segment: usize, hashes: usize, dropped: usize) {
        log::debug!(
            "[resource-diag] hashmap_segment_out_of_range hash={} segment={segment} stride={} hashes={hashes} dropped={dropped}",
            self.resource_hash,
            self.hashmap_segment_len
        );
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
        // than the resource is exactly one stride long: 74 from Python, the
        // MTU-derived stride from a Rust sender on a link too small for a
        // 74-hash update.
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
