// The lib test binary's one `log` logger and the readers that pick a test's records out of
// its stores; the shared instance RPC tests reach it through `crate::transport::tests`.

use std::sync::Once;

/// Keeps, so the stores stay small, only these records:
///
/// - the link targets: the dispatched requests' drop records and the closed-link packet
///   warnings;
/// - the shared-instance client: every record at `Warn` or above and the debug lines
///   naming the shared instance;
/// - the resource target: the dropped-outcome-receiver lines, the rejected-advertisement
///   warnings and the refused request-advertisement records;
/// - the request-dispatch target: the responses dropped for a closed link, the response
///   verdicts whose receiver was gone and the responses refused over the destination's
///   response limit;
/// - the jobs target: the resource-retry diagnostics;
/// - the packet disk cache: the warnings about hashlist orphans the sweep could not remove;
/// - the stamp targets: the announces dropped for their stamp, the stamp job warnings and
///   every stamp store record;
/// - the announce throttle target: the deferred announces a stop dropped and the announces
///   not sent;
/// - the shared instance RPC path row target: the unrecognized path state warnings;
/// - `DISCOVERY_WORKER_LOG_TARGET` and the targets under it: every record of the
///   interface discovery worker and its event pipeline;
/// - `DISCOVERY_ANNOUNCE_WIRE_LOG_TARGET`: every record of the discovery announce field
///   decoder, which names no transport, so a test attributes one by the network id it
///   decoded under.
///
/// Tests share one process and `log::set_logger` installs once, so there must be exactly
/// one logger in the binary and this is it. A record is attributed to a test by the link
/// id, resource hash or `tp(<name>)` it names; every stamp fixture announces the same
/// destination, so a stamp drop is also attributed by the thread that logged it.
struct TestLogger {
    dropped_requests: StdMutex<Vec<String>>,
    shared_instance: StdMutex<Vec<(log::Level, String)>>,
    outcome_receiver_dropped: StdMutex<Vec<String>>,
    rejected_advertisement_warns: StdMutex<Vec<(log::Level, String)>>,
    rejected_request_advertisement_records: StdMutex<Vec<(log::Level, String)>>,
    closed_link_packet_warnings: StdMutex<Vec<String>>,
    closed_link_responses: StdMutex<Vec<String>>,
    dispatch_outcome_receiver_dropped: StdMutex<Vec<String>>,
    refused_responses: StdMutex<Vec<(log::Level, String)>>,
    resource_diag: StdMutex<Vec<String>>,
    hashlist_orphan_warnings: StdMutex<Vec<String>>,
    stamp_drops: StdMutex<Vec<(std::thread::ThreadId, log::Level, String)>>,
    stamp_job_warns: StdMutex<Vec<String>>,
    stamp_store_records: StdMutex<Vec<(log::Level, String)>>,
    deferred_drops: StdMutex<Vec<String>>,
    unsent_announces: StdMutex<Vec<(log::Level, String)>>,
    path_state_warnings: StdMutex<Vec<(log::Level, String)>>,
    discovery_worker: StdMutex<Vec<(log::Level, String)>>,
    discovery_announce_wire: StdMutex<Vec<(log::Level, String)>>,
}

static TEST_LOG: TestLogger = TestLogger {
    dropped_requests: StdMutex::new(Vec::new()),
    shared_instance: StdMutex::new(Vec::new()),
    outcome_receiver_dropped: StdMutex::new(Vec::new()),
    rejected_advertisement_warns: StdMutex::new(Vec::new()),
    rejected_request_advertisement_records: StdMutex::new(Vec::new()),
    closed_link_packet_warnings: StdMutex::new(Vec::new()),
    closed_link_responses: StdMutex::new(Vec::new()),
    dispatch_outcome_receiver_dropped: StdMutex::new(Vec::new()),
    refused_responses: StdMutex::new(Vec::new()),
    resource_diag: StdMutex::new(Vec::new()),
    hashlist_orphan_warnings: StdMutex::new(Vec::new()),
    stamp_drops: StdMutex::new(Vec::new()),
    stamp_job_warns: StdMutex::new(Vec::new()),
    stamp_store_records: StdMutex::new(Vec::new()),
    deferred_drops: StdMutex::new(Vec::new()),
    unsent_announces: StdMutex::new(Vec::new()),
    path_state_warnings: StdMutex::new(Vec::new()),
    discovery_worker: StdMutex::new(Vec::new()),
    discovery_announce_wire: StdMutex::new(Vec::new()),
};

/// The target `attach_shared_instance` and `detach_shared_instance` log under: their
/// section file is `include!`d, via `links_parts/transport.rs`, into the links module.
const SHARED_INSTANCE_LOG_TARGET: &str = "rns_transport::transport::links";

/// The target `conclude_outbound` (`resource/outcome.rs`) and both reject cadences
/// (`resource/advertisement_limits.rs`) log under: each file is `include!`d into the
/// resource module. The request dispatcher's own dropped-receiver line is not here; it
/// logs under `REQUEST_DISPATCH_LOG_TARGET`.
const RESOURCE_LOG_TARGET: &str = "rns_transport::resource";

/// The target the responder side of the request layer logs under.
const REQUEST_DISPATCH_LOG_TARGET: &str = "rns_transport::transport::request_dispatch";

/// The target the resource-retry worker logs its `[resource-diag]` lines under.
const JOBS_LOG_TARGET: &str = "rns_transport::transport::jobs";

/// The target the packet hashlist orphan sweep warns under.
const PACKET_DISK_CACHE_LOG_TARGET: &str = "rns_transport::transport::packet_disk_cache";

/// The target `validate_admitted_announce` logs its stamp drops under.
const STAMP_ADMISSION_LOG_TARGET: &str = "rns_transport::transport::announce::stamp_admission";

/// The target the transport's announce stamp jobs log under.
const STAMP_JOB_LOG_TARGET: &str = "rns_transport::transport::announce_emit::stamp_job";

/// The target the announce stamp files are loaded and stored under.
const STAMP_STORE_LOG_TARGET: &str = "rns_transport::transport::announce_emit::stamp_store";

/// The target the same-second announce throttle logs under.
const TIMEBASE_LOG_TARGET: &str = "rns_transport::transport::announce_emit::timebase";

/// The target the shared instance RPC `path_table` row decoder logs under.
const PATH_ROW_LOG_TARGET: &str = "rns_transport::transport::shared_instance_rpc::path_row";

/// The prefix of the targets the interface discovery worker and its event pipeline log under.
const DISCOVERY_WORKER_LOG_TARGET: &str = "rns_transport::discovery::worker";

/// The target the discovery announce field decoder logs under.
const DISCOVERY_ANNOUNCE_WIRE_LOG_TARGET: &str = "rns_transport::discovery::announce::wire";

impl log::Log for TestLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.target().starts_with("rns_transport::destination::link")
            || metadata.target() == SHARED_INSTANCE_LOG_TARGET
            || metadata.target() == RESOURCE_LOG_TARGET
            || metadata.target() == REQUEST_DISPATCH_LOG_TARGET
            || metadata.target() == JOBS_LOG_TARGET
            || metadata.target() == PACKET_DISK_CACHE_LOG_TARGET
            || metadata.target() == STAMP_ADMISSION_LOG_TARGET
            || metadata.target() == STAMP_JOB_LOG_TARGET
            || metadata.target() == STAMP_STORE_LOG_TARGET
            || metadata.target() == TIMEBASE_LOG_TARGET
            || metadata.target() == PATH_ROW_LOG_TARGET
            || metadata.target().starts_with(DISCOVERY_WORKER_LOG_TARGET)
            || metadata.target() == DISCOVERY_ANNOUNCE_WIRE_LOG_TARGET
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let message = record.args().to_string();
        if record.target() == SHARED_INSTANCE_LOG_TARGET {
            if record.level() <= log::Level::Warn || message.contains("shared instance") {
                self.shared_instance
                    .lock()
                    .expect("shared-instance record store")
                    .push((record.level(), message));
            }
        } else if record.target() == RESOURCE_LOG_TARGET {
            if message.contains("outcome receiver dropped") {
                self.outcome_receiver_dropped
                    .lock()
                    .expect("dropped-outcome-receiver record store")
                    .push(message);
            } else if message.contains("rejecting resource advertisement over inbound limits") {
                self.rejected_advertisement_warns
                    .lock()
                    .expect("rejected-advertisement record store")
                    .push((record.level(), message));
            } else if message.contains("reject_request_advertisement") {
                self.rejected_request_advertisement_records
                    .lock()
                    .expect("rejected-request-advertisement record store")
                    .push((record.level(), message));
            }
        } else if record.target() == REQUEST_DISPATCH_LOG_TARGET {
            if message.contains("closed before transmit") || message.contains("is gone") {
                self.closed_link_responses
                    .lock()
                    .expect("closed-link response record store")
                    .push(message);
            } else if message.contains("outcome receiver dropped before the verdict") {
                self.dispatch_outcome_receiver_dropped
                    .lock()
                    .expect("dispatch dropped-outcome-receiver record store")
                    .push(message);
            } else if message.contains("exceeds the destination response limit") {
                self.refused_responses
                    .lock()
                    .expect("refused-response record store")
                    .push((record.level(), message));
            }
        } else if record.target() == JOBS_LOG_TARGET {
            if message.contains("[resource-diag]") {
                self.resource_diag.lock().expect("resource-diag record store").push(message);
            }
        } else if record.target() == PACKET_DISK_CACHE_LOG_TARGET {
            if record.level() == log::Level::Warn && message.contains("packet hashlist orphan") {
                self.hashlist_orphan_warnings
                    .lock()
                    .expect("hashlist orphan warning store")
                    .push(message);
            }
        } else if record.target() == STAMP_ADMISSION_LOG_TARGET {
            if message.contains("dropping announce for") {
                self.stamp_drops.lock().expect("stamp drop record store").push((
                    std::thread::current().id(),
                    record.level(),
                    message,
                ));
            }
        } else if record.target() == STAMP_JOB_LOG_TARGET {
            if record.level() == log::Level::Warn {
                self.stamp_job_warns.lock().expect("stamp job warning store").push(message);
            }
        } else if record.target() == STAMP_STORE_LOG_TARGET {
            self.stamp_store_records
                .lock()
                .expect("stamp store record store")
                .push((record.level(), message));
        } else if record.target() == TIMEBASE_LOG_TARGET {
            if message.contains("dropped, transport stopping") {
                self.deferred_drops.lock().expect("deferred drop record store").push(message);
            } else if message.contains("announce not sent") {
                self.unsent_announces
                    .lock()
                    .expect("unsent announce record store")
                    .push((record.level(), message));
            }
        } else if record.target() == PATH_ROW_LOG_TARGET {
            if message.contains("path state unrecognized") {
                self.path_state_warnings
                    .lock()
                    .expect("path state warning store")
                    .push((record.level(), message));
            }
        } else if record.target().starts_with(DISCOVERY_WORKER_LOG_TARGET) {
            self.discovery_worker
                .lock()
                .expect("discovery worker record store")
                .push((record.level(), message));
        } else if record.target() == DISCOVERY_ANNOUNCE_WIRE_LOG_TARGET {
            self.discovery_announce_wire
                .lock()
                .expect("discovery announce wire record store")
                .push((record.level(), message));
        } else if message.contains("dropped, dispatch") {
            self.dropped_requests.lock().expect("dropped-request record store").push(message);
        } else if message.contains("can't create data packet") {
            self.closed_link_packet_warnings
                .lock()
                .expect("closed-link packet warning store")
                .push(message);
        }
    }

    fn flush(&self) {}
}

/// Installs the binary's one logger at `Debug`; every test that reads records calls this
/// first, and the `Once` makes the order between them irrelevant.
pub(crate) fn install_test_logger() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        log::set_logger(&TEST_LOG).expect("no other logger is installed in this test binary");
        log::set_max_level(log::LevelFilter::Debug);
    });
}

fn dropped_request_records_for(link_id: AddressHash) -> Vec<String> {
    let needle = link_id.to_string();
    TEST_LOG
        .dropped_requests
        .lock()
        .expect("dropped-request record store")
        .iter()
        .filter(|record| record.contains(&needle))
        .cloned()
        .collect()
}

/// The shared-instance records a transport named `transport_name` emitted so far, oldest
/// first, with the level each was logged at.
fn shared_instance_records_for(transport_name: &str) -> Vec<(log::Level, String)> {
    let needle = format!("tp({transport_name})");
    TEST_LOG
        .shared_instance
        .lock()
        .expect("shared-instance record store")
        .iter()
        .filter(|(_, record)| record.contains(&needle))
        .cloned()
        .collect()
}

/// The interface discovery worker records a transport named `transport_name` emitted so
/// far, oldest first, with their levels.
fn discovery_worker_records_for(transport_name: &str) -> Vec<(log::Level, String)> {
    let needle = format!("tp({transport_name})");
    TEST_LOG
        .discovery_worker
        .lock()
        .expect("discovery worker record store")
        .iter()
        .filter(|(_, record)| record.contains(&needle))
        .cloned()
        .collect()
}

/// The discovery announce decoder records that name `network_short_id` so far, oldest
/// first, with their levels.
pub(crate) fn discovery_announce_wire_records_for(
    network_short_id: &str,
) -> Vec<(log::Level, String)> {
    TEST_LOG
        .discovery_announce_wire
        .lock()
        .expect("discovery announce wire record store")
        .iter()
        .filter(|(_, record)| record.contains(network_short_id))
        .cloned()
        .collect()
}

/// The unrecognized path state warnings the `path_table` decoder logged for
/// `destination` so far, oldest first, with their levels.
pub(super) fn path_state_warnings_for(destination: AddressHash) -> Vec<(log::Level, String)> {
    let needle = format!("hash={}", destination.to_hex_string());
    TEST_LOG
        .path_state_warnings
        .lock()
        .expect("path state warning store")
        .iter()
        .filter(|(_, record)| record.contains(&needle))
        .cloned()
        .collect()
}

/// Every dropped-outcome-receiver record emitted so far, oldest first.
fn outcome_receiver_dropped_records() -> Vec<String> {
    TEST_LOG.outcome_receiver_dropped.lock().expect("dropped-outcome-receiver record store").clone()
}

/// The stamp job warnings a transport named `transport_name` emitted so far, oldest first.
fn stamp_job_warns_for(transport_name: &str) -> Vec<String> {
    let needle = format!("tp({transport_name})");
    TEST_LOG
        .stamp_job_warns
        .lock()
        .expect("stamp job warning store")
        .iter()
        .filter(|record| record.contains(&needle))
        .cloned()
        .collect()
}

/// The deferred announces a stop dropped on a transport named `transport_name`, oldest first.
fn deferred_drops_for(transport_name: &str) -> Vec<String> {
    let needle = format!("tp({transport_name})");
    TEST_LOG
        .deferred_drops
        .lock()
        .expect("deferred drop record store")
        .iter()
        .filter(|record| record.contains(&needle))
        .cloned()
        .collect()
}

/// The unsent-announce records the throttle module logged for a transport named
/// `transport_name`, oldest first, with their levels.
fn unsent_announces_for(transport_name: &str) -> Vec<(log::Level, String)> {
    let needle = format!("tp({transport_name})");
    TEST_LOG
        .unsent_announces
        .lock()
        .expect("unsent announce record store")
        .iter()
        .filter(|(_, record)| record.contains(&needle))
        .cloned()
        .collect()
}

/// The rejected-advertisement records the resource manager emitted for `link_id` so far,
/// oldest first, with the level each was logged at.
fn rejected_advertisement_records_for(link_id: AddressHash) -> Vec<(log::Level, String)> {
    let needle = link_id.to_string();
    TEST_LOG
        .rejected_advertisement_warns
        .lock()
        .expect("rejected-advertisement record store")
        .iter()
        .filter(|(_, record)| record.contains(&needle))
        .cloned()
        .collect()
}

/// The refused request-advertisement records the resource manager emitted for `link_id`
/// so far, oldest first, with the level each was logged at.
fn rejected_request_advertisement_records_for(link_id: AddressHash) -> Vec<(log::Level, String)> {
    let needle = link_id.to_string();
    TEST_LOG
        .rejected_request_advertisement_records
        .lock()
        .expect("rejected-request-advertisement record store")
        .iter()
        .filter(|(_, record)| record.contains(&needle))
        .cloned()
        .collect()
}

/// How many `can't create data packet for closed link` warnings the link target has
/// emitted so far; the message names no link, so a test reads the count before and after
/// the call it probes.
fn closed_link_packet_warning_count() -> usize {
    TEST_LOG.closed_link_packet_warnings.lock().expect("closed-link packet warning store").len()
}

/// The responses the request layer dropped because `link_id` closed before transmit or
/// had already been swept from the link tables when the handler answered.
fn closed_link_response_records_for(link_id: AddressHash) -> Vec<String> {
    let needle = link_id.to_string();
    TEST_LOG
        .closed_link_responses
        .lock()
        .expect("closed-link response record store")
        .iter()
        .filter(|record| record.contains(&needle))
        .cloned()
        .collect()
}

/// The response verdicts the request dispatcher could not deliver for `link_id` because
/// the tracked receiver was already gone, oldest first.
fn dispatch_outcome_receiver_dropped_records_for(link_id: AddressHash) -> Vec<String> {
    let needle = link_id.to_string();
    TEST_LOG
        .dispatch_outcome_receiver_dropped
        .lock()
        .expect("dispatch dropped-outcome-receiver record store")
        .iter()
        .filter(|record| record.contains(&needle))
        .cloned()
        .collect()
}

/// The responses the request dispatcher refused on `link_id` for exceeding the
/// destination's `max_response_size`, oldest first, with the level each was logged at.
fn refused_response_records_for(link_id: AddressHash) -> Vec<(log::Level, String)> {
    let needle = link_id.to_string();
    TEST_LOG
        .refused_responses
        .lock()
        .expect("refused-response record store")
        .iter()
        .filter(|(_, record)| record.contains(&needle))
        .cloned()
        .collect()
}

/// The `[resource-diag]` records the retry worker emitted for `link_id` so far, oldest
/// first.
fn resource_diag_records_for(link_id: AddressHash) -> Vec<String> {
    let needle = link_id.to_string();
    TEST_LOG
        .resource_diag
        .lock()
        .expect("resource-diag record store")
        .iter()
        .filter(|record| record.contains(&needle))
        .cloned()
        .collect()
}

/// The warnings the packet hashlist sweep emitted so far for the orphan at `orphan`, oldest
/// first; the path is unique per test storage, so it attributes a record to its test.
fn hashlist_orphan_warnings_for(orphan: &std::path::Path) -> Vec<String> {
    let needle = orphan.display().to_string();
    TEST_LOG
        .hashlist_orphan_warnings
        .lock()
        .expect("hashlist orphan warning store")
        .iter()
        .filter(|record| record.contains(&needle))
        .cloned()
        .collect()
}

/// The stamp drops logged for `destination` so far on the calling thread, oldest first,
/// with the level each was logged at. A `#[tokio::test]` runs its body on its own
/// thread, so this holds only the drops of the calling test.
fn stamp_drop_records_for(destination: AddressHash) -> Vec<(log::Level, String)> {
    let needle = destination.to_string();
    let thread = std::thread::current().id();
    TEST_LOG
        .stamp_drops
        .lock()
        .expect("stamp drop record store")
        .iter()
        .filter(|(id, _, record)| *id == thread && record.contains(&needle))
        .map(|(_, level, record)| (*level, record.clone()))
        .collect()
}
