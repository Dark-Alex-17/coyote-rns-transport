# Changelog

The section layout follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and versions follow the cargo semver rules described in the crate README.
Test-only files are not listed as entries of their own; each is named in a
trailing clause of the bullet for the behaviour it pins. A change that alters
no library behaviour (a test-only change such as a fixture hardening or a
test hygiene pass, release tooling, CI) is a Changed (or, for a deleted file,
Removed) bullet of its own, marked as such.

## 0.19.3 - 2026-12-30

### Changed

- The crate version is `0.19.3`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery. The bump is a patch one under the README
  policy, as `0.19.2` was: the one behaviour change since `0.19.2` is a fix
  to the out-link reuse of `Transport::link` (under `### Fixed`), with no
  public item added, removed or changed, so there is no `### Breaking`
  subsection and nothing for a consumer to opt into. `cargo semver-checks`
  against `v0.19.2` reports 0 findings, so the patch-level run the release
  check makes has nothing to report, and the release check runs it as
  `tools/scripts/semver-major-findings-check.sh
  coyote-rns-transport-v0.19.2 0`. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_19_3_probe.rs` pins the
  heading date and its place as the first release heading, the subsection
  set `### Changed`, `### Fixed` of this release with no `### Breaking`,
  the `### Fixed` item by its pinning test, the patch digit and the semver
  sentence above, the README patch-list order with the 0.19.3 block on top,
  the eighteen parts the include-set bullet names, and the usage pins a
  consumer reads cold: the ledger's release patch with its commits, the
  README consumer note, the publish contract's two hand pins reading
  `0.19.3` and the release artefacts ASCII with no plan ids; one more pin
  holds the ledger's 0.19.3 section to exactly the commits of its range,
  with the release patch citing no ledger-only commit.
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_0_18_1_probe.rs`,
  `release_0_18_2_probe.rs`, `release_0_18_3_probe.rs`,
  `release_0_18_4_probe.rs`, `release_0_18_5_probe.rs`,
  `release_0_19_0_probe.rs`, `release_0_19_1_probe.rs`,
  `release_0_19_2_probe.rs`, `release_0_19_3_probe.rs`,
  `release_notes_breaking.rs` and `request_layer_api_docs.rs`); the 0.19.3
  block that opens the README patch list is pinned by
  `release_0_19_3_probe.rs`, and the 0.19.2 probe keeps the 0.19.2 block as
  a demoted block above the 0.19.1 and 0.19.0 blocks, keeps its date pin
  and no longer claims the first release heading, the ledger opening, the
  README dependency snippet or the publish contract's hand pins, which
  `release_0_19_3_probe.rs` owns; its range pin closes on the
  `coyote-rns-transport-v0.19.2` tag and skips without it. The label pins
  in `fork_publish_contract_parts/ledger_contract.rs` read `0.19.3` first,
  with no `Unreleased` label, since a release tree carries no stub; the
  full-hash label pin covered the reopened `## Unreleased` section of
  `docs/fork/PATCHSET.md` while the 0.19.3 work was in progress.
- Lint hygiene, no behaviour change: the next-hop metrics' `per_bit_latency`
  (`transport/links_parts/transport_sections/close_channel.rs`) uses
  `then_some` and the rns-rpc paper URI handler uses `map_or`, where stable
  clippy 0.1.101 flags a closure that only substitutes a value, and the
  rngit network module keeps its test module last, as
  `items_after_test_module` asks.
- Test-only, no behaviour change: the over-limit refusal steps of
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe10.rs`
  and
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe11.rs`
  await both receiver cancels the refusal sends (the
  refused advertisement and the partial assembly it cancels) before counting
  further cancels, as the probe8 step does; they awaited one, and under load
  the second could land after that poll and fail the final count, which
  still requires none.

### Fixed

- Concurrent `Transport::link` calls to one destination share one out link
  (`transport/links_parts/transport_sections/link_open.rs`). Each call used
  to send its own link request and the last one stored displaced the
  others, whose proofs then matched no out link, so those links timed out.
  A call that finds a link that is not closed stored while it built its
  request now returns that link and sends nothing. Pinned by
  `transport/tests_parts/two_transport_loopback_concurrent_link.rs`, and
  against a pinned Python RNS 1.6.2 rnsd by
  `python_rns_1_6_interop_parts/concurrent_links.rs` in the reticulumd
  `python_rns_1_6_interop` binary (four calls started together on worker
  threads to a peer that announces a link cost of 0 share one link, and
  the peer, given `--link-cost 0` in `support/python_rns16_peer.py`,
  accepts exactly one link from Rust).

## 0.19.2 - 2026-12-15

### Changed

- The crate version is `0.19.2`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery. The bump is a patch one under the README
  policy, as `0.19.1` was: every change since `0.19.1` is a fix that
  corrects default behaviour toward Python RNS (the Resource receiver's
  retry budget under `### Fixed`) or interop test tooling, with no public
  item added, removed or changed, so there is no `### Breaking` subsection
  and nothing for a consumer to opt into. `cargo semver-checks` against
  `v0.19.1` reports 0 findings, so the patch-level run the release check
  makes has nothing to report, and the release check runs it as
  `tools/scripts/semver-major-findings-check.sh
  coyote-rns-transport-v0.19.1 0`. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_19_2_probe.rs` pins the
  heading date and its place as the first release heading, the subsection
  set `### Changed`, `### Fixed` of this release with no `### Breaking`,
  the `### Fixed` item by its Python cite, the patch digit and the semver
  sentence above, the README patch-list order with the 0.19.2 block on top,
  the seventeen parts the include-set bullet names, and the usage pins a
  consumer reads cold: the ledger's release patch with its commits, the
  README consumer note, the publish contract's two hand pins reading
  `0.19.2` and the release artefacts ASCII with no plan ids; one more pin
  holds the ledger's 0.19.2 section to exactly the commits of its range,
  with the release patch citing no ledger-only commit.
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_0_18_1_probe.rs`,
  `release_0_18_2_probe.rs`, `release_0_18_3_probe.rs`,
  `release_0_18_4_probe.rs`, `release_0_18_5_probe.rs`,
  `release_0_19_0_probe.rs`, `release_0_19_1_probe.rs`,
  `release_0_19_2_probe.rs`, `release_notes_breaking.rs` and
  `request_layer_api_docs.rs`); the 0.19.2 block that opens the README
  patch list is pinned by `release_0_19_2_probe.rs`, and the 0.19.1 probe
  keeps the 0.19.1 block as a demoted block above the 0.19.0 and 0.18.5
  blocks, keeps its date pin and no longer claims the first release
  heading, the ledger opening, the README dependency snippet or the
  publish contract's hand pins, which `release_0_19_2_probe.rs` owns; its
  range pin closes on the `coyote-rns-transport-v0.19.1` tag and skips
  without it. The label pins in
  `fork_publish_contract_parts/ledger_contract.rs` read `0.19.2` first,
  with no `Unreleased` label, since a release tree carries no stub.
- Interop test tooling only, no library change: the independent interop
  harness reads each Reticulum-Go WebSocket control frame atomically, so a
  socket timeout between the frame header and its payload no longer desyncs
  the event stream; a Reticulum-Go peer runs under `GOTRACEBACK=all` and
  gets SIGQUIT before teardown when one of its scenarios fails or its
  session raises, so its goroutine stacks land in the peer log; and the
  LXMF-rs probe log level
  reads `LXMF_INTEROP_PROBE_RUST_LOG`, defaulting to per-packet
  `tcp_client` debug. The rns-rs peer moves to `rns-net-v0.14.0`, which
  compresses an outgoing Resource off its driver loop instead of stalling
  keepalives past the Link stale timer, and its control adapter sends
  rns-rs-originated Resources through a `send_resource` command, past
  rns-ctl's 4 MiB HTTP body cap. The gate now requires the rns-rs Channel
  exchange, the LXMF-rs to rns-rs path request and the bidirectional Link
  teardown to pass. The harness never issues the same loopback port to two
  roles of one run, where a reused port left an rns-rs node unable to bind
  its listener or its control port. The changes live in the reticulum_go,
  rns_rs, support and gate interop modules under `tools/scripts` and in
  `tools/interop/adapters/rns-rs-control`. The full-hash ledger pin in
  `fork_publish_contract_parts/ledger_contract.rs` covered the reopened
  `## Unreleased` section of `docs/fork/PATCHSET.md` while the 0.19.2 work
  was in progress.

### Fixed

- The Resource receiver resets its retry count when a new part arrives
  (`resource/receiver.rs`), as `Resource.receive_part` restores the whole
  retry budget (`RNS/Resource.py:847-852`), so only consecutive timeouts
  fail an inbound transfer instead of every timeout over its life.
  Duplicate and out-of-window parts leave the count alone. Pinned by
  `resource_receiver_retry_budget_resets_when_a_new_part_arrives`
  and `resource_receiver_retry_budget_ignores_duplicate_and_out_of_window_parts`
  in `resource/tests_timeouts_cleanup.rs`, and against a pinned Python RNS
  1.6.2 rnsd by `python_rns_1_6_interop_parts/resource_retry_budget.rs` in
  the reticulumd `python_rns_1_6_interop` binary (the peer
  `support/python_rns16_peer.py`, given `--drop-part-requests`, ignores six
  part requests of the 64-part Resource it sends over a link held to a
  500-byte MTU, never two in a row, and the Rust receiver, held to a budget
  of three retries, still completes it).

## 0.19.1 - 2026-12-12

### Added

- `InboundRequest::data_bytes(&self) -> &[u8]` and
  `InboundRequest::into_parts_with_bytes(self) -> (rmpv::Value, Vec<u8>,
  ResponseOutcomeTracker)` (`destination/request/inbound.rs`): the msgpack
  bytes of the request body, `unpacked_request[2]` (`RNS/Link.py:808`),
  exactly as the requester sent them, never re-encoded, so a handler can
  measure or hash the body as received, a non-minimal encoding such as a
  `bin32` header on a 3-byte payload included. The owned form hands back
  the decoded value, the bytes and the `ResponseOutcomeTracker` that
  `into_parts` gives. The dispatcher takes the bytes from the frame it
  already decodes, for a request packet and a request Resource alike
  (`transport/request_dispatch.rs`), through a crate-internal decode path
  in `destination/request/frame.rs` that shares `RequestFrame::decode`'s
  validating walk and its `FrameDecodeError`s; `data()`, `into_data()`,
  `into_parts()` and the public API of `RequestFrame` are unchanged.
  Fork-only: Python passes the decoded value alone to the handler
  (`RNS/Link.py:831`). Pinned by
  `transport/tests_parts/two_transport_loopback_requests_data_bytes.rs`
  (both forms through the real dispatch path, the bytes differing from an
  `rmpv` or `rmp` re-encoding of `data()`) and
  `destination/request/tests.rs` (non-minimal array headers, nested map and
  nil data, and the fuzz smoke checking the new path never panics and
  agrees with `decode`), and against a pinned Python RNS 1.6.2 rnsd by
  `python_rns_1_6_interop_parts/requests.rs` in the reticulumd
  `python_rns_1_6_interop` binary (the peer `support/python_rns16_peer.py`,
  given `--request-path`, sends a 3-byte body as a request packet and a body
  over the link MDU as a request Resource, and the bytes the Rust handler
  reads hash to the `umsgpack.packb(data)` the peer reports for the same
  request id).

### Changed

- The crate version is `0.19.1`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery. The bump is a patch one under the README
  policy, as `0.18.5` was: every change since `0.19.0` is additive API a
  consumer need not opt into (`InboundRequest::data_bytes` and
  `InboundRequest::into_parts_with_bytes`), with no public item removed or
  changed, so there is no `### Breaking` subsection and no observable
  behaviour change for an existing consumer. `cargo semver-checks` against
  `v0.19.0` reports 0 findings; additive changes are below
  cargo-semver-checks' default lint level, so the patch-level run the
  release check makes has nothing to report, and the release check runs it
  as `tools/scripts/semver-major-findings-check.sh
  coyote-rns-transport-v0.19.0 0`. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_19_1_probe.rs` pins the
  heading date and its place as the first release heading, the subsection
  set `### Added`, `### Changed` of this release with no `### Breaking`,
  the `### Added` item by its names, the patch digit and the semver
  sentence above, the README patch-list order with the 0.19.1 block on top,
  the sixteen parts the include-set bullet names, and the usage pins a
  consumer reads cold: the ledger's release patch with its commits, the
  README consumer note, the publish contract's two hand pins reading
  `0.19.1` and the release artefacts ASCII with no plan ids; one more pin
  holds the ledger's 0.19.1 section to exactly the commits of its range,
  with the release patch citing no ledger-only commit.
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_0_18_1_probe.rs`,
  `release_0_18_2_probe.rs`, `release_0_18_3_probe.rs`,
  `release_0_18_4_probe.rs`, `release_0_18_5_probe.rs`,
  `release_0_19_0_probe.rs`, `release_0_19_1_probe.rs`,
  `release_notes_breaking.rs` and `request_layer_api_docs.rs`); the
  0.19.1 block that opens the README patch list is pinned by
  `release_0_19_1_probe.rs`, and the 0.19.0 probe keeps the 0.19.0 block
  as a demoted block above the 0.18.5 and 0.18.4 blocks, keeps its date
  pin and no longer claims the first release heading, the ledger opening,
  the README dependency snippet or the publish contract's hand pins, which
  `release_0_19_1_probe.rs` owns; and the label pins in
  `fork_publish_contract_parts/ledger_contract.rs` read `0.19.1` first,
  with no `Unreleased` label, since a release tree carries no stub.

## 0.19.0 - 2026-12-11

### Breaking

- Resource senders cut the hashmap into Python's fixed 74-hash segments
  (`RNS/Resource.py:1074-1081`, `:1356-1379`) whenever every stride-74
  hashmap update for the resource fits the link MTU, that is the largest
  one, carrying `min(parts, 74)` hashes (403 bytes on the wire for a full
  74), where they used a stride derived from the link MDU, 54 at a 420-byte
  MTU and 22 at 300 (`src/resource.rs`, `src/resource/sender.rs`). This is
  visible on the wire: on a link with a link MDU below 431 (an interface
  MTU below 500), an advertisement whose first segment does not fit now
  goes without its hashmap, and the receiver asks for it with `0xFE`.
  Python 1.6.2 receivers no longer fail with an `IndexError` at
  `RNS/Resource.py:506` on the second hashmap segment, including on a
  300-byte link, where a resource of up to 46 parts now takes its whole
  hashmap in one update. Where the largest
  stride-74 update does not fit, the MDU-derived stride stays, so Rust peers
  still complete such resources, which Python cannot, as it refuses to send
  an update larger than the link MTU (`RNS/Packet.py:245`).
  Receivers at 0.18.5 or earlier cannot ask for a hashmap left out of the
  advertisement: holding no map hash, they send an exhausted request with
  no last map hash, its four bytes left zero. The sender finds no part
  under it, resolves the part index to the end of its search window,
  which is not a segment boundary, and fails the transfer with
  `resource sequencing error` (for exactly 74 or 148 parts the index is a
  boundary past the hashmap and it fails with `resource HMU error`
  instead). It sends no cancel, so the old receiver waits out its own
  timeout, as it already does against Python senders on such links.
  Migration: upgrade receivers first. A 0.18.x sender still completes into this
  receiver, which takes the stride from an advertisement holding fewer
  hashes than the resource has parts, else from a short first segment zero
  update, else from the link as a sender would
  (`src/resource/receiver.rs`). A hashmap update
  reaching past the hashmap is still dropped without failing the transfer,
  now with a debug log naming the resource, segment, stride and the number
  of hashes dropped (`src/resource/receiver_parts/hashmap.rs`). The pinned
  Python fixture gains the fixed stride and the smallest link MTU that
  carries a full update. Pinned by the three test files named in the
  test-only Changed bullet on the hashmap stride.
- `discovery::announce::{stamp_workblock, stamp_value, stamp_valid}` are
  removed with no shim; the stamp math now lives in the new `stamp` module
  (`src/stamp.rs`), where a cost is a fractional `f64` and a stamp has two
  values. Discovery announces use that module too and follow RNS 1.6.2
  (`discovery/announce.rs`): the stamp is ground over the unexpanded
  workblock and checked against the fractional target, and a stamp over
  the 20-round workblock is still accepted on receive; the discovery
  entries below give the details.
  Migration: `stamp::stamp_workblock(material, rounds)` is unchanged for
  `rounds > 0` and returns the material itself for 0, where the old
  function returned an empty workblock; the old `stamp_value` is
  `stamp::stamp_value_legacy`, and the old
  `stamp_valid(stamp, cost, workblock)` is
  `stamp::stamp_value_legacy(workblock, stamp) >= cost`.
  `stamp::stamp_valid` takes an `f64` cost and checks Python 1.6.2's
  fixed-point target, which for an integer cost `c` admits the products
  with at least `c` leading zero bits plus the one product equal to
  `2^(256-c)`; the fractional `stamp::stamp_value` exceeds the integer
  value by up to 255/256. The rustdoc of all three says so. Pinned by
  `discovery/announce_tests.rs` (the 20-round workblock digest, the legacy
  value of the all-zero stamp, and the pinned Python 1.6.2 legacy-round
  discovery payload decoded with its value 17.1875, accepted at the
  default required value 16 and rejected at 18).
- `destination::AnnounceInfo` is `#[non_exhaustive]` and gains the public
  fields `stamp_value: Option<f64>` and `link_cost: Option<f64>`.
  `AnnounceInfo::app_data` no longer carries the 18-byte stamp
  block of a received RNS 1.6 announce whose stamp is valid at the required
  cost (`RNS/Identity.py:875-877`); an unstamped or under-stamped announce
  keeps its app data exactly as signed. Migration: outside the crate an
  `AnnounceInfo` can no longer be built with a struct literal or
  destructured without `..`; obtain one from
  `DestinationAnnounce::validate` or `validate_with_cost` and add `..` to
  patterns. A transport whose `StampPolicy` enforces,
  `StampPolicy::default()` included outside test harnesses, now drops a
  received announce with no stamp or a stamp below `destination_cost()`
  (`RNS/Identity.py:891-897`); `.enforce(false)` or `disabled()` admits it.
  Pinned by `rns_1_6_2_stamps_parts/announce_receive.rs` and
  `transport/tests_parts/announce_stamp_enforcement.rs`.
- `Destination::announce`, `announce_with_context`, `path_response` and
  `path_response_with_tag` keep their signatures but may return two new
  `RnsError` variants: `StampUnavailable` while `emit_stamp` is on and no
  stamp is set (a tag answered from the path response cache still returns
  the cached packet), and `AnnounceTooLarge { size, max }` when the
  announce, with the 16-byte transport id a relay inserts, would exceed the
  500-byte MTU (`RNS/Packet.py:240-243`). The size refusal applies with
  `emit_stamp` off too and is a much lower limit than before: only app data
  over the 262,144-byte packet buffer failed, with `RnsError::OutOfMemory`,
  where now an announce fails above 317 bytes of app data, 285 with a
  ratchet, 299 with a stamp and 267 with both. `Transport::try_send_announce`
  returns the new errors, `Transport::send_announce` logs them, at warn and
  `StampUnavailable` at debug, and sends nothing, and a local path response
  the transport cannot build,
  for example from app data set with
  `Transport::set_destination_announce_app_data`, is logged at warn and not
  sent where the transport panicked before (at debug when the error is
  `StampUnavailable`). `emit_stamp` is off on a new destination
  and the announce bytes are unchanged while it is. Migration: keep
  announce app data within those limits; a match on `RnsError` already
  needs a wildcard arm (`#[non_exhaustive]`), so handle `AnnounceTooLarge`
  where `OutOfMemory` was handled and `StampUnavailable` where emit is
  turned on. A transport whose policy emits turns `emit_stamp` on and
  grinds the stamp itself (next entry). Pinned by
  `destination_parts/announce_emit_tests.rs`,
  `transport/tests_parts/path_request_emit_refusal.rs`,
  `transport/tests_parts/two_transport_loopback_lifecycle.rs` and
  `rns_1_6_2_stamps_parts/announce_emit_usage_probe.rs`.
- A transport whose `StampPolicy::emits()`, `python_1_6_2()` and so
  `StampPolicy::default()` included outside test harnesses, now stamps its
  own announces. `register_destination`, `add_destination`, `send_announce`
  and `try_send_announce` turn the destination's `emit_stamp` on and raise
  its `target_value()` to the policy's `destination_value()` when that is
  higher; nothing turns it off or lowers it. Raising the target value drops
  a stamp the caller set below the policy's value and a new one is ground;
  at the default policy value of 25, the floor, nothing is dropped.
  Registering grinds a missing stamp in the background
  (`RNS/Destination.py:268-286`), on the blocking thread pool and never on
  an async worker, one grind at a time across destinations
  (`RNS/Transport.py:1520-1526`, `:1551-1563`) with `max_workers()` threads
  and in no guaranteed order, so the first announce of a destination can
  wait behind the grinds of other destinations, each about 2^25 hashes at the
  default value; without a storage root holding a usable stamp file (see
  the stamp persistence entry below) this repeats on every start.
  A grind waits at most 300 s for the grinds ahead of it; past that it is
  not started, a warning is logged and the waiting announce fails with
  `StampUnavailable`, where Python's single stamper has no such bound
  (`RNS/Transport.py:1551-1563`).
  Registering an address again while its grind runs joins that grind. The
  grind ends with the stamp set, cancelled by `Transport::stop` or dropping
  the transport (`stop`
  waits for it within its budget), or without a stamp when the grind or its
  task fails, it returns a stamp of the wrong length, the stamp no longer
  reaches a target value changed meanwhile, or it waited 300 s for its
  turn. A grind that ends cancelled is logged at debug, as Python logs an
  aborted grind; one that ends past a deadline, which announce grinds do
  not set, so only an injected grind can, is logged at warn. A grind that
  ends without a
  stamp is not retried: the destination announces nothing until a later
  `send_announce`, `try_send_announce` or shared-instance announce starts a
  new one. Deregistering a destination does not cancel its grind. Under a
  policy that does not emit nothing is ground, and a destination the caller
  set to stamp without a stamp still fails with `StampUnavailable`.
  `send_announce`, `try_send_announce`, the shared-instance client's
  registration announce and `announce_destinations_to_shared_instance` wait
  for the stamp and then send (`RNS/Destination.py:313-317`); a dropped
  `send_announce` or `try_send_announce` future still has its announce
  sent, with or without a grind, and a pending grind still sets its stamp
  on the destination, and of several announces waiting
  on one grind only the latest is sent, the others returning `Ok(())`
  (`RNS/Transport.py:1529-1531`). `try_send_announce` returns
  `StampUnavailable` when the grind ended without a stamp or the transport
  stopped before its result arrived. `announce_destinations_to_shared_instance`
  and the registration announce skip a destination that is no longer
  registered at the time the announce is built, after any stamp wait and,
  for the registration announce, its 0.25 s delay, where Python's
  registration thread announces whatever the registration state
  (`RNS/Transport.py:3403-3407`, at RNS 1.6.2). The re-announce sends
  nothing more once the transport stops during a wait, names the
  destination when a stamp wait's task fails, and sends the
  destinations that need no grind first and each of the others as its
  wait ends, so a grind no longer holds back destinations that are already
  stamped, while the grinds themselves still run one at a time.
  A path request for a local destination whose stamp is still grinding
  goes unanswered, and the requester has to ask again; Python queues the
  path response and sends it once the stamp is ready
  (`RNS/Transport.py:1530-1531`).
  `send_announce` and `try_send_announce` apply the same-second throttle of
  `RNS/Destination.py:299-311` to announces that are not path responses,
  under every policy, `StampPolicy::disabled()` included: an announce they
  are asked for in the same whole
  second as the destination's last announce or path response is deferred
  by 2.5 s and returns `Ok(())`, another while one is deferred is dropped
  with the new `RnsError::AnnounceThrottled`, and a deferred announce that
  later fails is logged, `AnnounceThrottled` and `StampUnavailable` at
  debug and anything else at warn; path responses are never throttled but
  count as
  the last announce. A shared-instance announce is a path response, so it
  is never throttled; one that is not sent is logged at debug for
  `StampUnavailable` and at warn otherwise. An announce made after the
  transport stops returns `StampUnavailable` and sends nothing, whether or
  not it needs a grind. An announce built directly with
  `SingleInputDestination::announce` is not throttled but still sets the
  timebase, where Python throttles inside `Destination.announce` itself.
  Two transports of this crate at their
  defaults, and enforcing Python 1.6.2 peers, now hear each other's
  announces. Migration: expect the first announce of a destination to wait
  for its grind, and behind the grinds of other destinations, on every
  start; keep announce app data within the stamped limits of
  299 bytes, 267 with a ratchet, since the 18-byte stamp block is now
  appended by default, unless the policy does not emit;
  space announces of one destination at least a second
  apart and handle `AnnounceThrottled` (a `match` on `RnsError` already has
  a wildcard arm), since the throttle applies under every policy,
  `StampPolicy::disabled()` included; run
  `StampPolicy::python_1_6_2().with_emit(false)` to keep the unstamped
  0.18.5 announce bytes while still enforcing received stamps, or
  `StampPolicy::disabled()` to neither stamp nor enforce; a valid stamp
  block is still stripped from received app data under every policy.
  Pinned by
  `transport/tests_parts/announce_emit_transport.rs` (a dropped
  `try_send_announce` that needs no grind still sent),
  `transport/tests_parts/announce_emit_throttle.rs` (an unsent throttled or
  stampless announce logged at debug),
  `transport/tests_parts/announce_emit_stop.rs` (an announce after a stop
  with a grind held and one that needs no grind, and a job aborted before
  its first poll),
  `transport/tests_parts/announce_emit_adversary.rs` (a dropped
  `send_announce` that alone starts the grind, and two Python 1.6.2
  transports exchanging an announce stamped only by the grind),
  `transport/tests_parts/announce_emit_seam.rs` (a grind returning a stamp
  of the wrong length, a stop during a shared-instance stamp wait, a grind
  holding the permit past another destination's wait, and a failed grind
  releasing the permit),
  `transport/tests_parts/two_transport_shared_instance_stamped_announce.rs`
  (a stamped destination re-announced while another's grind is held, and a
  registration announce skipped for a destination deregistered during its
  stamp wait)
  and `rns_1_6_2_stamps_parts/announce_emit_transport.rs` (the one real
  grind, between two transports on the Python 1.6.2 policy over TCP
  loopback, ignored by default; it runs only with `--ignored`, which the
  `verify.yml` `hil-pr` job does);
  `transport/tests_parts/announce_stamp_enforcement.rs` turns
  emission off for the test that announces a hand-built block, and the
  inbound flood of `transport/tests_parts/two_transport_loopback_lifecycle_probe.rs`
  sends built announces directly, since the throttle would drop most of it.
- A transport whose `StampPolicy` emits (`StampPolicy::default()` does,
  outside test harnesses) now grinds the X25519 key of every link
  request it sends as a stamp (`RNS/Link.py:319-325`, `:363-372`), at the
  link cost the destination announced, else `default_link_cost()` (12.5),
  clamped to `LINK_COST_CAP` (40), the highest cost a Python destination
  sets (`RNS/Destination.py:423`); a destination announcing a cost that
  high still gets `RnsError::StampUnavailable` once
  `link_stamp_timeout()` passes. `Transport::link` keeps its signature but
  returns later, once the key is found, and may return
  `RnsError::StampUnavailable` when the grind passes `link_stamp_timeout()`,
  fails or the transport stops first; nothing is sent and no link is kept
  then. It returns `RnsError::NoPath` when the path goes while it waits or
  grinds. The sync `Link::restart`
  and a request after a close keep a stamped link's ground key and log a
  warning, so the repeated request has the last one's packet hash, which a
  Python transport drops (`RNS/Transport.py:1960-1970`). A transport whose
  policy `enforces_link_requests()` drops a received link request whose key
  is not a stamp at the destination's `link_cost()`, with a debug log, and
  sends no proof (`RNS/Link.py:189-198`). `RnsError::StampUnavailable` now
  displays as `stamp unavailable` rather than `announce stamp unavailable`,
  as link requests return it too. Migration: handle `StampUnavailable`
  from `link`. A `match` on `RnsError` already has a wildcard arm.
  Re-request a stamped link with `Transport::restart_link`, not
  `Link::restart`. To accept unstamped link requests, set the
  destination's link cost to 0 or run `with_enforce_link_requests(false)`.
  To send plain ones to every destination, run `with_emit(false)`. To send
  plain ones only to destinations that announce no cost, run
  `with_default_link_cost(0.0)`. Match on the error kind, not its
  `Display` text.
  Pinned by `transport/tests_parts/link_request_stamped_emit.rs`,
  `transport/tests_parts/link_request_stamped_race.rs` and
  `transport/tests_parts/link_request_stamp_ingress.rs`.
- `resource::ResourceRequest` replaces its `hashmap_exhausted: bool` and
  `last_map_hash: Option<[u8; 4]>` fields with `hashmap: HashmapStatus`
  (`src/resource/request_wire.rs`), a new `#[non_exhaustive]` enum of
  `NotExhausted`, `Exhausted { last_map_hash }` and `Empty`, the three
  request forms of RNS 1.6.2 (`RNS/Resource.py:140-142`); `wants_hashmap()`
  is true for the last two. `decode` reads a `0xFE` first byte as `Empty`
  and, as Python does, any first byte other than `0xFF` and `0xFE` as
  `NotExhausted`. An exhausted request no longer falls back to a zero last
  map hash when none is given: the caller supplies `last_map_hash`, and a
  receiver with no last mapped hash sends `NotExhausted` and logs a warning
  instead. Migration: write `hashmap: HashmapStatus::NotExhausted`
  for `hashmap_exhausted: false, last_map_hash: None` and
  `hashmap: HashmapStatus::Exhausted { last_map_hash }` for
  `hashmap_exhausted: true, last_map_hash: Some(last_map_hash)`; where
  `hashmap_exhausted` was read, call `wants_hashmap()` or match on
  `hashmap` with a wildcard arm. `hashmap_exhausted: true,
  last_map_hash: None`, which encoded as `0xFF` followed by four zero
  bytes, has no equivalent: supply the last mapped hash in
  `HashmapStatus::Exhausted` or send `NotExhausted`. Pinned by
  `resource/tests_hmu_less.rs`
  and `rns_1_6_2_stamps_parts/resource_request_empty.rs`.
- `discovery::announce::encode_announce(interface, stamp_cost, options,
  encrypt)` and `encode_plain_announce(interface, stamp_cost, options)`
  take an `f64` cost and a `stamp::GrindOptions`, and return
  `GrindOutcome<Vec<u8>>`: the stamp is ground by `stamp::generate_stamp`
  over the unexpanded info hash (`RNS/Discovery.py:239-257`), honouring the
  options' cancel token and deadline, and the call blocks until the grind
  ends (`discovery/announce.rs`). `decode_announce` and
  `decode_plain_announce` take an `f64` required value and accept a stamp
  valid over the unexpanded workblock, else over the 20-round one
  (`RNS/Discovery.py:328-338`, `discovery/announce_parts/stamp_check.rs`).
  `DEFAULT_STAMP_VALUE` is the `f64` 16.0 and `WORKBLOCK_EXPAND_ROUNDS` is
  0, where they were the `u32` values 16 and 20. Migration: pass the cost as
  `f64` and `&GrindOptions::default()` (or options carrying a cancel token
  or deadline), call the encoder from `spawn_blocking` or a dedicated thread,
  and match `GrindOutcome::Found(payload)`, treating `Cancelled` and
  `DeadlineExpired` as no announce; pass the required value as `f64`; use
  `WORKBLOCK_EXPAND_ROUNDS_LEGACY` where the 20-round count was meant.
  Pinned by `discovery/announce_tests.rs` (the grind over the unexpanded
  workblock, the cancelled grind, and the pinned Python 1.6.2 unexpanded
  and legacy payloads decoded with their fractional values) and
  `rns_1_6_2_stamps_parts/discovery_python_verify.rs`.
- `discovery::announce::DiscoveryAnnounceError` is `#[non_exhaustive]` and
  no longer derives `Clone`, `Copy`, `PartialEq` or `Eq`, and is no longer
  `UnwindSafe` or `RefUnwindSafe`, since the new `Grind` variant carries a
  `GrindError` that can hold a `std::io::Error` (`discovery/announce.rs`,
  `stamp_parts/grind.rs`). It gains
  `Grind(GrindError)`, for a cost `stamp::generate_stamp` refuses, and
  `EncryptionFailed`, which an `encrypt` closure returning `None` now
  reports in place of `DecryptionFailed`; `StampGenerationExhausted` is
  removed, as the grind no longer gives up after a fixed number of rounds.
  Migration: add a wildcard arm to a `match` on the error, compare it with
  `matches!` rather than `==`, move or borrow it where it was copied or
  cloned, wrap it in `std::panic::AssertUnwindSafe` where it crosses
  `catch_unwind`, and handle `EncryptionFailed` where an encryption failure
  was handled as `DecryptionFailed`. Pinned by `discovery/announce_tests.rs`.
- `discovery::announce::DiscoverableInterface` gains the public fields
  `destination_cost: f64` and `pr_cost: f64`, the announce and path request
  stamp costs the announcing transport requires, packed quantized under
  keys `0xFB` and `0xFA` (`RNS/Discovery.py:172-173`,
  `discovery/announce_parts/wire.rs`). Migration: set both in a struct
  literal, to the costs of the transport's `StampPolicy`
  (`destination_cost()` and `pr_cost()`). Pinned by
  `discovery/announce_tests.rs`.
- `discovery::DiscoveredInterface::value` is an `f64`, the fractional stamp
  value of RNS 1.6.2, where it was a `u64`, and the record gains
  `dst_cost: Option<f64>` and `pr_cost: Option<f64>`, the quantized costs
  the announce carried or `None` when it carried none
  (`RNS/Discovery.py:356-357`, `src/discovery.rs`). A record stored with an
  integer value still loads, with both costs `None`; the store lists
  records of equal status by the fractional value. Migration: read `value`
  as `f64` and set `dst_cost` and `pr_cost` in a struct literal. Pinned by
  `discovery/announce_tests.rs` and `src/discovery.rs`.
- `discovery::lifecycle::AutoconnectInterfacePolicy` gains the public
  fields `destination_value: f64` and `pr_value: f64`, the highest announced
  costs auto-connected, and no longer derives `Eq` or `Default`; its
  `Default` is written out and sets them to `stamp::DESTINATION_VALUE` and
  `stamp::PR_VALUE`, as Python compares with `Transport.DESTINATION_VALUE`
  and `PR_VALUE` (`RNS/Discovery.py:815-826`, `discovery/lifecycle.rs`).
  Migration: add the two fields to a struct literal or spread
  `..AutoconnectInterfacePolicy::default()`, and compare policies with
  `PartialEq`. Pinned by `discovery/lifecycle_tests.rs`.
- `discovery::lifecycle::plan_autoconnect_with_policy`, and so
  `plan_autoconnect`, auto-connects only a record whose `transport` is
  true, then, unless `allow_unverified` is set, only RNS 1.6.1 or later,
  where it took any RNS 1.5.2 or later and did not look at `transport`
  (`InterfaceDiscovery.autoconnect_qualified`, `RNS/Discovery.py:793-802`);
  a record announcing a destination or path request cost above the
  policy's values is not auto-connected either (`discovery/lifecycle.rs`).
  Migration: set `allow_unverified` to keep auto-connecting older or other
  implementations, and raise `destination_value` or `pr_value` to accept
  higher announced costs; a non-transport node is never auto-connected.
  Pinned by `discovery/lifecycle_tests.rs`.
- `discovery::InterfaceDiscoveryStore::observe` refuses a
  `TCPClientInterface` record with an `InvalidData` error and `list` skips
  and deletes one stored before, since the types it stores now equal
  Python's `InterfaceDiscovery.DISCOVERABLE_TYPES`
  (`RNS/Discovery.py:494`, `:565`, `:607`, `src/discovery.rs`). A
  `TCPClientInterface` announce still decodes. Migration: none to keep
  Python's behaviour; a consumer that wants such a record keeps the
  `DiscoveredInterface` that `decode_announce` returns rather than reading
  it back from the store. Pinned by `src/discovery.rs`.
- `discovery::lifecycle::InterfaceDiscoveryLifecycle` loses
  `initial_autoconnect` and `initial_autoconnect_ran`. Nothing in the crate
  called them since the discovery worker runs Python's initial auto-connect
  pass itself (`connect_discovered`, `RNS/Discovery.py:745-753`,
  `src/discovery/autoconnect.rs`). Migration: start discovery with
  `DiscoveryClientOptions::with_autoconnect_discovered_interfaces` and
  `Transport::start_interface_discovery`; the worker connects stored
  transport records up to the maximum, as Python does. Pinned by
  `discovery/lifecycle_tests.rs` and
  `transport/tests_parts/interface_discovery_autoconnect.rs`.
- `destination::request::FrameDecodeError::RequestedAtNotF64` is removed.
  `RequestFrame::decode` no longer returned it once it read `requested_at`
  from any msgpack number (see Changed); a `requested_at` that is not a
  number is refused with `RequestedAtNotNumeric`
  (`destination/request/frame.rs`). Migration: match
  `RequestedAtNotNumeric` where `RequestedAtNotF64` was matched. Pinned by
  `tests/request_frame_wire.rs`.
- `transport::AnnounceEvent::app_data` carries the app data with the
  stamp stripped: for a received RNS 1.6 announce whose stamp is valid at
  the policy's `destination_cost()`, the 18-byte stamp block is no longer
  at its end, so a subscriber such as an LXMF client sees the app data the
  sender signed before stamping, as Python's announce handlers do
  (`RNS/Identity.py:875-877`, `RNS/Transport.py:2908-2915`,
  `transport/announce.rs`). The event carries neither the stamp value nor
  the announced link cost. Migration: read the link cost with
  `Transport::remote_link_cost`, or validate the announce packet with
  `DestinationAnnounce::validate_with_cost` and read
  `AnnounceInfo::stamp_value` and `link_cost`; stop cutting a stamp off
  `app_data`. Pinned by
  `transport/tests_parts/announce_stamp_enforcement.rs`.

### Added

- The `stamp` module (`src/stamp.rs`, `stamp_parts/tab.rs`,
  `stamp_parts/cost.rs`, `stamp_parts/target.rs`, `stamp_parts/value.rs`),
  the network stamp math of Python Reticulum 1.6.2
  (`RNS/Stamps.py:45`, `:91-273`, `:855-952`): `COST_FP`, `COST_FP_BITS`,
  `MANTISSA_BITS`, `STAMP_COST_CAP` and `MAX_COST_FP`, with the `TAB`
  mantissa table copied from `RNS/Stamps.py:864-907` and its digests kept
  crate-private; `cost_to_fp`, `cost_from_fp`, `quantize_cost`,
  `fp_to_bytes`, `fp_from_bytes`, `cost_to_bytes` and `cost_from_bytes`;
  `target_from_fp`, `target_from_cost` and the `#[non_exhaustive]` `Target`
  (`Unbounded`, the `2^256` target of cost 0, or `Bounded` 32 big-endian
  bytes, with `admits` and `to_be_bytes`), compared as 256-bit big-endian
  integers without a bigint dependency; `stamp_workblock(material,
  expand_rounds)`, which returns the material for 0 rounds as network
  stamps use it and the legacy HKDF expansion otherwise, growing per
  round from a reservation of at most 1 MiB, with its rustdoc stating the
  `256 * expand_rounds` bytes and HKDF rounds a caller must bound; the
  fractional `stamp_value`, the integer
  `stamp_value_legacy` and `stamp_valid`, each pure function and `Target`
  method `#[must_use]`. Peer input never panics: where Python raises on a
  NaN or infinite cost, `cost_to_fp` maps negative infinity to 0 and NaN
  and positive infinity to the cap, so a NaN required cost fails closed
  to the hardest target rather than admitting every stamp.
  `cost_to_bytes` and `quantize_cost` encode NaN as the cap, and where
  Python asserts on a fixed-point cost above the cap, `target_from_fp`
  returns `None`. The fixture
  `crates/libs/test-support/fixtures/rns_1_6_2_stamps.json` is written by
  `tools/scripts/generate_rns_1_6_2_stamp_vectors.py --reference <checkout>`
  from the pinned 1.6.2 checkout and re-checked with `--check`; its
  `--verify <records.json>` mode runs the 1.6.2 validator on Rust-made
  bytes. The generator needs Python 3.9 or newer, records the interpreter
  that wrote the fixture (carried, not compared, by `--check`), bounds its
  stamp search, refuses duplicate vector names and a cost-0 link target,
  and slices the announce ext payload and random hash from the packet
  Python built. Pinned by `tests/rns_1_6_2_stamps.rs` (all 208 Python-computed
  stamp vectors on workblock, fixed-point cost, cost bytes, quantized cost,
  target, fractional and integer value and validity, including costs 0,
  12.5, 15.8, 16, 23.5, 25.0, 40 and 100; the sampled targets; and the
  shape of the announce, path request, link request, `.dstamp`, discovery
  and resource request groups later changes consume, with the costs, the
  announce ext's low-byte-first link cost and the resource request's
  `HASHMAP_IS_EMPTY` byte read from the fixture),
  `stamp_parts/tests.rs` (the `TAB` assertions of `RNS/Stamps.py:909-913`,
  non-finite inputs failing closed, with NaN at the cap's target and
  encodings, above-cap
  inputs, and at least 80 chosen products run through Python's own value
  code), `rns_1_6_2_stamps_parts/python_verify.rs` (ignored without the
  checkout: Rust stamps searched within `1 << (ceil(cost) + 6)`
  candidates accepted and an understamped one, found within the same
  bound, rejected by the pinned Python validator),
  `tests/rns_1_6_2_stamps_probe.rs` (cost 0, clamping to the cap's
  single-bit target, above-cap peer cost bytes and workblock rounds;
  ignored without the checkout: fresh edge inputs equal in Rust and the
  pinned Python module imported from the checkout, with stamps searched
  within the same bound, empty material expanded included, the `--verify`
  dispatcher refusing unknown kinds and understamped records, and
  `--check` rejecting a hand-edited fixture) and
  `tests/rns_1_6_2_stamps_sweep.rs` (ignored without the checkout: every
  capped fixed-point target, every two-byte cost encoding, every half step
  of the cost rounding and thousands of drawn stamps equal in Rust and the
  pinned Python module).
- A blocking stamp grinder in the `stamp` module (`stamp_parts/grind.rs`,
  `stamp_parts/grind_key.rs`), Python Reticulum 1.6.2's `generate_stamp`
  and `generate_stamped_key` (`RNS/Stamps.py:282-326`, `:331-360`,
  `:394-423`): `generate_stamp(material, cost, expand_rounds, length,
  &options)` returns a 14-byte network or 32-byte discovery stamp (the
  `#[non_exhaustive]` `StampLength`, with `StampLength::bytes`) with its
  `stamp_value`, each worker drawing one random stamp and counting
  through its trailing 8 bytes, and `generate_stamped_key(material, cost,
  &options)` a random X25519 `StampedKey` whose public key is the stamp,
  with the secret, public key and value behind accessors, a `Debug` that
  omits the secret and no `Clone`; a `StampedKey` is an X25519 key only,
  never an Ed25519 signing key (`RNS/Stamps.py:391-393`).
  `generate_stamped_key` uses `material` directly as the workblock, with
  no expansion. `GrindOptions` (private fields, a `GrindOptions::default`
  of one worker per available CPU clamped to 1 through the public
  `MAX_WORKERS` of 256, one worker when the count cannot be read,
  `with_max_workers` clamping to the same range, the `max_workers`,
  `deadline` and `cancel` getters, `with_deadline`, `with_cancel`) and the
  cloneable `CancelToken` (`CancelToken::new`, `cancel`, `is_cancelled`)
  bound the work; both calls block on scoped worker threads, return at
  once when the options already say stop, check cancel and deadline every
  1024 hashes or 8 keys, stop every worker once one finds a result, and
  return the `#[non_exhaustive]` `GrindOutcome`
  (`Found`, `Cancelled`, `DeadlineExpired`) or the `#[non_exhaustive]`
  `GrindError` (`InvalidCost`, `Spawn`, `WorkerPanicked`); `InvalidCost`
  covers NaN and a cost outside `0..=STAMP_COST_CAP`, where Python raises
  `ValueError`, `Spawn` means no worker thread started (a later spawn
  failure is logged at warn and the grind goes on with the started
  workers), and every worker panic is logged at error with the worker
  index and message, even when another worker found a result. The
  rustdoc says to call them from
  `tokio::task::spawn_blocking` or a dedicated thread. `generate_stamp`
  also checks cancel and deadline before each workblock expansion round.
  The rustdoc of `GrindOptions::default` and `generate_stamp` says a grind
  at an unreachable cost with default options never returns unless the
  caller sets a deadline or keeps a clone of the token it passes to
  `with_cancel`, and that of `generate_stamped_key` says expanding the
  material with `stamp_workblock` runs outside the grind's cancel and
  deadline.
  Pinned by
  `stamp_parts/grind_tests.rs` (a cost-16 network stamp, a cost-12 stamp
  on four workers, a 20-round discovery stamp and a cost-12.5 key that
  validate with `stamp_valid`, cancel and deadline stopping both grinds
  within 100 ms, a cancel stopping a 200,000-round workblock within
  100 ms, an already cancelled token, 0 and `usize::MAX` workers clamped
  without spawning them, the `deadline` and `cancel` getters, a panicking
  worker as `WorkerPanicked`, the
  logged panic message of `&str` and `String` payloads, the exact `Debug`
  shape in `stamped_key_debug_omits_the_secret`, invalid costs as errors,
  and a `current_thread` Tokio runtime that keeps ticking while a grind
  runs on `spawn_blocking`), `rns_1_6_2_stamps_parts/grinder.rs` (from outside
  the crate: inclusive cost bounds, cost 0 found at once, stamps and keys
  that differ run to run, one token stopping a stamp and a key grind
  within 100 ms, a past deadline, a NaN required cost admitting no stamp;
  ignored without the checkout: grinder stamps and a stamped key accepted
  by the pinned Python validator) and `rns_1_6_2_stamps_parts/usage_probe.rs`
  (consumer patterns: a reported value equal to `stamp_value` at a
  fractional cost, a ground key usable for X25519 Diffie-Hellman, a
  cancelled token that stays cancelled across grinds and clones, a
  deadline stopping a one-worker key grind, and a grind on
  `spawn_blocking` under a `current_thread` runtime cancelled from async
  code, worker counts clamped to 1 through 256, NaN encoded as the cap's
  cost bytes and quantized cost, and a cancel and a deadline each stopping
  a grind within 100 ms while its 200,000-round workblock is still
  expanding) and `rns_1_6_2_stamps_parts/usage_probe_isolation.rs`
  (`cancelling_one_token_leaves_an_independent_grind_running` and
  `one_options_value_serves_back_to_back_grinds`). Every test grind runs
  on at most four workers, each grind
  that finds a result or waits for a cancel carries a 30 s deadline, so a
  regression fails instead of hanging, and the tests that time a stop
  take one shared lock per test binary (in `grind_tests.rs` and in
  `rns_1_6_2_stamps.rs`) so they never run at once. `stamp_parts/tests.rs` pins
  `StampLength::Discovery` to the discovery `STAMP_SIZE` and
  `StampLength::Network` to 14 bytes.
- `stamp::StampPolicy` (`src/stamp_parts/policy.rs`), the stamp settings
  of Python `Transport` at RNS 1.6.2 (`RNS/Transport.py:192-206`): private
  fields behind getters and consuming builders. `StampPolicy::python_1_6_2()`
  enforces and emits every stamp with Python's default costs (destination
  cost 23.5 and value 25.0, path request cost and value 15.8, default link
  cost 12.5), 15 s link and path request stamp timeouts and one grind
  worker per available CPU clamped to 1 through `MAX_WORKERS`;
  `StampPolicy::disabled()` emits and enforces nothing and keeps the
  costs; `enforce(bool)` sets both enforcement flags and leaves emission
  alone, and `with_enforce_link_requests` and `with_emit` set one flag
  each. The cost and value builders return the new `#[non_exhaustive]`
  `StampPolicyError::InvalidCost { setting, value }` for NaN, infinite,
  negative and above-`STAMP_COST_CAP` values instead of clamping them, the
  variant itself `#[non_exhaustive]` so a destructure outside the crate
  ends in `..` and a later field is an additive change,
  `setting` being the new `#[non_exhaustive]` `StampCostSetting` that names
  the builder, shown in the message as, for example, `path request value`;
  `with_default_link_cost` clamps finite costs to the new `LINK_COST_CAP`
  of 40 like `Destination.set_link_cost` (`RNS/Destination.py:423`) and
  returns `StampPolicyError::InvalidLinkCost` for NaN and infinities;
  `with_max_workers` clamps like `GrindOptions`, and the timeout builders
  raise anything below the new `MIN_STAMP_TIMEOUT` of 20 ms to it
  (`RNS/Reticulum.py:575`). `StampPolicy::default()` is `python_1_6_2()`.
  Pinned by `stamp_parts/policy_tests.rs` (the 1.6.2 defaults, the
  `disabled` flags, `enforce(false)` keeping emission, every rejected and
  clamped value, and `StampPolicy::default()` equal to `disabled()` in the
  crate's unit tests, and the setting each rejection names) and
  `rns_1_6_2_stamps_parts/policy_default.rs`
  (`StampPolicy::default()`, `TransportConfig::default()` and
  `TransportConfig::new` yield `python_1_6_2()` without the
  `test-harness-legacy-stamps` feature, and a rejection destructured
  outside the crate) and `rns_1_6_2_stamps_parts/policy_invalid_cost.rs`
  (every cost setter's rejection naming its setting and value outside the
  crate, the accepted bounds, and the first failure in a chained builder).
- `TransportConfig::set_stamp_policy`, `stamp_policy`, `set_storage_path`
  and `storage_path` (`transport/config.rs`): the config stores a
  `StampPolicy`, `StampPolicy::default()` unless set, and an optional
  Reticulum storage root under which stamps belong at
  `<root>/stamps/<hex>.dstamp`. Received announces read the policy (see
  the received announce stamps entry below), and the announce emitter
  reads the root for stamp files (see the stamp persistence entry below);
  no path request or link path reads either yet. Pinned by the `transport/config.rs` unit tests
  (`stamp_policy_defaults_and_setter_round_trip`,
  `storage_path_is_unset_until_configured`).
- The `test-harness-legacy-stamps` cargo feature, for test harnesses
  only: it makes `StampPolicy::default()` return `disabled()`
  (`src/stamp_parts/policy.rs`), turning stamp emission and enforcement
  off for every transport in the build that does not set a policy.
  `reticulumd`, `rns-tools` and `lxmf-runtime` enable it from their
  `[dev-dependencies]` only, and their production transports pin
  `StampPolicy::disabled()` explicitly (the reticulumd daemon transport,
  `rncp_parts/network.rs`,
  `rngit_parts/network.rs`, `rngit_parts/native_client.rs`,
  `rnsh_parts/network.rs`, `independent_interop_node/node.rs`). A
  `[dev-dependencies]` feature
  is still active in any build of the package that compiles dev targets
  and is unified into this library across a `cargo test --workspace` run,
  so stamp-exercising tests construct an explicit policy.
- Received announce stamps (`RNS/Identity.py:840-897`).
  `DestinationAnnounce::validate_with_cost(packet, Option<f64>)` checks
  the destination hash and the signature over the whole app data, then the
  stamp block at the required cost (`None` means 23.5, the new
  `stamp::DESTINATION_COST`; `0.0` accepts any known-format block, and a
  NaN, negative or above-`STAMP_COST_CAP` cost returns
  `RnsError::InvalidArgument`): the stamp material is the destination hash,
  the 64-byte announced key (built from the parsed X25519 and Ed25519 keys)
  and the name hash, used as an unexpanded
  workblock; a valid stamp is stripped from `AnnounceInfo::app_data` and
  its announced link cost kept in `link_cost` (a block that is the whole app
  data leaves an empty slice where Python gives `None`), and `stamp_value` carries
  the value of any known-format block, valid or not, as Python's
  `dst_value` (`:873`, `:931`). `DestinationAnnounce::validate` keeps its
  signature and checks at 23.5. `AnnounceInfo::stamp_status()` returns the
  new `#[non_exhaustive]` `destination::AnnounceStampStatus` (`Unstamped`,
  `Insufficient(value)`, `Valid`). The block decoder is public and pure:
  `stamp::AnnounceStampExt::from_app_data` reads the last
  `stamp::ANNOUNCE_EXT_LENGTH` bytes, requires the `ANNOUNCE_EXT_MARKER`
  byte `0xC1`, a clear extended bit and a link cost (fraction byte, then
  integer byte) at or below `STAMP_COST_CAP`, and never panics;
  `AnnounceStampExt::split_app_data` also returns the app data before the
  block. A set extended bit or an above-cap link cost counts as unstamped,
  so such an announce is dropped under enforcement. The new
  `announce_stamp_ext_decode` target of `crates/libs/rns-transport/fuzz`
  drives `split_app_data` on arbitrary bytes and checks both outcomes: a
  decoded block matches its bytes, and an input reported unstamped lacks
  the marker, sets the extended bit or announces an above-cap cost. The
  fuzz campaign script and runbook list it, and the stable
  `fuzz_smoke_request_frames_and_advertisement_decoders_do_not_panic` smoke
  test runs the same oracle over its corpus and fixed-pattern blocks. Every announce the transport
  receives (`transport/announce.rs` before the queue, on dequeue and on
  release from the ingress hold, through
  `transport/announce_parts/stamp_admission.rs`) is validated at the
  policy's `destination_cost()`; when the policy `enforces()` an unstamped
  or under-stamped announce is dropped with a debug log naming the
  destination and the reason, before it touches any table; before the
  queue that drop comes ahead of the ingress announce limiter, in Python's
  order (`RNS/Identity.py:891-897`), so a stamp drop neither counts against
  the interface's ingress burst nor records a protocol violation; a policy that
  does not enforce admits it with its app data unchanged. Should the
  validator ever refuse the policy's own `destination_cost()` with
  `RnsError::InvalidArgument` (the `StampPolicy` builders keep it in
  range), the announce is dropped with an error log naming the cost as a
  configuration fault, and no protocol violation is recorded against the
  interface it arrived on. A cached path
  announce restored from disk is still checked by `DestinationAnnounce::validate`
  but never dropped for its stamp, as Python restores without validating
  (`RNS/Transport.py:579-600`). The new `Transport::remote_link_cost`
  (`transport/announce_parts/remote_link_costs.rs`) returns the link cost
  of a destination's latest accepted announce with a valid stamp, like
  `Identity.recall_link_cost` (`RNS/Identity.py:202-211`). An announce
  records its cost only after the signature, blackhole and identity-drift
  checks pass, which `process_announce` already runs first, and only when
  its path is accepted or the destination already has a path or an output
  destination: path responses and refused path refreshes of a known
  destination record, and a refused announce for an unknown destination
  inserts nothing. The cost is cleared by such an
  announce without a valid stamp (`Identity.remember`,
  `RNS/Identity.py:109-124`) and by `deregister_destination`, kept in
  memory only where Python persists it. Otherwise one rule keeps a cost
  while its destination has a path or a registered output destination,
  and an announce whose path is accepted registers the output destination.
  The rule is written once and
  applied at every site that removes a path or sweeps the costs:
  `expire_path`, `expire_paths_via`, `expire_paths_for_identity` (run by
  `set_identity_blackholed`), `handle_link_table_cleanup`,
  `handle_check_links`, the path table clear on a shared-instance
  disconnect and the periodic `handle_cleanup`. Each forgets the cost only
  when neither is left. The stored cost is the announced
  one, anywhere in `0.0..=100.0` (`STAMP_COST_CAP`); a caller grinding a
  link request stamp clamps it to `LINK_COST_CAP` first, as the
  `Transport::remote_link_cost` rustdoc says. The fixture generator adds the
  announce cases `understamped`, `extended-flag`, `lxmf-msgpack` and
  `over-cap` (a link cost integer byte of `0x65`, 101, above the cap with
  the extended bit clear, which Python reads as unstamped) and records, per
  case, Python's app data (`null` for `None`, `""` for empty bytes), stamp
  value and link cost without enforcement. Pinned by
  `rns_1_6_2_stamps_parts/announce_receive.rs`
  (every Python announce case at the fixture's required cost: app data,
  stamp value, link cost and status equal Python's, the status read from
  Python's enforced verdict; valid stamps stripped
  back to the signed app data, LXMF msgpack app data intact, the required
  cost deciding the strip, `0.0` stripping any known-format block, an
  invalid required cost refused and the cap accepted, `None`, `validate`
  and `DESTINATION_COST` giving the same app data, stamp value, link cost
  and status), `stamp_parts/announce_ext_tests.rs` (the block length
  pinned to Python's 18 bytes; the
  Python block decoded and split from its app data; the flags byte ignored;
  short, unmarked,
  extended and above-cap blocks unstamped), `destination/tests.rs` (a block copied from another
  destination is not stripped) and
  `transport/tests_parts/announce_stamp_enforcement.rs` (with
  `python_1_6_2()` the unstamped, understamped, extended-flag and over-cap
  announces
  refused before the queue, on handling and on release from the ingress
  hold with nothing learned, the stamped one admitted and accepted
  stripped with its link cost recorded; with
  `enforce(false)` unstamped and understamped announces accepted with
  unchanged app data; `disabled()` still stripping a valid stamp and
  recording its link cost; the link cost recorded for a path response and
  for a replay whose path is not accepted, and not recorded for a refused
  announce of a destination with no path or output destination; a stamp
  drop before the queue recording no protocol violation while a bad
  signature still records one; a valid stamp stripped from an announce
  this crate built with a ratchet, under announce cost `0.0`; cleared by
  `deregister_destination` and by the periodic cleanup once no path or
  output destination remains; an unstamped cached announce restored under
  `python_1_6_2()`) and `transport/tests_parts/remote_link_cost_retention.rs`
  (`expire_path`, `expire_paths_via`, a shared-instance disconnect and a
  stale path removed by `handle_cleanup` keep the cost of an output
  destination and forget it once none is left; `expire_paths_via` for an
  unrelated transport keeps it),
  `transport/tests_parts/remote_link_cost_retention_sites.rs`
  (`set_identity_blackholed` keeps the cost of the output destination whose
  path it removes, and leaves the path and cost of a destination with none;
  the path expiries of `handle_link_table_cleanup` and `handle_check_links`
  keep the cost of an output destination and forget it once none is left),
  `transport/announce_parts/stamp_admission.rs` (only an out-of-range cost
  refused as an argument is a policy fault) and
  `tests/announce_stamp_receive_usage_probe.rs` (over real TCP an enforcing
  listener learns the Python stamped announces stripped with their link
  cost and drops the unstamped, understamped, extended-flag and over-cap
  ones, then learns the valid stamped announce sent after each on the same
  stream, a non-enforcing one learns them as signed; a tampered stamp byte
  fails the signature; the known-format rule at cost 0; a Rust-signed
  random stamp insufficient at the default cost and kept; hostile tails
  never panic; a later unstamped announce and `deregister_destination` clear the
  link cost; ignored without the checkout: a live Python 1.6.2 announce
  learned stripped under enforcement, and a low-value one dropped) and
  `tests/announce_stamp_receive_robustness_probe.rs` (over real TCP a valid
  stamp stripped with its link cost under enforcing, non-enforcing and
  disabled policies; truncated, tampered, unstamped, understamped and
  garbage frames on one stream dropped under enforcement without taking the
  interface down, and the next valid stamped announce on that stream still
  learned stripped with its link cost).
- `stamp::cost_in_range(cost)` (`stamp_parts/cost.rs`): whether a stamp cost
  lies in `0.0..=STAMP_COST_CAP`, false for NaN. `StampPolicy`'s cost
  builders, `stamp::generate_stamp`, `DestinationAnnounce::validate_with_cost`
  and the transport's policy cost fault check all use it. Pinned by
  `stamp_parts/tests.rs`.
- Announce stamps on the sending destination (`RNS/Destination.py:348-435`).
  `SingleInputDestination::set_emit_stamp(true)` appends the 18-byte block
  `0xC1 | 0x00 | stamp | link cost fraction | link cost integer` to the end
  of the announce's app data before signing (the block alone when there is
  no app data); `emit_stamp()` reads the flag, off by default.
  `set_stamp([u8; 14])` sets the stamp, refused with the new
  `RnsError::InvalidStamp` unless valid for `stamp_material()` (destination
  hash, 64-byte public key and name hash, the material the receive check
  uses) at `target_value()`; `stamp()` reads it.
  `set_target_value(f64)` clamps to `25.0..=100.0` and drops a held stamp
  below the new value; `target_value()` defaults to the new
  `stamp::DESTINATION_VALUE` (25.0). `set_link_cost(f64)` clamps to
  `0.0..=LINK_COST_CAP` (40); `link_cost()` defaults to the new
  `stamp::DEFAULT_LINK_COST` (12.5). Both setters return
  `RnsError::InvalidArgument` for NaN and leave the value unchanged, where
  Python clamps NaN to a bound picked by argument order.
  `stamp::AnnounceStampExt::new(stamp, link_cost)` and `to_bytes()` encode
  the block, holding the link cost quantized so a decoded block equals the
  encoded one. Pinned by `destination_parts/announce_emit_tests.rs` (the
  stamped bytes equal the fixture's Python 1.6.2 announces),
  `stamp_parts/announce_ext_tests.rs` and the ignored
  `rns_1_6_2_stamps_parts/announce_emit_python.rs`, which has the pinned
  Python 1.6.2 `Identity.validate_announce` accept Rust announces through
  the generator's new `--verify` kind `announce`, and the ignored
  `rns_1_6_2_stamps_parts/announce_emit_python_rebuild.rs`, which has the
  pinned Python 1.6.2 `Destination._announce` rebuild live Rust announces
  byte for byte (`rns_1_6_2_stamps_parts/python_rebuild_announce.py`), emit
  off and on.
- `RnsError::AnnounceThrottled`, returned by `Transport::try_send_announce`
  for an announce built in the same second as the destination's last one
  while an earlier such announce is already deferred
  (`RNS/Destination.py:299-300`). Pinned by
  `transport/tests_parts/announce_emit_throttle.rs`.
- A cache of up to 384 announces dropped before the queue for their stamp,
  signature or destination hash (`RNS/Identity.py:709-722`, `:757-778`):
  a repeat is refused without being validated again, an announce cached
  for an insufficient stamp is validated again once its stamp value meets
  the policy cost, keeping its entry and its place until it validates, and
  an accepted announce forgets its entry (`RNS/Identity.py:700`). The
  policy cost is fixed per transport, so that re-check happens only if the
  required cost drops, which it does not today. The key is
  the packet hash together with the ratchet flag, so a copy with the flag
  flipped cannot poison the announce it was made from; Python keys by the
  packet hash alone. A replay of a cached invalid signature records no
  protocol violation, as Python's cache hit returns with no penalty, so a
  flood of one bad packet counts against its interface once. Policy cost
  faults and blackholed identities are not
  cached. Pinned by `transport/announce_parts/invalid_announces.rs` (the
  oldest entry evicted past 384, a re-recorded key kept in place with its
  new kind, the re-validation rule and the ratchet flag in the key) and
  `transport/tests_parts/announce_stamp_enforcement.rs` (a dropped
  announce's replay logged once, a cached entry dropping a later valid copy
  unchecked, a flag-flipped forgery leaving the genuine announce accepted,
  replays of a bad signature recording one protocol violation, and a cached
  insufficient stamp refused below the cost, accepted through
  `admit_announce_before_queue` at it and then forgotten).
- The stamp fixture generator adds the Python 1.6.2 `ratcheted-stamped`
  announce case with each case's ratchet
  public key (`null` without one), and keeps ratchets out of storage both
  when it builds the vectors and when `--verify` validates announces, where
  Python would otherwise write `/ratchets` (`RNS/Identity.py:563-578`), with
  `--check` output unchanged. Pinned by
  `rns_1_6_2_stamps_parts/announce_receive.rs` (the ratchet parsed before
  the stamp block, which is stripped, and the stamp valid at the fixture
  cost and at cost zero).
- Announce stamps persist under the `TransportConfig::set_storage_path`
  root (`transport/announce_emit_parts/stamp_store.rs`): before a grind
  the transport loads `<root>/stamps/<hex>.dstamp` and adopts its stamp
  when it still reaches the destination's target value, and after a grind
  whose stamp the destination accepts it writes the file in Python 1.6.2's
  layout (`RNS/Stamps.py:961-1023`). A file that is unreadable, has another
  version, a stamp of the wrong length or one below the target is named in
  a warning and overwritten by the next ground stamp; a directory at the
  stamp path is not replaced. A failed write, onto such a directory
  included, warns and keeps the stamp in memory. Without a root no file is
  read or written.
  `reticulumd` passes its Reticulum storage root, which stays unused while
  its stamp policy emits nothing. The stamp fixture generator's `--verify`
  gains a `dstamp` kind that loads the file bytes with
  `RNS.Stamps.load_destination_stamp`. Pinned by
  `transport/tests_parts/announce_emit_stamp_store.rs` (a Python-written
  file adopted without a grind, the encoding byte-identical to the
  fixture file, a missing file ground and written in Python's key order,
  no file touched without a root, an unwritable root warning),
  `announce_emit_stamp_store_discard.rs` (garbage, version 2, no version,
  no stamp, a msgpack array, an empty file, trailing bytes after the map,
  a stamp as a msgpack str or an int array, a file over the 1024-byte read
  cap, a 13-byte stamp and an under-target stamp each warned about,
  reground once and overwritten), `announce_emit_stamp_store_more.rs` (a
  float `v` of 1.0 adopted without a grind, a directory and on Unix a FIFO
  at the stamp path refused as not a regular file without opening it, the
  directory left in place with a warning that the ground stamp was not
  stored, the file written 0600 in a 0700 stamps directory on Unix, a
  ground stamp the destination refuses not written) and
  `announce_emit_stamp_store_python.rs`
  (a Rust-written file loaded by the pinned Python 1.6.2
  `load_destination_stamp`; ignored by default, as it needs the pinned
  Python checkout).
- RNS 1.6.2 path request stamps. The public `stamp::PathRequestStampExt`
  encodes, splits and validates the 16-byte `0xC1 | flags | stamp` block
  a stamped path request carries after its tag
  (`RNS/Transport.py:3939`, `:4191-4232`), with the
  `PATH_REQUEST_*_LENGTH` constants and `PATH_REQUEST_EXT_MARKER`.
  Received path requests are taken only at 32, 48 or 64 bytes, and an
  enforcing policy drops one whose stamp is missing or below `pr_cost`
  (`RNS/Transport.py:2172-2232`). Every path request the transport writes
  carries its identity hash in the body; the request is HEADER_1, which
  carries no transport id on the wire, as only a HEADER_2 packet
  serializes one (`RNS/Transport.py:3919-3945`).
  When the stamp policy emits, as `StampPolicy::python_1_6_2()` does, the
  transport sends the 64-byte stamped request, ground at `pr_value` on the
  blocking pool with no transport lock held. `Transport::request_path` and
  the re-requests for an expired path or a closed pending link are queued,
  at most 64 and one per destination and scope, where every unscoped
  request for a destination shares one entry and one scoped to an
  interface has its own as Python keys them (`RNS/Transport.py:1542`), for
  the `stamped-path-requests`
  worker, Python's single stamper (`RNS/Transport.py:1550-1561`), which
  grinds and sends them; `Transport::request_path` does not grind inline,
  returns at once with a `TxDispatchTrace` that counts only the interfaces
  the request matched, in `matched_ifaces`, queues nothing when none
  matched, and `await_path` takes its
  deadline before the request. A queued request starts its cooldown
  only when the queue accepts it, as Python records the request before it
  queues it (`RNS/Transport.py:3933-3934`), and the worker's send does not
  record it again; a duplicate or a full queue leaves it alone. A grind that passes
  `pr_stamp_timeout` or fails sends nothing and logs a warning naming the
  destination; one cancelled by `Transport::stop` sends nothing and logs at
  debug (`RNS/Transport.py:4254-4258`), and a stamp found after the stop
  is not sent either. A queued request
  keeps the tag its caller passed. With emission off the 48-byte unstamped
  request is sent; see Changed for the request that used to be 32 bytes.
  Relayed path requests stay unstamped; the README lists that and the
  missing stamp cache as divergences. The stamp fixture generator records
  Python's three request forms and gains a `path_request` `--verify` kind.
  The fuzz target `path_request_stamp_ext_decode` covers the split; the
  fuzz campaign script and runbook list it, and the stable
  `fuzz_smoke_path_request_stamp_ext_decoder_does_not_panic` smoke test,
  which `cargo run -p xtask -- sdk-fuzz-check` runs, applies the same oracle to
  every length up to 80 bytes with marker and flags variants. Pinned by
  `stamp_parts/path_request_ext_tests.rs` (a block with the relay flags
  `0xFF` still validating, and the smoke test),
  `transport/path_requests_parts/stamp_ingress_tests.rs` (Python's 48 and
  64-byte requests byte for byte, the enforcing and lenient receivers),
  `transport/path_requests_parts/stamped_queue.rs` (deduplication keeping
  the first unscoped entry with its route and tag, a scoped request kept
  beside an unscoped one, `push` reporting acceptance, the
  64-entry cap, `take_all`), `transport/jobs_parts/tests.rs` (a stamp
  found after the cancel producing no packet),
  `transport/tests_parts/path_request_stamped_emit.rs`
  (an expired-path re-request sent stamped at 15.8 by the worker, the
  public call queued with the caller's tag and sent stamped by the worker
  with emission on and 48 bytes with it off, its trace matching no interface
  for an unknown `on_iface` with nothing queued and no cooldown, a scoped
  public request queued and sent beside a queued unscoped one for the same
  destination, its cooldown set at queue time
  with a repeat call sending nothing more, a full queue leaving the cooldown
  alone, a timed out grind sending nothing, a `Duration::MAX` timeout still
  sending, `await_path` keeping its deadline while the stamp grinds),
  `rns_1_6_2_stamps_parts/path_request_ingress.rs` (an enforcing transport
  answering only Python's stamped request, with the announce its
  destination caches for that request's tag),
  `rns_1_6_2_stamps_parts/path_request_usage_probe.rs` (the emitted layout,
  a fresh tag per request, timeouts, and every ingress length, marker,
  flags and stamp edge under the enforcing and lenient receivers) and
  `rns_1_6_2_stamps_parts/python_verify.rs` (a request the transport
  emitted validated by the pinned Python 1.6.2, and an understamped one
  refused with Python's own rejection message; ignored by default, as it
  needs the pinned Python checkout).
- RNS 1.6.2 link request stamps. `Transport::restart_link` starts an
  outbound link over and sends a new request; under an emitting policy it
  grinds a fresh key over the link's unchanged Ed25519 key first, so the
  request has a new packet hash, and a link that becomes active during that
  grind is left active. `Link::new_with_identity` builds an outbound link
  from given keys, trusting the stamp cost it is given without checking the
  key and treating a cost that is not finite or not above 0 as none, and
  `Link::stamp_cost` reads the cost its key was ground at. Calls to `link`
  for one destination made during its grind wait for it and share its link,
  and `restart_link` waits its turn and then grinds its own key; a restart
  that finds another open link stored for the destination in its place
  leaves its own link untouched, sends nothing and keeps that link. A
  restart that fails frees the destination, so a `link` call waiting on it
  grinds its own key. Both re-read the path after their turn comes and
  after the grind, and return `NoPath` with nothing sent if it went. The
  grind runs on the blocking pool
  with `max_workers()` threads and no transport lock held, and the link's
  establishment timeout starts once the key is found. A forwarded link
  request is not checked, as Python does not. The stamp fixture generator
  gains a `link_request` `--verify` kind running `Link.validate_request`
  with `LR_STAMPS_ENFORCED`. Pinned by `transport/link_stamp_parts/tests.rs`
  (an announced cost of 100 clamped to 40, the default, a cost of 0 and a
  policy that does not emit sending a plain key, a NaN or negative cost
  sending a plain key and an infinite one clamped to 40, the claim handed
  on when its owner is dropped or finishes),
  `transport/tests_parts/link_request_stamped_emit.rs` (two restarts
  sending three requests with distinct packet hashes and link ids, all
  stamps over one Ed25519 key, the default 12.5 grind leaving the
  single-thread runtime free, a timed out grind sending nothing and keeping
  no link, concurrent calls sharing one link and one request, a dropped
  call handing the grind to a waiting one, an activated link left active,
  a restart after an announced cost of 0 sending a plain key, a restart
  grind past its timeout keeping the link's id and key and sending nothing,
  a restart without a path refused with `NoPath`, a restart leaving the
  link that replaced it in place, and the stamp costs
  `Link::new_with_identity` ignores),
  `transport/tests_parts/link_request_stamped_race.rs` (an announced cost
  of 100 ground at 40 by `link` and by `restart_link`, a restart leaving
  its link untouched when a link replaces it during the grind, a path that
  goes during the grind of a link or a restart returning `NoPath`, sending
  nothing and freeing the destination, and a `link` call waiting on a
  failed restart grinding its own key),
  `transport/tests_parts/link_request_stamp_ingress.rs` (Python's stamped
  request proven under enforcement, its understamped one refused, and
  accepted when not enforcing, disabled or at link cost 0) and
  `rns_1_6_2_stamps_parts/link_request_python_verify.rs` (a request the
  transport emitted validated by the pinned Python 1.6.2, and the valid and
  understamped fixture requests, framed alike, accepted and refused for an
  insufficient stamp; ignored by default, as it needs the pinned Python
  checkout). The fixture generator's `link_request` kind checks the framing
  and the stamp before `Link.validate_request`, each failure exiting with
  its own reason.
- RNS 1.6.2 advertisements without a hashmap. A sender whose packed
  advertisement is larger than the link MDU (`RNS/Link.py:626`) sends it
  without its hashmap, with a debug log, as Python does
  (`RNS/Resource.py:1375-1379`), and fails with `RnsError::InvalidArgument`
  when it is still too large (`src/resource/sender_parts/advertisement.rs`);
  a long request id is the usual cause. A receiver holding no hashmap sends
  the `0xFE` request, `[0xFE]` and the resource hash, right after it accepts
  the advertisement and again when its wait for the answer expires
  (`RNS/Resource.py:960-991`), and the sender answers it with the hashmap
  update for segment zero (`src/resource/sender_parts/hashmap_update.rs`),
  failing the transfer with an error log when a requested segment holds no
  hashes (`RNS/Resource.py:1084-1090`). The receiver takes its hashmap
  stride from that first update, asks again with `0xFE` after a segment
  zero update with no hashes, and cancels the transfer on an update with no
  hashes for any later segment (`RNS/Resource.py:500-516`): the receiver is
  dropped with `InboundFailed("empty_hashmap_update")`, a warning names the
  resource hash and the reason, and a receiver cancel goes back on the link
  (`src/resource/receiver_parts/hashmap.rs`,
  `src/resource/manager_parts/hash_update.rs`). A receiver running Python
  Reticulum 1.5.2 cancels a transfer whose advertisement came without its
  hashmap, because its hashmap update cancels on zero hashes for any
  segment (`RNS/Resource.py:506-508` in Python Reticulum 1.5.2). A request
  or hashmap update that fails to decode is logged at debug with the reason
  and its length, and a hashmap update matching no receiver on its link is
  logged at debug with the resource hash. Pinned by
  `resource/tests_hmu_less.rs` (an oversize advertisement completing over
  one and over two hashmap segments, its first request equal to `0xFE` and
  the resource hash, a sender at a 300-byte MTU completing to a receiver at
  the default one, an advertisement too large without its hashmap refused,
  one exactly the link MDU keeping its hashmap, a request past the last
  segment failing the sender, a later segment's empty update failing the
  transfer or a split resource's whole assembly with a receiver cancel, and
  a segment zero empty update asked for again)
  and `rns_1_6_2_stamps_parts/resource_request_empty.rs` (the request bytes
  equal to the Python 1.6.2 fixture).
- `ResourceAdvertisement::app_flag()` reads the RNS 1.6.2 application flag,
  bit `0x40` of the advertisement flags (`RNS/Resource.py:186`, `:1343`),
  and `PreparedSend::set_app_flag(link, on)` sets or clears it on a
  prepared send (`src/resource/manager_segments.rs`): it re-encrypts the
  advertisement for `link`, returns `RnsError::InvalidArgument` for any
  other link, and flags every later segment of a split send, as Python
  does (`RNS/Resource.py:796`). The flag is off by default, and
  `ResourceEventKind::Complete` does not carry it. Pinned by
  `resource/tests_hmu_less.rs` (every segment of a three-segment send
  flagged and delivered, a send unflagged by default and after clearing,
  and a Python flags byte of `0x41` read as flagged).
- The fuzz target `resource_request_decode`
  (`fuzz/fuzz_targets/resource_request_decode.rs`) runs
  `ResourceRequest::decode` on arbitrary bytes and requires an accepted
  request to re-encode and decode unchanged; the fuzz campaign runs it and
  `cargo run -p xtask -- sdk-fuzz-check` runs its smoke test. Pinned by
  `resource/tests_hmu_less.rs` and `fuzz_campaign_contract.rs`.
- The keys RNS 1.6.2 adds to the shared instance's `path_table` and
  `interface_stats` replies (RNS 1.6.2 `RNS/Reticulum.py:2051-2057`,
  `:1933-1947`) are decoded on `transport::shared_instance_rpc`. `PathRow`
  (`transport/shared_instance_rpc/path_row.rs`) gains `value`, `used` and
  `lr_cost` as `Option<f64>`, `interface_hash` as `Option<Vec<u8>>` and
  `state` as `Option<PathState>`, the new `#[non_exhaustive]` enum
  `PathState` (`Unknown`, `Unresponsive`, `Responsive` for Python's
  `STATE_*` 0, 1 and 2, RNS 1.6.2 `RNS/Transport.py:220-222`) exported
  beside `PathRow`. `InterfaceStat`
  (`transport/shared_instance_rpc.rs`, decoded in
  `transport/shared_instance_rpc/decode.rs`) gains `tunnel_id` as
  `Option<Vec<u8>>`, `remote_transport_id` as `Option<AddressHash>`,
  `rem_impl` as `Option<String>`, `rem_vers` as `Option<Vec<u64>>`,
  `rem_is_tn` as `Option<bool>`, and `rem_dst_cost` and `rem_pr_cost` as
  `Option<f64>`. Both structs were already `#[non_exhaustive]`, so the
  fields are additive. An absent or nil key reads `None`, as from an RNS
  1.5 server; a wrong type or a 15-byte `remote_transport_id` is
  `RpcError::Decode`, as a malformed `hops` already is. A non-negative
  `state` outside 0, 1 and 2 reads `None` and logs a warning naming the
  destination hash and the value, which `raw` keeps, so a state a newer
  rnsd adds does not fail the whole reply. The fixtures
  `crates/libs/test-support/fixtures/rnsd_rpc_1_6_2.msgpack`
  and `rnsd_rpc_1_5_2.msgpack`, each with a `.json` sidecar naming the
  reference commit, version, capture time, command line and the request
  behind each part, are the reply bytes of real Python rnsd captured by
  `tools/scripts/capture_rnsd_rpc_replies.py --reticulum-repo <checkout>`,
  which runs a captured rnsd and a peer rnsd tunnelled to it over TCP from
  temporary config directories and stops both on every exit path. Pinned by
  `shared_instance_rpc/tests/captured.rs` (the 1.6.2 capture's costed path
  row and tunnel interface with every new field present, the row's
  `interface_hash` equal to its interface's `hash`, nil on the untunnelled
  interfaces, the 1.5.2 capture decoding with every new field `None`, the
  three states, an unrecognized state reading `None`, wrong-typed states
  rejected, and absent, nil and wrong-typed values for each new key).
- The shared instance's announce rate table is read on
  `transport::shared_instance_rpc` (`transport/shared_instance_rpc/paths.rs`):
  `rate_table(endpoint, key, timeout)` sends the `{"get": "rate_table"}`
  request `Reticulum.get_rate_table` sends (RNS 1.6.2
  `RNS/Reticulum.py:2062-2071`) and returns one `RateEntry`
  (`transport/shared_instance_rpc/rate_row.rs`) per entry, a
  `#[non_exhaustive]` struct with `hash` as `AddressHash`, `last`,
  `blocked_until` and `timestamps` as Unix seconds in `f64`,
  `rate_violations` as `u64`, and the whole map as `raw` (RNS 1.6.2
  `RNS/Storage.py:157-165`). The five keys are required; an int reads as
  a number, as RNS 1.5.2 sends the int `0` for a never-blocked
  `blocked_until`; an extra key is kept in `raw`; a missing key, a wrong
  type or an entry that is not a map is `RpcError::Decode`.
  `blocked_until(endpoint, key, destination, timeout)` is `Some` of the
  destination's `blocked_until` while it is later than the local clock and
  `None` without an entry, for `0` or for a time already past. The new
  `RpcError::NotServed` (`transport/shared_instance_rpc.rs`; the enum was
  already `#[non_exhaustive]`, so the variant is additive) is what these
  two calls return when the server closes before a single reply byte, as
  `rpc_loop` does for a `get` it does not serve (RNS 1.6.2
  `RNS/Reticulum.py:1668`), or replies with anything but an array; a
  caller reads it as unknown, so not blocked, and `is_transient()` is false
  for it. Every other call keeps `Io` (`UnexpectedEof`) for that close and
  `Decode` for that reply (`transport/shared_instance_rpc/framing.rs`).
  The fixtures `crates/libs/test-support/fixtures/rnsd_rpc_1_6_2.msgpack`
  and `rnsd_rpc_1_5_2.msgpack` gain a `rate_table` reply with one blocked
  and one unblocked destination, captured from real Python rnsd by
  `tools/scripts/capture_rnsd_rpc_replies.py --merge rate_table`, which
  splices the new reply in and keeps the `path_table` and
  `interface_stats` reply bytes as they were. Pinned by
  `shared_instance_rpc/tests/rate_table.rs` (both captures decoding with a
  blocked and an unblocked entry, the int and float zero, extra, missing
  and wrong-typed keys, the request bytes, the not-served close and
  nil, `False` and map replies, the same close staying `Io` on
  `path_table`, `interface_stats` and `first_hop_timeout`, and the
  `blocked_until` comparison), `shared_instance_rpc/tests/paths.rs` and
  `tests/shared_instance_rpc_api.rs` (the variant census), and
  `tests/shared_instance_rpc_rate_table_probe.rs` (the same contract
  through the public API: every field read by name, an empty table, a
  past, an int and an absent block, `NotServed` for both calls, a cut
  reply, bad msgpack and bad entries, a wrong key, silence, a refused
  dial, and the captured rnsd bytes served over the wire). The script's
  own unittest, run as `python3 tools/scripts/test_capture_rnsd_rpc_replies.py`
  without an RNS checkout, covers a merge into a matching fixture and
  sidecar, a sidecar from another reference or describing other calls,
  the byte round trip of the fixture map, and a fixture that is not a
  fixmap or has bytes after the map; its stand-in for RNS's `umsgpack`
  packs and reads the msgpack strings, bins and nil those cases use.
- `discovery::lifecycle::autoconnect_qualified(info, allow_unverified)`,
  Python's auto-connect criteria: a transport node, then either
  `allow_unverified` or an `RNS` implementation at
  `AUTOCONNECT_MIN_VERSION`, the new `[1, 6, 1]`, or later
  (`InterfaceDiscovery.autoconnect_qualified` and `AUTOCONNECT_MIN_V`,
  `RNS/Discovery.py:497`, `:793-802`, `discovery/lifecycle.rs`). Pinned by
  `discovery/lifecycle_tests.rs`.
- `discovery::lifecycle::autoconnect_costs_acceptable(info,
  destination_value, pr_value)`, true when each announced cost is at most
  its value, both quantized and an absent cost counting as 0
  (`RNS/Discovery.py:815-826`, `discovery/lifecycle.rs`). Pinned by
  `discovery/lifecycle_tests.rs`.
- `discovery::announce::ANNOUNCEABLE_INTERFACE_TYPES`, the interface types
  a discovery announce may carry on send and receive
  (`InterfaceAnnouncer.DISCOVERABLE_INTERFACE_TYPES`,
  `RNS/Discovery.py:81-82`), and `WORKBLOCK_EXPAND_ROUNDS_LEGACY`, the 20
  rounds of announcers older than RNS 1.6.2, still accepted on receive
  (`RNS/Discovery.py:79`, `discovery/announce.rs`). Pinned by
  `discovery/announce_tests.rs`.
- `stamp::PR_VALUE`, 15.8, the value a path request stamp is ground to
  when none is configured (`Transport.PR_VALUE`, `RNS/Transport.py:203`,
  `stamp_parts/announce_ext.rs`); `StampPolicy::python_1_6_2()` takes its
  `pr_value` from it. Pinned by `discovery/lifecycle_tests.rs`.
- The fuzz target `discovery_announce_decode`
  (`fuzz/fuzz_targets/discovery_announce_decode.rs`) runs
  `decode_plain_announce` and `decode_announce`, with a pass-through
  decryptor, on arbitrary bytes at required values 0 and 16; an accepted
  record must carry a 32-character hex transport id. Pinned by
  `discovery/announce_tests.rs` (truncated and corrupted payloads decode
  without a panic).
- `Transport::start_interface_discovery(options)` and
  `Transport::stop_interface_discovery()`, the receive side of interface
  discovery (`Transport.discover_interfaces`, `RNS/Transport.py:755-757`,
  `InterfaceAnnounceHandler`, `RNS/Discovery.py:259-479`,
  `discovery/worker.rs`, `transport/runtime_management.rs`). A worker on the
  transport's announce stream decodes each accepted
  `rnstransport.discovery.interface` announce, decrypting it with the
  network identity set at the time, checks source, hops and stamp value, and
  writes the record to `<root>/discovery/interfaces`; it connects to
  nothing. Path responses are skipped. Options are the new
  `discovery::worker::DiscoveryClientOptions` (required value, default 16,
  with 0 and non-finite values mapped to it; allowed sources; storage root,
  default the `TransportConfig` one). Start errors are the new
  `#[non_exhaustive]` `discovery::worker::DiscoveryStartError`:
  `AlreadyRunning` while a worker runs, `TransportStopped` after
  `Transport::stop`, `NoStoragePath` and `Storage`. `stop_interface_discovery`
  returns whether a worker was started and joins it; `Transport::stop` joins
  it within its budget and dropping the transport ends it. A worker that
  panics or ends early does not stop the transport: the next start or stop
  reaps it, warning about a panic. Pinned by
  `transport/tests_parts/interface_discovery_worker.rs`
  (`python_discovery_announce_from_an_interface_is_stored_like_python`,
  `encrypted_python_discovery_announce_is_decrypted_with_the_network_identity`,
  `a_network_identity_set_after_start_decrypts_later_announces`,
  `encrypted_announce_without_a_network_identity_is_dropped_and_logged`,
  `encrypted_announce_under_another_network_identity_is_dropped_and_logged`,
  `announces_of_another_aspect_are_ignored`,
  `a_source_outside_the_allowed_sources_is_dropped`,
  `an_announce_below_the_required_value_is_dropped`,
  `malformed_discovery_app_data_is_dropped_and_logged`,
  `path_responses_are_not_stored`, `discovery_is_off_until_started`,
  `stop_interface_discovery_joins_the_worker_and_stores_nothing_more`,
  `transport_stop_ends_the_worker_and_refuses_a_later_start`,
  `a_second_start_is_refused_and_the_first_options_stay_in_force`,
  `dropping_the_transport_ends_the_worker`,
  `start_needs_a_storage_root_and_the_options_root_wins`,
  `a_lagged_announce_stream_is_warned_and_the_worker_continues`),
  `transport/tests_parts/interface_discovery_worker_lifecycle.rs`
  (`a_worker_whose_announce_stream_closed_leaves_the_transport_running`,
  `a_panicked_worker_is_warned_and_replaced_by_the_next_start`,
  `a_panicked_worker_is_warned_by_stop_and_a_later_start_succeeds`) and
  `discovery/worker_parts/tests.rs`.
- Auto-connect of discovered interfaces, opt-in and off by default:
  `DiscoveryClientOptions::with_autoconnect_discovered_interfaces(n)`
  (`autoconnect_discovered_interfaces`, `RNS/Reticulum.py:292`, `:747-749`)
  and `with_caps_disabled` (`RNS/Reticulum.py:743-768`), with the getters
  `autoconnect_discovered_interfaces` and `caps_disabled`. With `n` above 0
  the discovery worker connects discovered `BackboneInterface`s of RNS 1.6.1
  or later transport nodes whose stamp costs this transport's stamp policy
  meets, as backbone-tuned `TcpClient`s with the published IFAC: once over
  the stored records at the start, once per stored record and from a 5 s
  monitor (`RNS/Discovery.py:657`, `:671-755`, `:804-904`,
  `discovery/autoconnect.rs`). The maximum is capped at 12 with a warning
  and warned about above 6 unless caps are disabled; a taken name becomes
  `name (2)` and so on; Yggdrasil, onion, `127.0.0.1` and `0.0.0.0`
  endpoints are never dialled (`discovery/autoconnect_parts/gate.rs`). An
  auto-connected interface offline for 12 s is stopped as
  `Transport::stop_interface` stops one (`RNS/Discovery.py:487`,
  `:712-716`), and stopping the worker stops them all. Pinned by
  `transport/tests_parts/interface_discovery_autoconnect.rs`
  (`a_python_backbone_announce_is_auto_connected_and_detached_once_offline`,
  `announces_python_would_not_connect_are_not_connected`,
  `no_more_than_the_maximum_is_auto_connected`, on the Python 1.6.2
  `discovery.autoconnect` vectors in `rns_1_6_2_stamps.json`) and
  `discovery/autoconnect_parts/tests.rs`.
- `DiscoveryClientOptions::with_shared_instance_rpc(endpoint, key)` and the
  getter `shared_instance_rpc`: the worker registers
  `rnstransport.discovery.interface` with the shared instance at the start,
  as Python does (`RNS/Discovery.py:524`), so a shared instance that only
  passes required destination types passes discovery announces on; a
  failed call is logged at debug. The call itself is the new
  `transport::shared_instance_rpc::wants_destination_type`
  (`RNS/Reticulum.py:2409-2422`), `Ok(true)` or `Ok(false)` for the
  server's answer and `RpcError::NotServed` from a server that closes
  without one. Pinned by `transport/shared_instance_rpc/tests/discovery.rs`,
  whose ignored
  `a_pinned_python_shared_instance_registers_the_requester_and_refuses_a_blocked_type`
  runs the call against a pinned Python 1.6.2 shared instance, and by
  `transport/tests_parts/interface_discovery_shared_instance.rs`, where a
  client attached to a Rust shared instance registers and stores the Python
  1.6.2 discovery announce the instance hears.

### Changed

- The crate version is `0.19.0`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  release through discovery. The bump is a minor one under the README
  policy, as `0.18.0` was, because the release breaks the public API in the
  ways `### Breaking` lists and adds public API beside them.
  `cargo semver-checks` against `v0.18.5` reports 10 major findings and 0
  minor: `auto_trait_impl_removed`, `constructible_struct_adds_field`,
  `derive_trait_impl_removed`, `enum_marked_non_exhaustive`,
  `enum_variant_missing`, `function_missing`,
  `function_parameter_count_changed`, `inherent_method_missing`,
  `struct_marked_non_exhaustive` and `struct_pub_field_missing`, each one
  of the breaks listed above, and the release check tolerates exactly those
  lints by name as `tools/scripts/semver-major-findings-check.sh
  coyote-rns-transport-v0.18.5 10` followed by the ten lint names. The
  behaviour changes an existing consumer observes without a compile error
  are in `### Breaking` too: the default `StampPolicy` stamps and enforces
  announces, path requests and link requests, `AnnounceEvent::app_data`
  arrives with the stamp stripped, and a 0.19.0 resource sender fails into
  a 0.18.5 receiver on a link below a 500-byte MTU, so receivers upgrade
  first. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_19_0_probe.rs` pins the
  heading date and its place as the first release heading, the subsection
  set `### Breaking`, `### Added`, `### Changed` of this release, a
  `Migration:` clause on every `### Breaking` bullet and the three breaks a
  consumer most likely meets by name, the minor digit and the semver
  sentence above, the README patch-list order with the 0.19.0 block on top,
  the fifteen parts the include-set bullet names, and the usage pins a
  consumer reads cold: the ledger's release patch with its commits, the
  README consumer note with the stamp policy escape hatch and the
  receiver-first upgrade order, the publish contract's two hand pins
  reading `0.19.0`, the release artefacts ASCII with no plan ids, and the
  divergence register naming the RNS 1.6.2 reference commit; one more pin
  holds the ledger's 0.19.0 section to exactly the commits of its range,
  with the release patch citing no ledger-only commit.
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_0_18_1_probe.rs`,
  `release_0_18_2_probe.rs`, `release_0_18_3_probe.rs`,
  `release_0_18_4_probe.rs`, `release_0_18_5_probe.rs`,
  `release_0_19_0_probe.rs`, `release_notes_breaking.rs` and
  `request_layer_api_docs.rs`); the patch-list pin opens on the 0.19.0
  block and keeps the 0.18.5 block as a demoted twin, as the older blocks
  are; the 0.18.5 probe keeps its date pin and no longer claims the first
  release heading, the ledger opening, the README dependency snippet or the
  publish contract's hand pins, which `release_0_19_0_probe.rs` owns; and
  the label pins in `fork_publish_contract_parts/ledger_contract.rs` read
  `0.19.0` first, with no `Unreleased` label, since a release tree carries
  no stub. The ledger rows pin
  `patch_set_ledger_rows_name_a_patch_from_the_legend` in
  `fork_publish_contract.rs` takes the release's Python-in-the-loop row
  from `python_rns_1_6_interop_parts/` as well as
  `python_channel_interop_parts/`, through `is_python_interop_fixture` in
  `ledger_contract.rs`, which
  `python_interop_fixture_admits_both_interop_part_directories_only` in
  `fork_publish_contract_parts/ledger_contract_fixtures.rs` holds to those
  two directories.
- Under an emitting stamp policy `Transport::request_path` returns before
  the request is sent: its `TxDispatchTrace` has `sent_ifaces == 0` and
  `queued_ifaces == 0`, and only `matched_ifaces` is set; with 0 matched
  nothing is queued. Callers observe the path through `await_path` or the
  path table. Pinned by `transport/tests_parts/path_request_stamped_emit.rs`.
- `Transport::remote_link_cost` and `set_destination_announce_app_data`
  document what they keep. An accepted announce registers an output
  destination that only `deregister_destination` removes, so an announced
  link cost lasts until `deregister_destination` unless a later announce
  clears it, and the costs held never outnumber the destinations with a
  path or an output destination. That bound is only relative: the path
  table and the output destinations have no cap of their own. Announce app
  data is stored as given, as
  Python's `Destination.set_default_app_data` does
  (`RNS/Destination.py:794-802`), and the size budget is checked when the
  announce is built, so oversize app data fails `try_send_announce` with
  `AnnounceTooLarge` and leaves a local path response unanswered, logged
  at warn. Pinned by `transport/tests_parts/remote_link_cost_retention.rs`
  (the forget branch reached through `deregister_destination` and a
  refused replay, and 64 announced costs held through `handle_cleanup`
  until their destinations are deregistered),
  `transport/tests_parts/remote_link_cost_retention_sites.rs` and
  `transport/tests_parts/announce_app_data_budget.rs`.
- App-side only, no library change: the `reticulumd` announce sites (the
  delivery, propagation, control, probe, service identity, startup,
  scheduled and discovery announces) go through one helper, the daemon's
  `announce_send` module, that waits at most 5 s for `try_send_announce`,
  treats a deferred `Ok(())` as queued, logs `AnnounceThrottled`,
  `StampUnavailable`, which the transport also logs at debug and a
  shutdown otherwise turns into a burst of warnings, and a wait that ends
  first, whose outcome is not known yet, at debug and any other error at
  warn; the wait ending cancels neither the announce nor a pending grind,
  and the transport logs a later failure. The three scheduled announce
  loops the daemon starts at bootstrap and the `rncp`, `rngit` and `rnsh`
  announce timers delay a missed tick instead of bursting to catch up; the
  announce schedulers of the `rns-rpc` daemon still burst. The rns-tools
  interop node's `announce` call waits at most 3 s, under the harness
  client's 5 s socket timeout, and replies
  `{"announced": true, "status": "queued"}`, `{"announced": false,
  "status": "throttled"}` or, when the outcome is not known yet,
  `{"announced": false, "status": "pending"}`, any other error failing the
  call as before. The `rncp`, `rngit` and `rnsh` announce timers log
  `AnnounceThrottled` at debug instead of reporting the announce as not
  sent. Pinned by the daemon's `announce_send` unit tests and the interop
  node's `announce_tests.rs` (the wait abandoned at exactly 5 s and 3 s
  under a paused clock and reported pending at debug, the log level of
  each outcome, and three back-to-back announces on a real transport
  queued, queued, then throttled at debug, not warn).
- Test-only, no library change: the transport connect-cancel test points
  its client at a loopback endpoint that never answers, a listener whose
  accept queue is full, or `127.0.0.2` where the kernel resets or refuses a
  connect to a full queue or the queue never fills, probed before use,
  instead of `192.0.2.1`, which a sandbox may route. When `127.0.0.2`
  answers, the failure names which of the two led there and the likely
  host condition, such as Linux with `net.ipv4.tcp_abort_on_overflow=1`.
  The queue counts as full only after two filler connects in a row time
  out. Pinned by `transport/tests_parts/tcp_connect_cancel.rs`.
- No behaviour change: `transport/announce.rs` is split, the relayed
  announce copies for local clients and waiting discovery requesters into
  `transport/announce_parts/relay_copies.rs`, which builds both from one
  helper, and the retransmit tick into `transport/announce_parts/retransmit.rs`.
- The shared-instance client logs a registration announce or
  `announce_destinations_to_shared_instance` re-announce that fails for
  `StampUnavailable` at debug instead of warn, since one is expected while
  a stamp grinds or after a stop, and logs at debug when such an announce
  waits for the stamp; the re-announce failure line now says
  `path-response announce to shared instance not sent`. Pinned by
  `transport/tests_parts/two_transport_shared_instance_stamped_announce.rs`.
- CI only, no library change: the three macOS jobs run on
  `macos-15-intel` instead of `macos-latest`, the `macOS interface runtime
  software tests` job of `.github/workflows/ci.yml` and the two opt-in
  macOS jobs of `.github/workflows/ci-full.yml`, the x86_64 pool
  `release.yml` already builds on; GitHub's hosted macOS arm64 pool
  (`macos-latest`, and `macos-14`, which this repository is refused
  outright) cancelled the pull-request job on `main` three times before a
  runner was assigned, with the capacity notice on the job. The arm64
  coverage stays with the release workflow's `macos-14` build. The full-hash
  ledger pin in `fork_publish_contract_parts/ledger_contract.rs` covered
  the reopened `## Unreleased` section of `docs/fork/PATCHSET.md`
  while the 0.19.0 work was in progress, and
  `fork_release_docs_contract_parts/release_0_18_5_probe.rs` closes its
  range pin at the `coyote-rns-transport-v0.18.5` tag once that is
  reachable from `HEAD`, slices the 0.18.5 ledger section by its heading
  in the pins that are not the opening one, and dropped the two
  no-`## Unreleased`-stub assertions the reopen retired.
- Test-only, no library change: every file under the crate's `tests/` that
  builds a transport sets an explicit `StampPolicy`, `disabled()` in all
  but `tests/announce_stamp_receive_usage_probe.rs` and
  `tests/announce_stamp_receive_robustness_probe.rs`, which set the policy
  under test, so those tests keep their traffic whatever
  `StampPolicy::default()` returns; only
  `rns_1_6_2_stamps_parts/policy_default.rs`, whose subject is the default,
  builds one without. Pinned by `tests/support/client_transport.rs`,
  `tests/support/broadcasting.rs`, `tests/support/tcp_server_on.rs` and the
  21 other files under `tests/` that build a transport with `disabled()`.
- Test-only, no library change: the stamp policy pins are checked.
  `crates/apps/reticulumd/tests/stamp_policy_pins.rs` fails when a
  `TransportConfig::new` or `TransportConfig::default` in the production
  code of `reticulumd` or `rns-tools`, or anywhere under this crate's
  `tests/`, bare or path-qualified, has no `set_stamp_policy` within the
  next eight lines, reading code only so comment and string mentions are
  not sites, with a
  self-test on unpinned, `#[cfg(test)]` and test-fragment snippets; it
  holds the production sites to their exact list of six, each pinned to
  `set_stamp_policy(StampPolicy::disabled())` (bare or path-qualified, with a
  self-test flagging a `python_1_6_2()` pin); it treats the item after a
  test-only `#[cfg(...)]` as test code, `test` or an `all(...)` with a
  test-only argument such as `#[cfg(all(test, unix))]`, while
  `#[cfg(any(unix, test))]` code is still scanned; it ignores braces in
  literals and comments when finding where such an item ends,
  ends a braceless item only at a `;` or `,` outside `()` and `[]` (so a
  `#[cfg(test)]` function's parameter list does not end it, and a shift
  such as `1 << 3` in a `#[cfg(test)] const` does not hide the production
  site after it), and fails on
  one that never closes; it reads test attributes from code only, so a
  `#[test]` in a comment does not make a production file test code; a
  site that binds the config
  (`let mut config = TransportConfig::new(`, or `let mut config =` on the
  line before the call) needs `config.set_stamp_policy(` with no
  identifier byte before `config`, so a neighbouring site's pin
  (`other_config.set_stamp_policy(`) does not count, and an unbound site
  (`Transport::new(TransportConfig::new(..))`) needs any
  `set_stamp_policy(` in its window. Its
  `pull_request_ci_runs_the_transport_tests_without_all_features` holds
  `.github/workflows/ci.yml` to a `cargo test -p coyote-rns-transport
  --tests` step without `--all-features` or `test-harness-legacy-stamps`,
  the one gate of the `python_1_6_2()` default pin.
  `.github/workflows/ci.yml` and `.github/workflows/ci-full.yml` run it and
  `stamp_policy_legacy_feature.rs` in their `Fork publish and release-docs
  contracts` step. It scans
  `crates/apps/reticulumd/src` and `crates/apps/rns-tools/src` outside test
  code, and this crate's `tests/`; elsewhere, tests of crates whose
  `[dev-dependencies]` enable `test-harness-legacy-stamps` take
  `disabled()` from the default and are not checked;
  `crates/apps/reticulumd/tests/stamp_policy_legacy_feature.rs` pins that
  with the `test-harness-legacy-stamps` feature `StampPolicy::default()`,
  `TransportConfig::default()` and `TransportConfig::new` yield
  `disabled()`; `rns_1_6_2_stamps_parts/policy_default.rs` always compiles
  and asserts `python_1_6_2()` without the feature and `disabled()` with
  it; and, outside the scan, `rngit_parts/periodic_cleanup_tests.rs` and the in-process SDK
  benchmark example and the transport-building unit tests of
  `lxmf-runtime` (its `tests` and `tests_link_delivery` modules) set
  `StampPolicy::disabled()` explicitly.
- A path request sent by an instance that is not a transport grows from
  32 to 48 bytes: the body now always carries the instance's identity hash
  between the destination and the tag, as Python 1.6.2 writes it
  (`RNS/Transport.py:3919-3922`, `transport/path_requests_parts/emit.rs`).
  A received path request of any length other than 32, 48 or 64 bytes is
  now dropped under every stamp policy, enforcing or not; before, any
  request longer than a destination hash was taken and its tag cut to 16
  bytes (`transport/path_requests_parts/request_decode.rs`). Pinned by
  `transport/path_requests_parts/stamp_ingress_tests.rs`,
  `transport/tests_parts/path_request_stamped_emit.rs` and
  `rns_1_6_2_stamps_parts/path_request_usage_probe.rs`.
- `RequestFrame::decode` reads `requested_at` from any msgpack integer
  (positive or negative fixint, 8- to 64-bit signed or unsigned) or
  `float32` as `f64` seconds, where before anything but a `float64` was
  refused with `FrameDecodeError::RequestedAtNotF64`
  (`destination/request/frame.rs`). Python hands the handler whatever
  number `umsgpack.unpackb` yields (`RNS/Link.py:919`, at RNS 1.6.2, commit
  `88bbf939`) and Reticulum-Go stamps a request with an int64
  (`pkg/link/request_receipt.go:36`), so an int-stamped request is now
  answered, under the id derived from the bytes received. An integer of
  magnitude above 2^53 is rounded to the nearest `f64`. A `requested_at`
  that is not a number is refused with the new
  `FrameDecodeError::RequestedAtNotNumeric`, an addition to the
  `#[non_exhaustive]` enum (`RequestedAtNotF64` is removed, see Breaking).
  `RequestFrame::encode` still writes a `float64`. The `reticulumd`
  daemon's propagation and control requests decode through
  `RequestFrame::decode` too, so it now answers an int-stamped request and
  refuses a non-numeric `requested_at` with its invalid data code `0xF4`. The
  crate applies no request-age window, as Python applies none, where
  Reticulum-Go drops a request more than 300 s old or more than 60 s in the
  future (`pkg/link/constants.go:63`, `:67`). Pinned by
  `tests/request_frame_wire.rs` (one vector per integer and float width,
  the non-numeric refusals, and an int-stamped request packed by RNS 1.6.2
  with the id Python gives it, read from the fixture's new
  `request_interop` group), `destination/request/tests.rs`,
  `reticulumd`'s
  `inbound_control_parts::test_validated_peer_links_sections::control_request_requested_at`
  (an int and a nil `requested_at` on a daemon `/get` request) and
  `transport/tests_parts/two_transport_loopback_requests_int_requested_at.rs`
  (the handler sees that request's id and `requested_at` in packet and
  Resource form).
- Test-only, no library change: a link request whose key is a valid
  Python 1.6.2 stamp is proven when stamps are not required, under a
  policy that does not enforce link request stamps, a disabled policy and
  a destination link cost of 0, as the understamped one already was
  (`transport/path_parts/link_request_stamp.rs`), and a valid Python 1.6.2
  announce stamp is stripped back to the signed app data under a policy
  that does not enforce announce stamps
  (`transport/announce_parts/stamp_admission.rs`). Pinned by
  `transport/tests_parts/link_request_stamp_ingress.rs` and
  `transport/tests_parts/announce_stamp_enforcement.rs`.
- No library change: the `PathRow::state` rustdoc
  (`transport/shared_instance_rpc/path_row.rs`) says that `None`, no state
  reported, differs from `Some(PathState::Unknown)`, the server reporting
  `STATE_UNKNOWN`.
- Test-only, no library change: the rnsd RPC capture script writes the
  fixture and its sidecar to temp files beside them and moves both into
  place, removing the temp files on failure; counts a reply of an
  unexpected shape as not ready and keeps polling, printing every
  process's log tail on the final timeout; and records the capture time,
  command, Python version and topology per sidecar part, refusing to merge
  into a sidecar part that lacks one. A stdlib unittest beside the script,
  run in CI, covers those paths with fake rnsd instances. Pinned by
  `transport/shared_instance_rpc/tests/captured.rs`, which fixes the
  length and SHA-256 of the captured `path_table` and `interface_stats`
  reply bytes of both fixtures.
- Test-only, no library change: the Python Reticulum 1.6.2 client-compat
  target is pinned as `[rns_1_6_target]` in
  `tools/interop/independent-implementations.toml`, and the verify
  workflow checks it out at `Reticulum-1.6` and asserts its revision. The
  Python reference pin check now finds every tracked file that pins that
  target by the shape of the pin rather than its current value: the
  `PINNED_RETICULUM` and `PINNED` constants, the generator `REFERENCE` and
  the fixture `"reference"` in files whose path names 1.6 or whose text
  names a 1.6 release (in a file that also names a 1.5 release, only where
  the nearest version within two lines is 1.6), the `"1.6.x"` revision
  entries, `PYTHON_RETICULUM_RNS16_REF`, and any commit whose nearest
  version within two lines is an RNS 1.6 version, and fails on any that
  differ from the manifest, so a file left on the old pin after a move is
  reported. A full 40-character commit counts whatever its digits; a shorter
  one needs a hex letter or must be a prefix of the pinned revision. Any
  other tracked file that carries the pinned revision, in full or as its
  8-character prefix, fails the check, as does a tracked file that is
  missing, unreadable or not UTF-8 text; a file with a NUL byte is skipped
  as binary unless it carries the revision. Only this CHANGELOG,
  `docs/fork/PATCHSET.md` and the check's own module are exempt: the two
  ledgers record what was verified at the time, and the module holds stale
  self-test pins on purpose. Pinned by the pin check's self-test and
  `fork_publish_contract_parts/ci_stamp_policy_flags_probe.rs`, which
  holds the `contracts` jobs of `ci.yml` and `ci-full.yml` to running
  the `stamp_policy_pins` and `stamp_policy_legacy_feature` targets.
- Test-only, no library change: the RNS 1.6.2 stamp vector generator gains
  a `discovery` verify kind, which hands a discovery announce payload to
  Python's `InterfaceAnnounceHandler.received_announce` at the record's
  required value and passes only when one record with the expected name,
  transport id and costs reaches the callback and the stamp is valid over
  the unexpanded workblock (`RNS/Discovery.py:282-479`). An ignored test
  feeds it Backbone, TCP server and RNode announces encoded at the default
  cost 16, which pass, and the Backbone one stamped over the 20-round
  workblock, which fails. Pinned by
  `rns_1_6_2_stamps_parts/discovery_python_verify.rs`.
- `discovery::announce::decode_announce` refuses a port above 65535 with
  `DiscoveryAnnounceError::InvalidField(0x06)` instead of truncating it to
  16 bits (`discovery/announce_parts/wire.rs`). Pinned by
  `discovery/announce_tests.rs`
  (`decode_refuses_a_port_above_u16_instead_of_wrapping`).
- `discovery::announce::decode_announce` still keeps a record whose operator
  LXMF address is not 16 bytes and drops only the address, as Python 1.6.2
  does (`RNS/Discovery.py:471-474`), and now logs the dropped address at
  debug (`discovery/announce_parts/wire.rs`). Pinned by
  `discovery/announce_tests.rs`
  (`rns_1_5_wrong_length_operator_address_is_ignored_like_python` and
  `wrong_length_operator_address_logs_its_length_and_short_network_id_at_debug`).
- Test-only, no library change: the RNS 1.6.2 stamp vector fixture gains
  `discovery.announce_packets`, a plain and a network-encrypted full
  announce of `rnstransport.discovery.interface` from the seeded
  `discovery-network` identity as `InterfaceAnnouncer` emits them, stamped
  ext block included, with the record Python's handler stores from each;
  the generator seeds the encryption's ephemeral key and IV and each
  announce's random hash. The `discovery` verify kind also compares the
  record's stamp value with `params.value`. The fuzz target
  `discovery_announce_decode` also mutates the fixture's unexpanded and
  legacy payloads with the input, decodes through a failing decryptor and
  with matching and non-matching allowed sources, and requires an accepted
  value to be finite and at least the required value. Pinned by
  `discovery/announce_tests.rs`
  (`pinned_python_unexpanded_discovery_payload_decodes_with_its_fractional_value`,
  which also holds the unexpanded stamp invalid over the 20-round workblock),
  `transport/tests_parts/interface_discovery_worker.rs` and
  `rns_1_6_2_stamps_parts/discovery_python_verify.rs`.
- App-side only, no library change: `reticulumd` publishes a discoverable
  interface whose `discovery_stamp_value` is negative or above
  `STAMP_COST_CAP` (100, `stamp.rs`) at the default value of 16 with a
  warning; Python uses any value but 0 as given (`RNS/Discovery.py:135`).
  Unset and 0 still mean the default. Pinned by the daemon's
  `discovery_publish` unit tests
  (`a_negative_discovery_stamp_value_falls_back_to_the_default`,
  `a_discovery_stamp_value_above_the_stamp_cost_cap_falls_back_to_the_default`,
  `discovery_stamp_values_from_zero_to_the_cap_are_kept_and_zero_means_the_default`,
  which keeps a value of exactly `STAMP_COST_CAP`, and
  `only_an_out_of_range_discovery_stamp_value_is_warned_about`, which reads
  the warning naming the value and the interface, and nothing at the cap or
  at 0, from the daemon's log capture).
- Test-only, no library change: the hashmap stride change under Breaking
  is pinned by `src/resource/tests_hashmap_stride.rs` (the stride and the
  403-byte threshold against the pinned Python figures, 46 parts as the
  most that keep the fixed stride on a 300-byte link and any part count
  keeping it at the default MTU, a 32-part resource crossing a 300-byte
  link in one update, a full update filling a 403-byte link exactly, no
  update reaching past the resource at 403 and 420 bytes and the default
  MTU, Rust peers completing over 300 and 220-byte links, a sender on the
  old stride completing at 420 and 300 bytes, the receiver's stride rule,
  and out-of-range updates dropped),
  `tests/resource_hashmap_stride_rust_probe.rs` (resources traded between
  two Rust transports over loopback TCP at 300, 256, 500 and 1200 bytes,
  each with its exact part count, and exactly 46 and 47 parts either side
  of the 300-byte fixed-stride boundary) and
  `tests/resource_hashmap_stride_python.rs` (resources traded each way
  with pinned Python 1.6.2, the part count of both directions checked: 107
  parts over a 420-byte link, 32 parts over a 300-byte link with the Rust
  advertisement carrying no hashmap, 112 parts over a 403-byte link,
  exactly 74 and 75 parts at 420 bytes, 46 parts at 300 bytes, 89 parts at
  500 bytes with a full first segment advertised, four segments at 420
  bytes, and more than two segments at 1200 bytes with a full first
  segment advertised; ignored by default, as they need the pinned Python
  checkout).
- CI only, no library change: the `hil-pr` job of `verify.yml` runs every
  ignored test that needs the pinned Python Reticulum 1.6.2 checkout, by
  exact name, against the `Reticulum-1.6` checkout after checking its
  revision: the two library tests
  `transport/tests_parts/announce_emit_stamp_store_python.rs` and
  `transport/shared_instance_rpc/tests/discovery.rs`, and the ignored
  tests of `tests/announce_stamp_receive_usage_probe.rs`,
  `tests/rns_1_6_2_stamps_probe.rs`, `tests/rns_1_6_2_stamps_sweep.rs`,
  `tests/rns_1_6_2_stamps.rs` and `tests/resource_hashmap_stride_python.rs`.
  The same step runs the `reticulumd` live interop target
  `tests/python_rns_1_6_interop.rs`, where a transport on the Python 1.6.2
  stamp policy trades announces, path requests, links both ways and
  resources with a pinned Python 1.6.2 `rnsd` and a second Python client of
  it, as a shared-instance local client and as a TCP client.
- Test-only, no library change: two Rust transports link over loopback TCP
  with the initiator grinding its link request key at cost 8; a responder
  enforcing link request stamps at that cost activates the link and one at
  the 40-bit cap never proves it. The discovery receive worker is exercised
  from outside the crate with the Python 1.6.2 discovery announces of the
  stamp fixture over a TCP listener, and the hashmap stride between Rust
  peers either side of the 403-byte link a full stride-74 update needs. The
  pinned Python verifier is fed `.dstamp` records it must load and refuse
  (`RNS/Stamps.py:999-1022`). The Python reference pin check resolves a pin
  site equally near 1.5 and 1.6 to 1.6 and reports a failing
  `git ls-files` as its own error. The `reticulumd` live interop target
  adds the 300-byte resource case over the TCP client and reads the
  `rate_table` case from one row. Pinned by
  `transport/tests_parts/two_transport_loopback_stamped_link.rs`,
  `tests/discovery_receive_usage_probe.rs`,
  `tests/resource_hashmap_stride_usage_probe.rs`,
  `tests/rns_1_6_2_stamps_probe.rs`, `tests/python_rns_1_6_interop.rs` and
  `fork_publish_contract_parts/hil_exact_lists_probe.rs`, which fails when
  the `verify.yml` `hil-pr` step does not run a test whose ignore reason
  names it, or passes `--exact` a name that matches no such test.
- Internal, no library change: the crate-private
  `TransportHandler::network_identity` accessor moves from
  `transport/runtime_management.rs` to `transport/handler.rs`.
- Test-only, no library change: the doc of the lib test binary's logger
  lists, per target, the records it keeps, the discovery worker's and the
  discovery announce decoder's among them
  (`transport/tests_parts/test_logger.rs`).
- Test-only, no library change: the `discovery_announce_decode` fuzz
  target reads its two seed payloads from the fixture's
  `discovery.formats.<name>.payload` with `serde_json`, now a direct
  dependency of the fuzz crate, where it split the fixture text on quotes
  (`fuzz/fuzz_targets/discovery_announce_decode.rs`).
- Test-only, no library change: a `rate_table` reply frame of length zero
  stays `RpcError::Decode`, a malformed reply rather than an absent one,
  where a close before any reply byte is `RpcError::NotServed`
  (`transport/shared_instance_rpc.rs`). Pinned by
  `transport/shared_instance_rpc/tests/rate_table.rs`.
- Docs only, no library behaviour change: the crate README's Known
  divergences register says which of its cites resolve at RNS 1.6.2, commit
  `88bbf939`, and gains entries for a link request key grind that fails,
  which returns `RnsError::StampUnavailable` where Python closes a `Link`
  with `STAMP_FAILURE`, for the stamp cost clamps of `stamp::cost_to_fp` and
  `stamp::target_from_fp`, and for announce stamps kept in memory without a
  storage root. A `Not implemented` group lists the transport-node features
  this crate leaves out: tunnel synthesis extensions and reverse synthesis,
  the `[filter]` type lists, the configurable hop limiter, rebroadcast
  deduplication, path pool culling, the known destinations store, identity
  value grinding, the `[stamps]` config section, and the stamp columns of
  rnpath and rnstatus. Pinned by
  `fork_release_docs_contract_parts/crate_readme_sections.rs`, which
  requires every register entry to cite a Python line.

## 0.18.5 - 2026-11-23

### Added

- The path calls of rnsd's RPC listener on `transport::shared_instance_rpc`
  (`transport/shared_instance_rpc/paths.rs`), each one fresh connection,
  the mutual handshake, one request and one reply under the caller's
  `timeout`, with the same `RpcEndpoint`, `RpcKey`, `RpcError` and
  `io_kind()` contract as `interface_stats`:
  `path_table(endpoint, key, max_hops: Option<u8>, timeout) ->
  Result<Vec<PathRow>, RpcError>`, `next_hop_interface_name(.., destination,
  ..) -> Result<Option<String>, RpcError>`, `drop_path(.., destination, ..)
  -> Result<bool, RpcError>`, `drop_all_via(.., transport_hash, ..) ->
  Result<u64, RpcError>` and `first_hop_timeout(.., destination, ..) ->
  Result<f64, RpcError>`, the requests `rpc_loop` reads
  (`RNS/Reticulum.py:1274-1334`: `{"get": "path_table", "max_hops": mh}`
  at `:1283-1285`, `{"get": "next_hop_if_name", "destination_hash": d}` at
  `:1289`, `{"get": "first_hop_timeout", "destination_hash": d}` at
  `:1291`, `{"drop": "path", "destination_hash": d}` at `:1305` and
  `{"drop": "all_via", "destination_hash": t}` at `:1306`, whose key is
  `destination_hash` though the value is a transport hash). The
  `#[non_exhaustive]` `PathRow` (`transport/shared_instance_rpc/path_row.rs`)
  carries the six fields `get_path_table` builds
  (`RNS/Reticulum.py:1638-1648`), `hash` and `via` as `AddressHash`,
  `timestamp` and `expires` as `f64`, `hops` as `u8`, `interface` as the
  `str(interface)` form, and `raw`, the whole entry as received. `via` is
  the announce's `received_from`: the relaying transport's identity when
  the announce carried a transport header, the destination hash itself
  when it was heard directly (`RNS/Transport.py:2177-2178`, `:2202`), so a
  direct one-hop row has `via == hash` and `drop_all_via` handed a
  destination hash drops that direct path too (`RNS/Reticulum.py:1691`). Facts
  settled for a shared-instance client: a row's `interface` equals the
  `interface_stats` entry's `name` for the same interface, byte for byte,
  since `ifstats["name"] = str(interface)` (`RNS/Reticulum.py:1527`) and
  `"interface": str(path_table[dst][5])` (`:1645`) are the same `str()` of
  the same object, where `short_name` is `str(interface.name)` (`:1528`)
  and differs, so a row is matched to its interface's `online` by `name`;
  hashes travel as msgpack bin (a 16-byte `bin 8`), the form umsgpack gives
  the `bytes` keys of
  `Transport.path_table` (`RNS/Transport.py:2459`,
  `RNS/vendor/umsgpack.py:505-506`), so a str would miss the entry and
  `drop path` would answer `False`; the `max_hops` key is always present,
  nil for `None`, since rnsd reads `call["max_hops"]` and a missing key
  raises a `KeyError` that `rpc_loop` logs at `RNS/Reticulum.py:1333-1334`
  without answering, leaving the client to its timeout;
  `next_hop_if_name` answers `str(Transport.next_hop_interface(d))`
  (`RNS/Reticulum.py:1715`), the four-character str `"None"` without a path
  (`RNS/Transport.py:3162-3164`), which reads as `None`, and the shared
  instance interface for a destination registered inside the rnsd process
  itself (`RNS/Transport.py:2908-2909`), which the path table never holds
  (`:2211`); a dropped but not yet culled row carries the int `0` where a
  float timestamp normally is (`RNS/Transport.py:3219-3226`), and
  `first_hop_timeout` is the float `MTU * latency + DEFAULT_PER_HOP_TIMEOUT`
  with a path or the int `6` without one (`RNS/Transport.py:3194-3197`), so
  both slots read int or float as a number; a bin of any other length, and
  every other wrong shape, is `RpcError::Decode`. The two drop calls say
  that a `Timeout` or `Io` after the request left the client leaves the
  effect unknown and that repeating them is safe: `drop path` answers `true`
  again until the cull pops the entry (`RNS/Transport.py:1088-1090`) and
  `false` after, and `drop all_via` re-counts the entries still lingering
  before the cull, so a retried count is not additive. `interface_stats`
  now runs on the same private request seam with its request bytes
  unchanged. Pinned by
  `shared_instance_rpc/tests/paths.rs` (the exact request bytes, `max_hops`
  nil and `\x05`, the bin header before the hash, the row decoding with an
  unknown key kept in `raw` and an int `0` timestamp, `"None"` and a real
  name, the bool, the count, the int and float seconds, and the `Decode`
  texts naming the bad key), `shared_instance_rpc/tests/mod.rs` (the
  `interface_stats` request bytes `\x81\xa3get\xafinterface_stats`),
  `tests/shared_instance_rpc_api.rs` (the same vectors from outside the
  crate against a loopback server that completes the stdlib handshake,
  `PathRow` as a `Clone + Debug + PartialEq` value read by name, `Send`
  futures, `max_hops` `0`, `200` and `255` as their integers, a nil next
  hop, a wrong-length `via` and a sixteen-char str `hash` or `via` as
  `Decode`, an empty table as `Ok`, and an honest server silent after the
  request as `Timeout`, `hops` outside a byte, a row short of a field, a
  non-map row and mistyped scalar replies as `Decode`, and two calls in
  flight at once each on their own connection) and the CPython stdlib
  listener
  `python_channel_interop_parts/python_stdlib_listener_rpc_probe.rs`, whose
  `drop path` branch answers whether `destination_hash` arrived as `bytes`
  and whose `path_table` branch logs the `max_hops` it read, the live rnsd
  (RNS 1.5.2) part
  `python_channel_interop_parts/python_shared_instance_rpc_paths_live.rs`,
  where a destination announced by an attached Rust client is listed at
  hops 0 with `via == hash` and `interface` equal to the `interface_stats`
  `name` of the client's `LocalInterface[<port>]` and different from its
  `short_name`, the empty-table and unknown-hash replies decode, a random
  hash drops as false beside the listed row, the immediate re-read after
  `drop_path` is recorded (a row still listed carries timestamp 0), the row
  is gone on the next cull tick (observed about 160 to 220 ms; the test
  polls up to 5 s), the second drop is false, and `drop_all_via(row.via)`
  counts at least 1, with a sibling test running the same row, next-hop and
  first-hop checks against an rnsd spawned with `enable_transport = yes`
  and a `TCPServerInterface` text and a third
  where `path_table(Some(0))` and `Some(255)` both list the hops-0 row
  (`RNS/Reticulum.py:1641`), the matched stats entry reads `online`, and
  `drop_all_via(row.via)` counts 0 once the row is gone, and
  `python_channel_interop_parts/python_shared_instance_rpc_roaming.rs`,
  the roaming proof: an rnsd with two TCP upstreams keeps the stale 1-hop
  row over an interface that went offline, never displaced
  (`RNS/Transport.py:2236-2286`) while
  `RNS/Interfaces/TCPInterface.py:270-296` keeps the reconnecting
  interface registered, a link over the dead row closes with
  `LinkCloseReason::Timeout` first, then `drop_path_settled` plus one
  `request_path` moves the row to the live 3-hop route under the other
  interface's `name` and a link over it comes up;
  `python_channel_interop_parts/python_shared_instance_rpc_roaming_recipe_budget_probe.rs`,
  the README recipe followed on that topology: the row's interface is
  looked up in the stats by `name`, rnsd's `first_hop_timeout` plus 6 s
  per hop and the maintenance job's slack bounds the failed link and the
  one that comes up over B, and a repeated `request_path` after the
  recovery leaves the row on B;
  `python_channel_interop_parts/python_shared_instance_rpc_roaming_restart.rs`,
  the restart variant: an rnsd SIGTERMed persists the stale row to
  `storage/destination_table` (`RNS/Transport.py:3788-3863`), keeping an
  entry whose interface hash is still registered (`:3820-3830`), as an
  offline `TCPClientInterface`'s hash still is; a transport-enabled rnsd
  restores it on start by interface hash
  (`:404-441`, `:2987-2992`) from the row and its cached announce
  (`cache/announces/<packet_hash>`, `:425`, `:433`, written at `:2457`)
  even while that interface is offline, so the dead 1-hop row is back
  after a restart; the same `drop_path_settled` plus one `request_path`
  moves it to the live route and a link comes up; and
  `tests/shared_instance_rpc_paths_probe.rs` (the unix endpoint twin, a
  wrong key as `Authentication` after one dial, a 2000-row reply past
  64 KiB read by name, only the exact str `"None"` as `None`, and
  `drop_all_via` int-only).
- `drop_path_settled(endpoint, key, destination, timeout) -> Result<bool,
  RpcError>` (`transport/shared_instance_rpc/paths.rs`): `drop_path`, then,
  when it answered `true`, `next_hop_interface_name` polled every 50 ms
  until it reads `None`, every dial under the one `timeout`; `Ok(false)` at
  once when there was no path. The window it waits out: `expire_path` only
  zeroes the entry's timestamp and resets `tables_last_culled`
  (`RNS/Transport.py:3219-3226`); the cull that pops the entry runs on the
  next `Transport.jobs` tick (`job_interval = 0.250` at
  `RNS/Transport.py:248`, the gate at `:855`, the pop at `:1088-1090`), and
  until then `path_request` (`RNS/Transport.py:3459`) still answers from
  the dropped entry's cached announce. Observed against rnsd 1.5.2: under
  a millisecond after `drop_path` answered true, `path_table` still lists
  the row with timestamp 0 and `next_hop_interface_name` still names the
  interface; both read as gone at about 160 to 220 ms; `drop_path_settled`
  returns true in about 50 to 180 ms; the cull's bound is one tick,
  250 ms, wherever in the tick the drop lands, and the helper reads it on
  its next 50 ms poll. A path request sent
  right after a bare `drop_path` is answered from the stale entry; a caller
  sends one path request after the helper returns `Ok(true)`. A `Timeout`
  from it is not only a slow cull: the destination may have been re-learned
  from a fresh announce between the pop and a poll, so a caller re-reads
  `path_table` before treating it as a failure, and a destination registered
  inside the rnsd process never reads as `None`. The helper never retries: a
  poll that fails with a transient error is returned as it is, budget left or
  not. The dials are not one transaction: an error after the drop answered
  `true` leaves the drop in place, and a repeated call then answers
  `Ok(false)` once the cull has run, which a retrying caller reads as
  settled. Pinned by
  `shared_instance_rpc/tests/paths.rs` (drop `true` then two names then
  `"None"` as `Ok(true)` under one budget and no sooner than two poll
  intervals, drop `false` as `Ok(false)` after exactly one dial, a next hop
  that never clears as `Timeout` at the budget, a poll meeting a closed
  connection returned as the transient `Io` it is with no retry),
  `tests/shared_instance_rpc_api.rs` (the same from outside the crate; a
  next hop that never clears as `Timeout` within one budget after at least
  five dials at the 50 ms cadence, never one budget per dial; silence after the
  drop as `Timeout` with no poll sent; a wrong-shaped poll reply as `Decode`
  at once after two dials; a server gone after the first poll never reported
  as settled; a mistyped drop reply as `Decode` after one dial with no poll),
  the CPython stdlib listener
  `python_channel_interop_parts/python_stdlib_listener_rpc_probe.rs`,
  `tests/shared_instance_rpc_paths_probe.rs` (one budget shared across a
  drop held for 400 ms and the polls after it, so a never-clearing next
  hop is `Timeout` at the budget and not later; a zero budget as `Timeout`)
  and the live rnsd (RNS 1.5.2) part
  `python_channel_interop_parts/python_shared_instance_rpc_paths_live.rs`,
  where after a re-announce the helper returns `Ok(true)` within two ticks
  with the next hop `None` and the row gone, with and without transport,
  and repeated on the settled row returns `Ok(false)` without polling, and
  `python_channel_interop_parts/python_shared_instance_rpc_paths_recipe_probe.rs`,
  where a path request sent after the helper returned `Ok(true)` is
  forwarded upstream by rnsd (`RNS/Transport.py:3523-3530`) and answered
  with a fresh emission, against the stale answer from the dropped entry
  (`RNS/Transport.py:3459`) that a request right after a bare `drop_path`
  gets. A restart of rnsd does not stand in for the helper: in
  `python_channel_interop_parts/python_shared_instance_rpc_roaming_restart.rs`
  the respawned rnsd restores the dead row from
  `storage/destination_table` and the same `drop_path_settled` plus one
  `request_path` is what moves it to the live route.
- `RpcError::is_transient() -> bool` (`transport/shared_instance_rpc.rs`),
  the retry rule the `Io` and `io_kind()` docs describe as one predicate:
  `Timeout`, or an `Io` or `Connect` whose kind is `ConnectionReset`,
  `ConnectionAborted`, `BrokenPipe` or `UnexpectedEof`;
  `Connect(ConnectionRefused)` and every other variant are not transient.
  The library still never retries. Pinned by
  `shared_instance_rpc/tests/paths.rs` over every variant and kind, and by
  the three consumer-written predicates agreeing with it:
  `tests/shared_instance_rpc_api.rs` (the README rule, kept as the README
  pin), `tests/shared_instance_rpc_io_kind_probe.rs` and the hil poll's
  kind-only predicate in
  `python_channel_interop_parts/python_shared_instance_rpc.rs`, which
  differs from `is_transient()` only on `Timeout`.
- `Transport::path_interface(&AddressHash) -> Option<PathIface>`
  (`transport/links_parts/transport_sections/path_interface.rs`), the
  in-process read of the interface one path rests on, and the
  `#[non_exhaustive]` `PathIface` it returns, read by field: `iface` is
  the interface the announce arrived on, the row slot `next_hop_interface`
  returns (`RNS/Transport.py:3156-3164`, `:4127`); `name` is the interface
  manager's display name, the same source as
  `TransportPathTableEntry::interface_name`, `None` when the interface has
  none or is no longer registered with the manager; `learned_at` is when
  the path was learned: the accepted announce, the restore moment for a
  tunnel restore, and for a disk restore the persisted row's own timestamp
  carried across the restart (`restore_python_entry` keeps it, as Python
  keeps `serialised_entry[1]`, `RNS/Transport.py:419`), the in-process
  analogue of a rnsd `PathRow.timestamp` (`RNS/Transport.py:4122`),
  converted from the entry's `Instant` and so carrying the imprecision of
  sampling the two clocks; the `Instant` does not advance across a system
  suspend, so a path learned before a suspend reads later than it was;
  `hops` is the figure `hops_to` answers. `None` iff the table has no
  entry, the `path_found == false` case of `path_status`, whose shape is
  unchanged; `path_table` exports the same facts for every destination
  whose interface is still registered, while a path whose interface has
  since been detached is omitted there and still returned here, until the
  next cleanup pass, every 10 s, culls an entry whose interface is gone. Only
  Python's path-table branch is mirrored: a destination in `destinations_map`
  answers the shared-instance interface there (`:3163`), where a
  destination of this transport's own has no path table entry and answers
  `None`. A shared-instance client or a direct LAN setup can check the
  interface a path rests on without exporting the whole table: on a failed
  link, read the path's interface, check it against the interface state
  held, and when it is down call `expire_path` then `request_path`. The
  in-process up/down stream is the existing `Transport::interface_events()`,
  where a `Disconnected` followed by `Connecting` or `Connected` means the
  interface came back since the path was learned; no new stream is added.
  Pinned on loopback by `transport/tests_parts/path_interface_api.rs`, from
  outside the crate by `tests/path_interface_api.rs`, which also pins
  `PathIface` as a `Send + Sync` value type, and by
  `tests/path_interface_usage_probe.rs`, which joins the record to
  `interface_events()` by `iface`, walks the `expire_path` then
  `request_path` recipe after the listener goes away, sees a re-announce
  move `learned_at` forward, and reads a path whose interface was detached
  with `name` as `None` while `path_table` omits its row, and by
  `tests/path_interface_usage_probe2.rs`, which reads a two-hop path
  through a transport-enabled relay on the learner's own interface,
  matches the record to the `path_table` row including `learned_at`
  against `timestamp_secs`, and drives the `#[non_exhaustive]` compile
  failures through rustc.

### Changed

- The crate version is `0.18.5`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery. The bump is a patch one under the README
  policy, as `0.15.1`, `0.18.1`, `0.18.2`, `0.18.3` and `0.18.4` were: every
  change since `0.18.4` is additive API a consumer need not opt into (the
  five path calls, `drop_path_settled`, `PathRow`, `is_transient()` on the
  `#[non_exhaustive]` `RpcError`, `path_interface` and the
  `#[non_exhaustive]` `PathIface`) plus the `### Fixed` timing correction
  that sizes the first hop as Python does, with no public item removed or
  changed, so there is no `### Breaking` subsection. The only observable
  behaviour change for an existing consumer is the shorter link
  establishment timeout named in `### Fixed`. `cargo semver-checks` against
  `v0.18.4` reports 0 findings; additive changes are below
  cargo-semver-checks' default lint level, so the patch-level run the
  release check makes has nothing to report, and the release check runs it
  as `tools/scripts/semver-major-findings-check.sh
  coyote-rns-transport-v0.18.4 0`. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_18_5_probe.rs` pins the heading
  date and its place as the first release heading, the subsection set
  `### Added`, `### Changed`, `### Fixed` of this release with no
  `### Breaking`, the four `### Added` items by their names, the `### Fixed`
  bullet's opener, the patch digit and the semver sentence above, the README
  patch-list order with the 0.18.5 block on top, the fourteen parts the
  include-set bullet names, and the usage pins a consumer reads cold: the
  ledger's release patch with its commits, the README consumer note with the
  recovery recipe, the publish contract's two hand pins reading `0.18.5`,
  the release artefacts ASCII with no plan ids, and the test-hygiene claims
  holding in the tree.
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_0_18_1_probe.rs`,
  `release_0_18_2_probe.rs`, `release_0_18_3_probe.rs`,
  `release_0_18_4_probe.rs`, `release_0_18_5_probe.rs`,
  `release_notes_breaking.rs` and `request_layer_api_docs.rs`); the
  patch-list pin opens on the 0.18.5 block and keeps the 0.18.4 block as a
  demoted twin with its needles shared through a const, as the 0.18.3,
  0.18.2, 0.18.1, 0.18.0 and 0.17.0 blocks are; the 0.18.4 probe keeps its
  date pin and no longer claims the first release heading, the ledger
  opening, the README dependency snippet or the manifest version, which
  `release_0_18_5_probe.rs` owns; and the label pins in
  `fork_publish_contract_parts/ledger_contract.rs` read `0.18.5` first,
  with no `Unreleased` label, since a release tree carries no stub.
- Test-only: the mock rnsd peer `shared_instance_rpc/tests/mock_server.rs`
  serves a scripted sequence of connections on one listener
  (`spawn_sequence`, `finish_all`), one per reply the way `rpc_loop` closes
  after each, for the settled-drop pins, and aborts its task when dropped
  unfinished, so a budget that cuts a sequence short leaves no detached
  panic.
- Test-only: the live rnsd harness of the reticulumd `python_channel_interop`
  binary gains `SharedInstanceRpcRnsd::spawn_with_interfaces` in
  `python_channel_interop_parts/python_shared_instance_rpc.rs`, taking the
  whole `[interfaces]` text with `spawn` a wrapper for the AutoInterface
  section, and `LiveSharedInstance::with_transport(bool)` in
  `python_channel_interop_parts/python_shared_instance_live.rs`, driving the
  `enable_transport` line (off by default), both pinned by a config-text
  test; the live path part is unix-only like the io part.
- Test-only:
  the harness support file `tests/support/python_channel_events.rs` gains
  `wait_for_out_link_closed`, the closed event for a given link returning
  its close reason, beside `wait_for_out_link_active`.
- Test-only:
  the full-hash ledger pin in `fork_publish_contract_parts/ledger_contract.rs`
  covered the reopened `## Unreleased` section of `docs/fork/PATCHSET.md`
  while the 0.18.5 work was in progress.
- Test-only: the harness support file `tests/support/python_channel_process.rs`
  gains `terminate_child_gracefully` (SIGTERM to the spawned child, a
  bounded reap, a clean exit asserted) and
  `python_channel_interop_parts/python_shared_instance_rpc.rs` gains
  `SharedInstanceRpcRnsd::stop_gracefully` on it; the roaming part's
  bring-up is the `roaming_topology` fixture the roaming, recipe budget
  and restart parts share;
  `python_channel_interop_parts/graceful_stop_probe.rs` pins
  `terminate_child_gracefully` without Python (SIGTERM not SIGKILL, a
  stubborn child killed and reaped inside the bound, a non-zero exit
  reported, a taken `ChildGuard` inert on drop).
- Test-only: the fork docs contract (`fork_release_docs_contract.rs`,
  `fork_release_docs_contract_parts/request_layer_api_docs.rs`) walks
  `shared_instance_rpc/paths.rs` and `shared_instance_rpc/path_row.rs` and
  `transport/shared_instance_rpc.rs`, so every public item there cites
  Python or says fork-only, holds `PathRow`, `InterfaceStat` and
  `InterfaceStats` to the same read-by-field, `#[non_exhaustive]` shape as
  the other decoded rows, and holds `RpcKey` to private fields.
- Test-only, rustdoc included (no library behaviour change): a pass over the
  rpc and path tests. The stdlib handshake, frame, msgpack and every-error
  helpers, copies of which the four rpc test binaries carried between them,
  are shared from
  `tests/support/stdlib_rpc_handshake.rs`, `tests/support/stdlib_rpc_frame.rs`,
  `tests/support/msgpack_value.rs` and `tests/support/every_rpc_error.rs`;
  `tests/shared_instance_rpc_api.rs` matches the vanished-server case to
  `Connect` or `Io` inside the 700 ms budget (off Windows, where a refused
  loopback connect retries for about a second inside Winsock) and caps the
  silent-server case at 1200 ms;
  `tests/shared_instance_rpc_paths_probe.rs` aborts its canned servers on drop;
  `transport/tests_parts/path_interface_api.rs` pins that `handle_cleanup`
  culls a detached interface's path and restores its row 120 s old; the
  reticulumd interop parts share the take-A-down step and the announce
  waiter, the stdlib listener type-checks every hash it receives as bytes,
  and `python_channel_interop_parts/graceful_stop_probe.rs` pins the stop of
  a child that had already exited;
  `tests/link_establishment_timeout_shared_instance_probe.rs` closes its
  upper bound against the one-hop figure instead of the generic per-hop sum.
  The private module `transport/shared_instance_rpc/path_row.rs` is renamed
  from its path_table file name, with the `PathRow` field cites corrected;
  the `drop_path_settled` rustdoc
  says what a settle cut off by `Timeout` leaves in rnsd's log and how to
  size its budget; the `PathIface::learned_at` rustdoc says that a wall
  clock reading less than the entry's age yields a representable
  `SystemTime` before `UNIX_EPOCH`, as `path_table()`'s `timestamp_secs`
  goes negative, and that the `unwrap_or(UNIX_EPOCH)` arm covers only an
  unrepresentable result.

### Fixed

- The outbound link establishment timeout `Transport::link` gives a new
  link was sized with the next hop interface's hardware MTU (262144 on a
  shared-instance client interface, so about 45 s for a 1-hop path at
  62500 bps) where Python sizes the first hop with the fixed 500-byte
  Reticulum MTU (`RNS/Link.py:282-283`, `RNS/Transport.py:3194-3197`,
  `RNS/Reticulum.py:93`); it is now about 12 s for that path. The first
  hop is still sized from the local next-hop interface's bitrate where a
  Python shared-instance client asks the shared instance for the figure
  (`RNS/Reticulum.py:1728-1732`), a difference of milliseconds when the
  shared instance's next hop is a TCP interface and of seconds behind a
  slow radio hop (about 3.3 s at 1200 bps), recorded in the README
  divergence register with `shared_instance_rpc::first_hop_timeout` as the
  client that reads rnsd's figure. Pinned by
  `transport/tests_parts/establishment_timeout_python_sizing.rs` (a 1-hop
  path over a 262144-byte interface times out between 12.060 and 12.070 s
  and a 3-hop one between 24.060 and 24.070 s, interfaces of 500, 16384
  and 524288 bytes give the same 1-hop timeout, and the maintenance job
  closes the 1-hop link with `Timeout` at 13 s), from outside the crate by
  `tests/link_establishment_timeout_shared_instance_probe.rs` (a client
  attached to a transport-enabled Rust server with a 262144-byte MTU and a
  forced 62500 bps bitrate sees its 1-hop link close with `Timeout` between
  12 s and 14.56 s once the destination's host has left), and observed in
  the roaming live part
  `python_channel_interop_parts/python_shared_instance_rpc_roaming.rs`,
  where the link over the dead 1-hop row closes with `Timeout` inside
  30 s (observed 12.9 s) and in
  `python_channel_interop_parts/python_shared_instance_rpc_roaming_recipe_budget_probe.rs`,
  where the same link closes inside rnsd's own `first_hop_timeout` plus
  6 s per hop and the maintenance job's slack.

## 0.18.4 - 2026-11-20

### Added

- `RpcError::Io(std::io::Error)` on the `#[non_exhaustive]`
  `transport::shared_instance_rpc::RpcError`
  (`transport/shared_instance_rpc.rs`), carrying every io failure after the
  dial succeeded: a failed write or flush, a short read, EOF during the
  handshake or the reply, raised in `shared_instance_rpc/framing.rs`.
  These moved out of `Protocol`, which now means only wrong bytes (a bad
  length, an oversized frame, or an unexpected handshake token), so a
  matcher on `Protocol(_)` that looked for a reset in the message text
  must move to `Io` or to the new
  `RpcError::io_kind() -> Option<std::io::ErrorKind>`, which returns the
  kind behind `Io` and `Connect` and `None` otherwise. The kinds worth
  retrying, with bounded attempts and a short backoff since the library
  itself never retries, are `ConnectionReset`, `ConnectionAborted`,
  `BrokenPipe` and `UnexpectedEof`: rnsd serves dials serially on
  `rpc_loop` (`RNS/Reticulum.py:1274-1334`) behind a `Listener`
  (`RNS/Reticulum.py:364`) left at the default `backlog=1` of the stdlib
  `multiprocessing.connection` `Listener.__init__`, and macOS resets an
  overflowed dial before `connect()` returns, so the kind can also
  arrive on `Connect`; `Connect` with `ConnectionRefused` stays outside the
  retry set (Windows renders a full backlog that way too). The
  `#FAILURE#` write to a departed server stays `Authentication`. Pinned by
  `shared_instance_rpc/tests/mod.rs`
  (`Script::Close` and the re-pinned `truncated_frame_is_io_unexpected_eof`,
  `send_frame` to a dropped peer as `Io` of kind `BrokenPipe`, a reply cut
  short after its header as `Io` of kind `UnexpectedEof`, garbage and
  oversized frames staying `Protocol` with no io kind),
  `tests/shared_instance_rpc_api.rs` (eight variants, `Connect` yielding
  `Some(ConnectionRefused)`, an accept-then-shutdown listener yielding `Io`,
  the retry rule as a consumer writes it over every variant, and loopback
  servers that write garbage, stay silent or hang up mid-frame, and one
  that resets after a whole challenge as `Io` or `Connect` of a retryable
  kind, since on macOS the reset can land before the dial's `connect()`
  returns),
  `tests/shared_instance_rpc_io_kind_probe.rs` (a valid challenge then a
  FIN is `Io`, never `Authentication`; an honest handshake then a FIN
  instead of a reply; the unix-socket close-at-once twin; a missing unix
  path as `Connect` of kind `NotFound` and a stale socket file as `Connect`
  of kind `ConnectionRefused`; a `backlog=1` listener under four dials
  yielding only `Timeout` or a retryable kind, off Windows; an
  accept-then-RST before any byte as `Io` or `Connect` of a retryable kind;
  the oversized, wide, negative and empty frame headers as `Protocol` with
  no io kind; and the stage boundaries a retrying caller must not confuse:
  a half-written header then silence as `Timeout`, a non-`#WELCOME#`
  verdict after a correct answer as `Authentication`, an oversized reply
  header after an honest handshake as `Protocol`, a well-framed reply of
  the wrong shape as `Decode`, none with an io kind, and an honest
  handshake then a reset instead of a reply as `Io` of a retryable kind),
  `tests/shared_instance_rpc_departed_server_python_probe.rs`
  (`honest_rst`: a CPython server resetting after the request is `Io` of
  kind `ConnectionReset`, off Windows), the hil poll
  `python_channel_interop_parts/python_shared_instance_rpc.rs`, which now
  retries through `io_kind()`, and the Python-in-the-loop
  `python_channel_interop_parts/python_shared_instance_rpc_io.rs` (three
  concurrent dials against rnsd 1.5.2, every failure `Timeout` or a
  retryable kind).

### Changed

- The crate version is `0.18.4`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery. The bump is a patch one under the README
  policy, as `0.15.1`, `0.18.1`, `0.18.2` and `0.18.3` were: every change
  since `0.18.3` is additive API a consumer need not opt into (a new variant
  on the `#[non_exhaustive]` `RpcError` and the `io_kind()` accessor), with
  no public item removed or changed, so there is no `### Breaking`
  subsection. The only observable change for an existing matcher is an io
  failure after connect surfacing as `Io` instead of `Protocol`, as the
  `### Added` bullet's migration sentence says. `cargo semver-checks`
  against `v0.18.3` reports 0 findings; additive changes are below
  cargo-semver-checks' default lint level, so the patch-level run the
  release check makes has nothing to report, and the release check runs it
  as `tools/scripts/semver-major-findings-check.sh
  coyote-rns-transport-v0.18.3 0`. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_18_4_probe.rs` pins the heading
  date and its place as the first release heading, the subsection set
  `### Added`, `### Changed` of this release with no `### Breaking` and no
  `### Fixed`, the one `### Added` item by its name, the patch digit and
  the semver sentence above, the README patch-list order with the 0.18.4
  block on top, the thirteen parts the include-set bullet names, and
  the usage pins a consumer reads cold: the ledger's release patch and
  adopted-commit attribution, the README consumer note with the retry rule
  and the publish contract's two hand pins reading `0.18.4`.
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_0_18_1_probe.rs`,
  `release_0_18_2_probe.rs`, `release_0_18_3_probe.rs`,
  `release_0_18_4_probe.rs`, `release_notes_breaking.rs` and
  `request_layer_api_docs.rs`); the patch-list pin opens on the 0.18.4
  block and keeps the 0.18.3 block as a demoted twin with its needles
  shared through a const, as the 0.18.2, 0.18.1, 0.18.0 and 0.17.0 blocks
  are; the 0.18.3 probe keeps its date pin and no longer claims the first
  release heading, the ledger opening, the README dependency snippet or the
  manifest version, which `release_0_18_4_probe.rs` owns; and the label
  pins in `fork_publish_contract_parts/ledger_contract.rs` read `0.18.4`
  first, with no `Unreleased` label, since a release tree carries no stub.
- README fork framing, docs only, no library change: the crate README's
  `## What this is` now says what Coyote is, why this fork of upstream
  `reticulum-rs-transport` exists and what differs from upstream, by theme,
  each item linked to the section that documents it, and moves the
  versioning policy under a `### How it tracks upstream` subsection; the
  repository README leads with the fork (title, badges and intro name this
  repository and `coyote-rns-transport`) and keeps upstream's workspace
  documentation under an `## Upstream LXMF-rs` heading. The full-hash
  ledger pin in `ledger_contract.rs` covered the reopened `## Unreleased`
  section of `docs/fork/PATCHSET.md` while the 0.18.4 work was in
  progress.

## 0.18.3 - 2026-11-19

### Added

- `Transport::interface_peer_count(&AddressHash) -> Option<u64>`
  (`transport/core_parts/interface_events.rs`), a fork-only twin of
  `interface_connect_count` that reads the AutoInterface discovery peer
  table length behind an interface: what Python reports as
  `len(interface.peers)` in `RNS/Reticulum.py:1501-1503`, over the dict at
  `RNS/Interfaces/AutoInterface.py:126`, and rnstatus prints at
  `RNS/Utilities/rnstatus.py:555-556`. `None` collapses two cases: no
  record carries the address (never minted, built with
  `InterfaceChannel::new` as tests do, or stopped and pruned), and the
  record carries no counter, which is every interface kind other than an
  AutoInterface host and its virtual children (TCP, UDP, serial, KISS,
  RNode, pipe and the rest), the shared instance's interface, and a
  manager-minted channel that no `InterfaceManager::set_peer_counter` call
  reached. A virtual child registered on the AutoInterface's host channel
  answers its host's count. Behind it, `InterfaceManager::set_peer_counter`
  (pub, `iface_parts/interfacemanager_events.rs`) installs a counter on a host
  and the virtual children already registered on it and returns `false`,
  installing nothing, when no record carries the host; a child registered
  later copies it from the host, and `InterfaceManager::peer_count` reads
  it; `AutoRuntimeStatusHandle::peer_count`
  (`auto_runtime_parts/plan_builder.rs`) reads the counter
  `from_startup_plan` mints beside the inner mutex, shared by every clone
  of the handle, and `AutoRuntimeStatusHandle::to_json()` carries the same
  value under the `"peers"` key, always present, which reticulumd's status
  refresher copies into `_runtime.auto.carrier_runtime` of
  `daemon_status_ex` and rnstatus-rs (rns-tools
  `src/bin/shared/rnstatus.rs`) renders as `peers=N` on the auto line; the
  spawn path adopts the handle's counter into the discovery state, or
  keeps the state's own when no handle is given, and installs it on the
  bridge's host channel under one manager lock
  (`autoruntimeplan_sections/peer_counter_wiring.rs`); and
  `AutoPeerTable` (`iface/auto_parts/multicastaddresstype.rs`) publishes
  its length into the counter with `Release` after every insert, expiry
  and adopted-device removal. Nothing publishes 0 when the runtime stops:
  the counter keeps its last value, so the manager read stays `Some(last)`
  until the host record is pruned, then `None`, and a handle keeps reading
  the last value. Additive, with no signature changes, so cargo
  semver-checks reports nothing. Python exposes the count only through
  rnstatus and its RPC; the fork also exposes it in-process. Pinned by
  `iface/auto_runtime_parts/tests_sections/auto_peer_count_pins.rs`
  (manager-level `Some(0)` to `Some(1)` to `Some(0)` with a virtual child
  sharing the host's count, the handle adopting direction, the table
  counter across adopted-device removal and a counter swap, the `"peers"`
  key following the counter, and spawned loopback runtimes whose handle
  and bridge host channel read an admitted peer and keep it after stop,
  and the host reading `None` once a send observes the stopped runtime's
  closed tx queue while the handle keeps the last value),
  `tests/interface_peer_count_api.rs` (`None` for a plain TCP client, the
  shared instance and a bare channel; `Some(n)` and child sharing through
  the public setter; `None` after `Transport::stop` prunes every record),
  `tests/interface_peer_count_probe.rs` (a public discovery state driving
  a host count through add, refresh and expiry; a clone sharing the
  counter; two hosts separate; a later install replacing host and
  children; a stopped child keeping the host count while a stopped host
  reads `None`; an install aimed at a child touching only that child),
  `iface/auto_runtime_parts/tests_sections/auto_peer_count_probe.rs` (a
  spawn without a handle installing the state's counter on the bridge
  host; a spawned runtime alone reading zero across an announce interval;
  and an ignored slow test that waits out the 22 s peering timeout to read
  the count back down, run by the hil `auto-peer-count-timeout` case of
  `tests/hil/cases/core.toml`, whose case names
  `fork_publish_contract_parts/hil_core_case_names_probe.rs` pins to the lib
  tests they run), `tests/auto_status_handle_peers_json_probe.rs` (an
  external consumer reading the always-present `"peers"` key as u64: 0 on
  a fresh handle, 1 together with the transport read once a loopback peer
  is admitted, a clone agreeing, the JSON still 1 after stop while the
  transport reads `Some(1)` until `stop_interface` prunes the host, then
  `None` with the handle still 1, and the key following an admitted peer
  on a handle spawned without a transport bridge), the reticulumd refresh
  pin (`bootstrap_parts::module_core`, the `peers` key riding through to
  `carrier_runtime`) and the rnstatus unit and CLI pins
  (`src/bin/shared/rnstatus.rs`, the `rnstatus_cli` test and the rns-tools
  `rnstatus_peers_cli` test: `peers=0` printed when the key is present
  with zero, no `peers=` token on the auto line when the key is absent,
  `peers=7` in the slot after `replaced=`, a null `peers` treated like an
  absent key, a non-u64 value (a string, a negative number or a float)
  omitted, and a `u64::MAX` count printed in full), and by the reticulumd
  `auto_peers_daemon_status_probe` test (a real reticulumd with one auto
  interface answering `daemon_status_ex` with `peers` present and `0`).
- `transport::shared_instance_rpc` (`transport/shared_instance_rpc.rs`), a
  fork-only client of the rnsd shared instance's RPC listener, the
  `multiprocessing.connection.Listener` a Python shared instance opens at
  `RNS/Reticulum.py:363-367` and serves from `rpc_loop`
  (`RNS/Reticulum.py:1274-1334`), for the `interface_stats` call rnstatus
  makes (`RNS/Reticulum.py:1397-1402`). Six public items: `RpcEndpoint`
  (`Tcp`, and `Unix` on unix targets, with `default_tcp()` =
  `127.0.0.1:37429` and `for_instance(name)` = the abstract socket
  `rns/{name}/rpc` on Linux and Android, `default_tcp()` elsewhere, after
  `use_af_unix` at `RNS/Reticulum.py:353-358` and `:725-727`); `RpcKey`
  (`from_hex` for a configured `rpc_key`, `RNS/Reticulum.py:499-505`,
  taking the hex digits `bytes.fromhex` accepts without its whitespace
  tolerance and refusing an empty key where Python would run the listener
  with an empty `authkey`, `RNS/Reticulum.py:360-364`, a refusal the
  README's divergence register lists; `from_transport_identity_file` for
  Python's default key, the SHA-256 of the 64-byte transport identity
  private key, `RNS/Reticulum.py:360-361`; `Debug` prints
  `RpcKey(redacted)`); `RpcError` (`Connect(io::Error)` for the dial
  itself, `Authentication`, `Protocol(String)` for a malformed or oversized
  frame or an io error after connect (except the failure notice to a
  server that has already hung up, which stays `Authentication`),
  `Decode(String)`, `UnsupportedDigest(String)`, `InvalidKeyMaterial`,
  `Timeout`);
  `InterfaceStats { interfaces, raw }` and `InterfaceStat { name,
  short_name, kind, online, peers, clients, rxb, txb, raw }` decoded from
  the `get_interface_stats` dict (`RNS/Reticulum.py:1405-1628`; `kind` is
  Python's `type`, `online` its `status`, `peers` and `clients` read `None`
  for an absent or nil key, `RNS/Reticulum.py:1409-1410` and
  `:1501-1503`); and `interface_stats(&endpoint, &key, timeout)`, one
  fresh connection per call with connect, handshake, request and reply
  under the one budget. `RpcEndpoint`, `RpcError`, `InterfaceStats` and
  `InterfaceStat` are `#[non_exhaustive]`: match the enums with a wildcard
  arm and destructure the structs with `..`. The request is the constant
  msgpack bytes of `{"get": "interface_stats"}` (`RNS/Reticulum.py:1400`).
  The handshake is the stdlib's mutual HMAC exchange
  (`connection.py:917-1006`) over its signed 32-bit, optionally 64-bit,
  length-prefixed frames (`connection.py:427-458`): the client answers the
  server's challenge and then delivers its own, in the modern `{digest}`
  form (md5, sha256, sha384, sha3_256, sha3_384 accepted; the client
  challenges with sha256) or the legacy raw HMAC-MD5 form of a Python 3.11
  or older server, following the server's form; every auth frame is capped
  at 256 bytes and the reply at 16 MiB before allocation. Additive, with
  no signature changes, so cargo semver-checks reports nothing. New
  dependencies `md-5` and `sha3` for the digest table. Pinned by
  `src/transport/shared_instance_rpc/tests/mod.rs` (a TCP-loopback mock
  server speaking the server half in both forms and the `{sha3_384}` and
  `{md5}` digests, with the client's answer and challenge frames
  inspected; the wrong-key, bad-answer, unsupported-digest, truncated,
  oversized, silent and short-challenge failures; the key derivations and
  the whitespace refusal, the redacted `Debug`; the decode shape rules; the
  unix socket round trips, the wide and negative frame headers and the
  digest lock; a legacy answer to a modern challenge, the 16 MiB reply cap,
  a hand-built big-endian frame header and the empty `{}` digest prefix;
  and the stdlib known-answer vectors from CPython's
  `connection.py:917-942`) and
  `tests/shared_instance_rpc_api.rs` (the seven variants behind a wildcard
  arm, the `Error + Send + Sync` bound, the `RpcEndpoint` variants behind a
  wildcard arm, the endpoint defaults per OS, the key parsing, the `Send`
  future, the closed-port `Connect` and the README recipe's lines run, the
  test supplying the endpoint),
  `tests/shared_instance_rpc_departed_server.rs` (a stdlib-faithful mock
  on a loopback socket: an honest server serves the reply, a one-byte and
  a 200-byte key pass the handshake, and a server that answers our
  challenge wrong and closes with a FIN at once reads as `Authentication`
  every time; the write-error arm itself, a `#FAILURE#` notice the client
  cannot deliver, is pinned by
  `failure_notice_on_a_broken_pipe_is_still_authentication` in
  `src/transport/shared_instance_rpc/tests/mod.rs`, the pin of record, and
  exercised against CPython's own `multiprocessing.connection` server in
  `tests/shared_instance_rpc_departed_server_python_probe.rs`, whose reset
  mode, `SO_LINGER 0`, makes the `#FAILURE#` write fail outright), and by
  `python_shared_instance_rpc.rs` of the reticulumd `python_channel_interop`
  binary (a live Python rnsd, RNS
  1.5.2, is the shared instance with one `AutoInterface` configured in a
  top-level `[interfaces]` section, `RNS/Reticulum.py:748-752`: the key
  derived from its `storage/transport_identity` passes the listener's
  handshake, and the first reply after the listener binds, served by
  `rpc_loop` to the same request rnstatus sends, `RNS/Reticulum.py:1274-1334`,
  `:1397-1402`, carries the `AutoInterface` entry online with `peers`
  `Some(0)` and the `LocalServerInterface` entry with `peers` `None`,
  `RNS/Reticulum.py:1501-1503`; a wrong key is `Authentication` and the
  server goes on serving the next connection; a configured `rpc_key` is
  honoured by `from_hex` and the identity-derived key is then refused,
  `RNS/Reticulum.py:499-505`; and on Linux `for_instance` over the abstract
  socket, `RNS/Reticulum.py:353-358`, reads the same), and by
  `python_shared_instance_rpc_probe.rs` of the same binary (Python's own
  `multiprocessing.connection.Client`, the client rnstatus uses, read as
  an independent oracle of the same listener and agreeing with the typed
  reply on the interface set, kinds, online flags, peer and client
  counts; the typed fields as projections of the raw per-interface maps;
  three back-to-back reads agreeing; and a zero budget returning at once,
  as `Timeout` or as the reply when the loopback exchange beats the
  timer's first tick, never a hang), and by
  `python_stdlib_listener_rpc_probe.rs` of the same binary (CPython's own
  `multiprocessing.connection.Listener`, the class rnsd opens, run with a
  one-byte and a sixteen-byte `authkey`, both passing the handshake through
  `from_hex`, and refusing a wrong key with its own `#FAILURE#`, read as
  `Authentication`).
- `AnnounceEvent::emitted`, `AnnounceEvent::random_blob` and
  `Transport::latest_announce_emitted(&AddressHash) -> Option<u64>`:
  the emission time of an announce in whole seconds of the emitter's
  clock, the 10-byte random blob it was decoded from (5 random bytes, then
  the emission second big-endian in bytes 5..10, `RNS/Transport.py:2217`,
  `:3725-3726`), and the newest emission second among the random blobs the
  path table holds for a destination, as Python's
  `timebase_from_random_blobs` computes it (`RNS/Transport.py:3729`):
  `None` without a path table entry, `Some(0)` for an entry without blobs,
  as that function returns 0 for an empty list. A transport relay
  answering a path request from its stored announce replays the bytes
  unchanged (`RNS/Transport.py:3459-3473`), so the event carries the
  original blob and second under `is_path_response`; a destination
  answering a path request itself builds a fresh announce
  (`RNS/Destination.py:308`), a fresh emission. The accessor is path-table
  state: `expire_path` removes it, `deregister_destination` leaves it
  standing. Pinned by `tests/announce_emitted_api.rs`,
  `transport/tests_parts/two_transport_loopback_announce_emitted.rs`,
  `tests/announce_emitted_probe.rs` (a peer that joins after the
  destination announced hears only the relay's path response: it carries
  the original blob and second, older than the request clock, the same
  again after an expire, no second event for a known blob at an equal
  second, and the newest announce once the destination re-announces) and
  `python_channel_interop_parts/python_shared_instance_announce_emitted.rs`
  of the reticulumd `python_channel_interop` binary (a live Python rnsd,
  RNS 1.5.2, is the shared instance that relays and replays).

### Changed

- The crate version is `0.18.3`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery. The bump is a patch one under the README
  policy, as `0.15.1`, `0.18.1` and `0.18.2` were: every change since
  `0.18.2` is additive API a consumer need not opt into (the
  `interface_peer_count` read, the `shared_instance_rpc` client, and the
  `emitted` and `random_blob` fields with `latest_announce_emitted`), with
  no public item removed or changed, so there is no `### Breaking`
  subsection. `cargo semver-checks` against `v0.18.2` reports 0 findings;
  additive changes are below cargo-semver-checks' default lint level, so
  the patch-level run the release check makes has nothing to report, and
  the release check runs it as `tools/scripts/semver-major-findings-check.sh
  coyote-rns-transport-v0.18.2 0`. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_18_3_probe.rs` pins the heading
  date and its place as the first release heading, the subsection set
  `### Added`, `### Changed` of this release with no `### Breaking` and no
  `### Fixed`, the three `### Added` items by their names, the patch digit
  and the semver sentence above, the twelve parts the include-set bullet
  names, the README patch-list order with the 0.18.3 block on top, and the
  usage pins a consumer reads cold: the ledger's release patch and probe
  attribution, the README consumer note and the publish contract's two hand
  pins reading `0.18.3`.
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_0_18_1_probe.rs`,
  `release_0_18_2_probe.rs`, `release_0_18_3_probe.rs`,
  `release_notes_breaking.rs` and `request_layer_api_docs.rs`); the
  patch-list pin opens on the 0.18.3 block and keeps the 0.18.2 block as a
  demoted twin with its needles shared through a const, as the 0.18.1,
  0.18.0 and 0.17.0 blocks are; the 0.18.2 probe keeps its date pin and no
  longer claims the first release heading, which `release_0_18_3_probe.rs`
  owns; and the label pins in `fork_publish_contract_parts/ledger_contract.rs`
  read `0.18.3` first, with no `Unreleased` label, since a release tree
  carries no stub.

## 0.18.2 - 2026-11-16

### Added

- `SharedInstanceOptions::with_tunnel_synthesis(bool)`
  (`transport/shared_instance.rs`), a fork-only `#[must_use]` builder that
  chains with the other options. With it set,
  `Transport::attach_shared_instance`
  (`links_parts/transport_sections/shared_instance.rs`) synthesizes a
  tunnel on the client interface at attach and the reconnect consumer
  (`links_parts/transport_sections/shared_instance_reconnect.rs`)
  re-synthesizes it at once on every reconnect, so the shared instance
  restores the paths it learned over the connection when the client comes
  back. Off by default, as Python's local client synthesizes no tunnel (its
  reconnect job at `RNS/Interfaces/LocalInterface.py:178-181` only
  re-announces, and the file has no tunnel code anywhere; `wants_tunnel` is
  set only on the network-facing clients, `RNS/Interfaces/TCPInterface.py:179`).
  Opt in only when a single transport holds the identity and wants its
  paths restored on a reconnect; see Fixed for why two transports on one
  identity cannot. The reconnect consumer is spawned with the options
  struct in place of the reconnect wait and the disconnect-reasons flag,
  and a reconnect with the option off records "reconnected, tunnel
  synthesis is off" at debug. The option has no public getter;
  `Transport::synthesize_tunnel_on_interface` stays public for a caller
  that wants a tunnel on its own terms. A consumer that relied on the
  0.15.1 to 0.18.1 tunnel to have its paths restored on a reconnect keeps
  it with `SharedInstanceOptions::with_tunnel_synthesis(true)`; the
  default flip changes no signature, so cargo semver-checks reports
  nothing for it. Pinned by
  `transport/tests_parts/two_transport_shared_instance_tunnel_default.rs`
  (two default-option clients on one shared instance: no tunnel in its
  table at attach or after a restart, announces learned at one hop, links
  opened both ways, and each reconnect recording the "tunnel synthesis is
  off" line) and `tests/shared_instance_tunnel_synthesis_api.rs` (against
  a raw listener: the default and an explicit `false` write nothing on the
  first stream or on the one a forced drop reopens, the opt-in writes the
  tunnel packet on both, the last builder call wins and chains around the
  other options, the read-back accessor fails to compile outside the
  crate, and `Transport::synthesize_tunnel_on_interface` called by hand
  still writes the packet) and `tests/shared_instance_tunnel_synthesis_probe.rs`
  (the opted-in frame decodes to the Data packet for the tunnel-synthesis
  destination carrying the transport's public key and the attached
  interface hash, the reopened stream carries the same, a reattach follows
  the new attach's options, a Unix endpoint honours it, and dropping the
  builder's return value is refused under `deny(unused_must_use)`); the
  tunnel pins in
  `transport/tests_parts/two_transport_shared_instance.rs`,
  `two_transport_shared_instance_reconnect.rs`,
  `two_transport_shared_instance_storm.rs`,
  `two_transport_shared_instance_probe5.rs`,
  `two_transport_shared_instance_probe7.rs`,
  `two_transport_shared_instance_probe10.rs`,
  `two_transport_shared_instance_probe16.rs`,
  `two_transport_shared_instance_probe17.rs`,
  `two_transport_shared_instance_probe17_unix.rs`,
  `two_transport_shared_instance_state_events.rs` and
  `two_transport_shared_instance_state_events_probe.rs` now opt in.

### Changed

- The crate version is `0.18.2`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery. The bump is a patch one under the README
  policy, as `0.15.1` and `0.18.1` were: every change since `0.18.1` is
  either additive API a consumer need not opt into (the
  `with_tunnel_synthesis` builder) or a change to default behaviour that
  corrects it toward Python RNS (tunnel synthesis off by default, one link
  request, the fail-fast activation wait, shared-instance announce admission
  and the 1.5.2 limiter constants), with no public item removed or changed,
  so there is no `### Breaking` subsection. `cargo semver-checks` against
  `v0.18.1` reports 0 findings; additive changes are below
  cargo-semver-checks' default lint level, so the patch-level run the
  release check makes has nothing to report, and the release check runs it
  as `tools/scripts/semver-major-findings-check.sh
  coyote-rns-transport-v0.18.1 0`. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_18_2_probe.rs` pins the heading
  date and its place as the first release heading, the subsection set
  `### Added`, `### Changed`, `### Fixed` of this release with no
  `### Breaking`, the opt-in builder under `### Added`, the single-request
  and fail-fast bullets under `### Changed` by their opening words, the
  patch digit and the semver sentence above, the two `### Fixed` bullets by
  their opening words, and the README patch-list order with the 0.18.2
  block on top.
- A pending outbound link now sends its link request once and is closed
  with `LinkCloseReason::Timeout` at its establishment timeout. The link
  maintenance job (`transport/jobs_parts/link_maintenance.rs`) no longer
  repeats a byte-identical request every 6 s (the private
  `INTERVAL_OUTPUT_LINK_REPEAT` in `transport/mod.rs` is gone), which
  matches Python, where the request goes out once (`RNS/Link.py:313-320`)
  and the establishment timeout is the only bound (`RNS/Link.py:722-729`
  and `:732-739`).
  The repeat rarely landed: on every hop that had seen the first request
  the duplicate filters drop it (Python re-admits only announces,
  `RNS/Transport.py:1668-1679`; this crate's
  `transport/inbound_processing.rs` gives `LinkRequest` no duplicate
  allowance).
  The upstream `reticulum-rs-transport` behaviour this replaces was
  inherited, not fork-added. The "repeat link request" warn disappears. A
  direct second `Link::request()` on a pending link is still allowed and
  still does not restart the establishment clock. Pinned by
  `transport/tests_parts/pending_out_link_establishment_timeout.rs` (no
  second request inside the timeout),
  `transport/tests_parts/pending_out_link_rediscovery.rs` (quiet until the
  timeout close), `tests/pending_link_single_request_probe.rs` (the
  timeout close and the decoded frame from outside the crate: one
  `LinkRequest` frame on a raw listener's stream over twice a 2 s
  establishment timeout, then the `Closed` event with reason `Timeout`)
  and `tests/pending_link_single_request_default_timeout_probe.rs` (with
  nothing overridden, one `LinkRequest` over 8 s on a raw listener's
  stream, past the 6 s mark at which the repeat used to fire, the link
  still pending at the end of the window, then the `Closed` event with
  reason `Timeout` once the clock is shortened; and a fresh `link()` after
  a timeout close sending its own single request) and
  `tests/pending_link_single_request_concurrent_probe.rs` (two pending
  links opened back to back each send one request to their own destination
  and both close with `Timeout`; a 300 ms timeout, shorter than the
  maintenance tick, still sends exactly one request).
- Test-only: `tests/shared_instance_tunnel_default_relay_probe.rs` pins
  that two default-option clients on a `TcpServer` shared instance, plain
  and flagged, learn each other and open links both ways across a
  shared-instance restart; the daemon's
  `bootstrap_interface_startup_parts::shared_instance_attach_probe_tests`
  gains a pin that the local-client attach writes nothing on the accepted
  stream until a tunnel is asked for by hand.
- `delivery::await_link_activation` (`delivery.rs`) now returns
  `io::ErrorKind::ConnectionAborted` with "link closed before activation:
  <reason>" as soon as the link reads `LinkStatus::Closed` (its
  `LinkEvent::Closed` on `Transport::out_link_events` wakes the wait to
  reread the link), naming the `LinkCloseReason` (`Timeout`, `InitiatorClosed`,
  `DestinationClosed`; `unknown` when the link carries none), instead of
  waiting out the caller's own timeout. That timeout still answers
  `TimedOut` with the unchanged text, and a closed event channel still
  answers `UnexpectedEof`. Python's watchdog closes a pending link at its
  establishment timeout (`RNS/Link.py:722-729`), and with broadcast on a
  link to an unknown destination carries the transport-sized establishment
  timeout of about 774 s (`6 s + 6 s x PATHFINDER_M`), now the only bound
  on it since the request goes out once; a caller waiting with a long
  timeout learns of that close at the close. `reticulumd`'s
  `open_refreshed_remote_link` (the daemon's bridge remote-control link
  module), which refreshed the propagation node path and retried only on
  `TimedOut`, now retries on that `ConnectionAborted` too, so a link the
  establishment timeout closes before the daemon's own wait ends still
  gets its one refresh and retry; that module's unit tests pin it (the
  first pending link is closed under the wait, exactly one more link
  request follows the refresh, and the final error names the close).
  Pinned by `tests/link_activation_closed_probe.rs` (a 2 s establishment
  timeout ends a 60 s wait with `ConnectionAborted` naming `Timeout` within
  4 s; `Link::close()` on a pending link ends it naming `InitiatorClosed`
  within 1.5 s), `tests/link_activation_closed_usage_probe.rs` (a link
  already closed when the wait starts answers at once from the status
  read, with the exact text; a repeated wait answers the same way; two
  waiters on one link both learn of the one close; a short wait on an
  open pending link still answers `TimedOut`),
  `tests/link_activation_closed_busy_transport_probe.rs` (a `Closed` event
  the broadcast channel dropped under a burst of more than 1024 closes
  still ends the wait from the status read, not with `UnexpectedEof`; a
  wait the caller cancelled under `tokio::time::timeout` leaves a second
  wait able to see the close; a link to a destination without a path
  entry carries the transport-sized establishment timeout of about 774 s
  until the caller shortens it),
  `tests/link_activation_closed_teardown_restart_probe.rs` (`Link::teardown()`
  on a pending link ends the wait naming `InitiatorClosed`; after
  `Link::restart()` a fresh wait runs to its own deadline with `TimedOut`
  rather than failing fast on the earlier close, and a second close ends
  the next wait again) and
  `fork_release_docs_contract_parts/crate_readme_sections.rs` (the README
  section's claims), with `tests/link_activation_deadline_api.rs` and
  `tests/link_activation_max_timeout_probe.rs` still pinning the
  `TimedOut` path.
- Test-only: `tests/pending_link_single_request_usage_probe.rs` pins the
  consumer side of the one-request rule: a pending link on a transport
  with no interface at all is closed once with `Timeout` on the
  maintenance tick after a 2 s establishment timeout, `Link::close()` on a
  pending link publishes `InitiatorClosed` once and puts no further link
  request on the wire, and no "repeat link request" record is logged
  across the 6 s mark at which the removed repeat used to fire;
  `tests/pending_link_single_request_consumer_repeat_probe.rs` pins that a
  consumer's direct second `Link::request()` goes out without restarting
  the establishment clock, and that the timeout close is followed by one
  path request and no further link request.
- Test-only: the 2 s spacings and the `ingress_control: Some(false)` that
  kept a second announce on a fresh loopback interface out of the old
  two-sample ingress measurement are gone from
  `transport/tests_parts/two_transport_loopback_requests_routing.rs`,
  `transport/tests_parts/two_transport_loopback_requests_receipt_stop.rs`,
  `transport/tests_parts/two_transport_destination_desc_probe2.rs` and
  `tests/request_receipt_readme.rs`, each of which puts exactly two announces
  on that interface (see Fixed for the three-sample floor).
- Test hygiene, test-only: the integration probes of this section share one
  `tests/support/` harness instead of a copy each. The five single-request
  probes take `tests/support/read_for.rs`, `tests/support/packets_in.rs`,
  `tests/support/link_requests_to.rs`, `tests/support/closed_event_for.rs`,
  `tests/support/initiator_on_a_silent_listener.rs`,
  `tests/support/unknown_destination.rs` and `tests/support/broadcasting.rs`;
  the shared HDLC scanner in `packets_in` rescans from a frame's closing
  flag instead of stepping past it and counts a frame that shares its
  opening flag with the previous closing flag, which production readers
  would drop, so the probes pin what the client sent; the shared
  `closed_event_for` bounds the whole wait by one deadline where the
  single-request probe's copy re-armed its timeout per event;
  `tests/packets_in_scanner_pin.rs` pins the scanner at the byte level on
  doubled-flag, shared-flag and trailing-partial streams; the shared
  `closed_event_for` and the two probes' local copies panic naming the lag
  on a lagged broadcast receiver, since they pin "published once". The
  activation probes share `tests/support/assert_closed_before_activation.rs`;
  the announce-admission
  probes share `tests/support/hold_log.rs`, `tests/support/learn_all.rs`,
  `tests/support/tcp_server_on.rs`, `tests/support/register_destinations.rs`,
  `tests/support/announce.rs`, `tests/support/announce_within.rs`,
  `tests/support/stop_all.rs` and `tests/support/wait_until_within.rs`; the
  four shared-instance attach tests this run touched share
  `tests/support/next_event.rs`, `tests/support/attach_with_events.rs` and
  `tests/support/serve_connected.rs`; the relay, one-identity and
  reconnect probes share `tests/support/await_connected.rs`,
  `tests/support/learn_announce.rs` and `tests/support/await_activated.rs`,
  each taking a caller-supplied `within`. Three probes are adopted:
  `tests/link_activation_closed_other_link_probe.rs` (a `Closed` event for
  another link id does not end an activation wait; a neighbour's hand close
  or establishment-timeout close leaves the wait running to its own
  deadline or its own close), `tests/link_activation_closed_wake_probe.rs`
  (three tests: a hand close under the wait returns within 100 ms on at
  least five of six links, so the `Closed` event wakes the reread rather
  than the 250 ms poll; a close and `Link::restart()` in one lock scope
  before the reread leaves the wait running to its own deadline; and a
  close and `Link::request()` in one lock scope does the same, the link
  re-pended under a fresh id) and
  `tests/announce_admission_unix_probe.rs`
  (Unix only; a flagged `LocalUnixServer` and its default-option clients
  never ingress-limit, an unflagged one holds the third of three announces
  100 ms apart). Unit pins are tightened: one
  `SharedInstanceServer::tunnel_count`, whose rustdoc names the clear it
  still performs, replaces two helpers that each cleared the tunnel table
  to count it, the tunnel-default reconnect records are checked for their
  iface value, the storm restart pin runs once per tunnel posture and
  counts that posture's exact reconnect line, the aged pending
  link pin asserts `LinkStatus::Pending` inside its quiet window, the
  learned and path-response holding pins run
  `admit_announce_before_queue` under `hold_everything_rate_limit()` after
  priming the interface with three unknown announces and checking a fourth
  is held, so the admission they assert is the limiter's exemption,
  `connector_with` is folded into `connector` (its unused `Some` branch
  gone), the daemon's
  attach-probe oracle tells EOF and a read error apart, and the bridge
  closed-before-activation test asserts the refresh's path request
  precedes the retry's second link request. Pinned by
  `tests/pending_link_single_request_probe.rs`,
  `tests/packets_in_scanner_pin.rs`,
  `tests/link_activation_closed_probe.rs`,
  `tests/link_activation_closed_other_link_probe.rs`,
  `tests/link_activation_closed_wake_probe.rs`,
  `tests/announce_admission_usage_probe.rs`,
  `tests/announce_admission_unix_probe.rs`,
  `tests/shared_instance_tunnel_synthesis_probe.rs`,
  `tests/shared_instance_tunnel_default_relay_probe.rs`,
  `tests/support/await_connected.rs`, `tests/support/learn_announce.rs`,
  `tests/support/await_activated.rs`,
  `transport/tests_parts/two_transport_shared_instance.rs`,
  `transport/tests_parts/two_transport_shared_instance_storm.rs`,
  `transport/tests_parts/held_udp_announce_preserves_peer_sou.rs`,
  `transport/tests_parts/module_prelude.rs` and the daemon's
  `bootstrap_interface_startup_parts::shared_instance_attach_probe_tests`
  and `bridge_remote_control_link_tests`.
- `delivery::await_link_activation` (`delivery.rs`) no longer builds its
  error from the reason on the `LinkEvent::Closed` event; the event wakes
  the wait, which rereads `LinkStatus` and `close_reason` from the link,
  the same read every poll slice makes. The observable contract is
  unchanged: a closed link yields `ConnectionAborted` naming its reason
  within the poll slice. The one reachable difference is a link re-pended
  under a wait, by `Link::restart()`
  (`link_sections/next_watchdog_deadline.rs`) or by `Link::request()` on a
  closed link (`link_sections/new.rs`), both public, neither with a
  production caller, which now runs the wait to its own deadline instead
  of failing with a stale reason. Pinned by
  `tests/link_activation_closed_probe.rs`,
  `tests/link_activation_closed_other_link_probe.rs`,
  `tests/link_activation_closed_wake_probe.rs`,
  `tests/link_activation_closed_repend_then_close_probe.rs` (a link
  re-pended under the wait and closed a second time still ends the wait:
  within the poll slice of a hand close, within the maintenance tick plus
  the poll slice of a timeout close) and
  `tests/support/assert_closed_before_activation.rs`.
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_0_18_1_probe.rs`,
  `release_0_18_2_probe.rs`, `release_notes_breaking.rs` and
  `request_layer_api_docs.rs`); the patch-list pin opens on the 0.18.2 block
  and keeps the 0.18.1 block as a demoted twin with its needles shared
  through a const, as the 0.18.0 and 0.17.0 blocks are; the 0.18.1 probe
  keeps its date pin and no longer claims the first release heading, which
  `release_0_18_2_probe.rs` owns; and the label pins in
  `fork_publish_contract_parts/ledger_contract.rs` read `0.18.2` first,
  with no `Unreleased` label, since a release tree carries no stub, and the
  same part's
  `ledger_0_18_2_attributes_the_two_reconnect_arm_probes_to_both_patches`
  pins the `tunnel opt-in, run hygiene` cells of the
  `two_transport_shared_instance_probe10.rs` and
  `two_transport_shared_instance_probe16.rs` rows of the 0.18.2 ledger
  table.

### Fixed

- Two transports attached to one shared instance with one identity, in two
  processes or in one, had the first client's links routed to the second.
  The tunnel id is the hash of the transport public key and the interface
  hash (`transport/tunnels.rs`), and this crate derives the interface hash
  from a counter per `InterfaceManager` (`iface_parts/interfacemanager.rs`),
  so when the attach sat at the same ordinal in each transport's interface
  order (the common case for a client that brings up only the shared-instance
  connection) both attaches synthesized the same tunnel id and the shared
  instance's reappeared-tunnel branch (`RNS/Transport.py:2820-2868`, the
  branch at `:2829`) re-pointed every path stored under it at the newest
  connection. Tunnel synthesis at attach
  (`links_parts/transport_sections/shared_instance.rs`) and on reconnect
  (`links_parts/transport_sections/shared_instance_reconnect.rs`) is now
  opt-in through `with_tunnel_synthesis` (see Added) and off by default;
  the default is Python's: its local client synthesizes no tunnel
  (its reconnect job at `RNS/Interfaces/LocalInterface.py:178-181` only
  re-announces; `wants_tunnel` is set only on the network-facing clients,
  such as `RNS/Interfaces/TCPInterface.py:179`), and reticulumd's local-client
  attach keeps the default. A correction to the
  older notes goes with it: the 0.15.1 Added bullet for
  `attach_shared_instance` said the tunnel was synthesized "so inbound
  packets take the client-side hop ... and outbound packets on one-hop
  paths carry a transport header". Both follow from the
  connected-to-shared-instance posture, not from the tunnel: the hop strip
  in `transport/inbound_processing.rs` runs when the transport is
  connected to a shared instance and the packet arrived on it
  (`RNS/Transport.py:1937-1940`), and the Type2 header on one-hop paths
  comes from `PathEntry::type1_eligible` (`transport/path_table.rs`),
  applied by `route_outbound_packet` (`transport/path.rs`) on the
  handler's outbound path (`transport/handler.rs`;
  `RNS/Transport.py:1416-1427`).
  Both hold with the tunnel off. This supersedes the tunnel clauses of
  the 0.15.1 Added bullet ("synthesizes a tunnel on it at attach (and
  again on every reconnect, see Changed)"), of the 0.15.1 Changed bullet
  ("On every shared-instance reconnect the attached client re-synthesizes
  the tunnel on the interface at once") and its
  `two_transport_shared_instance_probe10.rs` clause ("still
  re-synthesizes the tunnel on the reconnect while re-announcing
  nothing"), of the 0.16.0 Changed clause that the daemon's
  "stream-reconnect tunnel synthesizer now serves only its `tcp_client`
  and `backbone_client` interfaces" (it left the attached client's tunnel
  to the library, which now synthesizes none for the daemon) and its
  `two_transport_shared_instance_probe16.rs` clause ("re-synthesizes the
  tunnel and keeps the tables", which now reads the tunnel under the
  opt-in), and of the 0.18.0 Added bullet for `with_first_connect_timeout`
  ("wait that long for the first served connect before the tunnel is
  synthesized": the wait precedes a tunnel only on an opted-in attach). Pinned by
  `transport/tests_parts/two_transport_shared_instance_tunnel_default.rs`
  and `tests/shared_instance_tunnel_synthesis_api.rs` as above, by
  `transport/tests_parts/two_transport_shared_instance_tunnel_identity.rs`
  (two transports under one identity: the default keeps a third client's
  links on the registering transport with no tunnel; opted in, the shared
  instance holds one tunnel for both), by
  `python_shared_instance_two_clients.rs` of the reticulumd
  `python_channel_interop` binary (a live Python rnsd, RNS 1.5.2, is the
  shared instance and two transports under one identity attach as local
  clients, `RNS/Reticulum.py:420-441`: under the default a third client's
  link to the first transport's destination activates there and the second
  transport's in-link events stay empty; opted in on both, rnsd logs the
  tunnel reappearing and restores the first transport's path onto the
  second connection, `RNS/Transport.py:2820-2868`, and the first
  transport's in-link events stay empty for 3 s after the third's link
  request), by the
  daemon's `bootstrap_interface_startup_parts::shared_instance_attach_tests`
  (`tunnel_synth_ifaces` stays empty for the local-client attach) and its
  `shared_instance_attach_probe_tests` bitrate pin, which synthesizes a
  tunnel from the test once the attach is done so that a frame is written
  to time, and by the raw-listener reset drains in
  `tests/shared_instance_disconnect_reasons_api.rs` and
  `transport/tests_parts/two_transport_shared_instance_disconnect_reasons.rs`,
  which no longer read a tunnel packet before closing a stream with a
  reset (the client has nothing to write, so nothing is pending on its
  side when the reset lands); the `close_orderly` drains in
  `tests/support/close_orderly.rs`, `tests/interface_events_api.rs` and
  `tests/shared_instance_disconnect_reasons_api.rs` promise no tunnel
  packet any more and drain whatever the client wrote on the connect.
- A transport attached to a shared instance ran its announce ingress
  limiter on that connection, and so did a shared instance on the child
  interfaces it holds per accepted client (`transport/announce.rs`,
  `admit_announce_before_queue`): two local clients announcing destinations
  less than about 0.6 s apart had the second announce held for six minutes
  on every other local client ("holding announce ... before queue"), so a
  third client learned one of the two. Python's local client interface
  never ingress-limits, as a client program's interface and as the child
  rnsd spawns per accepted client alike (`RNS/Interfaces/LocalInterface.py:130`;
  `RNS/Transport.py:1823` is the only inbound gate). The limiter
  (`transport/announce_limits.rs`) now admits every announce on an
  interface flagged as the shared instance, the flag read under the same
  interface manager guard that already supplies the interface's shared
  config, and a child registered on a flagged interface already carries the
  flag (`iface_parts/interfacemanager.rs`, unchanged). Three further details follow RNS
  1.5.2 (`RNS/Interfaces/Interface.py:188-211`, `:346-348`): the measured
  announce frequency reads 0 until more than `IC_DEQUE_MIN_SAMPLE` = 2
  samples exist (`Interface.py:84`), so two announces on a fresh ordinary
  interface no longer trip the limiter and the third within about a second
  of them does; a burst ends only once the frequency has stayed under the
  threshold for a full hold after the last over-threshold sample as well as
  after activation (`ic_burst_sustained`, `:197`) and only with at least
  two samples in the deque (`:195`); and `AnnounceRateLimit::default()`
  reads Python's constants (`Interface.py:76-84`, which
  `RNS/Reticulum.py:1191-1219` returns unless the `[reticulum]` section
  overrides them): `burst_freq_new` 3.0 Hz (was 3.5), `burst_freq` 10.0 Hz
  (was 12.0), `burst_hold` 15 s (was 60 s), `burst_penalty` 15 s (was
  300 s), `held_release_interval` 5 s (was 30 s); `new_time` 2 h,
  `incoming_freq_samples` 6 and `max_held_announces` 256 are unchanged, the
  per-interface `ic_*` overrides keep applying over the defaults, and the
  daemon's commented `ic_*` examples in `examples/interfaces-reference.toml`
  read the same values (its `ic_new_time` example read 60 s against the
  unchanged 2 h default, so that line moves too; its `ic_pr_*` and
  `ec_pr_freq` examples now read the
  path-request defaults, 3.0 / 8.0 / 5.0 Hz, that `iface_runtime.rs` and
  `iface_parts/interface_traffic.rs` already applied). Two divergences remain
  and are registered under
  Known divergences in the README: the frequency formula (this crate
  averages the gaps over its last 6 samples plus the gap to now; Python
  divides the sample count by the span to the oldest of 48 with a 10 s
  decay, `Interface.py:60-67`, `:346-355`) and the release timing (this
  crate arms the held release when the burst deactivates and releases a
  held announce only once the burst has ended, reporting hold plus penalty
  as the delay; Python arms it at activation, `:206`, and releases on the
  interval plus a frequency-under-threshold check alone, `:277-282`, with
  the burst still active; both re-arm it per release, `:293`). Pinned by
  `tests/announce_admission_usage_probe.rs` (one local client of a flagged
  `TcpServer` announces three destinations back to back and another local
  client learns all three with no "holding announce" record from any of
  the three transports, the same with `ingress_control = true` and
  hold-on-anything thresholds on both shared-instance interfaces, and the
  same three from an unflagged `TcpClient` into the flagged listener, which
  isolates the server's per-client child; an ordinary fresh `TcpClient`
  interface learns two announces 100 ms apart but holds the third for hold
  plus penalty, about 30 s, in place of the six minutes the old defaults
  gave, logging the "holding announce" record the exemption pins filter
  on, and `ic_burst_hold`, `ic_burst_penalty` and
  `ic_held_release_interval` of 1 s on that interface shorten the hold to a
  few seconds), by `tests/announce_admission_mixed_iface_probe.rs` (one
  transport that is at once a flagged shared-instance client and a plain
  `TcpClient` connector holds the third of three announces on the plain
  interface and admits three right after on the shared-instance one: the
  flag is read per interface), by `tests/announce_admission_reconnect_probe.rs` (two
  default-option clients whose shared instance is stopped and started again
  on its port still admit three back-to-back announces after the reconnect,
  on the client interface and on the restarted instance's fresh per-client
  child; three announces 1.5 s apart on an unflagged `TcpClient` interface
  are all learned under the 3 Hz threshold), by
  `local_client_announce_admission_probe.rs` of the reticulumd test suite
  (the daemon binary boots from an empty storage directory with one
  `LocalInterface` listener on a free loopback port; two local clients
  announce 100 ms apart and one announces three back to back, a third
  client learns all of them inside 5 s and the daemon's debug log carries
  no "holding announce" record, so the listener the daemon builds from its
  own config is flagged), by
  `tests/shared_instance_one_identity_two_clients_probe.rs` (a third local
  client of a flagged `TcpServer` learns two destinations announced 100 ms
  apart by two clients under one identity within 5 s, and a link to the
  second activates there; its first two tests are the out-of-crate twins of
  the `two_transport_shared_instance_tunnel_identity.rs` default and opt-in
  cases), by `transport/tests_parts/shared_child_announce_admission.rs` (a
  child of a flagged channel, and the channel itself, admit three
  back-to-back announces under a limiter that holds on any measurable
  frequency, while an unflagged channel holds the third) and by the
  `transport/announce_limits.rs` unit tests (the default values, with the
  commented `ic_*`, `ic_pr_*` and `ec_pr_freq` values of
  `examples/interfaces-reference.toml` pinned to the same literals by
  `config_parts/interfaces_reference_ingress_examples.rs` of the reticulumd
  config test binary, which owns the file; the three-sample floor, the shared-instance exemption
  against the same six-announce sequence held from the third on an ordinary
  interface and under an explicit `ingress_control = true`, the sustained
  clock and the release guard; the held-announce release tests feed a third
  sample before each expected hold, the `ingress_control = false` pin there
  feeds a third announce the limiter would otherwise hold, and the
  `transport/tests_parts/module_prelude.rs` twin admits three through
  `admit_announce_before_queue`; the existing three-sample fixtures in
  `transport/tests_parts/held_udp_announce_preserves_peer_sou.rs`,
  `transport/tests_parts/two_transport_shared_instance_flush.rs` and
  `transport/tests_parts/rns_1_5_ingress_admission.rs` keep their sample
  counts, the last only passing the limiter's new argument).

## 0.18.1 - 2026-11-03

### Added

- `Transport::interface_connect_count(&iface)`
  (`transport/core_parts/interface_events.rs`) reads how many streams the
  stream client on an interface has established since it was spawned, every
  reconnect included: `Some(0)` for a client that has not connected yet,
  `None` once no record in the transport's interface manager carries the
  address (never minted, built with `InterfaceChannel::new`, as tests do,
  or already stopped and pruned, so the read goes `Some(n)` to `None` after
  `stop_interface`, `detach_shared_instance` or `stop`). A `TcpClient` that
  gave up after `max_reconnect_tries` keeps its last `Some(n)` until the
  manager prunes its record, which needs no call: giving up cancels the
  interface's stop token, and the manager's next cleanup pass (every send,
  and the announce job's 1 s tick) drops cancelled records, so the read goes
  `None` within about a second. The count lives on `InterfaceChannel`
  (`iface_parts/txmessagetype.rs`), is shared with the manager's record (a
  virtual interface shares its host's count), and is read through
  `InterfaceManager::connected_streams(&address)`
  (`iface_parts/interfacemanager_events.rs`). `TcpClient`
  (`iface/tcp_client.rs`) and `LocalUnixClient` (`iface/local.rs`) increment
  it immediately before they publish `InterfaceEventKind::Connected`, so a
  subscriber of `interface_events()` that read a `Connected` reads at least
  that count, and a subscriber that compares two reads taken either side of
  a `RecvError::Lagged` learns whether a reconnect happened in between even
  though the events were dropped. A client built from a pre-supplied stream
  counts that stream too, though it publishes no `Connected` for it. Any
  other interface the manager spawned (listeners, datagram, serial and KISS
  carriers, the I2P interface) reads `Some(0)` for as long as it lives; only
  `TcpClient` and `LocalUnixClient` move the count. The shared instance's
  interface is `Transport::shared_instance()`. For a `TcpClient` the same
  count is also read through `TcpRuntimeStatusHandle::connected_streams()`
  and the new `"connected_streams"` key, always present, that
  `TcpClient::runtime_status_json()` and `TcpRuntimeStatusHandle::to_json()`
  merge into the status JSON; `TcpRuntimeStatus` itself (its pub fields,
  `new` and `to_json`) is unchanged, so a consumer that constructs it still
  compiles. `rnstatus-rs` shows the key as `connects=N` in its TCP summary.
  Python has no equivalent: its reconnect loop keeps only a per-burst local
  `attempts` and no count of established streams
  (`RNS/Interfaces/TCPInterface.py:270-298`, `:274-277`). Pinned by
  `tests/interface_connect_count_api.rs` (a plain `TcpClient` through a
  transport reads `Some(0)` before its listener accepts and `None` for an
  address never minted, `Some(1)` by the time a subscriber that predates
  the spawn reads the first `Connected`, `Some(2)` after an orderly server
  drop and the redial, with the status handle's getter and JSON agreeing
  at each step; the pre-spawn `runtime_status_json()` reads 0 and equals
  the handle's JSON; the shared instance's interface goes `Some(1)` to
  `Some(2)` across a server-side drop; the unix client over a loopback
  `UnixListener` goes `Some(0)`, `Some(1)`, `Some(2)`; a manager reads
  `Some(0)` for a channel it minted and `None` for one built with
  `InterfaceChannel::new`), by `tests/interface_connect_count_probe.rs`
  (a `TcpServer`'s accepted peer counts its pre-supplied stream on its own
  record while the listening interface stays at `Some(0)`; a virtual
  interface reads its host's count `Some(0)`, `Some(1)`, `Some(2)`; two
  sibling clients keep separate counts; a stopped interface reads `None`
  while a status handle that outlives it keeps the last count; the accepted
  peer of a `LocalUnixServer` counts its pre-supplied stream on its own
  record with no event published while the listener stays at `Some(0)`), by
  `tests/interface_connect_count_lag_probe.rs` (a subscriber that idles
  through 400 accept-and-drop cycles overflows the 1024-slot broadcast and
  reads `RecvError::Lagged`; the difference between the count it took before
  idling and the count it takes afterwards is the number of reconnects the
  dropped events would have shown it, and the stream still delivers a
  `Connected` from the retained tail), by the `iface/tcp_client.rs` unit
  tests (a client that never connected reads 0, a client built from a
  pre-supplied stream reads 1, a reconnect storm of N short streams reads
  N), by `tests/interface_connect_count_carrier_probe.rs` (a UDP carrier
  reads `Some(0)` for as long as it lives, a datagram handled and a sibling
  `TcpClient` connected, and `None` once `stop_interface` removed it), by
  `tests/interface_connect_count_kiss_carrier_probe.rs` (a
  `KissTcpClientInterface`, which dials and establishes streams without
  being a `TcpClient`, reads `Some(0)` across a first stream and a redial,
  beside a sibling `TcpClient` at `Some(1)`, and `None` once
  `stop_interface` removed it), by `request_layer_api_docs.rs`, which lists
  `interface_connect_count` and both `connected_streams` getters among the
  items whose rustdoc must cite Python or say fork-only, by
  `crate_readme_sections.rs`, which pins the README paragraph, this bullet,
  the stream-client rule and the carrier list the two rustdoc twins state
  in the same words, and the give-up clause, by the rns-tools
  `rnstatus_cli` test (`connects=5` in the TCP summary line that
  `src/bin/shared/rnstatus.rs` renders), and by
  `python_shared_instance_connect_count.rs` of the reticulumd
  `python_channel_interop` binary (a live Python rnsd, RNS 1.5.2, is the
  shared instance, its listener rebinding the same port by `SO_REUSEADDR` on
  non-Windows hosts, `RNS/Interfaces/LocalInterface.py:46-49`, and the
  transport attaches as a second Python program would,
  `RNS/Reticulum.py:420-441`: the attached
  transport reads `Some(1)` after `Connected`, still `Some(1)` across a
  kill of rnsd while at least three `DialFailed` arrive, and `Some(2)` once
  rnsd is respawned on the same port).

### Changed

- The crate version is `0.18.1`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery. The bump is a patch one under the README
  policy, as `0.15.1` was: every change since `0.18.0` is either additive
  API a consumer need not opt into (the connect counter and its status key)
  or a change to a log line's cadence or text, with no public item removed
  or changed, so there is no `### Breaking` subsection. `cargo
  semver-checks` against `v0.18.0` reports 0 findings; additive changes are
  below cargo-semver-checks' default lint level, so the patch-level run the
  release check makes has nothing to report, and the release check runs it
  as `tools/scripts/semver-major-findings-check.sh
  coyote-rns-transport-v0.18.0 0`. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_18_1_probe.rs` pins the heading
  date and its place as the first release heading, the absence of a
  `### Breaking` subsection on a patch bump, the connect-count items under
  `### Added`, the cadence bullet's `DIAL_WARN_STRIDE` and ` (attempt N)`
  wording, the patch digit and the semver sentence above, and the README
  patch-list order.
- The failed-connect line of `TcpClient` (`iface/tcp_client.rs`) and
  `LocalUnixClient` (`iface/local.rs`) now follows a cadence instead of
  warning on every attempt: it warns on the first failed attempt since the
  last established stream, whenever the failure kind changes, and on every
  30th attempt (`DIAL_WARN_STRIDE` in `src/iface/dial_log.rs`), and logs
  the attempts between at debug. Every line ends in ` (attempt N)`, where
  N counts the consecutive failed `connect()` attempts since the last
  established stream; the count is cleared when the stream is established,
  before `MIN_STABLE_CONNECTION` proves it, so it is not the TCP client's
  `reconnect_attempts`, which a short-lived stream also bumps, and a
  flapping peer re-arms the cadence at every connect. At a 2 s
  `reconnect_wait` a peer that refuses at once warns at 0 s and then every
  60 s; at the clients' 5 s default, every 150 s. A dial that only times
  out adds the connect timeout to every cycle.
  The prefixes are unchanged: `couldn't connect to <endpoint>: <text>` for
  the TCP client and, for the unix client,
  `couldn't connect local unix client <endpoint>: <error>`. The connect info
  line, `connected to <endpoint>` or
  `connected to local unix client <endpoint>`, gains the suffix
  ` after N failed attempt(s)` when N > 0 and is otherwise unchanged.
  `DialFailed` interface events, the `with_dial_failure_events` channels and
  the TCP client's `mark_reconnecting` / `last_error` still fire or record
  on every attempt; only the log line's level moves. Python logs every
  failed attempt at debug (`RNS/Interfaces/TCPInterface.py:288`,
  `RNS/Interfaces/LocalInterface.py:159-167`), so the fork is louder on the
  first and every 30th attempt and quieter between; listed under Known
  divergences in the README. Pinned by the `src/iface/dial_log.rs` unit
  tests (the first failure warns and the same kind then debugs through
  attempt 29; a change of kind warns at once; attempts 30 and 60 warn with
  every attempt between at debug; `connected()` returns the cleared count
  and re-arms the first warn) and by `tests/dial_failure_events_api.rs`
  (four refused TCP attempts log one warn numbered 1 and at least three
  debug lines, attempts 2 to 4 among them, under the unchanged prefix, then
  the connect line names at least four failed attempts and the channel goes
  quiet; a TCP client left dialing a closed port warns again on attempt 30
  with attempts 2 to 29 at debug; the unix twin of the warns-once run
  against a path bound later, checking the unchanged prefix too; a unix
  dial that reads `NotFound` and then `Refused` once a stale socket file
  appears warns exactly twice, the second warn being the first refused
  line, with every line between at debug), by
  `tests/dial_log_cadence_probe.rs` (a peer that accepts once, drops the
  stream at once and goes away re-arms the cadence for both clients: the
  second run warns again at attempt 1 and each connect line names exactly
  the failures that preceded it; and the connect line is byte-for-byte
  `connected to <endpoint>` or `connected to local unix client <endpoint>`
  when the first dial connects), by `tests/dial_log_status_probe.rs` (the
  TCP runtime status counts the debug-level attempts and keeps
  `last_error`; timed-out dials against TEST-NET-1 follow the same cadence
  and count), by `tests/dial_log_text_probe.rs` (each failed line is
  byte-for-byte the unchanged prefix, the bare OS error text a plain `std`
  connect against the same endpoint yields, and ` (attempt N)`, and the TCP
  `last_error` carries that same text with no attempt suffix, for the TCP
  client against a closed loopback port and the unix client against a
  missing path), by `crate_readme_sections.rs` of the reticulumd
  `fork_release_docs_contract`, which reads `DIAL_WARN_STRIDE` from
  `src/iface/dial_log.rs` and requires the README register row, the README
  shared-instance paragraph and this bullet to name `every 30th attempt`,
  and derives the default cadence this bullet and the `dial_log.rs` rustdoc
  name from `DEFAULT_RECONNECT_WAIT` in `iface/tcp_client.rs`, checking
  `iface/local.rs` declares the same, and by
  `python_shared_instance_connect_count.rs` of the reticulumd
  `python_channel_interop` binary (against a killed Python rnsd the
  attached shared-instance client logs, over its first three or more
  redials, exactly one warn ending `(attempt 1)` with the rest at debug,
  then `connected to <endpoint> after N failed attempt(s)` at info once
  rnsd is back, N being at least the `DialFailed` events read).
- The TCP client's give-up error line (`iface/tcp_client.rs`),
  `max TCP reconnect attempts reached for <endpoint> after N failed
  attempt(s)`, uses the same `attempt(s)` form as its connect info line;
  the prefix and the level are unchanged. Pinned by
  `tests/dial_give_up_text_probe.rs` (a client with a budget of 1 that only
  reads refused logs exactly one give-up line in that form with N above the
  budget, reads `Some(0)` or already `None` right after it and `None` within
  the manager's next cleanup pass, before any `stop`; a client that
  connected once and then gives up goes `Some(1)` to `None` the same way; a
  client with a budget of 0 whose first stream is dropped at once gives up
  from the short-stream path after 1 failed attempt(s) and goes `Some(1)` to
  `None`) and by `tests/dial_give_up_prune_probe.rs` (the give-up record is
  an error-level record whose N is the budget plus one, for budgets of 1
  and 3; one `Transport::send_packet` after the give-up line is enough for
  the next count read to be `None`, with no `stop` call and no wait on the
  tick), and by `tests/dial_give_up_needle_probe.rs` (one needle,
  ` failed attempt(s)`, matches exactly two of the lines a client logs for
  its endpoint, the info connect line and the error give-up line, and the
  give-up count is the budget plus one after a stream dropped before
  `MIN_STABLE_CONNECTION`; the give-up record is pruned within about a
  second of the line with no call made).
- Test helpers, test-only: the pure helpers the dial-log and connect-count
  test binaries each carried a copy of live once under `tests/support/`,
  one helper per file, each binary including the helpers it uses:
  `tests/support/attempt_number.rs`, `tests/support/recv_within.rs` and
  `tests/support/recv_failures.rs` (the interface-checking form, whose 3 s
  deadline the api and cadence binaries now share in place of their 2 s
  one) for `tests/dial_failure_events_api.rs`,
  `tests/dial_log_cadence_probe.rs`, `tests/dial_log_status_probe.rs` and
  `tests/dial_log_text_probe.rs`, whose capture logger and the readers of
  its per-binary store stay in each binary; `tests/support/wait_until.rs`,
  `tests/support/wait_for_count.rs`, `tests/support/await_kind.rs` (the
  predicate form), `tests/support/accept_within.rs`,
  `tests/support/close_orderly.rs` and `tests/support/spawn_plain_client.rs`
  (taking the reconnect wait) for `tests/interface_connect_count_api.rs`,
  `tests/interface_connect_count_probe.rs`,
  `tests/interface_connect_count_lag_probe.rs`,
  `tests/interface_connect_count_carrier_probe.rs`,
  `tests/interface_connect_count_kiss_carrier_probe.rs`,
  `tests/dial_give_up_text_probe.rs`, `tests/dial_give_up_prune_probe.rs`
  and `tests/dial_give_up_needle_probe.rs`.
  The lag probe's bound on `Lagged` allows one event of slack, the
  `Connected` that follows the count's move, and the server-side `Transport`
  of `tests/interface_connect_count_probe.rs` is `server_transport`. The
  rns-tools `rnpath_cli`, `rnprobe_cli` and `rnsd_cli` help tests clear
  `CLICOLOR_FORCE` and set `NO_COLOR` like the `rnstatus_cli` one, so a
  caller shell that forces clap's styling cannot fail their substring pins.
  `python_shared_instance_connect_count.rs` of the reticulumd
  `python_channel_interop` binary disarms its capture logger from a drop
  guard, panic included, so a failed run leaves the binary's logger off for
  the tests that follow it.
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_0_18_1_probe.rs`,
  `release_notes_breaking.rs` and `request_layer_api_docs.rs`); the
  patch-list pin opens on the 0.18.1 block and keeps the 0.18.0 block as a
  demoted twin with its needles shared through a const, as the 0.17.0 block
  is; and the label pins in `fork_publish_contract_parts/ledger_contract.rs`
  read `0.18.1` first, with no `Unreleased` label, since a release tree
  carries no stub.
- No library behaviour change (CI): the lxmd smoke script
  `tools/scripts/python-lxmd-rust-lxmd-smoke.sh` derives its five listener
  ports from one `free_loopback_ports` helper, a single Python invocation
  that binds every socket on `127.0.0.1:0` before reporting any port, in
  place of offsets of the shell pid, which on a busy CI runner could hand
  the Rust lxmd RPC port to a listener already bound and panic `reticulumd`
  at its RPC bind. The defaults are pairwise distinct, each is used only
  when the caller has not exported the variable, so runs that pin ports
  keep them, and the two Python control ports are OS-assigned in their own
  right instead of offsets of the shared-instance port. Pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmd_smoke_free_ports_probe.rs`
  (no pid arithmetic, one helper defined once and called for five ports,
  no default reading another port variable),
  `lxmd_smoke_free_ports_probe2.rs` (the script's prologue under bash yields
  five free, pairwise-distinct loopback ports, exported ports survive
  verbatim and a missing Python stops the run) and
  `lxmd_smoke_free_ports_probe3.rs` (the real `reticulumd` comes up
  listening on the RPC address the prologue derives, and on a loopback port
  another process holds it still exits non-zero naming the RPC bind).

## 0.18.0 - 2026-11-01

### Breaking

- `SharedInstanceEvent` (`transport/shared_instance.rs`) now has data-carrying
  variants, `DialFailed { reason: DialFailureKind }` and
  `DisconnectedWithReason { reason: DisconnectReason }`, so an integer cast of
  its unit variants (`SharedInstanceEvent::Connected as isize`) no longer
  compiles; `cargo semver-checks` reports it as
  `enum_discriminants_undefined_non_unit_variant`. The enum stays `Copy` and
  `#[non_exhaustive]`. Migration: match on the variants (a wildcard arm is
  already required by `#[non_exhaustive]`). Pinned by
  `tests/dial_failure_reason_contract_probe.rs`, whose rustc harness rejects
  the cast, and by `tests/dial_failure_events_api.rs` (the enum is still
  `Copy`).

### Added

- `InboundRequest::into_parts` returns the request data by value together
  with a `ResponseOutcomeTracker` over the request's outcome slot
  (`destination/request/inbound.rs`, `destination/request/outcome.rs`; the
  tracker is re-exported beside `InboundRequest`), for a handler that wants
  the data owned before it decides whether to watch the response.
  `ResponseOutcomeTracker::outcome` hands out the `ResponseOutcomeReceiver`
  under the same timing rule as `track_outcome`: arm it inside the handler,
  before the handler returns. A tracker dropped unarmed leaves the slot
  as it was: with no earlier `track_outcome`, the dispatcher
  (`transport/request_dispatch.rs`) resolves nothing and logs nothing for
  it, where a receiver that was armed and then dropped still costs the
  dispatcher one debug line. Pinned by
  `two_transport_loopback_requests_into_parts.rs` (a packet response and a
  `Resource` response tracked through the tracker, an unarmed tracker
  dropped with no dispatcher line, and an armed slot whose receiver is
  dropped, through the tracker, logging once as the positive control) and by
  `tests/request_handler_api.rs` (a closure that splits the request with
  `into_parts` and arms the tracker registers, the tuple typed so a rename
  of the tracker fails the file) and `tests/response_cap_tracker_api.rs`
  (the tracker is `Send + Sync`, implements `Debug` and is not
  `Clone`); `request_layer_api_docs.rs` lists the tracker among the
  private-field structs.
- `SingleInputDestination::set_max_response_size`,
  `clear_max_response_size` and `max_response_size` bound the size of a
  response the destination sends (`destination_parts/destination.rs`, the
  field in `destination_parts/module_core.rs`); with no limit set every
  size goes out. The cap covers the responses the dispatcher sends for the
  destination's registered handlers; `Transport::send_response` and
  `Transport::send_response_resource` are addressed to a link, not a
  destination, and are not measured. The request dispatcher reads the cap
  under the same destination guard as `max_request_size` and carries it
  with the registration's `auto_compress` flag as one value
  (`transport/request_dispatch_parts/response_limits.rs`,
  `transport/request_dispatch.rs`). A `Value` or `Bytes` response is
  measured as its packed `[request_id, body]` frame, before the MDU check
  that would turn an oversize frame into a Resource; a
  `RequestResponse::Resource` is measured at its advertised size `d`, the
  uncompressed data together with the packed metadata and its length prefix
  (`resource/sender.rs` names that prefix once as
  `METADATA_LENGTH_PREFIX_LEN`, and `resource/receiver.rs` parses it through
  the same constant), like `max_request_size`, which reads `d` rather than
  the compressed `t`; the requester's cap reads the same `d`, so the two
  caps compose at one number, and a metadata-less Resource measures as its
  data alone. A response at the cap goes out; one over it is not sent at
  all, the dispatcher logs one warn naming the request id, the link, the
  measured length and the cap, and a tracked outcome resolves the new
  `ResponseOutcome::TooLarge { len, max }` variant
  (`destination/request/outcome.rs`; the enum is `#[non_exhaustive]`, so the
  variant is additive), whose rustdoc describes the Resource measure in the
  same words as `set_max_response_size`, the dispatcher's `send_response`
  and the README. This is the responder's cap on what it sends; the
  requester's cap on what it accepts stays
  `RequestOptions::with_max_response_size`. Pinned by
  `two_transport_loopback_requests_response_cap.rs` (a packet response at
  the cap going out and one over it refused, a `Resource` response at the
  cap going out and one over it refused, and an oversize `Bytes` body
  refused before the Resource transfer it would otherwise start, each
  refusal with nothing on the wire and exactly one warn), by
  `two_transport_loopback_requests_response_cap_probe.rs` (clearing the
  cap lifts the gate for the next request, a compressible `Resource` is
  refused on its uncompressed size, a metadata-less `Resource` at the cap
  measures exactly its data, an untracked refusal costs one warn and
  answers nothing, an `into_parts` tracker resolves `TooLarge`, and a
  tracker armed after the handler returned resolves `NotSent` at once), by
  `two_transport_loopback_requests_response_cap_probe2.rs` (the cap read
  at dispatch, so one tightened mid-handler applies to the next request;
  an `into_parts` tracker retiring an earlier `track_outcome` receiver with
  `NotSent`; and equal requester and responder caps admitting a
  metadata-bearing Resource response at that size, where a requester cap
  one under rejects the advertisement and a responder cap one under refuses
  with `TooLarge { len, max }` before anything is sent), by
  `two_transport_loopback_requests_response_cap_probe3.rs` (a request that
  arrived as a Resource earns a response measured like any other, over the
  cap refused and at the cap sent; `into_parts` on such a request yields
  the assembled bytes; a cap of zero refuses even a `Nil` body; a handler
  answering `None` under a cap stays `NotSent` with no refusal warn; and
  `Transport::send_response` goes out untouched by a cap that would refuse
  the same frame from a handler), by
  `two_transport_loopback_requests_response_cap_probe4.rs` (the packet
  form: the responder measures the `[request_id, body]` frame and the
  requester the packed body, so a requester cap at the body length admits
  what a responder cap at the frame length sends, and with both caps at the
  body length the responder refuses first), by
  `tests/response_cap_tracker_api.rs` (the three accessors from outside
  the crate, a zero cap accepted, `TooLarge` destructured by field), by
  the destination unit test in `destination/tests.rs` (unbounded by
  default, set, read back and cleared), and by `crate_readme_sections.rs`,
  which pins the README request-handler prose for both this cap and
  `into_parts`.
- `Transport::resolve_destination` is `destination_desc` and `await_path`
  in one call, taking the `AddressHash` and a `Duration` timeout and
  returning the same `Option<DestinationDesc>`
  (`links_parts/transport_sections/resolve_destination.rs`, included from
  `links_parts/transport.rs`). A destination the transport already knows
  answers at once and no path request goes out. A zero timeout is a cached
  lookup alone and returns `None` for an unknown destination without
  sending anything. Otherwise exactly one path request is attempted, a
  `Broadcast` on every outgoing interface as `request_path` sends it, and
  the call waits until a path is learned, polling every 50 ms or the time
  left, whichever is shorter, or the timeout passes, returning `None` after
  it. A timeout the clock cannot hold, `Duration::MAX` included, waits
  indefinitely instead of panicking: `Transport::await_path`, which the
  call delegates its wait to and which now lives in
  `links_parts/transport_sections/await_path.rs`, computes its deadline
  with a checked add that saturates to a far future and sleeps the shorter
  of 50 ms and the time left, so a timeout shorter than one poll returns at
  its deadline rather than a poll later. The entry read is the one
  `destination_desc` and `destination_identity` read, filled by an accepted
  announce or a restored path table. That entry and the path table can part
  ways, and the call follows the entry: a destination
  `deregister_destination` removed while its path table entry stands
  answers `None` at once with no request, since `await_path` takes the
  standing path as its answer; a destination whose entry is still held but
  whose path `expire_path` or aging removed answers `Some` at once with no
  request, so a caller that then needs a next hop for `link` still calls
  `await_path` itself. Fork-only: a Python application writes the same by
  hand with `RNS.Transport.request_path`, a `has_path` poll and
  `RNS.Identity.recall`. A test-only `PathRequests::outgoing_request_count`
  (`path_requests_parts/module_prelude.rs`) counts the path requests sent
  for a destination and not yet pruned by the job that applies the throttle
  window, one per send. Pinned by
  `two_transport_resolve_destination.rs` (a known destination answers with
  no path request and no path response following; a destination registered
  without announcing is learned through exactly one path request, answered
  by exactly one path-response announce; an unreachable destination returns
  `None` after the timeout with one request sent; a zero timeout sends
  nothing for an unknown destination and still answers a known one), by
  `two_transport_resolve_destination_probe.rs` (a retry after a miss sends
  exactly one more request per call; a repeat on a learned destination
  sends nothing; the deregistered-with-standing-path arm answers `None` at
  once with no request; the held-desc-with-expired-path arm answers `Some`
  at once with no request; `Duration::MAX` on `resolve_destination` and on
  `await_path` outlives an outer one-second bound instead of panicking,
  one request sent; a 10 ms miss returns no sooner than 10 ms and inside
  200 ms after one request), by
  `two_transport_resolve_destination_probe2.rs` (a 1 ms timeout spends one
  request whether it hits or misses and the late answer is cached for a
  zero-timeout retry that sends nothing; two concurrent callers each spend
  one request and both read the one entry the table holds), by
  `tests/destination_desc_api.rs` (the known, the silent-but-reachable and
  the zero-timeout arms from outside the crate; a miss that returns no
  sooner than the timeout and within two seconds of it and is not
  remembered against the next lookup; a transport with no interface at all,
  which has nothing to broadcast on, answering `None` at once on a zero
  timeout and missing on the timeout otherwise; and both splits walked as a
  consumer would: an expired path answers at once, then `await_path`
  relearns the next hop and the desc opens a link, and a destination
  deregistered with a standing path answers `None` until `expire_path`
  turns it back into the reachable case and one request draws the
  announce), by `tests/resolve_destination_deadline_api.rs` (on a
  transport with no interface, where every miss is decided by the deadline
  alone, the fastest of three 10 ms misses of `resolve_destination` and of
  `await_path` lands under 40 ms and the fastest of three 120 ms misses
  under 140 ms, so the last poll is cut to the time left rather than
  rounded up, every run waiting out its timeout; and `Duration::MAX` on
  both calls outlives an outer one-second bound with nothing to broadcast
  on), and by `crate_readme_sections.rs`, which pins the README
  link-opening prose for the call, both splits included, and holds the
  README, this section and the rustdoc to the wait wording;
  `request_layer_api_docs.rs` names the method among the items whose
  rustdoc must cite Python or say fork-only.
- A `Link` proves the plain Data packets it receives by its own
  `ProofStrategy` (`link_parts/link_sections/proof_strategy.rs`, included
  from `link_parts/link.rs`): `Link::set_proof_strategy` and
  `Link::proof_strategy`, default `All`, which proves every plain Data
  packet as before; `App` consults the `ProofRequestedHandler` registered
  with `Link::set_proof_requested_callback` per packet and proves nothing
  without one; `None` never proves. The decision is taken in
  `link_sections/new.rs` after the `LinkEvent::Data` is posted, so the
  packet is delivered either way, and Channel frames are proved under every
  strategy. Python has one `proof_strategy` per destination, read by its
  links as `PROVE_ALL`/`PROVE_APP`. A `SingleInputDestination` carries the
  default for the links it accepts: `set_link_proof_strategy` and
  `link_proof_strategy` (`destination_parts/destination.rs`, default `All`)
  are copied onto the link at accept in `transport/path.rs` together with
  the destination's `proof_requested_callback`, which the opportunistic path
  shares; the destination's own `proof_strategy` (default `None`) is
  untouched. An out-link, built without a destination, keeps `All` until
  set directly. The copy is taken once, at accept; a destination switched
  afterwards reaches only the links it accepts from then on. Pinned by
  `link_sections/proof_strategy_tests.rs` (each strategy with and without
  a callback, the callback counted and handed the packet, Channel frames
  under `App` and `None`, and the default on both constructors), by
  `two_transport_loopback_link_proof_strategy.rs` (the destination default
  copied onto the accepted link, the consenting and the refusing callback
  over the wire, and an out-link set to `None` by hand) and by
  `two_transport_loopback_link_proof_strategy_probe.rs` (a link accepted
  under `All` keeps proving after the destination is switched to `App`
  while a link accepted afterwards starts out `App`; an out-link under
  `App` waits for its own callback) and by
  `tests/link_proof_strategy_api.rs` (an in-link accepted under `App` keeps
  the refusing callback it copied after the destination is handed `All` and
  a consenting one; a destination's `None` reaches the accepted in-link,
  never asks a callback, and leaves the out-link `All`).
  `crate_readme_sections.rs` pins the README divergence register's `All`
  default, the accept-time copy and the `RNS/Link.py:961-968` cite, and
  that the register no longer calls the link's proof unconditional.
- `LinkPayload::packet_hash` is the hash of the link packet a received
  payload came from, `None` for a payload not built from a packet;
  `link_sections/new.rs` sets it on every payload posted as
  `LinkEvent::Data` (`destination/link/payload.rs`).
  `Link::prove_hash` builds the proof of a link packet from its hash alone
  (`link_sections/proof_strategy.rs`); `Link::prove_packet` now delegates
  to it. Pinned by `link_sections/proof_strategy_tests.rs` (the posted
  payload names the packet; the proof carries the hash, the signature and
  `PacketContext::None`), by `request_layer_api_docs.rs`, which names
  both among the items whose rustdoc must cite Python or say fork-only,
  and by `tests/link_proof_strategy_api.rs`, which compiles a downstream
  consumer of every new proof item the README names with `rustc` and pins
  that the crate-private `LinkPayload::with_packet_hash` is not among them.
- `Transport::prove_link_packet` proves a received link packet to the peer
  by link id and packet hash
  (`links_parts/transport_sections/prove_link_packet.rs`, included from
  `links_parts/transport.rs`), the deferred path for an application that
  reads `LinkPayload::packet_hash` and decides later, as a Python
  application calls `packet.prove()`. It works under any strategy; under
  `All` it is a second proof the sender ignores. An unknown link id is
  `Err(RnsError::InvalidArgument)`; a link that is not `Active`, as
  `Transport::request` refuses it (Python's `Packet.send` drops a packet on
  a `CLOSED` link, `RNS/Packet.py:294-299`), and a proof that cannot be
  sent, the link having no bound interface or the interface taking nothing,
  are `Err(RnsError::ConnectionError)`; a closed link reads
  `ConnectionError` only
  until the link-maintenance pass (at most 1 s later) evicts it, after which
  it is unknown and reads `InvalidArgument`. Pinned by
  `two_transport_loopback_link_proof_strategy.rs` (under `App` the sender
  sees no `PacketProven` until the call, then exactly one; the same from an
  out-link set to `None`; the unknown-link refusal; a link closed after it
  carried a proof refuses the next one), by
  `two_transport_loopback_link_proof_strategy_probe.rs` (under `All` the
  second proof earns the sender no second `PacketProven`), by
  `python_to_rust_link_proof_strategy.rs` (a Python initiator's
  `PacketReceipt` stays `SENT` until the Rust application proves the packet
  and then reads `DELIVERED`), by `tests/link_proof_strategy_api.rs` (the
  deferred proof and both refusals as a downstream crate sees them, the
  gone interface read as `ConnectionError`, and exactly one `PacketProven`
  for the application's proof on an in-link accepted under `None`; an
  in-link closed locally refuses the proof as `ConnectionError` and lets
  none reach the sender) and by
  `crate_readme_sections.rs`, which pins the README proof prose and this
  section.
- `iface::events` (`iface/events.rs`, registered in `iface.rs`) carries the
  typed reasons a stream client can report: `DialFailureKind` (`Timeout`,
  `Refused`, `NotFound`, `Io(ErrorKind)`; `Io` never carries the three
  kinds the named variants read), `DialFailure` (the interface address and
  the kind of one failed attempt, read through `iface()` and `kind()`) and
  `DisconnectReason` (`PeerClosed`, `Reset`, `Timeout`, `Io(ErrorKind)`),
  which is defined for the clients' disconnect reporting and emitted by no
  client in this release. Both enums are `#[non_exhaustive]`; all three are
  `Copy` and re-exported from `transport` (`transport/mod.rs`). Pinned by
  the classification tests in `iface/events.rs`, by
  `tests/dial_failure_events_api.rs` (`DialFailure` is `Copy + Send + Sync`
  from outside the crate), by `tests/dial_failure_reason_contract_probe.rs`
  (both enums are `#[non_exhaustive]`, `Eq` and `Debug` from outside the
  crate, a downstream match needing the wildcard arm under
  `#[deny(unreachable_patterns)]`; its rustc harness, driven against the
  linked rlib as `breaking_changes_compile_fail.rs` does, compiles the
  migrated consumer and rejects `SharedInstanceEvent::Connected as isize`,
  a `DialFailure { .. }` literal over the private fields and an exhaustive
  match on either enum) and by `request_layer_api_docs.rs`, which lists
  `DialFailure` among the private-field structs and both enums among the
  `#[non_exhaustive]` ones.
- `TcpClient::with_dial_failure_events` (`iface/tcp_client.rs`) and
  `LocalUnixClient::with_dial_failure_events` (`iface/local.rs`) take a
  `tokio::sync::mpsc::Sender<DialFailure>` and send one `DialFailure` per
  failed connect attempt, `Refused` for a TCP port nothing listens on,
  `NotFound` only when the OS reports `ErrorKind::NotFound`, as it does for
  a unix socket path nothing has bound (a TCP name that does not resolve
  arrives as `Io(kind)`), `Timeout` for an attempt that outlived the TCP
  client's connect timeout or that the OS timed out; a full or closed
  channel drops the event at debug, as the connect events do. Both clients
  gained a `dial_failure_events_enabled()` getter beside
  `connect_events_enabled()`. The TCP client's "couldn't connect to
  <endpoint>" warn now carries the io error's text, or "connect timed out
  after <timeout>" when the attempt ran out of time, which it dropped
  before, and the same text follows the endpoint in the `mark_reconnecting`
  reason the client's runtime status reads back as `last_error`
  ("tcp connect failed endpoint=<endpoint>: <text>"): the connect loop
  keeps the failure apart from the stream result instead of flattening
  both into `ConnectionError`. Python's shared-instance client logs each failed
  attempt at debug and retries without telling the failures apart
  (`RNS/Interfaces/LocalInterface.py:159-167`). Pinned by
  `tests/dial_failure_events_api.rs` (both clients report two failures with
  the expected kind and the interface address, then connect once the
  socket is bound and report no failure after it; the getter reads false
  by default and true after the builder), by the same file's capturing
  logger (the TCP warn names the endpoint and carries "Connection
  refused"; a dial against the black-holed TEST-NET-1 address that outlives
  a 200 ms connect timeout reads `Timeout` and warns "connect timed out
  after 200ms"; on unix, a bound socket inside a directory the user cannot
  search reads `Io(PermissionDenied)` and the unix client's warn carries
  the OS error's text, the directory's mode restored by a drop guard and
  the pin skipped for a user the mode does not stop), by the
  `classify_dial_error` unit tests in
  `iface/tcp_client.rs` (every arm of the kind and warn text), by
  `tests/dial_failure_channel_probe.rs` (a full capacity-one
  channel and a dropped receiver each leave the client dialing and
  connecting once the socket appears, with exactly one buffered failure in
  the full case; a stale unix socket file reads `Refused`, not `NotFound`;
  the reason types are one set under `iface::events` and `transport` and
  all `Copy`) and by the TCP client's reconnect-budget unit test, which
  reads `last_error` on its endpoint prefix.
- `SharedInstanceEvent::DialFailed` (`transport/shared_instance.rs`) carries
  `reason: DialFailureKind` and is sent on the attach's state stream once
  per failed attempt by the client the attach spawned, `reconnect_wait`
  apart, after its `Connecting`; the consumer task
  (`links_parts/transport_sections/shared_instance_reconnect.rs`, the
  post-exit drain in
  `shared_instance_reconnect_parts/drain_queued.rs`) serves the client's
  dial failures behind its disconnects and connects in the drain, and
  behind reconnects as well live. The enum stays `Copy`; it carries data from this
  variant on, so a numeric cast of its unit variants (`as isize`) no
  longer compiles, downstream code matches on the variants (the enum is
  `#[non_exhaustive]`; `DisconnectedWithReason`, below, is the second
  data-carrying variant), and `cargo semver-checks` reports this as
  `enum_discriminants_undefined_non_unit_variant`, the one finding the
  release's semver gate names. Pinned by
  `two_transport_shared_instance_dial_failures.rs` (included from
  `tests.rs`: `Connecting` then `DialFailed { Refused }` per attempt over
  TCP and `DialFailed { NotFound }` over a unix path, posture and slot set,
  `Connected` once the socket exists with no `DialFailed` after it; the
  hand-driven consumer serves the queued failures last in the drain, and a
  failure queued while the other three senders stay open through the live
  select arm, with no drain record) and by
  `tests/dial_failure_events_api.rs` (the enum is still `Copy`). The
  state-event helpers of `two_transport_shared_instance_state_events.rs`
  split in two: `shared_instance_state_next` reads whatever arrives, for
  the pins whose listener is up, and `shared_instance_state_next_cycle_event`
  skips a `DialFailed`, for the pins that read while nothing listens or
  across a listener restart, where whether a redial was refused before the
  rebind is a race; the quiet-window check splits the same way. Those
  redialing pins pass a 64-slot state channel
  (`SHARED_INSTANCE_STATE_REDIAL_CAPACITY`), since a refusal every 100 ms
  queues a `DialFailed` nobody drains while the pin waits on the rebind.
  The `DriveSpec` of the hand-driven consumer gained `Queued::DialFailure`
  and a `first_connect` notifier that can be armed or abandoned before the
  drive runs.
- `SharedInstanceOptions::with_first_connect_timeout`
  (`transport/shared_instance.rs`) makes `Transport::attach_shared_instance`
  (`links_parts/transport_sections/shared_instance.rs`) wait that long for
  the first served connect before the tunnel is synthesized; without one it
  detaches again, as it does when the attach's consumer ends first (a stop,
  detach or `stop_interface` during the wait), and returns the new
  `RnsError::SharedInstanceConnectTimeout`
  (`error.rs`), the stream reading `Connecting`, zero or more `DialFailed`,
  then ending, with `shared_instance()` back to `None` and the posture off.
  A connect that lands between the timeout and the detach
  may still be read as `Connected` before the stream ends. The timed-out
  attach releases the slot only while it still holds its own interface, so
  a detach and a second attach taken during the wait are left in place; the
  consumer that serves a connect after its attach stopped waiting notes it
  at debug and keeps serving. Without the option the attach returns as soon
  as the client is spawned, as before. Pinned by
  `two_transport_shared_instance_dial_failures.rs` (the timeout against a
  port nobody listens on, reading at least one refused `DialFailed` before
  the stream ends, the positive control against a listening server, and
  the hand-driven consumer serving a connect to a notifier whose receiver
  is gone), by `tests/shared_instance_first_connect_api.rs` (the README's
  default attach returning at once and connecting when the server appears;
  the timed-out attach leaving nothing behind so the same transport
  attaches again; a detach and a replacement attach taken during the wait
  surviving the timed-out attach's cleanup; the attach returning on the
  connect, not on the timer), by
  `tests/shared_instance_first_connect_interrupt_probe.rs` (a detach or a
  `stop` during a 10 s wait answers `SharedInstanceConnectTimeout` within
  5 s, the slot empty, the posture off and the stream ending without a
  `Connected`), by
  `tests/shared_instance_first_connect_stop_interface_probe.rs` (a
  `stop_interface` on the attached interface during the same 10 s wait
  answers the same way, the slot released by the timeout cleanup) and by
  `tests/dial_failure_reason_contract_probe.rs` (the unix
  twin: the timeout over a tempdir path nothing has bound reads
  `Connecting`, one or more `DialFailed { NotFound }`, then ends without a
  `Connected`, the slot empty and the posture off, and the same transport
  attaches again once a `LocalUnixServer` binds the path), by
  `request_layer_api_docs.rs`, which names
  `RnsError::SharedInstanceConnectTimeout` among the items whose rustdoc
  must cite Python or say fork-only, and by `crate_readme_sections.rs`,
  which pins the README shared-instance prose and this section.
- `TcpClient::with_disconnect_reason_events` (`iface/tcp_client.rs`) and
  `LocalUnixClient::with_disconnect_reason_events` (`iface/local.rs`) take a
  `tokio::sync::mpsc::Sender<(AddressHash, DisconnectReason)>` and send one
  pair each time an established stream ends while the client is neither
  cancelled nor stopped nor ended by the transport's receive queue closing;
  a full or closed channel drops the event at debug, as the other client
  events do. Both clients gained a `disconnect_reason_events_enabled()`
  getter. The plain `with_disconnect_events` keeps its `Sender<AddressHash>`
  and keeps firing beside the new channel. Underneath, the stream runner
  `run_hdlc_stream_with_runtime_and_ifac` (`iface/tcp_client.rs`) now
  returns a crate-private `HdlcStreamExit` (`iface/events.rs`; the read
  side's exit, unless the read side only followed the write side's stop,
  in which case the write side's), which `DisconnectReason::from_stream_exit`
  (same file) reads as `PeerClosed` for a zero-length read, `Reset`
  for `ConnectionReset` on either side (a write that fails before the read
  side sees the reset reads `Io(BrokenPipe)` instead), `Timeout` for the
  read watchdog or `TimedOut` on either side, `Io(kind)` for any other io
  error, and as nothing for a stream the client ended itself. Python's
  `LocalClientInterface` only notices the socket closed and reconnects
  (`RNS/Interfaces/LocalInterface.py:255-266`). Pinned by the
  `from_stream_exit` unit tests in `iface/events.rs`
  (`a_peer_close_and_a_read_timeout_read_as_their_own_reasons`,
  `a_reset_or_timed_out_io_error_on_either_side_reads_as_reset_or_timeout`,
  `any_other_io_error_reads_as_io_with_that_kind`,
  `io_never_carries_reset_or_timed_out`,
  `a_locally_ended_stream_has_no_reason`), by the stream runner's exit
  tests in `iface/tcp_client.rs`
  (`a_peer_that_closes_the_stream_exits_as_peer_closed`,
  `a_cancel_on_an_open_stream_exits_as_cancelled`,
  `a_silent_stream_past_the_read_timeout_exits_as_read_timeout`,
  `a_write_that_fails_exits_as_write_error` and the earlier
  `read_error_cancels_stop_so_the_tx_loop_does_not_hang_forever`), by
  `tcp_client_reports_a_silent_stream_past_the_read_watchdog_as_timeout`
  in the same module, where `Timeout` is pinned at client level because
  only a `TcpClient` built with a read watchdog can produce it (the
  attach configures none), and by
  `tests/disconnect_reason_events_api.rs` (the TCP client reports an
  orderly close as `PeerClosed` and a linger-zero close as `Reset`, each
  with its interface address; a client cancelled while connected sends
  nothing; the unix client reports `PeerClosed`; a full capacity-one
  channel drops the reason at debug and either client keeps
  reconnecting), and by `tests/disconnect_reason_receive_queue_probe.rs`
  (a stream ended by the transport's receive queue closing fires the
  plain disconnect channel, leaves the reason channel empty and the
  client redials), and by `tests/disconnect_reason_log_line_probe.rs`
  (both clients' "disconnected from" info line names the stream exit as
  `exit=<HdlcStreamExit>`, the TCP client's receive-queue-closed arm
  included as `exit=Cancelled`).
- `SharedInstanceEvent::DisconnectedWithReason` and
  `SharedInstanceOptions::with_disconnect_reasons`
  (`transport/shared_instance.rs`): an attach that opted in reads
  `DisconnectedWithReason { reason: DisconnectReason }` in place of
  `Disconnected`, at the same position in the cycle, the rest of the
  stream unchanged; without the opt-in the stream is unchanged for every
  disconnect the client reports, so a caller that matches on
  `Disconnected` keeps reading it. The attach
  (`links_parts/transport_sections/shared_instance.rs`) installs the
  clients' reason channel in place of the plain disconnect channel, and
  the consumer task (`shared_instance_reconnect.rs`, the event choice in
  `shared_instance_reconnect_parts/disconnected_event.rs`, the post-exit
  drain in `shared_instance_reconnect_parts/drain_queued.rs`) carries the
  reason through to the stream. The enum stays `Copy`. `Timeout` reaches
  this stream only for a read or write that failed with `TimedOut`: the
  attach's clients run no read watchdog, so a quiet socket is not
  reported. Pinned by `two_transport_shared_instance_disconnect_reasons.rs`
  (included from `tests.rs`: over a raw `TcpListener` an orderly close
  reads `DisconnectedWithReason { PeerClosed }` and a linger-zero close
  `DisconnectedWithReason { Reset }`, each followed by `Connecting`; the
  same two closes without the opt-in read the plain `Disconnected`; the
  unix twin reads `PeerClosed` for an orderly close; the hand-driven
  consumer with
  `disconnect_reasons` set reads `DisconnectedWithReason { PeerClosed }`,
  `Connecting`, `Connected` for one cycle and serves a drop queued before
  it ran as `DisconnectedWithReason { PeerClosed }`, `Connecting`, the
  `DriveSpec` of
  `two_transport_shared_instance_state_events.rs` having gained a
  `disconnect_reasons` flag), by
  `tests/shared_instance_disconnect_reasons_api.rs` (from outside the
  crate: the opt-in reads `PeerClosed` and `Reset` over a raw listener, a
  socket the peer holds quiet sends nothing, the default attach and one
  switched back off read the plain `Disconnected`, and a README-shaped
  consumer labels every reason) and by the opt-out pins already in place,
  whose assertions are unchanged and still read `Disconnected`:
  `two_transport_shared_instance_state_events.rs`,
  `two_transport_shared_instance_state_events_probe2.rs` and
  `tests/shared_instance_api.rs`. `with_disconnect_reason_events` on both
  clients is listed in `request_layer_api_docs.rs` among the items whose
  rustdoc must cite Python or say fork-only, and `crate_readme_sections.rs`
  pins the README paragraph and this bullet.
- `Transport::interface_events` (`transport/core_parts/interface_events.rs`)
  returns a `tokio::sync::broadcast::Receiver<InterfaceEvent>`: one stream
  of every stream client interface's connection state on the transport,
  each event tagged with its interface. `InterfaceEvent` (`iface/events.rs`,
  private fields, `Copy`) exposes `iface()` and `kind()`;
  `InterfaceEventKind` is `#[non_exhaustive]` with `Connecting` once per
  dial attempt (redials included), `Connected` per established stream,
  `Disconnected { reason: DisconnectReason }` when an established stream
  ends for a reason the client reports (a cancel, stop or the receive
  queue closing publishes nothing) and
  `DialFailed { reason: DialFailureKind }` per failed attempt, the reasons
  the per-client `with_disconnect_reason_events` and
  `with_dial_failure_events` channels carry.
  `InterfaceManager::set_interface_events`
  (`iface_parts/interfacemanager_events.rs`) installs the sender every
  channel the manager mints from then on publishes through; `Transport::new`
  calls it once before the manager is shared.
  `InterfaceChannel::publish_event` (`iface_parts/txmessagetype.rs`)
  publishes a kind tagged with the channel's address, and a channel from
  `InterfaceChannel::new` publishes nothing. The sender rides on
  `InterfaceChannel` behind `std::panic::AssertUnwindSafe`, so the channel
  and `InterfaceContext` keep the `UnwindSafe` and `RefUnwindSafe` they
  had before the field existed. `TcpClient::spawn`
  (`iface/tcp_client.rs`) and
  `LocalUnixClient::spawn` (`iface/local.rs`) clone the publisher out of the
  channel before `split()`, so the client an `attach_shared_instance`
  spawns and every plain dialing client publish; a client built from a
  pre-supplied stream (`TcpClient::new_from_stream`,
  `LocalUnixClient::new_from_stream`, how `TcpServer` and `LocalUnixServer`
  run each accepted peer) takes a detached publisher and publishes nothing,
  as does every other interface kind. The stream has no replay (subscribe
  before spawning the client), a receiver that falls behind reads
  `RecvError::Lagged` and never slows a client, and a dropped receiver
  costs the clients nothing; the per-client `with_*_events` senders and the
  shared-instance state stream are unchanged beside it. Python's clients
  log their state changes and expose no stream
  (`RNS/Interfaces/LocalInterface.py:159-167`, `:255-266`). Pinned by
  `tests/interface_events_api.rs`
  (`one_stream_carries_a_plain_tcp_client_and_the_shared_instance_tagged_by_iface`:
  one transport reads both interfaces through `Connecting`, `Connected`,
  `Disconnected { PeerClosed }`, the redial's `Connecting` and
  `DialFailed { Refused }`, each under its own address;
  `the_shared_instance_state_stream_and_per_client_senders_are_unchanged`:
  the attach's state stream and a plain client's `with_connect_events` and
  `with_disconnect_reason_events` still fire beside the broadcast;
  `a_dropped_receiver_costs_the_client_nothing`: a receiver dropped at
  once leaves the client connecting and redialing;
  `a_receiver_that_falls_behind_reads_lagged_and_the_publisher_never_blocks`:
  a capacity-one receiver behind a bare manager reads `Lagged(1)` then the
  latest event;
  `publishing_with_no_subscriber_or_no_stream_is_a_silent_no_op`:
  a manager without receivers and a channel from `InterfaceChannel::new`
  publish without panicking, `InterfaceEvent` is `Copy` and the `transport`
  re-export is the `iface::events` type;
  `a_tcp_server_side_transport_publishes_nothing_for_its_accepted_peers`:
  the listening transport's stream stays empty through the accept and the
  peer's exit while the connector reads `Connecting` then `Connected`;
  `a_client_built_from_a_stream_publishes_nothing`: a
  `TcpClient::new_from_stream` over an accepted socket publishes nothing
  through the peer's close; `the_channel_and_context_stay_unwind_safe`:
  `InterfaceChannel` and `InterfaceContext<TcpClient>` are `UnwindSafe`
  and `RefUnwindSafe`; `the_unix_client_publishes_the_same_four_kinds`:
  `Connecting`, `DialFailed { NotFound }`, `Connected` and
  `Disconnected { PeerClosed }` over a unix socket;
  `a_unix_client_built_from_a_stream_publishes_nothing`: a
  `LocalUnixClient::new_from_stream` over one half of a socket pair
  publishes nothing through the peer's close), by
  `tests/interface_events_probe.rs`
  (`two_receivers_from_one_transport_each_read_the_whole_sequence`: two
  receivers each read the same four events under the same address;
  `a_stop_publishes_no_disconnected_on_the_broadcast`: a
  `stop_interface` and a `Transport::stop` of a connected client publish
  no `Disconnected`; `a_receiver_subscribed_late_reads_nothing_it_missed`:
  a receiver subscribed after the connect reads the close first;
  `the_transport_stream_holds_the_1024_events_the_readme_names`: 1024
  unread events fit and the 1025th reads `Lagged(1)`), by
  `tests/interface_events_give_up_probe.rs`
  (`a_client_that_gives_up_publishes_no_further_event`: a client with
  `max_reconnect_tries` of one publishes two refused attempts and then
  nothing; `a_client_stopped_while_waiting_to_redial_publishes_no_further_event`:
  a `stop_interface` inside the redial wait publishes nothing), by
  `tests/interface_events_last_disconnected_probe.rs`
  (`a_client_stopped_after_its_stream_ended_leaves_disconnected_as_its_last_event`:
  a `stop_interface` inside the redial wait that followed the peer's close
  publishes nothing after the `Disconnected`;
  `a_client_with_no_retries_left_leaves_disconnected_as_its_last_event`:
  a client with no retries left whose peer closes its stream publishes
  `Disconnected` and then nothing), by the
  `InterfaceEvent` and publisher unit tests in `iface/events.rs`, and
  `request_layer_api_docs.rs` lists `interface_events`,
  `set_interface_events` and `publish_event` among the items whose rustdoc
  must cite Python or say fork-only, registers `InterfaceEventKind` as
  `#[non_exhaustive]` and `InterfaceEvent` among the private-field structs,
  and `crate_readme_sections.rs` pins the README paragraph and this bullet.

### Changed

- The crate version is `0.18.0`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`). The bump is a minor one
  under the README policy because the release breaks the public API in the
  one way `### Breaking` lists and adds public API beside it. `cargo
  semver-checks` against `v0.17.0` reports exactly one finding,
  `enum_discriminants_undefined_non_unit_variant`, the break listed above,
  and 0 others; the release check tolerates that one lint by name. The
  release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`; its
  `fork_release_docs_contract_parts/release_0_18_0_probe.rs` pins the heading
  date, the `### Breaking` bullet and its `Migration:` clause, the semver
  sentence above, the seven `### Added` items, the `### Fixed` subsection
  with its adopted probe cite and the README patch-list order.
- A request advertisement refused for exceeding the destination's
  `max_request_size` no longer warns on every refusal. The refusal is
  counted per link on `LinkStats.rejected_request_advertisements` by
  `ResourceManager::record_rejected_request_advertisement`
  (`resource/advertisement_limits.rs`), called from
  `transport/resource_wire.rs` where the unconditional warn was, and the
  `[resource-diag] reject_request_advertisement` line is logged at warn on
  the first refusal and on every 64th after it (the stride is
  `REJECT_WARN_STRIDE`, shared with the over-cap advertisement cadence), at
  debug otherwise, with a `rejected=<n>` running count appended; an operator
  tailing warn still sees a peer that keeps sending oversized requests, once
  rather than once per advertisement. Since the line is now emitted from
  the `include!`d `advertisement_limits.rs`, its log target moves from
  `rns_transport::transport::resource_wire` to `rns_transport::resource`.
  The rejection itself (the receiver cancel) is unchanged. `LinkStats` and
  `ewma` move from `resource.rs` into `resource/link_stats.rs` to keep
  `resource.rs` under the module-size budget; the move normalised two
  doc-comment glyphs (an arrow to "to", an em dash to a comma) and changed
  no code. Pinned by `request_advert_reject_warn_cadence.rs` (65 refusals
  on one link warn at the first and the 64th and debug the rest, each record
  naming the link and the running count; a second link starts its own count
  and is warned on its first refusal; the sibling `rejected_advertisements`
  count stays untouched), by `request_advert_reject_warn_cadence_probe.rs`
  (129 refusals on one link warn at the first, the 64th and the 128th and
  debug the rest), by `request_advert_reject_warn_cadence_probe2.rs` (an
  accepted at-limit request advertisement and a data round trip between the
  63rd and the 64th refusal neither reset nor advance the count) and by the
  counter-level pin in
  `resource/tests_advert_limits.rs` (two refusals leave
  `rejected_request_advertisements` at 2 and `rejected_advertisements` at
  0, with the mirror assertion in the over-cap sibling); the shared
  `TestLogger` of `two_transport_loopback_requests_isolation.rs` keeps
  those records in a store of their own, read back per link.
- Request-layer tests and ledger contracts, test-only: the shared
  `TestLogger` of `two_transport_loopback_requests_isolation.rs` keeps the
  dispatcher's dropped-outcome-receiver debug lines and the refused-response
  warns in stores of their own, read back per link;
  `release_0_17_0_probe3.rs` compares the README's 0.17.0 register of
  `ResponseOutcome` variants against the enum as declared at the
  `coyote-rns-transport-v0.17.0` tag, so a later additive variant does not
  fail the frozen register while every name it lists must still be
  declared; the full-hash ledger pin in
  `fork_publish_contract_parts/ledger_contract.rs` covers the reopened
  `## Unreleased` section beside the released ones; and
  `crate_readme_sections.rs` pins the README request-handler prose for
  `into_parts` and the response cap, including the one sentence that names
  the requester's and the responder's caps side by side and the phrases
  that the caps compose at one number, that a metadata-less Resource
  measures as its data alone and that an unarmed tracker leaves the slot
  as it was. The README patch list is unchanged: the register of what the
  next release carries on top of `0.17.0` is written at release time. The
  `assert_nothing_sent_for` helper of
  `two_transport_loopback_requests_response_cap.rs` panics with
  the skipped count when its resource event receiver lags, as the sibling
  silence checks do, instead of reading on; `tests/request_handler_api.rs`
  types the `into_parts` tuple so a rename or un-export of
  `ResponseOutcomeTracker` fails the file. The header of
  `tests/response_cap_tracker_api.rs` says `TooLarge` compares with
  `PartialEq` (the enum is not `Copy`), and the note at the refused-response
  warn names the two matchers of its text, the shared `TestLogger` and
  `assert_one_refusal_warn`, the helper
  `two_transport_loopback_requests_response_cap_probe.rs` now calls in
  place of its own substring check. `assert_nothing_sent_for` also panics
  on a closed resource event channel; `request_layer_api_docs.rs` names
  `set_max_response_size`, `clear_max_response_size` and
  `max_response_size` among the items whose rustdoc must say fork-only,
  and raises its walker floor to 155 public items. The README
  request-handler section says an unarmed tracker leaves the slot as it
  was, so with no earlier `track_outcome` the dispatcher logs nothing
  and resolves nothing, as the `inbound.rs` and `outcome.rs` rustdoc do. The
  both-ends pin of `two_transport_loopback_requests_response_cap_probe2.rs`
  asserts equal caps compose now that the Resource measure counts the
  metadata length prefix, and `resource_response_len` of
  `two_transport_loopback_requests_response_cap.rs` counts it too; the
  metadata-less pin of `two_transport_loopback_requests_response_cap_probe.rs`
  installs the test logger before reading its records; the positive control
  of `two_transport_loopback_requests_into_parts.rs` arms through the
  `into_parts` tracker it sits beside; and the module doc of
  `release_0_17_0_probe3.rs` states that its enum pin needs the
  `coyote-rns-transport-v0.17.0` tag in the clone, as the full-depth
  contracts job has, and fails rather than skips without it. The two miss
  upper bounds of `tests/destination_desc_api.rs` widen to two seconds past
  the budget, the lower bounds unchanged, and `crate_readme_sections.rs`
  gains
  `crate_readme_link_section_carries_one_rust_fence` (the link-opening
  section carries one rust fence and no other) and
  `crate_readme_resolve_destination_prose_matches_the_rustdoc_and_the_changelog`
  (README, CHANGELOG and rustdoc agree on the attempted-request wording and
  on the wait wording: until a path is learned, polling every 50 ms or the
  time left, whichever is shorter, and `Duration::MAX` included, waits
  indefinitely instead of panicking), which reads the first changelog
  section that names `Transport::resolve_destination`, whatever its
  heading, rather than the `Unreleased` section or the first section by
  position, so it survives both the release cut and the next reopened
  stub; `crate_readme_sections.rs` also gains
  `response_cap_rustdoc_twins_describe_the_resource_measure_alike`, which
  holds the `TooLarge` rustdoc, the `set_max_response_size` rustdoc, the
  `send_response` rustdoc of `transport/request_dispatch.rs`, the README
  request-handler section and the first changelog section that names
  `set_max_response_size` to one description of the Resource measure (both
  tests select their section through one `changelog_section_naming` helper,
  each anchored on the API name its bullet is about; the helper itself is
  pinned in `crate_readme_sections.rs` on a reopened-stub fixture and a
  no-match panic fixture). `resource_response_len`
  of `two_transport_loopback_requests_response_cap.rs` takes
  `Option<&rmpv::Value>` and applies the dispatcher's `map_or(0, ..)`, so the
  metadata-less pin of
  `two_transport_loopback_requests_response_cap_probe.rs` measures through
  it; the `RESOURCE_LOG_TARGET` comment of
  `two_transport_loopback_requests_isolation.rs` names both `include!`d
  sources of the lines it captures; and
  `request_advert_reject_warn_cadence_probe2.rs` shows the at-limit
  advertisement between its refusals was accepted, through an initiator
  cancel that draws the `InboundFailed` only a receiver the destination
  created can publish.
- Test-only: rustfmt over
  `tests_parts/two_transport_shared_instance_dial_failures.rs` and
  `tests_parts/two_transport_shared_instance_state_events.rs`, the two
  `include!`'d shared-instance parts that failed `rustfmt --check`; one
  `assert_eq!` joins onto a single line and one `consumer.run` call wraps
  per argument, the token stream otherwise identical and no test changed.
- No library behaviour change: `HdlcStreamExit` lives in `iface/events.rs`
  beside the reason it maps to, its join rule is `HdlcStreamExit::join`
  (pinned by three unit tests there),
  `InterfaceChannel::event_publisher_unless_detached`
  (`iface_parts/txmessagetype.rs`) replaces the detached-publisher block
  both clients carried, the TCP client publishes `Connecting` after its
  status mark as it does `Connected` and `DialFailed`, and
  `METADATA_LENGTH_PREFIX_LEN` names the metadata length prefix at every
  site in `resource/manager_start.rs` and `resource/manager_segments.rs`;
  the `ProofRequestedHandler` rustdoc (`destination_parts/module_core.rs`)
  says the callback must not panic, since it runs without a panic guard,
  unlike `RNS/Link.py:966-968`.
- Test helpers, test-only: `free_loopback_port`, `client_transport` and the
  `rustc` compile-fail harness each live once under `tests/support/`
  (`tests/support/free_loopback_port.rs`,
  `tests/support/client_transport.rs`, `tests/support/compile_fail.rs`),
  included by the test binaries that use them in place of the eleven,
  eight and three copies they carried; `Queued`, `DriveSpec` and
  `shared_instance_state_drive_consumer_with` move into
  `two_transport_shared_instance_state_events_spec.rs` and `Queued` gains
  `DisconnectWith(DisconnectReason)`, pinned in
  `two_transport_shared_instance_disconnect_reasons.rs` (a queued `Reset`
  reads `DisconnectedWithReason { Reset }`); `drain_quiet` in
  `tests/interface_events_give_up_probe.rs` asserts the stream stayed open
  like its twin in `tests/interface_events_probe.rs`; the
  `outgoing_request_count` helper of the three
  `two_transport_resolve_destination*.rs` files is `sent_path_request_count`,
  no longer shadowing the `PathRequests` method it wraps; and the
  `tests/response_cap_tracker_api.rs` header says a zero cap refuses every
  packet-form response while a Resource response with no data and no
  metadata measures zero and goes out. `tests/link_proof_strategy_api.rs`'s
  scratch directory gains the thread-name component the other two
  compile-fail tests already had, and `resource/tests_split_metadata.rs`
  names `METADATA_LENGTH_PREFIX_LEN` instead of "3-byte".
- Release docs contract, test-only: `fork_release_docs_contract.rs` includes
  its tests from `fork_release_docs_contract_parts/`
  (`crate_readme_sections.rs`, `readme_patch_list.rs`,
  `release_0_17_0_probe.rs`, `release_0_17_0_probe2.rs`,
  `release_0_17_0_probe3.rs`, `release_0_17_0_probe4.rs`,
  `release_0_18_0_probe.rs`, `release_notes_breaking.rs` and
  `request_layer_api_docs.rs`); the include-set pin reads the newest
  release section that carries this bullet instead of the literal 0.17.0
  section, with a fixture for the newest-first selection; the patch-list
  pin opens on the 0.18.0 block and keeps the 0.17.0 block as a demoted
  twin with its needles shared through a const, as the 0.16.0 block is;
  and the label pins in `fork_publish_contract_parts/ledger_contract.rs`
  read `0.18.0` first, with no `Unreleased` label, since a release tree
  carries no stub.

### Fixed

- `Transport::await_path` (`links_parts/transport_sections/await_path.rs`),
  and `Transport::resolve_destination` through it, treat a timeout the clock
  cannot hold, `Duration::MAX` included, as waiting indefinitely instead of
  panicking on the deadline add. Pinned by
  `two_transport_resolve_destination_probe.rs` and
  `tests/resolve_destination_deadline_api.rs` (`Duration::MAX` on both calls
  outlives an outer one-second bound).
- `delivery::await_link_activation` (`delivery.rs`) treats a timeout the
  clock cannot hold, `Duration::MAX` included, as waiting indefinitely
  instead of panicking, as `Transport::await_path` already did. Pinned by
  `tests/link_activation_deadline_api.rs`
  (`max_timeout_waits_and_short_timeout_times_out`: a pending link on a
  broadcasting transport with no interface outlives a one-second outer
  bound under `Duration::MAX`, and a 100 ms timeout answers `TimedOut` at
  its deadline) and by `tests/link_activation_max_timeout_probe.rs`
  (`max_timeout_resolves_when_the_link_activates`: a link that activates
  over loopback TCP returns `Ok(())` under `Duration::MAX`, and a second
  unbounded wait on the active link returns at once).

## 0.17.0 - 2026-10-27

### Breaking

None. This minor release is additive; it adds consumer-facing surface
(responder outcomes, shared-instance state events, a destination lookup) that
a consumer adopts deliberately, so the minor digit signals new surface to opt
into rather than a patch to absorb.

### Added

- `Transport::destination_desc` returns `Option<DestinationDesc>` for a
  destination learned from an announce (the same map is also filled when a
  cached path table is restored)
  (`links_parts/transport_sections/close_channel.rs`, beside
  `destination_identity`); it is `Some` exactly when `destination_identity`
  is `Some`. The desc's `name` is the announce's truncated name hash as
  `DestinationName::new_from_hash_slice` stores it (zero-padded, not the
  full hash `DestinationName::new` computes), so callers compare names with
  `as_name_hash_slice()`. The entry survives `expire_path`, which
  touches only the path table, and is pruned only by
  `deregister_destination`. Pinned by `two_transport_destination_desc.rs`
  and `two_transport_destination_desc_probe.rs`, which also covers the
  `deregister_destination` prune and opening a link with the returned desc,
  by `reticulum_path_restore_destination_desc_probe.rs` for the restore fill
  site and for the link still needing a path once the desc has outlived
  `expire_path`, and by `two_transport_destination_desc_probe2.rs` for two
  announced peers resolving to their own entries and for the two accessors
  agreeing when called from parallel tasks; the README snippet in the link
  section is run verbatim by `tests/destination_desc_api.rs`, before and
  after the announce is learned.
- `InboundRequest::track_outcome` returns a `ResponseOutcomeReceiver`, a
  future the request dispatcher resolves with a `ResponseOutcome` after the
  handler has returned (`destination/request/inbound.rs`,
  `destination/request/outcome.rs`, `transport/request_dispatch.rs`; both
  types are re-exported beside `InboundRequest`). Call it before `into_data`
  consumes the request, and await it outside the handler. The enum is
  `#[non_exhaustive]`: `Resource(OutboundResult)` is the transfer verdict of
  every response that leaves as a Resource, the `Resource` form and an
  oversize `Value` or `Bytes` alike; `Packet` says the `RESPONSE` packet
  reached at least one interface, and no more, because RNS proves no packet
  response (crate README, `## Delivery proofs on a link`);
  `NotSent` covers a handler that returned `None`, a link no longer able to
  exchange data, a send that failed before dispatch (a packet that would not
  build, no ingress interface, metadata that does not pack, a packet that
  reached no interface), a handler that panicked after tracking, and a
  response task that `Transport::stop` or `cancel` aborted before the verdict,
  where a bare `OutboundOutcome` would resolve `Failed(LinkClosed)`: every
  path that drops the sender. A handler that never calls `track_outcome`
  keeps the previous dispatcher behaviour. Pinned by
  `two_transport_loopback_requests_outcome.rs` (packet, Resource form,
  oversize `Value` and `Bytes`, a wire teardown and a local reset under the
  transfer, a silent handler, a packet dispatched to zero interfaces, a stop
  mid-transfer, a replaced receiver), by
  `two_transport_loopback_requests_outcome_probe.rs` (a dropped receiver, a
  link the handler closed before answering, a handler awaiting its own
  receiver, a call made after the handler returned), by
  `two_transport_loopback_requests_outcome_probe2.rs` (two requests in
  flight on one link, a request that arrived as a Resource, a handler that
  panicked after tracking), by
  `two_transport_loopback_requests_outcome_probe3.rs` (a panic after
  tracking beside a parked tracked sibling) and against a Python requester
  by `python_to_rust_request_outcome.rs`;
  `tests/request_handler_api.rs` and
  `tests/request_receipt_api.rs` cover the public paths, and
  `fork_release_docs_contract.rs` pins the README paragraph, the private
  receiver field and the `non_exhaustive` attribute.
- `SharedInstanceOptions::with_state_events(tokio::sync::mpsc::Sender<SharedInstanceEvent>)`
  delivers the shared-instance client's connection state
  (`transport/shared_instance.rs`; the enum is re-exported beside
  `SharedInstanceOptions`). `SharedInstanceEvent` is `#[non_exhaustive]`:
  `Connecting` says the attach is in place and the client is dialing,
  `Connected` that a stream to the shared instance is established, the
  first included, and `Disconnected` that an established stream ended
  while attached and the flush, which runs only while the transport is
  still attached, has run. The attach itself sends the first
  `Connecting` once the interface is spawned, the slot taken and, when the
  slot still holds the interface, the posture set (a refused attach sends
  nothing; in the documented attach/stop race the attach returns `Ok` and
  `Connecting` goes out with the posture off, the stream ending at once);
  the consumer task
  (`links_parts/transport_sections/shared_instance_reconnect.rs`) sends
  every event after it, `Connected` on each established stream and, after
  each dropped connection, `Disconnected` then `Connecting` at once, so one
  cycle reads `Disconnected`, `Connecting`, `Connected`; a client attached
  while nothing listens stays in `Connecting` until the socket exists.
  Under a reconnect storm the cycles can interleave: queued disconnects
  are served before connects, so two `Disconnected` can precede their
  `Connected`s; the per-cycle order holds, the cycles may nest.
  Every event goes out with `try_send`: a full channel drops the event at
  debug and never blocks the consumer. The attach's clone of the sender is
  dropped on `detach_shared_instance`, `Transport::stop` or when the client
  worker exits; the stream ends once no other clone, a retained
  `SharedInstanceOptions` clone included, is alive. A detach or a stop
  sends no `Disconnected`, but a drop that was already queued when the
  detach landed is still served and read as `Disconnected`, `Connecting`
  before the stream ends (a connect already queued is read as `Connected`);
  the consumer drains both queues once the worker's channels close and
  leaves a queued reconnect, logging the counts it served at debug when it
  served anything. The posture flag `connected_to_shared_instance`
  is unchanged by the events and stays set across a `Disconnected` until
  detach or stop. Underneath,
  `TcpClient::with_connect_events` and `LocalUnixClient::with_connect_events`
  with their `connect_events_enabled` getters (`iface/tcp_client.rs`,
  `iface/local.rs`) fire on every established stream, the first included,
  where `with_reconnect_events` fires from the second on; a full or closed
  channel drops the connect event at debug. Pinned by
  `two_transport_shared_instance_state_events.rs` (the TCP restart sequence
  with the posture check, the attach while the listener is down, the unix
  twin, the capacity-one channel dropping its four later events at debug
  while the re-announce still lands, the hand-driven consumer's per-cycle
  order and a connect served beside its reconnect), by
  `two_transport_shared_instance_state_events_probe.rs` (a stop ending the
  stream without a `Disconnected`, a refused attach sending nothing, a
  dropped receiver leaving the consumer serving, two restarts in a row, a
  detach while dialing), by
  `two_transport_shared_instance_state_events_probe2.rs` (a retained options
  clone keeping the stream open after a detach, a drop queued when the
  senders went away still served, two cycles nesting under a storm), by
  `two_transport_shared_instance_state_events_probe3.rs` (a connect queued
  when the senders went away still served, with the disconnect channel
  closed and with it still open), by
  `two_transport_shared_instance_state_events_probe4.rs` (a queued drop
  drained before the queued connect, a queued reconnect left, a cancel
  serving nothing queued, `Connecting` sent with the posture already on),
  by the connect-event unit tests in
  `iface/tcp_client.rs` and `iface/local.rs` (one event per established
  stream, the first included) and by `tests/connect_events_api.rs` (the two
  clients driven from outside the crate with a 50 ms reconnect wait on
  both: the getter reports the installed sender, the first stream fires a
  connect event with the reconnect channel silent, the second fires both,
  and exactly one connect event arrives per stream; a connect receiver
  dropped before the first stream and a capacity-one connect channel left
  unread while both streams come up both leave the second stream
  established and the reconnect channel served, the full channel keeping
  only the first connect event), and by `tests/connect_events_log_api.rs`
  (the drop of a connect event on a full or closed channel is one debug
  line per event naming the interface and the endpoint, never a warning), by
  `two_transport_shared_instance_reconnect.rs` and
  `two_transport_shared_instance_probe16.rs` (the hand-driven consumer tests
  carry the new third channel), by `tests/shared_instance_api.rs` (the
  README snippet verbatim) and by `fork_release_docs_contract.rs` (the
  README paragraph, the second fence and the `non_exhaustive` attribute).

### Changed

- The crate version is `0.17.0`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`). The bump is a minor one
  under the README policy because the release adds public API: `### Breaking`
  above says so and lists nothing. The README's sentence on the patch digit
  now also covers API a consumer need not opt into. `cargo semver-checks`
  against `v0.16.0` reports 0 major and 0 minor findings; additive changes
  are below cargo-semver-checks' default lint level, so the patch-level run
  the release check makes has nothing to report. The release contracts are
  pinned by `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`, the latter holding the additive-minor
  `### Breaking` rule and the 0.17.0 README patch-list register; its
  `fork_release_docs_contract_parts/release_0_17_0_probe.rs` pins the whole
  `### Breaking` sentence, the semver wording above and the README policy
  paragraph sentence by sentence. The 0.17.0 register names the `Resource`
  variant's payload `OutboundResult`, as the request-layer section does.
- Ledger contracts, test-only: the full-hash ledger pin covered the open
  `## Unreleased` section while the work was in progress and names the
  `0.17.0` label now that it is released
  (`fork_publish_contract_parts/ledger_contract.rs`), the manifest-version
  pin admits an `## Unreleased` stub above the manifest-version section,
  never below it, and only while the manifest version is the newest fork
  tag reachable from HEAD, and a release tree carries none
  (`fork_publish_contract_parts/release_frozen_sections_probe2.rs`), and the
  crate README's description of `Transport::destination_desc` and its link
  snippet are pinned, line by line and as one block
  (`fork_release_docs_contract.rs`).
- Release docs contract, test-only: `fork_release_docs_contract.rs` keeps
  its helpers and includes its tests from
  `fork_release_docs_contract_parts/` (`request_layer_api_docs.rs`,
  `crate_readme_sections.rs`, `release_notes_breaking.rs`,
  `readme_patch_list.rs`, the `release_0_17_0_probe.rs` above,
  `release_0_17_0_probe2.rs`, `release_0_17_0_probe3.rs` and
  `release_0_17_0_probe4.rs`); the `### Breaking` verdict rejects the
  additive sentence without a reason clause and rejects it beside bullets,
  since a section cannot both say
  `None.` and list changes, each shape pinned by a fixture in
  `release_notes_breaking.rs`; the minor-bump test also requires the README
  policy to say an additive release may bump the minor digit; the 0.16.0
  patch-list test is named for what it now pins, the demoted block kept
  above the 0.15.1 history, with the 0.17.0 twin asserting that its block
  opens the list, the order below it and the 0.17.0 items alone
  (`readme_patch_list.rs`); and
  `release_0_17_0_probe2.rs` adds two more verdict fixtures, prose placed
  before the additive sentence and bullets followed by it, pins the release
  headings to newest-first order with ISO dates, skipping a non-digit `## `
  heading such as an `## Unreleased` stub and still rejecting a malformed
  release heading (both pinned by a fixture), each heading read into a
  named `ReleaseHeading`, and requires every part file to be included once
  by the root and named in this bullet; and `release_0_17_0_probe3.rs`
  holds the 0.17.0 register's `ResponseOutcome` variant list to the enum's
  declared variants, payload included, requires every test file the README
  0.17.0 block and this section name to exist under the crate, and requires
  `tests/connect_events_api.rs` to carry the six tests and the call shapes
  the ledgers describe, reading its PATCHSET needle from the 0.17.0 section
  alone; `release_0_17_0_probe4.rs` requires every test function the
  PATCHSET 0.17.0 narrative names to exist under `crates/` and every
  `tcp_client_<x>` test in the two connect-event test files to have a
  `local_unix_client_<x>` twin; and the contract's module doc states the
  additive-minor rule, a `### Breaking` section that lists each break with
  a migration or says in one sentence that the release is additive.
- Shared-instance state tests, test-only: the full-channel test pins the
  four events dropped at debug in place of a non-empty drop record, the
  hand-driven consumer tests share one read-to-end helper
  (`two_transport_shared_instance_state_events.rs`), and the README's
  queued-drop and queued-connect sentences are pinned
  (`fork_release_docs_contract.rs`).
- Test helpers, test-only: the loopback connector takes an optional
  `InterfaceSharedConfig` (`two_transport_loopback.rs`), the interop request
  handler record takes a per-request hook
  (`python_to_rust_request_handler.rs`) and the hand-driven shared-instance
  consumer is driven from one spec
  (`two_transport_shared_instance_state_events.rs`), each replacing a copy
  of the helper in a sibling test file; three outcome probe tests that
  repeated a sibling's pin are gone
  (`two_transport_loopback_requests_outcome_probe2.rs`,
  `two_transport_loopback_requests_outcome_probe3.rs`); and the test-only
  `get_handler` accessor lives in `transport/tests.rs` instead of
  `links_parts/transport_sections/close_channel.rs`.

## 0.16.0 - 2026-10-25

### Breaking

- `Transport::attach_shared_instance` refuses a `SharedInstanceEndpoint::Tcp`
  whose address is not loopback (`[::1]` and `[::ffff:127.0.0.1]` count as
  loopback) with the new `RnsError::SharedInstanceEndpointNotLoopback`
  (`error.rs`), before any lock is taken and with one warning, instead of
  attaching it with a warning; Python's `LocalClientInterface` connects to
  `127.0.0.1` only (`RNS/Interfaces/LocalInterface.py:109`). Migration:
  callers attaching to a non-loopback TCP shared instance must call
  `.allow_remote_endpoint(true)` on their `SharedInstanceOptions`
  (`transport/shared_instance.rs`), which attaches it with one warning per
  attach, now in key=value form (`endpoint=<addr>`), and grants the remote
  host dedup delegation and the drop flush
  (`links_parts/transport_sections/shared_instance.rs`). Pinned by
  `two_transport_shared_instance_endpoint_warn.rs`,
  `two_transport_shared_instance_probe12.rs`,
  `two_transport_shared_instance_probe13.rs`,
  `two_transport_shared_instance_probe14.rs` and
  `two_transport_shared_instance_probe15.rs` (the refusal wins over a held
  slot and over a stopped transport, and the error's `Display` names the
  rule).

- `RejectReason::Oversize { limit }` and `RejectReason::Unknown` are removed
  from `resource/outcome.rs`; both were reserved with zero producers, and
  `PeerCancelled` is the only variant (the enum stays `non_exhaustive`).
  Migration: delete match arms naming them; a wildcard arm is already
  required by `#[non_exhaustive]`. Pinned by `tests/outbound_outcome_api.rs`
  and `tests/breaking_changes_compile_fail.rs` (a match arm naming either
  variant no longer compiles; the wildcard-arm match does).

- The storage-feature module `rns_transport::transport::test_bridge`
  (`InboundTestBridge`, `register`, `reset`, `deliver_outbound`) and its
  declaration in `transport/mod.rs` are removed; it had no consumer in this
  workspace. Migration: callers move the thread-local bridge into their own
  test code; a thread-local bridge of similar purpose, closure-based and
  without the `InboundTestBridge` trait, lives in the `rns-rpc` crate as
  `rns_rpc::transport::test_bridge`. Pinned by
  `tests/breaking_changes_compile_fail.rs` (the import fails with
  `unresolved import`).

### Added

- `RnsError::SharedInstanceEndpointNotLoopback` (`error.rs`), the refusal
  the `### Breaking` attach bullet describes; its `Display` names the rule.
  Pinned by `two_transport_shared_instance_probe15.rs`.
- `SharedInstanceOptions::allow_remote_endpoint`, `::with_mtu`,
  `::with_forced_bitrate` and `::with_interface_mode`
  (`transport/shared_instance.rs`). Pinned by
  `two_transport_shared_instance_options.rs` (the mode and MTU reach the
  iface manager over the TCP and unix arms) and
  `two_transport_shared_instance_endpoint_warn.rs` (the opt-in).
- Public getters `SharedInstanceOptions::mtu` and
  `SharedInstanceOptions::forced_bitrate_bps` (`transport/shared_instance.rs`),
  reading back what `with_mtu` and `with_forced_bitrate` stored, both
  `#[must_use]` as the builders are. Pinned by
  `two_transport_shared_instance_options.rs` and the daemon's
  `bootstrap_interface_startup_parts::shared_instance_attach_options_tests`.
- `LocalUnixClient` inspection getters `addr`, `mtu_value`,
  `forced_bitrate_bps`, `reconnect_wait`, `reconnect_events_enabled` and
  `disconnect_events_enabled` (`iface/local.rs`). Pinned by the
  `iface/local.rs` test module.
- `RejectReason` implements `Display` (`resource/outcome.rs`);
  `PeerCancelled` renders as `the peer cancelled the resource`. The
  `RequestError::Receive` rustdoc (`destination/request/receipt.rs`) points
  at the crate README divergence register, which gains the row: a response
  Resource that fails in transfer fails the receipt here in every status,
  where Python routes it through `request_timed_out` (`RNS/Link.py:914-918`),
  whose guard (`:1398`) fails only a receipt still `DELIVERED` and leaves
  one a progress callback already moved to `RECEIVING` (`:1420`). Pinned by the
  `to_string` assertion in `tests/outbound_outcome_api.rs`.

### Changed

- The crate version is `0.16.0`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`). The bump is a minor one
  under the README policy: `### Breaking` above lists the loopback-only
  shared-instance default, the removed `RejectReason` variants and the
  removed `transport::test_bridge` module, each with its migration;
  `cargo semver-checks` against `v0.15.1` reports exactly four major
  findings, all from the two removals (the loopback default is a behaviour
  change the tool cannot see). The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`, and the frozen-section rule by
  `fork_publish_contract_parts/release_frozen_sections_probe.rs`: every
  `## <version>` section of this CHANGELOG and of the patch-set ledger that
  existed at the newest reachable fork tag reads byte for byte as it did
  there, in order and contiguous, and the README patch-list block of that
  release keeps its bullets;
  `fork_publish_contract_parts/release_frozen_sections_probe2.rs` states on
  synthetic ledgers where those section and block slicers start and stop,
  and ties the newest release section of both ledgers to the crate manifest
  version.
- While attached to a shared instance, the duplicate filter
  (`transport/inbound_processing.rs`) is skipped only for packets arriving
  on the interface flagged as the shared instance, or on every interface
  when none is flagged, instead of on every interface unconditionally;
  `InterfaceManager::has_shared_instance_interface`
  (`iface_parts/interfacemanager_management.rs`) is the new query. Python
  skips the filter process-wide (`RNS/Transport.py:1618-1627`, before the
  interface is known at `:1795-1799`) but a Python client brings up no other
  interface while attached (`RNS/Reticulum.py:745`). Pinned by
  `transport/inbound_processing_tests.rs` (the shared-instance interface
  accepts a repeat and inserts nothing, the other interfaces still filter,
  and the shared-instance interface does not consult a cache entry an
  ordinary interface inserted).
- `Link::teardown` sends the LINKCLOSE packet for a link in `Handshake` too,
  not only `Active` and `Stale` (`destination/link_parts/module_prelude.rs`,
  `can_send_teardown`), as Python does for every status but `PENDING`
  (`RNS/Link.py:668`); the shared-instance drop flush would inherit it; no
  `in_links`/`out_links` entry is observable in `Handshake` because the
  responder proves (which makes it `Active`) before insertion
  (`transport/path.rs:372` vs `:383`). Building that LINKCLOSE
  (`link_sections/remove_channel_handler.rs`,
  `packet_with_context`) no longer warns `can't create data packet for
  closed link` for a `Handshake` or `Stale` link: the guard is the new
  `can_build_packet`, which admits a LINKCLOSE from any status past
  `Pending` and anything else only while `Active`. Pinned by
  `link_status_predicates_make_lifecycl_sections/teardown_sends_link_close_for_handshake_link_tests.rs`,
  `link_status_predicates_make_lifecycl_sections/core_tests.rs` and
  `two_transport_shared_instance_probe16.rs` (a `Handshake` teardown builds
  its LINKCLOSE with no closed-link packet warning; a data packet from
  `Handshake` still warns).
- The attach debug line
  (`links_parts/transport_sections/shared_instance.rs`) names the endpoint
  kind as `kind=<tcp|unix>` where it used `endpoint=`, the key the attach's
  warn lines use for the address:
  `attached shared instance iface=<hash> kind=<kind> reconnect_wait=<wait>`.
  Pinned by `two_transport_shared_instance_probe5.rs` and
  `two_transport_shared_instance_probe6.rs`.
- The `SharedInstanceOptions` MTU, forced bitrate and interface mode
  (`transport/shared_instance.rs`) reach the spawned client and its
  iface-manager registration, and `with_reconnect_wait` clamps the wait to
  at least 1 ms at origin as the clients already did. Pinned by
  `two_transport_shared_instance_options.rs`,
  `two_transport_shared_instance_probe10.rs` and
  `two_transport_shared_instance_probe17.rs` with its unix twin
  `two_transport_shared_instance_probe17_unix.rs` (the forced bitrate paces
  the first frame on a fresh stream over the TCP and the unix arm).
- The shared-instance re-announce select
  (`links_parts/transport_sections/shared_instance_reconnect.rs`) is
  `biased` towards cancel, as the registration announce already was, so a
  stop that lands with the delay is served first. Exercised by the six-restart
  storm in `two_transport_shared_instance_storm.rs`, whose client stop lands
  inside the last re-announce delay and completes inside the stop timeout.
- Test-only: the lib test logger in
  `two_transport_loopback_requests_isolation.rs` admits the resource target
  and keeps its dropped-outcome-receiver lines;
  `two_transport_loopback_resources_outcome_probe.rs` pins that a verdict
  whose receiver was dropped is recorded once at debug with the resource
  hash, the link and the verdict; and `two_transport_shared_instance_tasks.rs`
  pins that a shared-instance task aborted through its own handle is
  reported once at warn by `stop`, naming the cancellation, with the set
  drained.
- Test-only: the storm fixture in `two_transport_shared_instance_storm.rs`
  counts a cycle on the drop summary's `reverse route(s) cleared` tail, so
  a per-link close-packet line, which shares the `disconnected,` prefix,
  cannot count as one, and its header says the fixture sits below the drop
  regime by construction (each restart waits for the re-accept, so the two
  `mpsc::channel(8)` queues never hold more than two events; the loss-free
  claim is ordering and service, not back-pressure); and
  `two_transport_shared_instance_options.rs` gains
  the `#[cfg(unix)]` twin of the mode-and-MTU pin, an attach over a
  filesystem socket whose mode and MTU reach the iface manager as the TCP
  arm's do.
- Test-only: `tests/outbound_outcome_api.rs` describes the plain senders'
  argument lists as the ones from before this release instead of by a label
  from the fork's own planning, and
  `python_channel_interop_parts/multi_segment_python_interop.rs` reuses the
  harness's `digest_hex` instead of carrying a second copy of it.
- Release tooling, no library behaviour change: the fork's release checks
  are committed under `tools/scripts/` (`patchset-ledger-check.sh`,
  `workspace-clippy-classify.sh`, `old-name-tracked-scan.sh`,
  `semver-major-findings-check.sh`) and named by the README rebase recipe
  and the release runbook; pull-request CI runs every test target of this
  crate (every `tests/*.rs` target and the lib unit tests,
  `cargo test -p coyote-rns-transport --tests`) and the
  ledger check from a full-history checkout, mirrored into the dispatch
  workflow; `cargo xtask package-daemon-bundle` accepts a checkout at a
  `coyote-rns-transport-v*` tag whose version equals this crate's manifest
  version (its unit tests live in `xtask`, outside this changelog's cite
  roots). Pinned by `crates/apps/reticulumd/tests/fork_publish_contract.rs`
  (`pull_request_ci_runs_every_external_rns_transport_test_target`,
  `ci_full_contracts_job_runs_every_contract_step_ci_runs`) and
  `fork_publish_contract_parts/ledger_contract.rs`
  (`fork_release_scripts_are_committed_and_named_by_the_runbooks`); the
  scripts' usage errors, the zero-argument ledger run and the scan script's
  needles and filters are pinned by
  `fork_publish_contract_parts/release_tooling_probe.rs`, the ledger
  check's base selection, per-section citing and the scan's tracked-only
  hits by `fork_publish_contract_parts/release_tooling_probe2.rs`, the
  agreement between the ledger script's zero-argument precondition and the
  clone probes' skip predicate by
  `fork_publish_contract_parts/release_tooling_probe3.rs`, the release
  scripts' refusals (a previous version with no ledger heading, a scan over
  an empty index, a non-numeric semver count) by
  `fork_publish_contract_parts/release_tooling_probe4.rs`, the semver
  script's verdict (the major count matched as a whole number, the
  zero-expected form following the `cargo semver-checks` exit status) and
  the rule that every probe commit goes through the identity-bearing clone
  by `fork_publish_contract_parts/release_tooling_probe5.rs`, and the ledger
  helpers themselves on synthetic fixtures by
  `fork_publish_contract_parts/ledger_contract_fixtures.rs`; the clone
  probes set a clone-local git identity and ignore one exported by the
  host, so they run the same on a host without one.
- Release tooling, no library behaviour change: the ledger check's per-commit
  cite test is a bash substring match instead of a `printf | grep -q` pipe,
  which under `pipefail` read a SIGPIPE on a section longer than the pipe
  buffer as an uncited commit, and `semver-major-findings-check.sh` tests
  each expected lint the same way, where its verdict read through a
  `printf | grep -q` pipe before; the README-row pin in
  `fork_publish_contract_parts/lint_discipline_probe10.rs` names the
  shared-instance hardening patch too.
- Release tooling, no library behaviour change:
  `semver-major-findings-check.sh` runs `cargo semver-checks` under its own
  `<CARGO_TARGET_DIR or target>/semver-findings-check` target dir. Both
  placeholder builds wrote their rustdoc JSON to the workspace `target/doc`
  the rustdoc gate also uses, where a fresh `cargo doc` let one side parse
  the other side's JSON and report a false "no semver update required";
  the runbook's patch form then passed on a changed API. Pinned by
  `fork_publish_contract_parts/release_tooling_probe6.rs` with a recording
  `cargo` stub, with and without an operator-set `CARGO_TARGET_DIR`.
- Ledger contracts, test-only: every patch-header hash in
  `docs/fork/PATCHSET.md` must be named by its section's legend, the
  all-legend-hash and header-to-legend checks run over `## Unreleased` and
  every released section from 0.15.1 up, the per-bullet cite check of this
  file runs over every released section from 0.15.1 up (earlier sections
  keep their published text), patch ids take one or two digits, the
  Python-in-the-loop trap names its rule when it fires, and the
  old-package-name scan reads `git ls-files` instead of walking
  git-excluded local state (`crates/apps/reticulumd/tests/fork_publish_contract.rs`,
  `fork_publish_contract_parts/ledger_contract.rs`).
- No library behaviour change, guard discipline in the transport layer:
  `send_announce` builds its announce under a scoped destination guard and
  hands it to `send_packet`, the shape `try_send_announce` already had, so
  the destination guard no longer spans the handler lock
  (`transport/core.rs`); `outbound` reads the broadcast flag under a scoped
  guard and sends through `send_broadcast`; the path-table exporters
  snapshot each interface's mode, hash and display name before taking the
  handler guard (`transport/reticulum_path_store.rs`,
  `links_parts/transport_sections/path_table.rs`); `NextHopMetrics` lives
  in `transport/next_hop_metrics.rs` and is re-exported at its old path;
  `send_resource_from_reader_observed` scopes its first handler guard in a
  block (`links_parts/transport_sections/resource_reader.rs`);
  the handler lock discipline (the guard spans one job; lock order handler,
  then `packet_cache`; handler, then `iface_manager`, then the interface
  tx channel; handler, then a link; handler, then a destination) is
  documented on `TransportHandler` (`transport/mod.rs`), and every
  transport fn whose handler guard crosses an await carries the
  `clippy::await_holding_invalid_type` allowance, the `Transport::send_*`
  wrappers and the job fns alike, in place of the two formerly sanctioned
  transmit seams; the rustdoc's `# Lock discipline` heading also lists
  the `iface_manager`-before-link nest in `send`'s announce arm and the
  link-before-destination nest in the resource request size check, and
  `ExportedIface` documents the snapshot window between the
  `iface_manager` guard and the handler guard
  (`transport/reticulum_path_store.rs`). Pinned by
  `tests_parts/two_transport_loopback_lifecycle.rs` (a buildable announce
  still reaches the wire through `send_announce`).
- Guard discipline in the interface drivers, behaviour-neutral except for
  the two clauses that say otherwise (a pipe or serial transmit-task
  panic ending the interface and the weave handle after stop) and the
  pump fixes listed under Fixed:
  each driver owns the `InterfaceTxReceiver` it gets from
  `InterfaceChannel::split` and lends it into its per-connection code
  instead of guarding a shared one across the whole select loop
  (`iface/tcp_client.rs`, `iface/tcp_server.rs`, `iface/local.rs`,
  `iface/udp.rs`, `iface/pipe.rs`, `iface/serial_parts/run_serial_stream.rs`,
  `iface/weave.rs`, `iface/rnode_multi.rs`, `iface/i2p.rs`,
  `iface/kiss_parts/kisstcpclientinterface.rs`,
  `iface/lora_parts/lorainterface.rs`); the pipe and serial transmit
  loops stay spawned tasks that carry the receiver in and hand it back
  through their join handle (`iface/pipe_parts/stream.rs`,
  `iface/serial_parts/run_serial_stream.rs`), the shape the tcp server
  and local server drain tasks share; a panic inside one is
  logged and recorded as before (the pipe `transmit_task_failed` status,
  the serial `transmit task failed` last error; the serial arm's
  `tx_errors` bump is new) but,
  the receiver having died with the task, now ends the interface instead
  of respawning it without a transmit side (the pump ordering itself is
  a fix, listed under Fixed);
  once a weave driver has stopped, `WeaveManagementHandle::try_set_remote_display`
  reports the closed queue at once where it used to buffer up to the
  channel capacity before failing with `Full` (`iface/weave.rs`, pinned by
  `iface/weave_management_handle_tests.rs`);
  weave and rnode_multi management frames arrive through
  `recv_optional_management_frame` (`iface_types.rs`) and the kiss loop
  reads its own through the private `recv_optional_leased`
  (`iface/kiss_parts/kisstcpclientinterface.rs`) since the per-receive
  restore, and a second take of a weave, rnode_multi or LoRa
  management receiver logs a warning naming the interface instead of
  running silently without management frames; the auto-interface
  listener supervisors take the retired listener under their guard and
  stop, prune and join it after the guard is gone
  (`iface/auto_runtime_parts/autoruntimeplan_sections/send_due_multicast_peer_announces_wi.rs`,
  `iface/auto_runtime_parts/autoruntimeplan_sections/runtime_json.rs`),
  and the peer-data receive loop keeps taking `state` and then `dedupe`
  in sequence under a fn-level allowance that names the documented order
  (one receive loop per adopted NIC shares both mutexes; `dedupe` has no
  other locker, so state-then-dedupe is a total order, and the `dedupe`
  field rustdoc states it)
  (`iface/auto_runtime_parts/autoruntimeplan_sections/spawn_peer_data_receive_loop.rs`,
  `iface/auto_runtime_parts/module_prelude.rs`);
  `run_kiss_stream_with_ifac` keeps its shared-receiver signature for
  callers outside this crate and locks each shared receiver per receive
  (the tx receiver was locked per pass before the owned-receiver change,
  the management receiver per receive), so a co-consumer queued on the
  mutex is served between
  passes; drivers in this crate call `run_kiss_stream_owned`, and both
  now feed one loop over a private `ReceiverLease`
  (`iface/kiss_parts/kisstcpclientinterface.rs`; the idle hold and its
  release on stop are observed by `iface/kiss_parts/ifac_runtime_tests.rs`
  and the per-receive span, including a queued locker served across a
  transmit pass, by `iface/kiss_parts/shared_receiver_lease_probe_tests.rs`:
  a co-consumer holding the tx lock parks neither inbound decoding nor
  cancellation, a co-consumer that takes the lock after a pass consumes
  the next queued packet itself and the stream resumes once it releases,
  and a frame fed through the shared management receiver reaches the
  wire byte-exact while a locker queued on it is served);
  `MeshtasticInterfaceHandle::recv_transmit` keeps its shared
  receiver (`iface/meshtastic_parts/interface.rs`). Pinned by
  `tcp_client/tests/tx_queue_survives_reconnect.rs`,
  `kiss_parts/tx_queue_survives_reconnect_tests.rs` and
  `local/tests/tx_queue_survives_reconnect.rs` (a packet queued while the
  driver is between connections is delivered after the reconnect) and by
  `serial_stream_returns_receiver_with_queued_message` in
  `iface/serial_parts/run_serial_stream.rs` (the serial stream hands the
  caller's receiver back with the message queued behind a failed write),
  the transmit-loop and reader panic pins in
  `iface/pipe_tests_parts/transmit_panic.rs` and
  `serial_stream_reports_a_lost_receiver_after_transmit_loop_panic` and its
  reader twin in `iface/serial_parts/run_serial_stream.rs`, and the
  transmit-join pins in `iface/pipe_tests_parts/transmit_join_probe.rs`
  and `iface/serial_parts/transmit_join_probe_tests.rs` (the transmit loop
  is joined, never aborted, so an in-flight write completes and the
  receiver comes back; the writer ending on a write error and the parked
  reader being collected is pinned on the pipe side only), and by
  `tests_sections/peer_data_receive_loop_progress.rs` (four receive loops
  sharing one `state`/`dedupe` pair keep making progress under concurrent
  load on a multi-thread runtime) and
  `tests_sections/peer_data_receive_loop_progress_probe.rs` (thirty bursts
  on eight sockets under CPU pressure each drain within two seconds and
  their loops shut down; a stalled burst reports whether either mutex is
  still held).
- Lint tables, no library behaviour change: `clippy::await_holding_invalid_type`
  runs at its default level under the workspace clippy invocation; no
  lint table in the workspace mentions it any more, every test or example
  root that holds a guard across an await carries one module-level
  allowance (`src/transport/tests.rs`,
  `crates/apps/reticulumd/tests/python_channel_interop.rs` and the other
  test roots; the example target `examples/tcp_connection_memory.rs`
  carries the same root allowance), and each production fn of
  `reticulumd`, `meshchat-api` and
  `lxmf-sdk` that the live lint reports carries a fn-level allowance
  whose comment names the guard, the await it spans and whether the site
  is to be scoped away or kept by design (thirteen fns; the preferred-node read
  in `meshchat-api` is a scoped read instead);
  `tools/scripts/workspace-clippy-classify.sh` refuses any tracked
  manifest that mentions the lint and still passes only when no
  diagnostic of the lint fires; the Linux-only `iface/pipe_tests.rs` root
  carries the test-root allowance too, so the ubuntu run of the invocation
  is as clean as the macOS one; two more release checks are scripts under
  `tools/scripts/`: `cross-target-clippy-classify.sh` lints the workspace
  minus the two crates that pull `libdbus` for `x86_64-unknown-linux-gnu`
  with `zig cc` as the C cross-compiler, and `python-interop-classify.sh`
  runs the Python-in-the-loop batch and passes only when every failure is
  a named macOS environment red (and only on a `FAIL` or `TIMEOUT` status;
  a crash in a listed test is never tolerated) or the reference-pin test
  while the reference checkout is off its pin; the workspace classify
  script tolerates, on macOS only, the `dead_code` of the interop test
  target whose linux-only cases are cfg'd out there, and
  `python-interop-classify.sh` lists after its verdict the tolerated names
  that did not run. Pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe.rs`,
  `fork_publish_contract_parts/lint_discipline_probe2.rs`,
  `fork_publish_contract_parts/lint_discipline_probe3.rs`,
  `fork_publish_contract_parts/lint_discipline_probe4.rs`,
  `fork_publish_contract_parts/lint_discipline_probe5.rs`,
  `fork_publish_contract_parts/lint_discipline_probe6.rs`,
  `fork_publish_contract_parts/lint_discipline_probe7.rs` (every
  production allowance reason names a guard, the await it spans and a
  concrete site; the kiss wrapper carries no allowance and the lease
  `recv` carries the only one under `kiss_parts/`),
  `fork_publish_contract_parts/lint_discipline_probe8.rs` (one
  lock-order-nest allowance, on the peer-data loop, with the order on the
  `dedupe` field; no join over lock futures in the auto runtime;
  `link_table_cleanup` carries no stale `dead_code` allow),
  `fork_publish_contract_parts/lint_discipline_probe9.rs` (the progress
  pin and its repeated-burst twin keep their deadlock-visible shape and the
  twin's depth cap; the
  supervisor's `dedupe` field points at the lock-order doc; no production
  source in any crate joins lock futures; every census sentence the ledger
  states adds up, and the one an Unreleased section states equals the
  census the tree carries) and
  `fork_publish_contract_parts/lint_discipline_probe10.rs` (the ledger and
  changelog prose on the sequential lock order, read from the thirty-ninth
  narrative itself; the README row's attribution; the probe9 parentheticals
  of both 0.16.0 sections state the split census pin; both 0.16.0 sections
  cite the frozen-sections probe; the forty-sixth guard-discipline
  narrative carries no pre-split census wording).
- No library change: reticulumd's shared-instance client posture (a
  `LocalInterface` whose socket or port is already held, a
  `LocalClientInterface`, and the synthetic sidecar's attach) now goes
  through `Transport::attach_shared_instance`
  (`links_parts/transport_sections/shared_instance.rs`, options in
  `transport/shared_instance.rs`) from the daemon's
  `bootstrap_interface_startup_parts::shared_instance_attach`, instead of
  spawning the unix or TCP client itself and setting the connected posture
  by hand, so the daemon gains the attach's drop flush and reconnect
  re-announce. Consequences for the daemon: its unix and TCP
  shared-instance clients wait the library default 8 s after a drop
  (`RNS/Interfaces/LocalInterface.py:54`) instead of the clients' own 5 s;
  one shared instance per process, as Python holds one
  `LocalClientInterface` (`RNS/Reticulum.py:422-441`), so a second
  client-posture entry is a recorded startup failure naming the one already
  attached (`iface=<hash>`); a configured non-loopback shared-instance host
  is refused by the daemon's own config (`host must be loopback for local`,
  `config_parts::interfaceconfig_sections::enabled`) before any attach, so
  the library's refusal is defence in depth behind it (the daemon does not
  set `allow_remote_endpoint`); the per-interface `fixed_mtu`,
  `force_shared_instance_bitrate` and mode reach the client through the
  `SharedInstanceOptions` builders, assembled by `shared_instance_options_for`
  in `bootstrap_interface_startup_parts::shared_instance_attach`;
  `prefer_ipv6` is honoured by the daemon's address pick
  (`bootstrap_interface_startup_parts::shared_instance_attach`: IPv6
  loopback first, then any IPv6, then the IPv4 order; the default is IPv4
  loopback first, as Python's `LocalClientInterface` connects to
  `127.0.0.1` only, `RNS/Interfaces/LocalInterface.py:109`), advertised in
  the reference TOML's `local` and `local_client` blocks
  (`examples/interfaces-reference.toml`) and echoed in settings JSON for
  those kinds (`config_parts::interfaceconfig_sections::enabled`); under
  `--strict-interface-startup` the preflight dials the picked address, not
  the host string, so a shared instance listening on the other loopback
  family is a recorded startup failure naming that address instead of a
  pass followed by an attach that never connects
  (`bootstrap_interface_startup_parts::module_prelude`); while
  `connect_timeout` and `max_reconnect_tries`, which the shared-instance
  client has no setting for, are warned about at startup
  (`[daemon] <posture> name=<label> ignores <key>`), dropped from the
  reference TOML's `local` and `local_client` blocks
  (`examples/interfaces-reference.toml`) and no longer echoed in settings
  JSON for those kinds (`config_parts::interfaceconfig_sections::enabled`),
  though the config still parses them and still rejects
  `connect_timeout = 0`; the dead `local | local_client` branch of the
  daemon's `build_tcp_client_adapter` is gone; and the daemon's own
  stream-reconnect tunnel synthesizer now serves only its `tcp_client` and
  `backbone_client` interfaces. Pinned by the daemon's
  `bootstrap_interface_startup_parts::shared_instance_attach_tests` (the
  attached record's interface fills the transport's slot and sets the
  connected posture for the TCP, `LocalClientInterface` TCP and unix arms;
  two client entries leave one attached record and one failure; a
  client-posture entry naming a remote host is refused by the config before
  any attach, and `::1` attaches without the opt-in; `localhost` resolves to
  the IPv4 loopback address when the name resolves to both families
  (`local_client_localhost_host_resolves_to_the_ipv4_loopback_address`) and
  a listener on `127.0.0.1` alone sees its accept
  (`local_client_localhost_host_connects_to_the_ipv4_loopback_listener`);
  the pick with `prefer_ipv6`; the ignored-key list names the timeout and
  retry knobs only; the entry's mode and MTU reach the attached interface
  (`local_client_attach_registers_the_mode_and_mtu_from_the_entry`)),
  `bootstrap_interface_startup_parts::shared_instance_attach_probe_tests`
  (`prefer_ipv6` reaches the dial, observed as the accept on a `[::1]`-only
  listener; one warning per ignored key; the forced bitrate paces the first
  frame on the new stream; strict startup passes iff the picked family
  listens),
  `bootstrap_interface_startup_parts::shared_instance_attach_probe2_tests`
  (the default pick rejects an IPv6-only listener for `localhost`; an
  IP-literal host passes strict startup and attaches; the lenient path never
  preflights; the `[::1]` pick fed straight into the attach is dialled,
  without a resolver, so the pin cannot skip where `localhost` has no AAAA
  record),
  `bootstrap_interface_startup_parts::shared_instance_attach_options_tests`
  (the options an entry asks for; the single-family pick arms) and
  `crates/apps/reticulumd/tests/config_parts/shared_instance_client_knobs.rs`
  (parse, echo including `prefer_ipv6`, zero-timeout refusal, reference
  TOML text).
- No library behaviour change: the shared-instance reconnect consumer
  (`links_parts/transport_sections/shared_instance_reconnect.rs`) stays the
  plain biased loop and its rustdoc now carries the proof that a disconnect
  event can never be lost while its reconnect lands (two `mpsc::channel(8)`
  queues, disconnect emitted before reconnect each cycle, every queued
  disconnect served before any reconnect, so the reconnect queue fills
  first); the realistic storm loss is a reconnect, healed by the next
  reconnect that lands; a per-cycle sequence number is deferred because it
  would change the `Sender<AddressHash>` payload. Pinned by
  `two_transport_shared_instance_probe16.rs` (a reconnect served without
  its disconnect re-synthesizes the tunnel and keeps the tables; the storm
  tests stay green under the reverted rule, so this is the discriminating
  pin) and the six-restart storm in `two_transport_shared_instance_storm.rs`,
  which pins the ordering and loss-free service at restart rate.
- No library change: `tests/breaking_changes_compile_fail.rs` gains
  `v0_16_0_breaking_migrations_compile_and_the_shapes_they_replace_do_not`,
  which compiles the migrated consumer the `## 0.16.0` `### Breaking`
  bullets describe and checks that the removed `RejectReason` variants, the
  `transport::test_bridge` import and an `RnsError` match without a wildcard
  fail with the promised diagnostics.
- No library behaviour change: the rustdoc on
  `Transport::send_prepared_packet_broadcast_with_trace` (`transport/core.rs`)
  states its contract: a send for already-prepared packets that
  goes straight to the interface manager and records nothing in the packet
  cache or the link tables, whatever the destination type, so the
  transport's own proof, request and duplicate tracking never applies to a
  packet sent through it; it exists for prepared packets whose proofs the
  caller matches by the hash in the returned trace. Pinned by
  `tests_parts/prepared_broadcast_link_contract.rs` (a link Data packet sent
  both ways over a loopback pair leaves its hash in the packet cache only
  through the link send path; a `DestinationType::Single` packet built the
  way the opportunistic sender builds it leaves no entry either).
- No library behaviour change: `transport/wire_receipt.rs` resolves the link
  of a proof through `resource_wire::link_by_id` instead of its own copy of
  the keyed-lookup-then-scan, and that helper (`transport/resource_wire.rs`)
  drops its `out_links.get(link_id)` step, which never hit because
  `out_links` is keyed by destination hash; the id scan is the
  initiator-side path.
- No library behaviour change: four blocks move into new `include!`'d part
  files so their parents stay under the module size cap, token-identical to
  the bodies they replace (the hoisted files are rustfmt-canonical, so the
  one type alias in the fourth re-joins onto a single line; a newly created
  `include!`'d file may be rustfmt-canonical where its parent was not):
  the `Transport` struct into `transport/mod_parts/transport.rs`,
  `TransportHandler::gc_unicast_ifaces` into
  `transport/handler_parts/unicast_gc.rs`, `Transport::stop_interface` into
  `transport/core_parts/stop_interface.rs` and the collision-free hash
  selection into `resource/sender_parts/collision_free_hash.rs`.
- No library behaviour change: ten `#[allow(dead_code)]` that suppressed
  nothing are gone (`request_path` in `transport/handler.rs`, which the link
  maintenance jobs call; `remove_listener` and `shutdown_all` on both auto
  listener supervisors and `restart_link_local_listener` on the peer-data
  one in
  `iface/auto_runtime_parts/autoruntimeplan_sections/send_due_multicast_peer_announces_wi.rs`,
  all public; the four on the live link-check, link-cleanup, link-repeat
  and keep-alive-request constants in `transport/mod.rs`), the
  response-limit locals in `link_sections/new.rs` and
  `link_sections/response_packet.rs` are named `receiving_record_hashes`
  (the record hashes owed a cancel, not refusals), and
  `Transport::handle_inbound_for_test` (`transport/core.rs`)
  is documented as the test seam it is: the receipt-validation half of
  inbound processing only, bypassing dedup, routing and link handling, and
  as public API whose narrowing would be a breaking change.
- No library behaviour change: the link-scope tests move from
  `resource/tests_timeouts_lifecycle.rs` into `resource/tests_link_scope.rs`
  and the two rns-tools announce sites in `rngit_parts/network.rs` and
  `independent_interop_node/node.rs` fold into fewer lines, so every module
  this release touched stays within the size cap.
- No library change: reticulumd's `parse_control_request_payload`
  (`inbound_control_parts::module_core`) decodes control requests through
  `RequestFrame::decode` (`destination/request/frame.rs`), which bounds
  depth and lengths before allocating, refuses trailing bytes and reserved
  markers and enforces the `[f64, bin16, data]` shape, instead of reading
  the payload with `rmp_serde` and hand-checking the array, which accepted
  trailing bytes and did not bound nesting depth; the decoder refuses a
  non-f64 `requested_at`, so the daemon's control-request fixture
  (`inbound_control_parts::test_validated_peer_links_sections::core_tests`)
  sends `0.0` instead of Nil, matching Python's `time.time()`, and pins the
  trailing-byte and reserved-marker refusals.
- No library change: the fire-and-forget `Transport::send_announce` calls
  in the apps (19 calls at 18 sites across nine files, two rngit calls folded
  into one loop), move to `try_send_announce`
  (`transport/core.rs`, itself unchanged), so a failed announce build is
  reported with the role that asked for it instead of the library's
  context-free warn: reticulumd's
  `announce_worker` (discovery announce, named by interface),
  `bridge_announce` (delivery, propagation, control and probe announces),
  `bridge_service_identity`, `bootstrap_parts::module_core` and
  `bootstrap_parts::configure_startup_rpc_token_auth` warn (the scheduler
  the last two share, `spawn_destination_announce_scheduler`, names its
  role, `propagation` or `control`, in that warn); rns-tools'
  `rncp_parts/network.rs` and `rngit_parts/network.rs` print under the
  tool's silent flag, `rnsh_parts/network.rs` warns and the
  `independent_interop_node/node.rs` announce RPC returns the build error.
  Pinned by `fork_publish_contract_parts/lint_discipline_probe12.rs`: no
  production source under `crates/apps/` calls the bare `send_announce`,
  the test helper `tests/support/python_channel_events.rs` being the one
  sanctioned call (the test-path skip already covers it, so the probe pins
  its name without exempting it).
- No library change: the rns-tools independent interop node's `links`
  snapshot (`independent_interop_node/events.rs`) merges each link event
  into the first-seen entry instead of replacing it, so a data event no
  longer erases the activated record for the same link: the identity fields
  stay, `state` moves, a `states` history keeps the last 16 event names, and
  an `is_path_response` field reports the flag of the announce most recently
  seen for the link's destination when the link's first event creates the
  entry (`SharedState::announce_path_response` in
  `independent_interop_node/model.rs`, written by the announce collector
  under a short guard and read by the link collector before it takes the
  links lock), null when no announce for the destination had been seen.
  Pinned by
  the merge tests in `independent_interop_node/events.rs` (first-seen
  identity, the `states` history, `true`, `false` and the never-announced
  null) and its announce-flag test (two links read their own destination's
  announce, a never-announced destination reads null).
- Test-only: a Python-in-the-loop cell in which a Rust client identifies on
  a link and a Python request handler registered with `ALLOW_LIST` answers
  only the identified peer
  (`python_channel_interop_parts/rust_identify_python_allow_list.rs`: a
  request before identifying gets no reply, the same link gets one after;
  `register_request_handler` stores the list by reference,
  `RNS/Destination.py:397`, `Link.handle_request` consults it at
  `RNS/Link.py:820-822` and the refused request falls to the `else` branch
  at `:853-855`, which only logs at DEBUG);
  the endpoint `tests/support/python_channel_endpoint.py` gains the opt-in
  `--allow-identified` flag that registers the handler over a list filled
  from the remote-identified callback.
- Test-only pins: `ResourceSender::confirm_advertised` keeps the serve-time
  timestamps once a part was served and clamps the awaiting-proof retry
  budget (`resource/tests_confirm_advertised.rs`); the rejecting side of an
  oversize request Resource publishes no resource event for the rejected
  hash (`tests_parts/two_transport_loopback_resources_reject.rs`, helper in
  `tests_parts/two_transport_loopback_resources.rs`); `ResourceReceiver`
  refuses an advertised `data_size` above 64 MiB on its own
  (`resource/tests_advert_limits.rs`); the `AddressHash` and `Identity` hex
  parsers refuse plus-prefixed pairs (`hash.rs`, `identity/tests.rs`); and
  the connect-cancel pins named under `### Fixed`.
- Test-only: the publish contract gains
  `fork_publish_contract_parts/lint_discipline_probe11.rs`, the
  free-function spelling of the two-guard rule (no production source hands
  lock futures to `futures::future::join`, `join3`, `join_all` or their
  `try_` twins; its header says the combinators poll in declaration order
  where only the macro rotates, and a definition is one with `fn ` ahead of
  the match), and the three auto-interface tests in
  `iface/auto_runtime_parts/tests_sections/peer_route_table_probe.rs` and
  `iface/auto_runtime_parts/tests_sections/auto_peer_route_origination.rs`
  that spawned a peer data tx loop and dropped its shutdown sender now shut
  the loop down and join it under a one second timeout.
- Test-only, weaker twins consolidated: the `remove_interface` and
  `stop_interface` slot tests share one body in
  `tests_parts/two_transport_shared_instance_probe4.rs`, selected by
  `SharedInstanceRemoval` and called from
  `two_transport_shared_instance_probe2.rs`; the single-receipt test of
  `two_transport_loopback_requests_resource_form_sizes_cancel.rs` is gone,
  its two-receipt twin in the sizes-cancel probe being a strict superset;
  the prove-all interop test in
  `python_channel_interop_parts/rust_to_python_request_receipt.rs` is gone
  in favour of the late-reply twin in `python_request_late_reply.rs`, whose
  proof wait moves into `await_python_proof_of`; probe3 and probe4 share the
  stop-versus-attach scaffold `shared_instance_attach_inside_a_stop`
  (`two_transport_shared_instance_probe3.rs`); `stall_transport_for` in
  `two_transport_loopback_resources_retries.rs` is re-expressed on
  `stall_transport_until_released` with a timed release and `stall_handler`
  is gone; and `rust_to_python_raw_resource_roundtri.rs` folds its two
  inline sha2 report checks into `assert_python_response_report`.
- Test-only: the four exact status-order fixtures in
  `tests_parts/two_transport_loopback_requests_receipt_orders.rs` gate the
  responder on `observe_statuses_releasing_at` (the resource-form requests
  release once the subscriber has read `Delivered`, the packet-form ones
  once it has read `Sent`) instead of sleeping a 300 ms `HANDLER_DELAY`,
  which `two_transport_loopback_requests_receipt.rs` drops.
- Test-only, fixtures deduplicated: `await_outbound_terminal` moves from
  `tests_parts/two_transport_loopback_requests_resource_form_probe.rs` into
  `tests_parts/two_transport_loopback_resources.rs` and replaces the inline
  matcher at the five sender-terminal sites that spelled it (one in that
  fixture, one in `two_transport_loopback_resources_directions.rs`, two in
  `two_transport_loopback_resources_reject.rs` and one in
  `two_transport_loopback_resources_outcome.rs`);
  `loopback_link_pair_with_request_limit` takes an `Option<usize>` in the
  directions fixture with `loopback_link_pair` as its thin wrapper, deleting
  the reject copy; and `shared_instance_client_with_options` in
  `tests_parts/two_transport_shared_instance.rs` serves
  `two_transport_shared_instance_probe2.rs` and
  `two_transport_shared_instance_reconnect.rs`.
- Test-only: the six tests unrelated to
  `tests_parts/held_udp_announce_preserves_peer_sou.rs` (send outcome,
  duplicate filter and resource-request responses) move, bodies verbatim
  and with the advertisement helper include they use, into
  `tests_parts/send_packet_outcome_and_resource_request_responses.rs`.
- Test-only: rustfmt over the 37 `include!`'d fixtures under
  `transport/tests_parts/` (`tests_parts/module_prelude.rs` among them; the
  38th was split first) that
  failed `rustfmt --check`; the diff is line joins and splits plus five
  single-expression closure bodies losing their braces, with the token
  stream otherwise identical.
- Test-only: the shared test logger in
  `tests_parts/two_transport_loopback_requests_isolation.rs` keeps the
  rejected-advertisement warns and filters them by link id, for the warn
  cadence fixture `tests_parts/resource_advert_reject_warn_cadence.rs`; and the
  header of `tests_parts/request_dispatch_closed_link.rs` says what the
  pre-gate path did (the response went out encrypted under the all-zero
  session key) where it claimed the build failed at encryption.
- Test-only, oracles hardened: both tests in
  `iface/tcp_client/tests/connect_cancel.rs` deny
  `clippy::await_holding_invalid_type` and assert the runtime status reads
  `connecting` before the cancel, so they prove an in-flight connect was
  interrupted; the shared test logger in
  `tests_parts/two_transport_loopback_requests_isolation.rs` records the
  `is gone` drop beside `closed before transmit`, since a maintenance tick
  can sweep the closed link before the handler of
  `tests_parts/request_dispatch_closed_link.rs` answers; and the header of
  `tests_parts/two_transport_loopback_requests_resource_form_sizes_probe12.rs`
  states the cancel contract where it described the superseded one.
- No library behaviour change: `send_resource_retry` (`transport/jobs.rs`)
  carries one comment saying `queued_ifaces` counts paced announces and
  stays zero for a Direct retry.
- Test-only, fixtures folded: `assert_transfer_completes` moves from
  `tests_parts/two_transport_loopback_resources_directions.rs` into
  `tests_parts/two_transport_loopback_resources.rs` and takes an
  `Option<u32>` segment count (`None` for a single-segment transfer, which
  emits no `SegmentComplete`); `assert_small_transfer_completes` is gone,
  its callers in `tests_parts/two_transport_loopback_resources_retries.rs`
  and `tests_parts/two_transport_loopback_resources_gone_link.rs` pass
  `None` and call `assert_no_further_complete` themselves, as the
  directions tests already did; and the two inline sender-terminal match
  blocks in those two fixtures are `await_outbound_terminal` calls.
- No library behaviour change (run hygiene): the reticulumd attach test
  that checked only the filled slot for a `host = "localhost"` entry is
  removed in favour of its sibling that also accepts the connection on the
  IPv4 loopback listener
  (`bootstrap_interface_startup_parts::shared_instance_attach_tests`), and
  three test-file comments drop their change-history wording
  (`two_transport_shared_instance_probe16.rs`,
  `iface/weave_management_handle_tests.rs`,
  `iface/kiss_parts/shared_receiver_lease_probe_tests.rs`).
- No library behaviour change (CI): the pinned-Python shared-instance smoke
  (`tools/scripts/local-interface-python-shared-smoke.sh`) starts one
  `reticulumd` per Python shared instance, each with a single
  `LocalClientInterface` attach entry under `--strict-interface-startup`,
  because the daemon attaches exactly one shared instance per process (see
  the reticulumd migration bullet above); the one daemon it started with two
  entries exited on the second entry's recorded startup failure. The
  teardown-and-restart checks SIGINT one daemon at a time; the report groups
  the per-daemon RPC address, paths and `rnstatus-rs` output under
  `daemons`; the RPC unix sockets move to a short temp directory (a socket
  path over `sun_path` fails to bind, and the smoke now fails on that bind
  message in a daemon log); and the `RPC_ADDR` environment override, which
  nothing set, is gone. Pinned by
  `crates/apps/reticulumd/tests/local_interface_smoke_contract.rs`, which
  also pins the runbook's two-daemon wording.
- No library behaviour change (CI): two Python-in-the-loop lxmf-cli tests
  are restructured around behaviour the library already had.
  `python_shared_instance_two_peer_relay_recovers_after_daemon_restart_e2e`
  (now in
  `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_two_peer_relay.rs`)
  used one `reticulumd` carrying two `LocalClientInterface` attach entries;
  since the daemon attaches exactly one shared instance per process the
  second entry is recorded as a startup failure. The test now runs one
  transport-enabled relay per Python shared instance, bridged over a Rust
  TCP uplink, replaces both relays, lets only the Python peers announce
  (a relay's own `announce_now` puts two announces on the uplink at once
  and trips the peer relay's announce ingress control), and opens the retry
  observation window as soon as the replacement relay A is attached, since
  the LXMRouter retry can fire within seconds of the drop.
  `python_lxmf_router_delivery_cache_survives_process_restart_e2e`
  (`crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/python_router_restart.rs`)
  announced from the restarted Python shared instance while the Rust
  client's redial was still inside its 8 s reconnect wait; the Python
  endpoint helper (`crates/apps/lxmf-cli/tests/support/python_lxmf_endpoint.py`)
  now reports `local_client_count` and the test waits (through
  `wait_for_python_local_client_count` in
  `crates/apps/lxmf-cli/tests/support/python_lxmd_remote_relay_parts/status_hash.rs`)
  for the re-attached Rust local client before the single announce, and
  reserves a dedicated `instance_control_port`. Cites under
  `crates/apps/lxmf-cli/tests` now
  resolve in `crates/apps/reticulumd/tests/fork_publish_contract.rs`. The
  last two shared-instance owners in the same target
  (`crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/ifac_shared_instance.rs`
  and the application-and-restart test in `shared_instance_daemon.rs`)
  also reserve an `instance_control_port` instead of binding Reticulum's
  default, which a user `rnsd` on the host may hold; the shared config
  writer in
  `crates/apps/lxmf-cli/tests/support/python_lxmd_remote_relay_parts/module_prelude.rs`
  now requires the port. Pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmf_cli_cite_root_probe.rs`,
  `crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmf_cli_cite_root_probe2.rs`
  and
  `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_local_client_count_probe.rs`.

### Removed

- No library behaviour change (run hygiene): the kiss lock-span fixture
  `shared_receiver_lock_span_probe_tests`, whose scenario (a locker queued
  behind the running stream is served across one transmit pass) is
  reproduced by `iface/kiss_parts/shared_receiver_lease_probe_tests.rs`
  (spec 1 drives the pass and the handoff, spec 2 the queued wait); and the
  named compile-fail step of the `contracts` job in `ci.yml` and
  `ci-full.yml`, `cargo test -p coyote-rns-transport --tests` already
  running `tests/breaking_changes_compile_fail.rs` (pin updated in
  `crates/apps/reticulumd/tests/fork_publish_contract.rs`,
  `ci_full_contracts_job_runs_every_contract_step_ci_runs`).
- No library behaviour change: the Codex pull-request review workflow, which
  was opt-in through a repository variable that was never set, and its clause
  in the publish contract; the pin keeps the `ci.yml` clauses
  (`crates/apps/reticulumd/tests/fork_publish_contract.rs`,
  `pull_request_ci_runs_the_publish_contract`); the crate README
  `What 0.15.0 carries` register notes the removal (pinned by
  `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`,
  `readme_names_the_codex_variable_only_in_a_bullet_that_says_removed`, and
  `changelog_0_16_0_removed_records_the_codex_workflow_the_readme_points_at`
  reads this bullet back from the release notes the README points at).
- No library behaviour change: the `await_holding_invalid_type = "allow"`
  entries of the workspace and `reticulumd` lint tables; the lint runs at
  its default level and no tracked manifest may mention it (pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe.rs`
  and the classify manifest gate probes in
  `fork_publish_contract_parts/lint_discipline_probe2.rs`).

### Fixed

- The auto-interface bridge keeps its peer-to-virtual-iface map and its
  outbound route map under one lock
  (`PeerRouteTable` in `iface/auto_runtime_parts/module_prelude.rs`, used
  by `iface/auto_runtime_parts/module_prelude_sections/transport_bridge.rs`),
  so a route can no longer be re-inserted for a virtual iface that
  `remove_expired_peer_routes` has just stopped, and when the discovery
  and data tasks both miss the first lookup for one peer the first
  registration to reach the table wins, the other route folds onto it and
  the losing virtual iface is stopped; before, the second insert
  overwrote the first, one iface leaked in the manager and the peer
  received every broadcast twice. Pinned by
  `iface/auto_runtime_parts/tests_sections/peer_route_table_expiry.rs` and
  `iface/auto_runtime_parts/tests_sections/peer_route_table_probe.rs`.
- A pipe or serial driver whose read or write half panicked kept the other
  half waiting until an external cancel or an I/O error, because each pump
  awaited one half first and a panicking half never cancels the shared
  stop token (the pipe pump awaited the reader, so a writer panic left the
  reader on the child's stdout; the serial pump awaited the writer, so a
  reader panic left the writer idle); both pumps now finish on whichever
  half ends first, cancel the other and record both results
  (`iface/pipe_parts/stream.rs`, `iface/serial_parts/run_serial_stream.rs`, pinned by
  the reader and writer panic pins in `iface/pipe_tests_parts/transmit_panic.rs` and
  `serial_stream_returns_receiver_after_a_receive_task_panic_with_the_writer_idle`
  in `iface/serial_parts/run_serial_stream.rs`).
- `AutoInterfaceConfig::unicast_discovery_port` computed
  `discovery_port + 1`, which overflows when the discovery port is 65535
  (a debug-build panic; in a release build the addition wrapped to 0 and
  the unicast socket bound an ephemeral port; Python binds the same
  `discovery_port + 1` and its
  bind raises there, `RNS/Interfaces/AutoInterface.py:173`). It now steps
  down to 65534 at the top of the range, so the pair stays adjacent and
  distinct for every discovery port (`iface/auto_parts/module_prelude.rs`).
  Pinned by
  `unicast_discovery_port_is_the_next_port_and_steps_down_at_the_top_of_the_range`
  in `iface/auto_parts/default_multicast_discovery_address_sections/core_tests.rs`;
  the loopback fixtures in `iface/auto_runtime_parts/tests_sections/core_tests.rs`
  re-draw a discovery port of 65535.
- The shared-instance drop flush
  (`links_parts/transport_sections/shared_instance_reconnect.rs`) sends no
  LINKCLOSE for a link that rode the dropped interface itself: Python's
  `shared_connection_disappeared` (`RNS/Transport.py:3690-3702`) tears the
  links down on a connection that is already gone, and the packet was being
  queued on the client's channel and flushed to the restarted instance as a
  close for a link it never knew. The drop line now reads
  `N close packet(s) sent, M skipped on the dropped interface`. Pinned by
  `two_transport_shared_instance_storm.rs` and
  `two_transport_shared_instance_probe11.rs`.
- Inbound resource lookups are scoped to the link the packet arrived on
  (`resource/manager.rs`): the split-segment expected-segment check in
  admission, the hash update, the part loop and both `cancel_into` arms,
  which now take the link id from the dispatcher, require the entry's
  `link_id` to match; before, inbound receivers and segment assemblies were
  keyed by hash alone, so a peer naming a sibling link's resource hash could
  tear down or alias that link's assembly, and a receiver cancel reached an
  outgoing resource on any link the same way. Pinned by the two cross-link
  cancel cases in `resource/tests_link_scope.rs`.
- A rejected inbound resource advertisement is counted on its link in
  `LinkStats::rejected_advertisements` (`resource.rs`) and warned on the
  first and on every 64th
  (`ResourceManager::record_rejected_advertisement`); the transfer-size
  warn branch in `resource/advertisement_limits.rs`, which the smaller
  reference cap ahead of it made unreachable, is gone and the part-count
  line is a debug line, so an over-cap peer is visible at warn level without
  one warn per advertisement. Pinned by
  `resource_manager_counts_rejected_advertisements_per_link` in
  `resource/tests_advert_limits.rs`.
- An in-limit response packet for a receipt already `Receiving` cancels the
  response Resource still in flight: `resolve_pending_request`
  (`link_sections/pending_requests.rs`) hands the receipt's inbound response
  back on the packet arm as it did on the oversize arm, and the link
  (`link_sections/new.rs`) queues it as an owed receiver cancel the
  transport sends on the same packet; before, that Resource ran to
  completion unmeasured and published its `Complete` event. Python's
  receipt is single-outcome (the packet sets READY, `RNS/Link.py:873`, and
  removes the pending request, `:881-883`), so the Resource's later
  conclusion is a no-op (`:897-912`) and it runs to completion; only a
  FAILED receipt's Resource is cancelled (`:1417-1435`). The crate README
  register row says so. Pinned by
  `link_sections/pending_requests_resolve_tests.rs` and
  `tests_parts/two_transport_loopback_requests_resource_form_sizes_cancel_probe.rs`,
  whose in-limit case now expects one receiver cancel where it expected
  none.
- `Link::restart` and the local close (`finalize_local_close` in
  `link_sections/next_watchdog_deadline.rs`) clear `unproven_data_hashes`
  with the other per-session state, so a hash recorded for a data packet of
  a finished session cannot match a late proof after the link restarted or
  closed. Pinned by `link_sections/data_proof_tests.rs`.
- `send_packet_response` and `send_response_resource`
  (`transport/request_dispatch.rs`) read the link status under the guard
  they already hold and drop a response whose link is no longer `Active`
  with a debug line, where they built the packet regardless:
  `packet_with_context` warned about the closed link and carried on, and
  since `finalize_local_close` had reset the session key to the empty key,
  the response was encrypted under the all-zero key and sent anyway; the
  resource form returns `ConnectionError`, as it does when
  the advertisement never leaves, and re-checks the status at the top of
  its second link guard, the one taken after the MTU lookup released the
  first, so a close landing in that window is refused the same way instead
  of encrypting the advertisement under the zeroed key.
  `LinkStatus::can_exchange_data` (`link_parts/module_prelude.rs`) is
  `pub(crate)` for it. Every drop logs at debug: the swept-link arm says
  `is gone`, the two status gates `closed before transmit`, the second
  tagged `(after MTU lookup)`. Pinned by
  `tests_parts/request_dispatch_closed_link.rs`, whose oracle admits the
  swept-link arm a maintenance tick can take, and
  `tests_parts/request_dispatch_closed_link_probe.rs` (a close landing
  inside the MTU lookup, forced by holding the interface manager the lookup
  needs, is refused with `ConnectionError`, recorded once and publishes no
  resource event; the same stall on a live link sends).
- The resource retry worker (`send_resource_retry` in `transport/jobs.rs`)
  records `retry_not_dispatched` only when
  `sent_ifaces == 0 && queued_ifaces == 0`, the pairing the delivery-proof
  dispatch already used, where it fired on `sent_ifaces == 0` alone; the fn
  is `pub(super)` for the transport tests and the shared test logger in
  `tests_parts/two_transport_loopback_requests_isolation.rs` admits the jobs
  target. Pinned by `tests_parts/resource_retry_dispatch.rs` (an interface
  that matches nothing records the miss; a link without a bound interface
  still leaves through path routing).
- `Transport::save_packet_hashlist` (`transport/runtime_management.rs`)
  clones the packet cache out of the handler guard, drops the guard and
  awaits the cache lock in a statement of its own, where it used `try_lock`
  under the handler guard and failed `packet cache is busy` whenever an
  inbound packet was in flight at shutdown, so the hashlist was not written;
  and `ReticulumPacketDiskCache::save_packet_hashlist`
  (`transport/packet_disk_cache.rs`) writes a
  `packet_hashlist.raw.tmp-<pid>-<n>` file, unique per save from a
  process-wide counter, and renames it over the target, so a reader or a
  restart after a signal mid-write sees the old list or the new one, never
  a truncated file, and two savers in flight at once (the debounced
  persistence worker and the shutdown flush) no longer rename each other's
  temporary away and fail with `NotFound`; a failed save removes its own
  temporary, `load_packet_hashlist` sweeps the `packet_hashlist.raw.tmp-*`
  orphans a crash left (an orphan another process sharing the storage
  removed first is not an error; one `remove_file` cannot remove is warned
  about, with its path, and left in place while the list beside it still
  loads), and the Windows pre-remove is gone since rename replaces
  the target there too; `Transport::restore_packet_hashlist` carries the
  fn-level `await_holding_invalid_type` deny its save twin has. Pinned by
  `tests_parts/packet_hashlist_flush.rs` (the flush after an inbound packet,
  two saves under `tokio::join!`, a stranger's `packet_hashlist.raw.tmp`
  left with its bytes untouched, the error-path removal and the load sweep),
  `tests_parts/packet_hashlist_flush_probe.rs` (an orphan beside no
  saved list; a storage directory that does not exist yet) and
  `tests_parts/packet_hashlist_flush_probe2.rs` (a directory carrying the
  temporary prefix beside a saved list: the load warns once, through a
  packet-disk-cache store on the shared test logger, and returns the list;
  it loads without a further warning once the entry is gone).
- The `TcpClient` connect await (`iface/tcp_client.rs`) sits in a biased
  `select!` over the two cancel tokens, the transport cancel and the
  interface stop, with the cancel arms ahead of the timed connect, so
  `Transport::stop` on a client whose connect is in flight against a
  black-holed endpoint returns inside the stop budget instead of after the
  full connect timeout (5 s by default); no guard is held across the await.
  Pinned by `iface/tcp_client/tests/connect_cancel.rs` (the runtime status
  reads `connecting` before the cancel; cancel and iface stop each end the
  worker within 2 s) and `tests_parts/tcp_connect_cancel.rs` (the same
  `connecting` check ahead of `Transport::stop`); all three say in their
  assert message that a fast failure against TEST-NET-1 would not exercise
  the cancel arm.
- Split-assembly teardown and outbound serving are scoped to the link:
  `fail_inbound_segments` and `take_inbound_segments`
  (`resource/manager_segments.rs`) and `take_cancelled_incoming`
  (`resource/manager_cleanup.rs`) take the receiver's link id and remove an
  assembly only when it belongs to that link, the callers in
  `resource/manager.rs` and `resource/manager_polling.rs` passing it and the
  pre-filter in `cancel_incoming_response` folding into that gate; before, a
  receiver admitted on one link could name any original hash, and failing or
  cancelling it removed whatever assembly sat under that hash, another
  link's included, and reported the failure under that link. A
  `ResourceRequest` or `ResourceProof` is served only when the sender belongs
  to the link it arrived on (`resource/manager.rs`, `resource/manager_proof.rs`),
  so a sibling link can neither draw parts nor conclude a transfer it does
  not own. An advertisement the receiver constructor refuses (the 64 MiB
  data cap, a malformed segmentation header, the parts bound) is counted and
  warned through `record_rejected_advertisement` like the manager's own
  guards, and that warn names `data_size` beside `transfer_size`
  (`resource/advertisement_limits.rs`); the split-assembly failure warn
  names the link beside the hash and reason. Pinned by the cross-link part and
  split-segment cases in `resource/tests_link_scope.rs`,
  `resource/tests_link_scope_outbound.rs` (another link's request earns no
  parts and its proof concludes nothing; the same packets on the sender's
  own link are served), the refused-advertisement count in
  `resource/tests_advert_limits.rs`, the warn cadence over a loopback
  pair in `tests_parts/resource_advert_reject_warn_cadence.rs` (65 over-cap
  advertisements warn at `rejected=1` and `rejected=64`, a second link
  starts its own count, no rejection creates receiver state) and the
  aliasing-receiver cases in `resource/tests_link_scope_probe.rs` (a
  receiver on one link naming another link's split assembly fails through
  the retry sweep and through the local response cancel, and the assembly
  it named completes).
- A response record no receipt owns is cancelled by the packet that answers
  it, as a receipt's is: the packet arm of `link_sections/new.rs` spends the
  record through `take_response_limit_for_packet`
  (`link_sections/response_packet.rs`), which hands back the Resource the
  record was receiving whether it admits or refuses the packet, and the link
  queues it as the same owed receiver cancel; the Resource-arrival gate
  keeps admitting without a cancel, since the arrival it admits is that
  Resource itself. The crate README register row says the rule covers both
  record kinds. Pinned by `link_sections/response_record_tests.rs` and the
  two pins in
  `tests_parts/two_transport_loopback_requests_resource_form_sizes_probe12.rs`,
  which now expect one receiver cancel where they expected none, the
  real-resource one waiting for the overtaken transfer's `InboundFailed`
  cancel event and then finding no `Complete` under the id.

## 0.15.1 - 2026-10-21

### Added

- `transport::{SharedInstanceEndpoint, SharedInstanceOptions}` and
  `Transport::{attach_shared_instance, detach_shared_instance,
  shared_instance, connected_to_shared_instance}`: the client posture of a
  Python program attaching to the instance that owns `shared_instance_port`
  (`RNS/Reticulum.py:422-441`; the port is `:295`, `:491-493`).
  `attach_shared_instance` spawns a `TcpClient`, or on unix targets a
  `LocalUnixClient`, at the endpoint, marks that interface as the shared
  instance, sets the connected flag and synthesizes a tunnel on it at
  attach (and again on every reconnect, see Changed), so inbound packets
  take the client-side hop (`RNS/Transport.py:1940`) and
  outbound packets on one-hop paths carry a transport header
  (`:1416-1427`); it returns the interface address. One shared instance is
  held at a time: a second call returns `RnsError::InvalidArgument` until
  `detach_shared_instance`, which stops the interface and clears the flag,
  returning `false` when none was attached.
  `SharedInstanceEndpoint::{Tcp, Unix}` is `#[non_exhaustive]`, with `Unix`
  present on unix targets only; `SharedInstanceOptions` has private fields
  and a `with_reconnect_wait` builder, default 8 s
  (`RNS/Interfaces/LocalInterface.py:54`), honoured by both clients.
  Pinned by `transport/tests_parts/two_transport_shared_instance.rs`: two
  clients on one TCP shared instance learn each other at one hop and open
  links both ways, the shared instance's tunnel table carries a path for
  each attached client, a second attach is refused, detach and stop release
  the interface, and a unix attach registers its client before the socket
  exists and connects once a listener binds, while retrying at the
  configured reconnect wait. By
  `transport/tests_parts/two_transport_shared_instance_probe.rs`: the
  option default and builder, detach on a never-attached transport,
  concurrent attaches admit one, an attach before the server listens
  connects once it does, detach silences the relay while re-attach restores
  one-hop paths, and a refused attach racing a detach leaves the slot and
  the posture in agreement. By
  `transport/tests_parts/two_transport_shared_instance_probe2.rs`: the unix
  flavour end to end, a TCP client retries at a short reconnect wait, stop
  with a wedged handler still forgets the slot within its budget, and
  `stop_interface` leaves the slot held until detach. And by
  `transport/tests_parts/two_transport_shared_instance_probe3.rs`: a detach
  queued before the attach's posture write wins the slot and the posture
  stays off, an attach that starts once stop has cancelled is refused and
  spawns nothing, and attach/detach cycles leave no interface behind. And by
  `transport/tests_parts/two_transport_shared_instance_probe4.rs`:
  `remove_interface` leaves the slot held until detach, and a second stop
  detaches an interface spawned inside the first stop's window. The
  `non_exhaustive` endpoint, the private option fields and the README
  claims are pinned by
  `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`; the release
  notes and the ledger section are held to
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` (the cite and
  ledger checks for the current release). The README's attach,
  handler, announce and detach snippet is run verbatim from outside the
  crate by `crates/libs/rns-transport/tests/shared_instance_api.rs` against
  an in-process TCP shared instance, and
  `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs`
  attaches the crate to a Python `rnsd` shared instance next to a Python
  local client and proves the zero-hop path (rnsd's local-client branch,
  `RNS/Transport.py:1938`), the Rust announce reaching the Python client
  at zero hops from that client's view (its own decrement,
  `RNS/Transport.py:1940`), through rnsd's live
  rebroadcast to its other local clients (`RNS/Transport.py:2398-2430`;
  the client's handler takes no path responses, so rnsd's replay of the
  cached announce cannot stand in for it) and `Link.request` both ways,
  over TCP everywhere and over an abstract unix socket on Linux. The
  Python client's `emit` writes each report under `RNS.logging_lock`, and
  `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_client_emit.rs`
  pins it: the helper's `emit` raced against four `RNS.log` threads for a
  second never shares a stdout line with a log line.
- `TcpClient::{with_reconnect_wait, reconnect_wait}` and
  `TcpClient::DEFAULT_RECONNECT_WAIT`, 5 s: the wait slept after a failed
  connect and before each redial from the second consecutive short-lived
  connection on, one that lasted under `MIN_STABLE_CONNECTION` (2 s), the
  knob `LocalUnixClient::with_reconnect_wait` already
  offered (`RNS/Interfaces/LocalInterface.py:54`, slept at `:160`).
  `attach_shared_instance` now passes `SharedInstanceOptions::reconnect_wait`
  to the `TcpClient` as it did to the `LocalUnixClient`, and its attach
  debug line reports the wait as in force for both endpoints. Both knobs
  clamp the wait to at least 1 ms. The 5 s default is pinned by
  `transport/tests_parts/two_transport_shared_instance_probe7.rs`
  (`shared_instance_probe7_tcp_client_reconnect_wait_defaults_to_five_seconds`),
  the TCP clamp and the TCP client's redial policy (at once after a drop,
  the wait from the second consecutive short-lived connection on; a
  connection that outlived `MIN_STABLE_CONNECTION` resets the streak) by
  `transport/tests_parts/two_transport_shared_instance_probe10.rs`
  (`TcpClient::reconnect_wait` reads 1 ms for a zero wait, and the
  re-accept after the second consecutive drop lands no sooner than the wait).
  `TcpClient::with_disconnect_events` and
  `LocalUnixClient::with_disconnect_events`, with
  `TcpClient::disconnect_events_enabled`: a sender, sibling of
  `with_reconnect_events`, that receives the interface address each time
  an established stream ends while the client is neither cancelled nor
  stopped, before it reconnects (`RNS/Interfaces/LocalInterface.py:255-261`);
  connect failures and detach or stop send nothing, and `reconnect_events`
  is unchanged. Pinned by `iface/tcp_client.rs` (a 50 ms wait makes a
  reconnect storm back off for 50 ms rather than 5 s; a dropped stream
  reports one disconnect event then the reconnect event, and a stop while
  connected reports none; a client built from a pre-supplied stream
  reports its disconnect once and finishes without reconnecting),
  `iface/local.rs` (the same disconnect twin and the same pre-supplied
  stream pin for the unix client),
  `transport/tests_parts/two_transport_shared_instance_probe2.rs` (a TCP
  client attached with a 50 ms wait reaches a late-bound shared instance
  within 2 s),
  `transport/tests_parts/two_transport_shared_instance_probe5.rs` (the tcp
  attach line reports the wait in force and never says ignored) and
  `transport/tests_parts/two_transport_shared_instance_probe6.rs` (the tcp
  attach line is three key=value tokens ending at the wait).
- `SingleInputDestination::announce_with_context`, the announce of
  `announce` with the packet context set to `PathResponse` when asked, as
  Python's `Destination.announce(path_response=True)` does
  (`RNS/Destination.py:308-315`), and
  `Transport::announce_destinations_to_shared_instance`, which announces
  every registered single destination as a path response
  with its registered app data and returns how many announces were handed
  to the transport. While attached to a shared instance, a `SINGLE`
  destination is announced that way 0.25 s after `register_destination`,
  as Python's client does from a thread (`RNS/Transport.py:2911-2916`);
  an unattached transport announces nothing on registration. Pinned by
  `transport/tests_parts/two_transport_shared_instance_parity.rs` (a
  registered destination is announced as a path response with no announce
  from the test, an unattached transport announces nothing on
  registration, the path-response announce differs from a plain one only
  in its context, and the re-announce sends every destination with its
  app data and reports the count) and by
  `transport/tests_parts/two_transport_shared_instance_probe7.rs` (the
  registration announce waits its 0.25 s rather than going out at once and
  arrives within 2 s of it) and by
  `transport/tests_parts/two_transport_shared_instance_probe9.rs` (a
  posture set directly, with nothing attached, still announces on
  registration, and a posture switched off before the registration
  announces nothing).

### Changed

- The crate version is `0.15.1`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery. The bump is a patch one under the README
  policy: every change since `0.15.0` is additive (the shared-instance
  client API and its fixtures, the reconnect-wait knobs, a warning and a
  debug line), with no public item removed or changed. The release
  contracts are pinned by `crates/apps/reticulumd/tests/fork_publish_contract.rs`
  (which also holds the `contracts` job of `ci-full.yml` to every
  `cargo test` step the one in `ci.yml` runs, so the dispatch workflow
  cannot pass on a tree the pull-request workflow would reject) and
  `fork_release_docs_contract.rs`.

- On every shared-instance reconnect the attached client re-synthesizes
  the tunnel on the interface at once and, `reconnect_wait` plus 2 s
  later, re-announces every registered single destination as a path
  response if the transport is still attached then
  (`RNS/Transport.py:3705-3709`, `RNS/Interfaces/LocalInterface.py:178-181`).
  A dropped connection while attached, with the interface still flagged as
  the shared instance, tears every in and out link down as Python's
  `Link.teardown` does (`RNS/Transport.py:3692`, `:3695`,
  `RNS/Link.py:657-668`): a LINKCLOSE packet goes to the peer of each
  active link on the interface the link rides, once every guard is
  released, so a peer reached over another interface learns the close
  from the wire, and each link is closed with its own side's
  `LinkCloseReason` (`:670-671`); it drops their resource state and clears the path,
  announce, link and tunnel tables, the held announces and the packet
  cache's reverse routes, Python's `reverse_table`, through
  `PacketCache::clear_reverse_routes` (`transport/packet_cache.rs`), which
  leaves the duplicate-filter hashes in place and keeps the index entry of
  every packet this node sent, its receipt guard, as Python's flush leaves
  its `receipts` list alone
  (`RNS/Transport.py:3690-3702`, `RNS/Interfaces/LocalInterface.py:255-261`);
  a detach, a stop, a dropped connected posture or an interface no longer
  flagged as the shared instance flushes nothing. The links are taken out
  of both maps before they are closed, so a link an application opens on
  the `Closed` event is not evicted by the clears. Both are served by one
  task per attach that reads the clients' reconnect and disconnect events,
  serving a queued disconnect before the reconnect behind it. The warning
  for a re-announce whose packet fails to build names the transport as
  `tp(<name>)`, like the registration announce's; the drop's debug line
  counts the close packets sent next to the links torn down. Pinned by
  `transport/tests_parts/two_transport_shared_instance_reconnect.rs` (a
  restart of the shared instance flushes the path, closes the link with
  `InitiatorClosed`, keeps the attach and re-announces both destinations
  as path responses within the bound into the new instance's tunnel table;
  a detach, a dropped posture and an unflagged interface each keep the
  path and the link across the restart; the consumer serves a queued
  disconnect before the reconnect behind it; and each table's `clear`
  empties every collection it holds and reports the count), by
  `transport/tests_parts/two_transport_shared_instance_flush.rs` (before
  the drop the path, announce, link and tunnel tables, the held announces
  and the reverse route of a Data packet the shared instance sent over a
  link each hold something, after it each is empty and the cached hashes
  are kept; and a peer linked to the client over another interface sees
  `Closed` with the initiator-side reason when the shared instance drops,
  the close learned from the client's LINKCLOSE), by
  `transport/tests_parts/two_transport_shared_instance_probe7.rs` (the
  re-announce fires no sooner than `reconnect_wait` plus 2 s after the
  re-accept, a posture dropped after the reconnect re-announces nothing,
  an interface unflagged after the reconnect re-announces nothing, every
  further restart re-announces again, and a pending link is torn down by
  the drop like an active one), by
  `transport/tests_parts/two_transport_shared_instance_probe8.rs` (a
  restart flush keeps the delivery receipt of a packet sent on another
  interface, observed from the consumer side, and drops the path), by
  `transport/tests_parts/two_transport_shared_instance_probe9.rs` (a
  posture set directly, with nothing attached, neither flushes nor
  re-announces when the shared instance restarts), by
  `transport/tests_parts/two_transport_shared_instance_probe10.rs` (the
  drop's debug line counts the link table entries it clears next to the
  links torn down, and a posture dropped before the restart still
  re-synthesizes the tunnel on the reconnect while re-announcing nothing),
  and by `transport/tests_parts/two_transport_shared_instance_probe11.rs`
  (a third transport that initiated a link to a destination on the client,
  over plain TCP, sees `Closed` with `DestinationClosed` when the client's
  shared instance drops: the LINKCLOSE goes to the peer of an accepted
  link too).
- `filter_duplicate_packet` (`transport/inbound_processing.rs`) returns
  early while attached to a shared instance: the duplicate filter inserts
  nothing and consults nothing while attached, and nothing is rolled back,
  as Python's `add_packet_hash` skips the hashlist and `packet_filter`
  accepts every packet in that mode (`RNS/Transport.py:1618-1627`), the
  owner deduplicates. The packet cache's other halves are still written
  while attached: the source notes `handle_data` records for received Data
  packets (Python's `reverse_table`) share the cache and are seen as
  duplicates once the transport detaches, and the hash of each packet sent
  is the receipt guard. Pinned by `transport/inbound_processing_tests.rs`
  (`shared_instance_client_filter_inserts_nothing_into_the_packet_cache`,
  `shared_instance_client_accepts_the_same_packet_twice`,
  `shared_instance_client_data_received_while_attached_is_seen_after_detach`:
  a Data packet received while attached counts as seen once detached).
- `Transport::stop` forgets an attached shared instance and clears the
  connected flag, since its interface is detached with the rest; a stopped
  transport reports `shared_instance()` as `None`. The posture is now
  cleared after the management task has stopped, within stop's 5 s budget;
  when the handler stays locked past it the slot is still forgotten and a
  warning naming the interface says the posture was not cleared; the
  warning is emitted only when a slot was actually held. A slot that stop
  does clear is logged at debug under the links target, naming the
  interface. `attach_shared_instance` after `stop()` has cancelled the
  transport returns `RnsError::InvalidArgument` and spawns nothing.
  `attach_shared_instance` sets the posture only while the slot still holds
  the new interface, so a concurrent detach or stop cannot leave the
  posture set with the slot empty. An interface spawned after stop's sweep
  but before stop cancels the transport stays registered with the slot
  empty; a second stop detaches it. `stop` also joins the tasks the
  shared-instance client spawns (each attach's reconnect consumer, the
  delayed registration announces and the delayed re-announces, which
  Python runs as threads it never joins) within its budget, right after
  the cancel, aborting on expiry and warning on expiry or on a task that
  ended by panic, so none of them announces on a stopped transport; the
  set they live in is reaped of finished tasks before every spawn. The
  warnings of that join and reap (a task that ended by panic, tasks
  aborted at the budget) are logged
  under the links target as `tp(<name>): shared instance task ...`, so
  the never-warned oracle below sees them. Pinned by
  `transport/tests_parts/two_transport_shared_instance.rs` (stop releases
  the interface and the posture) and
  `transport/tests_parts/two_transport_shared_instance_probe.rs` (detach
  after stop reports `false`, a refused attach racing a detach keeps the
  slot and the posture consistent) and
  `transport/tests_parts/two_transport_shared_instance_probe3.rs` (a detach
  queued before the attach's posture write wins the slot and the posture
  stays off, an attach that starts once stop has cancelled is refused and
  spawns nothing) and
  `transport/tests_parts/two_transport_shared_instance_probe4.rs` (a second
  stop detaches an interface spawned inside the first stop's window, the
  stop parked on a held worker so the attach lands in it for certain) and
  `transport/tests_parts/two_transport_shared_instance_probe5.rs`, through
  the record store in
  `transport/tests_parts/two_transport_loopback_requests_isolation.rs` (the
  attach line never warns, both the tcp and the unix line report the
  reconnect wait in force, a stale-slot detach and an attach whose
  interface vanished between its sections log at debug) and
  `transport/tests_parts/two_transport_shared_instance_probe6.rs` (the
  attach line is space-separated key=value tokens and both arms end at the
  wait) and `transport/tests_parts/two_transport_shared_instance_stop.rs`
  (`shared_instance_stop_refuses_a_later_attach_and_spawns_nothing`,
  `shared_instance_stop_logs_the_slot_it_clears_at_debug`) and
  `transport/tests_parts/two_transport_shared_instance_tasks.rs` (a stop
  inside the registration delay joins the announce task, which sends
  nothing, and a stop after an attach joins the consumer; the set is empty
  after both, and a task that ended by panic is warned about once as
  `tp(<name>)` on the links target while the stop still completes) and
  `transport/tests_parts/two_transport_shared_instance_probe9.rs` (a stop
  that runs out of budget on a pending announce warns as `tp(<name>)` on
  the links target).
- `LocalUnixClient::with_reconnect_wait` (`iface/local.rs`) clamps the wait
  to at least 1 ms, as `TcpClient::with_reconnect_wait` does; it previously
  took a zero wait as given.
- `LocalUnixClient` (`iface/local.rs`) sleeps `reconnect_wait` before every
  redial after an established stream drops, not only after a failed
  connect, as Python's reconnect loop sleeps `RECONNECT_WAIT` before every
  attempt (`RNS/Interfaces/LocalInterface.py:159-160`); it previously
  redialed at once after a drop. The first connect of the client's life
  stays immediate, and a client built from a pre-supplied stream still
  finishes at once when that stream ends. The TCP client's policy is
  unchanged. In this workspace the change reaches reticulumd's unix
  `LocalClientInterface` bootstrap (the daemon's
  `bootstrap_interface_startup_parts::module_prelude`), which builds
  `LocalUnixClient::new_connect(..)` and never calls `with_reconnect_wait`,
  so it inherits `LocalUnixClient::DEFAULT_RECONNECT_WAIT` (5 s) and, after
  a shared-instance drop, now redials 5 s later rather than at once; a
  daemon that wants the old timing sets `with_reconnect_wait` there.
  Pinned by
  `transport/tests_parts/two_transport_shared_instance_probe10.rs` (with
  the listener kept up, the unix client's re-accept after a drop lands no
  sooner than the wait) and by
  `transport/tests_parts/two_transport_shared_instance_probe11.rs` (a
  `stop` issued inside a 30 s redial wait completes at once, and a client
  built from a pre-supplied stream ends at once when the stream drops,
  sleeping no wait).
- `attach_shared_instance` (`transport_sections/shared_instance.rs`) warns
  once per accepted attach when a `Tcp` endpoint's address is not
  loopback, naming the transport as `tp(<name>)`, the attached interface as
  `iface=<hash>` and the address; the
  attach proceeds unchanged, and an attach refused because the slot is
  held or the transport is stopped warns nothing. The address is read
  through `IpAddr::to_canonical`, so `[::ffff:127.0.0.1]` is as quiet as
  `127.0.0.1` and `[::1]`. Python's `LocalClientInterface` connects to
  `127.0.0.1` only (`RNS/Interfaces/LocalInterface.py:109`), so a remote
  shared instance is rarely what the caller meant. A loopback endpoint
  still never warns. Pinned by
  `transport/tests_parts/two_transport_shared_instance_endpoint_warn.rs`
  (an attach to 10.255.255.1:1 warns exactly once with the address in the
  text, and the detach and stop of the never-connected client complete
  within their budgets without a further warning; a second attach refused
  while the first holds the slot adds none), by
  `transport/tests_parts/two_transport_shared_instance_probe12.rs` (`[::1]`
  never warns, `[::ffff:10.255.255.1]` warns once, and an attach after a
  detach warns once per attach), by
  `transport/tests_parts/two_transport_shared_instance_probe13.rs`
  (`[::ffff:127.0.0.1]` never warns, and an attach refused after stop
  warns nothing even for a non-loopback endpoint), by
  `transport/tests_parts/two_transport_shared_instance_probe14.rs` (the
  warning names the attached interface as a whole `iface=<hash>` token
  before the endpoint clause, the same token the attach debug line carries,
  and a second attach after a detach names its own interface) and by
  `transport/tests_parts/two_transport_shared_instance_probe5.rs` (the
  loopback attach never warns).
- The `TestLogger` in
  `transport/tests_parts/two_transport_loopback_requests_isolation.rs`
  keeps every record at `Warn` or above on the links target
  unconditionally; Debug, Info and Trace records still need the "shared
  instance" needle. `shared_instance_assert_never_warned` in
  `transport/tests_parts/two_transport_shared_instance_probe5.rs` so
  covers any warning naming the transport, not only the shared-instance
  lines; `shared_instance_test_logger_keeps_a_needle_less_warning` in
  `transport/tests_parts/two_transport_shared_instance_tasks.rs` pins that
  a needle-less warning is stored and a needle-less debug record is not.
  The reconnect-order test in
  `transport/tests_parts/two_transport_shared_instance_reconnect.rs` runs
  twenty rounds, each on its own transport name, channels and consumer,
  since an unbiased select would pass a single round by luck. Test-only;
  no library behaviour changes. Pinned by those same files.
- The proof-cap fixture
  `transport/tests_parts/two_transport_loopback_link_packet_proven_probe2.rs`
  holds its handler stall until the test releases it after the burst
  instead of for a fixed 1500 ms, so the proven set no longer depends on
  runner speed. Test-only; no library behaviour changes. Pinned by that
  same file.

### Fixed

- `ResourceManager::conclude_outbound` (`resource/outcome.rs`) no longer
  discards the result of handing the verdict to the `OutboundOutcome`
  future: when that future was dropped before the transfer concluded, the
  send fails and a debug line names the resource hash, the link and the
  undelivered verdict. The verdict itself is unchanged. Pinned by
  `crates/apps/reticulumd/tests/code_quality_issue_369.rs`, which flags an
  ignored channel send in production code.

## 0.15.0 - 2026-10-20

### Breaking

- `LinkEvent` is `#[non_exhaustive]` and gains `PacketProven { packet_hash }`.
  Migration: an out-of-crate exhaustive match adds a `PacketProven` arm or a
  wildcard arm; see Changed.

- `ResourceEventKind` is `#[non_exhaustive]` and `OutboundRejected` is now
  the struct variant `OutboundRejected { reason: RejectReason }`. Migration:
  write `OutboundRejected { .. }` or `OutboundRejected { reason }` in
  patterns, and add a wildcard arm; see Changed.

- `RnsError` is `#[non_exhaustive]` and gains `NoPath`. Migration: add a
  wildcard arm; see Changed.

- `Transport::link` returns `Result<Arc<Mutex<Link>>, RnsError>`,
  `Err(RnsError::NoPath)` when no next hop is known and `broadcast` is off.
  Migration: use `?` or match the error; discover the destination first with
  `Transport::request_path` and `Transport::await_path`; see Changed.

- `AnnounceEvent` is `#[non_exhaustive]` and gains the public field
  `is_path_response`. Migration: a struct literal outside the crate no longer
  compiles; destructure with `..`; see Changed.

- `DeliveryReceipt` has a private `link_id` field, so it is built with
  `DeliveryReceipt::new(message_id)` and no longer with a struct literal;
  `PartialEq` and `Eq` compare `link_id` too. Migration: compare hashes with
  `matches_packet_hash`; see Changed.

- `delivery::send_via_link` returns an `io::Error` immediately when the link
  request cannot be sent for lack of a path, instead of waiting out link
  activation. Migration: expect the error without the activation delay, and
  discover the destination first with `Transport::request_path` and
  `Transport::await_path` as for `Transport::link`; see Changed.

The shapes these migrations replace are pinned by
`tests/breaking_changes_compile_fail.rs`, which drives `rustc` against the
crate's rlib: each replaced shape fails to compile outside the crate, with
rustc's diagnostic for the reason its bullet gives, and each migrated shape
compiles.

### Added

- `destination::request::{RequestFrame, ResponseFrame, RequestId, PathHash,
  FrameDecodeError}`: the wire frames of the link request layer. A request
  is msgpack `[requested_at, path_hash, data]` (`RNS/Link.py:486-488`), a
  response `[request_id, body]` (`RNS/Link.py:848`); `PathHash::of` is
  `truncated_hash(path)` (`RNS/Link.py:486`) and `RequestId` has the packet
  form (`RNS/Link.py:996`) and the resource form (`RNS/Link.py:504`).
  `requested_at` always encodes as `float64` (marker `0xcb`), as the
  vendored `umsgpack` writes it, and decodes from nothing else. Before any
  value is built, decoding walks the input once without allocating and
  refuses, with a typed `FrameDecodeError`, container nesting deeper than
  128 levels, a length prefix larger than the remaining input, the reserved
  marker, a truncated value or trailing bytes; the error converts into
  `RnsError::PacketError`. Pinned against Python-generated vectors by
  `destination/request/tests.rs` and
  `tests/request_frame_wire.rs`; `ResourceAdvertisement::{pack,unpack}`
  field values, key order `t d n h r o i l q f m`
  (`RNS/Resource.py:1337-1347`) and flag layout (`RNS/Resource.py:1318`)
  are pinned against three Python-generated advertisements by
  `resource/tests_advert_kat.rs`. `FrameDecodeError` is
  `#[non_exhaustive]`.

- The fuzz crate `crates/libs/rns-transport/fuzz/` with the targets
  `request_frame_decode`, `response_frame_decode` and
  `resource_advertisement_decode`; `cargo run -p xtask -- sdk-fuzz-check`
  compiles it and runs the deterministic smoke test
  `fuzz_smoke_request_frames_and_advertisement_decoders_do_not_panic` in
  `destination/request/tests.rs`.

- `destination::request::{RequestAllow, RequestHandler, InboundRequest,
  RequestResponse}` and `SingleInputDestination::register_request_handler`
  / `deregister_request_handler`: the responder half of the link request
  layer (`RNS/Destination.py:381-412`). The table is keyed by
  `PathHash::of(path)` (`RNS/Destination.py:396`), an empty path is refused
  with `RnsError::InvalidArgument` (`:392`) and a second registration for
  the same path replaces the first, allow mode included (`:398`). A handler
  is any `Fn(InboundRequest) -> Future<Output = Option<RequestResponse>>`;
  `InboundRequest` carries the
  six arguments Python hands a `response_generator` (`RNS/Link.py:831`) and
  `RequestResponse::{Value, Bytes, Resource}` are the plain, `bytes` and
  file-response forms (`RNS/Link.py:837-852`). `RequestAllow` and
  `RequestResponse` are `#[non_exhaustive]`. The registry is pinned by
  `destination/tests.rs`, `tests/request_handler_api.rs` and
  `transport/tests_parts/two_transport_loopback_requests_routing.rs`; the
  response forms by `transport/tests_parts/two_transport_loopback_requests.rs`
  and `two_transport_loopback_requests_probe.rs`.

- The `request-dispatch` transport worker: `RNS.Link.handle_request`
  (`RNS/Link.py:804-855`). A link hands every decrypted request packet to
  the worker in-path, the worker looks the handler up and runs it on a task
  of its own, as Python runs `handle_request` on a thread of its own
  (`RNS/Link.py:1004-1005`), so a slow or panicking handler delays no other
  request and never stops the transport. `RequestAllow::None` denies,
  `All` answers, `List` answers a peer whose `LINKIDENTIFY` identity is in
  the set, read from the link when each request arrives; a denied peer and
  a peer that never identified are both denied silently
  (`RNS/Link.py:818-824,855`). The handler table consulted is the one of
  the destination that owns the link (`:810`). Only an active link hands a
  request on (`:805`), and a request larger than the destination's
  `max_request_size` is ignored before any handler runs (`:999-1001`).
  `None` from the handler sends nothing (`:844`). A response that fits
  `Link::link_mdu()` goes out as one `Response` packet, a larger one as a
  response Resource (`:849-852`). A request body that is not a request
  frame is dropped with a debug log, as Python logs and drops a body
  `unpackb` or `handle_request` cannot read (`:1003-1007`, `:804-807`): no
  handler runs, nothing is answered and the link keeps answering. Pinned by
  `transport/tests_parts/two_transport_loopback_requests.rs`,
  `two_transport_loopback_requests_isolation.rs`,
  `two_transport_loopback_requests_probe.rs`,
  `two_transport_loopback_requests_routing.rs`,
  `two_transport_loopback_requests_malformed.rs` and
  `destination/link_parts/link_sections/request_dispatch_tests.rs`, and
  with Python RNS 1.5.2 on the requesting side by the reticulumd tests in
  `python_channel_interop_parts/python_to_rust_request_handler.rs`
  (ALLOW_ALL in packet form, ALLOW_LIST answering the identified peer and
  silently dropping an unlisted one, the request id compared as hex on
  both sides) and
  `python_channel_interop_parts/python_request_forms_matrix.rs` (every
  request and response wire-form cell above the 16 KiB TCP link MDU in
  both directions, the packet-for-packet Python-to-Rust cell living in
  the sibling fixture above, the form pinned through
  `Transport::resource_events()`; a Resource request from an unlisted
  peer is accepted on size alone and dropped before the handler, as
  Python does, `RNS/Link.py:1036-1040`) and
  `python_channel_interop_parts/python_request_edges.rs` (a packet-form
  request over `max_request_size` ignored before any handler runs,
  nothing answered, the Python receipt left `SENT`, and a fresh client
  still served). The Python endpoint gains the
  `request-forms` payload kind, `--request-size`, `--identify`,
  `--request-timeout`, `--request-path` and `--prove-all` for them
  (`python_channel_endpoint.py`, `python_channel_request_forms.py`,
  spawned and read on the Rust side by `python_channel_events.rs` and
  `python_channel_process.rs`); its request-forms handler also takes a
  `delay` key that holds the answer back that many seconds (reporting
  `request_received` before the sleep and `request_answered` after it),
  `response: map` and `response: file` keys for a dict and a
  `(BufferedReader, metadata)` reply, and a `teardown_after` key that
  closes the link from the Python side while the request is pending; its
  client reports the wire form it used.
  `python_channel_interop_parts/python_request_unknown_path.rs` pins a
  request for a path no handler is registered on, in both wire forms on
  either responder: dropped silently on the Rust responder (the packet
  cell going on to show a second client still served; the Resource form
  accepted on size alone first, then dropped on the path-hash miss, so
  the Python requester fails from `DELIVERED`, `RNS/Link.py:1372`,
  `:1398`), and on the Python responder left unanswered
  (`RNS/Link.py:810`, the request Resource accepted on size alone first,
  `:1036-1040`).

- `LinkEvent::Data` with `PacketContext::Request` keeps posting for every
  inbound request; a request whose path has a registered handler is
  answered by that handler, and broadcast consumers must not answer it.
  Pinned by `transport/tests_parts/two_transport_loopback_requests.rs`.

- The queue between a link and the dispatch worker holds 1024 requests. A
  full queue drops the request with a debug log and never blocks the link.
  Python has no bound here, so this is a resource limit rather than a
  protocol divergence. Pinned by
  `transport/tests_parts/two_transport_loopback_requests_isolation.rs`.

- A request that arrives as a request Resource (`RNS/Link.py:503-510`) is
  dispatched to the registered handler once it is assembled
  (`RNS/Link.py:885-889`). The request id is recomputed as
  `truncated_hash` over the assembled bytes, never read from the
  advertisement's `q`, and equals the `resource_request_id` that
  `Link::request_payload` reports to the requester. The
  `ResourceEventKind::Complete(ResourceComplete { is_request: true, .. })`
  event keeps posting on `Transport::resource_events()` for every such
  request; as for `LinkEvent::Data(Request)`, a request whose path has a
  registered handler is answered by that handler, and event consumers must
  not answer it. Pinned by
  `transport/tests_parts/two_transport_loopback_requests_resource_form.rs`,
  `two_transport_loopback_requests_resource_form_probe.rs`,
  `two_transport_loopback_requests_resource_form_probe2.rs`,
  `two_transport_loopback_requests_resource_form_probe3.rs` and the
  reticulumd tests
  `python_to_rust_request_handler_resource_request_over_mdu_gets_a_resource_response`
  and `python_to_rust_request_handler_resource_request_over_mdu_gets_a_packet_response`.

- Response forms on the wire. A `Value` or `Bytes` response whose
  `[request_id, body]` envelope fits the link MDU goes out as one
  `Response` packet, and otherwise as a response Resource whose data is
  that whole envelope (`RNS/Link.py:849-852`). A `Resource { data,
  metadata }` response always goes out as a response Resource whose data
  is the raw `data`, with the packed metadata ahead of it under the `x`
  flag (`RNS/Link.py:839-846`, `RNS/Resource.py:261-269`). Either
  Resource advertises `q == request_id` with the response flag `p` set
  (`RNS/Resource.py:1305-1318`). A response packet is never compressed;
  a response Resource honours the registration's `auto_compress`. A
  Python requester reads a response Resource as a file response only when
  it carries metadata (`RNS/Link.py:902-912`), so a
  `Resource { metadata: None }` answer is unpacked as an envelope there
  and is only for a peer that expects raw bytes. Pinned by
  `transport/tests_parts/two_transport_loopback_requests.rs`,
  `two_transport_loopback_requests_probe.rs`,
  `two_transport_loopback_requests_resource_form.rs`,
  `two_transport_loopback_requests_resource_form_probe.rs`,
  `two_transport_loopback_requests_resource_form_probe2.rs` and
  `two_transport_loopback_requests_resource_form_probe3.rs`.

- `Transport::request` and `destination::request::{RequestOptions,
  RequestReceipt, RequestStatus, RequestError, RequestResponseData}`: the
  requester half of the link request layer, `RNS.Link.request`
  (`RNS/Link.py:473-510`) and `RNS.RequestReceipt` (`RNS/Link.py:1311-1500`)
  without callbacks. The request packs as `Link::request_payload` does and
  goes out as one `Request` packet when it fits `Link::link_mdu()`, as a
  request Resource otherwise (`:493-510`). `RequestStatus` and `RequestError`
  are `#[non_exhaustive]`. `RequestReceipt` is `Clone`;
  `response()` resolves on any clone once the request is `Ready` or
  `Failed`, and `subscribe()` hands out a `watch::Receiver<RequestStatus>`
  that reports the moves after the call and whose sender is dropped once
  the request concludes or its link goes away unconcluded. Dropping every
  clone of a receipt cancels nothing: the responder still serves the
  request and the response still reaches the broadcasts, unless the
  receipt's `max_response_size` refuses it: an over-limit packet Response
  is not posted as `LinkEvent::Data`, and a response Resource that
  assembles over it has its `Complete` withheld. `started_at()` is
  `Some` from the send for a packet request and `None` for a request Resource until it
  completes or a response advertisement is admitted, whichever comes first
  (`:1331-1334`, `:1370-1371`, `:1062-1063`); `concluded_at()` is set once
  the receipt is `Ready` or `Failed`. `response_size()` and
  `response_transfer_size()` are set for a packet response too, to the
  packed body length where Python records `len(packb(body)) - 2`
  (`:1016-1017`); for a response Resource the first is `d` of the first
  advertisement, set once, and the second is `t` summed over the segments
  of a split response (`:1057-1061`). `progress()` is cumulative across
  those segments (`RNS/Resource.py:1145-1200`).
  A response whose id matches a pending receipt resolves it in-path, under
  the link lock, whether it arrives as a `Response` packet or as a response
  Resource; the `LinkEvent::Data(Response)` and `resource_events()`
  broadcasts still carry it. A response Resource with metadata is a file
  response, `RequestResponseData::data()` and `metadata()` (`:899-903`);
  every other response is the envelope body, `value()` (`:907-911`); the
  metadata is held to the same nesting depth as the frames before it is
  decoded. `RequestResponseData` is a cheap handle: clones share one body,
  as do the results of every `response()` call on a receipt.
  The default timeout is `rtt * 6 + 11.25 s` from `Link::rtt()`
  (`:491`); `RequestOptions::with_timeout` overrides it and
  `with_max_response_size` fails a larger response with
  `RequestError::Oversize`, measured on the packed body of a response
  packet and on the advertised data size `d` of a response Resource
  (`:874-876`, `:1048-1053`). The status order
  follows Python: a packet-form request goes `Sent -> Ready`, or
  `Sent -> Receiving -> Ready` for a Resource response, and never reaches
  `Delivered` (`:1421-1427`, `:1445-1450` mark only the packet receipt);
  a resource-form request reaches `Delivered` when its Resource completes
  (`:1372`), then `Receiving -> Ready` or `Ready`. The failures:
  `Timeout` once the request clock runs out; `Rejected` for a request
  Resource the responder refused; `Send` for a request Resource that could
  not be sent, exhausted its retries or was cancelled locally through
  `Transport::cancel_resource`, and for a receipt displaced by a second
  request under the same id; `Receive` for a response Resource that
  fails in transfer (a part failure, receiver retry exhaustion, a remote
  cancel); `Decode` for a response that is not an envelope, and for a
  response Resource without metadata whose envelope names another request
  than the advertisement that picked the receipt (`:908-912` keys
  `handle_response` on the envelope's id); `Oversize` as above;
  `LinkClosed` for a link that closes from either side, for
  `Transport::stop`, and for a transport dropped with the receipt still
  pending, where `status()` and `concluded_at()` conclude the receipt
  `LinkClosed` on their own once its entry is gone, without a prior
  `response()`, and `response()` returns the same. The receipt sweep in
  `Transport::stop` shares `stop`'s 5 s budget: a link whose lock is still
  held when it runs out is skipped with a warning, the other links are
  still swept, a swept receipt's inbound response Resource is cancelled
  and reported `InboundFailed("cancelled")` once inside `stop`, after
  whatever the manager still held queued when `stop` ran, which the sweep
  publishes first in the order of the periodic drains and routes to no
  receipt (a receipt whose transfer was dropped before the stop concludes
  `LinkClosed` like every other receipt the sweep reaches), and the
  skipped link's receipts conclude `LinkClosed` once the link is dropped. A
  request on a link that is not `Active` is refused with
  `RnsError::ConnectionError`, `Stale` included, where Python drops a
  packet only on a `CLOSED` one (`RNS/Packet.py:294-295`). Pinned by
  `transport/tests_parts/two_transport_loopback_requests_receipt.rs`,
  `two_transport_loopback_requests_receipt_timeouts.rs`,
  `two_transport_loopback_requests_receipt_probe.rs`,
  `two_transport_loopback_requests_receipt_probe2.rs`,
  `two_transport_loopback_requests_receipt_probe3.rs`,
  `two_transport_loopback_requests_receipt_probe4.rs`,
  `two_transport_loopback_requests_receipt_probe5.rs`,
  `two_transport_loopback_requests_receipt_probe6.rs`,
  `two_transport_loopback_requests_receipt_probe7.rs`,
  `two_transport_loopback_requests_resource_form_sizes_probe.rs`,
  `two_transport_loopback_requests_receipt_stop.rs`,
  `two_transport_loopback_requests_resource_form_sizes_probe16.rs` (the
  stop sweep publishes a sibling link's queued `link_closed` failure
  before the `cancelled` failure it raises for the receipt it sweeps, each
  once, and both receipts conclude `LinkClosed`),
  `two_transport_loopback_requests_errors.rs`,
  `two_transport_loopback_requests_receipt_orders.rs` (the four status
  orders pinned exactly, the responder delayed so no change is coalesced
  on the watch; the `Delivered` presence pins of
  `two_transport_loopback_requests_receipt.rs`,
  `two_transport_loopback_requests_resource_form_sizes.rs` and
  `two_transport_loopback_requests_resource_form_sizes_probe15.rs`
  hold the responder until the subscriber has read `Delivered`),
  `tests/request_receipt_api.rs`, `tests/request_receipt_readme.rs`,
  `destination/request/receipt_tests.rs`,
  `destination/request/receipt_order_tests.rs`,
  `destination/link_parts/link_sections/pending_requests_tests.rs`,
  `destination/link_parts/link_sections/response_record_tests.rs` (a
  request Resource outcome never marks a packet-form entry `Delivered`)
  and the reticulumd
  `python_channel_interop_parts/rust_to_python_request_receipt.rs` (the
  packet form against a Python `register_request_handler`, and a `None`
  return concluding `Failed(Timeout)` because Python then sends nothing,
  `RNS/Link.py:844`) and `python_request_forms_matrix.rs` for the
  Resource forms (a request Resource with a Resource and with a packet
  response, a packet request with a Resource response) and two
  concurrent packet-form requests resolving separately, the request id
  compared as hex on both sides for every cell, and
  `python_request_unknown_path.rs` for a path Python has no handler on,
  `rust_to_python_request_receipt_unregistered_path_packet_request_times_out_undelivered`
  and `..._resource_request_is_delivered_then_times_out` (status trails
  `[Sent, Failed]` and `[Sent, Delivered, Failed]`, the Resource form's
  clock running from delivery, asserted as the Delivered-to-Failed
  interval covering the timeout), with
  `rust_to_python_request_receipt_resource_request_none_response_is_delivered_then_times_out`
  (`python_request_size_limits.rs`) as the `None`-reply twin of that
  trail, and `python_request_late_reply.rs` (a Python reply arriving
  after the Rust timeout, in packet or Resource form, revives nothing and
  the link keeps serving; a Resource request the Rust handler answers
  `None` fails on the Python side from `DELIVERED`, `RNS/Link.py:1372`,
  `:1398`), and `python_request_edges.rs` (a Python `Link.teardown`
  under a pending request concluding `LinkClosed` about a second in,
  well ahead of a 30 s timeout; a Python dict reply read as a
  `Value::Map` with umsgpack's type mapping and key order intact and
  re-packing to the bytes Python packed, as a packet and as a 48 KiB
  Resource; a Python file reply, always a Resource even far below the
  MDU, read through `data()` and `metadata()` with `value()` `None`).

- `SendPacketOutcome::is_sent`: whether a send reached an interface,
  directly or by broadcast; the in-crate `matches!` twins use it.

- `LinkEvent::PacketProven { packet_hash }`: posted on a link's event
  stream once per plain Data packet this side sent on the link, from
  either side of it, when the peer's proof of it arrives. Every plain Data
  packet (`PacketContext::None`) sent on a link has its hash recorded on
  the link as it is sent (Python records a `PacketReceipt` for every Data
  packet outside the link-control and Resource contexts, request and
  response packets included, which expire unproved, and Channel frames,
  which the peer proves, `RNS/Transport.py:1359-1377`; this side records
  plain Data only), and
  the first valid proof naming a recorded hash consumes it and posts the
  event, the way Python's proof removes the one `SENT` receipt it
  validates (`RNS/Transport.py:2748-2761`). The record keeps the latest
  1024 hashes, oldest dropped first, Python's `Transport.MAX_RECEIPTS`
  (`RNS/Transport.py:159`, `:745-748`) applied per link; Python also fails
  a link receipt after `max(rtt * 6, 5 ms)` (`RNS/Packet.py:428`), which
  the record does not, so a proof for a hash the cap dropped posts
  nothing. It never fires
  for a request, a response or a Resource packet, none of which is proved;
  nor for a Channel frame, which the peer proves (`RNS/Link.py:1147-1151`)
  but whose hash is never recorded, its proof going to the channel
  machinery; nor for a replayed proof or a hash this side never sent. A
  Python peer proves link packets only when its destination's proof
  strategy is `PROVE_ALL`, or `PROVE_APP` says yes (`RNS/Link.py:961-968`),
  and the default is `PROVE_NONE` (`RNS/Destination.py:161`); this crate
  always proves. It is not a request-delivery signal: a packet-form
  `RequestReceipt` never reports `Delivered`. Every validly signed link
  proof also reaches the transport `ReceiptHandler` as a `DeliveryReceipt`
  naming the link, a Channel-frame proof, one for a hash this side never
  sent, or a replayed proof the ingress packet filter lets through (one
  the bounded duplicate cache has forgotten) included: the receipt is not
  filtered by the record. Pinned by
  `transport/tests_parts/two_transport_loopback_link_packet_proven.rs`,
  `transport/tests_parts/two_transport_loopback_link_packet_proven_probe.rs`,
  `transport/tests_parts/two_transport_loopback_link_packet_proven_probe2.rs`
  (the cap and a Channel frame, through the transport send path; the
  cap burst's proofs and receipts are collected on progress, so a slow
  runner stretches the wait and only a stall fails it),
  `transport/tests_parts/two_transport_loopback_link_packet_proven_probe3.rs`
  (a replayed proof: dropped by the ingress packet filter it adds neither
  receipt nor event; delivered past the filter it adds a second receipt
  naming the link and no event, and a fresh packet still earns its one),
  `destination/link_parts/link_sections/data_proof_tests.rs`,
  `tests/link_event_packet_proven_api.rs` and the reticulumd tests
  `rust_to_python_plain_data_packet_is_proven_by_a_prove_all_destination`,
  `rust_to_python_plain_data_packet_is_not_proven_by_a_default_destination`
  (a Python destination on `PROVE_ALL` proves the plain Data packet; the
  stock `PROVE_NONE` default does not) and
  `rust_to_python_request_receipt_under_prove_all_only_the_plain_data_packet_is_proven`
  (a request packet on a `PROVE_ALL` link earns no proof, only plain Data
  does, `RNS/Link.py:950`, `:961`).

- `DeliveryReceipt::link_id()`: `Some(link id)` for a proof addressed to a
  link, `None` for a destination proof. Pinned by
  `transport/tests_parts/two_transport_loopback_link_packet_proven.rs`,
  `transport/tests_parts/two_transport_loopback_link_packet_proven_probe.rs`
  (the single-destination `None` case) and
  `tests/link_event_packet_proven_api.rs`.

- `AnnounceEvent::is_path_response`: true for an announce the destination
  sent in answer to a path request, which it files under
  `PacketContext::PathResponse` (`RNS/Destination.py:308`), false for an
  unsolicited one; the same flag Python hands its announce handlers
  (`RNS/Transport.py:2524-2528`). The flag repeats the context the
  announcing peer put on the packet and is not matched against any path
  request this transport sent; it informs, it does not check. Python's
  announce handler path drops a path response unless the handler sets
  `receive_path_responses` (`RNS/Transport.py:2500-2504`); here every
  announce reaches `Transport::recv_announces()` with the flag set or
  clear, and filtering is the consumer's. Pinned by
  `transport/tests_parts/two_transport_loopback_announce_path_response.rs`.

- `Transport::{send_resource_with_outcome, send_request_resource_with_outcome,
  send_response_resource_with_outcome}`: the existing `send_*` entry points
  plus an `OutboundOutcome`, returned as `(Hash, OutboundOutcome)`. The
  outcome is a future that resolves once, with the verdict the resource
  events report: `resource::OutboundResult::Complete` when the peer proves
  the final segment (a split resource resolves once, not per segment);
  `Failed(OutboundFailure::{NotSent, RetriesExhausted, Segmenting,
  LinkClosed})` when the advertisement never left, the retry budget ran
  out, a later segment could not be built or the link went away, where
  `NotSent` is the verdict of `track_prepared_with_outcome` followed by
  `confirm_outbound_dispatch(.., false)` and never reaches a caller of the
  three entry points, which return `Err(ConnectionError)` instead of the
  outcome in that case;
  `Rejected(RejectReason::PeerCancelled)` when the peer answers the
  advertisement, or a later segment of it, with a receiver cancel
  (`RNS/Resource.py:155-165`), which
  carries only the resource hash, so `RejectReason::{Oversize { limit },
  Unknown}` are reserved and no code path produces them in this release;
  and `Cancelled` after `cancel_resource`. A transport dropped before a
  verdict resolves `Failed(LinkClosed)` rather than hanging, and
  `Transport::stop()` concludes every outbound transfer `Failed(LinkClosed)`
  the same way on every link its sweep locks within the 5 s stop budget;
  a transfer on a link the sweep could not lock keeps its outcome pending
  until the transport is dropped, and the sweep logs how many links it
  skipped. Dropping the
  outcome cancels nothing: the transfer runs on and `resource_events()`
  still carries its terminal event. `Err(ConnectionError)` means the
  advertisement never left, so there is no transfer to follow.
  `resource::{OutboundOutcome, OutboundResult, OutboundFailure,
  RejectReason}` are the new types, the three enums `#[non_exhaustive]`,
  and `ResourceManager::track_prepared_with_outcome` is the manager-level
  pairing of `track_prepared` with an outcome. Pinned by
  `resource/tests_outcome.rs` (one test per verdict, including
  `Failed(Segmenting)` from a reader that fails while the next segment is
  built on the first segment's proof),
  `transport/tests_parts/two_transport_loopback_resources_outcome.rs`,
  `two_transport_loopback_resources_outcome_stop.rs` (`stop()` on the
  sender resolves a running split transfer `Failed(LinkClosed)`),
  `two_transport_loopback_resources_outcome_probe.rs` (a dropped outcome
  leaves the transfer running to `OutboundComplete`; a response Resource
  resolves `Complete` under the requester's `max_response_size`,
  `Rejected(PeerCancelled)` over it and `Failed(RetriesExhausted)` when no
  request solicited it; a stopped and dropped sender resolves
  `Failed(LinkClosed)`),
  `two_transport_loopback_resources_outcome_probe2.rs` (a hook applying a
  size policy read off the advertisement sorts two sends in flight on one
  link into `Complete` and `Rejected(PeerCancelled)`; two split Resources
  in flight each resolve `Complete` under their own hash; `stop()`
  concludes every transfer on the links it locks; a sender dropped without
  `stop()` resolves `Failed(LinkClosed)`, the only loopback pin that goes
  through the drop path alone),
  `two_transport_loopback_resources_outcome_probe3.rs` (an accepting hook
  is consulted once per segment advertisement of a three-segment Resource
  and sees the sender's hash as `original_hash` on each; a panicking hook
  that is never replaced resolves `Failed(RetriesExhausted)` on the sender
  with nothing assembled, the retries never re-running the hook because
  they re-send the first advertisement packet and the receiver's duplicate
  filter drops it, where Python builds a fresh packet per retry,
  `RNS/Resource.py:597-598`; `stop()` skips a link whose lock it cannot
  take within the budget and that transfer's outcome resolves
  `Failed(LinkClosed)` only when the transport is dropped) and
  `tests/outbound_outcome_api.rs` (the three enums and `RnsError` need a
  wildcard arm from another crate, a snippet of the README's shape
  compiles, an unknown link id is `InvalidArgument` on all three entry
  points, and the plain `send_*` signatures are unchanged).

- `Transport::set_resource_accept_hook` and the `transport::ResourceAcceptHook`
  alias (`Arc<dyn Fn(&ResourceAdvertisement, &LinkId, Option<&Identity>)
  -> bool + Send + Sync>`): once installed, the hook is consulted for every
  inbound plain resource advertisement, one that is neither a request nor
  a response, with the link it arrived on and the peer's identity if it has
  identified itself; `false` refuses the transfer with a `RESOURCE_RCL`
  receiver cancel (`RNS/Resource.py:155-165`) exactly as the size caps do,
  so the sender sees `Rejected(PeerCancelled)` and nothing is assembled.
  This is the `ACCEPT_APP` callback of `RNS/Link.py:1066-1074`; request and
  response advertisements stay with `max_request_size` and
  `max_response_size` (`RNS/Link.py:1036-1064`) and never reach the hook.
  A split resource consults the hook once per segment advertisement, so a
  refusal is consulted once and later segments are never offered. A hook
  that panics is logged at error and the advertisement is dropped
  unanswered, neither accepted nor refused, as `RNS/Link.py:1073-1074`
  logs the callback's exception; the transport's workers survive it.
  A later call replaces the hook; without one every plain advertisement is
  accepted, as before. Pinned by
  `transport/tests_parts/two_transport_loopback_resources_accept_hook.rs`
  (`accept_hook_panic_drops_the_advertisement_and_the_transport_survives`
  for the panic path) and `two_transport_loopback_resources_outcome_probe.rs`
  (the hook sees `None` before the peer identifies and `Some(identity)`
  after, a refused split resource draws one receiver cancel and one
  `Rejected`, and a response advertisement never reaches the hook).

### Changed

- The crate version is `0.15.0`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  release through discovery. The release contracts are pinned by
  `crates/apps/reticulumd/tests/fork_publish_contract.rs` and
  `fork_release_docs_contract.rs`.

- `LinkEvent` is `#[non_exhaustive]`. The two in-workspace exhaustive
  matches (`destination/link_parts/link_sections/next_watchdog_deadline.rs`
  and `crates/apps/rns-tools/src/bin/independent_interop_node/events.rs`)
  gained a `PacketProven` arm, and the latter, being in another crate, a
  wildcard arm as well; every out-of-tree exhaustive match needs one. This
  is a breaking change and is listed under `### Breaking` above. The
  attribute is pinned by `tests/link_event_packet_proven_api.rs`.

- `ResourceEventKind::OutboundRejected` is now
  `OutboundRejected { reason: RejectReason }`, carrying why the transfer was
  refused as far as the sender can tell (`PeerCancelled` for a receiver
  cancel, the only reason produced in this release). This is a breaking
  change; every in-workspace match was adapted: in this crate the link's
  `pending_requests.rs` and the resource and transport tests, in
  `lxmf-runtime` the link delivery and its tests, in `rns-tools` the `rncp`
  client and server and the independent interop node's event feed, and in
  `reticulumd` the remote-control link bridge, the inbound worker core and
  the Python channel interop test support. An out-of-tree
  `OutboundRejected` pattern needs `{ .. }` or `{ reason }`. The reticulumd
  test `rust_sender_maps_pinned_python_receiver_cancel_to_rejection`
  (`python_channel_interop_parts/resource_faults.rs`) pins a Python
  receiver cancel to `PeerCancelled`.

- `ResourceEventKind` is `#[non_exhaustive]`: an out-of-tree exhaustive
  match on it no longer compiles without a wildcard arm. The enum was
  already broken for such a match this release by `OutboundRejected {
  reason }`, so the attribute lands in the same minor bump rather than
  costing another one. The in-workspace matches in `reticulumd` (the
  remote-control link bridge and the inbound worker core, which log an
  unknown kind at debug) and in the independent interop node (recorded as
  `"unknown"`) gained the arm; `rncp` and the Python channel test support
  already had one. Pinned by `tests/outbound_outcome_api.rs`.

- `AnnounceEvent` is `#[non_exhaustive]`: an out-of-tree struct literal
  no longer compiles, and a destructuring pattern needs `..`. Reading the
  fields is unchanged. The struct was already broken for a literal this
  release by the new `is_path_response` field. No cross-crate pin: a
  struct-literal refusal is a compile failure, and the crate's tests
  carry no compile-fail harness; the in-crate constructors are
  unaffected.

- `DeliveryReceipt` carries a private `link_id`, so it is built through
  `DeliveryReceipt::new` and no longer by struct literal; `message_id`
  stays public. `PartialEq` and `Eq` now compare `link_id` as well; a
  hash-only comparison is `matches_packet_hash`.

- The request timeout runs from the send for a packet request and from
  `Delivered` for a request Resource (`RNS/Link.py:1331-1334`,
  `:1370-1373`); no clock runs while the request Resource is in flight, so
  its own outcome governs there, `Rejected` or `Send`. The link watchdog
  expires the clock, and it never fires while a response Resource is being
  received (`:1389`): the Resource's own failure fails the receipt
  `Receive`, and a receipt that fails for another reason while a response
  Resource is inbound cancels that Resource (`:1435`), with the receiver
  cancel packet sent only on an `Active` link (`RNS/Resource.py:1111-1116`).
  A request Resource cancelled locally through `Transport::cancel_resource`
  fails its receipt `Send` (`RNS/Link.py:1377-1385` fails the receipt for
  every Resource status but complete); a response already inbound for that
  receipt is cancelled like any other response of a failed receipt.
  A receipt moves to `Receiving` only for a response advertisement the
  ResourceManager admitted and built a receiver for (`RNS/Link.py:1055-1064`
  touches the receipt only under `if response_resource != None`), and only
  when that receiver was built for the receipt's request id on the same
  link, so a re-advertisement of an active segment under another id marks
  nothing; an advertisement the manager drops, for the inbound caps, an
  out-of-order or duplicate segment or an unreasonable part count, leaves
  the receipt as it was with its clock running, and a repeat advertisement
  of the segment in flight (`RNS/Resource.py:594-598`) adds nothing to
  `response_transfer_size()` (`RNS/Resource.py:238-240`). Two faces of one
  divergence from Python's `DELIVERED` guard (`RNS/Link.py:1398`, `:1408`)
  remain: a receipt that never gets any response, a packet-form receipt
  or a resource-form receipt in `Delivered`, fails `Timeout`, where Python
  leaves a packet-form receipt pending forever; and a packet-form receipt
  whose response packet is over `max_response_size` fails `Oversize`
  (`:874-876`, `:1017`), where the `:1408` guard leaves it pending because
  a packet-form receipt is never `DELIVERED`. An over-limit response
  packet for a receipt already receiving a response Resource (the limit
  stays in force while the receipt is `Receiving`) fails it `Oversize`
  the same way and cancels that Resource with a receiver cancel to the
  responder, as a failed receipt cancels its response Resource
  (`RNS/Link.py:1435`). An in-limit response packet for a receipt already
  receiving a response Resource resolves the receipt `Ready` from the
  packet and leaves that Resource to its receiver's retry watchdog, as
  Python resolves on the packet alone (`RNS/Link.py:873`, `:1437-1443`).
  Pinned by
  `transport/tests_parts/two_transport_loopback_requests_receipt_timeouts.rs`,
  `two_transport_loopback_requests_receipt_probe.rs`,
  `two_transport_loopback_requests_receipt_probe2.rs`,
  `two_transport_loopback_requests_receipt_probe4.rs`,
  `two_transport_loopback_requests_resource_form_sizes_cancel.rs`,
  `two_transport_loopback_requests_resource_form_sizes_cancel_probe.rs`,
  `destination/request/receipt_tests.rs`,
  `destination/link_parts/link_sections/pending_requests_tests.rs`,
  `resource/tests_timeouts_lifecycle.rs`, and the `*_with_mtu` fixture
  constructors of `two_transport_loopback_lifecycle.rs` and
  `two_transport_loopback_requests.rs` that run a pair over `LEGACY_MTU`.

- The `max_request_size` gate on a request Resource, applied at its
  advertisement before any part is accepted, compares the advertised data
  size `d` (`ResourceAdvertisement.read_size`, `RNS/Resource.py:1285-1287`,
  `RNS/Link.py:1036-1046`) instead of the compressed transfer size `t`, so
  a compressible request over the limit is rejected as Python rejects it.
  The limit is inclusive (`d <= max_request_size` is admitted), the
  requester sees the rejection as `ResourceEventKind::OutboundRejected`,
  and the link goes on carrying request Resources afterwards. Pinned by
  `two_transport_loopback_requests_resource_form.rs`,
  `two_transport_loopback_requests_resource_form_probe.rs` and
  `two_transport_loopback_resources_reject.rs`, and with Python RNS 1.5.2
  on the requesting side by the reticulumd test
  `python_to_rust_request_handler_resource_request_over_max_request_size_is_rejected_promptly`
  (`python_request_size_limits.rs`: a Python request Resource above the
  limit fails on the Python side through its receiver-cancel path in well
  under the request timeout, the handler never running).

- The `max_response_size` gate on a response Resource reads the advertised
  data size `d` (`RNS/Link.py:1049`, `RNS/Resource.py:1285-1287`) instead
  of the compressed transfer size `t`, so a compressible response over the
  limit is refused however small its transfer, and reads it at every
  segment advertisement (`d` is the whole response on each one,
  `RNS/Resource.py:297`): the limit is no longer spent by the first
  advertisement, so one the ResourceManager drops (inbound caps, an
  out-of-order or duplicate segment) leaves it in force for the next, and
  it goes when the response resolves, fails or is refused. A response
  is solicited by every request packet the link sends, however it was
  built (`Transport::request`, `Link::request_packet` or
  `request_packet_with_max_response_size`), and by every Resource sent
  through `send_request_resource*`; a response advertisement whose `q`
  names a request nothing on the link sent is dropped before it reaches
  the ResourceManager, with a debug log and no reject packet, as Python's
  pending-request loop (`RNS/Link.py:1046-1047`) falls through it. The
  transport records the id of each request packet as it goes out, the
  `send_request_resource*` record is dropped when the advertisement is
  not sent, and `Link::expect_response` and `Link::response_size_allowed`
  carry this beside the existing `set_response_size_limit` and
  `take_response_limit_if_allowed`, which keep their signatures (the
  send-time record, `Link::note_request_sent`, is crate-private); the
  packet-response path stays one-shot. The send-time record of a request
  packet, and the `send_request_resource*` record, follow a receipt's
  lifetime rules when no receipt owns the id: the clock runs from the send
  for a request packet and from the request Resource's delivery
  (`OutboundComplete`, `RNS/Link.py:1370-1373`) for a request Resource,
  stops while a response Resource is inbound, and that Resource's own
  outcome clears the record; otherwise the link watchdog prunes it at the
  default request timeout (`rtt * 6 + 11.25 s`, `RNS/Link.py:491`).
  Python's marker is the `RequestReceipt`: one `DELIVERED` past its
  timeout leaves `pending_requests` (`RNS/Link.py:1397-1405`), one
  `RECEIVING` is never timed out (`:1389`), and one that never reached
  `DELIVERED` stays, so a packet-form marker there can outlive this
  record. A receipt's record goes with the receipt. The
  assembled response Resource is measured against the record's limit once
  more when it completes, metadata excluded, for every id form (one a
  receipt owns, a receipt-less 16-byte one from `request_packet*` or
  `send_request_resource*`, and a legacy-length one), since the advertised
  `d` is the peer's claim and an uncompressed response can carry up to `t`
  bytes; Python trusts the advertisement (`RNS/Link.py:1049`). One over
  the limit is logged, fails the receipt `Oversize` when one owns the id,
  clears the record, and its `Complete` is withheld from
  `resource_events()` subscribers.
  Pinned by
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes.rs`
  (`..._sizes_bare_request_packet_solicits_its_response` among them),
  `two_transport_loopback_requests_resource_form_sizes_probe.rs`,
  `two_transport_loopback_requests_resource_form_sizes_probe2.rs`,
  `two_transport_loopback_requests_resource_form_sizes_probe3.rs`,
  `two_transport_loopback_requests_resource_form_sizes_probe4.rs` (the
  receipt-less record's lifetime as a slow responder sees it),
  `two_transport_loopback_requests_resource_form_sizes_probe5.rs` (a
  lying `d` fails the receipt `Oversize` at the recheck, a completed or
  remotely cancelled response ends a receipt-less record, a bare
  `request_packet` record ends on completion, and the legacy-id limit is
  inclusive at both measurements),
  `two_transport_loopback_requests_resource_form_sizes_probe6.rs` (a
  limit set before or after the request Resource, or before a bare
  request packet, is kept, and a lying `d` under a
  receipt-less 16-byte or legacy-length record is caught at the
  post-assembly measurement and its `Complete` withheld),
  `two_transport_loopback_resources.rs`,
  `two_transport_loopback_resources_directions.rs`,
  `two_transport_loopback_resources_retries.rs`,
  `two_transport_loopback_resources_receipt_less_receiving.rs` (a
  two-segment response under a receipt-less id, stalled past the default
  request timeout, still completes),
  `two_transport_loopback_resources_reject_response.rs` (whose bare
  response fixtures now send the soliciting request Resource first, and
  whose reject test sends a second response under the rejected id and
  sees it dropped without a reject),
  `destination/link_parts/link_sections/pending_requests_tests.rs`, and
  with Python RNS 1.5.2 on the responding side by the reticulumd test
  `rust_to_python_request_receipt_resource_response_over_max_response_size_fails_oversize`
  (`python_request_size_limits.rs`: `Oversize` from the advertisement
  gate against a Python Resource reply, the link still serving afterwards).

- `Link::set_response_size_limit` composes with the request record in
  either order: called before `send_request_resource*` or `request_packet*`
  the limit survives the record those make without one, and called after
  it changes the record's limit alone, never its clock or request
  Resource. `Link::expect_response` keeps a limit already recorded under
  the id when given none. `Transport::request` still replaces the record
  whole, so a request sent without a limit under an id a displaced entry
  recorded one for does not inherit it. Pinned by
  `destination/link_parts/link_sections/response_packet_tests.rs` and
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe7.rs`
  (the public `expect_response` keeps a prior limit when given none and
  replaces it when given one).

- A request packet re-sent under the id of a record that is receiving its
  response, or whose request Resource is still in flight, no longer
  restarts that record's clock: `Link::note_request_sent` re-arms a running
  clock alone. A later segment advertisement refused by the record's limit
  cancels the partial assembly the record was receiving instead of
  orphaning it in the ResourceManager. The Link half, the record handing
  back what it was receiving, is pinned by
  `destination/link_parts/link_sections/response_record_tests.rs`; the wire
  half, the reject path sending that cancel, by
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe8.rs`
  (a later advertisement over the limit of a record receiving again
  cancels that partial assembly too).

- A record no receipt owns that is removed or replaced while receiving a
  response Resource hands that transfer back to be cancelled, like the
  receipt-owned entry does (`RNS/Link.py:1435`). Before, an over-limit
  response packet for a receipt-less `request_packet_with_max_response_size`
  record dropped the record with the inbound hashes, so no receiver cancel
  went out and the partial assembly went on to complete unmeasured, and a
  `Transport::request` or `send_request_resource*` re-sent under such a
  record's id left its transfer running. `take_response_limit_if_allowed`
  and `expect_response` keep their signatures and route the cancel through
  the link's owed cancels, which the transport drains on the link's next
  inbound packet, Resource packets included, before that packet's own
  advertisement is admitted. The cancel's own failure event is published,
  not routed, so a retry of the cancelled transfer admitted by that same
  packet keeps its fresh record; this holds by construction:
  `ResourceManager::cancel_incoming_response` hands the event back to its
  caller instead of queueing it, so it never enters the manager's event
  queue; everything the manager queued for this link before a Resource
  packet it admits (or a proof it handles) is routed by that packet's
  drain; a refused or unsolicited packet leaves the queue for the periodic
  drain, which routes it; other links' events wait for that periodic drain
  as well. Before, a Resource packet or proof drained the whole queue and
  published the other links' events unrouted, so a receipt on a sibling
  link could sit `Receiving` after its transfer was dropped. Pinned by
  `destination/link_parts/link_sections/response_record_tests.rs` and
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_cancel2.rs`
  (exactly one `ResourceReceiverCancel` reaches the responder), and
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe8.rs`
  (the public `expect_response` over a receipt-less record receiving its
  response: the displaced transfer is cancelled and the replacing record
  keeps or sets the limit), and
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe9.rs`
  (where the cancel leaves: an over-limit packet response sends it on that
  packet, a `send_request_resource*` re-sent under a receiving id cancels
  it in the call before the request Resource is advertised, and the cancel
  `expect_response` owes leaves on the link's next inbound packet, the
  responder's own receiver cancel included) and
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe10.rs`
  (the cancel owed to a displaced record runs before the responder's retry
  of that very advertisement is admitted: the retry is asked for parts
  again under the fresh record, which keeps its limit, and a later
  over-limit advertisement under the id is still refused with a receiver
  cancel; an advertisement for another id is admitted and assembled), and
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe11.rs`
  (a second displace-and-retry cycle on one id behaves like the first,
  and a wider limit set while displacing governs the re-admitted record),
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe12.rs`
  (an in-limit packet response answers a receipt-less `Receiving` record
  and spends it, no receiver cancel goes back, and a real many-part
  response over the legacy MTU still assembles) and
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe13.rs`
  (a manager failure queued before an unrelated Resource packet on the
  link still reaches the receipt as `Err(RequestError::Receive)`; this
  biases the race the receipt-timeouts fixture
  `..._failed_response_resource_fails_receive` runs against the retry
  worker so the inbound packet all but certainly wins),
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe14.rs`
  (a queued failure leaves on the advertisement another receipt admits,
  which still assembles; and on one admitting advertisement an owed cancel
  goes out once while a failure queued for a sibling link of the same
  connector fails that link's receipt `Receive`, with no receiver cancel on
  either link afterwards; and a refused advertisement on the link routes
  nothing, so a failure queued for that link reaches its receipt on the
  periodic drain),
  `transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe15.rs`
  (the responder's part requests and proof for a resource-form request on
  one link leave a sibling link's queued failure for the periodic drain,
  which fails that receipt `Receive` while the request is proved and
  answered), and `resource/tests_timeouts_lifecycle.rs`
  (`..._drain_events_for_link_leaves_other_links_events_queued`: a
  packet's drain takes its link's events in order and leaves the others
  queued in order; `..._drops_the_receiver_and_the_assembly_together`: a
  cancel finding both reports the transfer once, under the original hash).

- `Transport::send_direct`, `send_response_resource_with_compression` and
  the transport's link lookup delegate to free functions in
  `transport/request_dispatch.rs`, which the dispatch worker shares. No
  behaviour change. The `test_bridge` module moved from `transport/mod.rs`
  into `transport/test_bridge.rs`, unchanged. Pinned by
  `transport/tests_parts/two_transport_loopback_resources.rs` and
  `two_transport_loopback_resources_directions.rs`.

- `Link::request_payload` and `unpack_response_envelope` delegate to the new
  frames. The bytes are unchanged. The response decoder now refuses a
  request id that is not a 16-byte `bin` (a 16-byte `str` was accepted
  before, as `rmpv::Value::as_slice` reads both), nesting deeper than 128
  levels, the reserved marker, and a length prefix larger than the
  remaining input before anything is allocated. Pinned by
  `destination/request/tests.rs`, `tests/request_frame_wire.rs` and
  `request_payload_tests.rs`.

- `Transport::link` returns `Result<Arc<Mutex<Link>>, RnsError>` and fails
  fast with the new `RnsError::NoPath` when the path table has no next hop
  for the destination and the transport's `broadcast` is off. The request
  used to be dropped as `DroppedNoRoute` on the way out and the caller
  learned of it only when the pending link outlived its establishment
  timeout, which the transport sizes from the path as `RNS.Link.__init__`
  does: the first hop's timeout plus `ESTABLISHMENT_TIMEOUT_PER_HOP` (6 s)
  per hop, where a destination without a path entry counts as
  `PATHFINDER_M` (128) hops and has no first-hop metrics, so 6 s + 128 x
  6 s = 774 s, not the 12 s `DEFAULT_ESTABLISHMENT_TIMEOUT` earlier notes
  claimed. `NoPath` sends nothing, no link request and no path request;
  discovering the destination first is `Transport::request_path` plus
  `Transport::await_path`, then `link`. With `broadcast`
  on the request still goes out on every interface, as
  `RNS/Transport.py:1443` floods a packet without a path entry. `RnsError`
  is now `#[non_exhaustive]`. `delivery::send_via_link` and the
  lxmf-runtime link delivery surface that failure immediately instead of
  waiting out their activation timeout. The lxmf-runtime delivery fails
  fast only when its first attempt finds no path; a later attempt that
  finds none, after a pending link's expiry removed the path, spends that
  attempt in `await_path` and keeps the remaining attempts, and the final
  error carries both the activation failure and the missing path. Pinned by
  `transport/tests_parts/link_no_path_fast_fail.rs`,
  `tests/outbound_outcome_api.rs`
  (`link_without_a_path_fails_fast_and_repeatably_when_broadcast_is_off`),
  `delivery.rs`
  (`send_via_link_without_path_fails_before_the_activation_wait`),
  the reticulumd test
  `open_refreshed_remote_link_without_a_path_refreshes_once_and_fails` and
  the lxmf-runtime tests
  `link_delivery_without_path_fails_before_the_first_activation_wait` and
  `link_delivery_waits_for_a_path_that_vanished_between_attempts`; the two
  in-crate fast-fail pins bound the call at 500 ms (`delivery.rs` at 1 s).

## 0.14.1 - 2026-10-15

### Added

- `Link::rtt()` returns the link round-trip time: measured from the link
  request to the proof on the initiator (`RNS/Link.py:419`); on the
  responder the larger of its own measurement and the value in the
  initiator's RTT packet (`RNS/Link.py:518-522`); zero until then. Pinned by
  `transport/tests_parts/two_transport_loopback_lifecycle.rs`.

- `Transport::stop()` detaches every interface and waits for their workers,
  then cancels the transport and waits for the management task, up to a
  5 s budget after which whatever is still running is aborted and logged;
  a second call is a no-op. `Drop` still only cancels. Pinned by
  `two_transport_loopback_lifecycle.rs` and
  `two_transport_loopback_lifecycle_probe.rs`.

- `Transport::try_send_announce()` returns the announce build error to the
  caller instead of logging it. Pinned by the two lifecycle test files above.

- `rmpv` and `rand_core` are re-exported from the crate root so callers can
  name the exact versions the public API uses; the integration test
  `tests/crate_root_reexports.rs` exercises both through the crate root.

- `destination_hash::destination_address()` computes a destination address
  from a name hash and an identity hash (`RNS/Destination.py:116-130`).
  Pinned against `SingleInputDestination::new` by a unit test and against
  independently computed vectors by `tests/destination_address_kat.rs`.

- `AddressHash::short()` returns the first eight hex chars for log lines.
  Pinned by `short_is_first_eight_hex_chars` in `hash.rs`.

### Changed

- The crate version is `0.14.1`; the discovery announce carries it in the
  `TRANSPORT_VERS` field (`discovery/announce.rs`), so peers observe the fork
  patch release through discovery.

- Workspace clippy configuration names the tokio `MutexGuard`,
  `RwLockReadGuard` and `RwLockWriteGuard` types under
  `await-holding-invalid-types`, with the lint set to `allow` in the
  workspace and `reticulumd` lint tables until the existing hits are
  cleared.

### Fixed

- `AddressHash::new_from_hex_string`, `Identity::new_from_hex_string` and
  `PrivateIdentity::new_from_hex_string` sliced the input by byte offset and
  panicked on a multibyte UTF-8 char at a slice boundary. They now decode
  with `hex::decode` and return `RnsError::IncorrectHash` on any malformed
  input; `+`-prefixed byte pairs, which `u8::from_str_radix` tolerated, are
  now rejected too. Pinned by the parser tests in `hash.rs` and
  `identity/tests.rs`.

- `Transport::send_announce` panicked when the announce could not be built
  (app data too large for the packet buffer). It now logs at warn and
  returns. Pinned by `two_transport_loopback_lifecycle.rs`.

- An inbound Resource advertisement with a transfer size above
  `3 * MAX_EFFICIENT_SIZE` is dropped and logged at debug before any
  receiver state is created, matching the decode check in
  `RNS/Resource.py:1374`. Split Resources advertise each segment with its
  own size, so larger totals are unaffected. Pinned by
  `resource/tests_advert_limits.rs` and the over-cap probe in
  `two_transport_loopback_lifecycle.rs`.

- Multi-segment Resource advertisements and Resource retries were routed
  through `route_outbound_packet`, which never resolves a link id, so
  segments 2 and later of any Resource larger than `MAX_EFFICIENT_SIZE`
  were dropped as `DroppedNoRoute` unless `broadcast` was on. They are now
  sent on the link's bound interface like the first segment
  (`handle_resource_proof` and the resource retry worker), matching
  `RNS/Transport.py:1452-1454`; retry dispatch now resolves initiator-side
  links by link id as well (`out_links` is keyed by destination hash).
  Pinned, on the in-crate `two_transport_loopback` fixture
  (`transport/tests_parts/two_transport_loopback.rs`: two `Transport`s over a
  real TCP pair on 127.0.0.1, broadcast off), by `two_transport_loopback_resources.rs`,
  `two_transport_loopback_resources_directions.rs`,
  `two_transport_loopback_resources_retries.rs`,
  `two_transport_loopback_resources_gone_link.rs` and
  `resource_retry_link_lookup.rs`; proven with Python on either end by two
  ignored `reticulumd` interop tests
  (`python_channel_interop_parts/multi_segment_python_interop.rs`) that build
  the Rust `Transport` with broadcast off and move a 4 MiB + 1 byte
  (five-segment) response Resource in each direction, comparing SHA-256
  digests on both ends; the Python endpoint gains the
  `multi-segment-response` payload kind for them.

- `handle_link_resource_packet` sent a Resource advertisement reject
  (`ResourceReceiverCancel`) while still holding the link's mutex guard;
  `TransportHandler::send` re-locks that link in `note_link_packet_sent`,
  so any oversize request or response advertisement deadlocked the
  transport. The reject is now built under the guard and sent after it is
  dropped; the rejected advertisement still never reaches the
  `ResourceManager`. Pinned by
  `two_transport_loopback_resources_reject.rs` and
  `two_transport_loopback_resources_reject_response.rs`.

- `ResourceManager::track_prepared` now registers the outbound sender in
  `outgoing` before the caller writes the advertisement, so a fast peer's
  first part request is served instead of dropped; the `pending_outgoing`
  staging map is gone. `track_prepared` and
  `ResourceManager::confirm_outbound_dispatch` keep their signatures but
  change semantics: `track_prepared` places the sender in `outgoing` with
  `ResourceStatus::None`; `confirm_outbound_dispatch(_, true)` marks a
  still-`None` sender advertised in place and then, when an early request
  already served parts, moves it on to `Transferring` or (all parts
  served) `AwaitingProof` with the bounded proof budget, exactly as a
  post-confirm request would have; a sender an early request already
  failed keeps `Failed` for the retry poll to report `OutboundFailed`;
  `confirm_outbound_dispatch(_, false)` removes it and emits
  `OutboundFailed`; `cancel_outgoing` before the confirm now returns a
  `ResourceInitiatorCancel` packet and emits `OutboundCancelled`. Pinned by
  `resource/tests_split_unconfirmed.rs` and
  `resource/tests_split_unconfirmed_served.rs`; `tests_split_lazy.rs`,
  `tests_timeouts.rs` and `tests_timeouts_cleanup.rs` follow the sender into
  `outgoing`.

## 0.14.0 - 2026-10-14

Initial fork release, based on upstream `reticulum-rs-transport` 0.14.0.

### Changed

- Package renamed to `coyote-rns-transport`; the library target stays
  `rns_transport`.

### Removed

- The `println!` on link close in `Link::finalize_local_close`; the
  `log::warn!` on the next line carries the information. See
  [docs/fork/PATCHSET.md](https://github.com/Dark-Alex-17/coyote-rns-transport/blob/main/docs/fork/PATCHSET.md).
