use std::sync::{Mutex, PoisonError};

use tokio::sync::Notify;

/// Most path requests waiting for their stamp at once.
pub const STAMPED_PATH_REQUEST_QUEUE_CAP: usize = 64;

/// Where a queued path request goes once it is stamped, which is where it would have
/// gone unstamped from the code that queued it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathRequestRoute {
    /// Every outgoing interface except the given one, under path request egress control,
    /// as the handler sends its own requests.
    AllExcept(Option<AddressHash>),
    /// The given interface alone, or every outgoing interface when `None`, as
    /// `Transport::request_path` sends.
    OnIface(Option<AddressHash>),
}

/// A path request waiting for its stamp: the destination, where to send it and the tag
/// the caller asked for.
pub type StampedPathRequest = (AddressHash, PathRequestRoute, Option<TagBytes>);

/// The key two queued requests are duplicates under: unscoped requests share one key per
/// destination and a request scoped to an interface gets its own, as Python keys its
/// stamp queue (`RNS/Transport.py:1542`).
fn dedup_key(destination: AddressHash, route: PathRequestRoute) -> (AddressHash, Option<AddressHash>) {
    match route {
        PathRequestRoute::OnIface(scope) => (destination, scope),
        PathRequestRoute::AllExcept(_) => (destination, None),
    }
}

/// Path requests queued for a stamp instead of being sent, as Python queues them on its
/// single stamper (`RNS/Transport.py:1541-1561`, `:3933-3936`). The drain worker grinds
/// and sends them. The mutex is a leaf lock, never held across an `.await`.
#[derive(Default)]
pub struct PendingStampedPathRequests {
    queue: Mutex<VecDeque<StampedPathRequest>>,
    available: Notify,
}

impl PendingStampedPathRequests {
    /// Queues a request for `destination` along `route`, carrying `tag` as Python's
    /// `enqueue_stamped_pr(tag=request_tag)` does (`RNS/Transport.py:3935`), and returns
    /// whether it was queued. A request already queued for the same destination and
    /// scope, where every unscoped route counts as one scope, is a no-op that keeps the
    /// first entry; one that finds the queue full is dropped with a warning.
    pub fn push(
        &self,
        destination: AddressHash,
        route: PathRequestRoute,
        tag: Option<TagBytes>,
        name: &str,
    ) -> bool {
        let mut queue = self.queue.lock().unwrap_or_else(PoisonError::into_inner);
        let key = dedup_key(destination, route);
        if queue.iter().any(|(queued, queued_route, _)| dedup_key(*queued, *queued_route) == key) {
            drop(queue);
            log::debug!(
                "tp({name}): path request dst={} route={route:?} already waits for a stamp",
                destination.short()
            );
            return false;
        }
        if queue.len() >= STAMPED_PATH_REQUEST_QUEUE_CAP {
            drop(queue);
            log::warn!(
                "tp({name}): {STAMPED_PATH_REQUEST_QUEUE_CAP} path requests already wait for a stamp, path request dst={} not sent",
                destination.short()
            );
            return false;
        }
        queue.push_back((destination, route, tag));
        drop(queue);
        self.available.notify_one();
        true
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

    const EVERY_IFACE: PathRequestRoute = PathRequestRoute::AllExcept(None);

    fn destination(byte: u8) -> AddressHash {
        AddressHash::new([byte; ADDRESS_HASH_SIZE])
    }

    #[test]
    fn an_unscoped_request_already_queued_keeps_its_first_entry() {
        let queue = PendingStampedPathRequests::default();
        let first_route = PathRequestRoute::OnIface(None);
        assert!(queue.push(destination(1), first_route, Some(vec![0x71; 16]), "queue-dedup"));
        assert!(!queue.push(destination(1), EVERY_IFACE, Some(vec![0x72; 16]), "queue-dedup"));
        assert!(queue.push(destination(2), EVERY_IFACE, None, "queue-dedup"));

        let taken: Vec<_> = queue.take_all().into_iter().collect();
        assert_eq!(
            taken,
            vec![
                (destination(1), first_route, Some(vec![0x71; 16])),
                (destination(2), EVERY_IFACE, None)
            ]
        );
    }

    #[test]
    fn a_scoped_request_is_not_a_duplicate_of_an_unscoped_one() {
        let queue = PendingStampedPathRequests::default();
        let scoped = PathRequestRoute::OnIface(Some(destination(9)));
        assert!(queue.push(destination(1), EVERY_IFACE, None, "queue-scope"));
        assert!(queue.push(destination(1), scoped, None, "queue-scope"));
        assert!(!queue.push(destination(1), scoped, None, "queue-scope"));
        assert!(queue.push(destination(1), PathRequestRoute::OnIface(Some(destination(8))), None, "queue-scope"));

        assert_eq!(queue.take_all().len(), 3);
    }

    #[test]
    fn a_full_queue_drops_the_next_destination() {
        let queue = PendingStampedPathRequests::default();
        for byte in 0..STAMPED_PATH_REQUEST_QUEUE_CAP as u8 {
            assert!(queue.push(destination(byte), EVERY_IFACE, None, "queue-cap"));
        }
        let overflow = destination(STAMPED_PATH_REQUEST_QUEUE_CAP as u8);
        assert!(!queue.push(overflow, EVERY_IFACE, None, "queue-cap"));

        let taken = queue.take_all();
        assert_eq!(taken.len(), STAMPED_PATH_REQUEST_QUEUE_CAP);
        assert!(taken.iter().all(|(queued, _, _)| *queued != overflow));
    }

    #[test]
    fn take_all_empties_the_queue_and_frees_its_destinations() {
        let queue = PendingStampedPathRequests::default();
        queue.push(destination(1), EVERY_IFACE, None, "queue-take");
        assert_eq!(queue.take_all().len(), 1);
        assert!(queue.take_all().is_empty());

        assert!(queue.push(destination(1), EVERY_IFACE, None, "queue-take"));
        assert_eq!(queue.take_all().len(), 1);
    }

    #[tokio::test]
    async fn a_push_made_before_the_wait_wakes_it() {
        let queue = PendingStampedPathRequests::default();
        queue.push(destination(1), EVERY_IFACE, None, "queue-notify");
        tokio::time::timeout(Duration::from_secs(5), queue.notified())
            .await
            .expect("the earlier push wakes the waiter");
    }
}
