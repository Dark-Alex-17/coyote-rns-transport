use std::sync::{Mutex, PoisonError};

use tokio::sync::Notify;

/// Most path requests waiting for their stamp at once.
pub const STAMPED_PATH_REQUEST_QUEUE_CAP: usize = 64;

/// A path request waiting for its stamp: the destination, the interface to send on (every
/// interface when `None`) and the tag the caller asked for.
pub type StampedPathRequest = (AddressHash, Option<AddressHash>, Option<TagBytes>);

/// Path requests the handler queues for a stamp instead of sending them, as Python
/// queues them on its stamper (`RNS/Transport.py:1541-1548`, `:3933-3936`). The drain
/// worker grinds and sends them. The mutex is a leaf lock, never held across an `.await`.
#[derive(Default)]
pub struct PendingStampedPathRequests {
    queue: Mutex<VecDeque<StampedPathRequest>>,
    available: Notify,
}

impl PendingStampedPathRequests {
    /// Queues a request for `destination` on `on_iface`, or on every interface when
    /// `None`, carrying `tag` as Python's `enqueue_stamped_pr(tag=request_tag)` does
    /// (`RNS/Transport.py:3935`). A destination already queued keeps its first entry; one
    /// that finds the queue full is dropped with a warning.
    pub fn push(
        &self,
        destination: AddressHash,
        on_iface: Option<AddressHash>,
        tag: Option<TagBytes>,
        name: &str,
    ) {
        let mut queue = self.queue.lock().unwrap_or_else(PoisonError::into_inner);
        if queue.iter().any(|(queued, _, _)| *queued == destination) {
            return;
        }
        if queue.len() >= STAMPED_PATH_REQUEST_QUEUE_CAP {
            drop(queue);
            log::warn!(
                "tp({name}): {STAMPED_PATH_REQUEST_QUEUE_CAP} path requests already wait for a stamp, path request dst={} not sent",
                destination.short()
            );
            return;
        }
        queue.push_back((destination, on_iface, tag));
        drop(queue);
        self.available.notify_one();
    }

    pub fn take_all(&self) -> VecDeque<StampedPathRequest> {
        core::mem::take(&mut *self.queue.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Returns once a push has happened since the last wake-up; a push made while nobody
    /// waits wakes the next call.
    pub async fn notified(&self) {
        self.available.notified().await;
    }
}

#[cfg(test)]
mod stamped_queue_tests {
    use super::*;

    fn destination(byte: u8) -> AddressHash {
        AddressHash::new([byte; ADDRESS_HASH_SIZE])
    }

    #[test]
    fn a_destination_already_queued_keeps_its_first_entry() {
        let queue = PendingStampedPathRequests::default();
        queue.push(destination(1), Some(destination(9)), Some(vec![0x71; 16]), "queue-dedup");
        queue.push(destination(1), None, Some(vec![0x72; 16]), "queue-dedup");
        queue.push(destination(2), None, None, "queue-dedup");

        let taken: Vec<_> = queue.take_all().into_iter().collect();
        assert_eq!(
            taken,
            vec![
                (destination(1), Some(destination(9)), Some(vec![0x71; 16])),
                (destination(2), None, None)
            ]
        );
    }

    #[test]
    fn a_full_queue_drops_the_next_destination() {
        let queue = PendingStampedPathRequests::default();
        for byte in 0..=STAMPED_PATH_REQUEST_QUEUE_CAP as u8 {
            queue.push(destination(byte), None, None, "queue-cap");
        }

        let taken = queue.take_all();
        assert_eq!(taken.len(), STAMPED_PATH_REQUEST_QUEUE_CAP);
        let overflow = destination(STAMPED_PATH_REQUEST_QUEUE_CAP as u8);
        assert!(taken.iter().all(|(queued, _, _)| *queued != overflow));
    }

    #[test]
    fn take_all_empties_the_queue_and_frees_its_destinations() {
        let queue = PendingStampedPathRequests::default();
        queue.push(destination(1), None, None, "queue-take");
        assert_eq!(queue.take_all().len(), 1);
        assert!(queue.take_all().is_empty());

        queue.push(destination(1), None, None, "queue-take");
        assert_eq!(queue.take_all().len(), 1);
    }

    #[tokio::test]
    async fn a_push_made_before_the_wait_wakes_it() {
        let queue = PendingStampedPathRequests::default();
        queue.push(destination(1), None, None, "queue-notify");
        tokio::time::timeout(Duration::from_secs(5), queue.notified())
            .await
            .expect("the earlier push wakes the waiter");
    }
}
