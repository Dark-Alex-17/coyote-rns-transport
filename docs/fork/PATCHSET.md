# coyote-rns-transport patch set

One section per published fork release of `coyote-rns-transport`. Each
section names the upstream `reticulum-rs-transport` release the fork build is
based on, opens with a table of every file changed since the previous release
and the patch each change belongs to, and then lists every patch applied on
top of upstream, with the upstream site of the change and the fork commits
that introduced it. The package rename (`reticulum-rs-transport` to
`coyote-rns-transport`) and the pure rename edits to workspace manifests,
scripts, CI workflows and docs are not patches in this sense and are not
listed; lint-table changes that bind contributors (`clippy.toml` and the
manifest `[lints]` tables) are. Each patch header lists every commit a rebase
must re-apply: every commit that touches a file other than this ledger and
the crate `CHANGELOG.md` (code, tests, fixtures, scripts, doc comments).
Commits that only update this ledger are omitted.
`tools/scripts/patchset-ledger-check.sh` checks that the current section's
table equals the files changed since the previous release tag (files the
range deletes are told in the patch narrative, not tabled) and that every
commit in that range outside this ledger and the crate `CHANGELOG.md` is
cited in the section. The crate README
(`crates/libs/rns-transport/README.md`) carries the versioning policy, the
rebase recipe and a prose summary of the current patch list; this file is
the per-release ledger of the same patches, with commit hashes and file
sites, so a rebase can re-apply them one commit at a time. For fork-only
parity rows this file plus the crate README `## Known divergences from
Python RNS` are the parity ledger; `docs/status/*` matrices are not updated
per fork task.

## 0.19.3 (upstream 0.14.0)

Every file changed since the `0.19.2` release and the patch each change
belongs to. Patch ids: U1 is concurrent link reuse, U2 is ledger pin, U3 is
Python-in-the-loop concurrent link reuse interop, U4 is toolchain lint, U5
is over-limit cancel probes. The `concurrent link reuse` patch is fork
commits `6336a473` and `db787fea`.
The `ledger pin` patch is fork commit `6a2c2aa2`. The `Python-in-the-loop
concurrent link reuse interop` patch is fork commit `c385036b`. The
`toolchain lint` patch is fork commits `26f648d3` and `0e13bbaf`.
The `over-limit cancel probes` patch is fork commit `d17573a3`.
The `release 0.19.3` patch carries no other id and is fork commits
`e15cb55a`, `9fb1026a`, `1b31fcbd` and `2c5386d3`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | release 0.19.3 |
| `Cargo.toml` | release 0.19.3 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.19.3 |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release 0.19.3 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | ledger pin, release 0.19.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release 0.19.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | release 0.19.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_2_probe.rs` | release 0.19.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_3_probe.rs` | release 0.19.3 |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop.rs` | Python-in-the-loop concurrent link reuse interop |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/concurrent_links.rs` | Python-in-the-loop concurrent link reuse interop |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/harness.rs` | Python-in-the-loop concurrent link reuse interop |
| `crates/apps/reticulumd/tests/support/python_rns16_peer.py` | Python-in-the-loop concurrent link reuse interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.19.3 |
| `crates/apps/rns-tools/src/bin/rngit_parts/network.rs` | toolchain lint |
| `crates/libs/rns-rpc/src/rpc/daemon/sdk_paper_command_parts/rpcdaemon_sections/paper_uri_destination.rs` | toolchain lint |
| `crates/libs/rns-transport/CHANGELOG.md` | concurrent link reuse, ledger pin, Python-in-the-loop concurrent link reuse interop, toolchain lint, over-limit cancel probes, release 0.19.3 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.19.3 |
| `crates/libs/rns-transport/README.md` | concurrent link reuse, Python-in-the-loop concurrent link reuse interop, release 0.19.3 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.19.3 |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs` | toolchain lint |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_open.rs` | concurrent link reuse |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_stamped.rs` | concurrent link reuse |
| `crates/libs/rns-transport/src/transport/tests.rs` | concurrent link reuse |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_concurrent_link.rs` | concurrent link reuse |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe10.rs` | over-limit cancel probes |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe11.rs` | over-limit cancel probes |
| `docs/fork/PATCHSET.md` | concurrent link reuse, ledger pin, Python-in-the-loop concurrent link reuse interop, toolchain lint, over-limit cancel probes, release 0.19.3 |
| `docs/getting-started.md` | release 0.19.3 |

Fork commits `6336a473` and `db787fea`: U1, concurrent link reuse. `Transport::link`
(`crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_open.rs`)
read `out_links`, dropped the handler lock while it read the route and
built its request, then stored the new link with no re-check, so
concurrent calls to one destination each sent a link request and the last
store displaced the others. A displaced link's proof matched no out link
and the link timed out at its establishment timeout. The new link is now
stored through `store_out_link` (renamed from `store_restarted_out_link`
in `link_stamped.rs`), which keeps a link that is not closed when another
call stored it meanwhile; the call returns that link and drops its own
request unsent.
`link_stamped` stores its new link the same way. Python RNS keeps no out
link per destination (`RNS.Link` always opens a new one), so this is a fix
to the upstream crate's reuse, not a parity change. The loopback test
`concurrent_link_calls_to_one_destination_share_one_link_that_activates`
in `transport/tests_parts/two_transport_loopback_concurrent_link.rs` fires
six concurrent calls and requires one shared link, its activation within
five seconds and one in-link at the listener. The second has that test
wait 500 ms after the activation, so a duplicate request still in flight
would be registered before the in-links are counted, and require the
listener's in-links to hold the shared link id, as the stamped loopback
test does; it also has the README 0.19.3 block say a link that is not
closed.

Fork commit `6a2c2aa2`: U2, ledger pin. The full-hash ledger pin in
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
listed `Unreleased` ahead of the released sections while this section was
open; the release patch below drops that label. The 0.19.2 range pin
closed on its release tag and slices its section by heading, so no probe
changed.

Fork commit `c385036b`: U3, Python-in-the-loop concurrent link reuse
interop. The live peer
`crates/apps/reticulumd/tests/support/python_rns16_peer.py` gains
`--link-cost`: its destination announces that link cost
(`RNS/Destination.py:371` at RNS 1.6.2), and at 0 a link request needs no
stamp (`RNS/Stamps.py:268-273`), so the Rust node sends a plain key and
`Transport::link` takes the path U1 fixed; stamped requests to one
destination already wait for one grind. `PeerOptions` in
`python_rns_1_6_interop_parts/harness.rs` passes the cost, and
`run_live_multi_thread` in `python_rns_1_6_interop.rs` runs a test on
worker threads. The new part `python_rns_1_6_interop_parts/concurrent_links.rs`,
run as `concurrent_links_share_one_link_local` and
`concurrent_links_share_one_link_tcp`, starts four `link()` calls together
on worker threads and requires one shared link that activates and echoes a
packet, and exactly one `link_established` from Rust at the peer, which
proves every valid request as a new link (`RNS/Destination.py:548-551`,
`RNS/Link.py:190-232`). It fails on the code before U1. The tests carry
the hil-pr ignore reason, so the `verify.yml` step that runs the binary's
ignored tests runs them against the pinned checkout. The crate
`CHANGELOG.md` `### Fixed` bullet and the README 0.19.3 block name the
proof.

Fork commits `26f648d3` and `0e13bbaf`: U4, toolchain lint. No behaviour change. Stable
clippy 0.1.101 (rustc 1.101.0) flags two closures that only substitute a
value: `map_or_else(|| parsed.uri.len(), Vec::len)` in
`crates/libs/rns-rpc/src/rpc/daemon/sdk_paper_command_parts/rpcdaemon_sections/paper_uri_destination.rs`
becomes `map_or`, and `per_bit_latency` in
`crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs`
uses `then_some` for the division of a bitrate already checked non-zero.
The second moves the periodic cleanup test module of
`crates/apps/rns-tools/src/bin/rngit_parts/network.rs` to the end of the
file, where `items_after_test_module` wants it.

Fork commit `d17573a3`: U5, over-limit cancel probes. No behaviour change.
An over-limit response advertisement while the record is receiving a
transfer sends two receiver cancels, the refusal of the advertisement and
the cancel of the partial assembly (`RNS/Resource.py:157-162` and
`RNS/Resource.py:1113-1139` at RNS 1.6.2), as two packets one after the
other. The retry test in
`transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe10.rs`
and both refusal steps in `..._probe11.rs` awaited one cancel, and
`await_link_packets` returns once a 50 ms poll has seen that many, so a poll
between the two packets left the second for the final no-further-cancel
count, which read 1. Under load on Linux every failing run had seen one
cancel at that step and every passing run two. The three steps now require
exactly two, as `..._probe8.rs` already awaits for the same step, and the
final count still requires none after them.

Fork commits `e15cb55a`, `9fb1026a`, `1b31fcbd` and `2c5386d3`: release 0.19.3. The
first bumps the crate version to 0.19.3 at every manifest and
consumer-snippet site (`Cargo.toml`,
`crates/libs/rns-transport/Cargo.toml`, `crates/apps/reticulumd/Cargo.toml`,
`crates/apps/rns-tools/Cargo.toml`, the snippet in
`crates/libs/rns-transport/README.md` and `docs/getting-started.md`) and in
`Cargo.lock` and `crates/libs/rns-transport/fuzz/Cargo.lock`, where each
lock changes only its version line, and retargets the two hand pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` to `0.19.3`; the
root `VERSION` file stays. In the same commit it renames the crate
`CHANGELOG.md` `## Unreleased` section to `## 0.19.3 - 2026-12-30`, with
`### Changed` opening on the version bullet (0 semver findings against
`v0.19.2`) and the restated include-set bullet naming eighteen parts,
which reads the ledger pin in the past tense, and `### Fixed` keeping the
concurrent link reuse bullet; it adds the 0.19.3 block to the
`## Patch list` of the crate README, folded into the intro sentence with
the 0.19.2 block left as a standalone paragraph. The full-hash label pin
in `ledger_contract.rs` drops `Unreleased` and returns its doc to the
release-tree wording, and both label pins read `0.19.3` first; the
`release_0_19_2_probe.rs` date pin keeps only its `contains` check, its
ledger pin slices the 0.19.2 section by heading, its patch-list pin keeps
the 0.19.2 block's order and consumer note without the opening and
dependency snippet pins, and its hand-pins test moves to the new
`release_0_19_3_probe.rs`, included from `fork_release_docs_contract.rs`,
which also holds this section to exactly the commits of
`coyote-rns-transport-v0.19.2` up to the `coyote-rns-transport-v0.19.3`
tag once that is reachable and `HEAD` before; `readme_patch_list.rs`
names the four probes that pin the 0.19.3, 0.19.2, 0.19.1 and 0.19.0
blocks. The second closes the range pin in `release_0_19_2_probe.rs` on
the `coyote-rns-transport-v0.19.2` tag only, skipping in so many words
until the tag is reachable, since `HEAD` now carries commits that section
does not cite. The third has `release_0_19_3_probe.rs` read `e15cb55a` in
the release legend and its paragraph header, as the 0.19.2 probe reads its
cut commit. The fourth has the same probe require the `### Fixed` bullet
and the README 0.19.3 block to name
`python_rns_1_6_interop_parts/concurrent_links.rs`.
The ledger commits that add and extend this section are
omitted from the patch headers like every commit whose changes touch only
this file.

## 0.19.2 (upstream 0.14.0)

Every file changed since the `0.19.1` release and the patch each change
belongs to. Patch ids: U1 is receiver retry budget, U2 is interop harness
hardening, U3 is ledger pin, U4 is Python-in-the-loop receiver retry budget
interop. The `receiver retry budget` patch is fork
commits `5133bf22`, `6f2ff067` and `f47885cc`. The `interop harness
hardening` patch is fork commits `29d44830`, `9e958866`, `cdfbff0c`,
`64a37b25` and `2d4e74de`. The `ledger pin` patch is fork commit
`fa91b345`. The `Python-in-the-loop receiver retry budget interop` patch is
fork commits `038c44e1` and `acca47b9`.
The `release 0.19.2` patch carries no other id and is fork commits
`8a8a3942`, `aaf4f08c`, `1306247b` and `7f696f13`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | release 0.19.2 |
| `Cargo.toml` | release 0.19.2 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.19.2 |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release 0.19.2 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | ledger pin, release 0.19.2 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release 0.19.2 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | release 0.19.2 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_1_probe.rs` | release 0.19.2 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_2_probe.rs` | release 0.19.2 |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop.rs` | Python-in-the-loop receiver retry budget interop |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/harness.rs` | Python-in-the-loop receiver retry budget interop |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/resource_retry_budget.rs` | Python-in-the-loop receiver retry budget interop |
| `crates/apps/reticulumd/tests/support/python_rns16_peer.py` | Python-in-the-loop receiver retry budget interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.19.2 |
| `crates/libs/rns-transport/CHANGELOG.md` | receiver retry budget, interop harness hardening, ledger pin, Python-in-the-loop receiver retry budget interop, release 0.19.2 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.19.2 |
| `crates/libs/rns-transport/README.md` | Python-in-the-loop receiver retry budget interop, release 0.19.2 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.19.2 |
| `crates/libs/rns-transport/src/resource/receiver.rs` | receiver retry budget |
| `crates/libs/rns-transport/src/resource/tests_timeouts.rs` | receiver retry budget |
| `crates/libs/rns-transport/src/resource/tests_timeouts_cleanup.rs` | receiver retry budget |
| `docs/fork/PATCHSET.md` | receiver retry budget, interop harness hardening, ledger pin, Python-in-the-loop receiver retry budget interop, release 0.19.2 |
| `docs/getting-started.md` | release 0.19.2 |
| `tools/interop/adapters/rns-rs-control/Cargo.lock` | interop harness hardening |
| `tools/interop/adapters/rns-rs-control/Cargo.toml` | interop harness hardening |
| `tools/interop/adapters/rns-rs-control/src/bin/shared_client.rs` | interop harness hardening |
| `tools/interop/adapters/rns-rs-control/src/main.rs` | interop harness hardening |
| `tools/interop/independent-implementations.toml` | interop harness hardening |
| `tools/scripts/independent_interop_gate.py` | interop harness hardening |
| `tools/scripts/independent_interop_reticulum_go.py` | interop harness hardening |
| `tools/scripts/independent_interop_rns_rs.py` | interop harness hardening |
| `tools/scripts/independent_interop_support.py` | interop harness hardening |
| `tools/scripts/test_independent_interop_gate.py` | interop harness hardening |
| `tools/scripts/test_independent_interop_reticulum_go.py` | interop harness hardening |
| `tools/scripts/test_independent_interop_support.py` | interop harness hardening |

Fork commits `5133bf22`, `6f2ff067` and `f47885cc`: U1, receiver retry
budget. A newly accepted part resets the inbound Resource's retry count to
zero in
`ResourceReceiver` (`crates/libs/rns-transport/src/resource/receiver.rs`),
as `Resource.receive_part` restores the whole retry budget on every new
part (`RNS/Resource.py:847-852`), so only consecutive timeouts fail an
inbound transfer. Before, every timeout over the life of the transfer
counted against one budget, and a long transfer over a slow or lossy
link could exhaust it while parts were still arriving. Duplicate and
out-of-window parts leave the count alone, as they leave `last_progress`
alone, so they cannot keep a stalled transfer alive.
`resource_receiver_retry_budget_resets_when_a_new_part_arrives` in
`resource/tests_timeouts_cleanup.rs` pins the reset on each new part.
`resource_receiver_retry_budget_ignores_duplicate_and_out_of_window_parts`
in the same file pins that a duplicate of an accepted in-window part and a
hashmap part past the receive window leave a raised count unchanged, and
that the receiver still fails with `retry_limit_exhausted` after the
remaining consecutive timeouts. The existing active-transfer test in
`resource/tests_timeouts.rs` now expects a count of zero after the parts
arrive.

Fork commits `29d44830`, `9e958866`, `cdfbff0c`, `64a37b25` and
`2d4e74de`: U2, interop harness hardening. Interop test tooling only, no
library change. The pinned Reticulum-Go v1.0.1 (upstream 48f15178) wedged in
nightly runs 48706079716 and 47603039799: its 5 s maintenance ticker
logged its last tick at 03:37:09.238, and `SendPacket` logged "Sending
packet" at 09.585 with no "Interface sending bytes" after it, while holding
the transport lock (upstream pkg/transport/transport.go lines 363 and
2513). Reporting that wedge upstream is a follow-up. The harness
WebSocket frame-read desync fixed here is a real but separate bug.
The first reads each Reticulum-Go WebSocket control frame atomically in
`tools/scripts/independent_interop_reticulum_go.py`: a socket timeout
between the frame header and its payload consumes nothing, where it used
to drop the header and desync the event stream. When a scenario in a
Reticulum-Go topology fails, the Go peer runs under `GOTRACEBACK=all` and
gets SIGQUIT before teardown (`ManagedProcess.dump_stacks` in
`tools/scripts/independent_interop_support.py`), so its goroutine stacks
land in the peer log and the next wedge leaves a goroutine dump. The
LXMF-rs probe's `RUST_LOG` reads
`LXMF_INTEROP_PROBE_RUST_LOG` and defaults to `info` with per-packet
`rns_transport::iface::tcp_client` debug. The second bumps the rns-rs peer
in `tools/interop/independent-implementations.toml` and the
`rns-rs-control` adapter from `rns-net-v0.7.0` to `rns-net-v0.14.0`
(upstream c0b64ee7). The old pin compressed an outgoing Resource inline on its
driver loop, so a 50 MiB payload stalled keepalives past the 10 s stale
timer and the Link went stale; upstream fixed that in 9d08d9c2 and
8b9bcdbe, which move the compression off the driver loop and probe
before marking a Link stale. The adapter follows the async `announce` and
`send_packet` API, and an rns-rs-originated Resource now goes through a
`send_resource` control command of the adapter
(`tools/interop/adapters/rns-rs-control/src/main.rs`), because rns-ctl
caps HTTP request bodies at 4 MiB. The third is the user-approved gate
update in `tools/scripts/independent_interop_gate.py`: with
`rns-net-v0.14.0` the bidirectional Channel exchange and proof, the
LXMF-rs to rns-rs path request and the bidirectional Link teardown they
unblock are required passes instead of allowed peer divergences.
The fourth makes `free_port()` in
`tools/scripts/independent_interop_support.py` remember every port it has
issued in the run and never hand one out twice. It closes its probe
socket before returning, so the OS could offer the same port again, and
two roles of one topology could get it: nightly runs saw an rns-rs
gravity endpoint fail to bind the TCP server port a low-gravity
transport's control already held, and an rns-rs chaos control port
collide with the LXMF-rs control, which then answered the `health` probe
with an unknown-method error.
The fifth also sends that SIGQUIT when an exception propagates out of a
Reticulum-Go session, at most once per session, through `GoStackDump` in
`tools/scripts/independent_interop_reticulum_go.py`, which both session
context managers share.

Fork commit `fa91b345`: U3, ledger pin. The full-hash ledger pin in
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
listed `Unreleased` ahead of the released sections while this section was
open; the release patch below drops that label. The 0.19.1 and 0.19.0
range pins slice their sections by heading, so no probe changed.

Fork commits `038c44e1` and `acca47b9`: U4, Python-in-the-loop receiver retry budget
interop. The live peer
`crates/apps/reticulumd/tests/support/python_rns16_peer.py` gains
`--drop-part-requests`: it wraps `RNS.Resource.request`, which the link
hands every `RESOURCE_REQ` for an outgoing Resource
(`RNS/Link.py:1218` at RNS 1.6.2), so that the Resource it sends ignores
that many part requests, never two in a row and never one asking for more
hashmap, and reports each as `part_request_dropped`. A dropped request
stalls the round until the Rust receiver times out and retries, and the
retry is answered. `RustNode::new_with_config` in
`python_rns_1_6_interop_parts/harness.rs` lets a test adjust the
`TransportConfig`, and `PeerOptions` passes the drop count. The new part
`python_rns_1_6_interop_parts/resource_retry_budget.rs`, run as
`resource_retry_budget_resets_on_new_parts_local` from
`python_rns_1_6_interop.rs`, holds the Rust receiver to three retries at a
one-second interval, holds the link to a 500-byte MTU so the peer's
Resource crosses as 64 parts of 464 bytes, has the peer ignore six part
requests, and requires the peer's advert to map enough parts for every drop
to land, the transfer to complete with the peer's hash and the peer to
report all six drops. A budget spent over the life of the transfer would
have failed it after two timeouts, since the request that accepts the
advertisement counts as one retry. The test carries the hil-pr ignore
reason, so the `verify.yml` step that runs the binary's ignored tests runs
it against the pinned checkout. The crate `CHANGELOG.md` `### Fixed`
bullet and the README 0.19.2 block name the proof.

Fork commits `8a8a3942`, `aaf4f08c`, `1306247b` and `7f696f13`: release
0.19.2. The first bumps the crate version to 0.19.2 at every manifest and
consumer-snippet site (`Cargo.toml`,
`crates/libs/rns-transport/Cargo.toml`, `crates/apps/reticulumd/Cargo.toml`,
`crates/apps/rns-tools/Cargo.toml`, the snippet in
`crates/libs/rns-transport/README.md` and `docs/getting-started.md`) and in
`Cargo.lock` and `crates/libs/rns-transport/fuzz/Cargo.lock`, where each
lock changes only its version line, and retargets the two hand pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` to `0.19.2`; the
root `VERSION` file stays. In the same commit it renames the crate
`CHANGELOG.md` `## Unreleased` section to `## 0.19.2 - 2026-12-15`, with
`### Changed` opening on the version bullet (0 semver findings against
`v0.19.1`) and the restated include-set bullet naming seventeen parts, the
interop tooling bullet reading the ledger pin in the past tense, and
`### Fixed` keeping the receiver retry budget bullet; it adds the 0.19.2
block to the `## Patch list` of the crate README, folded into the intro
sentence with the 0.19.1 block left as a standalone paragraph. The
full-hash label pin in `ledger_contract.rs` drops `Unreleased` and returns
its doc to the release-tree wording, and both label pins read `0.19.2`
first; the `release_0_19_1_probe.rs` date pin keeps only its `contains`
check, its ledger pin slices the 0.19.1 section by heading, its patch-list
pin keeps the 0.19.1 block's order and consumer note without the opening
and dependency snippet pins, and its hand-pins test moves to the new
`release_0_19_2_probe.rs`, included from `fork_release_docs_contract.rs`,
which also holds this section to exactly the commits of
`coyote-rns-transport-v0.19.1` up to the `coyote-rns-transport-v0.19.2`
tag once that is reachable and `HEAD` before; `readme_patch_list.rs`
names the three probes that pin the 0.19.2, 0.19.1 and 0.19.0 blocks.
The second closes the range pin in `release_0_19_1_probe.rs` on the
`coyote-rns-transport-v0.19.1` tag only, skipping in so many words until
the tag is reachable, since `HEAD` now carries commits that section does
not cite. The third has `release_0_19_2_probe.rs` read `8a8a3942` in the
release legend and its paragraph header, as the 0.19.1 probe reads its
cut commit. The fourth has the same probe require the `### Fixed` bullet
and the README 0.19.2 block to name
`python_rns_1_6_interop_parts/resource_retry_budget.rs`.
The ledger commits that add and extend this section are omitted from the
patch headers like every commit whose changes touch only this file.

## 0.19.1 (upstream 0.14.0)

Every file changed since the `0.19.0` release and the patch each change
belongs to. Patch ids: S1 is request data bytes, S2 is Python-in-the-loop
request data bytes interop. The `request data bytes` patch is fork commits
`b53bea19` and `02c4ca48`. The `Python-in-the-loop request data bytes
interop` patch is fork commits `e10cd5cb` and `02c4ca48`.
The `release 0.19.1` patch carries no other id and is fork commits
`e6b01206`, `12e01fd3` and `02989ff5`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | release 0.19.1 |
| `Cargo.toml` | release 0.19.1 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.19.1 |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release 0.19.1 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | release 0.19.1 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release 0.19.1 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | release 0.19.1 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_5_probe.rs` | release 0.19.1 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_0_probe.rs` | release 0.19.1 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_1_probe.rs` | release 0.19.1 |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop.rs` | Python-in-the-loop request data bytes interop |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/harness.rs` | Python-in-the-loop request data bytes interop |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/requests.rs` | Python-in-the-loop request data bytes interop |
| `crates/apps/reticulumd/tests/support/python_rns16_peer.py` | Python-in-the-loop request data bytes interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.19.1 |
| `crates/libs/rns-transport/CHANGELOG.md` | request data bytes, Python-in-the-loop request data bytes interop, release 0.19.1 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.19.1 |
| `crates/libs/rns-transport/README.md` | request data bytes, Python-in-the-loop request data bytes interop, release 0.19.1 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.19.1 |
| `crates/libs/rns-transport/src/destination/request/frame.rs` | request data bytes |
| `crates/libs/rns-transport/src/destination/request/inbound.rs` | request data bytes |
| `crates/libs/rns-transport/src/destination/request/tests.rs` | request data bytes |
| `crates/libs/rns-transport/src/transport/request_dispatch.rs` | request data bytes |
| `crates/libs/rns-transport/src/transport/tests.rs` | request data bytes |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_data_bytes.rs` | request data bytes |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_outcome.rs` | request data bytes |
| `docs/fork/PATCHSET.md` | request data bytes, Python-in-the-loop request data bytes interop, release 0.19.1 |
| `docs/getting-started.md` | release 0.19.1 |

Fork commits `b53bea19` and `02c4ca48`: S1, request data bytes. A request handler can read
the msgpack bytes of the request body, `unpacked_request[2]`
(`RNS/Link.py:808`), exactly as the requester sent them.
`RequestFrame::decode_with_data_bytes`, crate-internal in
`crates/libs/rns-transport/src/destination/request/frame.rs`, runs the
same validating walk and value read as `RequestFrame::decode`, which now
delegates to it, then walks the outer array's first two elements to find
the slice of the input that encodes the third; any of the three array
headers is accepted, so a non-minimal arity encoding is read as Python's
`umsgpack.unpackb` reads it. `InboundRequest`
(`destination/request/inbound.rs`) keeps the bytes beside the decoded
value and exposes them as `data_bytes()` and, owned with the value and
the outcome tracker, `into_parts_with_bytes()`; `dispatch_one` in
`transport/request_dispatch.rs`, the one construction site for the packet
and Resource forms, passes them in. `RequestFrame`'s public API and
`PartialEq` are unchanged. Python passes only the decoded value to the
handler (`RNS/Link.py:831`), so the bytes are fork-only. Two loopback
tests in `transport/tests_parts/two_transport_loopback_requests_data_bytes.rs`
send a `bin32`-encoded 3-byte body as a request packet and as a request
Resource and read it back byte for byte, differing from the `rmpv` and
`rmp` re-encodings; `destination/request/tests.rs` covers non-minimal
array headers, nested map and nil data, and its fuzz smoke checks that
the new path never panics and agrees with `decode`.
The second commit keeps the decoded bytes borrowed in `dispatch_one` and
copies them only when the `InboundRequest` is built, so a request dropped
for an unknown destination, the size limit or the allow list allocates
nothing for them.

Fork commits `e10cd5cb` and `02c4ca48`: S2, Python-in-the-loop request data bytes interop.
The live peer `crates/apps/reticulumd/tests/support/python_rns16_peer.py`
gains `--request-path`: on the link it dials it sends a 3-byte body as a
request packet and a body 512 bytes over the link MDU as a request
Resource, the two forms `Link.request` picks between (`RNS/Link.py:598-622`
at RNS 1.6.2), and reports each request id, form, and the length, sha256
and first bytes of `umsgpack.packb(data)`. `PeerOptions` in
`python_rns_1_6_interop_parts/harness.rs` passes the path, and the new
part `python_rns_1_6_interop_parts/requests.rs`, run as
`request_data_bytes_both_forms_local` from `python_rns_1_6_interop.rs`,
registers a Rust handler that records `data_bytes()` and checks that both
requests arrive under the peer's request ids with exactly the bytes the
peer packed and that the peer receives both responses. The test carries
the hil-pr ignore reason, so the `verify.yml` step that runs the binary's
ignored tests runs it against the pinned checkout. The crate
`CHANGELOG.md` `### Added` bullet and the README 0.19.1 block name the
proof.
The second commit leaves the test's `#[ignore]` line in the same shape as
its sibling live tests.

Fork commits `e6b01206`, `12e01fd3` and `02989ff5`: release 0.19.1. The first bumps the
crate version to 0.19.1 at every manifest and consumer-snippet site
(`Cargo.toml`,
`crates/libs/rns-transport/Cargo.toml`, `crates/apps/reticulumd/Cargo.toml`,
`crates/apps/rns-tools/Cargo.toml`, the snippet in
`crates/libs/rns-transport/README.md` and `docs/getting-started.md`) and in
`Cargo.lock` and `crates/libs/rns-transport/fuzz/Cargo.lock`, where each
lock changes only its version line, and retargets the two hand pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` to `0.19.1`; the
root `VERSION` file stays. In the same commit it adds
`## 0.19.1 - 2026-12-12` to the crate `CHANGELOG.md` with `### Added`
naming `data_bytes` and `into_parts_with_bytes` and `### Changed` opening
on the version bullet (0 semver findings against `v0.19.0`) and the
restated include-set bullet naming sixteen parts, and adds the 0.19.1
block to the `## Patch list` of the crate README, folded into the intro
sentence with the 0.19.0 block left as a standalone paragraph. The label
pins in `ledger_contract.rs` read `0.19.1` first with no `Unreleased`
label; the `release_0_19_0_probe.rs` date pin keeps only its `contains`
check, its ledger pin slices the 0.19.0 section by heading, its patch-list
pin keeps the 0.19.0 block's order and consumer note without the opening
and dependency snippet pins, and its hand-pins test moves to the new
`release_0_19_1_probe.rs`, included from `fork_release_docs_contract.rs`,
which also holds this section to exactly the commits of
`coyote-rns-transport-v0.19.0` up to the `coyote-rns-transport-v0.19.1`
tag once that is reachable and `HEAD` before; `readme_patch_list.rs`
names the two probes that pin the 0.19.1 and 0.19.0 blocks. The second has
`release_0_19_1_probe.rs` read `e6b01206` in the release legend and its
paragraph header, as the 0.19.0 probe reads its cut commit, and require
the README 0.19.1 block to name `python_rns_1_6_interop_parts/requests.rs`.
The third closes the range pins in `release_0_19_0_probe.rs` and
`release_0_18_5_probe.rs` on their release tags only, skipping in so many
words until the tag is reachable, since `HEAD` now carries commits those
sections do not cite.
The ledger commits that add and extend this section are omitted from the
patch headers like every commit whose changes touch only this file.

## 0.19.0 (upstream 0.14.0)

Every file changed since the `0.18.5` release and the patch each change
belongs to. Patch ids: R1 is ci macos runner, R2 is stamp math,
R3 is stamp grinder, R4 is stamp policy, R5 is announce receive, R6 is announce emit, R7 is announce emit transport, R8 is connect cancel test, R9 is stamp persistence, R10 is stamped path requests, R11 is stamped link requests, R12 is resource 1.6 deltas, R13 is rpc additive fields, R14 is request timestamp interop, R15 is rpc rate table, R16 is python 1.6 reference pin, R17 is discovery 1.6 format, R18 is discovery receive worker, R19 is discovery auto-connect, R20 is resource hashmap stride, R21 is Python-in-the-loop python 1.6 live interop, R22 is python 1.6 test hardening, R23 is release debt. The `ci macos runner` patch is fork commits
`2e1cd507`, `2fd17928` and `6cc8c6e3`. The `stamp math` patch is fork
commits `d4cfa857`, `f3e5e1e1`, `06da6014` and `9287dd1b`. The `stamp
grinder` patch is fork commits `1243db8f`, `818b4976`, `bcbfd906`,
`29d2edd4` and `25199e62`. The `stamp policy` patch is fork commits
`fa7ae9a1`, `f077dfac`, `3a19aec7`, `fb6ac7d3`, `e0830697`, `2be1864d`,
`0556922b` and `9eb87c99`. The `announce receive` patch is fork commits
`428bac07`, `996becef`, `4285db02`, `2be1864d`, `a0a4672b`, `ee251ad7`,
`45951ffd`, `da14fdae`, `3b06bd0f`, `ca3fe65c`, `2c205cae`, `ec77a9ba`,
`b50359f4`, `b57d7f55`, `138f4725`, `12bdefda`, `b250e36a` and `90654660`. The `announce emit` patch is fork commits `419c7450`, `7def95b6`, `f29c119a`, `38d6d72a`, `883df6b7` and `c6e602ec`. The `announce emit transport` patch is fork commits `d32b35b1`, `c0b623d6`, `124e93e7`, `a3b8a09f`, `32462e7c`, `02dd2e27`, `62acfa52`, `b22ac55b`, `5d5dff88`, `aeabc7c4`, `6029860c`, `9e68211b`, `5b4d83ca`, `810d3146`, `aab75964`, `6fdba46b`, `dfdf367c`, `66740fc6`, `bf10de3b`, `b50359f4`, `b57d7f55`, `ef7f5607`, `9f8f007a`, `da148adb`, `7c276d41`, `f1fa97a0`, `12bdefda`, `f83466e4`, `f5e3647e`, `619f39f7`, `4f4680c7`, `ae9bf2c5` and `6ee9406d`. The `connect cancel test` patch is fork commits `ab4cdb12`, `bf10de3b`, `b50359f4`, `138f4725`, `9b2cc7f7` and `6e48b468`. The `stamp persistence` patch is fork commits `35e57326`, `69cd3e33`, `e3cdca48`, `4118adb6`, `7e2f0f40`, `5ef893e5` and `9719b46e`. The `stamped path requests` patch is fork commits `c54dcd81`, `23e555ff`, `cf953902`, `9715e398`, `00c62be7` and `4d765a34`. The `stamped link requests` patch is fork commits `7d2feb8c`, `b7df73fe`, `2b5fa26c` and `10479bc4`. The `resource 1.6 deltas` patch is fork commits `8f6a6e5d`, `5653cbf3` and `14dbb237`. The `rpc additive fields` patch is fork commits `f5ca2193`, `4c9fc454` and `f0df68a5`. The `request timestamp interop` patch is fork commits `210c92bf`, `73dca79a` and `6dbdebb4`. The `rpc rate table` patch is fork commits `91695d86`, `a4cc909e`, `983ac64d` and `015801b2`. The `python 1.6 reference pin` patch is fork commits `b0f995ec` and `8085ef8f`. The `discovery 1.6 format` patch is fork commits `f3aa9f4d` and `b7a5d47b`. The `discovery receive worker` patch is fork commits `76f26119`, `1dcace3d` and `95fdbe49`.
The `discovery auto-connect` patch is fork commits `95398833` and `4d4545ac`.
The `resource hashmap stride` patch is fork commits `cb13b50e`, `05978a66`, `bc351958`, `6e2e0f00` and `d6c11b14`.
The `Python-in-the-loop python 1.6 live interop` patch is fork commit `a5937dd1`.
The `python 1.6 test hardening` patch is fork commit `03f487b2`.
The `release debt` patch is fork commits `565bc03b`, `9ab23c0b`, `af87e586`, `f0604ab1`, `5722534e`, `e96d174e`, `3e73a394`, `ed1dbe9d`, `9be93b46`, `c8ea4c94`, `c6e3dc0f`, `33941742`, `5ae3b092`, `83e54d99`, `5c5604b2` and `919e2d43`.
The `release 0.19.0` patch carries no other id and is fork commits
`f0f2df5b`, `2b564170`, `3401e7f3` and `da83424c`.

| File | Patch |
| --- | --- |
| `.github/workflows/ci-full.yml` | ci macos runner, stamp policy |
| `.github/workflows/ci.yml` | ci macos runner, stamp policy |
| `.github/workflows/verify.yml` | rpc rate table, python 1.6 reference pin, Python-in-the-loop python 1.6 live interop |
| `Cargo.lock` | release 0.19.0 |
| `Cargo.toml` | release 0.19.0 |
| `crates/apps/reticulumd/Cargo.toml` | stamp policy, announce emit transport, release 0.19.0 |
| `crates/apps/reticulumd/src/bin/reticulumd/announce_send.rs` | announce emit transport |
| `crates/apps/reticulumd/src/bin/reticulumd/announce_send_tests.rs` | announce emit transport |
| `crates/apps/reticulumd/src/bin/reticulumd/announce_worker.rs` | announce emit transport, discovery 1.6 format |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup_parts/shared_instance_attach_probe_tests.rs` | announce emit transport |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_parts/configure_startup_rpc_token_auth.rs` | announce emit transport |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_parts/module_core.rs` | announce emit transport, discovery 1.6 format |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_transport.rs` | stamp policy, stamp persistence, release debt |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_announce.rs` | announce emit transport |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_service_identity.rs` | announce emit transport |
| `crates/apps/reticulumd/src/bin/reticulumd/discovery_publish.rs` | discovery 1.6 format, discovery auto-connect, release debt |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_control_parts/test_validated_peer_links.rs` | release debt |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_control_parts/test_validated_peer_links_sections/control_request_requested_at.rs` | release debt |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_control_parts/test_validated_peer_links_sections/core_tests.rs` | release debt |
| `crates/apps/reticulumd/src/bin/reticulumd/main.rs` | announce emit transport |
| `crates/apps/reticulumd/src/bin/reticulumd/test_log.rs` | announce emit transport |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | python 1.6 reference pin, python 1.6 test hardening, release 0.19.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ci_stamp_policy_flags_probe.rs` | python 1.6 reference pin |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/hil_exact_lists_probe.rs` | python 1.6 test hardening |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | ci macos runner, release 0.19.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract_fixtures.rs` | release 0.19.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release 0.19.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | release 0.19.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_5_probe.rs` | ci macos runner, release 0.19.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_0_probe.rs` | release 0.19.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs` | announce receive |
| `crates/apps/reticulumd/tests/fuzz_campaign_contract.rs` | announce receive, stamped path requests, resource 1.6 deltas |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop.rs` | Python-in-the-loop python 1.6 live interop, python 1.6 test hardening, release debt |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/env.rs` | Python-in-the-loop python 1.6 live interop |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/harness.rs` | Python-in-the-loop python 1.6 live interop, release debt |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/rate_table.rs` | Python-in-the-loop python 1.6 live interop, python 1.6 test hardening |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/resources.rs` | Python-in-the-loop python 1.6 live interop, release debt |
| `crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/scenarios.rs` | Python-in-the-loop python 1.6 live interop, release debt |
| `crates/apps/reticulumd/tests/stamp_policy_legacy_feature.rs` | stamp policy |
| `crates/apps/reticulumd/tests/stamp_policy_pins.rs` | stamp policy |
| `crates/apps/reticulumd/tests/support/python_rns16_peer.py` | Python-in-the-loop python 1.6 live interop, release debt |
| `crates/apps/rns-tools/Cargo.toml` | stamp policy, release 0.19.0 |
| `crates/apps/rns-tools/src/bin/independent_interop_node/announce.rs` | announce emit transport |
| `crates/apps/rns-tools/src/bin/independent_interop_node/announce_tests.rs` | announce emit transport |
| `crates/apps/rns-tools/src/bin/independent_interop_node/events.rs` | stamp policy |
| `crates/apps/rns-tools/src/bin/independent_interop_node/mod.rs` | announce emit transport |
| `crates/apps/rns-tools/src/bin/independent_interop_node/model.rs` | stamp policy |
| `crates/apps/rns-tools/src/bin/independent_interop_node/node.rs` | stamp policy, announce emit transport |
| `crates/apps/rns-tools/src/bin/rncp_parts/network.rs` | stamp policy, announce emit transport |
| `crates/apps/rns-tools/src/bin/rncp_parts/server.rs` | announce emit transport |
| `crates/apps/rns-tools/src/bin/rngit_parts/native_client.rs` | stamp policy |
| `crates/apps/rns-tools/src/bin/rngit_parts/network.rs` | stamp policy, announce emit transport |
| `crates/apps/rns-tools/src/bin/rngit_parts/network_identity.rs` | stamp policy |
| `crates/apps/rns-tools/src/bin/rngit_parts/periodic_cleanup_tests.rs` | stamp policy |
| `crates/apps/rns-tools/src/bin/rnsh_parts/network.rs` | stamp policy, announce emit transport |
| `crates/libs/lxmf-runtime/Cargo.toml` | stamp policy |
| `crates/libs/lxmf-runtime/examples/in_process_sdk_benchmark.rs` | stamp policy |
| `crates/libs/lxmf-runtime/src/tests.rs` | stamp policy |
| `crates/libs/lxmf-runtime/src/tests_link_delivery.rs` | stamp policy |
| `crates/libs/rns-transport/CHANGELOG.md` | ci macos runner, stamp math, stamp grinder, stamp policy, announce receive, announce emit, announce emit transport, connect cancel test, stamp persistence, stamped path requests, stamped link requests, resource 1.6 deltas, rpc additive fields, request timestamp interop, rpc rate table, python 1.6 reference pin, discovery 1.6 format, discovery receive worker, discovery auto-connect, resource hashmap stride, Python-in-the-loop python 1.6 live interop, python 1.6 test hardening, release debt, release 0.19.0 |
| `crates/libs/rns-transport/Cargo.toml` | stamp policy, release 0.19.0 |
| `crates/libs/rns-transport/README.md` | stamp policy, announce receive, announce emit, announce emit transport, stamp persistence, stamped path requests, stamped link requests, resource 1.6 deltas, rpc additive fields, request timestamp interop, rpc rate table, discovery 1.6 format, discovery receive worker, discovery auto-connect, resource hashmap stride, release debt, release 0.19.0 |
| `crates/libs/rns-transport/benches/link_hotpaths.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release debt, release 0.19.0 |
| `crates/libs/rns-transport/fuzz/Cargo.toml` | announce receive, stamped path requests, resource 1.6 deltas, discovery 1.6 format, release debt |
| `crates/libs/rns-transport/fuzz/fuzz_targets/announce_stamp_ext_decode.rs` | announce receive |
| `crates/libs/rns-transport/fuzz/fuzz_targets/discovery_announce_decode.rs` | discovery 1.6 format, discovery receive worker, release debt |
| `crates/libs/rns-transport/fuzz/fuzz_targets/path_request_stamp_ext_decode.rs` | stamped path requests |
| `crates/libs/rns-transport/fuzz/fuzz_targets/resource_request_decode.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/destination.rs` | announce receive, announce emit |
| `crates/libs/rns-transport/src/destination/link_parts/link.rs` | stamped link requests |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/link_stamp.rs` | stamped link requests |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/new.rs` | stamped link requests |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/new_from_request.rs` | stamped link requests |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/remove_channel_handler.rs` | stamped link requests |
| `crates/libs/rns-transport/src/destination/link_parts/linkhandleresult.rs` | stamped link requests |
| `crates/libs/rns-transport/src/destination/request/frame.rs` | request timestamp interop, release debt |
| `crates/libs/rns-transport/src/destination/request/tests.rs` | announce receive, request timestamp interop |
| `crates/libs/rns-transport/src/destination/tests.rs` | announce receive, announce emit |
| `crates/libs/rns-transport/src/destination_parts/announce_emit.rs` | announce emit, announce emit transport |
| `crates/libs/rns-transport/src/destination_parts/announce_emit_tests.rs` | announce emit |
| `crates/libs/rns-transport/src/destination_parts/announce_stamp.rs` | announce receive, announce emit |
| `crates/libs/rns-transport/src/destination_parts/destination.rs` | announce emit |
| `crates/libs/rns-transport/src/destination_parts/module_core.rs` | announce receive, announce emit |
| `crates/libs/rns-transport/src/destination_parts/module_prelude.rs` | announce receive, announce emit |
| `crates/libs/rns-transport/src/discovery.rs` | discovery 1.6 format, discovery receive worker |
| `crates/libs/rns-transport/src/discovery/announce.rs` | stamp math, discovery 1.6 format |
| `crates/libs/rns-transport/src/discovery/announce_parts/fields.rs` | discovery 1.6 format, discovery receive worker |
| `crates/libs/rns-transport/src/discovery/announce_parts/stamp_check.rs` | discovery 1.6 format |
| `crates/libs/rns-transport/src/discovery/announce_parts/wire.rs` | discovery 1.6 format, discovery receive worker |
| `crates/libs/rns-transport/src/discovery/announce_tests.rs` | stamp math, discovery 1.6 format, discovery receive worker |
| `crates/libs/rns-transport/src/discovery/autoconnect.rs` | discovery auto-connect |
| `crates/libs/rns-transport/src/discovery/autoconnect_parts/gate.rs` | discovery auto-connect |
| `crates/libs/rns-transport/src/discovery/autoconnect_parts/spawn.rs` | discovery auto-connect |
| `crates/libs/rns-transport/src/discovery/autoconnect_parts/tests.rs` | discovery auto-connect |
| `crates/libs/rns-transport/src/discovery/lifecycle.rs` | discovery 1.6 format, discovery auto-connect, release debt |
| `crates/libs/rns-transport/src/discovery/lifecycle_tests.rs` | discovery 1.6 format, release debt |
| `crates/libs/rns-transport/src/discovery/worker.rs` | discovery receive worker, discovery auto-connect |
| `crates/libs/rns-transport/src/discovery/worker_parts/process.rs` | discovery receive worker, discovery auto-connect |
| `crates/libs/rns-transport/src/discovery/worker_parts/tests.rs` | discovery receive worker |
| `crates/libs/rns-transport/src/error.rs` | announce emit, announce emit transport, stamped link requests |
| `crates/libs/rns-transport/src/iface_parts/interfacemanager_management.rs` | discovery auto-connect |
| `crates/libs/rns-transport/src/iface_parts/interfacemanager_send.rs` | stamped path requests |
| `crates/libs/rns-transport/src/lib.rs` | stamp math |
| `crates/libs/rns-transport/src/resource.rs` | resource 1.6 deltas, resource hashmap stride |
| `crates/libs/rns-transport/src/resource/manager.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/manager_parts/hash_update.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/manager_polling.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/manager_segments.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/manager_start.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/receiver.rs` | resource 1.6 deltas, resource hashmap stride |
| `crates/libs/rns-transport/src/resource/receiver_parts/hashmap.rs` | resource 1.6 deltas, resource hashmap stride |
| `crates/libs/rns-transport/src/resource/receiver_request.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/request_wire.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/sender.rs` | resource 1.6 deltas, resource hashmap stride |
| `crates/libs/rns-transport/src/resource/sender_parts/advertisement.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/sender_parts/hashmap_update.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/tests.rs` | resource 1.6 deltas, resource hashmap stride |
| `crates/libs/rns-transport/src/resource/tests_hashmap_stride.rs` | resource hashmap stride |
| `crates/libs/rns-transport/src/resource/tests_hmu_less.rs` | resource 1.6 deltas, resource hashmap stride |
| `crates/libs/rns-transport/src/resource/tests_link_scope_outbound.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/tests_mtu.rs` | resource 1.6 deltas, resource hashmap stride |
| `crates/libs/rns-transport/src/resource/tests_split_unconfirmed.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/tests_split_unconfirmed_served.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/tests_timeouts.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/resource/tests_timeouts_lifecycle.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/stamp.rs` | stamp math, stamp grinder, stamp policy, announce receive, announce emit, stamped path requests, discovery 1.6 format, release debt |
| `crates/libs/rns-transport/src/stamp_parts/announce_ext.rs` | announce receive, announce emit, discovery 1.6 format |
| `crates/libs/rns-transport/src/stamp_parts/announce_ext_tests.rs` | announce receive, announce emit |
| `crates/libs/rns-transport/src/stamp_parts/cost.rs` | stamp math, stamp grinder, announce receive |
| `crates/libs/rns-transport/src/stamp_parts/grind.rs` | stamp grinder, stamp policy, announce receive |
| `crates/libs/rns-transport/src/stamp_parts/grind_key.rs` | stamp grinder |
| `crates/libs/rns-transport/src/stamp_parts/grind_tests.rs` | stamp grinder |
| `crates/libs/rns-transport/src/stamp_parts/path_request_ext.rs` | stamped path requests |
| `crates/libs/rns-transport/src/stamp_parts/path_request_ext_tests.rs` | stamped path requests |
| `crates/libs/rns-transport/src/stamp_parts/policy.rs` | stamp policy, announce receive, announce emit, discovery 1.6 format, release debt |
| `crates/libs/rns-transport/src/stamp_parts/policy_tests.rs` | stamp policy, release debt |
| `crates/libs/rns-transport/src/stamp_parts/tab.rs` | stamp math |
| `crates/libs/rns-transport/src/stamp_parts/target.rs` | stamp math |
| `crates/libs/rns-transport/src/stamp_parts/tests.rs` | stamp math, stamp grinder, announce receive |
| `crates/libs/rns-transport/src/stamp_parts/value.rs` | stamp math, stamp grinder, release debt |
| `crates/libs/rns-transport/src/transport/announce.rs` | announce receive, announce emit transport |
| `crates/libs/rns-transport/src/transport/announce_emit.rs` | announce emit transport, stamp persistence, stamped path requests |
| `crates/libs/rns-transport/src/transport/announce_emit_parts/stamp_job.rs` | announce emit transport, stamp persistence, stamped path requests |
| `crates/libs/rns-transport/src/transport/announce_emit_parts/stamp_store.rs` | stamp persistence |
| `crates/libs/rns-transport/src/transport/announce_emit_parts/timebase.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/announce_parts/invalid_announces.rs` | announce receive |
| `crates/libs/rns-transport/src/transport/announce_parts/relay_copies.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/announce_parts/remote_link_costs.rs` | announce receive |
| `crates/libs/rns-transport/src/transport/announce_parts/retransmit.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/announce_parts/stamp_admission.rs` | announce receive |
| `crates/libs/rns-transport/src/transport/config.rs` | stamp policy, announce receive, announce emit transport, stamp persistence, stamped path requests, stamped link requests |
| `crates/libs/rns-transport/src/transport/core.rs` | announce receive, announce emit transport, stamp persistence, stamped path requests, stamped link requests, discovery receive worker, release debt |
| `crates/libs/rns-transport/src/transport/core_parts/announce_send.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/core_parts/stop_interface.rs` | discovery auto-connect |
| `crates/libs/rns-transport/src/transport/handler.rs` | stamped path requests, release debt |
| `crates/libs/rns-transport/src/transport/handler_parts/path_request.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/inbound_processing.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/inbound_processing_tests.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/jobs.rs` | announce receive, stamped path requests |
| `crates/libs/rns-transport/src/transport/jobs_parts/link_maintenance.rs` | announce receive |
| `crates/libs/rns-transport/src/transport/jobs_parts/link_table_cleanup.rs` | announce receive |
| `crates/libs/rns-transport/src/transport/jobs_parts/stamped_path_requests.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/jobs_parts/tests.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/lifecycle.rs` | announce emit transport, discovery receive worker |
| `crates/libs/rns-transport/src/transport/link_stamp.rs` | stamped link requests |
| `crates/libs/rns-transport/src/transport/link_stamp_parts/probe.rs` | stamped link requests |
| `crates/libs/rns-transport/src/transport/link_stamp_parts/tests.rs` | stamped link requests |
| `crates/libs/rns-transport/src/transport/links_parts/transport.rs` | announce emit transport, stamped link requests |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/await_path.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs` | announce receive, announce emit transport, stamped path requests |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_open.rs` | stamped link requests |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_stamped.rs` | stamped link requests |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/register_destination.rs` | announce emit transport, stamp persistence |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_announce.rs` | announce emit transport, release debt |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_reconnect.rs` | announce receive, announce emit transport |
| `crates/libs/rns-transport/src/transport/mod.rs` | stamp policy, announce receive, announce emit transport, stamped path requests, stamped link requests, discovery receive worker, discovery auto-connect |
| `crates/libs/rns-transport/src/transport/mod_parts/transport.rs` | announce emit transport, stamped link requests, discovery receive worker |
| `crates/libs/rns-transport/src/transport/path.rs` | announce emit, stamped link requests |
| `crates/libs/rns-transport/src/transport/path_parts/link_request_stamp.rs` | stamped link requests |
| `crates/libs/rns-transport/src/transport/path_parts/local_path_response.rs` | announce emit, announce emit transport |
| `crates/libs/rns-transport/src/transport/path_requests.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/path_requests_parts/emit.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/path_requests_parts/module_prelude.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/path_requests_parts/path_request_roundtrip.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/path_requests_parts/request_decode.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/path_requests_parts/stamp_grind.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/path_requests_parts/stamp_ingress_tests.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/path_requests_parts/stamped_queue.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/reticulum_announce_cache.rs` | announce receive |
| `crates/libs/rns-transport/src/transport/runtime_management.rs` | discovery receive worker, discovery auto-connect, release debt |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc.rs` | rpc additive fields, rpc rate table, discovery auto-connect |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/decode.rs` | rpc additive fields, rpc rate table |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/discovery.rs` | discovery auto-connect |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/framing.rs` | rpc rate table |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/path_row.rs` | rpc additive fields, rpc rate table |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/paths.rs` | rpc rate table, discovery auto-connect |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/rate_row.rs` | rpc rate table |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/asserts.rs` | rpc additive fields |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/captured.rs` | rpc additive fields, rpc rate table |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/discovery.rs` | discovery auto-connect, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/mock_server.rs` | rpc rate table |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/mod.rs` | rpc additive fields, rpc rate table, discovery auto-connect |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/paths.rs` | rpc additive fields, rpc rate table |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/rate_table.rs` | rpc rate table, release debt |
| `crates/libs/rns-transport/src/transport/tests.rs` | announce receive, announce emit, announce emit transport, stamp persistence, stamped path requests, stamped link requests, rpc additive fields, request timestamp interop, discovery receive worker, discovery auto-connect, python 1.6 test hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_app_data_budget.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_emit_adversary.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_emit_seam.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_emit_stamp_store.rs` | stamp persistence |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_emit_stamp_store_discard.rs` | stamp persistence |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_emit_stamp_store_more.rs` | stamp persistence, release debt |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_emit_stamp_store_python.rs` | stamp persistence, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_emit_stop.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_emit_throttle.rs` | announce emit transport, stamped path requests |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_emit_transport.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_stamp_enforcement.rs` | announce receive, announce emit transport, request timestamp interop |
| `crates/libs/rns-transport/src/transport/tests_parts/interface_discovery_autoconnect.rs` | discovery auto-connect |
| `crates/libs/rns-transport/src/transport/tests_parts/interface_discovery_shared_instance.rs` | discovery auto-connect |
| `crates/libs/rns-transport/src/transport/tests_parts/interface_discovery_worker.rs` | discovery receive worker, discovery auto-connect |
| `crates/libs/rns-transport/src/transport/tests_parts/interface_discovery_worker_lifecycle.rs` | discovery receive worker, discovery auto-connect |
| `crates/libs/rns-transport/src/transport/tests_parts/link_request_stamp_ingress.rs` | stamped link requests, request timestamp interop |
| `crates/libs/rns-transport/src/transport/tests_parts/link_request_stamped_emit.rs` | stamped link requests |
| `crates/libs/rns-transport/src/transport/tests_parts/link_request_stamped_race.rs` | stamped link requests |
| `crates/libs/rns-transport/src/transport/tests_parts/module_prelude.rs` | stamped path requests, resource 1.6 deltas |
| `crates/libs/rns-transport/src/transport/tests_parts/path_request_duplicate_scoping.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/tests_parts/path_request_emit_refusal.rs` | announce emit, stamped path requests |
| `crates/libs/rns-transport/src/transport/tests_parts/path_request_stamped_emit.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/tests_parts/remote_link_cost_retention.rs` | announce receive, announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/remote_link_cost_retention_sites.rs` | announce receive |
| `crates/libs/rns-transport/src/transport/tests_parts/rns_1_5_ingress_admission.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/tests_parts/roaming_path_response_suppression.rs` | stamped path requests |
| `crates/libs/rns-transport/src/transport/tests_parts/send_packet_outcome_and_resource_request_responses.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/src/transport/tests_parts/tcp_connect_cancel.rs` | connect cancel test |
| `crates/libs/rns-transport/src/transport/tests_parts/test_logger.rs` | rpc additive fields, discovery receive worker, release debt |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_lifecycle.rs` | announce emit |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_lifecycle_probe.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_int_requested_at.rs` | request timestamp interop |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_isolation.rs` | announce receive, announce emit transport, stamp persistence, rpc additive fields |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_stamped_link.rs` | python 1.6 test hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe16.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_reconnect.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_stamped_announce.rs` | announce emit transport |
| `crates/libs/rns-transport/src/transport/tests_parts/unknown_path_request_answered_by_announce.rs` | stamped path requests |
| `crates/libs/rns-transport/tests/announce_admission_mixed_iface_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/announce_admission_reconnect_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/announce_admission_unix_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/announce_admission_usage_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/announce_emitted_api.rs` | stamp policy |
| `crates/libs/rns-transport/tests/announce_emitted_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/announce_stamp_receive_robustness_probe.rs` | announce receive |
| `crates/libs/rns-transport/tests/announce_stamp_receive_usage_probe.rs` | announce receive, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/destination_desc_api.rs` | stamp policy |
| `crates/libs/rns-transport/tests/dial_failure_reason_contract_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/discovery_receive_usage_probe.rs` | python 1.6 test hardening |
| `crates/libs/rns-transport/tests/link_activation_max_timeout_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/link_establishment_timeout_shared_instance_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/link_proof_strategy_api.rs` | stamp policy |
| `crates/libs/rns-transport/tests/outbound_outcome_api.rs` | stamp policy |
| `crates/libs/rns-transport/tests/path_interface_api.rs` | stamp policy |
| `crates/libs/rns-transport/tests/path_interface_usage_probe2.rs` | stamp policy |
| `crates/libs/rns-transport/tests/request_frame_wire.rs` | request timestamp interop |
| `crates/libs/rns-transport/tests/request_receipt_api.rs` | request timestamp interop |
| `crates/libs/rns-transport/tests/request_receipt_readme.rs` | stamp policy |
| `crates/libs/rns-transport/tests/resolve_destination_deadline_api.rs` | stamp policy |
| `crates/libs/rns-transport/tests/resource_hashmap_stride_python.rs` | resource hashmap stride, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/resource_hashmap_stride_rust_probe.rs` | resource hashmap stride |
| `crates/libs/rns-transport/tests/resource_hashmap_stride_usage_probe.rs` | python 1.6 test hardening |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps.rs` | stamp math, stamp grinder, stamp policy, announce receive, announce emit, announce emit transport, stamped path requests, stamped link requests, resource 1.6 deltas, discovery 1.6 format, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/announce_emit_python.rs` | announce emit, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/announce_emit_python_rebuild.rs` | announce emit, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/announce_emit_transport.rs` | announce emit transport, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/announce_emit_usage_probe.rs` | announce emit, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/announce_receive.rs` | announce receive, announce emit |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/discovery_python_verify.rs` | discovery 1.6 format, discovery receive worker, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/grinder.rs` | stamp grinder, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/link_request_python_verify.rs` | stamped link requests, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/path_request_ingress.rs` | stamped path requests |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/path_request_usage_probe.rs` | stamped path requests |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/policy_default.rs` | stamp policy, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/policy_invalid_cost.rs` | release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/python_rebuild_announce.py` | announce emit |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/python_verify.rs` | stamp math, stamp grinder, announce emit, stamped path requests, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/resource_request_empty.rs` | resource 1.6 deltas |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/usage_probe.rs` | stamp grinder |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/usage_probe_isolation.rs` | stamp grinder |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_probe.rs` | stamp math, stamp grinder, Python-in-the-loop python 1.6 live interop, python 1.6 test hardening, release debt |
| `crates/libs/rns-transport/tests/rns_1_6_2_stamps_sweep.rs` | stamp math, Python-in-the-loop python 1.6 live interop, release debt |
| `crates/libs/rns-transport/tests/shared_instance_api.rs` | stamp policy |
| `crates/libs/rns-transport/tests/shared_instance_first_connect_api.rs` | stamp policy |
| `crates/libs/rns-transport/tests/shared_instance_one_identity_two_clients_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/shared_instance_rpc_api.rs` | rpc rate table |
| `crates/libs/rns-transport/tests/shared_instance_rpc_rate_table_probe.rs` | rpc rate table |
| `crates/libs/rns-transport/tests/shared_instance_tunnel_default_relay_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/shared_instance_tunnel_synthesis_probe.rs` | stamp policy |
| `crates/libs/rns-transport/tests/support/broadcasting.rs` | stamp policy |
| `crates/libs/rns-transport/tests/support/client_transport.rs` | stamp policy |
| `crates/libs/rns-transport/tests/support/every_rpc_error.rs` | rpc rate table |
| `crates/libs/rns-transport/tests/support/pinned_resource_peer.py` | resource hashmap stride |
| `crates/libs/rns-transport/tests/support/tcp_server_on.rs` | stamp policy |
| `crates/libs/test-support/fixtures/rns_1_6_2_stamps.json` | stamp math, announce receive, stamped path requests, request timestamp interop, discovery receive worker, discovery auto-connect, resource hashmap stride |
| `crates/libs/test-support/fixtures/rnsd_rpc_1_5_2.json` | rpc additive fields, rpc rate table |
| `crates/libs/test-support/fixtures/rnsd_rpc_1_5_2.msgpack` | rpc additive fields, rpc rate table |
| `crates/libs/test-support/fixtures/rnsd_rpc_1_6_2.json` | rpc additive fields, rpc rate table |
| `crates/libs/test-support/fixtures/rnsd_rpc_1_6_2.msgpack` | rpc additive fields, rpc rate table |
| `docs/fork/PATCHSET.md` | ci macos runner, stamp math, stamp grinder, stamp policy, announce receive, announce emit, announce emit transport, connect cancel test, stamp persistence, stamped path requests, stamped link requests, resource 1.6 deltas, rpc additive fields, request timestamp interop, rpc rate table, python 1.6 reference pin, discovery 1.6 format, discovery receive worker, discovery auto-connect, resource hashmap stride, Python-in-the-loop python 1.6 live interop, python 1.6 test hardening, release debt, release 0.19.0 |
| `docs/getting-started.md` | release 0.19.0 |
| `docs/runbooks/fuzzing-campaign.md` | announce receive, stamped path requests, resource 1.6 deltas |
| `tools/interop/independent-implementations.toml` | python 1.6 reference pin |
| `tools/scripts/capture_rnsd_rpc_replies.py` | rpc additive fields, rpc rate table |
| `tools/scripts/check_python_reference_pins.py` | python 1.6 reference pin, python 1.6 test hardening |
| `tools/scripts/fuzz-campaign.sh` | announce receive, stamped path requests, resource 1.6 deltas |
| `tools/scripts/generate_rns_1_6_2_stamp_vectors.py` | stamp math, announce receive, announce emit, stamp persistence, stamped path requests, stamped link requests, request timestamp interop, discovery 1.6 format, discovery receive worker, discovery auto-connect, resource hashmap stride |
| `tools/scripts/python_reference_pins_rns16.py` | python 1.6 reference pin, python 1.6 test hardening |
| `tools/scripts/test_capture_rnsd_rpc_replies.py` | rpc rate table, release debt |
| `xtask/src/main_parts/run_key_management_check.rs` | stamped path requests, resource 1.6 deltas |

Fork commits `2e1cd507`, `2fd17928` and `6cc8c6e3`: R1, ci macos runner. CI only, no
library change.
Upstream site: the `runs-on` labels of the three macOS jobs,
`macos-interface-runtime` in `.github/workflows/ci.yml` and the opt-in
`interfaces-build-macos` and `interfaces-test-ble-macos` in
`.github/workflows/ci-full.yml`, which read `macos-latest` as upstream
writes them. `2e1cd507` pins all three to `macos-14`, the label
`release.yml` already builds the arm64 artefacts on: GitHub's hosted
`macos-latest` pool cancelled the pull-request `macOS interface runtime
software tests` job on `main` three times before a runner was assigned.
The pull request's own run then refused `macos-14` for this repository
(`The configuration 'macos-14-arm64-us-default' is not supported`) with
GitHub's macOS arm64 capacity notice on the job, so `6cc8c6e3`
moves the three jobs to `macos-15-intel`, the x86_64 pool `release.yml`
builds the Intel artefact on; arm64 coverage stays with the release
workflow.
`2fd17928` reopens the crate `CHANGELOG.md` with a CI-only Changed bullet,
extends the full-hash ledger pin in `ledger_contract.rs` to this section,
and has `release_0_18_5_probe.rs` close its range pin at the
`coyote-rns-transport-v0.18.5` tag once that is reachable from `HEAD`,
slice the 0.18.5 section by its heading in the pins that are not the
opening one, and drop the two no-`## Unreleased`-stub assertions the reopen
retires.

Fork commits `d4cfa857`, `f3e5e1e1`, `06da6014` and `9287dd1b`: R2, stamp
math.
Python Reticulum 1.6.2 network stamp math in a new `stamp` module
(`src/stamp.rs` and its `stamp_parts/` children), the base the 1.6.2
announce, path request, link request and discovery stamps build on.
Upstream site: none in the library; upstream has only the discovery
proof-of-work helpers `stamp_workblock`, `stamp_value` and `stamp_valid`
in `src/discovery/announce.rs` (integer leading-zero cost, 20 expansion
rounds). The patch ports `RNS/Stamps.py:45`, `:91-273` and `:855-952` at
Python Reticulum commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`: the
`TAB` mantissa table copied verbatim with its digest checks, the 8.8
fixed-point cost codec capped at `STAMP_COST_CAP` (`RNS/Transport.py:198`),
the 256-bit big-endian target with an `Unbounded` case for cost 0, the
0-round and legacy workblocks, the fractional and integer stamp values and
`stamp_valid`, with NaN and infinite costs clamped and an above-cap
fixed-point cost mapped to no target where Python raises or asserts. The
three discovery helpers are removed (a breaking change in the crate
CHANGELOG) and discovery calls `stamp` with its 20 rounds and integer `>=`
rule unchanged.
`tools/scripts/generate_rns_1_6_2_stamp_vectors.py` writes the
`rns_1_6_2_stamps.json` fixture from the pinned 1.6.2 checkout, re-checks
it byte for byte with `--check`, and runs the 1.6.2 validator on
Rust-written records with `--verify`; `tests/rns_1_6_2_stamps.rs` holds
the Rust math to every vector, and its ignored `python_verify.rs` part
sends Rust stamps through that `--verify` mode.
`f3e5e1e1` adds `tests/rns_1_6_2_stamps_probe.rs`, which pins cost 0,
clamping, above-cap peer cost bytes and the workblock rounds from the spec,
and whose ignored test requires the Rust port and the pinned Python module
to agree on fresh edge inputs.
`06da6014` makes `TAB` and its digests crate-private, has the target
builder clamp its own input, marks the pure functions `#[must_use]` with
migration rustdoc, and gives discovery's integer acceptance rule one named
function, pinned on the Python legacy discovery payload. The generator
records its Python version, bounds its stamp search and slices the announce
ext payload and random hash from the Python packet; the stamp tests read
their costs from the fixture, and the probe checks where `RNS` was imported
from, pins the cap's literal target and adopts the `--verify` dispatcher
and drifted-fixture `--check` tests.
`9287dd1b` adds `tests/rns_1_6_2_stamps_sweep.rs`, whose ignored test
requires the Rust port and the pinned Python module to agree on every
capped fixed-point target, every two-byte cost encoding, every half step of
the cost rounding and thousands of drawn stamps.

Fork commits `1243db8f`, `818b4976`, `bcbfd906`, `29d2edd4` and `25199e62`:
R3, stamp grinder.
A blocking, bounded and cancellable stamp generator in the `stamp` module
(`src/stamp_parts/grind.rs` and `src/stamp_parts/grind_key.rs`), which the
1.6.2 announce, path request, link request and discovery stamps will be
ground with.
Upstream site: the private `generate_stamp` in `src/discovery/announce.rs`,
upstream's single-threaded legacy discovery grind, which this patch does not
replace; upstream has no other stamp generator. The patch ports
`generate_stamp` with its `_loop_hash` and `generate_stamped_key` with its
`_loop_key` (`RNS/Stamps.py:282-326`, `:331-360`, `:394-423`) at Python
Reticulum commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`: 14-byte
network and 32-byte discovery stamps checked against the fixed-point target,
and random X25519 keys whose public key is a stamp over the material.
Where Python forks processes and polls a shared job flag, the port runs
`max_workers` scoped threads that stop together once one finds a result,
check a `CancelToken` and an optional deadline every batch, and return a
typed outcome or error instead of raising; NaN is an invalid cost as well.
Where Python draws every candidate stamp from `os.urandom`
(`RNS/Stamps.py:287`, `:298`), the port draws one random stamp per worker
and counts a 64-bit counter through its trailing 8 bytes.
`1243db8f` also makes `cost_to_fp` map NaN to `MAX_COST_FP`, so a NaN
required cost fails closed instead of admitting every stamp, bounds the
Rust stamp searches of `python_verify.rs` and `rns_1_6_2_stamps_probe.rs`
at `1 << (ceil(cost) + 6)` candidates, and drops the `usize::MAX` capacity
fallback of `stamp_workblock`, whose rustdoc now states the memory and
HKDF work a caller bounds through `expand_rounds`. `grind_tests.rs` pins
the cost-16 stamp, the cost-12.5 key, cancel and deadline within 100 ms
and a responsive `current_thread` Tokio runtime.
`818b4976` has `generate_stamp` return at once when the options already
say stop and build its workblock through a per-round helper in
`value.rs` that checks cancel and deadline before every expansion round,
with `stamp_workblock` keeping its signature and bytes; clamps
`with_max_workers` and the default to 256 workers; keeps the counter
offset from underflowing; has `StampLength::Discovery` reuse the
discovery `STAMP_SIZE`; pins NaN's cost bytes and quantized cost, a
cancelled 200,000-round workblock within 100 ms, `usize::MAX` workers, a
panicking worker and the exact `StampedKey` `Debug`; runs the timing
tests on two workers; bounds the understamped search of
`python_verify.rs` at 16 candidates; and adds the black-box part
`tests/rns_1_6_2_stamps_parts/grinder.rs`, included from
`rns_1_6_2_stamps.rs`, whose ignored test sends grinder stamps and a
stamped key through the pinned Python validator.
The third commit, `bcbfd906`, runs every test grind on at most four workers
and gives each grind that waits for a cancel a 10 s deadline, so the 100 ms
stop checks no longer race a sibling grind on every core; has
`run_workers` log each worker panic with its index and message, log a
spawn failure after the first worker and grind on, and return
`GrindError::Spawn` only when no worker started; returns
`StampLength::bytes` to the literals 14 and 32 with a unit test pinning
`Discovery` to the discovery `STAMP_SIZE`, so `stamp` does not import
`crate::discovery`; bounds the probe's counter
search with `checked_shl`; and adopts the consumer usage part
`tests/rns_1_6_2_stamps_parts/usage_probe.rs`, included from
`rns_1_6_2_stamps.rs`.
The fourth commit, `29d2edd4`, bounds the understamped search of
`python_verify.rs` at `1 << (ceil(cost) + 6)` candidates like the positive
one; adds the usage probe's worker clamp, NaN encoding and 200,000-round
expansion stop tests; serializes the stop-timing tests of
`rns_1_6_2_stamps.rs` behind one lock and gives every finding or
cancel-waiting test grind a 30 s deadline; drops `Clone` from `StampedKey`;
makes `MAX_WORKERS` public; adds the `GrindOptions::deadline` and
`GrindOptions::cancel` getters; removes the dead counter skip of
`generate_stamp`; and has the workblock reserve at most 1 MiB before it
expands.
The fifth commit, `25199e62`, changes no behaviour: it makes
`StampLength::bytes` a `const fn` and adds a compile-time assertion that
every `StampLength` is at least the 8 counter bytes long, so the counter
offset of `generate_stamp` cannot underflow; serializes the six stop-timing
tests of `grind_tests.rs` behind their own lock; gives the invalid-cost
tests a 30 s deadline; states in the rustdoc of `GrindOptions::default`,
`generate_stamp` and `generate_stamped_key` how a grind is stopped and that
caller-side workblock expansion is outside its budget; renames the NaN test
to `non_finite_costs_fail_closed_instead_of_panicking`; and adopts the
consumer usage part `tests/rns_1_6_2_stamps_parts/usage_probe_isolation.rs`,
included from `rns_1_6_2_stamps.rs`, which pins that cancelling one token
leaves an independent grind running and that one `GrindOptions` value serves
back-to-back grinds.

Fork commits `fa7ae9a1`, `f077dfac`, `3a19aec7`, `fb6ac7d3`, `e0830697`, `2be1864d`, `0556922b` and `9eb87c99`: R4, stamp policy.
The stamp settings of Python `Transport` at RNS 1.6.2
(`RNS/Transport.py:192-206`) as a `StampPolicy` value in
`src/stamp_parts/policy.rs`, stored on `TransportConfig` with an optional
Reticulum storage root; no announce, path request, link or persistence path
reads either yet, so traffic is unchanged until R5 makes received announces
read the policy.
Upstream site: `TransportConfig` in `src/transport/mod.rs` and its setters in
`src/transport/config.rs`, which upstream has no stamp field on. The patch
adds the `stamp_policy` and `storage_path` fields with their setters and
getters, the `LINK_COST_CAP` constant beside `STAMP_COST_CAP` in
`src/stamp.rs`, and the `test-harness-legacy-stamps` cargo feature that makes
`StampPolicy::default()` return `disabled()`; `reticulumd`, `rns-tools` and
`lxmf-runtime` enable that feature from `[dev-dependencies]` only. Every
`TransportConfig::new` in the crate's integration tests and every production
transport in `reticulumd` and `rns-tools` sets `StampPolicy::disabled()`
explicitly; `rngit_parts/network_identity.rs` and the `link_status` move into
`independent_interop_node/model.rs` keep the touched `rns-tools` files under
the module size cap.
The second commit, `f077dfac`, adds
`tests/rns_1_6_2_stamps_parts/policy_default.rs`, included from
`rns_1_6_2_stamps.rs` only without the feature, which pins that
`StampPolicy::default()`, `TransportConfig::default()` and
`TransportConfig::new` yield `python_1_6_2()`; states in the README and
CHANGELOG that a `[dev-dependencies]` feature also reaches example and bench
builds and is unified across a `cargo test --workspace` run; and comments each
production `disabled()` pin.
The third commit, `3a19aec7`, checks the pins: the scanner test
`crates/apps/reticulumd/tests/stamp_policy_pins.rs` fails when a production
`TransportConfig::new` in `reticulumd` or `rns-tools`, or any
`TransportConfig::new` or `TransportConfig::default` under the crate's
`tests/`, has no `set_stamp_policy` within eight lines, and self-tests its
test-code heuristics; it holds the production sites to their exact list of
six, finds item ends with literals and comments removed and fails on a
`#[cfg(test)]` item that never closes; `stamp_policy_legacy_feature.rs` pins the feature's
`disabled()` default from `reticulumd`, which enables the feature;
`policy_default.rs` is now always included and asserts the branch the build
has; and `rngit_parts/periodic_cleanup_tests.rs` and the `lxmf-runtime`
example `in_process_sdk_benchmark.rs` set `StampPolicy::disabled()`.
The fourth commit, `fb6ac7d3`, makes the scanner end a braceless
`#[cfg(test)]` item only at a `;` or `,` outside brackets and, for a site
that binds the config, require the pin on that binding; the `lxmf-runtime`
unit tests that build a transport (`src/tests.rs`,
`src/tests_link_delivery.rs`) set `StampPolicy::disabled()`.
The fifth commit, `e0830697`, binds wrapped and path-qualified sites to
their config variable, reads code only, and gives the rngit periodic
cleanup pin its reason.
The sixth commit, `2be1864d`, states the scanner's reach: sites outside the
scanned roots are not checked and rely on the `test-harness-legacy-stamps`
default or a pin set by hand.
The seventh commit, `0556922b`, counts production `TransportConfig::default(` sites with
the `TransportConfig::new(` ones, requires no identifier byte before a bound
pin so `other_config.set_stamp_policy(` does not pin `config`, reads test
attributes from code only, and holds `.github/workflows/ci.yml` to a
`cargo test -p coyote-rns-transport --tests` step without `--all-features`,
the only gate of the `python_1_6_2()` default pin.
The eighth commit, `9eb87c99`, holds every production site to
`set_stamp_policy(StampPolicy::disabled())`, bare or path-qualified, treats
the item after a test-only `#[cfg(...)]` (`test`, or an `all(...)` with a
test-only argument such as `all(test, unix)`) as test code while
`any(unix, test)` code stays scanned, and no longer counts `<` and `>` as
brackets when ending a braceless item, so a shift in a `#[cfg(test)] const`
cannot hide the production site after it. The `Fork publish and
release-docs contracts` step of `.github/workflows/ci.yml` and
`.github/workflows/ci-full.yml` runs `stamp_policy_pins` and
`stamp_policy_legacy_feature`.

Fork commits `428bac07`, `996becef`, `4285db02`, `2be1864d`, `a0a4672b`, `ee251ad7`, `45951ffd`, `da14fdae`, `3b06bd0f`, `ca3fe65c`, `2c205cae`, `ec77a9ba`, `b50359f4`, `b57d7f55`, `138f4725`, `12bdefda`, `b250e36a` and `90654660`: R5, announce receive.
Received RNS 1.6.2 announce stamps (`RNS/Identity.py:840-897` at Python
Reticulum commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`): the 18-byte
block at the end of the app data is decoded, its stamp checked at the
transport policy's `destination_cost()`, stripped only when valid, and the
announce dropped when the policy enforces and the stamp is absent or
insufficient.
Upstream site: `DestinationAnnounce::validate` and `AnnounceInfo` in
`src/destination_parts/module_core.rs`, which upstream passes the whole
signed app data through, and the announce validate calls in
`src/transport/announce.rs` and `src/transport/reticulum_announce_cache.rs`.
The patch adds `DestinationAnnounce::validate_with_cost`, which `validate`
calls at 23.5 and which refuses a NaN, negative or above-cap required cost
with `RnsError::InvalidArgument`, the `AnnounceInfo` fields `stamp_value` and `link_cost`
(breaking) with `stamp_status()` and the `#[non_exhaustive]`
`AnnounceStampStatus` in `src/destination_parts/announce_stamp.rs`, and the
pure block decoder `stamp::AnnounceStampExt` in
`src/stamp_parts/announce_ext.rs`, whose `split_app_data` also hands back
the app data before the block, with its fuzz target
`announce_stamp_ext_decode` checking `split_app_data` on both outcomes,
decoded and reported unstamped, with the same oracle in the stable smoke test
of `src/destination/request/tests.rs`, listed in
`tools/scripts/fuzz-campaign.sh`, the fuzzing runbook and
`fuzz_campaign_contract.rs`. The transport validates
before the queue, on dequeue and on release from the ingress hold through
`src/transport/announce_parts/stamp_admission.rs`, which drops with a debug
log naming the destination and the reason; a restored cached path announce
is checked by `validate` but not dropped for its stamp, as Python restores without
validating (`RNS/Transport.py:579-600`). `remote_link_costs` on
`TransportHandler` (`src/transport/announce_parts/remote_link_costs.rs`)
keeps each destination's announced link cost in memory, set or cleared on
every accepted announce as `Identity.remember` does
(`RNS/Identity.py:109-124`), cleared by `deregister_destination`, and read
through the new `Transport::remote_link_cost`, whose rustdoc states the
stored cost ranges over `0.0..=100.0` and must be clamped to `LINK_COST_CAP`
before grinding a link request stamp. One predicate,
`has_path_or_output_destination` in `remote_link_costs.rs`, is the retention
rule, and every site that removes a path or sweeps the costs applies it:
`expire_path`, `expire_paths_via`, `expire_paths_for_identity` (run by
`set_identity_blackholed`), `handle_link_table_cleanup`, `handle_check_links`,
the path table clear on a shared-instance disconnect and the periodic
`handle_cleanup`; a cost is kept while its destination has a path or an output
destination, and forgotten once it has neither.
`process_announce` records a cost only after the signature, blackhole and
identity-drift checks, which already run first, and once its path decision is
made, through `record_announced_link_cost`: only while the destination has a
path or an output destination, so a refused announce for an unknown
destination inserts nothing, while a path response or a refused refresh of a
known destination still records. An announce whose path is accepted registers
the output destination.
`src/transport/tests_parts/remote_link_cost_retention.rs` and
`src/transport/tests_parts/remote_link_cost_retention_sites.rs` pin the rule
at each of those sites, the stale path through `handle_cleanup` itself.
`AnnounceInfo` is `#[non_exhaustive]`, registered in
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs`.
A `RnsError::InvalidArgument` the validator returns for the policy's own
cost is logged at error as a configuration fault by `is_policy_cost_fault` in
`stamp_admission.rs`, without a protocol violation against the peer
interface; the `StampPolicy` builders keep the cost in range, so only that
function's unit test reaches the branch. That range is one function,
`stamp::cost_in_range` in `src/stamp_parts/cost.rs`, shared by the policy
builders, the grinder, `validate_with_cost` and `stamp_admission.rs`.
A stamp drop before the queue happens ahead of the ingress announce limiter,
in Python's order (`RNS/Identity.py:891-897`), so it neither counts toward the
interface's ingress burst nor records a protocol violation;
`announce_stamp_enforcement.rs` pins that. Python also caches invalid announce
hashes (`RNS/Identity.py:709-722`); `da14fdae` adds that cache (below). The
fixture generator adds
the `understamped`, `extended-flag`, `lxmf-msgpack` and `over-cap` (link
cost integer byte `0x65`) announce cases with Python's unenforced validation
result per case, writing `null` for `None` and `""` for empty bytes;
`tests/rns_1_6_2_stamps_parts/announce_receive.rs` and
`src/transport/tests_parts/announce_stamp_enforcement.rs` hold the decoder,
the validator and the transport to them, with the expected status read from
Python's enforced verdict. The adopted probe
`tests/announce_stamp_receive_usage_probe.rs` drives the same cases through
the public API over real TCP, sending the valid stamped announce after each
dropped one on the same stream, plus two live Python 1.6.2 tests ignored
without the checkout. The adopted probe
`tests/announce_stamp_receive_robustness_probe.rs` checks over real TCP that
a valid stamp is stripped under every policy mode and that hostile frames on
one stream do not stop the next valid stamped announce being learned. The
stamp receive lives in this crate only: the
`rns-core` twin of `AnnounceInfo` and `DestinationAnnounce::validate`
(`crates/libs/rns-core/src/destination_parts/module_core.rs`), which
`rns-embedded-mininode` uses, neither decodes nor strips the block, so a
stamped announce received there keeps the 18 bytes and is never enforced;
the crate README's divergence register records it.
Commit `da14fdae` adds `src/transport/announce_parts/invalid_announces.rs`,
declared from `src/transport/announce.rs`: a 384-entry FIFO on
`TransportHandler` of announces dropped before the queue for their stamp,
signature or destination hash (`RNS/Identity.py:709-722`, `:757-778`),
keyed by the packet hash and the ratchet flag, which Python's key leaves
out. `admission_context` in `stamp_admission.rs` looks the key up under the
handler lock it already takes, `validate_admitted_announce` returns a
private `Admitted` that tells a stamp drop apart, and
`admit_announce_before_queue` refuses a cached repeat at debug, records a
protocol violation again for a cached invalid signature, caches a drop and
forgets the key of an accepted announce; an insufficient stamp is
validated again once its value meets the policy cost. Policy cost faults
and blackholed identities are not cached. The new file's unit tests and
`announce_stamp_enforcement.rs` pin it, and the README divergence entry now
names the flag in the key.
Commit `3b06bd0f` has the fixture generator add the `ratcheted-stamped`
announce case, built with a fixed ratchet and stamping on, and a `ratchet`
field per case; `tests/rns_1_6_2_stamps_parts/announce_receive.rs` parses
the ratchet before the stamp block, and the comment of the Rust-built
ratchet test in `announce_stamp_enforcement.rs` points at the case.
Commit `ca3fe65c` reaches the link cost forget branch through
`deregister_destination` and a refused replay in
`remote_link_cost_retention.rs`, labels the helper of
`remote_link_cost_retention_sites.rs` synthetic, adds a test that 64
announced costs stay bounded by the known destinations through
`handle_cleanup`, and states in the `Transport::remote_link_cost` rustdoc,
the `remote_link_costs` field doc in `src/transport/mod.rs` and the README
that a cost lasts until `deregister_destination`.
Commit `2c205cae` moves the fixture generator's `_remember_ratchet` no-op
into the `ratchets_not_stored` context manager, which generation and
`validate_received` share, as `--verify` does through the latter. Verifying
a ratcheted announce therefore no longer writes `/ratchets`
(`RNS/Identity.py:563-578`), and `--check` output is unchanged.
Commit `ec77a9ba` has `InvalidAnnounceCache::rejection` leave an
insufficient-stamp entry whose value meets the cost in place, so the
`forget` after validation drops it (`RNS/Identity.py:700`) and a re-check
that fails again keeps the entry's eviction position. Its rustdoc notes
that with the policy cost fixed per transport the re-check happens only if
the required cost drops, and `announce_stamp_enforcement.rs` runs the case
through `admit_announce_before_queue`.
Commit `b50359f4` rewraps `remote_link_cost_retention.rs` and
`announce_stamp_enforcement.rs` to 100 columns; its other files are under
R7 and R8.
Commit `b57d7f55` restores in the README divergence register and the
`remote_link_costs` field doc that a cost lasts until
`deregister_destination` unless a later announce clears it, bounds the
costs in the `Transport::remote_link_cost` rustdoc by the destinations with
a path or an output destination, and adds `ratcheted-stamped` to the
zero-cost check of `announce_receive.rs`; its stamper cite is under R7.
Commit `138f4725` decodes each case's `ratchet` in `announce_receive.rs`
strictly, null as none and a string as hex, panicking on anything else;
its connect-cancel change is under R8.
Commit `12bdefda` has the cleanup test of `remote_link_cost_retention.rs`
check that every announced destination lost its path, not only the first,
cites the generator's ratchet storage write as `RNS/Identity.py:563-578`
and notes beside its `or None` that Python records an absent ratchet as
`b""` (`RNS/Identity.py:817`); its other files are under R7.
Commit `b250e36a` has `admit_announce_before_queue` drop a replay of a
cached invalid signature without recording a protocol violation again, as
Python's cache hit returns with no penalty (`RNS/Identity.py:757-778`), so a
flood of one bad packet counts against its interface once;
`announce_stamp_enforcement.rs` pins it.
Commit `90654660` states in the `Transport::remote_link_cost` rustdoc and
the README that the costs are bounded only relative to the path table and
the output destinations, which have no cap of their own.

Fork commits `419c7450`, `7def95b6`, `f29c119a`, `38d6d72a`, `883df6b7` and `c6e602ec`: R6, announce emit.
RNS 1.6.2 announce stamps on the sending destination
(`RNS/Destination.py:348-435` at Python Reticulum commit
`88bbf939a8e2a3b61f2504d011cfd685c9de290c`): with `emit_stamp` on, the
destination appends `0xC1 | 0x00 | stamp | link cost fraction | link cost
integer` to its app data before signing, so the signature covers it.
Upstream site: `build_announce` in `src/destination_parts/destination.rs`,
which upstream signs and writes the app data as given; the patch moves it
to `src/destination_parts/announce_emit.rs` behind a private
`build_announce_at` that takes the clock. `SingleInputDestination` gains
`emit_stamp`/`set_emit_stamp` (off by default, so every announce keeps its
0.18.5 bytes), `stamp`/`set_stamp` (refused with the new
`RnsError::InvalidStamp` unless valid at the target value),
`stamp_material`, `target_value`/`set_target_value` (clamped to
`25.0..=100.0`, dropping a held stamp the new value outgrows) and
`link_cost`/`set_link_cost` (default 12.5, clamped to `0..=40`), where NaN
is refused with `RnsError::InvalidArgument` instead of Python's
order-dependent clamp; a set link cost is stored on the fixed-point grid the
block carries. The stamp material is one function shared with the
receive check. `stamp::AnnounceStampExt` gains the `new` and `to_bytes`
encoder, and `stamp` exports `DESTINATION_VALUE` and `DEFAULT_LINK_COST`.
With `emit_stamp` on and no stamp, `announce`, `announce_with_context`,
`path_response` and a `path_response_with_tag` not answered from its tag
cache return the new `RnsError::StampUnavailable`; nothing grinds or emits
stamps in this patch, the
transport keeps `emit_stamp` off; R7 adds the transport's grind. Every
announce is held to the HEADER_1
size check of `RNS/Packet.py:240-243` before drawing randomness or rotating
a ratchet, refused with the new
`RnsError::AnnounceTooLarge` above Python's 500-byte MTU with a transport
id, emit on or off: above 317 bytes of app data, 285 with a ratchet, 299
with a stamp and 267 with both. Only app data over the 262,144-byte packet
buffer failed before, with `RnsError::OutOfMemory`, so
`Transport::try_send_announce` and `send_announce` now meet the size
refusal far sooner and
`transport/tests_parts/two_transport_loopback_lifecycle.rs` expects
`AnnounceTooLarge` from `try_send_announce` one byte past the 317;
`destination/tests.rs` shares its `FixedRng` with the new tests. The local
path response in `handle_decoded_path_request`
(`src/transport/path.rs`), which upstream builds with
`.expect("valid path response")`, now goes through
`send_local_path_response` in `src/transport/path_parts/local_path_response.rs`,
which logs the build error (at debug for `StampUnavailable`, at warn for any
other) and sends nothing, so a peer's path
request for a stampless emitting destination or one whose app data from
`set_destination_announce_app_data` is oversize no longer panics the
transport; `transport/tests_parts/path_request_emit_refusal.rs` pins both
and the largest answered app data.
`announce_emit_tests.rs` pins the emit-off bytes the 0.18.5 code produced,
the stamped bytes equal to the fixture's Python announces, the round trip
through `validate_with_cost`, the clamps and an oversize ratchet announce
refused before rotating; the generator's `--verify`
mode gains the `announce` kind, enforcing `Identity.validate_announce` and
comparing Python's stripped app data and link cost, which the ignored
`tests/rns_1_6_2_stamps_parts/announce_emit_python.rs` feeds with Rust
announces from the fixture destination and from a freshly ground one.
`tests/rns_1_6_2_stamps_parts/announce_receive.rs` holds `DESTINATION_VALUE`
and `DEFAULT_LINK_COST` to the fixture's `emit_value` and `lr_cost`, which
`StampPolicy::python_1_6_2` in `src/stamp_parts/policy.rs` now names. The
adopted probe `tests/rns_1_6_2_stamps_parts/announce_emit_usage_probe.rs`
drives the emit surface from outside the crate against the wire layout:
defaults, `StampUnavailable` on every constructor, the stamp material read
back from the announce, the block bytes, the clamps and the size boundary
unstamped, stamped and with a ratchet, plus an ignored pinned Python test of
path responses, ratchet announces, clamped link costs and the largest
stamped announce. The ignored
`tests/rns_1_6_2_stamps_parts/announce_emit_python_rebuild.rs` has the pinned
Python 1.6.2 `Destination._announce`, driven by
`tests/rns_1_6_2_stamps_parts/python_rebuild_announce.py`, rebuild live Rust
announces from the same identity, random bytes and timebase and requires
them byte for byte, emit off and on, path responses included.
The emit lives in this crate only: the `rns-core` twin
builder of `announce` (`crates/libs/rns-core/src/destination_parts/module_core.rs`),
which `rns-embedded-mininode` uses, has neither the stamp block nor the size
check, so an announce built there is never stamped and an oversize one is
built as before; the crate README's divergence register records it.

Fork commits `d32b35b1`, `c0b623d6`, `124e93e7`, `a3b8a09f`, `32462e7c`,
`02dd2e27`, `62acfa52`, `b22ac55b`, `5d5dff88`, `aeabc7c4`, `6029860c`,
`9e68211b`, `5b4d83ca`, `810d3146`, `aab75964`, `6fdba46b`, `dfdf367c`,
`66740fc6`, `bf10de3b`, `b50359f4`, `b57d7f55`, `ef7f5607`, `9f8f007a`,
`da148adb`, `7c276d41`, `f1fa97a0`, `12bdefda`, `f83466e4`, `f5e3647e`,
`619f39f7`, `4f4680c7`, `ae9bf2c5` and `6ee9406d`:
R7, announce emit transport. The transport grinds and sends the announce
stamps of R6
(`RNS/Destination.py:268-321`, `RNS/Transport.py:107-117`, `:1520-1563` at
Python Reticulum commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`). First,
with no behaviour change, `src/transport/announce.rs` is split: the relayed
copies for local clients and waiting discovery requesters move to
`src/transport/announce_parts/relay_copies.rs`, built by one helper, and the
retransmit tick to `src/transport/announce_parts/retransmit.rs`. The new
`AnnounceEmitter` in `src/transport/announce_emit.rs`, with
`announce_emit_parts/stamp_job.rs` and `announce_emit_parts/timebase.rs`, is
a `Transport` field built in `Transport::new`, which now delegates to a
crate-private `with_announce_grind` so tests inject a grind function. When
the transport's `StampPolicy::emits()`, `register_destination` and
`add_destination` (moved from `close_channel.rs` to
`links_parts/transport_sections/register_destination.rs`), `send_announce`
(moved to `core_parts/announce_send.rs`) and `try_send_announce` turn
`emit_stamp` on and raise the target value to the policy's; registration
starts the grind in the background. One grind runs at a time, on the
blocking pool, and `Transport::stop` or dropping the transport cancels it;
`stop` joins the emitter's tasks within its budget. `send_announce`,
`try_send_announce`, the shared-instance client's 250 ms registration
announce and `announce_destinations_to_shared_instance` wait for the stamp;
a dropped caller future leaves the announce with the grind, which still
sets the stamp and sends it, and only the latest of several waiting
announces is sent. `announce_destination_as_path_response` and
`announce_all_destinations_as_path_response` take the emitter instead of
the handler, and `SharedInstanceReconnectConsumer` carries it; their
`StampUnavailable` failures log at debug instead of warn. The same-second
throttle of `RNS/Destination.py:299-311` defers an announce built in the
second of the destination's last one by 2.5 s and drops another while one
is deferred with the new `RnsError::AnnounceThrottled`; path responses are
exempt but `SingleInputDestination` records their timebase too. Upstream
sites: `send_announce` and `try_send_announce` in `src/transport/core.rs`,
which upstream build and send at once. Tests:
`transport/tests_parts/announce_emit_transport.rs`, its throttle tests in
`transport/tests_parts/announce_emit_throttle.rs`, and
`transport/tests_parts/two_transport_shared_instance_stamped_announce.rs`
use an injected grind returning the fixture stamp, and
`tests/rns_1_6_2_stamps_parts/announce_emit_transport.rs` runs the one real
grind between two transports on the Python 1.6.2 policy over TCP loopback.
`announce_stamp_enforcement.rs` turns emission off for the test that sends
a hand-built stamp block, the inbound flood of
`two_transport_loopback_lifecycle_probe.rs` sends built announces directly
since the throttle would drop most of them, and three reconnect fixtures
fill the consumer's new field. Commit `a3b8a09f` returns `try_send_announce`
to `src/transport/core.rs`, where the fork lint discipline contract looks
for its guard-lint denial. Commit `32462e7c` grinds only when the policy
emits, so under `StampPolicy::disabled()` a destination set to stamp without
a stamp fails with `StampUnavailable` at once; clears a deferred announce's
mark even when its task is dropped before it runs; holds the real grind of
`tests/rns_1_6_2_stamps_parts/announce_emit_transport.rs` under the timing
lock of `tests/rns_1_6_2_stamps.rs`; and adds tests of the single grind
permit across destinations and of the disabled policy grinding nothing.
Commit `02dd2e27` documents in the README and CHANGELOG how a grind ends
without a stamp: it is not retried, deregistering does not cancel it, and a
raised target value can drop a stamp the caller set.
Commit `62acfa52` moves the throttle tests into
`transport/tests_parts/announce_emit_throttle.rs`.
Commit `b22ac55b` makes the remover of a stamp job's entry before the job is
spawned, so a job aborted before it runs leaves nothing for a later announce
to join, and lets a waiting announce return `StampUnavailable` at a stop;
`announce_all_destinations_as_path_response` skips a destination
deregistered during its stamp wait and stops at a transport stop. The
aborted-job and stop tests are in
`transport/tests_parts/announce_emit_stop.rs`, the stop during a
shared-instance stamp wait in `transport/tests_parts/announce_emit_seam.rs`
and the deregistration skip, whose check the registration announce shares
since `810d3146`, in
`transport/tests_parts/two_transport_shared_instance_stamped_announce.rs`.
Commit `5d5dff88` ignores the real grind of
`tests/rns_1_6_2_stamps_parts/announce_emit_transport.rs` by default, since
its random duration can run to minutes; it runs only with `--ignored`, no
CI tier runs it today, and the injected-grind tests stay the default
coverage.
Commit `aeabc7c4` has a waiting `try_send_announce` that a stop overtakes
report an announce already sent instead of `StampUnavailable`, logs a
refused target value raise at warn, has `send_announce` log through the
emitter's `log_unsent`, and says grinds run one at a time in no guaranteed
order. Its comment in `path_parts/local_path_response.rs` and the CHANGELOG
say a local path request during a grind goes unanswered. The emit tests poll
for the grind instead of sleeping a fixed time;
`transport/tests_parts/announce_emit_adversary.rs` adds a dropped
`send_announce` that alone starts the grind and two Python 1.6.2 transports
exchanging an announce stamped only by the injected grind, and
`transport/tests_parts/announce_emit_seam.rs` a grind returning a stamp of
the wrong length, whose warn the test logger of
`two_transport_loopback_requests_isolation.rs` now records, and a stop
during a shared-instance stamp wait. The lifecycle probe calls
`try_send_announce` toward the stopped peer again, and the real grind waits
up to 600 s on `FIND_WORKERS` workers.
Commit `6029860c` names `send_announce` and `try_send_announce` as where the
throttle applies, records in the README divergence register that an announce
built with `SingleInputDestination::announce` is not throttled though Python
throttles inside `Destination.announce`, and documents
`RnsError::AnnounceThrottled` as benign. The emit tests deny holding a guard
across an await, except the path request test, whose `handle_path_request`
takes the handler guard; the gated grind returns the fixture's stamp value;
and `transport/tests_parts/announce_emit_throttle.rs` tests that a stop with
an announce deferred returns promptly, sends nothing more and logs the drop,
through a throttle store in the test logger of
`two_transport_loopback_requests_isolation.rs`.
Commit `9e68211b` documents on `set_destination_announce_app_data` in
`src/transport/core.rs` that app data is stored as given, as Python's
`Destination.set_default_app_data` does (`RNS/Destination.py:794-802`),
and checked against the size budget when the announce is built, and pins
that in `transport/tests_parts/announce_app_data_budget.rs`, included from
`transport/tests.rs`.
Commit `5b4d83ca` has `log_unsent` in `announce_emit_parts/timebase.rs`
log `AnnounceThrottled` at debug beside `StampUnavailable`, which covers
the deferred re-announce and `send_announce` in
`core_parts/announce_send.rs`; `announce_emit_throttle.rs` checks the
levels through an unsent-announce store in the test logger of
`two_transport_loopback_requests_isolation.rs`.
Commit `810d3146` has `announce_all_destinations_as_path_response` in
`links_parts/transport_sections/shared_instance_announce.rs` send the
destinations that need no grind first and wait on the others in a
`JoinSet`, each sent as its wait ends, and moves the registration check to
`registered_app_data`, which the registration announce now also runs after
its stamp wait, skipping a destination deregistered meanwhile at debug;
`two_transport_shared_instance_stamped_announce.rs` pins both and the
README divergence register records them (`RNS/Transport.py:3403-3407` at
RNS 1.6.2).
Commit `aab75964` bounds a grind's wait for the grind permit with
`ANNOUNCE_GRIND_PERMIT_WAIT` (300 s) in `announce_emit_parts/stamp_job.rs`,
passed to `AnnounceEmitter::new` from `src/transport/core.rs` through the
crate-private `with_announce_grind_and_permit_wait`, so a grind that never
ends cannot hold every other destination's first announce: past the wait
the grind is not started, a warning is logged, the waiting announce fails
with `StampUnavailable` and the next announce starts a new grind. The
unreachable `GrindOutcome::DeadlineExpired` arm joins the cancelled one,
since announce grinds set no deadline (`RNS/Destination.py:268-286`). The
rustdoc of `try_send_announce` and of `register_destination` in
`links_parts/transport_sections/register_destination.rs`, and the README,
state the bound, and `announce_emit_seam.rs` pins it and that a failed
grind releases the permit.
Commit `6fdba46b` has the apps handle the throttle and bound their waits:
`crates/apps/reticulumd/src/bin/reticulumd/announce_send.rs` adds
`try_announce_logged`, which waits at most 5 s for `try_send_announce`,
treats a deferred `Ok(())` as queued and logs `AnnounceThrottled` and a
pending stamp at debug, and every reticulumd announce site in
`bridge_announce.rs`, `bridge_service_identity.rs`, `announce_worker.rs`,
`bootstrap_parts/module_core.rs` and
`bootstrap_parts/configure_startup_rpc_token_auth.rs` calls it; the
rns-tools interop node's `announce` call moves from
`independent_interop_node/node.rs` to `independent_interop_node/announce.rs`,
waits at most 5 s and replies with a `queued`, `throttled` or `pending`
status beside `announced`.
Commit `dfdf367c` has `AnnounceEmitter::announce` send an announce that
needs no grind from a task in the emitter's task set with a oneshot reply,
as the grind path does, so a caller that drops the future, such as one of
those bounded waits, no longer cancels an announce whose timebase has
already advanced; `announce_emit_transport.rs` pins it. The
`try_send_announce` rustdoc, the README and both app waits say so, the
pending outcome is logged and replied as not known yet, the interop wait
drops to 3 s under the 5 s socket timeout of `RustProbe` in
`tools/scripts/independent_interop_support.py`, and the README migration
advice names `StampPolicy::python_1_6_2().with_emit(false)` beside
`StampPolicy::disabled()`.
Commit `66740fc6` has the announce timers of
`crates/apps/rns-tools/src/bin/rncp_parts/network.rs`,
`rngit_parts/network.rs` and `rnsh_parts/network.rs` log
`AnnounceThrottled` at debug instead of reporting the announce as not sent.
Commit `bf10de3b` has the permit-wait test of `announce_emit_seam.rs` wait
for the held grind's job to end before it announces again, and the
deregistration test of `two_transport_shared_instance_stamped_announce.rs`
poll for the stamp-wait record instead of sleeping and bound its stop; its
connect-cancel change is under R8.
Commit `b50359f4` gives `log_shared_instance_announce_unsent` in
`shared_instance_announce.rs` an `AnnounceThrottled` debug arm, and
rewraps that file, `announce_app_data_budget.rs`, `announce_emit_seam.rs`
and `two_transport_shared_instance_stamped_announce.rs` to 100 columns.
Commit `b57d7f55` cites Python's stamper as `RNS/Transport.py:1551-1563`,
its definition at RNS 1.6.2, in `announce_emit.rs`,
`announce_emit_parts/stamp_job.rs` and the README.
Commit `ef7f5607` drops the guard-across-await deny from
`dropped_try_send_announce_future_without_a_grind_still_sends` in
`announce_emit_transport.rs`, which holds the handler guard on purpose, as
the path request test of `announce_emit_throttle.rs` does.
Commit `9f8f007a` drops that `AnnounceThrottled` arm again: shared-instance
announces go through `announce_with_context`, which never reaches the
throttle, so only `StampUnavailable` is logged at debug. It also drops
`packet build failed` from both log lines and splits the `Ok(())` sentence
of the `announce_destination_as_path_response` rustdoc.
Commit `da148adb` has `AnnounceEmitter::announce` return `StampUnavailable`
on a stopped transport before it spawns an announce that needs no grind,
as `start_or_join` does for one that does, and wait for that announce's
reply on the same biased select on the cancel as the grind path, so a stop
reports the send only if its result had already arrived. A `Defer` gate
reached after the stop drops its mark at debug in
`announce_emit_parts/timebase.rs`
instead of spawning into a task set `join_tasks` never joins.
`announce_emit_stop.rs` pins that an announce of a destination under
`StampPolicy::disabled()` after a stop returns at once, with the handler
held, and sends nothing.
Commit `7c276d41` sets `MissedTickBehavior::Delay` on the three scheduled
announce loops of `bootstrap_parts/configure_startup_rpc_token_auth.rs`,
whose body can wait up to 5 s. The announce schedulers of `rns-rpc`'s
`rpc/daemon/events.rs` are not changed and still burst to catch up.
Commit `f1fa97a0` says in the `announce_all_destinations_as_path_response`
rustdoc, the README and the CHANGELOG that a grind no longer holds back
destinations that are already stamped while the grinds still run one at a
time, and that both shared-instance announces skip a destination no longer
registered when the announce is built, after any stamp wait and the
registration announce's 0.25 s delay, citing Python's registration thread
as `RNS/Transport.py:3403-3407` at RNS 1.6.2. The stop rustdoc of
`AnnounceEmitter::announce` and the `try_send_announce` `# Errors` in
`src/transport/core.rs` say a stop reports an announce as sent only if its
result had already arrived, and the README notes that
`StampPolicy::disabled()` still strips a valid stamp block from received
app data.
Commit `12bdefda` has the daemon's `announce_send` log `StampUnavailable`
at debug beside `AnnounceThrottled`, as the transport does, so a shutdown
does not warn once per announce, and sets `MissedTickBehavior::Delay` on
the announce timers of `rngit_parts/network.rs`, `rnsh_parts/network.rs`
and `rncp_parts/server.rs`; its other files are under R5.
Commit `f83466e4` cites Python's registration announce as
`RNS/Transport.py:3403-3407` in the README divergence register and its
shared-instance re-announce as `:4419-4423` in the
`announce_destinations_to_shared_instance` rustdoc, both at RNS 1.6.2.
Commit `f5e3647e` splits the stop case of the `try_send_announce` `# Errors`
in `src/transport/core.rs`: a stop that lands after the announce was handed
over may leave it sent, and an announce issued after the stop is refused
with nothing spawned or sent.
Commit `619f39f7` splits the daemon's `try_announce_logged` into `bounded`,
the wait, and `level_of`, the log level of an outcome, and tests both, the
throttle on a real transport through the helper and the logged levels
through a capture logger in the new `test_log.rs`, which the
shared-instance attach probe tests now share; reticulumd's dev
dependencies gain tokio's `test-util` for the paused-clock tests.
Commit `4f4680c7` does the same for the interop node's `announce` call,
whose log line now names the destination, in
`independent_interop_node/announce_tests.rs`.
Commit `ae9bf2c5` logs a grind that returns `DeadlineExpired`, which only
an injected grind does, at warn in `announce_emit_parts/stamp_job.rs`, and
keeps a cancelled one at debug; `announce_emit_seam.rs` pins both.
Commit `6ee9406d` names the destination in the warning of a re-announce
stamp wait whose task failed, and pins in
`two_transport_shared_instance_stamped_announce.rs` that the re-announce
skips a destination deregistered during its stamp wait.

Fork commits `ab4cdb12`, `bf10de3b`, `b50359f4`, `138f4725`, `9b2cc7f7` and `6e48b468`: R8, connect cancel
test. Test only, no library
change. `transport_stop_cancels_a_client_connect_still_in_flight` in
`crates/libs/rns-transport/src/transport/tests_parts/tcp_connect_cancel.rs`
no longer depends on `192.0.2.1` staying unroutable, which a sandbox may
route: it connects to a loopback listener whose accept queue it fills, or,
where the kernel resets a connect to a full queue as macOS does, to
`127.0.0.2`, and probes the endpoint to leave a connect unanswered before
the test uses it.
Commit `bf10de3b` also falls back on `127.0.0.2` when a filler connect is
refused, as Windows and the BSDs may do for a full queue, and documents
that the fallback covers a queue that never fills; `b50359f4` rewraps the
file.
Commit `138f4725` says in the doc and the probe's assert message that Linux
takes the full-queue branch, since it refuses a connect to `127.0.0.2` at
once, and macOS the `127.0.0.2` branch, where the SYN gets no answer.
Commit `9b2cc7f7` records which filler exit reached the `127.0.0.2`
fallback, a reset or refused filler or a queue that never filled after 64
fillers, and names it, the address and the likely host condition, such as
Linux with `net.ipv4.tcp_abort_on_overflow=1`, in the probe's assert
message.
Commit `6e48b468` treats the accept queue as full only after two filler
connects in a row time out, so one filler a stalled host times out does
not end the filling early.

Fork commits `35e57326`, `69cd3e33`, `e3cdca48`, `4118adb6`, `7e2f0f40`, `5ef893e5` and `9719b46e`: R9, stamp
persistence. Under a `TransportConfig::set_storage_path` root the announce
emitter loads `<root>/stamps/<hex>.dstamp` before a grind and adopts its
stamp when the destination accepts it, and writes a ground stamp there in
Python 1.6.2's msgpack layout through `atomic_write_private`
(`announce_emit_parts/stamp_store.rs`, hooked into
`announce_emit_parts/stamp_job.rs`). An unreadable, wrong-version,
wrong-length or below-target file is named in a warning and overwritten;
without a root no file is touched. Commit `69cd3e33` adds the `dstamp` kind
to `tools/scripts/generate_rns_1_6_2_stamp_vectors.py --verify` and an
ignored test in which pinned Python 1.6.2 loads a file the transport
wrote; `e3cdca48` passes reticulumd's storage root to its transport, inert
while the daemon's stamp policy emits nothing; `4118adb6` documents the
storage root, its independence from the `persist_data` root and the
ratchet store, and the stamp file divergences in the README.
Commit `7e2f0f40` caps the stamp file read at 1024 bytes, accepts only a
msgpack map, as Python's `entry.get` does, pins the remaining malformed
files (no version, no stamp, an array, an empty and an oversize file) and
documents the owner-only stamp file.
Commit `5ef893e5` says in the README and the `set_stamp_policy` rustdoc
that the registration grind repeats on every start only without a usable
stamp file under the storage root.
Commit `9719b46e` decodes the stamp file as exactly one msgpack map whose
`stamp` must be msgpack bin and whose `v` equals 1 as an integer or a
float, refuses a path that is not a regular file before opening it, pins
the 0600 file and 0700 directory, a ground stamp the destination refuses
left unstored and the new malformed files in
`announce_emit_stamp_store_more.rs` and `announce_emit_stamp_store_discard.rs`,
passes the verify records to Python by absolute path, and states both
branches of Python's ratchet persistence in the README.

Fork commits `c54dcd81`, `23e555ff`, `cf953902`, `9715e398`, `00c62be7` and `4d765a34`: R10, stamped path requests. RNS 1.6.2 path
request stamps (`RNS/Transport.py:2172-2232`, `:3919-3945`, `:4191-4265` at
Python Reticulum commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`).
Upstream site: `PathRequests::generate` and `decode` in
`src/transport/path_requests.rs`, which wrote and read the 48-byte request
only, `TransportHandler::request_path` in `src/transport/handler.rs` and
`Transport::request_path` in
`src/transport/links_parts/transport_sections/close_channel.rs`.
The public `stamp::PathRequestStampExt` (`stamp_parts/path_request_ext.rs`)
encodes, splits and validates the 16-byte `0xC1 | flags | stamp` block.
Ingress accepts only the 32, 48 and 64-byte forms under every policy, where
any request longer than a destination hash used to be taken with its tag cut
to 16 bytes, and an enforcing policy drops a request whose stamp misses
`pr_cost`
(`path_requests_parts/request_decode.rs`, `inbound_processing.rs`). Every
generated request body carries the instance's identity hash, and the
request stays HEADER_1, which serializes no transport id
(`path_requests_parts/emit.rs`), so an instance that is not a transport
sends 48 bytes where it sent 32 (`RNS/Transport.py:3919-3922`). When the
policy emits, the public
`request_path` no longer grinds inline: like the expired-path and
closed-link re-requests the handler makes under its guard, it queues the
request with its caller's tag under a short handler guard and returns at
once with a trace counting only the interfaces it matched
(`InterfaceManager::path_request_matched_ifaces` in
`src/iface_parts/interfacemanager_send.rs`), and `await_path` takes its deadline before the
request (`links_parts/transport_sections/await_path.rs`); a request that
matches no interface is not queued. A request starts
its cooldown only when the queue accepts it, as Python records it before
queueing (`RNS/Transport.py:3933-3934`), and the worker's send does not
record it again. Requests are queued on a
64-entry queue deduplicated on destination and scope, where every unscoped
request for a destination shares one key and one scoped to an interface
has its own, as Python keys it (`RNS/Transport.py:1542`)
(`path_requests_parts/stamped_queue.rs`), that the
`stamped-path-requests` worker (`jobs_parts/stamped_path_requests.rs`),
Python's single stamper (`RNS/Transport.py:1550-1561`), grinds at
`pr_value` on the blocking pool with no guard held and sends, along the
route its sender would have used. A grind that passes `pr_stamp_timeout` or fails sends
nothing and logs a warning naming the destination
(`path_requests_parts/stamp_grind.rs`), as Python cancels the emission
(`RNS/Transport.py:4254-4258`); one cancelled by `Transport::stop` sends
nothing and logs at debug, and the worker checks the cancel again after a
grind, so a stamp found after the stop is not sent. `generate_recursive`
relays are generated anew unstamped, dropping a valid stamp the received
request carried where Python relays its `ext_payload` verbatim
(`RNS/Transport.py:4095`, `:4163`, `:4177`), and no stamp cache is kept;
the README lists both divergences.
`tools/scripts/generate_rns_1_6_2_stamp_vectors.py` records Python's 32, 48
and 64-byte requests in the fixture and gains a `path_request` verify kind,
through which an ignored test has pinned Python 1.6.2 validate a request
the transport emitted; the fuzz target `path_request_stamp_ext_decode`
covers the split, and `tools/scripts/fuzz-campaign.sh`,
`docs/runbooks/fuzzing-campaign.md` and the `sdk-fuzz-check` xtask, through
a stable smoke test running the same oracle, list it.
The second commit, `23e555ff`, proves that the answer to Python's stamped
request is the path response for that request's tag, carries a caller's
tag through the stamp queue, registers the fuzz target in the campaign and
its contract test, and adds the usage probe
`rns_1_6_2_stamps_parts/path_request_usage_probe.rs`.
The third commit, `cf953902`, is test-only: the path request stamp tests
return as soon as the expected packet arrives and check the requests that
must be dropped together in one quiet window instead of one fixed window
per request.
The fourth commit, `9715e398`, says in the `TransportConfig::set_stamp_policy`
rustdoc (`src/transport/config.rs`) that path requests now read the policy,
and counts five transport targets in the fuzz campaign contract message.
The fifth commit, `00c62be7`, queues the public `request_path` for the
stamp worker instead of grinding inline, so `await_path`,
`resolve_destination` and `Transport::link` keep their deadlines; it
records the cooldown only when the queue accepts the request, sends
without recording it again, and pins a caller-chosen tag and the Python
verifier's rejection message.
The sixth commit, `4d765a34`, dedups queued requests per destination and
interface scope, queues nothing when the public request matches no
interface, sends nothing when the transport stops while a stamp is ground,
and states in the README that a relayed request drops a received stamp.

Fork commits `7d2feb8c`, `b7df73fe`, `2b5fa26c` and `10479bc4`: R11, stamped link requests. RNS 1.6.2 link request
stamps (`RNS/Link.py:189-198`, `:319-325`, `:346-390` at Python Reticulum
commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`), where the request's
X25519 key is itself a stamp over `destination hash || Ed25519 key` and the
request bytes are unchanged.
Upstream site: `Transport::link` in
`src/transport/links_parts/transport_sections/link_open.rs`, which sent a
random key, `Link::refresh_local_identity` in
`src/destination/link_parts/link_sections/remove_channel_handler.rs`, and
`handle_link_request_as_destination` in `src/transport/path.rs`, which
proved every well-formed request.
Under a policy that emits, `Transport::link` grinds the key at the link
cost the destination announced, else `default_link_cost()`, clamped to
`LINK_COST_CAP` (`transport/link_stamp.rs`), which keeps it within the
highest cost a Python destination sets (`RNS/Destination.py:423`); a
destination announcing a cost that high still ends in
`RnsError::StampUnavailable` at the link stamp timeout. The grind runs on
the blocking pool with no
lock held; calls for one destination share one grind and one link through
a watch-channel claim per destination, and a grind that times out, fails
or is cancelled returns `RnsError::StampUnavailable` and sends nothing
(`links_parts/transport_sections/link_stamped.rs`), as does a key found
after the transport stops; the error now displays as `stamp unavailable`.
The new
`Transport::restart_link` grinds a fresh key over the link's Ed25519 key
so the new request has a new packet hash, and leaves a link that became
active during the grind as it is; a restart that finds another open link
stored for the destination sends nothing and keeps that link, and stores
its own only over an absent, closed or unchanged entry.
`Link::new_with_identity`, which trusts its stamp cost and treats one that
is not finite or not above 0 as none, and
`Link::stamp_cost` are new (`link_sections/link_stamp.rs`), and the sync
`Link::restart` keeps a stamped link's key with a warning. An enforcing
responder drops a request whose key misses the destination's
`link_cost()` with a debug log and sends no proof
(`path_parts/link_request_stamp.rs`). The generator gains a `link_request`
verify kind that runs `Link.validate_request` with `LR_STAMPS_ENFORCED`,
through which an ignored test has pinned Python 1.6.2 accept a request the
transport emitted and the valid fixture case, and refuse the understamped
one framed the same way; the README
lists the cost clamp, the kept key on a sync restart and the request
length rule as divergences. The grind timeout tests give their cost 2 legs a
10 s timeout so only the cost 40 leg runs at `MIN_STAMP_TIMEOUT`, and the
README states that every call waiting on a failed grind gets
`StampUnavailable` and that a failed restart leaves its link untouched.
Both `link` and `restart_link` grind through one private
`Transport::grind_link_key`, where a test-only probe on `LinkGrinds`
(`link_stamp_parts/probe.rs`) records each cost and can park a grind once
it ends, which pins the clamp to 40 for both. A restart stores its link
over an absent, closed or unchanged entry before it touches the link, so a
link that replaced it is kept and the old one is left as it was. Both
re-read the route after the claim and after the grind and return `NoPath`
with nothing sent when the path went, keeping the key ground at the cost
read first. A failed restart drops its claim unfinished, so a `link`
waiting on it grinds its own key, while the waiters on a failed `link`
share its `StampUnavailable`
(`transport/tests_parts/link_request_stamped_race.rs`). The generator's
`link_request` kind checks the unpack, the packet type, the destination
hash, the data length and the stamp before `Link.validate_request`, each
failure with its own reason, and the ignored test pins the understamped
fixture case to `insufficient link request stamp`.

Fork commits `8f6a6e5d`, `5653cbf3` and `14dbb237`: R12, resource 1.6 deltas. RNS 1.6.2 resource
transfers whose advertisement carries no hashmap (`RNS/Resource.py:140-142`,
`:500-516`, `:947-991`, `:1009-1093`, `:1355-1381` at Python Reticulum
commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`), and the application
flag (`RNS/Resource.py:186`, `:796`, `:1343`, `:1353`).
Upstream site: `ResourceRequest` in `src/resource.rs`, which knew only the
`0x00` and `0xFF` request forms,
`ResourceSender::new_segment_with_options_mtu_and_compression` and
`ResourceSender::handle_request_into` in `src/resource/sender.rs`, which
always packed hashmap segment zero into the advertisement and dropped a
hashmap update that failed to encode, `ResourceReceiver::build_request` in
`src/resource/receiver_request.rs`, and
`ResourceReceiver::handle_hash_update` in `src/resource/receiver.rs`, which
applied any update.
`ResourceRequest` now carries a `HashmapStatus` of `NotExhausted`,
`Exhausted { last_map_hash }` or `Empty` (`src/resource/request_wire.rs`)
and decodes as Python does, any first byte other than `0xFF` and `0xFE`
being not exhausted. A sender whose packed advertisement exceeds the link
MDU (`RNS/Link.py:626`) drops its hashmap, and fails when the advertisement
is still too large (`src/resource/sender_parts/advertisement.rs`); it
answers `0xFE` with the hashmap update for segment zero and fails on a
requested segment with no hashes
(`src/resource/sender_parts/hashmap_update.rs`). A receiver holding no
hashmap sends `0xFE` and the resource hash, takes its stride from the first
segment zero update, asks again after an empty segment zero update, and
fails the transfer with `InboundFailed` and a receiver cancel on an empty
update for any later segment (`src/resource/receiver_parts/hashmap.rs`,
`src/resource/manager_parts/hash_update.rs`). An exhausted request with no
last map hash is sent as not exhausted with a warning rather than as `0xFF`
and zeros. `ResourceAdvertisement::app_flag` reads bit `0x40` and
`PreparedSend::set_app_flag` sets it on a send and every later segment of a
split send; the README lists the flag's absence from `Complete` as a
divergence. The fuzz target `resource_request_decode` joins the campaign.
The second commit, `5653cbf3`, logs a hashmap update that matches no
receiver on its link at debug with the resource hash, names Python
Reticulum 1.5.2 as the receiver that cancels an advertisement without its
hashmap (`RNS/Resource.py:506-508` at that release), and pins an
advertisement too large without its hashmap, one exactly the link MDU, an
exhausted request past the last segment failing the sender, and an empty
later segment update failing a split resource's whole assembly.
The third commit, `14dbb237`, pins a receiver without a hashmap sending
`0xFE` once, sending nothing until its hashmap update wait expires and then
sending `0xFE` again, and notes in the CHANGELOG that an exhausted request
with no last map hash has no `HashmapStatus` equivalent.

Fork commits `f5ca2193`, `4c9fc454` and `f0df68a5`: R13, rpc additive fields. The keys RNS 1.6.2 adds to
the shared instance's `path_table` reply (`RNS/Reticulum.py:2051-2057`,
`RNS/Transport.py:220-222`, `:3884-3885`) and `interface_stats` reply
(`RNS/Reticulum.py:1933-1947`, `RNS/Transport.py:3255-3292`) at Python
Reticulum commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`.
Upstream site: the fork-only shared instance RPC client in
`src/transport/shared_instance_rpc.rs`, `shared_instance_rpc/path_row.rs`
and `shared_instance_rpc/decode.rs`, which read only the keys RNS 1.5.2
sends. `PathRow` gains `value`, `used`, `lr_cost`, `interface_hash` and
`state`, the last a new `#[non_exhaustive]` `PathState`; `InterfaceStat`
gains `tunnel_id`, `remote_transport_id`, `rem_impl`, `rem_vers`,
`rem_is_tn`, `rem_dst_cost` and `rem_pr_cost`. Every new field is an
`Option`, `None` for an absent or nil key; a wrong type is
`RpcError::Decode`, and a state number Python does not define reads `None`
with a warning. `tools/scripts/capture_rnsd_rpc_replies.py` runs a captured
rnsd and a peer rnsd tunnelled to it over TCP and records the reply bytes as
`crates/libs/test-support/fixtures/rnsd_rpc_1_6_2.msgpack` and
`rnsd_rpc_1_5_2.msgpack`, each with a JSON sidecar naming its reference.
The second commit, `4c9fc454`, stops both rnsd children and removes the
temporary directory when the capture script gets SIGINT or SIGTERM, which
`RNS.Reticulum` otherwise answers with `os._exit(0)` (`RNS/Reticulum.py:418-419`,
`RNS/__init__.py:358-363`), records the command line with the checkout as a
placeholder and a topology true to each version in the sidecars, moves the
shared decode-error assertion into its own test module, and re-captures
both replies with the fixed script.
The third commit, `f0df68a5`, moves the lib test binary's one logger into
its own test file and gives it a store for the unrecognized path state
warning, so a test pins that the warning names the destination hash and
the state number and that the three Python states log nothing.

Fork commits `210c92bf`, `73dca79a` and `6dbdebb4`: R14, request timestamp interop. The request
`requested_at` Python hands its handler as whatever value
`umsgpack.unpackb` yields (`RNS/Link.py:919`, `:942`) and the request id
it derives from the received bytes, the packet's truncated hash
(`RNS/Link.py:1118`) or `truncated_hash` over the assembled request
Resource (`RNS/Link.py:1002`), at Python Reticulum commit
`88bbf939a8e2a3b61f2504d011cfd685c9de290c`; Reticulum-Go stamps a request
with an int64 (`pkg/link/request_receipt.go:36`).
Upstream site: the fork-only request frame decoder in
`src/destination/request/frame.rs`, which refused every `requested_at`
but a `float64`. `RequestFrame::decode` now reads any msgpack integer or
float as `f64` seconds and refuses anything else with the new
`FrameDecodeError::RequestedAtNotNumeric`; `RequestedAtNotF64` is kept,
deprecated and never returned, until the release debt patch removes it. No
request-age window is added, as Python
has none. `tools/scripts/generate_rns_1_6_2_stamp_vectors.py` gains a
`request_interop` group in
`crates/libs/test-support/fixtures/rns_1_6_2_stamps.json`: an int-stamped
request packed by RNS 1.6.2 with the id Python gives it, and its
float-stamped re-encoding with that one's different id. Loopback tests
answer the int-stamped request in packet and Resource form under the id
derived from the received bytes, and a link request whose key is a valid
Python stamp is pinned as proven when stamps are not required.
The second commit, `73dca79a`, marks the deprecated `RequestedAtNotF64`
fork-only in its rustdoc, as the request layer docs contract requires of
every public request-layer item.
The third commit, `6dbdebb4`, pins that a valid Python 1.6.2 announce stamp
is stripped back to the signed app data under a policy that does not
enforce announce stamps, through
`src/transport/announce_parts/stamp_admission.rs`.

Fork commits `91695d86`, `a4cc909e`, `983ac64d` and `015801b2`: R15, rpc rate table. The shared instance's
`rate_table` request (RNS 1.6.2 `RNS/Reticulum.py:1599`, `:2062-2080`,
`RNS/Storage.py:157-165`; 1.5.2 `RNS/Reticulum.py:1288`, `:1650-1669`) at
Python Reticulum commits `88bbf939a8e2a3b61f2504d011cfd685c9de290c` and
`ea98db4f53dcf0defc0e71a16e60d28b1229c4e6`.
Upstream site: the fork-only shared instance RPC client in
`src/transport/shared_instance_rpc.rs`, `shared_instance_rpc/paths.rs`,
`shared_instance_rpc/framing.rs` and the new
`shared_instance_rpc/rate_row.rs`. `rate_table` returns the
`#[non_exhaustive]` `RateEntry` rows and `blocked_until` reads one
destination against the local clock. The new `RpcError::NotServed` is what
these two calls return for a server that closes before a single reply byte
(RNS 1.6.2 `RNS/Reticulum.py:1668`, 1.5.2 `:1331`) or replies with
anything but an array; every other call keeps `Io` and `Decode` for those.
`PathRow::state` documents `None` apart from `Some(PathState::Unknown)`.
`tools/scripts/capture_rnsd_rpc_replies.py` adds an announcer that gets
one destination blocked under an `announce_rate_target` of 3600 with no
grace, a `--merge` mode that splices the `rate_table` reply into
`crates/libs/test-support/fixtures/rnsd_rpc_1_6_2.msgpack` and
`rnsd_rpc_1_5_2.msgpack` with the other replies' bytes unchanged, writes
the fixture and sidecar through temp files, and treats a reply of an
unexpected shape as not ready.
The second commit, `a4cc909e`, gives the captured server its announce rate
limits only when `rate_table` is among the captured calls, so a merge of
any other call records the topology the server really ran with.
The third commit, `983ac64d`, pins the length and SHA-256 of the captured
`path_table` and `interface_stats` reply bytes of both fixtures through
`src/transport/shared_instance_rpc/tests/captured.rs`, adds a stdlib
unittest, `tools/scripts/test_capture_rnsd_rpc_replies.py`, that drives
the capture script's paired write, shape checks and polling loop with fake
rnsd instances and runs in `.github/workflows/verify.yml`, and makes a
`--merge` refuse a sidecar part that lacks its capture metadata.
The fourth commit, `015801b2`, adds
`tests/shared_instance_rpc_rate_table_probe.rs`, which pins the public
`rate_table`, `blocked_until` and `NotServed` contract from outside the
crate against loopback servers and the captured rnsd bytes, and labels
the RNS version of the `get_rate_table` and `rate_table` line cites in
`src/transport/shared_instance_rpc.rs` and `shared_instance_rpc/paths.rs`,
and documents that only the temp-file phase of the capture script's paired
write is all-or-nothing.

Fork commits `b0f995ec` and `8085ef8f`: R16, python 1.6 reference pin. Test tooling and CI
only, no library change.
Upstream site: none; upstream pins no Python Reticulum reference. The
Python Reticulum 1.6.2 client-compat target is pinned as
`[rns_1_6_target]` in `tools/interop/independent-implementations.toml`
at commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`, and
`.github/workflows/verify.yml` mirrors it as `PYTHON_RETICULUM_RNS16_REF`,
checks it out at `Reticulum-1.6`, asserts the checked-out revision, and
excludes the checkout from the candidate status check.
`tools/scripts/check_python_reference_pins.py` reads the table and runs
the new `tools/scripts/python_reference_pins_rns16.py`, which takes its
candidates from `git ls-files` and finds every pin of that target by
shape: the `PINNED_RETICULUM` and `PINNED` constants, the generator
`REFERENCE` and the fixture `"reference"` in files whose path names 1.6
or whose text names a 1.6 release and no 1.5 release (in a file naming
both, only where the nearest version within two lines is 1.6), the
`"1.6.x"` revision entries, `PYTHON_RETICULUM_RNS16_REF`, and any commit
whose nearest version within two lines is an RNS 1.6 version. A full
40-character commit counts whatever its digits; a shorter one needs a hex
letter, since an all-digit run reads as a date or an id, unless it is a
prefix of the pinned revision. Each must match the manifest; the
manifest, the workflow and the stamps fixture must each carry one. Any
other tracked file carrying the pinned revision, in full or as its
8-character prefix, is reported as carrying it with no recognised pin
site. A tracked file that is missing, unreadable or not UTF-8 text is an
error; a file with a NUL byte is skipped as binary unless it carries the
revision. Exempt by full path: `crates/libs/rns-transport/CHANGELOG.md`
and this ledger, which record what was verified at the time, and
`tools/scripts/python_reference_pins_rns16.py`, whose self-test pins are
stale on purpose. The script's self-test covers a stale stamps test pin,
a stale README cite, an all-digit full commit, a stale workflow pin, a
deleted fixture reference, a newly added pin site, a stale pin whose 1.6
cue is more than two lines away, files naming both 1.5 and 1.6, the
pinned revision in full and as a prefix outside any pin site, a
`CHANGELOG.md` outside the exempt paths, and non-UTF-8, binary and
missing files. `tests/fork_publish_contract_parts/ci_stamp_policy_flags_probe.rs`
holds the `contracts` jobs of `ci.yml` and `ci-full.yml` to running the
`stamp_policy_pins` and `stamp_policy_legacy_feature` targets.

Fork commit `f3aa9f4d`: R17, discovery 1.6 format. RNS 1.6.2 interface
discovery announces (`RNS/Discovery.py:77-82`, `:168-173`, `:239-257`,
`:328-338`, `:356-357`, `:494-497`, `:793-826` at Python Reticulum commit
`88bbf939a8e2a3b61f2504d011cfd685c9de290c`), whose 32-byte stamp is ground
at a fractional cost over the unexpanded info hash and which carry the
announcing transport's destination and path request stamp costs.
Upstream site: `encode_announce` and `decode_announce` in
`src/discovery/announce.rs`, which ground and checked the stamp over a
20-round workblock with an integer leading-zero rule, `InterfaceDiscoveryStore`
in `src/discovery.rs`, and `plan_autoconnect_with_policy` in
`src/discovery/lifecycle.rs`, which auto-connected RNS 1.5.2 or later.
`encode_announce` now takes an `f64` cost and `GrindOptions`, grinds through
`stamp::generate_stamp` with `WORKBLOCK_EXPAND_ROUNDS` 0 and returns a
`GrindOutcome`; `DiscoverableInterface` gains `destination_cost` and
`pr_cost`, packed quantized under keys `0xFB` and `0xFA`. The packing moves
to `src/discovery/announce_parts/wire.rs` and `announce_parts/fields.rs`.
`decode_announce` takes an `f64` required value and accepts a stamp valid
over the unexpanded workblock, else over the 20-round one
(`WORKBLOCK_EXPAND_ROUNDS_LEGACY`), taking the fractional value from the
one that matched (`announce_parts/stamp_check.rs`);
`DiscoveredInterface.value` is an `f64`, a stored integer value still
loads, and the record gains `dst_cost` and `pr_cost`.
`DiscoveryAnnounceError` is `#[non_exhaustive]`, drops `Copy` and `Eq`,
wraps `GrindError` as `Grind`, reports a failed encryption as
`EncryptionFailed` and no longer has `StampGenerationExhausted`. The store
no longer keeps `TCPClientInterface` records, as `DISCOVERABLE_TYPES` at
`RNS/Discovery.py:494` does not. Auto-connect requires a transport node and,
unless unverified implementations are allowed, RNS
`AUTOCONNECT_MIN_VERSION` 1.6.1 or later (`autoconnect_qualified`), and
announced costs no higher than the policy's `destination_value` and
`pr_value` (`autoconnect_costs_acceptable`), the latter defaulting to the
new `stamp::PR_VALUE`. reticulumd announces its configured interfaces with
the Python 1.6.2 default costs, 23.5 and 15.8, reads a fractional
`discovery_stamp_value`, and grinds each announce on the blocking pool with
a cancel token its publisher task cancels when dropped. The new fuzz target
`discovery_announce_decode` decodes arbitrary payloads plain and through a
pass-through decryptor at required values 0 and 16. The generator gains a
`discovery` verify kind that runs `InterfaceAnnounceHandler.received_announce`
at the record's required value and requires the stamp to be valid over the
unexpanded workblock, through which an ignored test has pinned Python 1.6.2
accept Rust Backbone, TCP server and RNode announces at the default cost 16
and refuse the same announce stamped over the 20-round workblock. The
README lists the `TCPClientInterface` announce and the absent stamp cache
as divergences.

Fork commit `b7a5d47b`: R17, discovery 1.6 format. The generator's
`discovery` verify kind drops a check that the handler's record is not
`None`, as `InterfaceAnnounceHandler` only calls its callback with the
record dict (`RNS/Discovery.py:476` at Python Reticulum commit
`88bbf939a8e2a3b61f2504d011cfd685c9de290c`).

Fork commit `76f26119`: R18, discovery receive worker. The receive side of
RNS 1.6.2 interface discovery (`InterfaceAnnounceHandler`,
`RNS/Discovery.py:259-479`, and `Transport.discover_interfaces`,
`RNS/Transport.py:755-757`, at Python Reticulum commit
`88bbf939a8e2a3b61f2504d011cfd685c9de290c`). Upstream had no library worker;
only reticulumd's announce loop stored discovery announces. New
`Transport::start_interface_discovery(DiscoveryClientOptions)` and
`Transport::stop_interface_discovery` in `src/transport/runtime_management.rs`
run the worker in `src/discovery/worker.rs` and
`src/discovery/worker_parts/process.rs`: it reads `recv_announces`, keeps
`rnstransport.discovery.interface` announces that are not path responses and
are at most `PATHFINDER_M - 1` hops away, decrypts an encrypted one with the
network identity set when it arrives, checks the source and the stamp value
through `decode_announce` and stores the record with
`InterfaceDiscoveryStore::observe` under `<root>/discovery/interfaces`, all on
the blocking pool, one announce at a time. A second start returns
`DiscoveryStartError::AlreadyRunning`; `Transport::stop` joins the worker and
dropping the transport ends it. `decode_announce` now refuses a port above
65535 instead of wrapping it and logs a wrong-length operator LXMF address
before dropping it, as `RNS/Discovery.py:471-474` does. The generator emits
full Python 1.6.2 discovery announces, plain and encrypted for the network
identity, which `tests_parts/interface_discovery_worker.rs` feeds through an
interface into the store, and its `discovery` verify kind also compares the
stamp value. `announce_tests.rs` pins the unexpanded fixture stamp as
invalid over the 20-round workblock, and the `discovery_announce_decode`
fuzz target also mutates both Python fixture payloads, runs a failing
decryptor and allowed-network lists, and requires an accepted value to be
finite and at least the required value.

Fork commit `1dcace3d`: R18, discovery receive worker. A worker whose
announce stream closed or whose task panicked leaves the transport running:
the panic is logged at warn by the next start or stop, which replaces the
dead worker, and the re-check under the guard that installs a new worker
now also replaces a finished one. A wrong network identity drops an
encrypted announce with a debug log. The worker logs a peer's interface
name and type escaped, and the wrong-length operator address log names
only the first 8 hex digits of the network id. The new lifecycle tests are
in `tests_parts/interface_discovery_worker_lifecycle.rs`.

Fork commit `95fdbe49`: R18, discovery receive worker.
`announce_tests.rs` captures the debug line a wrong-length operator LXMF
address produces and requires it to name the length and only the short
network id; the lib test module is `pub(crate)` so the discovery tests can
reach the shared test logger. The README states that a record the store
refuses as invalid is logged at debug and any other store failure at warn.

Fork commit `95398833`: R19, discovery auto-connect. The auto-connect half
of RNS 1.6.2 interface discovery (`InterfaceDiscovery.autoconnect`,
`connect_discovered` and the monitor, `RNS/Discovery.py:671-904`, with the
caps of `RNS/Reticulum.py:292-296` and `:743-768`, at Python Reticulum commit
`88bbf939a8e2a3b61f2504d011cfd685c9de290c`). Upstream had no auto-connect.
`DiscoveryClientOptions::with_autoconnect_discovered_interfaces` (0, the
default, keeps it off) and `with_caps_disabled` turn it on; the driver in
`src/discovery/autoconnect.rs` and `src/discovery/autoconnect_parts/` runs in
the discovery worker: one pass over the stored records at start, one attempt
per stored record and a 5 s monitor. It spawns a backbone-tuned `TcpClient`
with the record's IFAC, renames on a name collision, never dials Yggdrasil,
onion, `127.0.0.1` or `0.0.0.0` endpoints, caps the maximum at 12 with a
warning above 6, and stops an interface offline for 12 s through
`stop_interface_on`, the body `Transport::stop_interface` now shares.
Stopping the worker stops what it auto-connected.
`DiscoveryClientOptions::with_shared_instance_rpc` and the new
`shared_instance_rpc::wants_destination_type` send the
`wants_destination_type` registration of `RNS/Discovery.py:524` and
`RNS/Reticulum.py:2409-2422`. reticulumd replaces a negative or above-cap
`discovery_stamp_value` with the default and a warning. The generator emits
Python 1.6.2 auto-connect cases on loopback ports 29162 and 29163, which
`tests_parts/interface_discovery_autoconnect.rs` feeds through an interface;
`tests_parts/interface_discovery_shared_instance.rs` stores a discovery
announce relayed by a shared instance on its client.

Fork commit `4d4545ac`: R19, discovery auto-connect. A test now captures
both warnings on the auto-connect maximum: above 12 the cap and the warning
above 6, above 6 only that warning, and none at 6 or with caps disabled. A
stop during the initial auto-connect pass cuts it short and still stops what
it had spawned. The README states that only `127.0.0.1` and `0.0.0.0` are
refused, so a record can point at other loopback or LAN addresses.

Fork commit `cb13b50e`: R20, resource hashmap stride. Python places every
hashmap update at `segment * HASHMAP_MAX_LEN` with the fixed 74
(`RNS/Resource.py:500-507`, `:1074-1081`, `:1279-1280` at Python Reticulum
commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`), and refuses to pack a
packet larger than the link MTU (`RNS/Packet.py:245`).
Upstream site: `resource_hashmap_segment_len_for_mtu` in `src/resource.rs`,
which `ResourceSender` in `src/resource/sender.rs` and `ResourceReceiver` in
`src/resource/receiver.rs` used as the stride on every link, 54 at a 420-byte
MTU, so a Python receiver indexed past its hashmap on the second segment.
`resource_hashmap_segment_len` now gives 74 on any link whose MTU carries a
full 74-hash update, 403 bytes on the wire, and keeps the MTU-derived stride
below that, where Python cannot send such an update either. A receiver
still takes a stride from an advertisement holding fewer hashes than the
resource has parts and from a short first segment zero update, so 0.18.x
senders keep working, and an update reaching past the hashmap is dropped
with a debug log (`src/resource/receiver_parts/hashmap.rs`). The generator
records Python's fixed stride and the smallest MTU that carries a full
update; `src/resource/tests_hashmap_stride.rs` pins both, the update sizes
and the transfers at 220, 300, 403 and 420 bytes and the default MTU. The
ignored `tests/resource_hashmap_stride_python.rs`, with its peer
`tests/support/pinned_resource_peer.py`, trades a 107-part resource each
way with pinned Python 1.6.2 over a 420-byte link. The README documents
the stride and lists the receiver's stride inference and the small-link
sender stride as divergences.

Fork commit `05978a66`: R20, resource hashmap stride. The fixed stride now
holds whenever every stride-74 update for the resource fits the link: the
largest, `min(parts, 74)` hashes under its last segment index, which
`largest_fixed_stride_update_packet_len` in `src/resource.rs` sizes for both
`ResourceSender` and `ResourceReceiver`. A 32-part resource on a 300-byte
link, which still fell back to 22 and made a Python receiver index past its
hashmap, now takes its whole hashmap in one update; 46 parts is the most a
300-byte link keeps at 74. `src/resource/tests_hashmap_stride.rs` pins that
boundary and the transfer, `src/resource/tests_mtu.rs` and
`src/resource/tests_hmu_less.rs` send larger resources so they stay on the
MTU-derived stride, and the ignored
`tests/resource_hashmap_stride_python.rs` trades an 8 KB resource each way
with pinned Python 1.6.2 over a 300-byte link, with
`tests/support/pinned_resource_peer.py` reporting the advertised hashmap
length. The CHANGELOG and README state the corrected rule.

Fork commit `bc351958`: R20, resource hashmap stride.
`tests/support/pinned_resource_peer.py` reports the part count of the
resource it sends, and the ignored `tests/resource_hashmap_stride_python.rs`
checks it on the Python to Rust leg: over 74 at 420 bytes, at most 46 at
300. Its shared trade helper now returns Python's received and sent reports,
and further ignored cases trade with pinned Python 1.6.2 at the stride
boundaries: 112 parts over 403 bytes, exactly 74 and 75 parts at 420, 46
parts at 300, and 89 parts at 500 with a full first segment advertised. The
new `tests/resource_hashmap_stride_rust_probe.rs` moves multi-segment
resources between two Rust transports over 300, 256 and 500-byte loopback
TCP links, the two small ones on the MTU-derived stride. The README's
small-link sender divergence names the Python receiver's failure at
`RNS/Resource.py:506`, and the CHANGELOG lists the new tests.

Fork commit `6e2e0f00`: R20, resource hashmap stride.
`tests/resource_hashmap_stride_rust_probe.rs` moves resources between two
Rust transports over a 300-byte loopback TCP link at 12,000 and 12,300
bytes, about 46 and 47 parts, either side of the most parts that keep the
fixed stride on that link. The CHANGELOG lists the new case.

Fork commit `d6c11b14`: R20, resource hashmap stride.
`tests/resource_hashmap_stride_rust_probe.rs` checks the exact part count
the receiver reports for every resource it moves, 46 and 47 at the 300-byte
boundary, and moves a 176-part resource over a 1200-byte link.
`src/resource/tests_hashmap_stride.rs` runs the old-stride sender case at 420
and 300 bytes, where the MTU-derived stride differs from 74, instead of at the
default MTU, where it does not. The ignored
`tests/resource_hashmap_stride_python.rs` trades a four-segment resource each
way with pinned Python 1.6.2 over a 420-byte link and a multi-segment one over
a 1200-byte link with a full first segment advertised. The CHANGELOG states
how a 0.18.5 receiver's exhausted request fails against the new sender,
gives the interface MTU beside the link MDU threshold, and moves the test
list into a test-only Changed bullet.

Fork commit `a5937dd1`: R21, Python-in-the-loop python 1.6 live interop.
`crates/apps/reticulumd/tests/python_rns_1_6_interop.rs` and its parts run a
transport on the Python 1.6.2 stamp policy against a pinned Python 1.6.2
`rnsd`, as a shared-instance local client and as a TCP client, with a second
Python client of the same `rnsd` from `tests/support/python_rns16_peer.py`:
announces with LXMF-sized app data both ways, a path request answered from
the `rnsd` path table, links both ways and `Transport::restart_link`, 64 KiB
resources both ways, an empty-`m` advertisement each way at a 300-byte link
MTU, the `path_table` `state` column and a `rate_table` `blocked_until` in
the future after repeated announces over a rate-limited TCP server
interface. The `hil-pr` job of `verify.yml` runs that target and every
ignored pinned Python 1.6.2 test by exact name against the `Reticulum-1.6`
checkout; the ignore reasons of those tests now say so.

Fork commit `03f487b2`: R22, python 1.6 test hardening. `.dstamp` load and
refuse cases for the pinned Python verifier, a stamped link between two Rust
transports over loopback TCP, the discovery receive and hashmap stride usage
targets, a contract holding the `hil-pr` step's `--exact` lists to the tests
whose ignore reasons name it, a one-row `rate_table` read and the 300-byte
resource case over the TCP client in the live interop target, and, in the
Python reference pin check, a rule that resolves a pin site equally near 1.5
and 1.6 to 1.6 and a separate `git ls-files` error.

Fork commits `565bc03b`, `9ab23c0b`, `af87e586`, `f0604ab1`, `5722534e`,
`e96d174e`, `3e73a394`, `ed1dbe9d`, `9be93b46`, `c8ea4c94`, `c6e3dc0f`,
`33941742`, `5ae3b092`, `83e54d99`, `5c5604b2` and `919e2d43`: R23, release debt. Two dead public items removed, the stamp
policy cost error naming its setting, one accessor moved, test and fuzz
hygiene, the stamp persistence docs brought in line with the code, and the
README divergence register completed. `83e54d99` is comment and test-pin
hygiene only: the hil-pr `#[ignore]` reasons lose their trailing owner
comments, the 0.19.0 probe matches the publish contract's two hand pins by
their exact lines and holds its range test to a non-empty cite list, and
four comments state the present behaviour.
`5c5604b2` fixes an ordering race in the live interop target: the link and
resource scenarios wait until `rnsd` lists the Python peer before the Rust
node attaches and asks for its path, as the announce scenario already did.
A TCP path request that reaches `rnsd` first is forwarded to its local
clients without the requester being kept, so the peer's answer never left
`rnsd` and the TCP link case failed in CI.
`919e2d43` fixes a second one: the Python peer no longer sends an ordinary
announce, only the path response a shared-instance client sends on
registering a destination, which `rnsd` does not rebroadcast. `rnsd` sends a
rebroadcast from a thread started after it logs it, so a Rust node attaching
in that gap heard the peer's announce unrequested and the announce case
failed in CI.

R21, Python-in-the-loop python 1.6 live interop. Test tooling and CI only,
no library change.
Upstream site: none; upstream has no test against a live Python 1.6.2 node.
The new `reticulumd` test target `tests/python_rns_1_6_interop.rs`, with its
`python_rns_1_6_interop_parts/` children and the peer program
`tests/support/python_rns16_peer.py`, starts a pinned Python Reticulum 1.6.2
`rnsd` per test and attaches a Rust transport on the Python 1.6.2 stamp
policy to it, as a shared-instance local client and as a TCP client, with a
second Python program as another local client. Announces, path requests,
links dialled both ways and a Rust link re-requested by
`Transport::restart_link`, resources at the default and a small MTU, and
the `rnsd` RPC path and rate tables are checked across that pair. Every
process carries an announce stamp cost of 8 instead
of Python's 25 (`RNS/Transport.py:201`), and the Rust destination announces a
link request cost of 8 instead of 12.5, since a Python peer on its
pure-Python crypto backend can miss the 15 s `LINK_STAMP_TIMEOUT`
(`RNS/Link.py:358-362`, `RNS/Transport.py:205`) at the default cost.
`rnsd` and the Python peer share one explicit `rpc_key`
(`RNS/Reticulum.py:616-622`), so the peer's RPC calls are not refused under
a key derived from its own transport identity (`RNS/Reticulum.py:399-400`).
The `hil-pr` job of `.github/workflows/verify.yml` gains one step that checks
the `Reticulum-1.6` checkout against `PYTHON_RETICULUM_RNS16_REF` and runs
that target and, by exact name, every ignored `coyote-rns-transport` test
that needs the pinned 1.6.2 checkout; the `#[ignore]` reasons of those tests
now name that step, and the crate CHANGELOG records the CI change.

R22, python 1.6 test hardening. Tests and test tooling only, no library
change. Upstream site: none; upstream has none of these tests.
`tests/rns_1_6_2_stamps_probe.rs` feeds `.dstamp` records to the pinned
Python verifier: the fixture's stamp file loads at the destination cost,
and a cost above its value, other stamp material, another file version, a
13-byte stamp and bytes that are not msgpack are each refused
(`RNS/Stamps.py:999-1022`). The new
`transport/tests_parts/two_transport_loopback_stamped_link.rs` links two
Rust transports over loopback TCP with the initiator grinding its link
request key at cost 8: a responder enforcing link request stamps at that
cost activates the link, and one at the 40-bit cap never proves it. The new
targets `tests/discovery_receive_usage_probe.rs` and
`tests/resource_hashmap_stride_usage_probe.rs` exercise the discovery receive
worker with the Python 1.6.2 discovery announces of the stamp fixture over a
TCP listener, and the per-resource hashmap stride between Rust peers either
side of the 403-byte link a full stride-74 update needs.
`tools/scripts/python_reference_pins_rns16.py` resolves a pin site equally
near 1.5 and 1.6 to 1.6, and
`tools/scripts/check_python_reference_pins.py` reports a failing
`git ls-files` as a tracked-file listing error rather than an unreadable
canonical pin; its self-test covers both and checks that the `PINNED`
constant of `python_rns_1_6_interop.rs` is a current 1.6 pin site.
`tests/fork_publish_contract_parts/hil_exact_lists_probe.rs` fails when a
test whose ignore reason names the `verify.yml` `hil-pr` step is not run by
it, or when a name the step passes to `--exact` matches no such test.
`python_rns_1_6_interop.rs` gains `empty_advert_hashmap_small_mtu_tcp`, the
300-byte single-segment resources both ways over the TCP client, and the
`rate_table` case reads the violations, `last` and `blocked_until` from one
row, so a concurrent violation cannot make it compare two reads.

R23, release debt. Upstream site: none; every change is to fork-only code,
tests or docs. `src/discovery/lifecycle.rs` loses
`InterfaceDiscoveryLifecycle::initial_autoconnect` and
`initial_autoconnect_ran`, which nothing called once the discovery worker
ran Python's initial auto-connect pass (`RNS/Discovery.py:745-753`);
`lifecycle_tests.rs` keeps the duplicate-endpoint rule on
`plan_autoconnect`. `src/destination/request/frame.rs` loses the deprecated
`FrameDecodeError::RequestedAtNotF64`, and the `reticulumd` control request
tests in `test_validated_peer_links_sections/control_request_requested_at.rs`
pin an int `requested_at` answered and a nil one refused with `0xF4`,
through a `control_request_at` helper beside `control_request` in
`core_tests.rs`.
`StampPolicyError::InvalidCost` becomes `{ setting, value }`, `setting` the
new `#[non_exhaustive]` `StampCostSetting` that names the builder
(`src/stamp_parts/policy.rs`, re-exported from `src/stamp.rs`), each
variant documented by its builder; the `InvalidCost` variant is itself
`#[non_exhaustive]`. The new part
`tests/rns_1_6_2_stamps_parts/policy_invalid_cost.rs`, included from
`rns_1_6_2_stamps.rs`, pins from outside the crate that every cost setter
names its own setting and the value for NaN, infinite, negative and
above-cap input, that 0, 1, 99.9 and 100 are accepted, and that a chained
builder reports the first setter that failed.
`TransportHandler::network_identity` moves from
`transport/runtime_management.rs` to `transport/handler.rs`. The lib test
logger's doc lists the records it keeps per target. The
`discovery_announce_decode` fuzz target reads its seeds with `serde_json`,
a new direct dependency of the fuzz crate at the version its lock already
held. A zero-length `rate_table` reply frame is pinned as
`RpcError::Decode`. `tools/scripts/test_capture_rnsd_rpc_replies.py` covers
`merge_base` and the fixture map split and splice, with a stand-in
`umsgpack` that packs and reads the msgpack kinds those cases use.
`reticulumd`'s `discovery_stamp_value` tests keep a value of exactly
`STAMP_COST_CAP` and read the fallback warning from the daemon's log
capture. The `Transport::try_send_announce` rustdoc, the README and the
CHANGELOG describe stamp persistence under
`TransportConfig::set_storage_path`, and
`announce_emit_stamp_store_more.rs` pins that a directory at the stamp
path is not replaced by a ground stamp. The CHANGELOG gains Breaking
entries for the two removals and for the stamp-stripped
`AnnounceEvent::app_data`.
The crate README's Known divergences register names its second cite tier,
RNS 1.6.2 at commit `88bbf939a8e2a3b61f2504d011cfd685c9de290c`, beside the
1.5.2 one, and gains entries for
a link request key grind that fails (`Transport::link` returns
`RnsError::StampUnavailable` where Python closes the `Link` with
`STAMP_FAILURE`), for the stamp cost clamps of `stamp::cost_to_fp` and
`stamp::target_from_fp`, and for stamps kept in memory without a storage
root. A `Not implemented (transport-node features outside the client
scope):` group lists tunnel synthesis extensions and reverse synthesis, the
`[filter]` type lists, the configurable hop limiter, rebroadcast
deduplication, path pool culling, the known destinations store, identity
value grinding, the `[stamps]` config section, and the rnpath and rnstatus
stamp columns. Docs only, no library change.

Fork commits `f0f2df5b`, `2b564170`, `3401e7f3` and `da83424c`: release 0.19.0.
The first bumps the crate version to 0.19.0 at every manifest and
consumer-snippet site (`Cargo.toml`, `crates/libs/rns-transport/Cargo.toml`,
`crates/apps/reticulumd/Cargo.toml`, `crates/apps/rns-tools/Cargo.toml`, the
snippet in `crates/libs/rns-transport/README.md` and
`docs/getting-started.md`) and in `Cargo.lock` and
`crates/libs/rns-transport/fuzz/Cargo.lock`, where the fuzz lock changes
only its version line, and retargets the two hand pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` to `0.19.0`; the
root `VERSION` file stays. In the same commit, so no tree between the bump
and the notes fails the minor-bump release-notes rule, it promotes
`## Unreleased` to `## 0.19.0 - 2026-12-11` in the crate `CHANGELOG.md`
with `### Breaking` first, gives the hashmap stride bullet its
`Migration:` clause, has the `DiscoveryAnnounceError` bullet name the lost
`Clone`, `PartialEq` and unwind-safety the semver run reports, puts the
macOS-runner ledger-pin wording in the past tense, and opens `### Changed`
on the version bullet (10 major semver findings against `v0.18.5`, the ten
lints by name) and the restated include-set bullet naming fifteen parts. It
renames this section from `## Unreleased` to `## 0.19.0`, adds the
`release 0.19.0` legend and rows, and adds the 0.19.0 block to the
`## Patch list` of the crate README, folded into the intro sentence with
the 0.18.5 block left as a standalone paragraph; its bullets are the
stamps, the resource 1.6.2 changes, the rnsd RPC additions, interface
discovery, the Python-in-the-loop proofs, and the consumer note (pin
0.19.0, read `### Breaking`, stamps enforced by default with
`enforce(false)` and `disabled()` as the escape hatches, resource receivers
upgraded first). The label pins in `ledger_contract.rs` read `0.19.0`
first with no `Unreleased` label; `readme_patch_list.rs` keeps the 0.18.5
block as a relative-order twin with its needles in a const; the
`release_0_18_5_probe.rs` date pin keeps only its `contains` check, its
ledger pin slices the 0.18.5 section by heading, its consumer-note pin
drops the dependency snippet, and its hand-pins test moves to the new
`release_0_19_0_probe.rs`, included from `fork_release_docs_contract.rs`.
The second has `release_0_19_0_probe.rs` read `f0f2df5b` in the release
legend and its paragraph header, and adds the range pin copied from the
0.18.5 probe: every short hash this section cites lies in
`coyote-rns-transport-v0.18.5` up to the `coyote-rns-transport-v0.19.0`
tag once that is reachable and `HEAD` before, every commit of that range
that touches more than the two ledgers is cited, and the release patch
cites no ledger-only commit. The ledger commits that cite the two commits
above are omitted from the patch headers like every commit whose changes
touch only this file.
The third lets the release's Python-in-the-loop proof row sit under
`crates/apps/reticulumd/tests/python_rns_1_6_interop_parts/`, where this
release's live Python target keeps its children, as well as under
`python_channel_interop_parts/`: `patch_set_ledger_rows_name_a_patch_from_the_legend`
in `fork_publish_contract.rs` reads both directories through
`is_python_interop_fixture` in
`fork_publish_contract_parts/ledger_contract.rs`, and
`fork_publish_contract_parts/ledger_contract_fixtures.rs` pins that helper
to those two directories. R21 is renamed to carry `Python-in-the-loop` in
its phrase, as the 0.18.5 `Python-in-the-loop rnsd path rpc interop` patch
did. The fourth rewords the hop limit entry of the crate README's Known
divergences register: decoding refuses a received count of 128 on every
carrier (`packet.rs:201`), so the hop the crate takes back off for a local
client or the shared instance before its `PATHFINDER_M` check
(`transport/inbound_processing.rs:184-186`, `:197`) lets nothing through
that Python drops (`RNS/Transport.py:2108-2109`, `:2114`), and the local
hops delta (`transport/inbound_processing.rs:156-159`) is the one
difference at the default of 128. Docs only, no library change.

## 0.18.5 (upstream 0.14.0)

Every file changed since the `0.18.4` release and the patch each change
belongs to. Patch ids: Q1 is rnsd path rpc, Q2 is path interface, Q3 is
link establishment timeout. The `rnsd path rpc` patch is fork commits
`1528b698`, `bab079de`, `6f22dca2`, `0adb116e`, `75126a26`, `5faf736d`,
`50a177eb`, `60410ca9`, `cc67d5f3`, `d0e34ef2`, `ef50cff5`, `689f5ab3`,
`31576efd`, `7edc5c91`, `1867e6e4`, `800fa3ee`, `5d7fd412`, `d6eee86a`,
`8bc21180`, `c3eaddcc` and `dfb85779`. The `path interface` patch is fork
commits `3fddb1b4`, `280495b7`, `862a1128`, `6883f5ee`, `dd935a20`,
`3b2ffcb5`, `061b3176`, `bf3968a0`, `14176cc2`, `f052002c`, `7ecd0eca`,
`42748fdd`, `31576efd`, `7edc5c91`, `1867e6e4`, `800fa3ee`, `5d7fd412`,
`d6eee86a`, `8bc21180` and `dfb85779`.
The `link establishment timeout` patch is fork commits `a451a06e`,
`312ede0a`, `7edc5c91`, `800fa3ee`, `d6eee86a` and `91c32571`. The
`Python-in-the-loop rnsd path rpc interop` patch carries no other id and
is fork commits `60410ca9`, `cc67d5f3`, `d0e34ef2`, `ef50cff5`,
`689f5ab3`, `a451a06e`, `312ede0a`, `ad5c7e15`, `cc69ed29`, `02b2cfb9`,
`9b21a2c9`, `1867e6e4`, `800fa3ee`, `5d7fd412`, `d6eee86a`, `8bc21180` and
`c3eaddcc`. The `release 0.18.5` patch carries no other id and is fork
commits `8679349e`, `12239075`, `80e0cb4d`, `728464e5`, `b85267ae` and
`de64d639`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | release 0.18.5 |
| `Cargo.toml` | release 0.18.5 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.18.5 |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release 0.18.5 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | rnsd path rpc, release 0.18.5 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | rnsd path rpc, path interface, release 0.18.5 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | rnsd path rpc, Python-in-the-loop rnsd path rpc interop, link establishment timeout, path interface, release 0.18.5 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_4_probe.rs` | release 0.18.5 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_5_probe.rs` | release 0.18.5 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs` | rnsd path rpc, path interface |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/graceful_stop_probe.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_announce_emitted.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc.rs` | rnsd path rpc, Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_paths_live.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_paths_recipe_probe.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_roaming.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_roaming_recipe_budget_probe.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_roaming_restart.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_stdlib_listener_rpc_probe.rs` | rnsd path rpc |
| `crates/apps/reticulumd/tests/support/python_channel_events.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/reticulumd/tests/support/python_channel_process.rs` | Python-in-the-loop rnsd path rpc interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.18.5 |
| `crates/libs/rns-transport/CHANGELOG.md` | rnsd path rpc, Python-in-the-loop rnsd path rpc interop, link establishment timeout, path interface, release 0.18.5 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.18.5 |
| `crates/libs/rns-transport/README.md` | rnsd path rpc, Python-in-the-loop rnsd path rpc interop, link establishment timeout, path interface, release 0.18.5 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.18.5 |
| `crates/libs/rns-transport/src/transport/links_parts/transport.rs` | path interface |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_establishment.rs` | link establishment timeout |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_open.rs` | link establishment timeout |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/path_interface.rs` | path interface |
| `crates/libs/rns-transport/src/transport/mod.rs` | path interface |
| `crates/libs/rns-transport/src/transport/next_hop_metrics.rs` | link establishment timeout |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc.rs` | rnsd path rpc |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/decode.rs` | rnsd path rpc |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/framing.rs` | rnsd path rpc |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/path_row.rs` | rnsd path rpc |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/paths.rs` | rnsd path rpc |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/mock_server.rs` | rnsd path rpc |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/mod.rs` | rnsd path rpc |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/paths.rs` | rnsd path rpc |
| `crates/libs/rns-transport/src/transport/tests.rs` | link establishment timeout, path interface |
| `crates/libs/rns-transport/src/transport/tests_parts/establishment_timeout_python_sizing.rs` | link establishment timeout |
| `crates/libs/rns-transport/src/transport/tests_parts/path_interface_api.rs` | path interface |
| `crates/libs/rns-transport/tests/link_establishment_timeout_shared_instance_probe.rs` | link establishment timeout |
| `crates/libs/rns-transport/tests/path_interface_api.rs` | path interface |
| `crates/libs/rns-transport/tests/path_interface_usage_probe.rs` | path interface |
| `crates/libs/rns-transport/tests/path_interface_usage_probe2.rs` | path interface |
| `crates/libs/rns-transport/tests/shared_instance_rpc_api.rs` | rnsd path rpc |
| `crates/libs/rns-transport/tests/shared_instance_rpc_departed_server.rs` | rnsd path rpc |
| `crates/libs/rns-transport/tests/shared_instance_rpc_io_kind_probe.rs` | rnsd path rpc |
| `crates/libs/rns-transport/tests/shared_instance_rpc_paths_probe.rs` | rnsd path rpc |
| `crates/libs/rns-transport/tests/support/every_rpc_error.rs` | rnsd path rpc |
| `crates/libs/rns-transport/tests/support/msgpack_value.rs` | rnsd path rpc |
| `crates/libs/rns-transport/tests/support/stdlib_rpc_frame.rs` | rnsd path rpc |
| `crates/libs/rns-transport/tests/support/stdlib_rpc_handshake.rs` | rnsd path rpc |
| `docs/fork/PATCHSET.md` | rnsd path rpc, Python-in-the-loop rnsd path rpc interop, link establishment timeout, path interface, release 0.18.5 |
| `docs/getting-started.md` | release 0.18.5 |

Fork commits `1528b698`, `bab079de`, `6f22dca2`, `0adb116e`, `75126a26`,
`5faf736d`, `50a177eb`, `60410ca9`, `cc67d5f3`, `d0e34ef2`, `ef50cff5`,
`689f5ab3`, `31576efd`, `7edc5c91`, `1867e6e4`, `800fa3ee`, `5d7fd412`,
`d6eee86a`, `8bc21180`, `c3eaddcc` and `dfb85779`: Q1, rnsd path rpc.
Upstream site: the fork-added rnsd RPC client
`crates/libs/rns-transport/src/transport/shared_instance_rpc.rs` (O2 of
`## 0.18.3`, P2 of `## 0.18.4`) and its sub-parts; upstream carries none
of it. The client had one call, `interface_stats`, and its `call` and
`exchange` were bound to that request's bytes and reply type, so a
shared-instance client could not drive rnsd's path table the way `rnpath`
does over the control connection. `1528b698` gives `call` and `exchange` a
request parameter and a `rmpv::Value` result, the generic seam every call
now shares, re-expresses `interface_stats` on it with its byte constant
`INTERFACE_STATS_REQUEST` kept as the pinned vector, and adds the
sub-parts `shared_instance_rpc/paths.rs` and
`shared_instance_rpc/path_row.rs`: `path_table(endpoint, key, max_hops,
timeout) -> Result<Vec<PathRow>, RpcError>`, `next_hop_interface_name`,
`drop_path`, `drop_all_via` and `first_hop_timeout`, the requests
`rpc_loop` reads (`RNS/Reticulum.py:1274-1334`, `:1283-1285`, `:1289`,
`:1291`, `:1305-1306`), each one connection under the caller's timeout,
hashes sent as msgpack bin since `Transport.path_table` is keyed by `bytes`
(`RNS/Transport.py:2459`, `RNS/vendor/umsgpack.py:505-506`) and the
`max_hops` key always present, nil for `None`, since a missing key raises a
`KeyError` that `rpc_loop` logs at `RNS/Reticulum.py:1333-1334` without
answering; the `#[non_exhaustive]` `PathRow` carries the six fields of
`get_path_table`'s rows (`RNS/Reticulum.py:1638-1648`) with `timestamp`
and `expires` read as int or float, since a dropped but not yet culled row
carries the int `0` (`RNS/Transport.py:3219-3226`), and the whole entry in
`raw`; `next_hop_interface_name` reads the str `"None"`
(`RNS/Reticulum.py:1715`, `RNS/Transport.py:3162-3164`) and nil as `None`;
`first_hop_timeout` reads the int `6` or the float
(`RNS/Transport.py:3194-3197`) as `f64`. `drop_path_settled` runs
`drop_path` and then polls `next_hop_interface_name` every 50 ms under the
same timeout until the cull on the next `Transport.jobs` tick
(`RNS/Transport.py:248`, `:855`, `:1088-1090`) has popped the entry, whose
cached announce `path_request` (`RNS/Transport.py:3459`) answers from
until then; it returns `Ok(false)` at once when there was no path, and its
rustdoc says a `Timeout` can also be a re-learned destination. `RpcError`
gains `is_transient()`, the retry rule of the `Io` and `io_kind()` docs as
one predicate (`Timeout`, or `Io` or `Connect` of kind `ConnectionReset`,
`ConnectionAborted`, `BrokenPipe` or `UnexpectedEof`); no variant is
added. The `decode.rs` map helpers are widened to the module for the row
decoder. The same commit has the mock peer
`shared_instance_rpc/tests/mock_server.rs` serve a scripted sequence of
connections on one listener (`spawn_sequence`, `finish_all`) and adds
`shared_instance_rpc/tests/paths.rs`, declared from `tests/mod.rs`, which
pins the exact request bytes of every call (`max_hops` nil and `\x05`, the
bin 8 header before the hash), the row decoding with an unknown key kept
in `raw` and an int `0` timestamp, the `Decode` texts naming the bad key,
the settled helper's three sequences and `is_transient()` over every
variant and kind; `tests/mod.rs` also asserts the `interface_stats`
request bytes equal the pinned constant. `bab079de` holds the calls to the
same vectors from outside the crate in `tests/shared_instance_rpc_api.rs`
over a loopback server that completes the stdlib handshake and answers one
canned reply per connection, with `PathRow` a `Clone + Debug + PartialEq`
value read by name and every future `Send`, keeps the eight-variant pin
and the consumer-written `readme_retryable` as the README pin and has it,
the io kind probe's `retryable` in
`tests/shared_instance_rpc_io_kind_probe.rs` and the hil poll's kind-only
`shared_instance_rpc_retryable` in
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc.rs`
assert agreement with `is_transient()` (the last differs only on
`Timeout`, which the poll returns rather than retries); teaches the
CPython stdlib listener
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_stdlib_listener_rpc_probe.rs`
the path branches, its `drop path` branch answering
`isinstance(request["destination_hash"], bytes)` so the Rust `drop_path`
result is the bin pin, its `path_table` branch logging the `max_hops` it
read and answering two canned rows with an int `0` timestamp, its
`next_hop_if_name` branch answering the str `"None"`, `first_hop_timeout`
the int `6` and `all_via` the int `2`, exercised by a new ignored part
that also settles a drop in two connections; reopens the CHANGELOG
`## Unreleased` with the Added bullets for the calls, the settled helper
and `is_transient()`, each stating the facts settled (hashes as bin, the
drop window and what to poll, the `"None"` str, the int-or-float slots)
with their Python cites; and extends the full-hash ledger pin in
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
to the reopened section. The live rnsd proofs of these calls and the
README section that documents them are not in this patch. `6f22dca2`
adopts the pins a usage probe wrote into `tests/shared_instance_rpc_api.rs`
(a next hop that never clears as `Timeout` within one budget after at least
five dials at the 50 ms cadence, `max_hops` `0` and `255` as their integers, a
nil next hop, a 15-byte `via` as `Decode`, an honest server silent after
the request or after the drop as `Timeout` with no poll sent, a
wrong-shaped poll reply as `Decode` after two dials), has both settle pins
assert at least one poll interval per intermediate name, has the
`next_hop_interface_name` rustdoc name the arm for a destination local to
the rnsd process (`RNS/Transport.py:2908-2909`, kept out of the path table
by `:2211`), the `drop_path_settled` rustdoc say what a retry after a
mid-poll error observes, the request builder say why an encode failure
reads as `Protocol`, and the row decoder spell the hash width as
`ADDRESS_HASH_SIZE`. `0adb116e` has the two drop calls say that a
`Timeout` or `Io` after the request left the client leaves the effect
unknown and that repeating them is safe, the settled helper say it never
retries a transient poll error, the next-hop decoder name a str that is
not UTF-8 apart from a reply that is no str (pinned with a raw frame in
`shared_instance_rpc/tests/paths.rs`), the request builder take any
ordered pairs, `interface_stats` decode inside its timeout like the path
calls, the mock peer's single-connection `finish` assert exactly one
connection was served, the hil predicate pin cover every variant, the
CPython probe hand `drop_all_via` the rows' next-hop hash, and the
CHANGELOG mirror the new sentences. `75126a26` adopts a second set of
black-box pins into `tests/shared_instance_rpc_api.rs` (`hops` outside a
byte, a row short of a field, a non-map row and mistyped scalar replies as
`Decode`; two calls in flight each on their own connection; a server gone
after the first poll never reported as settled), has the `is_transient`
rustdoc point at the settled helper's other `Timeout` meanings, the module
doc name the `path_table` fn unambiguously, the CPython probe compare the
rows' `via` against its local, and the CHANGELOG carry the `drop all_via`
re-count note and the adopted pins. `5faf736d` spells the rnstatus request
out in the `tests/mod.rs` round-trip pin instead of comparing the constant
against itself, pins in `shared_instance_rpc/tests/paths.rs` that a poll
meeting a closed connection comes back as the transient `Io` with no retry,
has the `path_table` rustdoc say a missing `max_hops` key hangs the client
until its timeout or the next dial, fills the ragged next-hop rustdoc, and
has the CHANGELOG name the dial count the never-settles pin asserts.
`50a177eb` has the fork docs contract
(`crates/apps/reticulumd/tests/fork_release_docs_contract.rs`,
`fork_release_docs_contract_parts/request_layer_api_docs.rs`) walk
`shared_instance_rpc/paths.rs`, `shared_instance_rpc/path_row.rs` and
`RpcError::is_transient`, so every public item there cites Python or says
fork-only, and hold `PathRow` to the read-by-field `#[non_exhaustive]`
shape of the other decoded rows; has `PathRow::via` and `drop_all_via` say
the slot is the announce's `received_from`, the destination hash itself for
a path heard directly (`RNS/Transport.py:2177-2178`, `:2202`), so a
destination hash also drops its own direct path; has the mock peer abort
an unfinished task on drop; tightens the one-budget ceilings to 1200 ms;
adds two black-box pins (a sixteen-char str `hash` or `via` as `Decode`, a
mistyped drop reply as `Decode` after one dial) beside the uint 8
`max_hops` vector; and moves the path-call imports to the CPython probe
part, whose listener now logs an unexpected request. `60410ca9` has the
`drop_path` and `drop_path_settled` rustdocs in `shared_instance_rpc/paths.rs`
carry the window as measured against rnsd 1.5.2 (the row still listed with
timestamp 0 and the next hop still named under a millisecond after the
drop, both gone at about 160 ms, the helper true in 110 to 160 ms as
first measured, the bound one 250 ms tick) and adds the black-box file
`tests/shared_instance_rpc_paths_probe.rs` beside
`tests/shared_instance_rpc_api.rs`: one shared budget across a slow drop and
the polls that follow, the path calls over a unix endpoint answering like
TCP, a wrong key on a path call as `Authentication` after one dial, a
two-thousand-row `path_table` reply past 64 KiB with reversed keys read by
name, only the exact str `"None"` as `None`, `drop_all_via` reading an int
only, and a zero budget as `Timeout`. `cc67d5f3` documents the calls for
consumers: the crate README gains the section `## Driving rnsd's path
table` after `## Reading rnsd's interface statistics`, with its TOC entry,
naming the six calls and `PathRow` as the client side of the requests
`rpc_loop` serves rnpath (`RNS/Reticulum.py:1283-1306`,
`RNS/Utilities/rnpath.py:255`, `:406`, `:427`), the roaming problem they
solve (the replacement rule at `RNS/Transport.py:2236-2286`, `.online`
never invalidating a row, the restore from `storage/destination_table` by
interface hash at `:404-441`), the suspect-path recipe (match the row's
`interface` to the `interface_stats` `name`, the same `str(interface)` at
`RNS/Reticulum.py:1527` and `:1645`; on `online == false` or an interface
newer than the row, `drop_path_settled`, one `request_path`, then the link
with `first_hop_timeout` as the first-hop budget), the measured window,
hashes as msgpack bin, the `via == hash` reading of a direct row for
`drop_all_via` and `is_transient()` for the dial, and two `Not
divergences:` bullets for the typed client and the predicate; carries the
name equality and the measured window into the CHANGELOG bullets, whose
pin clause names the live part and the new black-box file; and pins the
shared README and CHANGELOG claims in
`fork_release_docs_contract_parts/readme_patch_list.rs`. `d0e34ef2` has
the CHANGELOG pin clause say the live part records the window rather than
pins it and file the settle pins under the `drop_path_settled` bullet, has
the README recipe say how a consumer sees an interface come back (the stats
carry no per-interface uptime, `RNS/Reticulum.py:1527-1566`), widens the
settle figure to about 110 to 180 ms in the rustdoc, README and CHANGELOG
after the transport-enabled run, and has `readme_patch_list.rs` pin the
window inside the `drop_path_settled` bullet and in its rustdoc. `ef50cff5`
has the `drop_path` rustdoc point at `drop_path_settled` for the observed
window instead of repeating it, adds the test-only Changed bullet for the
harness constructors and the missing comma in the settle pin clause to the
CHANGELOG, names the path table in the README's framing paragraph and the
third live part in its pin paragraph, and has the
`tests/shared_instance_rpc_paths_probe.rs` header say its unix twin binds a
filesystem socket standing in for the abstract name. `689f5ab3` has
`readme_patch_list.rs` pin that the section follows `## Reading rnsd's
interface statistics` directly, that the table of contents links it and
that the recipe names `Transport::request_path`; has the window sentence in
the README, CHANGELOG and `drop_path_settled` rustdoc attribute the 250 ms
tick to the cull, read by the helper on its next 50 ms poll; and widens the
settle figure to about 50 to 180 ms after a 54 ms run.
Nine hygiene commits follow. `31576efd` renames the private module
`shared_instance_rpc/path_table.rs` to `path_row.rs`, which drops the
`fn@` disambiguator its rustdoc links needed, corrects the `PathRow` field
cites to `RNS/Reticulum.py:1642-1645`, has `framing.rs` say a request map
carries at most two keys, and has `drop_path_settled` say that a `Timeout`
which cuts a dial leaves one `rpc_loop` error line in rnsd's log and
advises a one-to-two-second budget. `7edc5c91` moves the private copies of
the stdlib handshake, framing, msgpack and every-error helpers that
`tests/shared_instance_rpc_api.rs`, `shared_instance_rpc_departed_server.rs`,
`shared_instance_rpc_io_kind_probe.rs` and `shared_instance_rpc_paths_probe.rs`
each carried into `tests/support/stdlib_rpc_handshake.rs`,
`stdlib_rpc_frame.rs`, `msgpack_value.rs` and `every_rpc_error.rs`, matches
the vanished-server case to `Connect` or `Io` under a 400 ms ceiling, caps
the silent-server case at 1200 ms and has the paths probe's canned servers
abort on drop.
`1867e6e4` has `fork_release_docs_contract.rs` walk
`shared_instance_rpc.rs` and the `path_row.rs` path, covers `RpcKey`,
`InterfaceStat` and `InterfaceStats` in the hidden-fields part, and has
`python_stdlib_listener_rpc_probe.rs` type-check every hash it receives as
bytes. `800fa3ee` is the wording pass over the README, CHANGELOG and this
ledger that cites `path_row.rs` and spells out the `interface_stats` bytes.
`5d7fd412` widens the `drop_path_settled` rustdoc's gone-at figure to the
recorded range, about 160 to 220 ms, so the rustdoc and the README,
CHANGELOG and this ledger carry one figure, and has the paths probe's
endless server surface its panic. `d6eee86a` drops the walk entry the docs
contract counted twice once `shared_instance_rpc.rs` joined its file list
and pins the exact walker floor, pins the every-error census at sixteen,
and shares the `{sha256}` digest prefix from `tests/support/stdlib_rpc_frame.rs`.
`8bc21180` bounds the vanished-server case by its 700 ms budget instead of
a 400 ms ceiling, and guards the every-error census with an exhaustive
in-crate `match` over `RpcError` in `shared_instance_rpc/tests/paths.rs`,
so a new variant fails to compile with a pointer to the list to extend.
`c3eaddcc` drops the release stamp from that list's doc, the in-crate match
being the guard, and keeps the `Test-only` prefix on the CHANGELOG bullet.
`dfb85779` has that bullet credit the abort-on-drop guard to
`shared_instance_rpc_paths_probe.rs`, keeps the 400 ms ceiling with
`7edc5c91` and the 700 ms budget with `8bc21180` in this narrative, gates
the vanished-server case off Windows, where a refused loopback connect
retries for about a second inside Winsock, and has the
`request_layer_api_docs.rs` header admit the read-by-field rows.

Fork commits `3fddb1b4`, `280495b7`, `862a1128`, `6883f5ee`, `dd935a20`,
`3b2ffcb5`, `061b3176`, `bf3968a0`, `14176cc2`, `f052002c`, `7ecd0eca`,
`42748fdd`, `31576efd`, `7edc5c91`, `1867e6e4`, `800fa3ee`, `5d7fd412`,
`d6eee86a`, `8bc21180` and `dfb85779`: Q2, path interface.
Upstream site: `Transport::path_status` in
`crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs`,
which reads one path table entry under the handler lock and reports the
next hop, interface and hops; upstream carries `path_status` and the
whole-table export `path_table` but no per-path read that also names the
interface and dates the entry, so a transport that holds its own table
could not read the interface's name or the entry's time for one path
without exporting every row. `3fddb1b4` adds the section file
`crates/libs/rns-transport/src/transport/links_parts/transport_sections/path_interface.rs`,
included from `links_parts/transport.rs` beside `path_table.rs` so
`close_channel.rs` stays unchanged, with
`Transport::path_interface(&AddressHash) -> Option<PathIface>` and the
`#[non_exhaustive]` `PathIface { iface, name, learned_at, hops }`,
re-exported from `transport/mod.rs` beside `TransportPathTableEntry`:
the handler lock is taken, the entry's interface, hops and `Instant` are
copied out and the guard dropped before the interface manager lock is
taken for the display name, the same order `next_hop_metrics` uses;
`iface` is the row's `IDX_PT_RVCD_IF` slot that Python's
`Transport.next_hop_interface` returns as the interface object
(`RNS/Transport.py:3156-3164`, `:4127`), `learned_at` is the
`IDX_PT_TIMESTAMP` slot (`:4122`, set from `now` at `:2458-2459`)
converted from the entry's `Instant` to a `SystemTime`, `name` is the
interface manager's display name, the source of
`TransportPathTableEntry::interface_name`, and `None` means the table has
no entry, the `path_found == false` case of `path_status`, whose shape is
unchanged. Pinned by the new part
`crates/libs/rns-transport/src/transport/tests_parts/path_interface_api.rs`,
included from `transport/tests.rs`, where a connector that learned a
listener's announce over loopback reads the record, agrees with
`path_status`, `hops_to` and `path_table` on the interface, name and hops,
brackets `learned_at` within a second of the announce, sees `name` turn
from `None` to the display name set on the manager, and reads `None` for
an unknown and an expired destination; and by the black-box twin
`crates/libs/rns-transport/tests/path_interface_api.rs`, which pins the
same facts by field from outside the crate and `PathIface` as a `Send +
Sync` value type. The same commit adds the section file to
`FORK_NEW_FILES` in `fork_release_docs_contract.rs` and `PathIface` to the
expected and by-field struct lists in `request_layer_api_docs.rs`.
`280495b7` adds the CHANGELOG `### Added` bullet, the README paragraph in
`## Driving rnsd's path table` that names `Transport::interface_events()`
as the in-process up/down stream and the `expire_path` then
`request_path` recipe, the `Not divergences:` bullet, and the
`readme_patch_list.rs` pin that reads them. `862a1128` adopts the
black-box `crates/libs/rns-transport/tests/path_interface_usage_probe.rs`:
a transport with no interfaces answers `None` for an unknown destination
and for one of its own, the record's `iface` is the address the interface
manager minted for the `TcpClient` and so the tag `interface_events()`
carries, a listener that stops is read as `Disconnected` under that tag
and `expire_path` then `request_path` leaves no entry, and a second
accepted announce moves `learned_at` forward. `6883f5ee` says in the
rustdoc, CHANGELOG, README paragraph and `Not divergences:` bullet that
`name` is also `None` for an interface no longer registered with the
manager, whose path `path_table` omits and `path_interface` still returns,
and that only Python's path-table branch is mirrored (`:3163` answers the
shared-instance interface for a `destinations_map` destination); derives
`Eq` on `PathIface`; clamps the learn time with `checked_sub`; and widens
the two twins' same-entry re-read check to 25 ms after a 50 ms sleep.
`dd935a20` names that branch in the README path table paragraph as well,
where the `readme_patch_list.rs` pin reads it. `3b2ffcb5` adds a fourth
probe test: the client interface is named and then stopped through the
manager, and the record is still returned with the same interface, hops
and learn time, `name` reads `None`, `path_status` still finds the path and
`path_table` omits the row. `061b3176` says in the rustdoc, CHANGELOG and
README that `learned_at` is the time the path was recorded, on the
accepted announce or on a tunnel or disk restore, lists `path_interface`
and `PathIface` in the README `## What this is` inventory, and names the
detached-interface pin in the CHANGELOG bullet and README paragraph.
`bf3968a0` corrects that sentence in the rustdoc, CHANGELOG and README: a
disk restore keeps the persisted row's own timestamp carried across the
restart (`restore_python_entry`, as Python keeps `serialised_entry[1]`,
`RNS/Transport.py:419`) while a tunnel restore stamps the restore moment,
drops the unpinned sub-millisecond figure, pins both restore cases in
`tests_parts/path_interface_api.rs`, puts
`#[deny(clippy::await_holding_invalid_type)]` on `path_interface` like its
siblings, and has the `readme_patch_list.rs` pin read the CHANGELOG claims
from the `path_interface` bullet alone. `14176cc2` adopts the black-box
`crates/libs/rns-transport/tests/path_interface_usage_probe2.rs`: a path
learned through a transport-enabled relay reads two hops on the learner's
own named client interface, the record agrees with the `path_table` row
including `learned_at` against `timestamp_secs`, two destinations keep
independent records and expiring one leaves the other, the read is `Send`
and stable over a thousand reads, and the `#[non_exhaustive]` struct
literal and exhaustive pattern fail to compile for a consumer under rustc.
`f052002c` is the rustfmt pass over the restore pins.
`7ecd0eca` drives the tunnel-restore pin through
`restore_tunnel_path_with_random_blobs`, the function the tunnel synth in
`tunnels.rs` calls, in place of the test-only `restore_tunnel_path` seam
that inserted whatever instant the test passed; drops the second probe's
claim that two transports mint the same address for clients of one relay
(addresses come from a per-manager counter, so the record is judged
against the learner's own tag alone); and widens the same-entry re-read
slack to 50 ms behind a 100 ms sleep (200 ms in the detached-interface
probe) in the three pins that used 25 ms.
`42748fdd` bounds the detached-interface sentence in the rustdoc,
CHANGELOG and README: the entry is still returned until the next cleanup
pass, every 10 s, culls an entry whose interface is gone (`handle_cleanup`
and `remove_stale`), and notes that the entry's `Instant` does not advance
across a system suspend, as `path_table`'s `timestamp_secs` does not.
Eight hygiene commits follow. `31576efd` has the `learned_at` rustdoc say
how the `checked_sub` conversion to wall-clock time fails (reworded in
`5d7fd412`), names the restored row age in
`tests_parts/path_interface_api.rs` as a 120 s constant (an age past the
uptime is clamped to now on a Windows boot-relative `Instant`), and adds the
pin there that `handle_cleanup` culls a detached interface's path.
`7edc5c91` gives the `within_bracket` assertions in the two usage probes a
message naming the `learned_at` read and its announce bracket. `1867e6e4`
has `fork_release_docs_contract.rs` walk the renamed `path_row.rs` path.
`800fa3ee` is the wording pass that adds the suspend caveat to the
`learned_at` clause in the README and CHANGELOG and groups the in-process
read under its own README heading. `5d7fd412` rewords the `learned_at`
clause to what `checked_sub` does: a wall clock reading less than the
entry's age yields a representable `SystemTime` before `UNIX_EPOCH`, and
the `unwrap_or(UNIX_EPOCH)` arm covers only an unrepresentable result.
`d6eee86a` moves the README pins in `readme_patch_list.rs` to the recipe
sentence's scoped topology qualifier and the unanswered-link-request wording.
`8bc21180` names the cull pin in the `tests_parts/path_interface_api.rs`
header.
`dfb85779` has that part's restored-row-age note say `Instant` is
boot-relative on every platform and a fresh Windows box is where the uptime
clamp showed up.

Fork commits `a451a06e`, `312ede0a`, `7edc5c91`, `800fa3ee`, `d6eee86a` and
`91c32571`: Q3, link establishment timeout.
Upstream site: `Transport::link`'s establishment timeout in
`crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_establishment.rs`
and its caller in `link_open.rs`, the `RNS.Link.__init__` sizing
(`RNS/Link.py:282-283`) the fork added in N2 `link request once` of
`## 0.18.2`. The first hop was sized by
`NextHopMetrics::first_hop_timeout` with the next hop interface's hardware
MTU, read from the interface manager, where Python passes the fixed
`RNS.Reticulum.MTU` of 500 bytes (`RNS/Transport.py:3194-3197`,
`RNS/Reticulum.py:93`): a shared-instance client interface carries a
262144-byte MTU, so a 1-hop link over it at the 62500 bps default bitrate
stayed pending about 45 s instead of about 12 s. `a451a06e` lifts the
500-byte constant out of `medium_path_timeout_for_bitrate` in
`crates/libs/rns-transport/src/transport/next_hop_metrics.rs` as
`RETICULUM_MTU`, tied by a const assertion to the link layer's
`LEGACY_RETICULUM_MTU`, sizes the first hop with it, drops the
hardware-MTU parameter from `establishment_timeout_for` (the hardware MTU
still signals the link MTU in the request), documents on both
`NextHopMetrics` timeout methods that Python passes the fixed MTU, and
records in the rustdoc, the CHANGELOG and the README divergence register
that the bitrate stays the local next-hop interface's where a Python
shared-instance client asks the shared instance for the figure
(`RNS/Reticulum.py:1728-1732`), a gap of milliseconds when the shared
instance's next hop is a TCP interface and of seconds behind a slow radio
hop, which `shared_instance_rpc::first_hop_timeout` reads rnsd's side of.
Pinned by the new part
`crates/libs/rns-transport/src/transport/tests_parts/establishment_timeout_python_sizing.rs`,
included from `transport/tests.rs`: a 1-hop link over a 262144-byte
interface times out between 12.060 and 12.070 s, a 3-hop one between
24.060 and 24.070 s, interfaces of 500, 16384 and 524288 bytes give the
same 1-hop timeout, and the maintenance job leaves the 1-hop link pending
at 11 s and closes it with `Timeout` at 13 s. The CHANGELOG `### Fixed`
bullet of `## Unreleased` carries the entry. `312ede0a` adds the black-box
twin `crates/libs/rns-transport/tests/link_establishment_timeout_shared_instance_probe.rs`:
a client attached to a transport-enabled Rust server with a 262144-byte
MTU and a forced 62500 bps bitrate learns a destination at one hop, the
destination's host leaves, and the client's link closes with `Timeout`
between 12 s and 14.56 s (observed 13.05 s) where the hardware-MTU sizing
left it pending about 45 s; qualifies the residual first-hop gap in the
rustdoc, the CHANGELOG, the README register and this narrative as
milliseconds when the shared instance's next hop is a TCP interface and
seconds behind a slow radio hop, naming
`shared_instance_rpc::first_hop_timeout` as the client that reads rnsd's
side; and has
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs`
pin the `### Fixed` bullet by its opener and cites, the register entry
above `Not divergences:` and not below it, and this ledger's Q3 id, label,
header and rows, which is why that part, the README and this file are
rowed under the patch.
Four hygiene commits follow. `7edc5c91` has the black-box twin close its
link against the one-hop figure instead of the generic per-hop sum its
message and bound carried. `800fa3ee` is the wording pass that has the
README recipe size the caller's own outer timeout on the retried link from
`first_hop_timeout`, since no link API takes a budget, and reads the
first-hop range as a finite float between 6.0 and 60.0 in the README and
this narrative. `d6eee86a` leaves the first-hop probe unqualified in the
README's recipe pin sentence and names its one-hop bound in the CHANGELOG.
`91c32571` has the `readme_patch_list.rs` pins find the CHANGELOG section by
the `### Fixed` bullet's opener and this section by its Q3 legend sentence,
and read this patch header joined across wrapped lines, so the release cut
that promotes the section leaves them green.

Fork commits `60410ca9`, `cc67d5f3`, `d0e34ef2`, `ef50cff5`, `689f5ab3`,
`a451a06e`, `312ede0a`, `ad5c7e15`, `cc69ed29`, `02b2cfb9`, `9b21a2c9`,
`1867e6e4`, `800fa3ee`, `5d7fd412`, `d6eee86a`, `8bc21180` and `c3eaddcc`: Python-in-the-loop rnsd path rpc
interop. `60410ca9` adds the part
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_paths_live.rs`,
included from `python_channel_interop.rs`, an ignored test against a live
Python rnsd (RNS 1.5.2) that proves the path calls on rnsd itself: on the
empty table `path_table` answers at once with `max_hops` nil and with an
int, the unknown-hash calls read rnsd's `"None"`, int `6`, `False` and `0`,
and `drop_path_settled` is `Ok(false)` without polling; a destination
announced by an attached Rust client is listed at hops 0 with a float
`timestamp`, an `expires` past it and `interface` equal to the
`interface_stats` `name` of the client's `LocalInterface[<port>]` (read
after the attach, since the `LocalClientInterface` joins
`Transport.interfaces` only then, `RNS/Interfaces/LocalInterface.py:457`)
and different from its `short_name`; `next_hop_interface_name` is `Some` of
that str; `first_hop_timeout` is a finite float between 6.0 and 60.0
(observed 6.000004); a random hash drops as `false` with the row still listed;
`drop_path` answers `true` and the immediate re-read is recorded (under a
millisecond after the drop the row is still listed with timestamp 0 and
the next hop still named; `None` at about 160 ms as first measured, widened
to 160 to 220 ms in `800fa3ee`); the second drop is
`false`; after a re-announce `drop_path_settled` is `true` (observed inside
one 250 ms tick) with the next hop `None` and the row gone; and
`drop_all_via(row.via)` counts at least 1. The same commit gives the
harness in `python_shared_instance_rpc.rs` the constructor
`SharedInstanceRpcRnsd::spawn_with_interfaces(instance, control_port,
config_dir, interfaces)` taking the whole `[interfaces]` text, with
`spawn` a thin wrapper around it for the AutoInterface section, and
`LiveSharedInstance` in `python_shared_instance_live.rs` the
`with_transport(bool)` toggle driving the `enable_transport` line, off by
default, both pinned by a non-ignored config-text test; the live part
spawns its rnsd with `with_transport(false)`. `cc67d5f3` names the part,
its proofs and the two harness constructors in the README section and the
CHANGELOG pin clause. `d0e34ef2` gates every item of the part `#[cfg(unix)]`
like the io part, since `SharedInstanceRpcRnsd::assert_running` is unix-only
and the target stays buildable on Windows; adds the sibling test
`python_rnsd_with_transport_and_a_given_interfaces_text_serves_the_path_calls`,
which spawns rnsd through `spawn_with_interfaces` with a
`TCPServerInterface` text and `with_transport(true)`, proves the interface
is listed under `TCPServerInterface[<name>/127.0.0.1:<port>]`
(`RNS/Interfaces/TCPInterface.py:689-695`) with no AutoInterface, that the
stats carry `transport_id` and `transport_uptime` (`RNS/Reticulum.py:1614-1618`),
and runs the row, next-hop, first-hop and settle checks; asserts `via ==
hash` and the `LocalInterface[` prefix on the client's row; bounds the
settle at two ticks (500 ms) in both tests; detaches and stops the Rust
client at the end; and has the `spawn_with_interfaces` rustdoc point at
the tail of `client_config` as the shape of the text. `ef50cff5` has the
transport-enabled sibling assert hops 0 (the inbound hop of
`RNS/Transport.py:1800` is taken back for a local client interface at
`:1938` with no transport gate), `via == hash`, a wall-clock `timestamp`,
`expires` past it, the `LocalInterface[` prefix and the first-hop range like
the first test; adds the third part
`python_rnsd_path_calls_filter_by_hops_and_repeat_idempotently`, which reads
the hops-0 row under `max_hops` 0 and 255 (`RNS/Reticulum.py:1641`), the
matched stats entry's `online`, `drop_path_settled` repeated on the settled
row as `Ok(false)` without polling, and `drop_all_via(row.via)` as 0 once the
row is gone and at least 1 after a re-announce; and has the part import
`PathRow`, take its per-dial budget from `SHARED_INSTANCE_RPC_CALL` and look
the client's stats entry up once. `689f5ab3` has the first part count its
empty-table dials as seven in its diagnostic line. `a451a06e` adds two
parts included from `python_channel_interop.rs`.
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_roaming.rs`
is the roaming scenario the path calls exist for, on loopback against a
live rnsd 1.5.2: a Rust transport D hosts the destination behind a
`TcpServer` and dials a transport-enabled relay R2, a second relay R1 dials
R2 and later opens the server rnsd's upstream B dials, both relays built
with `set_announce_retry_limit(0)` so D's single announce is relayed once;
rnsd runs `enable_transport = yes` with `TCPClientInterface`s A (to D) and
B (to R1, absent at start); a Rust shared-instance client C requests the
path and rnsd files D over A at hops 1 under the str
`TCPInterface[A/127.0.0.1:<port>]` equal to the `interface_stats` `name`
(C hears hops 1, the shared-instance hop taken back,
`RNS/Transport.py:1940`); B's listener then appears and reads online within
10 s while R1's own row still names R2; D stops A, the A entry reads
offline under a millisecond while the row still names A at hops 1; a link
over it closes with `LinkCloseReason::Timeout` in about 12.9 s; C's own row
expires on that timeout and, attached to a shared instance, C queues no
rediscovery, so one explicit request is sent and rnsd answers it from the
stale entry (`path is known`, no `Forwarding path request` line); then
`drop_path_settled` returns true, C expires its row, one `request_path`
moves rnsd's row to B at hops 3 (D, R2, R1, rnsd) under the B str within
1.6 s and a link over it activates; the whole run takes about 21 s of a
120 s budget.
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_paths_recipe_probe.rs`
follows the README recipe with two Rust clients on one rnsd: after
`drop_path_settled` a path request is forwarded upstream
(`RNS/Transport.py:3523-3530`) and answered with a fresh emission, while
a request right after a bare `drop_path` is answered from the dropped
entry (`:3459`) with the old emission second and the row is culled on the
next tick anyway, recorded and pinned when the window is hit. The support
file `crates/apps/reticulumd/tests/support/python_channel_events.rs` gains
`wait_for_out_link_closed`, the closed-event twin of
`wait_for_out_link_active` returning the close reason, unix-only like its
callers. The README `## Driving rnsd's path table` recipe paragraph names
both parts, `readme_patch_list.rs` pins those names in the README section
and the CHANGELOG, and the CHANGELOG path-calls and `drop_path_settled`
bullets carry the two parts in their pin clauses with a test-only Changed
bullet for the helper. `312ede0a` adds the part
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_roaming_recipe_budget_probe.rs`,
included from `python_channel_interop.rs`, which follows the README recipe
step by step on the roaming topology: the row's interface is looked up in
the stats by `name` and read offline before the drop, rnsd's own
`first_hop_timeout` (6.0004 s observed) plus 6 s per hop and the
maintenance job's slack bounds the failed link (closed with `Timeout` at
about 12.9 s against the 12.0004 s figure) and the link over B
(active in milliseconds against 24.0004 s), and a repeated `request_path`
after the recovery is answered from the B row and leaves it at hops 3; has
the recipe probe wait for the re-announce to be the row on file (its
`timestamp` past the re-filed row's) before pinning the replayed emission
second at or before it, with no slack, and take its clock second from
`announce_emitted_clock_secs`; has both live parts keep their rnsd in a
slot on the test's frame so a run that outlives its budget prints rnsd's
output before panicking; names the recipe probe's test, the budget probe
and the black-box timeout twin in the README recipe paragraph and the
CHANGELOG pin clauses; and extends the `readme_patch_list.rs` claims to
those names. `ad5c7e15` adds the part
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_roaming_restart.rs`,
included from `python_channel_interop.rs`, which shows that a restart of
rnsd does not clear the dead 1-hop row: with A down, rnsd is SIGTERMed and
its exit handler (`RNS/Transport.py:3977-3981`, `:3966`) writes the path
table to `storage/destination_table` (`:3788-3863`), keeping the entry
because its interface hash is still registered (`:3820-3830`, true of an
offline `TCPClientInterface`); rnsd respawned on the same directory and
ports restores the row by interface hash (`:404-441`, `:2987-2992`) while
A is still offline, the client, whose own table the instance drop flushed
(`RNS/Transport.py:3698`; the Rust twin is pinned by
`transport/tests_parts/two_transport_shared_instance_flush.rs`), reconnects
and its one explicit `request_path` is answered from the restored row, a
link over it closes with `Timeout`, a second request is answered from it
again, and `drop_path_settled` plus one `request_path` moves the row to
the 3-hop route over B with a link coming up; hoists the bring-up the
roaming and budget probe parts duplicated into the `roaming_topology`
fixture in `python_shared_instance_rpc_roaming.rs` the three parts share;
adds `terminate_child_gracefully` to
`crates/apps/reticulumd/tests/support/python_channel_process.rs` (SIGTERM
to the spawned child, a bounded reap, a clean exit asserted) and
`SharedInstanceRpcRnsd::stop_gracefully` on it; names the restart test in
the README recipe paragraph and the CHANGELOG path-calls,
`drop_path_settled` and test-only Changed bullets; extends the
`readme_patch_list.rs` claims to those names and to
`storage/destination_table`; and qualifies the budget claim in the README,
the CHANGELOG and this ledger to rnsd's `first_hop_timeout` plus 6 s per
hop and the maintenance job's slack. `cc69ed29` adds
`crates/apps/reticulumd/tests/python_channel_interop_parts/graceful_stop_probe.rs`,
included from `python_channel_interop.rs`, four fast parts pinning the
graceful stop without Python, tightens the restart part (the persisted
entry count asserted, the reasoned disconnect alone, the identity compared
without printing it) and the ledger wording. `02b2cfb9` makes the graceful
stop probe wait for the shell's trap instead of sleeping, checks the taken
guard directly, folds the restart part's connect count into its reconnect
wait, and extends the `readme_patch_list.rs` pins to this
ledger's qualified budget wording and the softened recipe claim.
`9b21a2c9` quotes the probe shell's temp paths and makes the graceful stop
report a child that had already exited instead of signalling its pid.
Six hygiene commits follow. `1867e6e4` hoists the announce waiter that
`python_shared_instance_announce_emitted.rs` carried into
`support/python_channel_events.rs` as `wait_for_announce_event`, shares the
take-A-down step of the roaming test, its budget probe and the restart test
as `roaming_take_a_down` and pins `hops_to == 3` after it, names the live
part's per-hop timeout and the bound a `false` drop returns within as
constants and drops its no-op `with_transport(false)`, adds the fifth
graceful stop part for a child that had already exited, has the rpc part's
harness read its `log` field and resume the stop helper's panic, and
puts the child's pid in the stop helper's messages in
`support/python_channel_process.rs`. `800fa3ee` is the wording pass that
records the observed drop window as about 160 to 220 ms in the README,
CHANGELOG and this narrative, names the cull tick and the live part's 5 s
poll ceiling in the CHANGELOG, and collapses the recipe paragraph's test
citations into one trailing sentence with the pins moved to match.
`5d7fd412` has the announce waiter report a lagged receiver before it goes
on waiting, restores the clean-exit status assert in the graceful stop
probe, and says the stdlib listener's non-bytes replies are caught by
decode or by assertion. `d6eee86a` pins the pid in the already-exited
message, corrects the restart part's channel-capacity arithmetic to the one
undrained window, and scopes the README recipe pin's two-upstream topology
to the roaming parts.
`8bc21180` points the budget probe's README pin clause at this recipe on the
same topology, binds the B stats entry for its assertion message, and names
the first-hop range in the transport-enabled live part's header.
`c3eaddcc` tightens the live part's false-drop bound to 1 s at both sites
and says what it is: one dial, a hang guard well under the call timeout, not
a proof that no poll ran.

Fork commits `8679349e`, `12239075`, `80e0cb4d`, `728464e5`, `b85267ae`
and `de64d639`: release 0.18.5. The first bumps the crate version to 0.18.5
at every manifest and consumer-snippet site (`Cargo.toml`,
`crates/libs/rns-transport/Cargo.toml`, `crates/apps/reticulumd/Cargo.toml`,
`crates/apps/rns-tools/Cargo.toml`, the snippet in
`crates/libs/rns-transport/README.md` and `docs/getting-started.md`) and in
`Cargo.lock` and `crates/libs/rns-transport/fuzz/Cargo.lock`, where the
fuzz lock changes only its version line since this release adds no
dependency, and retargets the two hand pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` to `0.18.5`; the
root `VERSION` file stays. The second adds the 0.18.5 paragraph to the
`## Patch list` of `crates/libs/rns-transport/README.md`, folding it into
the intro sentence and leaving the 0.18.4 block as a standalone paragraph
with its bullets unchanged; its six bullets are the rnsd path calls with
`PathRow`, `drop_path_settled` and `is_transient()`, the in-process path
interface, the link establishment timeout fix, the Python-in-the-loop
proofs beside the CPython stdlib listener and the black-box pins, the
test-only hygiene, and the consumer note (pin 0.18.5, nothing to opt into,
`drop_path_settled` then one `request_path` and never a path request right
after a bare `drop_path`, retries classified with `is_transient()`, a row
matched to its interface by `name`, `path_interface` and
`interface_events()` in process, and the shorter link establishment
timeout as the only observable behaviour change). The third promotes
`## Unreleased` to `## 0.18.5 - 2026-11-23` in the crate `CHANGELOG.md`,
prepending two bullets to its `### Changed` subsection: a version bullet
(the announce field, the patch-bump reasoning with no `### Breaking` as
every change is additive API a consumer need not opt into plus the
`### Fixed` timing correction, the `cargo semver-checks` result of 0
findings against `v0.18.4` with the gate that runs it,
`tools/scripts/semver-major-findings-check.sh coyote-rns-transport-v0.18.4 0`,
and the contract tests that pin the release) and a restated test-only
bullet for the release docs contract parts naming all fourteen, and
rewords the full-hash ledger pin bullet to the past tense; it retargets
the promotion-sensitive pins to the literal 0.18.5 label:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
expects the full-hash contract and the bullet-cite contract to cover
`0.18.5`, `0.18.4`, `0.18.3`, `0.18.2`, `0.18.1`, `0.18.0`, `0.17.0`,
`0.16.0` and `0.15.1` with no `Unreleased` label, and
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs`
gains a 0.18.5 twin
(`readme_patch_list_opens_with_the_0_18_5_block_and_keeps_the_0_18_4_paragraph`)
asserting that the 0.18.5 block opens the list, the 0.18.5, 0.18.4, 0.18.3
order and the 0.18.5 items, while the 0.18.4 test becomes
`readme_patch_list_keeps_the_0_18_4_block_above_the_0_18_3_paragraph` and
keeps its order and its needles through a shared const; it demotes
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_4_probe.rs`,
which keeps its date pin and slices its two ledger sections by heading but
no longer claims the first release heading, the ledger opening, the README
dependency snippet or the manifest version, its hand-pins test
(`release_0_18_4_publish_contract_hand_pins_read_the_release_version`)
going with them; and it adds
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_5_probe.rs`,
included from `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`,
which pins the heading date and its place as the first release heading,
the subsection set `### Added`, `### Changed`, `### Fixed` and nothing else
(so no `### Breaking`), the four `### Added` items as the rnsd path
calls, `drop_path_settled`, `RpcError::is_transient()` and
`Transport::path_interface`, the patch digit and semver sentence of the
version bullet, the `### Fixed` bullet's opener, the fourteen parts the
include-set bullet names, the README patch-list order and the 0.18.5
block's six bullets and consumer note with the recovery recipe, the
dependency snippet, the publish contract's two hand pins reading `0.18.5`,
and this ledger opening on this section with the release patch in the
legend and the probe's own row under `release 0.18.5`. The fourth folds
into `release_0_18_5_probe.rs` the usage pins that read the release
against the tree it describes: the README block, CHANGELOG section and
this section are ASCII with no plan or task id and no `## Unreleased`
stub beside them, and the test-hygiene claims the three
documents make hold in the tree (the four shared support files, the mock
peer's sequence and abort-on-drop, `path_row.rs` in place of
`path_table.rs`, the Windows gate on the vanished-server case, the harness
and support helpers under their documented names); it makes the probe's
patch-set test cite the release commits in both the legend sentence and
this header with contains-checks so later commits may sit beside them,
adds the past-tense twin for the full-hash ledger-pin bullet, adds the
`tests/support/stdlib_rpc_handshake.rs` hygiene needle to the README
0.18.5 opener test in `readme_patch_list.rs`, and names the `### Fixed`
opener and the two adopted pins in the crate `CHANGELOG.md` version
bullet. The fifth adds to `release_0_18_5_probe.rs` the pin that the
carried doc nits are ledgered under their own patches, `dfb85779` under
rnsd path rpc and path interface and `91c32571` under link establishment
timeout, in the legend sentences and the patch headers and not in this
header; binds the hygiene test's 400 ms ceiling needle to the `7edc5c91`
narrative by reading it between that hash and `1867e6e4`; names the two
no-`## Unreleased`-stub assertions in the probe's header inventory with
the stub-reopening commit as what retires them; and rewords the patch-set
test's doc comment now that the legend cites more than three release
commits. The sixth adopts two more usage pins into
`release_0_18_5_probe.rs`: every call, record, `#[non_exhaustive]`
attribute and backticked file the README 0.18.5 block names resolves in
the tree, and this section cites exactly the commits of the
`coyote-rns-transport-v0.18.4..HEAD` range, every one reachable from HEAD
and none already released, every commit touching more than the two
ledgers cited, and the release patch citing no ledger-only commit; it
cites `728464e5` in the probe's release-commits pin, replaces the plan-id
needle line with the `concat!` form the lint probes use, slices the
Windows-gate preamble from the preceding blank line instead of a byte
offset, has `patch_headers` in `readme_patch_list.rs` join a header
through the line that ends its label sentence so a label wrapped after the
colon reads whole, and renames two tests for their subjects. The ledger
commits that cite the six commits above are omitted from the patch headers
like every commit whose changes touch only this file.

## 0.18.4 (upstream 0.14.0)

Every file changed since the `0.18.3` release and the patch each change
belongs to. Patch ids: P1 is readme fork framing, P2 is rpc io error. The
`readme fork framing` patch is fork commits `edb4258e`, `a7688b50`,
`6e1a7457` and `b8a0c07d`. The `rpc io error` patch is fork commits
`8547983a`, `29cc16d6`, `f2813179`, `df674bea`, `6f19155e`, `c31add6e`,
`9a0eb46a` and `a58b664e`. The `Python-in-the-loop rpc io error interop`
patch carries no other id and is fork commits `94d41512`, `29cc16d6`,
`f2813179`, `df674bea` and `6f19155e`. The `release 0.18.4` patch carries
no other id and is fork commits `acae9a72`, `58e4d93d`, `c2630318`,
`e9ccadcd` and `76ca0d32`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | release 0.18.4 |
| `Cargo.toml` | release 0.18.4 |
| `README.md` | readme fork framing |
| `crates/apps/reticulumd/Cargo.toml` | release 0.18.4 |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release 0.18.4 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | readme fork framing, release 0.18.4 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release 0.18.4 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | release 0.18.4 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_3_probe.rs` | release 0.18.4 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_4_probe.rs` | release 0.18.4 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs` | rpc io error |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | Python-in-the-loop rpc io error interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc.rs` | rpc io error, Python-in-the-loop rpc io error interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_io.rs` | Python-in-the-loop rpc io error interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.18.4 |
| `crates/libs/rns-transport/CHANGELOG.md` | readme fork framing, rpc io error, Python-in-the-loop rpc io error interop, release 0.18.4 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.18.4 |
| `crates/libs/rns-transport/README.md` | readme fork framing, rpc io error, Python-in-the-loop rpc io error interop, release 0.18.4 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.18.4 |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc.rs` | rpc io error |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/framing.rs` | rpc io error |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/mock_server.rs` | rpc io error |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/mod.rs` | rpc io error |
| `crates/libs/rns-transport/tests/shared_instance_rpc_api.rs` | rpc io error |
| `crates/libs/rns-transport/tests/shared_instance_rpc_departed_server_python_probe.rs` | rpc io error |
| `crates/libs/rns-transport/tests/shared_instance_rpc_io_kind_probe.rs` | rpc io error, release 0.18.4 |
| `docs/fork/PATCHSET.md` | readme fork framing, rpc io error, Python-in-the-loop rpc io error interop, release 0.18.4 |
| `docs/getting-started.md` | release 0.18.4 |

Fork commits `edb4258e`, `a7688b50`, `6e1a7457` and `b8a0c07d`: P1, readme
fork framing. Docs only, no library change.
Upstream site: the repository `README.md`, which upstream writes as the
LXMF-rs workspace landing page, and the crate README
`crates/libs/rns-transport/README.md`, which upstream does not carry (the
fork added it with the rename). The crate README's `## What this is` now
opens with a one-line account of Coyote and its `.mesh` feature, then says
under `### Why the fork exists` what transport surface Coyote's mesh needs
that upstream does not expose and that the fork started as upstream `0.14.0`
plus the link-close patch, lists under `### What differs from upstream` the
fork-only surface by theme, each name checked absent from the upstream
`0.14.0` baseline, with a link to the section that documents it, and moves
the versioning policy, unchanged, under `### How it tracks upstream` with
pointers to upstream, the rebase recipe and the licence. The repository README
replaces upstream's title, badges and workspace intro, and folds the
fork-added `## Coyote fork` section that followed them, into the fork's title,
a release badge that reads the `coyote-rns-transport-v*` tags beside the crate
and docs badges, a licence badge that reads the dual
`EPL-2.0 OR GPL-2.0-or-later` licence, and pointers to the crate README's
`## What this is`, `## Consumer` and `## Patch list`, to
`docs/fork/PATCHSET.md` and to the crate `CHANGELOG.md`; it keeps upstream's
workspace documentation, headings unchanged, under an `## Upstream LXMF-rs`
heading whose attribution names the `## Main packages` row the fork updated.
The crate `CHANGELOG.md` reopens `## Unreleased` with a docs-only Changed
bullet, and `ledger_contract.rs` extends the full-hash ledger pin to the
reopened section.

Fork commits `8547983a`, `29cc16d6`, `f2813179`, `df674bea`, `6f19155e`,
`c31add6e`, `9a0eb46a` and `a58b664e`: P2, rpc io error.
Upstream site: the fork-added rnsd RPC client
`crates/libs/rns-transport/src/transport/shared_instance_rpc.rs` (O2 of
`## 0.18.3`) and its framing helper `shared_instance_rpc/framing.rs`;
upstream carries neither. `RpcError::Protocol(String)` covered both a
malformed frame and an io error after the connection was established, so a
caller that wanted to retry a dropped rnsd connection matched `reset` in
the message text, which breaks on wording, platform (Windows renders a
reset as "An existing connection was forcibly closed by the remote host")
and locale. `8547983a` adds the variant `RpcError::Io(#[source]
std::io::Error)` (`shared instance rpc io error after connect: {0}`) to the
`#[non_exhaustive]` enum, moves the three io sites in `framing.rs` (the
`write_all`, the `flush` and the `read_exact`, EOF as `UnexpectedEof`) onto
it, leaves every bytes-were-wrong site (`framing.rs` length checks,
`handshake.rs` token checks) on `Protocol`, leaves the failed `#FAILURE#`
write to a departed server on `Authentication` (`handshake.rs`), and adds
`RpcError::io_kind() -> Option<std::io::ErrorKind>` returning the kind
behind `Io` and `Connect` and `None` otherwise; the rustdoc names the
retryable kinds (`ConnectionReset`, `ConnectionAborted`, `BrokenPipe`,
`UnexpectedEof`) against rnsd's serial `rpc_loop` behind a `backlog=1`
listener (`RNS/Reticulum.py:1274-1334`, `:364`) and says `Connect` yields
`ConnectionRefused`, outside that set. The same commit adds `Script::Close`
to the mock peer `shared_instance_rpc/tests/mock_server.rs`, re-pins the
truncated frame in `shared_instance_rpc/tests/mod.rs` as
`truncated_frame_is_io_unexpected_eof` beside new pins for the closing
server, for garbage and oversized frames staying `Protocol` with no io
kind and for `io_kind()` over every variant, widens the black-box twin
`tests/shared_instance_rpc_api.rs` to eight variants with `Connect`
yielding `Some(ConnectionRefused)` and an accept-then-shutdown listener
yielding `Io`, and adds the `honest_rst` mode to the CPython fixture
`tests/shared_instance_rpc_departed_server_python_probe.rs`, a server that
answers both challenges, reads the request and resets with `SO_LINGER 0`
without replying, so the reply read is `Io` of kind `ConnectionReset` on
every round (the wrong-answer `fin` and `rst` modes stay `Authentication`).
`29cc16d6` documents the change: the crate README's variant sentence names
`Io` beside a bytes-only `Protocol`, a new paragraph says which kinds a
caller retries through `io_kind()` and why, that macOS resets an overflowed
dial before `connect()` completes so the kind can also arrive on
`Connect`, and that `ConnectionRefused` stays outside the retry set, and
the CHANGELOG `## Unreleased` opens with an Added bullet that says io
failures moved out of `Protocol`. `f2813179` widens the black-box twin
with the README's retry rule as a consumer writes it over every variant
and loopback servers that write garbage, stay silent, hang up mid-frame or
reset after a whole challenge, and brings the `Io` and `io_kind()` rustdoc
onto the README's account: a `Connect` is usually `ConnectionRefused`,
outside the retry set, while a `ConnectionReset` on `Connect` is the
overflowed dial some kernels reset before `connect()` returns, worth the
same retry as on `Io`; the CPython probe's header now names the `Io`
rustdoc as the carve-out's home, and the README and CHANGELOG pin clauses
name the new pins. `df674bea` pins the write side of `framing.rs`
deterministically (`send_frame` to a dropped duplex peer is `Io` of kind
`BrokenPipe`) and EOF at the reply stage (a 48-byte reply header then a
FIN, after the handshake and the request went through), folds the two
EOF assertions into one helper, renames the in-crate `io_kind()` pin after
its black-box twin, drops the oversized-header pin the garbage-and-oversized
pin subsumes, makes the mid-frame black-box pin assert the `Io` variant,
marks `io_kind()` `#[must_use]`, says in the `Io` rustdoc that a
non-retryable kind is surfaced rather than retried, hoists the CPython
fixture's `SO_LINGER 0` close into one `reset(conn)`, and adds
`tests/shared_instance_rpc_io_kind_probe.rs`, the README's promise held from
outside the crate: a valid challenge then a FIN is `Io` and never
`Authentication`, an honest handshake then a FIN instead of a reply is
`Io` of kind `UnexpectedEof`, the unix-socket close-at-once twin, a unix
path nobody listens on as `Connect` of kind `NotFound`, and a `backlog=1`
listener under four dials yielding only `Timeout` or a retryable kind.
`6f19155e` makes the `io_kind()` rustdoc name the four retryable kinds
itself and tell `Connect(ConnectionRefused)` apart from them, pinned by a
release-docs needle in `fork_release_docs_contract_parts/request_layer_api_docs.rs`
over the rustdoc, the README section and the CHANGELOG bullet; says at every
`backlog=1` citation that the `Listener` at `RNS/Reticulum.py:364` keeps the
stdlib default of `Listener.__init__` rather than passing one; adds that the
library never retries and a caller bounds its attempts with a short backoff;
names the handshake token in `Protocol`'s wrong-bytes list; gates the
backlog overflow pin off Windows, where Winsock answers a SYN past the
backlog with a RST read as `ConnectionRefused`, and says in the README that
a Windows caller may fold that kind into its retry set after its own poll;
and gives the io kind probe its remaining departed servers: oversized, wide,
negative and empty headers as `Protocol` with no io kind, an accept-then-RST
before any byte as `Io`, and a stale unix socket file as
`Connect(ConnectionRefused)`. `c31add6e` is rustdoc and test prose: the
identity-file rustdoc says `Io` is for failures after the dial and `Connect`
for the dial itself, a local file fitting neither, instead of claiming the
enum has no io variant; `Connect`'s rustdoc names `ConnectionReset` as the
overflowed dial read through `io_kind()`; `io_kind()` carries the Windows
`ConnectionRefused` clause and names `Timeout` as the kindless retry; the
CPython `honest_rst` pin states its Windows exclusion (POSIX `struct linger`
layout) and the README and CHANGELOG cite it as off Windows; the release-docs
needle reads the one CHANGELOG bullet that introduces `RpcError::Io`.
`9a0eb46a` adopts five more probes in
`tests/shared_instance_rpc_io_kind_probe.rs`, written against the contract
alone, for the stage boundaries a retrying caller must not confuse: a
header left half-written and then silence is `Timeout` (the read is pending,
not ended, so the budget decides), a verdict other than `#WELCOME#` after a
correct answer is `Authentication` (CPython's `answer_challenge` parity), an
oversized reply header after an honest handshake is `Protocol`, a
well-framed reply that is not the stats shape is `Decode`, none with an io
kind, and an honest handshake then a reset instead of a reply is `Io` of a
retryable kind, the Rust twin of the CPython `honest_rst` pin; the three
honest-handshake pins and the FIN pin before them serve it through one
`serve_honest_handshake` helper. `a58b664e` makes the accept-then-RST pin
there and the reset-after-a-whole-challenge pin in
`tests/shared_instance_rpc_api.rs` admit `Io` or `Connect` with a retryable
`io_kind()`, as the backlog overflow pin already does: on macOS a
`SO_LINGER 0` drop in the same reactor tick as the accept can be read before
the dial's `connect()` returns and surfaces as `Connect` of kind
`ConnectionReset`; both are renamed to say so
(`accept_then_reset_before_any_byte_is_a_retryable_kind_on_either_variant`,
`server_that_resets_after_a_whole_challenge_is_a_retryable_kind_on_either_variant`)
and the CHANGELOG and README clauses that name them follow. The same commit
marks `assert_running` on the hil rnsd fixture in
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc.rs`
`#[cfg(unix)]` like its only callers, says in the `Script::Close` doc of
`shared_instance_rpc/tests/mock_server.rs` why the script does not drain
(the client never writes before its first read), and gives the
wrong-then-reset CPython pin in
`tests/shared_instance_rpc_departed_server_python_probe.rs` the POSIX
`struct linger` layout clause its `honest_rst` sibling has.

Fork commits `94d41512`, `29cc16d6`, `f2813179`, `df674bea` and `6f19155e`:
Python-in-the-loop rpc io error interop. `94d41512` rehomes the hil poll in
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc.rs`
from the `reset` text match on `Protocol` onto `io_kind()` over the
retryable kinds, keeping its `Connect` arm for the listener rnsd binds only
after `Transport.start`, and adds the part
`python_channel_interop_parts/python_shared_instance_rpc_io.rs`, included
from `python_channel_interop.rs`: after the first reply from a live Python
rnsd (RNS 1.5.2) it runs eight rounds of three concurrent `interface_stats`
dials and requires every round to be answered at least once and every
failure to be `Timeout` or a retryable kind, on `Io` or on `Connect`
(macOS resets the overflowed dial before `connect()` completes), never
`Protocol`, `Connect` with `ConnectionRefused` or `Authentication`; on this
host every round lost exactly one dial to a `ConnectionReset`, split
between `Io` and `Connect`. `29cc16d6` names the part in the README's pin
clause and the CHANGELOG bullet. `f2813179` places the `Io` boundary in the
part's header at `connect()` returning, where the library draws it.
`df674bea` moves the retry set into one `shared_instance_rpc_retryable`
helper the poll and the part's classifier share, checks every reply of a
round, and names rnsd's exit status before a panic on a dead fixture.
`6f19155e` makes the part unix-only (Windows reads an overflowed dial as
`ConnectionRefused`) and corrects its `backlog=1` citation to the stdlib
default the `Listener` keeps.

Fork commits `acae9a72`, `58e4d93d`, `c2630318`, `e9ccadcd` and `76ca0d32`:
release 0.18.4. The first bumps the crate version to 0.18.4 at every
manifest and consumer-snippet site (`Cargo.toml`,
`crates/libs/rns-transport/Cargo.toml`, `crates/apps/reticulumd/Cargo.toml`,
`crates/apps/rns-tools/Cargo.toml`, the snippet in
`crates/libs/rns-transport/README.md` and `docs/getting-started.md`) and in
`Cargo.lock` and `crates/libs/rns-transport/fuzz/Cargo.lock`, where the
fuzz lock changes only its version line since this release adds no
dependency, and retargets the two hand pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` to `0.18.4`; the
root `VERSION` file stays. The second adds the 0.18.4 paragraph to the
`## Patch list` of `crates/libs/rns-transport/README.md`, folding it into
the intro sentence and leaving the 0.18.3 block as a standalone paragraph
with its bullets unchanged; its four bullets are the rpc io error with the
`io_kind()` retry contract and the macOS reading of a same-tick reset as
`Connect`, the README fork framing, the Python-in-the-loop proof against a
live rnsd beside the CPython and black-box pins, and the consumer note (pin
0.18.4, nothing to opt into, `io_kind()` over both `Io` and `Connect` in
place of a text match on `Protocol`, a `Connect` arm for
`ConnectionRefused`, bounded attempts with a short backoff, and an io
failure after connect surfacing as `Io` instead of `Protocol` as the only
observable change for an existing matcher). The third promotes
`## Unreleased` to `## 0.18.4 - 2026-11-20` in the crate `CHANGELOG.md`,
prepending two bullets to its `### Changed` subsection: a version bullet
(the announce field, the patch-bump reasoning with no `### Breaking` as
every change is additive API a consumer need not opt into, the `Io` instead
of `Protocol` sentence, the `cargo semver-checks` result of 0 findings
against `v0.18.3` with the gate that runs it,
`tools/scripts/semver-major-findings-check.sh coyote-rns-transport-v0.18.3 0`,
and the contract tests that pin the release) and a restated test-only
bullet for the release docs contract parts naming all thirteen; it
retargets the promotion-sensitive pins to the literal 0.18.4 label:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
expects the full-hash contract and the bullet-cite contract to cover
`0.18.4`, `0.18.3`, `0.18.2`, `0.18.1`, `0.18.0`, `0.17.0`, `0.16.0` and
`0.15.1` with no `Unreleased` label, and
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs`
gains a 0.18.4 twin
(`readme_patch_list_opens_with_the_0_18_4_block_and_keeps_the_0_18_3_paragraph`)
asserting that the 0.18.4 block opens the list, the 0.18.4, 0.18.3, 0.18.2
order and the 0.18.4 items, while the 0.18.3 test becomes
`readme_patch_list_keeps_the_0_18_3_block_above_the_0_18_2_paragraph` and
keeps its order and its needles through a shared const; it demotes
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_3_probe.rs`,
which keeps its date pin and slices its ledger section by heading but no
longer claims the first release heading, the ledger opening, the README
dependency snippet or the manifest version, its hand-pins test going with
them; and it adds
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_4_probe.rs`,
included from `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`,
which pins the heading date and its place as the first release heading,
the subsection set `### Added`, `### Changed` and nothing else (so no
`### Breaking` and no `### Fixed`), the one `### Added` item as
`RpcError::Io` with its `io_kind()` accessor, the patch digit and semver
sentence of the version bullet, the thirteen parts the include-set bullet
names, the README patch-list order and the 0.18.4 block's four bullets and
consumer note with the retry rule, the dependency snippet, the publish
contract's two hand pins reading `0.18.4`, and this ledger opening on this
section with the release patch in the legend, the two adopted probe commits
in the `rpc io error` legend and the probe's own row under
`release 0.18.4`. The fourth folds into `release_0_18_4_probe.rs` the
usage pins that read the release against the tree it describes: the
stage-boundary clauses of the `### Added` bullet and the README rpc section
match the tests `tests/shared_instance_rpc_io_kind_probe.rs` carries, the
reset pins are kind-based on either variant in the tests and both
documents, the test-hygiene claims this section makes about `a58b664e`
hold in the tree, and this section cites the two adopted test commits
under `rpc io error` with every file they touched rowed there, the hil
fixture under both patches; it demotes the 0.18.3 probe's doc wording to
the pins that file still owns and renames its ledger test
`release_0_18_3_patchset_cites_the_release_patch_and_the_adopted_probe`;
and in the io kind probe it extracts `hold_until_client_leaves` for the
four servers that hold the socket after writing, makes
`serve_honest_handshake` return unit since no caller read the request it
returned, and corrects the reset pin's rationale (a `SO_LINGER 0` close
emits a bare RST with no FIN, and `UnexpectedEof` is admitted because a
kernel may report the reset to a read already in flight as end-of-stream).
The fifth pins in `release_0_18_4_probe.rs` the first four commits above in
both this section's legend sentence and this paragraph's header, as
`contains` checks so later ledger commits may be cited beside them; reads
the io kind probe's row under both `rpc io error` and `release 0.18.4`,
since the fourth commit edited that file; and adds the version bullet's
usage-pins needles and a past-tense pin over the README fork framing
bullet's ledger sentence.
The ledger commits that cite the five commits above are omitted from the
patch headers like every commit whose changes touch only this file and the
crate `CHANGELOG.md`.

## 0.18.3 (upstream 0.14.0)

Every file changed since the `0.18.2` release and the patch each change
belongs to. Patch ids: O1 is auto peer count, O2 is rnsd rpc client, O3 is
announce emitted. The `auto peer count` patch is fork commits `bc5a7e6c`,
`457f50f1`, `5d8832e1`, `5d231b18`, `6c1b4008`, `33fc1137`, `ddf20ed9`,
`34dda674`, `20077b93`, `72a2685a`, `c1c51fe2`, `4ff8b5ea`, `5b08f985`,
`48b58e6a`, `430007e4`, `d891381b`, `1f895be2`, `8c203fa6`, `e6924ccf`,
`e8d406b8` and `5fb81662`. The `rnsd rpc client` patch is fork commits
`e5fed58f`, `2b2d59c1`, `48ea789e`, `eb520fad`, `d3267e30`, `1cd75940`,
`70d36e15`, `48b58e6a`, `276ff531`, `430007e4`, `b73b592b`, `8c203fa6`,
`e6924ccf` and `e2504f94`. The `Python-in-the-loop rnsd rpc interop` patch
carries no other id and is fork commits `8870d19f`, `0efdadfa`, `238abaa3`,
`839769d2`, `8a07c374`, `48b58e6a`, `276ff531`, `430007e4`, `18ec48d6`,
`a2484437`, `1f895be2` and `8c203fa6`. The `announce emitted` patch is fork
commits `02cc9498`, `21e11504`, `10f5e695`, `30994a51`, `7ea62b00`,
`79cee904`, `6236b9e1` and `92fe44fd`. The `Python-in-the-loop announce
emitted interop` patch carries no other id and is fork commits `30249310`
and `10f5e695`. The `release 0.18.3` patch carries no other id and is fork
commits `a2a548a7`, `27d866af`, `af9d5694`, `9c3cada9`, `844b8c7e`,
`92fe44fd` and `384d685e`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | rnsd rpc client, release 0.18.3 |
| `Cargo.toml` | rnsd rpc client, release 0.18.3 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.18.3 |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_parts/module_core.rs` | auto peer count |
| `crates/apps/reticulumd/tests/auto_peers_daemon_status_probe.rs` | auto peer count |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | auto peer count, release 0.18.3 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/hil_core_case_names_probe.rs` | auto peer count |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | auto peer count, release 0.18.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release 0.18.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/crate_readme_sections.rs` | rnsd rpc client |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | auto peer count, rnsd rpc client, Python-in-the-loop rnsd rpc interop, announce emitted, release 0.18.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_1_probe.rs` | release 0.18.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_2_probe.rs` | release 0.18.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_3_probe.rs` | release 0.18.3 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs` | announce emitted |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | Python-in-the-loop rnsd rpc interop, Python-in-the-loop announce emitted interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_announce_emitted.rs` | Python-in-the-loop announce emitted interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs` | Python-in-the-loop rnsd rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc.rs` | Python-in-the-loop rnsd rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_probe.rs` | Python-in-the-loop rnsd rpc interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_stdlib_listener_rpc_probe.rs` | Python-in-the-loop rnsd rpc interop |
| `crates/apps/reticulumd/tests/support/python_channel_process.rs` | Python-in-the-loop rnsd rpc interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.18.3 |
| `crates/apps/rns-tools/src/bin/shared/rnstatus.rs` | auto peer count |
| `crates/apps/rns-tools/tests/rnstatus_cli.rs` | auto peer count |
| `crates/apps/rns-tools/tests/rnstatus_peers_cli.rs` | auto peer count |
| `crates/libs/rns-transport/CHANGELOG.md` | auto peer count, rnsd rpc client, Python-in-the-loop rnsd rpc interop, announce emitted, Python-in-the-loop announce emitted interop, release 0.18.3 |
| `crates/libs/rns-transport/Cargo.toml` | rnsd rpc client, release 0.18.3 |
| `crates/libs/rns-transport/README.md` | auto peer count, rnsd rpc client, Python-in-the-loop rnsd rpc interop, announce emitted, Python-in-the-loop announce emitted interop, release 0.18.3 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.18.3 |
| `crates/libs/rns-transport/src/iface/auto_parts/autodiscoverystate.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_parts/multicastaddresstype.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/autoruntimeplan.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/autoruntimeplan_sections/discovery_helpers.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/autoruntimeplan_sections/peer_counter_wiring.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/autoruntimeplan_sections/runtime_json.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/module_prelude.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/plan_builder.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/auto_peer_count_pins.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/auto_peer_count_probe.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/core_tests.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface/local.rs` | rnsd rpc client |
| `crates/libs/rns-transport/src/iface_parts/interfacemanager.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface_parts/interfacemanager_events.rs` | auto peer count |
| `crates/libs/rns-transport/src/iface_parts/txmessagetype.rs` | auto peer count |
| `crates/libs/rns-transport/src/transport/announce.rs` | announce emitted |
| `crates/libs/rns-transport/src/transport/core_parts/interface_events.rs` | auto peer count |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs` | announce emitted |
| `crates/libs/rns-transport/src/transport/mod.rs` | rnsd rpc client, announce emitted |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc.rs` | rnsd rpc client |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/decode.rs` | rnsd rpc client |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/framing.rs` | rnsd rpc client |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/handshake.rs` | rnsd rpc client |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/mock_server.rs` | rnsd rpc client |
| `crates/libs/rns-transport/src/transport/shared_instance_rpc/tests/mod.rs` | rnsd rpc client |
| `crates/libs/rns-transport/src/transport/tests.rs` | announce emitted |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_announce_emitted.rs` | announce emitted |
| `crates/libs/rns-transport/tests/announce_emitted_api.rs` | announce emitted |
| `crates/libs/rns-transport/tests/announce_emitted_probe.rs` | announce emitted |
| `crates/libs/rns-transport/tests/auto_status_handle_peers_json_probe.rs` | auto peer count |
| `crates/libs/rns-transport/tests/interface_peer_count_api.rs` | auto peer count |
| `crates/libs/rns-transport/tests/interface_peer_count_probe.rs` | auto peer count |
| `crates/libs/rns-transport/tests/shared_instance_rpc_api.rs` | rnsd rpc client |
| `crates/libs/rns-transport/tests/shared_instance_rpc_departed_server.rs` | rnsd rpc client |
| `crates/libs/rns-transport/tests/shared_instance_rpc_departed_server_python_probe.rs` | rnsd rpc client |
| `crates/libs/rns-transport/tests/support/loopback_auto_plan.rs` | auto peer count |
| `docs/fork/PATCHSET.md` | auto peer count, rnsd rpc client, Python-in-the-loop rnsd rpc interop, announce emitted, Python-in-the-loop announce emitted interop, release 0.18.3 |
| `docs/getting-started.md` | release 0.18.3 |
| `tests/hil/cases/core.toml` | auto peer count |

Fork commits `bc5a7e6c`, `457f50f1`, `5d8832e1`, `5d231b18`, `6c1b4008`,
`33fc1137`, `ddf20ed9`, `34dda674`, `20077b93`, `72a2685a`, `c1c51fe2`,
`4ff8b5ea`, `5b08f985`, `48b58e6a`, `430007e4`, `d891381b`, `1f895be2`,
`8c203fa6`, `e6924ccf`, `e8d406b8` and `5fb81662`:
O1, auto peer count.
Upstream site: `InterfaceManager::register_virtual_iface` in
`crates/libs/rns-transport/src/iface_parts/interfacemanager.rs` and the
private `LocalInterface` record in
`crates/libs/rns-transport/src/iface_parts/txmessagetype.rs`, which carried
an online flag and a connected-streams counter per interface but nothing
about discovery peers; `AutoPeerTable` in
`crates/libs/rns-transport/src/iface/auto_parts/multicastaddresstype.rs`,
which held the peers as a map readable only through the discovery state;
`AutoRuntimeStatusHandle::from_startup_plan` in
`crates/libs/rns-transport/src/iface/auto_runtime_parts/plan_builder.rs`;
and the spawn in
`crates/libs/rns-transport/src/iface/auto_runtime_parts/autoruntimeplan_sections/runtime_json.rs`,
which built the discovery state and wrapped it in a mutex the runtime
tasks alone could reach. Python reports the AutoInterface peer count as
`len(interface.peers)` (`RNS/Reticulum.py:1501-1503`, over the dict at
`RNS/Interfaces/AutoInterface.py:126`) and rnstatus prints it
(`RNS/Utilities/rnstatus.py:555-556`); the fork had no way to read it
outside the runtime. `bc5a7e6c` gives `AutoPeerTable` an
`Arc<AtomicU64>` kept equal to its length, stored with `Release` after
every `observe_peer` insert, `expire_stale` and `remove_by_ifname`, with
`peer_counter` and `set_peer_counter` forwarded by `AutoDiscoveryState`;
adds an optional peer counter to `LocalInterface`, which
`InterfaceManager::set_peer_counter` (pub) installs on a host and the
virtual children already registered on it, `register_virtual_iface`
copies to later children, and `InterfaceManager::peer_count` and
`Transport::interface_peer_count` read, `None` when no record carries the
address or the record carries no counter (every interface kind other than
an AutoInterface host and its virtual children, the shared instance's
interface and a channel built with `InterfaceChannel::new`); mints the
counter in
`AutoRuntimeStatusHandle::from_startup_plan` beside the inner mutex so
every clone shares it, with `peer_counter` and `peer_count` accessors; and
has the spawn adopt the handle's counter into the discovery state before
wrapping it and install it on the bridge's host channel under one manager
lock, in `peer_counter_wiring.rs`. The discovery helpers
(`discovery_state`, `process_discovery_datagram`,
`process_peer_data_datagram`) move from `runtime_json.rs` to
`discovery_helpers.rs` so the spawn module stays under the module-size
budget, and their `dead_code` allowances are dropped. The change is
additive, so cargo semver-checks reports nothing. The same commit adds
`tests_sections/auto_peer_count_pins.rs`, included from
`auto_runtime_parts/tests.rs`: the host channel reads `Some(0)` once the
counter is installed, `Some(1)` after an admitted discovery datagram and
`Some(0)` again after the peer expires, a virtual child registered after
the install reads the same, an uncounted channel reads `None`, a status
handle whose counter the state adopts reads the same length, and a
spawned loopback runtime publishes an admitted peer through its handle;
and `tests/interface_peer_count_api.rs`, which reads `None` for a plain
TCP client before and after the listener accepts, for the shared
instance's interface and for a channel built with `InterfaceChannel::new`,
`Some(n)` once the public setter installs a counter, both an earlier and a
later virtual child sharing the host's count through the transport, and
`None` for every address once the transport stops. `457f50f1` reopens the
crate CHANGELOG with an `## Unreleased` section whose Added bullet
documents `Transport::interface_peer_count` and the counter plumbing
behind it, and extends the full-hash ledger pin in `ledger_contract.rs`
to this reopened section beside the released ones. `5d8832e1` adds a
second spawned loopback pin to `auto_peer_count_pins.rs` that passes a
transport runtime, so the spawn's install on the bridge's host record is
itself proven (`Some(0)` after the spawn, `Some(1)` with the handle once a
peer is admitted, the same through the bridge's virtual child, still
`Some(1)` after stop), plus two table-level pins across `remove_by_ifname`
and a counter swap; it makes `set_peer_counter` return `false` before
touching any record when the host is missing, narrows the handle's
`peer_counter` to the crate, and tightens the docs and CHANGELOG wording.
`5d231b18` adds a `"peers"` key, always present and equal to `peer_count`,
beside `last_peer_job` in `AutoRuntimeStatusHandle::to_json` in
`plan_builder.rs`, which reticulumd's status refresher already copies into
`_runtime.auto.carrier_runtime` of `daemon_status_ex` and which rnstatus-rs
(`crates/apps/rns-tools/src/bin/shared/rnstatus.rs`) prints as `peers=N`
on the auto line through its existing optional-u64 helper; it pins the key
riding through the refresh in `bootstrap_parts/module_core.rs`, documents
last-value retention after stop on `Transport::interface_peer_count`,
`InterfaceManager::peer_count` and `AutoRuntimeStatusHandle::peer_count`,
and extends the post-stop pin in `auto_peer_count_pins.rs` so that after
`runtime.stop()` the host record is asserted to survive in the manager's
`interface_hashes` and the counter to hold its last value (the manager
`Some(1)`, the handle `1`); the pruned record's `None` through
`stop_interface` is pinned separately in
`tests/interface_peer_count_probe.rs`. `6c1b4008` adopts nine probes, six
in `tests/interface_peer_count_probe.rs` (a public discovery state driving
a host count through add, refresh and expiry, a
clone sharing the counter, two hosts kept separate, a later install
replacing host and children, a stopped child keeping the host count while
a stopped host reads `None`, an install aimed at a child touching only that
child) and three in `tests_sections/auto_peer_count_probe.rs` (a spawn
without a handle installing the state's counter on the bridge host, a
spawned runtime alone reading zero across an announce interval, and an
ignored slow expiry test). `33fc1137` adds the README shared-instance
paragraph and divergence-register bullet for the count, extends the
CHANGELOG Added bullet with the key, the `false` path, the spawn adoption
and the stop behaviour, and pins both in `readme_patch_list.rs`. `ddf20ed9`
adopts two consumer probes, `tests/auto_status_handle_peers_json_probe.rs`
(the `"peers"` key read from outside the crate as u64: `0` on a fresh
handle, `1` together with `Transport::interface_peer_count` once a loopback
peer is admitted, a clone agreeing, still `1` after stop while the transport
reads `Some(1)` until `stop_interface` prunes the host, then `None` with
the handle still `1`) and the rns-tools `rnstatus_peers_cli` test
(`peers=0` printed when the key is present with zero, no `peers=` token
when the key is absent, `peers=7` in the slot after `replaced=`), pins the
changelog's spawn-adoption claim in `readme_patch_list.rs`, and tightens
the pin comments, rustdoc wrapping, README qualifier and CHANGELOG cite.
`34dda674` corrects the `interface_peer_count` rustdoc to name the prune
paths it found (`AutoDiscoveryRuntime::stop` never binds the host record's
stop token, so `stop_interface`, `stop` and `detach_shared_instance` cancel
it and a send finding the stopped runtime's tx queue closed drops the
record; "no timer does") and pins the surviving record with a post-stop
`cleanup()` pass in `auto_peer_count_pins.rs`, re-partitions the README
and CHANGELOG `None` cases to match, adds the never-null `"peers"` clause
to the divergence register, gates the probe's unix-only imports with
`cfg(unix)` and asserts `peers` rides through the rnstatus `--json`
passthrough.
`20077b93` drops `detach_shared_instance` from that list: the shared
instance's interface is a TCP or unix client, never an AutoInterface host,
so detaching it cannot reach the host record. `72a2685a` corrects the
timer claim: the announce-retransmit job's `release_queued_announces` also
calls `cleanup_closed_tx_queues` when a released announce meets a closed
queue, and that pass retains on `!tx_send.is_closed()`, so any send or
queued-announce release that observes one closed queue drops every
closed-queue record at once; the rustdoc now names `Transport::stop`
explicitly and says no pass drops the record merely because the runtime
stopped. It pins the prune with a post-cleanup broadcast send in
`auto_peer_count_pins.rs` that reads `None` for the host while the handle
keeps `1`, adopts three `rnstatus_peers_cli` edge probes (a null `peers`
treated like an absent key, a non-u64 value omitted, `u64::MAX` printed
in full) into the CHANGELOG enumeration and re-wraps one over-long
README line. `c1c51fe2` reads the `RNS/Reticulum.py:1501-1503` cite
exactly in the README divergence register and the null-`peers` test doc:
Python emits `peers` only for an interface carrying a `peers` attribute
and writes `None` only when that attribute is itself `None`, which no RNS
1.5.2 interface does; it rewords `InterfaceManager::peer_count` to the
record carrying `address`, asserts the host's absence and the child's
`None` after the closed-queue prune, moves the rnstatus unit fixture's
auto `peers` to 4 so the UDP `peers=2` assertion stays discriminating,
and adds the closed-queue clause to the CHANGELOG pin enumeration.
`4ff8b5ea` hoists the three copies of the loopback AutoInterface plan
builder into one in-crate `loopback_runtime_plan` in
`tests_sections/core_tests.rs`, shared by the restart test and the peer
count pins, and one black-box `tests/support/loopback_auto_plan.rs`
included by `tests/auto_status_handle_peers_json_probe.rs`, and binds
every host `InterfaceChannel` the peer count tests mint for the test's
lifetime, so the manager's closed-queue cleanup cannot prune the record
mid-test. `5b08f985` adopts `tests/auto_peers_daemon_status_probe.rs`: a
real reticulumd booted with one `type = "auto"` interface answers
`daemon_status_ex` with the `"peers"` key under
`interfaces[].settings._runtime.auto.carrier_runtime`, present and `0`,
steady across a refresh tick. `48b58e6a` makes the README and CHANGELOG
pin lists in `readme_patch_list.rs` share one claim set, splits the
register assertion at the `Not divergences:` marker so the peer count is
checked below it, cites `RNS/Interfaces/WeaveInterface.py:867` beside
`AutoInterface.py:126` as the other interface with a `peers` attribute in
the README register and the `rnstatus_peers_cli` test doc, names
`Transport::stop` as the prune in the CHANGELOG's api pin clause, and
trims the `interface_peer_count` rustdoc's prune mechanics to the
observable rule. `430007e4` has the `ProbeDaemon` of
`auto_peers_daemon_status_probe.rs` drop its daemon before its storage
directory and print the record from its steady-state assertion, names the
probe in the README and CHANGELOG pin lists and the `readme_patch_list.rs`
claim set, and moves the `loopback_auto_plan` contract from the module doc
onto the function. `d891381b` gives the slow
`spawned_runtime_counts_down_when_the_admitted_peer_times_out` pin a
runner: the `auto-peer-count-timeout` case of `tests/hil/cases/core.toml`
(suite `core`, virtual profile, pr, nightly and release levels) runs it
with `--ignored`, as the hil `python-channel-interop` case runs the
Python-checkout ignores. `1f895be2` has the daemon status probe reserve a
discovery port below `u16::MAX`, since the daemon derives the unicast
discovery port one above it. `8c203fa6` has the peer count probe header
name `core_tests.rs` as the home of `loopback_runtime_plan`, and runs the
register checks of `readme_patch_list.rs` on whitespace-squashed halves
like its sibling claims. `e6924ccf` has the probe's reservation loop also
reject a discovery port one below the data port, since the daemon binds
the derived unicast discovery port reusably and the data port plainly.
`e8d406b8` has the slow test's ignore reason name its runner, `slow
(about 30 s): run by the hil core case auto-peer-count-timeout`, with the
matrix file and levels in its doc comment. `5fb81662` adds
`fork_publish_contract_parts/hil_core_case_names_probe.rs`, included from
`fork_publish_contract.rs`: every `core.toml` case running `cargo test -p
coyote-rns-transport --lib <name>` must name a `fn` defined under the
crate's sources (`cargo test` exits 0 on a filter that matches nothing),
and a case that runs an ignored test must be named by that test's ignore
reason.

Fork commits `e5fed58f`, `2b2d59c1`, `48ea789e`, `eb520fad`, `d3267e30`,
`1cd75940`, `70d36e15`, `48b58e6a`, `276ff531`, `430007e4`, `b73b592b`,
`8c203fa6`, `e6924ccf` and `e2504f94`:
O2, rnsd rpc client.
Upstream site: the shared-instance client module
`crates/libs/rns-transport/src/transport/shared_instance.rs`, beside which
the new `transport::shared_instance_rpc` module (public, declared in
`crates/libs/rns-transport/src/transport/mod.rs`) is placed, and
`LocalUnixEndpoint::tokio_path` in
`crates/libs/rns-transport/src/iface/local.rs`, private until now and
widened to `pub(crate)` so the RPC client can dial the abstract socket the
way the unix interface client does. A Python shared instance opens a
`multiprocessing.connection.Listener` beside its interface socket
(`RNS/Reticulum.py:363-367`) and serves rnstatus's `interface_stats` query
from `rpc_loop` (`RNS/Reticulum.py:1274-1334`, the client side at
`:1397-1402`); the fork had no way to read a running rnsd's interface
table, peer counts included (`RNS/Reticulum.py:1501-1503`), from Rust.
`e5fed58f` adds `shared_instance_rpc.rs` with `RpcEndpoint` (`Tcp`, and
`Unix` on unix targets; `default_tcp()` is `127.0.0.1:37429` and
`for_instance(name)` is the abstract socket `rns/{name}/rpc` on Linux and
Android, `default_tcp()` elsewhere, mirroring `use_af_unix` at
`RNS/Reticulum.py:353-358` and `:725-727`), `RpcKey` (`from_hex` for a
configured `rpc_key`, `RNS/Reticulum.py:499-505`;
`from_transport_identity_file` for the default SHA-256 of the 64-byte
private key, `:360-361`; a redacting `Debug`), the seven-variant
`RpcError`, `InterfaceStats` and `InterfaceStat` with typed fields and the
raw msgpack beside them, and `interface_stats(endpoint, key, timeout)`,
one fresh connection under one budget. The private submodules carry the
stdlib wire protocol: `framing.rs` reads and writes the signed 32-bit,
optionally 64-bit, length-prefixed frame of `connection.py:427-458` with
the length checked against a cap before allocation; `handshake.rs` runs
the client half of the mutual HMAC exchange (`connection.py:557-559`,
`:917-1006`), answering the server's challenge in the modern `{digest}`
form or the legacy raw HMAC-MD5 form and delivering its own in the same
form, over a `Digest` table of the stdlib's five allowed digests (hence
the two new workspace dependencies `md-5` and `sha3`); `decode.rs` maps
the reply dict (`RNS/Reticulum.py:1405-1628`) onto the structs, with
`peers` and `clients` reading `None` for an absent or nil key. The change
is additive, so cargo semver-checks reports nothing. The same commit adds
the in-crate tests under `shared_instance_rpc/tests/` (a TCP-loopback mock
server speaking the server half of the handshake, parameterised on the
modern and legacy forms, with the client's frames recorded; the
wrong-key, bad-answer, unsupported-digest, truncated, oversized, silent
and short-challenge failures; the key derivations; the decode shape
rules), the black-box `tests/shared_instance_rpc_api.rs` (the public
surface, the `Send` future, the closed-port `Connect` and the README
recipe verbatim), the README section `## Reading rnsd's interface
statistics` with its divergence-register bullet, and the new API test's
entry in the README snippet pin list of `crate_readme_sections.rs`.
`2b2d59c1` adds a known-answer test to `shared_instance_rpc/tests/mod.rs`
that pins the `Digest` table's MACs and prefixes, modern and legacy, to
vectors produced by CPython's `_create_response` (`connection.py:917-942`),
so the Python side of the exchange is asserted independently of our own
server fixture.
`48ea789e` gives the mock server a unix listener and pins the `Unix`
connect arm over a filesystem socket and, on Linux and Android, the
abstract name; pins the wide (`-1`) and negative frame headers, a
non-challenge first frame, a prefix-less challenge body and an undecodable
reply; pins the digest lock (a correct MAC under a digest other than the
one challenged is refused); escapes the server's digest name in
`UnsupportedDigest`; moves the authentication-failure warn from
`handshake.rs` to the caller, where it names the endpoint and never the
key; and adds the README prose pin for the section to `readme_patch_list.rs`,
beside the peer-count pin, with the `from_hex` and recipe wording tightened.
`eb520fad` pins `RpcEndpoint`'s `non_exhaustive` with a wildcard-arm match
in the API test, replaces the mock server's absence-of-request assertions
with an observed hang-up after `#FAILURE#`, and pins a legacy answer to a
modern challenge, the 16 MiB reply cap and a hand-built big-endian frame
header; the README gains the stdlib client's always-`{sha256}` challenge
and the dial-the-bound-endpoint sentence, and the key refusal moves out of
the `Not divergences` bullet into its own divergence-register entry beside
the legacy-form challenge.
`d3267e30` pins the whitespace key refusal the divergence bullet advertises
and the empty `{}` digest prefix (now `Protocol`, not `UnsupportedDigest`),
replaces the encoded-at-runtime request with the constant msgpack bytes of
`{"get": "interface_stats"}`, folds the mock's reply override into a `Reply`
enum, and states the four `non_exhaustive` items in the README and CHANGELOG.
`1cd75940` has `deliver_challenge` return `RpcError::Authentication` even
when the `#FAILURE#` notice cannot be written to a server that has already
hung up (the write error is logged at debug), where it previously
surfaced that io error as `Protocol`, and drops the unreachable
`InvalidKeyMaterial` arm from the HMAC helpers, since hmac 0.12
`new_from_slice` accepts a key of any length; `mac`, `verify_mac` and the
generic helpers are now infallible. Pinned by a mock `Answer::WrongThenHangUp`
and an in-memory duplex whose far end is dropped before the notice.
`70d36e15` pins the `{digest}` window edge of `parse_message` (an
eight-letter name is `UnsupportedDigest`, a nine-letter one `Protocol`,
`connection.py:906-907`), adds the even-length `"ab cd "` vector so the
whitespace refusal is reached past the odd-length check, and documents
that `Answer::OtherDigest(Digest::Md5)` goes out in the legacy shape.
`48b58e6a` moves the register assertions in `readme_patch_list.rs` to the
`Not divergences:` split (the typed client below the marker, the key
refusal above it) and adds to the README: `for_instance` returning
`default_tcp()` off Linux and Android, a 16-byte floor for a configured
`rpc_key`, "in this batch" on the Python-only server statement, and the
loopback-guard asymmetry between `attach_shared_instance` and
`RpcEndpoint::Tcp`, which dials the address given as rnstatus's own
`multiprocessing.connection.Client` does (`RNS/Reticulum.py:1397-1402`).
`276ff531` adds `tests/shared_instance_rpc_departed_server.rs`, a
stdlib-faithful mock on a loopback socket: an honest server serves the
reply, a one-byte and a 200-byte key pass the handshake, and a server that
answers our challenge wrong and closes at once (a FIN, as a Python
`Connection.close()` is) reads as `Authentication` sixteen times out of
sixteen; pins `mac` and `verify_mac` round-tripping a one-byte and a
200-byte key on every digest, so the dropped `InvalidKeyMaterial` arm is
shown unreachable rather than turned into a panic; and asserts
`for_instance` returns `default_tcp()` off Linux and Android whatever the
name. `430007e4` has the README, the CHANGELOG and the
`RpcError::Authentication` rustdoc say that the failure notice to a server
that has already hung up stays `Authentication`, names randomness beside
length in the `rpc_key` sentence, lists the departed-server test beside
`tests/shared_instance_rpc_api.rs`, and puts the undelivered-notice debug
line in the module's key=value style. `b73b592b` adds
`tests/shared_instance_rpc_departed_server_python_probe.rs`: CPython's own
`multiprocessing.connection` `deliver_challenge` and `answer_challenge`
serve a raw loopback socket in three modes, honest (serves the reply), a
FIN after a wrong answer and a reset (`SO_LINGER 0`) after a wrong answer,
the last two reading as `Authentication` twelve times out of twelve; the
reset makes the `#FAILURE#` write fail outright (EPIPE on every round),
which a FIN never does on loopback, so the Rust FIN mock's header now
calls itself a departed-server exercise and names the in-crate duplex test
`failure_notice_on_a_broken_pipe_is_still_authentication` as the pin of
record; that test declares the current-thread flavor its comment relied
on. Needs `python3` (or `LXMF_PYTHON_BIN`), stdlib only, and is not
ignored, as the crate's other stdlib-only Python helpers are not.
`8c203fa6` has the README and CHANGELOG say the same about the FIN mock
and the pin of record, holds both to it in `readme_patch_list.rs`, gives
`RpcError::Protocol` the carve-out its `Authentication` sibling carries,
and in the README register says "as of this release" and reflows two
orphan lines. `e6924ccf` has the Rust FIN mock's comment point at the
CPython probe for the reset variant, where the client's `#FAILURE#` write
and not its read is what fails. `e2504f94` keeps that probe's reset test
off Windows, where WinSock drops the receive queue on a reset and the
client's read of the wrong answer fails first, reading as `Protocol`: a
platform rendering of the reset, not a client defect.

Fork commits `8870d19f`, `0efdadfa`, `238abaa3`, `839769d2`, `8a07c374`,
`48b58e6a`, `276ff531`, `430007e4`, `18ec48d6`, `a2484437`, `1f895be2` and
`8c203fa6`:
Python-in-the-loop rnsd rpc interop.
A Python rnsd (RNS 1.5.2) is the shared instance on a free TCP port with
one `AutoInterface` configured in a top-level `[interfaces]` section, the
section Python reads configured interfaces from
(`RNS/Reticulum.py:748-752`), and the reticulumd `python_channel_interop`
binary reads its interface statistics through the O2 client:
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc.rs`,
included from `crates/apps/reticulumd/tests/python_channel_interop.rs`,
waits for the `Started shared instance interface` line and for
`storage/transport_identity` to hold its 64 bytes, derives the default key
from that file (`RNS/Reticulum.py:360-361`), and polls `interface_stats` with a
refused dial and a reset mid-handshake retried for up to 15 s, since rnsd
binds the listener only after `Transport.start`, itself after the
AutoInterface's peering wait (`RNS/Reticulum.py:351-367`, `:1009`,
`RNS/Interfaces/AutoInterface.py:327-348`). The first reply, served by
`rpc_loop` to the request rnstatus sends (`RNS/Reticulum.py:1274-1334`,
`:1397-1402`), carries the `AutoInterface` entry online with `peers`
`Some(0)` and the `LocalServerInterface` entry with `peers` `None`
(`RNS/Reticulum.py:1501-1503`); a wrong key is `RpcError::Authentication`
and the server serves the next connection; a configured `rpc_key`
(`RNS/Reticulum.py:499-505`) is honoured by `RpcKey::from_hex` and the
identity-derived key is then refused; and on Linux a unix-type instance is
read through `RpcEndpoint::for_instance` over the abstract socket, the
control port unused (`RNS/Reticulum.py:353-358`, `:725-727`). The live
harness `python_shared_instance_live.rs` gains `config_with_interfaces`,
which appends a caller-written top-level section after `[logging]`,
`with_reticulum_line`, and on Linux the unix instance's name. The
AutoInterface takes a free `data_port`: the default `42671` is bound
without address reuse (`RNS/Interfaces/AutoInterface.py:334-337`) and the
bind error reaches the interface catch-all that panics rnsd
(`RNS/Reticulum.py:1120-1124`), so a host rnsd on it would take the whole
instance down; the discovery sockets set `SO_REUSEPORT` and keep their
defaults, and a unique `group_id` keeps any other node from peering.
`0efdadfa` names the proof in the README RPC section and adds it to the
section's pin in `readme_patch_list.rs`. `238abaa3` has the identity wait
end when the file holds its 64 bytes rather than when it exists, since
Python opens it and then writes it (`RNS/Identity.py:665-666`), and
states the rnsd panic in the `data_port` comment and the configured-only
reading of `[interfaces]` in the harness comment. `839769d2` has the
entry doc say the `LocalServerInterface` entry carries no `peers` key at
all, rather than a nil one, and the README sentence say the
identity-derived key is refused once `rpc_key` is configured.
`8a07c374` has the poll `try_wait` the rnsd child on every retry and fail
at once with its exit status, runs the whole poll under one
`tokio::time::timeout`, pins the integer `rxb`/`txb` totals and each
typed entry's byte counters against its raw map, hoists the shared
`coyote-live-<pid>-<nanos>` tag into `live_run_tag()` in
`python_shared_instance_live.rs`, exposes `python_bin()` and
`reticulum_py_repo()` on `PythonChannelInteropPaths` in
`tests/support/python_channel_process.rs`, and adds
`python_shared_instance_rpc_probe.rs`, included from
`python_channel_interop.rs`: Python's own `multiprocessing.connection.Client`
(`RNS/Reticulum.py:1397-1402`) reads the same listener as an independent
oracle and agrees with the typed reply; the typed fields are projections
of the raw maps; three reads agree; a zero budget returns at once, as
`Timeout` or as the reply when the loopback exchange beats the timer's
first tick (`a2484437`, after one run in six saw the reply). `48b58e6a`
names the probe part in the CHANGELOG's Python-in-the-loop clause.
`276ff531` adds `python_stdlib_listener_rpc_probe.rs`, included from
`python_channel_interop.rs`: CPython's own
`multiprocessing.connection.Listener`, the class rnsd opens
(`RNS/Reticulum.py:363-367`), run on its own with a one-byte and a
sixteen-byte `authkey` and a canned `get_interface_stats`-shaped reply,
takes both keys through `RpcKey::from_hex`, refuses a wrong one with its
own `#FAILURE#` read as `Authentication`, and serves the next correct dial;
it also has the two probe parts name `std::process` paths in full and the
read after the abandoned zero-budget dial go through the reset-tolerant
poll. `430007e4` names the listener probe in the README and CHANGELOG
Python-in-the-loop clauses and the `readme_patch_list.rs` claim lists;
`18ec48d6` folds that poll call onto rustfmt's line. `1f895be2` has
`identity_key` poll under one timeout and `try_wait` the rnsd child on
every miss through the helper `poll_interface_stats` shares, failing at
once with the exit status. `8c203fa6` lists the CPython probe beside the
Python-in-the-loop parts in the README and CHANGELOG claim lists.
Upstream site: test files only.

Fork commits `02cc9498`, `21e11504`, `10f5e695`, `30994a51`, `7ea62b00`,
`79cee904`, `6236b9e1` and `92fe44fd`:
O3, announce emitted.
Upstream site: `AnnounceEvent` in
`crates/libs/rns-transport/src/transport/mod.rs`, which carried the
destination, the app data, the ratchet, the name hash, the hops, the
interface and the path-response flag but not the emission second or the
random blob the announce arrived with; its single construction site in
`crates/libs/rns-transport/src/transport/announce.rs`, which read the blob
only to feed the path table; and the timebase helpers
`random_blob_timebase` and `newest_random_blob_timebase` in
`crates/libs/rns-transport/src/transport/path_table_codec.rs`, which fed
path replacement alone and reached no public surface. Python decodes the
emission second of every announce from bytes 5..10 of its random blob,
big-endian (`RNS/Transport.py:2217`, `:3725-3726`), keeps the blobs per
destination in its path table and takes the newest as the path's timebase,
0 for an empty list (`RNS/Transport.py:3729`), and replaces a path at equal
hops only when the new announce's second is strictly later
(`RNS/Transport.py:2238`); a transport node answering a path request from
its path table replays the cached announce bytes with the hops set from
the table (`RNS/Transport.py:3459-3473`), so the relayed response carries
the original blob and second, where a destination answering itself builds
a fresh announce under the path-response context (`RNS/Destination.py:308`).
The fork had the second only inside the path table. `02cc9498` adds
`emitted: u64` and `random_blob: [u8; RAND_HASH_LENGTH]` to
`AnnounceEvent`, filled at the construction site from the announce's
blob, and `Transport::latest_announce_emitted(&AddressHash) -> Option<u64>`
in
`crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs`,
the newest second among the path table's blobs for the destination, `None`
without an entry and `Some(0)` for an entry without blobs; the value is
path-table state, so `expire_path` removes it and `deregister_destination`
leaves it standing, the reverse of `destination_desc`. `21e11504` pins it
in
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_announce_emitted.rs`,
included from `crates/libs/rns-transport/src/transport/tests.rs` (the
second lies in the clock bracket around the announce and the blob encodes
it, a re-announce in the next wall-clock second is strictly newer under a
different blob, a transport relay between two connectors answers a path
request with the original blob and second under `is_path_response`, and a
destination registered without announcing answers one with a fresh
emission inside the request bracket), and in the black-box twin
`crates/libs/rns-transport/tests/announce_emitted_api.rs`. `10f5e695`
documents the fields and the accessor in the README after the
`is_path_response` paragraph and names them under `Not divergences`.
`30994a51` rows the two fields and the accessor in the cite contract
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs`
(which caught the blob field's missing Python cite, now
`RNS/Transport.py:2217`), asserts the two fields public beside
`is_path_response`, pins the blob-less `Some(0)` through the test-only
`restore_tunnel_path` fixture, and walks `deregister_destination` (standing)
then `expire_path` (`None`) in the black-box twin. `7ea62b00` pins the
README paragraph in `readme_patch_list.rs`: the fields, the accessor's
`None` and `Some(0)` shapes, the Python cites and the three pin files, its
place after the `is_path_response` paragraph, the register split under
`Not divergences:`, and the same claims in the CHANGELOG bullet. `79cee904`
adopts `crates/libs/rns-transport/tests/announce_emitted_probe.rs`, written
against the contract alone: a `TcpClient` that attaches to a transport
relay after the destination announced hears only the relay's path
response, which carries the original blob and second, older than the
request clock, the same again after an expire, no second event for a known
blob at an equal second, and the newest announce once the destination
re-announces; the CHANGELOG names it in the Pinned-by clause of the bullet.
`6236b9e1` makes the late joiner attach only after the relay's single
rebroadcast tick has passed (the first 1 s retransmit tick after a 0..500 ms
deadline, so about 1.5 s), splitting that wait from the strictly-later-second
one, and asserts the first path request's dispatch trace reached an
interface in each test. `92fe44fd` writes the retry window inclusive in the
probe's doc.

Fork commits `30249310` and `10f5e695`:
Python-in-the-loop announce emitted interop.
A Python rnsd (RNS 1.5.2) is the shared instance, on the live harness's
unchanged config with `enable_transport = no`: a shared instance answers a
local client's path request from its path table regardless of that
setting (`RNS/Transport.py:3459`). `30249310` adds
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_announce_emitted.rs`,
included from `crates/apps/reticulumd/tests/python_channel_interop.rs`:
two transports attach as local clients, B before A, since rnsd relays a
local client's announce only to the local clients registered when it
reads it (`RNS/Transport.py:2400-2429`); A's attach announces, and B's
event is unsolicited with `emitted` equal to bytes 5..10 of its
`random_blob` inside the clock bracket around the attach; B expires the
path, reads `None` from `latest_announce_emitted`, requests the path, and
once rnsd logs `Answering path request` with `path is known` hears the
same blob and second under `PATH_RESPONSE`, rnsd having replayed the
cached bytes (`RNS/Transport.py:3459-3473`); a re-announce by A after the
second boundary, which rnsd files at equal hops only when strictly later
(`RNS/Transport.py:2238`), reaches B with a strictly greater `emitted` and
a different blob. `10f5e695` names the live part in the README pin
clause.
Upstream site: test files only.

Fork commits `a2a548a7`, `27d866af`, `af9d5694`, `9c3cada9`, `844b8c7e`,
`92fe44fd` and `384d685e`:
release 0.18.3. The first bumps the crate version to 0.18.3 at every
manifest and consumer-snippet site (`Cargo.toml`,
`crates/libs/rns-transport/Cargo.toml`, `crates/apps/reticulumd/Cargo.toml`,
`crates/apps/rns-tools/Cargo.toml`, the snippet in
`crates/libs/rns-transport/README.md` and `docs/getting-started.md`) and in
`Cargo.lock` and `crates/libs/rns-transport/fuzz/Cargo.lock`, where the
fuzz lock also picks up the `md-5`, `sha3` and `keccak` packages the rnsd
rpc client added, and retargets the two version pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` to `0.18.3`; the
root `VERSION` file stays. The second adds the 0.18.3 paragraph to the
`## Patch list` of `crates/libs/rns-transport/README.md`, folding it into
the intro sentence and leaving the 0.18.2 block as a standalone paragraph
with its bullets unchanged; its six bullets are the auto peer count with
its manager, status-handle and rnstatus readings, the rnsd rpc client with
its two handshake forms and new dependencies, announce emission with the
relayed path response keeping the original second, the Python-in-the-loop
proofs against a live rnsd and CPython's own connection module, the
test-only hygiene, and the consumer note (pin 0.18.3, nothing to opt into,
the in-process and rnsd paths to the peer count, compare against
`emitted` rather than arrival). The third promotes `## Unreleased` to
`## 0.18.3 - 2026-11-19` in the crate `CHANGELOG.md` with a `### Changed`
subsection of two bullets, a version bullet at its head (the announce
field, the patch-bump reasoning with no `### Breaking` as every change is
additive API a consumer need not opt into, the `cargo semver-checks` result
of 0 findings against `v0.18.2` with the gate that runs it,
`tools/scripts/semver-major-findings-check.sh coyote-rns-transport-v0.18.2 0`,
and the contract tests that pin the release) and a restated test-only
bullet for the release docs contract parts naming all twelve; it retargets
the promotion-sensitive pins to the literal 0.18.3 label:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
expects the full-hash contract to cover `0.18.3`, `0.18.2`, `0.18.1`,
`0.18.0`, `0.17.0`, `0.16.0` and `0.15.1` with no `Unreleased` label and
the bullet-cite contract the same seven, and
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs`
gains a 0.18.3 twin
(`readme_patch_list_opens_with_the_0_18_3_block_and_keeps_the_0_18_2_paragraph`)
asserting that the 0.18.3 block opens the list, the 0.18.3, 0.18.2, 0.18.1
order and the 0.18.3 items, while the 0.18.2 test
(`readme_patch_list_keeps_the_0_18_2_block_above_the_0_18_1_paragraph`)
keeps its order and its needles through a shared const and one assert in
the same file takes rustfmt's layout; it demotes the first-release-heading
assertion out of
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_2_probe.rs`,
which keeps its date pin; and it adds
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_3_probe.rs`,
included from `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`,
which pins the heading date and its place as the first release heading,
the subsection set `### Added`, `### Changed` and nothing else (so no
`### Breaking` and no `### Fixed`), the three `### Added` items by their
names, the patch digit and semver sentence of the version bullet, the
twelve parts the include-set bullet names, and the README patch-list
order. The fourth folds into `release_0_18_3_probe.rs` the usage pins a
consumer reads cold: the ledger opening on this section with the release
patch and the probe commits attributed, the `AnnounceEvent::emitted` note
naming the late-joiner probe, the README block's six bullets and consumer
note, the probe's module doc standing on the contract alone, and the two
hand pins reading `0.18.3`. The fifth makes those pins read the first
release section through the same digit filter the heading pin uses, so a
reopened `## Unreleased` stub above it leaves them standing, names the
adoption commit in the release-legend pin, and pins the release paragraph
header and closing sentence. The sixth pins that tolerance with a synthetic
stub in both ledgers, names the adopted probe in repository terms, reads the
O3 header from the joined prose, and corrects two doc comments, the 0.18.2
probe's list-opener remark and the inclusive retry window in
`announce_emitted_probe.rs`. The seventh names
`tests/announce_emitted_probe.rs` in the README announce paragraph's pin
list and its `readme_patch_list.rs` claim set, names
`tests/hil/cases/core.toml` and
`fork_publish_contract_parts/hil_core_case_names_probe.rs` in the
peer-count release note, and drops the 0.18.1 probe's remark that the
0.18.2 block opens the list. The ledger commits that cite the seven
commits above touch only this file and the crate `CHANGELOG.md`.

## 0.18.2 (upstream 0.14.0)

Every file changed since the `0.18.1` release and the patch each change
belongs to. Patch ids: N1 is tunnel opt-in, N2 is link request once, N3 is
activation close exit, N4 is local client announce admission, N5 is run
hygiene. The `tunnel opt-in` patch is fork commits
`7ae6a364`, `785bce93`, `ad420766`, `1446a8e5` and `d2e106bb`. The
`link request once` patch is fork commits `728e10dd`, `2c2f14d9`,
`d65fd1e3`, `0be75f6f` and `9ae9fdab`. The `activation close exit` patch
is fork commits `15251a8c`, `1232c410`, `745d4bd4`, `519d5973`,
`86ce4bec`, `9fc9d686`, `da5a3ef1` and `d31bca6d`. The `Python-in-the-loop
two clients interop` patch carries no other id and is fork commits
`ddcb4430`, `a974386c`, `d40e0ae3` and `7f076dc3`. The `local client
announce admission` patch is fork commits `be18658a`, `83e03e75`,
`92e82a60`, `244722bf`, `08f18f07`, `b0f194ce`, `e14ced8a`, `4a22affe`,
`84ae2a5c`, `29d78171` and `3d887f3e`. The `run hygiene` patch is fork
commits `863d7ba9`, `6707f86f`, `e4dfc449`, `655c44d1`, `477b9863`,
`a111e152`, `a6b0b7f6`, `af24c666`, `ac65cba0`, `32aabfe5`, `c28dfd6f`,
`43d56a61`, `98fb3075`, `9cc4782f`, `0a2ac538`, `d31d0559`, `f1973fb7`,
`3a95f2f3`, `5338f85a`, `01bea0f6`, `1052de05`, `7c698d6b`, `5deddb8a` and `b47c8656`. The `release 0.18.2` patch carries
no other id and is fork commits `4e5ab382`, `f19bf251`, `0d6654cb`,
`a7611163` and `bd1a06c1`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | release 0.18.2 |
| `Cargo.toml` | release 0.18.2 |
| `crates/apps/lxmf-cli/tests/support/lxmd_three_node.rs` | run hygiene |
| `crates/apps/lxmf-cli/tests/support/python_lxmd_remote_relay_parts/module_prelude.rs` | run hygiene |
| `crates/apps/lxmf-cli/tests/version_cli.rs` | run hygiene |
| `crates/apps/reticulumd/Cargo.toml` | release 0.18.2 |
| `crates/apps/reticulumd/examples/interfaces-reference.toml` | local client announce admission, run hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup_parts/shared_instance_attach_probe_tests.rs` | tunnel opt-in, link request once, run hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_remote_control_link.rs` | activation close exit |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_remote_control_link_tests.rs` | activation close exit, run hygiene |
| `crates/apps/reticulumd/tests/config.rs` | local client announce admission |
| `crates/apps/reticulumd/tests/config_parts/interfaces_reference_ingress_examples.rs` | local client announce admission |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release 0.18.2 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | tunnel opt-in, release 0.18.2 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release 0.18.2 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/crate_readme_sections.rs` | tunnel opt-in, activation close exit, run hygiene |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | release 0.18.2 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_1_probe.rs` | release 0.18.2 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_2_probe.rs` | release 0.18.2 |
| `crates/apps/reticulumd/tests/local_client_announce_admission_probe.rs` | local client announce admission, run hygiene |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | Python-in-the-loop two clients interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs` | run hygiene |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_two_clients.rs` | Python-in-the-loop two clients interop, run hygiene |
| `crates/apps/reticulumd/tests/support/python_shared_instance_client.py` | run hygiene |
| `crates/apps/rns-tools/Cargo.toml` | release 0.18.2 |
| `crates/libs/rns-core/src/buffer.rs` | run hygiene |
| `crates/libs/rns-transport/CHANGELOG.md` | tunnel opt-in, link request once, Python-in-the-loop two clients interop, activation close exit, local client announce admission, run hygiene, release 0.18.2 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.18.2 |
| `crates/libs/rns-transport/README.md` | tunnel opt-in, Python-in-the-loop two clients interop, activation close exit, local client announce admission, run hygiene, release 0.18.2 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.18.2 |
| `crates/libs/rns-transport/src/buffer.rs` | run hygiene |
| `crates/libs/rns-transport/src/delivery.rs` | activation close exit, run hygiene |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/establishment.rs` | link request once |
| `crates/libs/rns-transport/src/destination/link_parts/link_status_predicates_make_lifecycl_sections/core_tests.rs` | link request once |
| `crates/libs/rns-transport/src/transport/announce.rs` | local client announce admission |
| `crates/libs/rns-transport/src/transport/announce_limits.rs` | local client announce admission, run hygiene |
| `crates/libs/rns-transport/src/transport/jobs_parts/link_maintenance.rs` | link request once |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_reconnect.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/mod.rs` | link request once |
| `crates/libs/rns-transport/src/transport/shared_instance.rs` | tunnel opt-in, run hygiene |
| `crates/libs/rns-transport/src/transport/tests.rs` | tunnel opt-in, local client announce admission |
| `crates/libs/rns-transport/src/transport/tests_parts/held_udp_announce_preserves_peer_sou.rs` | run hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/module_prelude.rs` | local client announce admission, run hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/pending_out_link_establishment_timeout.rs` | link request once |
| `crates/libs/rns-transport/src/transport/tests_parts/pending_out_link_rediscovery.rs` | link request once, run hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/rns_1_5_ingress_admission.rs` | local client announce admission |
| `crates/libs/rns-transport/src/transport/tests_parts/shared_child_announce_admission.rs` | local client announce admission |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_destination_desc_probe2.rs` | local client announce admission |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback.rs` | local client announce admission, run hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_errors.rs` | link request once |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_stop.rs` | local client announce admission |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_routing.rs` | local client announce admission |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance.rs` | tunnel opt-in, run hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_disconnect_reasons.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_flush.rs` | tunnel opt-in, local client announce admission |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe10.rs` | tunnel opt-in, run hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe16.rs` | tunnel opt-in, run hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe17.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe17_unix.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe5.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe7.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_reconnect.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe.rs` | tunnel opt-in |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_storm.rs` | tunnel opt-in, run hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_tunnel_default.rs` | tunnel opt-in, run hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_tunnel_identity.rs` | tunnel opt-in, Python-in-the-loop two clients interop, run hygiene |
| `crates/libs/rns-transport/tests/announce_admission_mixed_iface_probe.rs` | local client announce admission, run hygiene |
| `crates/libs/rns-transport/tests/announce_admission_reconnect_probe.rs` | local client announce admission, run hygiene |
| `crates/libs/rns-transport/tests/announce_admission_unix_probe.rs` | run hygiene |
| `crates/libs/rns-transport/tests/announce_admission_usage_probe.rs` | local client announce admission, run hygiene |
| `crates/libs/rns-transport/tests/breaking_changes_compile_fail.rs` | run hygiene |
| `crates/libs/rns-transport/tests/dial_failure_reason_contract_probe.rs` | run hygiene |
| `crates/libs/rns-transport/tests/interface_events_api.rs` | tunnel opt-in |
| `crates/libs/rns-transport/tests/link_activation_closed_busy_transport_probe.rs` | activation close exit, run hygiene |
| `crates/libs/rns-transport/tests/link_activation_closed_other_link_probe.rs` | run hygiene |
| `crates/libs/rns-transport/tests/link_activation_closed_probe.rs` | activation close exit, run hygiene |
| `crates/libs/rns-transport/tests/link_activation_closed_repend_then_close_probe.rs` | run hygiene, release 0.18.2 |
| `crates/libs/rns-transport/tests/link_activation_closed_teardown_restart_probe.rs` | activation close exit, run hygiene |
| `crates/libs/rns-transport/tests/link_activation_closed_usage_probe.rs` | activation close exit, run hygiene |
| `crates/libs/rns-transport/tests/link_activation_closed_wake_probe.rs` | run hygiene |
| `crates/libs/rns-transport/tests/link_activation_deadline_api.rs` | run hygiene |
| `crates/libs/rns-transport/tests/link_proof_strategy_api.rs` | run hygiene |
| `crates/libs/rns-transport/tests/outbound_outcome_api.rs` | run hygiene |
| `crates/libs/rns-transport/tests/packets_in_scanner_pin.rs` | run hygiene |
| `crates/libs/rns-transport/tests/pending_link_single_request_concurrent_probe.rs` | link request once, run hygiene |
| `crates/libs/rns-transport/tests/pending_link_single_request_consumer_repeat_probe.rs` | activation close exit, run hygiene |
| `crates/libs/rns-transport/tests/pending_link_single_request_default_timeout_probe.rs` | link request once, run hygiene |
| `crates/libs/rns-transport/tests/pending_link_single_request_probe.rs` | link request once, run hygiene |
| `crates/libs/rns-transport/tests/pending_link_single_request_usage_probe.rs` | activation close exit, run hygiene |
| `crates/libs/rns-transport/tests/request_receipt_readme.rs` | local client announce admission |
| `crates/libs/rns-transport/tests/shared_instance_disconnect_reasons_api.rs` | tunnel opt-in, run hygiene |
| `crates/libs/rns-transport/tests/shared_instance_one_identity_two_clients_probe.rs` | local client announce admission, run hygiene |
| `crates/libs/rns-transport/tests/shared_instance_tunnel_default_relay_probe.rs` | link request once, run hygiene |
| `crates/libs/rns-transport/tests/shared_instance_tunnel_synthesis_api.rs` | tunnel opt-in, run hygiene |
| `crates/libs/rns-transport/tests/shared_instance_tunnel_synthesis_probe.rs` | tunnel opt-in, run hygiene |
| `crates/libs/rns-transport/tests/support/announce.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/announce_within.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/assert_closed_before_activation.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/attach_with_events.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/await_activated.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/await_connected.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/broadcasting.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/close_orderly.rs` | tunnel opt-in |
| `crates/libs/rns-transport/tests/support/closed_event_for.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/compile_fail.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/hold_log.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/initiator_on_a_silent_listener.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/learn_all.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/learn_announce.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/link_requests_to.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/next_event.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/packets_in.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/read_for.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/register_destinations.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/serve_connected.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/stop_all.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/tcp_server_on.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/unknown_destination.rs` | run hygiene |
| `crates/libs/rns-transport/tests/support/wait_until_within.rs` | run hygiene |
| `docs/fork/PATCHSET.md` | tunnel opt-in, link request once, Python-in-the-loop two clients interop, activation close exit, local client announce admission, run hygiene, release 0.18.2 |
| `docs/getting-started.md` | release 0.18.2 |
| `docs/status/current-roadmap.md` | run hygiene |

Fork commits `7ae6a364`, `785bce93`, `ad420766`, `1446a8e5` and `d2e106bb`:
N1, tunnel opt-in.
Upstream site: `Transport::attach_shared_instance` in
`crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance.rs`,
which synthesized a tunnel on the client interface once the first connect
was served; `SharedInstanceReconnectConsumer::on_reconnected` in
`crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_reconnect.rs`,
which re-synthesized it on every reconnect; and `SharedInstanceOptions` in
`crates/libs/rns-transport/src/transport/shared_instance.rs`. Python's
local client synthesizes no tunnel (`RNS/Interfaces/LocalInterface.py` has
no tunnel code; `wants_tunnel` is set only on the network-facing clients,
`RNS/Interfaces/TCPInterface.py:179`), and the fork's unconditional tunnel
was a bug for two transports on one identity: the tunnel id is the hash of
the transport public key and the interface hash, the interface hash comes
from a counter per `InterfaceManager`, so when the attach sat at the same
ordinal in each transport's interface order (the common case for a client
that brings up only the shared-instance connection) both attaches produced
one id and the shared instance's reappeared-tunnel branch
(`RNS/Transport.py:2820-2868`, `:2829`) re-pointed every stored path at the
newest connection. `7ae6a364`
adds `SharedInstanceOptions::with_tunnel_synthesis(bool)`, a `#[must_use]`
builder off by default with a crate-private read-back; the attach
synthesizes the tunnel only with it set, the reconnect consumer is spawned
with the options struct instead of the reconnect wait and the
disconnect-reasons scalars and re-synthesizes only with it set, recording
"reconnected, tunnel synthesis is off" at debug otherwise.
`Transport::synthesize_tunnel_on_interface` stays public. The same commit
opts the tunnel pins in, as they read the tunnel table, the tunnel packet
or the re-synthesis line: `two_transport_shared_instance.rs`,
`_reconnect.rs`, `_storm.rs`, `_probe5.rs`, `_probe7.rs`, `_probe10.rs`,
`_probe16.rs`, `_probe17.rs`, `_probe17_unix.rs`, `_state_events.rs` and
`_state_events_probe.rs` under `src/transport/tests_parts/`; drops the
tunnel-packet read from the reset drains in
`tests/shared_instance_disconnect_reasons_api.rs` and
`two_transport_shared_instance_disconnect_reasons.rs`, which closed a
stream with linger zero only after reading the packet; and retargets the
daemon's `shared_instance_attach_probe_tests` bitrate pin, which timed the
attach's tunnel packet, to synthesize a tunnel from the test once the
attach is done. The daemon's local-client attach keeps the default.
`785bce93` adds `two_transport_shared_instance_tunnel_default.rs`,
included from `src/transport/tests.rs`: two default-option clients on one
TCP shared instance learn each other's announces at one hop and open links
both ways with the instance's tunnel table empty before and after a
restart, each reconnect recording the synthesis as off; and
`tests/shared_instance_tunnel_synthesis_api.rs`, which reads what the
client writes on a fresh stream to a raw listener: nothing at attach or on
a forced reconnect under the default or an explicit `false`, the tunnel
packet on both with the opt-in, the last builder call in force, a manual
`Transport::synthesize_tunnel_on_interface` still writing one, and a
compile-fail check that the accessor is crate-private. The `close_orderly`
drains in `tests/support/close_orderly.rs`, `tests/interface_events_api.rs`
and the flush pin's rustdoc no longer promise a tunnel packet. `ad420766`
reopens the crate CHANGELOG with an `## Unreleased` section whose Fixed
bullet corrects the 0.15.1 notes that credited the client-side hop strip
and the Type2 header to the tunnel rather than to the shared-instance
posture, rewrites the README's shared-instance section and divergence row
around the default-off tunnel, and extends the full-hash ledger pin in
`ledger_contract.rs` to this reopened section beside the released ones.
`1446a8e5` adds `two_transport_shared_instance_tunnel_identity.rs`, included
from `src/transport/tests.rs`: two transports under one identity, each
asserting up front that its attached interface carries the same full hash
as the other's, keep a third client's links on the registering transport
with no tunnel by default and hold one tunnel between them when opted in;
and a `crate_readme_sections.rs` pin on the README divergence row and the
shared-instance section's default-off wording. The same commit qualifies
the collision rationale here, in the rustdoc, the README and the CHANGELOG.
`d2e106bb` adds `tests/shared_instance_tunnel_synthesis_probe.rs`, which
decodes the frame an opted-in attach writes to a raw listener as the Data
packet for the tunnel-synthesis destination led by the transport's keys
and the attached interface's full hash, reads the same on the stream a
forced drop reopens, checks a reattach follows the new attach's options
and a Unix endpoint honours them, and refuses a dropped builder result
under `deny(unused_must_use)`; widens the `crate_readme_sections.rs` pin to
the README's collision qualifier, its `RNS/Transport.py:2820-2868` cite and its
single-transport opt-in sentence; and gives the CHANGELOG Added bullet the
migration sentence for a consumer that relied on the 0.15.1 to 0.18.1
tunnel.

Fork commits `728e10dd`, `2c2f14d9`, `d65fd1e3`, `0be75f6f` and `9ae9fdab`:
N2, link request once.
Upstream site: `handle_check_links` in
`crates/libs/rns-transport/src/transport/jobs_parts/link_maintenance.rs`,
whose `Pending` arm re-sent the link request every
`INTERVAL_OUTPUT_LINK_REPEAT` (6 s, `src/transport/mod.rs`) for as long as
the link stayed pending, inherited from upstream `reticulum-rs-transport`.
Python sends the request once (`RNS/Link.py:313-320`) and only the
establishment timeout bounds the link (`RNS/Link.py:722-729`, `:732-739`).
The repeat was dropped by every hop that had seen the first request: the
duplicate filters drop a link request whose hash they have seen (Python
re-admits only announces, `RNS/Transport.py:1668-1679`; this crate's
`transport/inbound_processing.rs` gives `LinkRequest` no duplicate
allowance). `728e10dd` empties the
`Pending` arm into `Pending | Handshake => {}`, deletes the const and the
`pending_packets` queue that only the arm fed, rewords
the `establishment_timed_out` rustdoc in
`destination/link_parts/link_sections/establishment.rs` with the Python
cites, flips the two unit pins (`pending_out_link_establishment_timeout.rs`:
`a_pending_out_link_inside_its_establishment_timeout_is_not_requested_again`
expects nothing on the interface channel inside the timeout;
`pending_out_link_rediscovery.rs`:
`aged_pending_out_link_stays_quiet_until_closed_like_python` expects
nothing until the timeout closes the link with `Timeout` and a path
request, not a link request, follows) and adds the CHANGELOG Changed
bullets. `2c2f14d9` adds `tests/pending_link_single_request_probe.rs`,
which spawns a `TcpClient` to a raw listener that never answers, waits for
the accept and the client's stream count before asking for a link to an
unknown destination with a 2 s establishment timeout, reads the stream for
twice that, decodes every HDLC frame and counts exactly one `LinkRequest`
packet (the path request a non-transport initiator broadcasts after the
close is read and not counted), then takes the `Closed` event with reason
`Timeout` from `out_link_events`; and adopts two tests carried over from
the tunnel opt-in work:
`tests/shared_instance_tunnel_default_relay_probe.rs`, where two
default-option clients on a `TcpServer` shared instance, plain and flagged,
learn each other and open links both ways across a shared-instance
restart, and a `shared_instance_attach_probe_tests.rs` test in the daemon,
where the local-client attach writes nothing on the accepted stream over a
quiet window until a tunnel is synthesized by hand through
`Transport::synthesize_tunnel_on_interface`. `d65fd1e3` adds
`tests/pending_link_single_request_default_timeout_probe.rs`, which leaves
the establishment timeout at the transport-sized value, since the 2 s
probe closes its link before the 6 s mark at which the removed repeat used
to fire: one test reads the raw listener's stream for 8 s and counts one
`LinkRequest` with the link still `Pending`, then shortens the timeout
under the link and takes the `Closed` event with reason `Timeout` with no
link request after it; the other pins that a fresh `Transport::link` to the
same destination after a timeout close is a new link that sends its own
single request. The same commit softens the 2 s probe's docs to what it
shows, fixes the relay probe's announce-timestamp cite
(`RNS/Destination.py:283`, `RNS/Transport.py:2214`) and wording, and
narrows the CHANGELOG's duplicate-filter sentence to the link request.
`0be75f6f` adds `tests/pending_link_single_request_concurrent_probe.rs`,
where two pending links opened back to back each put one `LinkRequest`
addressed to their own destination on the stream and both close with
`Timeout`, and a 300 ms timeout shorter than the maintenance tick still
sends exactly one request; pins the request destination in the two wire
probes and the rediscovery path request's payload and silence after it in
`pending_out_link_rediscovery.rs`; drops the stale repeat-cadence wording
from `core_tests.rs` and `two_transport_loopback_requests_errors.rs`;
rewords the `establishment_timed_out` rustdoc and the CHANGELOG to Python
parity first, with the duplicate filters as the reason a repeat rarely
landed; and widens the relay probe's state-event channel. `9ae9fdab`
re-subscribes both relay-probe clients' announce receivers right after the
shared instance stops, so the post-restart re-learn cannot be satisfied by
a buffered pre-restart announce; pins the expired path in
`pending_out_link_rediscovery.rs` before the rediscovery path request;
cites the watchdog's `HANDSHAKE` branch (`RNS/Link.py:732-739`) beside the
`PENDING` one in the rustdoc and the CHANGELOG; and restores the 7 s
rationale on the two unit pins.

Fork commits `15251a8c`, `1232c410`, `745d4bd4`, `519d5973`, `86ce4bec`,
`9fc9d686`, `da5a3ef1` and `d31bca6d`:
N3, activation close exit.
Upstream site: `delivery::await_link_activation` in
`crates/libs/rns-transport/src/delivery.rs`, which returned `Ok` on
`Active`, `TimedOut` at the caller's own deadline and `UnexpectedEof` when
the event channel was gone, and never read `LinkStatus::Closed`: a caller
waiting 60 s on a link whose establishment timeout closed it at 2 s
learned nothing for the remaining 58 s. Python's watchdog closes a pending
link at its establishment timeout with `teardown_reason = TIMEOUT`
(`RNS/Link.py:722-729`), and a Python caller sees the state change at
once. `15251a8c` reads the status in the loop head beside the `Active`
check and returns `io::ErrorKind::ConnectionAborted` with
"link closed before activation: <reason>" on `Closed`, the reason being the
link's `LinkCloseReason` (`Timeout`, `InitiatorClosed`,
`DestinationClosed`; `unknown` when the link carries none); a `Closed`
event for the link on `Transport::out_link_events` returns the same error
from the event's own `close_reason` without taking the link lock again.
The `TimedOut` and `UnexpectedEof` paths and texts are unchanged, as
`tests/link_activation_deadline_api.rs` and
`tests/link_activation_max_timeout_probe.rs` still pin. The rustdoc names
the three outcomes with the Python cite. The commit adds
`tests/link_activation_closed_probe.rs` (a broadcast-on transport with no
interface, a 2 s establishment timeout on the pending link and a 60 s
wait: `ConnectionAborted` naming `Timeout` within 4 s, the link `Closed`
with that reason; `Link::close()` 500 ms into the wait: `ConnectionAborted`
naming `InitiatorClosed` within 1.5 s) and a README paragraph under
"Opening links and admitting resources" on the fail-fast and on the
transport-sized establishment timeout a broadcast-on link to an unknown
destination carries. `1232c410` follows the new error into the daemon:
`open_refreshed_remote_link` in
`crates/apps/reticulumd/src/bin/reticulumd/bridge_remote_control_link.rs`
refreshed the propagation node path and retried only on `TimedOut`, so a
link the establishment timeout closed before the daemon's wait ended would
have returned the `ConnectionAborted` unretried; the retry arm now takes
both kinds, and a unit test in `bridge_remote_control_link_tests.rs` closes
the first pending link under the wait through `Transport::reset_out_link`
and reads the refresh's path requests for the remote, exactly one more link
request on the interface and a final error naming the close. `745d4bd4`
adopts two probes carried over from the link request once work:
`tests/pending_link_single_request_usage_probe.rs` (a pending link on a
transport with no interface is closed once with `Timeout` on the tick
after a 2 s establishment timeout, `Link::close()` publishes
`InitiatorClosed` once and puts no further link request on a raw
listener's stream, and no "repeat link request" record is logged across
the 6 s mark) and
`tests/pending_link_single_request_consumer_repeat_probe.rs` (a consumer's
direct second `Link::request()` reaches the wire without restarting the
establishment clock; one path request and no link request follow the
timeout close). `519d5973` takes the status and the close reason from one
lock at the loop head, so a `Closed` reading cannot pair with a reason
read after it, notes above the helper that the `Debug` names of
`LinkCloseReason` are part of the error text, and has the daemon's retry
rustdoc say the `ConnectionAborted` covers any close reason. `86ce4bec`
starts the timeout-close probe's clock before `transport.link()`, where
the establishment clock starts; gives the daemon retry test two more
seconds of slack on its closer window and elapsed bound; pins the README
section's activation-wait claims in
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/crate_readme_sections.rs`;
and adds `tests/link_activation_closed_usage_probe.rs`, written against
the contract alone: a link already closed when the wait starts answers at
once from the status read with the exact error text, a second wait on the
same link answers the same way, two waiters on one link both learn of the
one close, and a short wait on an open pending link still answers
`TimedOut` with the link left pending. `9fc9d686` drops the pre-loop
`Active` check that the loop head's snapshot subsumes, so the function
takes the link lock once before it subscribes, and has the rustdoc say
the three errors end the wait without activation. `da5a3ef1` has the
daemon retry test time the open alone rather than its join with the
closer's fixed window, starts the hand-close probes' clocks before the
closer is spawned, pins the `PATHFINDER_M` (128) text of the new README
paragraph, and adds `tests/link_activation_closed_busy_transport_probe.rs`:
a `Closed` event the broadcast channel dropped under a burst of more than
its 1024 events still ends the wait from the status read, not with
`UnexpectedEof`; a first wait the caller cancelled under
`tokio::time::timeout` leaves a second wait able to see the close; and a
link to a destination without a path entry carries the transport-sized
establishment timeout of about 774 s until the caller shortens it.
`d31bca6d` adds `tests/link_activation_closed_teardown_restart_probe.rs`:
`Link::teardown()` on a pending link ends the wait naming
`InitiatorClosed`, and after `Link::restart()` a fresh wait runs to its
own deadline with `TimedOut` rather than failing fast on the earlier
close, while a second close ends the next wait again.

Fork commits `ddcb4430`, `a974386c`, `d40e0ae3` and `7f076dc3`: Python-in-the-loop
two clients interop. A Python rnsd (RNS 1.5.2) is the shared instance on a free
TCP port and two transports built from one identity attach as local clients
the way a second Python program does (`RNS/Reticulum.py:420-441`):
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_two_clients.rs`,
included from `crates/apps/reticulumd/tests/python_channel_interop.rs`, has
each of the two register one destination under a fresh identity before its
attach and announce it once, with a third client attached before either
announce since rnsd relays a local client's announce only to the local
clients connected at that moment (`RNS/Transport.py:2400-2429`), and reads
both destinations filed at zero hops in rnsd's `LOG_PATHING` output
(`RNS/Transport.py:2461`, `RNS/__init__.py:66`) with the two attaches
carrying one interface hash. Under the default the third client's link to
the first transport's destination activates on that transport, the second
transport's in-link events stay empty and rnsd logs no `Tunnel endpoint`
line, as Python's local client synthesizes none
(`RNS/Interfaces/LocalInterface.py` has no tunnel code). With
`with_tunnel_synthesis(true)` on both, rnsd logs `Tunnel endpoint <id>
established.` for the first attach (`RNS/Transport.py:2823`) and files the
first destination under that tunnel (`:2467-2476`), then takes the
reappeared branch for the second attach (`:2829-2834`) and logs `Restored
path to <first destination>` (`:2868`) onto the second connection, after
which the third client's link request leaves the first transport's in-link
events empty for 3 s and the second transport's in-link events empty too,
as it registered no such destination. `ddcb4430` also adds the
destination-hash inequality assert to both tests of
`two_transport_shared_instance_tunnel_identity.rs`.
`a974386c` names the proof in the README shared-instance section.
`d40e0ae3` makes the third client's attach wait for its first connect so the
attach order is observed rather than assumed, tells the negative pin's three
outcomes apart (an elapsed window passes, an in-link event or a channel error
panics), and states the 3 s window in the README. `7f076dc3` cites both of
rnsd's accept paths (`RNS/Interfaces/LocalInterface.py:416-444`, `:447-460`)
for the attach order and adds the second transport's empty in-link check to
the negative control.
Upstream site: test files only.

Fork commits `be18658a`, `83e03e75`, `92e82a60`, `244722bf`, `08f18f07`,
`b0f194ce`, `e14ced8a`, `4a22affe`, `84ae2a5c`, `29d78171` and `3d887f3e`:
N4, local client announce admission.
Upstream site: `admit_announce_before_queue` in
`crates/libs/rns-transport/src/transport/announce.rs`, which ran the
announce ingress limiter of
`crates/libs/rns-transport/src/transport/announce_limits.rs` on every
interface but one with `ingress_control = false`, the interface a
transport attaches to a shared instance over and the child interfaces a
shared instance holds per accepted client included; and the limiter
itself, which measured a frequency from two samples and carried the
constants of an older Reticulum (3.5 / 12.0 Hz, hold 60 s, penalty 300 s,
release 30 s). Two local clients announcing destinations less than about
0.6 s apart had the second announce held for six minutes on every other
local client, so a third client learned one of the two. Python's local
client interface never ingress-limits, as a client program's interface
and as the child rnsd spawns per accepted client alike
(`RNS/Interfaces/LocalInterface.py:130`; `RNS/Transport.py:1823` is the
only inbound gate). `be18658a` reads `is_shared_instance` for the
receiving interface under the interface manager guard
`admit_announce_before_queue` already takes for the shared config and
hands both to the limiter as one `IngressInterface` value; a flagged
interface is admitted before any rate limit is looked up, its per-interface
limit dropped, the way `ingress_control = false` already was, and a child
registered on a flagged interface carries the flag
(`crates/libs/rns-transport/src/iface_parts/interfacemanager.rs`, unchanged).
The same commit ports three details of RNS 1.5.2's `Interface.py`: the
measured frequency reads 0 until more than `IC_DEQUE_MIN_SAMPLE` = 2
samples exist (`:84`, `:346-348`); a burst ends only once the frequency
has stayed under the threshold for a full hold after the last
over-threshold sample as well as after activation (`ic_burst_sustained`,
`:197`) and only with at least two samples in the deque (`:195`); and
`AnnounceRateLimit::default()` reads the 1.5.2 constants (`:76-84`):
`burst_freq_new` 3.0 Hz, `burst_freq` 10.0 Hz, `burst_hold` 15 s,
`burst_penalty` 15 s, `held_release_interval` 5 s, with `new_time` 2 h,
`incoming_freq_samples` 6 and `max_held_announces` 256 unchanged. The
1/mean-gap formula over the last 6 samples and the release timing stay (the
release is armed at deactivation and a held announce leaves only once the
burst has ended, where Python's `process_held_announces`, `:277-282`,
releases on the interval plus a frequency check with the burst still
active), as the README's new Known divergences row records. The
commit adds `tests/shared_instance_one_identity_two_clients_probe.rs`
(three local clients of a flagged `TcpServer`; the third learns two
destinations announced 100 ms apart by two clients under one identity and
a link to the second activates there, red before the change with
"holding announce for /<B>/ before queue for 360s"; its first two tests
are the out-of-crate twins of the
`two_transport_shared_instance_tunnel_identity.rs` default and opt-in
cases), `transport/tests_parts/shared_child_announce_admission.rs` (a
child of a flagged channel, and the channel itself, admit three
back-to-back announces under a limiter that holds on any measurable
frequency; an unflagged channel holds the third), and in
`announce_limits.rs` pins on the default values, the three-sample floor,
the exemption against the same six-announce sequence held from the third
on an ordinary interface, the sustained clock and the release guard, with
the held-release tests fed a third sample before each expected hold;
`rns_1_5_ingress_admission.rs` passes the new value. `83e03e75` drops the
2 s announce spacings and the `ingress_control = false` that four test
flows carried to dodge the two-sample measurement, each of which puts
exactly two announces on the connector's interface, and rewords the
`connector_with` rustdoc to the three-announce case. `92e82a60` writes the
CHANGELOG Fixed bullet and the test-only Changed bullet, the README
divergence row, and the 1.5.2 values into the daemon's commented `ic_*`
examples in `crates/apps/reticulumd/examples/interfaces-reference.toml`.
`244722bf` answers the first review round: the two `ingress_control =
false` pins (`announce_limits.rs` and `tests_parts/module_prelude.rs`) fed
two announces, which the three-sample floor admits on any interface, and
now feed a third (the unit pin's third is one the limiter would otherwise
hold; the `module_prelude.rs` twin still drove `handle_announce` at this
commit, which `b0f194ce` corrects); the two exempt arms of
`check_with_shared_config_at` merge into one; `next_release_delay` bases
the hold-until on the later of activation and the last sustained sample,
pinned in `burst_sustained_resets_the_hold_clock`; the rustdoc states the
release-timing divergence as above and says the release guard is inert
here, the deque trimming by count alone; the flush fixture's doc says its
held announces are seeded through `check()`, past the exemption; and
`tests/announce_admission_usage_probe.rs` is adopted from the review's
usage probes (one local client of a flagged `TcpServer` announces three
destinations back to back and another local client learns all three with
no "holding announce" record; an ordinary fresh `TcpClient` interface
learns two announces 100 ms apart and holds the third for hold plus
penalty, about 30 s), while
the one-identity probe drops its review ids, names the 250 ms
registration announce as the reason for its spacing and asserts the two
learns within 5 s. `08f18f07` carries the release-timing wording into the
README row and the CHANGELOG bullet and sets the daemon's `ec_pr_freq`
example to the 5.0 Hz default (`Interface.py:86`). `b0f194ce` answers the
second round: `ingress_control_false_bypasses_unknown_announce_holding` in
`tests_parts/module_prelude.rs` drove `handle_announce`, which never reaches
the ingress limiter (only `admit_announce_before_queue` does), and now
admits three announces through `admit_announce_before_queue` under the
`hold_everything_rate_limit` fixture, moved into `module_prelude.rs`; the
`announce_limits.rs` unit tests gain an `ingress_control = true` arm for the
shared-instance exemption and a pin reading the commented `ic_*` lines of
`crates/apps/reticulumd/examples/interfaces-reference.toml` against
`AnnounceRateLimit::default()`; `tests/announce_admission_usage_probe.rs`
gains the second round's three review tests (an explicit
`ingress_control = true` with hold-on-anything thresholds on both
shared-instance interfaces, three announces from an unflagged `TcpClient`
into the flagged listener so the server's per-client child is exercised on
its own, and 1 s `ic_burst_hold`, `ic_burst_penalty` and
`ic_held_release_interval` overrides shortening the hold to a few seconds),
sends its first test's announces with the None context, since a
path-response announce is admitted before the exemption is consulted,
names its transports once and asserts the learn time; the flush fixture's
doc says the third and fourth unknown destinations are held; the
one-identity probe drops an unreachable assert. `e14ced8a` names those
pins in the CHANGELOG bullet and reflows the README row. `4a22affe` answers
the third round: it adopts `tests/announce_admission_reconnect_probe.rs`
from the review (two default-option clients whose shared instance is
stopped and started again on its port still admit three back-to-back
announces after the reconnect; three announces 1.5 s apart on an unflagged
`TcpClient` interface are all learned under the 3 Hz threshold), has the
example `ic_*` pin read the reticulumd example from the workspace checkout
at run time instead of `include_str!`, so a packaged crate's tests still
compile, makes `check_with_shared_config` `pub(crate)` like the rest of the
module's surface, cites `MAX_HELD_ANNOUNCES` (`Interface.py:72`) and the
deque length (`:153`) on the defaults, spaces the child fixture's samples
1 ms, and marks which commented values of the example config are defaults.
`84ae2a5c` names the reconnect probe and the `ic_new_time` example move in
the CHANGELOG bullet. `29d78171` answers the fourth round: the example
config pin leaves the library crate, where a unit test had read a sibling
app crate's file from the workspace layout and failed outside it;
`crates/apps/reticulumd/tests/config_parts/interfaces_reference_ingress_examples.rs`,
included from `crates/apps/reticulumd/tests/config.rs`, pins every
commented `ic_*`, `ic_pr_*` and `ec_pr_freq` value of the example to the
RNS 1.5.2 literal (`Interface.py:72`, `:76-86`), cutting the parsed
remainder at the first `#`, with `announce_rate_limit_defaults_match_rns_1_5_2`
left as the library pin; the two held-third tests of
`tests/announce_admission_usage_probe.rs` install the hold logger and
assert the "holding announce" record was logged, the positive control for
the exemption pins' empty checks, and the two-announce test asserts both
learns inside 5 s; the commit adopts
`tests/announce_admission_mixed_iface_probe.rs` from the review (one
transport is at once a flagged shared-instance client and a plain
`TcpClient` connector: the plain interface holds the third of three, the
shared-instance interface admits three right after, so the flag is read per
interface) and `crates/apps/reticulumd/tests/local_client_announce_admission_probe.rs`
(the daemon binary boots from an empty storage directory with one
`LocalInterface` listener on a free loopback port; two local clients
announce 100 ms apart and one announces three back to back, a third client
learns all of them inside 5 s and the daemon's debug log carries no
"holding announce" record); and the `Default` rustdoc names the 6-sample
window against `IA_FREQ_SAMPLES` = 48. `3d887f3e` names the moved pin and
the two probes in the CHANGELOG bullet and has the README row say the
constants refresh and the sustained clock make the inherited formula and
release arming observable.

Fork commits `863d7ba9`, `6707f86f`, `e4dfc449`, `655c44d1`, `477b9863`,
`a111e152`, `a6b0b7f6`, `af24c666`, `ac65cba0`, `32aabfe5`, `c28dfd6f`,
`43d56a61`, `98fb3075`, `9cc4782f`, `0a2ac538`, `d31d0559`, `f1973fb7`,
`3a95f2f3`, `5338f85a`, `01bea0f6`, `1052de05`, `7c698d6b`, `5deddb8a` and `b47c8656`:
N5, run hygiene.
Upstream site: the test files and shared helpers of the four patches above
and the fork's own documentation; the one production edit is
`delivery::await_link_activation` in
`crates/libs/rns-transport/src/delivery.rs`. The integration tests the four
patches added had each grown a copy of the same harness; this patch moves
those copies into `crates/libs/rns-transport/tests/support/`, tightens unit
pins that asserted less than their names said, and adopts four probes
from the review's usage probes:
`tests/link_activation_closed_other_link_probe.rs`,
`tests/announce_admission_unix_probe.rs`,
`tests/link_activation_closed_wake_probe.rs` and, last,
`tests/link_activation_closed_repend_then_close_probe.rs`.
`863d7ba9` moves the raw-listener harness of the
five `tests/pending_link_single_request*_probe.rs` files into
`tests/support/read_for.rs`, `packets_in.rs`, `link_requests_to.rs`,
`closed_event_for.rs`, `initiator_on_a_silent_listener.rs`,
`unknown_destination.rs` and `broadcasting.rs`; the shared HDLC scanner in
`packets_in.rs` rescans from a frame's closing flag instead of stepping
past it, so it also counts a frame that shares its opening flag with the
previous frame's closing flag, which production readers would drop; the
probes pin what the client sent, and `tests/packets_in_scanner_pin.rs`
below pins the scanner itself. `6707f86f` has the four
`tests/link_activation_closed*_probe.rs` files,
`tests/link_activation_deadline_api.rs` and `tests/outbound_outcome_api.rs`
take `broadcasting` and `unknown_destination` from support
(`outbound_outcome_api.rs` the latter only), gives the three that check
the close text one
`tests/support/assert_closed_before_activation.rs`, and adopts
`tests/link_activation_closed_other_link_probe.rs` (a `Closed` event for a
different link id does not end the wait: a neighbour's hand close, and a
neighbour's establishment-timeout close, both leave the wait on the first
link running to its own deadline or its own close). `e4dfc449` is the only
production edit: `await_link_activation` no longer builds its error from
the reason carried on the `LinkEvent::Closed` event; the event wakes the
wait, which rereads `LinkStatus` and `close_reason` from the link, the
same read every poll slice already makes. The observable contract is
unchanged: a closed link yields `ConnectionAborted` naming its reason
within the poll slice, and every activation probe keeps its timing bound.
The one reachable difference is a link re-pended under a wait, by
`Link::restart()` or by `Link::request()` on a closed link (both public,
neither with a production caller): closed and re-pended before the
reread, the link reads `Pending` with no reason, so the wait now runs to
its own deadline instead of failing with a stale reason, pinned by
`tests/link_activation_closed_wake_probe.rs` (adopted by `0a2ac538`
below, the request path added by `3a95f2f3`). `655c44d1` moves the
shared-instance harness of the three `tests/announce_admission_*_probe.rs`
files into `tests/support/hold_log.rs`, `wait_until_within.rs`,
`learn_all.rs`, `tcp_server_on.rs`, `register_destinations.rs`,
`announce.rs`, `stop_all.rs` and `announce_within.rs`, with `learn_all`
taking one `within: Duration` where the copies had differed, and adopts
`tests/announce_admission_unix_probe.rs` (`#![cfg(unix)]`; a flagged
`LocalUnixServer` and its default-option clients never ingress-limit, a
third client learning five destinations from two clients inside 5 s, while
an unflagged `LocalUnixServer` holds the third of three announces 100 ms
apart, so the exemption follows the flag and not the interface kind).
`477b9863` has `tests/shared_instance_disconnect_reasons_api.rs`,
`tests/shared_instance_tunnel_synthesis_api.rs`,
`tests/shared_instance_tunnel_synthesis_probe.rs` and
`tests/shared_instance_tunnel_default_relay_probe.rs` share
`tests/support/next_event.rs`, `attach_with_events.rs` and
`serve_connected.rs`; the disconnect-reasons file takes `accept_within`
and `close_orderly` from support and the relay probe uses
`wait_until_within`. `a111e152` tightens the unit pins under
`transport/tests_parts/`: one `SharedInstanceServer::tunnel_count`, whose
rustdoc names the clear it still performs, replaces two helpers that each
cleared the tunnel table to count it; the tunnel-default reconnect
records are checked for their iface value; the storm restart pin moves
to the default client and counts the " reconnected" prefix both postures'
lines share (`ac65cba0` and `9cc4782f` below sharpen it);
`aged_pending_out_link_stays_quiet_until_closed_like_python` asserts
`LinkStatus::Pending` inside the quiet window;
`ingress_control_false_bypasses_unknown_announce_holding` reuses the
`admissions` helper; `learned_announces_are_not_held_after_route_is_known`
and `path_response_announces_are_not_held_by_rate_limits` run
`admit_announce_before_queue` before `handle_announce`, so they reach the
limiter, and since `ac65cba0` they first prime the interface with three
fresh unknown announces and check that a fourth is held, so the admission
they then see is the limiter's exemption and not a measurement still under
threshold; and `connector_with` folds into `connector`, its `Some` branch
having had no caller. `a6b0b7f6` does the same on the daemon side and in
the interop helpers: the attach probe's quiet-window oracle in
`crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup_parts/shared_instance_attach_probe_tests.rs`
tells EOF and a read error apart; the bridge closed-before-activation test in
`crates/apps/reticulumd/src/bin/reticulumd/bridge_remote_control_link_tests.rs`
asserts the refresh's path request precedes the retry's second link
request (`3a95f2f3` below settles the count it reads);
`crates/apps/reticulumd/tests/local_client_announce_admission_probe.rs`
scans the daemon log once, after a `stop_daemon` that asserts the SIGINT
and the exit status, anchored on an `[announce-debug] accepted dst=`
record; `release_guard_needs_min_samples` in `announce_limits.rs` is
renamed `release_guard_is_inert_once_two_samples_exist` for what it
checks; `live_wait_for_python_announce` in
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs`
takes a `within` and replaces `two_clients_learn_announce`; and the
`RNS/Transport.py:2398-2430` cites are corrected to `:2400-2429`.
`af24c666` aligns the prose with the code: "first interface" becomes "the
same ordinal in each transport's interface order" at its five library
sites (`43d56a61` below does the three in the Python two-clients part) and
in the `crate_readme_sections.rs` needle; the README cites
`RNS/Reticulum.py:420-441`; the README and CHANGELOG activation-wait prose
say the event wakes the wait, and the README's alone comes to name
`unknown` and `UnexpectedEof` and to give the 774 s bound as exact when
the path table holds no first-hop metrics (the CHANGELOG already named
both and keeps "about 774 s"), with two new needles and the pin
`crate_readme_shared_instance_section_names_the_two_clients_proof`; a
CHANGELOG line ending in an orphan "by" is reflowed; the N3 paragraph
above says the bridge test reads the refresh's path requests and the N4
paragraph is reworded in plain prose; `docs/status/current-roadmap.md`
says the request is sent once and names `LinkCloseReason::Timeout`; and
the defaults comment of
`crates/apps/reticulumd/examples/interfaces-reference.toml` says which
commented line flips its default. The next five commits answer the review
of the eight above. `ac65cba0` makes the admission pins discriminating:
the two pins in
`transport/tests_parts/held_udp_announce_preserves_peer_sou.rs` take
`hold_everything_rate_limit()`, prime the interface and assert the fourth
unknown announce is held before asserting that the known-destination
repeat, and the path-response announce, are admitted (each goes red with
the limiter's exemption disabled); the storm restart pin in
`two_transport_shared_instance_storm.rs` counts the default client's exact
line "reconnected, tunnel synthesis is off" (the storm pins the loss-free
service and ordering of the drop and reconnect events per posture; the
reconnect arms that depend on how the client registered are pinned by
`two_transport_shared_instance_probe10.rs` and
`two_transport_shared_instance_probe16.rs`); and the `tunnel_count`
rustdoc gets back the clause that a call expecting zero leaves an empty
table as it was. `32aabfe5` moves
`tests/support/initiator_on_a_silent_listener.rs` to the `use
super::` convention of its siblings, building its transport with
`broadcasting`, and has its five includers declare the sibling modules;
adds `tests/packets_in_scanner_pin.rs`, which feeds the shared scanner
doubled-flag, shared-flag and trailing-partial byte streams and pins the
frame count of each; has `closed_event_for` (and the concurrent probe's
local `closed_events_for`) skip a lagged broadcast receiver instead of
panicking; corrects the rustdoc of `hold_log.rs`, `attach_with_events.rs`
and `packets_in.rs` (the last saying that production readers drop the
shared-flag frame and the harness counts it because the probes pin what
the client sent); gives the other-link probe's second test the upper bound
its first already had; and has the `unix_server` docstring in
`tests/announce_admission_unix_probe.rs` say transport mode is constant
across the flagged and unflagged listener because admission never reads
it. `c28dfd6f` is a comment-only edit to `delivery.rs`: the note above the
close text names `tests/support/assert_closed_before_activation.rs` as the
pin's home, and the `LinkEvent::Closed => continue` arm says why the loop
head rereads the link. `43d56a61` finishes the prose sweeps in the daemon
tests: `python_shared_instance_two_clients.rs` takes the "same ordinal"
wording at its three sites; `live_wait_for_python_announce` is renamed
`live_wait_for_relayed_announce`; the `RNS/Transport.py` cite in
`crates/apps/reticulumd/tests/support/python_shared_instance_client.py`
is corrected to `:2400-2429`;
`crates/apps/reticulumd/tests/local_client_announce_admission_probe.rs`
reads the daemon log through `log_snapshot()` in `wait_for_daemon`; and
the two-clients docs pin in `crate_readme_sections.rs` says "the section"
where it had said "the bullet". `98fb3075` aligns the probe headers with
the contract: the `//!` docs of the other-link, busy-transport, usage and
teardown-restart probes now say the wait ends when the link reads
`LinkStatus::Closed` and that its `LinkEvent::Closed` only wakes the
reread; `tests/link_activation_closed_probe.rs` takes the shared
exact-text pin in place of two `contains` checks; and `arm_ingress_hold`
in `held_udp_announce_preserves_peer_sou.rs` primes through `admissions`.
The six commits that follow answer a second review round.
`9cc4782f` runs the restart storm over both tunnel postures:
`shared_instance_storm_of_restarts_loses_no_event` in
`two_transport_shared_instance_storm.rs` keeps the default client and
counts the exact "reconnected, tunnel synthesis is off" line, and a
`_with_tunnel_synthesis` twin on `shared_instance_reconnect_tunneled_client`
counts "reconnected, tunnel re-synthesized", so six back-to-back
re-syntheses are exercised again as they were before the pin moved to the
default client; the two lines are the consts
`SHARED_INSTANCE_RECONNECT_OFF_LINE` and
`SHARED_INSTANCE_RECONNECT_RESYNTHESIZED_LINE` beside `tunnel_count` in
`two_transport_shared_instance.rs`, and
`two_transport_shared_instance_tunnel_default.rs` reads the first.
`0a2ac538` adopts `tests/link_activation_closed_wake_probe.rs` from the
review's usage probes: a hand close under the wait returns within 100 ms
on at least five of six fresh links, so the `Closed` event wakes the
reread rather than the 250 ms poll finding it; and `Link::close()`
followed by `Link::restart()` in one lock scope before the reread leaves
the wait running to its own deadline, `TimedOut`. The same commit has
`closed_event_for`, the concurrent probe's `closed_events_for` and the
usage probe's `closed_events_during` panic naming the lag when the
broadcast receiver lagged, where `32aabfe5` had them continue: the probes
pin that the event is published exactly once, which a skipped lag cannot
show. `d31d0559` is a second comment-only edit to `delivery.rs`: the
`LinkEvent::Closed => continue` arm now states the reachable difference
(a link re-pended under a wait, no production caller, pinned by the wake
probe), and the close-reason comment says `Timeout` and `InitiatorClosed`
are pinned by the shared helper's includers and the daemon test while
`DestinationClosed` is pinned only by the README contract needle.
`f1973fb7` moves the last copied shared-instance waiters into
`tests/support/await_connected.rs`, `learn_announce.rs` and
`await_activated.rs`, each taking a caller-supplied `within`, replacing
the copies in `tests/shared_instance_tunnel_default_relay_probe.rs`,
`tests/shared_instance_one_identity_two_clients_probe.rs` and
`tests/announce_admission_reconnect_probe.rs`; the one-identity probe
takes `wait_until_within` and its header takes the "same ordinal"
wording; and the relay probe cites `RNS/Transport.py:2400-2429`.
`3a95f2f3` gives the wake probe its third test: `Link::close()` then
`Link::request()` in one lock scope re-pends the link under a fresh id,
and the wait runs to `TimedOut` as it does after `restart()`, with the
probe header naming both re-pend paths. The same commit has the bridge
closed-before-activation test assert at least one path request from the
refresh, placed before the second link request, where it had asserted
exactly two; adds the lag-posture clause to the rustdoc of
`tests/support/learn_all.rs` and `announce_within.rs` (a lagged receiver
is skipped because an announce stream may legitimately lag); renames the
usage probe's local `learn_announce` to `expect_announce_within`, a
different helper from the support waiter of the old name; has the
`RecvError::Closed` arms of `closed_event_for.rs` and the concurrent probe
panic with "closed before the Closed event arrived" where the text had
said the stream remains open; has the `stop_daemon` asserts in the
daemon's admission
probe carry the daemon log; and has
`two_transport_shared_instance_probe10.rs` and `..._probe16.rs` read
`SHARED_INSTANCE_RECONNECT_RESYNTHESIZED_LINE`. `5338f85a` is a third
comment-only edit to `delivery.rs`: the `LinkEvent::Closed => continue`
arm names both re-pend paths, `Link::restart()` and `Link::request()` on
a closed link. `01bea0f6` adopts
`tests/link_activation_closed_repend_then_close_probe.rs`, written against
the contract alone: a link re-pended under the wait by `Link::request()` or
`Link::restart()` and then closed a second time, by hand or by a 2 s
establishment timeout, ends the wait with `ConnectionAborted` naming
`InitiatorClosed` or `Timeout` within the poll slice of a hand close and
within the maintenance tick plus the poll slice of a timeout close, not at
the caller's 60 s deadline; in the `Link::request()` cases the link id has
rotated out from under the waiter's event filter and the next event or
poll slice answers; the wake probe pins the first half of the same
exception. The CHANGELOG names it in the Pinned-by clause of the reread
bullet. `1052de05` iterates the buffer bytes in the two `Display` impls of
`crates/libs/rns-core/src/buffer.rs` (`OutputBuffer`, `StaticBuffer`): the CI
toolchain moved to clippy 1.100, whose `needless_range_loop` flags the index
loops; the hex output is unchanged. `7c698d6b` does the same in the transport
crate's twin module, `crates/libs/rns-transport/src/buffer.rs`.
`5deddb8a` follows cargo 1.100's target layout, which keeps every unit's output under
`target/<profile>/build/<crate>/<hash>/out` and runs test executables from there:
the compile-fail harness in `tests/support/compile_fail.rs` finds the profile root
as the nearest ancestor owning `build/` or `deps/`, passes one `-L` per directory
holding an rlib, rmeta or proc-macro dylib, and searches the `rns_transport` rlib
across them (its five includers rename `deps_dir` to `artifact_root`); the
lxmf-cli test-binary lookups find the root the same way; `b47c8656` makes those
lookups key on the `build` directory too, as cargo 1.100 writes no `deps` at all.

Fork commits `4e5ab382`, `f19bf251`, `0d6654cb`, `a7611163` and `bd1a06c1`:
release 0.18.2. The first bumps the crate version to 0.18.2 at every
manifest and consumer-snippet site (`Cargo.toml`,
`crates/libs/rns-transport/Cargo.toml`, `crates/apps/reticulumd/Cargo.toml`,
`crates/apps/rns-tools/Cargo.toml`, the snippet in
`crates/libs/rns-transport/README.md` and `docs/getting-started.md`) and in
`Cargo.lock` and `crates/libs/rns-transport/fuzz/Cargo.lock`, and retargets
the two version pins in `crates/apps/reticulumd/tests/fork_publish_contract.rs`
to `0.18.2`; the root `VERSION` file stays. The
second adds the 0.18.2 paragraph to the `## Patch list` of
`crates/libs/rns-transport/README.md`, folding it into the intro sentence
and leaving the 0.18.1 block as a standalone paragraph with its bullets
unchanged; its seven bullets are the tunnel opt-in and the same-identity
collision it answers, the one link request, the fail-fast activation wait,
shared-instance announce admission with the 1.5.2 limiter constants, the
Python-in-the-loop two-clients proof, the test-only hygiene, and the
consumer note (pin 0.18.2, nothing to opt into, a wait on a closed link
fails fast). The third promotes `## Unreleased` to `## 0.18.2 - 2026-11-16`
in the crate `CHANGELOG.md` with a version bullet at the head of
`### Changed` (the announce field, the patch-bump reasoning with no
`### Breaking` as every change is additive API a consumer need not opt into
or a default-behaviour correction toward Python RNS, the
`cargo semver-checks` result of 0 findings against `v0.18.1` with the gate
that runs it, `tools/scripts/semver-major-findings-check.sh
coyote-rns-transport-v0.18.1 0`, and the contract tests that pin the
release) and a restated test-only bullet for the release docs contract
parts naming all eleven; it retargets the promotion-sensitive pins to the
literal 0.18.2 label:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
expects the full-hash contract to cover `0.18.2`, `0.18.1`, `0.18.0`,
`0.17.0`, `0.16.0` and `0.15.1` with no `Unreleased` label and the
bullet-cite contract the same six, and
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs`
gains a 0.18.2 twin
(`readme_patch_list_opens_with_the_0_18_2_block_and_keeps_the_0_18_1_paragraph`)
asserting that the 0.18.2 block opens the list, the 0.18.2, 0.18.1, 0.18.0
order and the 0.18.2 items, while the 0.18.1 test
(`readme_patch_list_keeps_the_0_18_1_block_above_the_0_18_0_paragraph`)
keeps its order and its needles through a shared const; it demotes the
first-release-heading assertion out of
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_1_probe.rs`,
which keeps its date pin; and it adds
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_2_probe.rs`,
included from `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`,
which pins the heading date and its place as the first release heading,
the subsection set `### Added`, `### Changed`, `### Fixed` and nothing else
(so no `### Breaking`), the opt-in builder under `### Added`, the
single-request and fail-fast bullets under `### Changed` by their opening
words, the patch digit and semver sentence of the version bullet, the two
`### Fixed` bullets by their opening words, and the README patch-list
order. The fourth adds
`ledger_0_18_2_attributes_the_two_reconnect_arm_probes_to_both_patches` to
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`,
pinning the `tunnel opt-in, run hygiene` cells of the two reconnect-arm
probe rows; widens `TIMEOUT_CLOSE_BOUND` in
`crates/libs/rns-transport/tests/link_activation_closed_repend_then_close_probe.rs`
to 4 s of slack after the 2 s establishment timeout, starts the re-pend
clock before the lock that re-pends and says that any event wakes the
reread; and has the README's one-link-request bullet call the removed
constant private. The fifth has the re-pend probe's `TIMEOUT_CLOSE_BOUND`
comment say the 4 s is slack after the 2 s establishment timeout, looser
than the sibling's 4 s total measured from link creation, gives the
restart twin the `close_reason` assert its request twin makes, guards the
0.18.2 probe's first-bullet read with `first()`, rewords the 0.18.1 probe's
order pin rustdoc for the demoted block, and restores the two-mode
sentence to the full-hash label pin's rustdoc. The ledger commits that
cite the five commits above touch only this file and the crate
`CHANGELOG.md`.

## 0.18.1 (upstream 0.14.0)

Every file changed since the `0.18.0` release and the patch each change
belongs to. Patch ids: L1 is smoke ports, M1 is dial log, M2 is connect
counter, M3 is batch hygiene. The `smoke ports` patch is fork commits
`3eeff0e7` and `91113899`. The `dial log` patch is fork commits `b42bb758`,
`2f5f4456` and `e18dc0d9`. The `connect counter` patch is fork commits
`f5364b3d`, `19e78108`, `bf3433a3`, `55bc9720`, `0519d338` and `3ca7f727`.
The `batch hygiene` patch is fork commits `224da262`, `ede00f4c`,
`81947745`, `d607fd51`, `4cfe7649` and `811fe217`. The `Python-in-the-loop
connect count interop` patch carries no other id and is fork commits
`e18dcc2b`, `4630ce11`, `d0a47981` and `f42185b7`. The `release 0.18.1`
patch carries no other id and is fork commits `970effab`, `05b7fd8b`,
`559e28cd`, `053a23de`, `9782e586`, `8563a616`, `15725d60` and `8768b905`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | release 0.18.1 |
| `Cargo.toml` | release 0.18.1 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.18.1 |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | smoke ports, release 0.18.1 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | smoke ports, release 0.18.1 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmd_smoke_free_ports_probe.rs` | smoke ports |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmd_smoke_free_ports_probe2.rs` | smoke ports |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmd_smoke_free_ports_probe3.rs` | smoke ports |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release 0.18.1 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/crate_readme_sections.rs` | dial log, connect counter, batch hygiene, Python-in-the-loop connect count interop |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | release 0.18.1 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_1_probe.rs` | release 0.18.1 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs` | connect counter |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | Python-in-the-loop connect count interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_connect_count.rs` | Python-in-the-loop connect count interop, release 0.18.1 |
| `crates/apps/rns-tools/Cargo.toml` | release 0.18.1 |
| `crates/apps/rns-tools/src/bin/shared/rnstatus.rs` | connect counter |
| `crates/apps/rns-tools/tests/rnpath_cli.rs` | batch hygiene |
| `crates/apps/rns-tools/tests/rnprobe_cli.rs` | batch hygiene |
| `crates/apps/rns-tools/tests/rnsd_cli.rs` | batch hygiene |
| `crates/apps/rns-tools/tests/rnstatus_cli.rs` | connect counter |
| `crates/libs/rns-transport/CHANGELOG.md` | dial log, connect counter, batch hygiene, Python-in-the-loop connect count interop, release 0.18.1 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.18.1 |
| `crates/libs/rns-transport/README.md` | dial log, connect counter, batch hygiene, Python-in-the-loop connect count interop, release 0.18.1 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.18.1 |
| `crates/libs/rns-transport/src/iface.rs` | dial log, batch hygiene |
| `crates/libs/rns-transport/src/iface/dial_log.rs` | dial log |
| `crates/libs/rns-transport/src/iface/local.rs` | dial log, connect counter |
| `crates/libs/rns-transport/src/iface/tcp_client.rs` | dial log, connect counter, batch hygiene |
| `crates/libs/rns-transport/src/iface_parts/interfacemanager.rs` | connect counter |
| `crates/libs/rns-transport/src/iface_parts/interfacemanager_events.rs` | connect counter, batch hygiene |
| `crates/libs/rns-transport/src/iface_parts/txmessagetype.rs` | connect counter |
| `crates/libs/rns-transport/src/transport/core_parts/interface_events.rs` | connect counter, batch hygiene |
| `crates/libs/rns-transport/tests/dial_failure_events_api.rs` | dial log, batch hygiene |
| `crates/libs/rns-transport/tests/dial_give_up_needle_probe.rs` | release 0.18.1 |
| `crates/libs/rns-transport/tests/dial_give_up_prune_probe.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/dial_give_up_text_probe.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/dial_log_cadence_probe.rs` | dial log, batch hygiene |
| `crates/libs/rns-transport/tests/dial_log_status_probe.rs` | dial log, batch hygiene |
| `crates/libs/rns-transport/tests/dial_log_text_probe.rs` | connect counter, batch hygiene |
| `crates/libs/rns-transport/tests/interface_connect_count_api.rs` | connect counter, batch hygiene |
| `crates/libs/rns-transport/tests/interface_connect_count_carrier_probe.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/interface_connect_count_kiss_carrier_probe.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/interface_connect_count_lag_probe.rs` | connect counter, batch hygiene |
| `crates/libs/rns-transport/tests/interface_connect_count_probe.rs` | connect counter, batch hygiene |
| `crates/libs/rns-transport/tests/support/accept_within.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/attempt_number.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/await_kind.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/close_orderly.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/recv_failures.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/recv_within.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/spawn_plain_client.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/wait_for_count.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/wait_until.rs` | batch hygiene |
| `docs/fork/PATCHSET.md` | smoke ports, dial log, connect counter, batch hygiene, Python-in-the-loop connect count interop, release 0.18.1 |
| `docs/getting-started.md` | release 0.18.1 |
| `tools/scripts/python-lxmd-rust-lxmd-smoke.sh` | smoke ports |

Fork commits `3eeff0e7`, `91113899`: L1, smoke ports. No library behaviour
changes.
`tools/scripts/python-lxmd-rust-lxmd-smoke.sh` used to derive its five
listener ports from the shell pid (`42430 + $$ % 1000` and friends), so on a
busy CI runner the Rust lxmd RPC port could already be taken and `reticulumd`
panicked at its RPC listener bind. `3eeff0e7` replaces the five defaults with
one `free_loopback_ports` helper: a single Python invocation binds every
socket on `127.0.0.1:0` before reporting any port, so the defaults are
pairwise distinct; each default is used only when the caller has not
exported the variable, so tests and HIL runs that pin ports keep them; and
the two Python control ports are OS-assigned in their own right instead of
offsets of the shared-instance port. Pinned by
`lxmd_smoke_free_ports_probe.rs` (included from `fork_publish_contract.rs`):
no pid arithmetic in the script, the helper's bind loop finishes before its
one print, the helper is defined once and named on exactly one other line,
the call that asks for five ports, five distinct ports, and no default reads
another port variable.
`lxmd_smoke_free_ports_probe2.rs` (included from the same root) runs the
script's prologue under bash and checks the five defaults are free,
pairwise-distinct loopback ports, that exported ports survive verbatim, that
the control ports no longer follow the shared-instance port, and that a
missing Python stops the run. `lxmd_smoke_free_ports_probe3.rs` (included
from the same root) starts the real `reticulumd` on the RPC address the
prologue derives and checks it comes up listening there, and starts it on a
loopback port another process holds and checks it still exits non-zero
naming the RPC listener bind. The same commit extends the full-hash ledger
pin in `ledger_contract.rs` to this reopened `Unreleased` section beside the
released ones. `91113899` moves `lxmd_smoke_free_ports_probe2.rs`'s pinned
shared-instance port from `40000`, inside Linux's `32768`-`60999` ephemeral
range where an OS-picked control port could land on an offset by chance, to
`7000`, and tightens `lxmd_smoke_free_ports_probe.rs` from counting the
literal `free_loopback_ports 5)` once to requiring exactly one line that
names the helper outside its definition, so a second call asking for another
count fails the pin.

Fork commits `b42bb758`, `2f5f4456`, `e18dc0d9`: M1, dial log.
The TCP and local unix clients used to warn on every failed connect
attempt, one line per `reconnect_wait` for as long as the peer stayed down.
The new `pub(crate) mod dial_log`
(`crates/libs/rns-transport/src/iface/dial_log.rs`, declared in
`src/iface.rs`) holds a `DialAttempts` counter and `DIAL_WARN_STRIDE`
(30). `TcpClient::spawn` (`src/iface/tcp_client.rs`) and
`LocalUnixClient::spawn` (`src/iface/local.rs`) record each failed attempt
on it and log the failed-connect line at the level it picks: warn on the
first failed attempt since the last established stream, whenever the
failure kind changes, and on every 30th attempt; debug between. Each line
keeps its prefix (`couldn't connect to <endpoint>: <text>`,
`couldn't connect local unix client <endpoint>: <error>`) and ends in
` (attempt N)`. N counts the consecutive failed `connect()` attempts since
the last established stream and is cleared at the success arm, before the
TCP client's `MIN_STABLE_CONNECTION` proves the stream, so it is not
`TcpRuntimeStatus::reconnect_attempts`, which the short-stream path bumps
without a failed connect; a flapping peer re-arms the cadence at every
connect. The connect info line gains ` after N failed attempt(s)` when
N > 0. `DialFailed` events, the dial-failure channels, `mark_reconnecting`
and `last_error` are untouched and still fire or record on every attempt.
Python logs every failed attempt at debug
(`RNS/Interfaces/TCPInterface.py:288`,
`RNS/Interfaces/LocalInterface.py:159-167`); the divergence is listed in
the crate README. Pinned by the `dial_log.rs` unit tests (first failure
warns, same kind debugs through attempt 29, a change of kind warns at once,
attempts 30 and 60 warn, `connected()` returns the cleared count and
re-arms) and by `tests/dial_failure_events_api.rs`:
`tcp_client_warns_once_then_debugs_until_a_connect_names_the_failed_attempts`,
`local_unix_client_warns_once_then_debugs_until_a_connect_names_the_failed_attempts`,
`local_unix_client_warns_again_when_the_failure_kind_changes`, and the
retargeted `tcp_client_reports_refused_dials_until_a_listener_binds_the_port`
(two refused attempts log one warn and at least one debug). The crate
CHANGELOG gains a `## Unreleased` / `### Changed` bullet and the README its
shared-instance paragraph and Known divergences entry.
`2f5f4456` adds two unit pins to `dial_log.rs` that the first commit
left without a failing case: a `DialAttempts` built with a kind already
recorded and a zero count still warns on its first failure (so the
first-attempt arm is pinned apart from the kind-change arm), and
`connected()` forgets the last kind along with the count. It adds
`crates/libs/rns-transport/tests/dial_log_cadence_probe.rs`, four black-box
tests driving a peer that accepts once, drops the stream at once and goes
away again: for both clients the second run of failures warns again at
attempt 1 with the next line at debug numbered 2, and each connect line's
count equals exactly the failures that preceded it (the unix twin unlinks
the socket file so the renewed failures keep the `NotFound` kind and the
second warn cannot be the kind-change arm); and when a listener is already
up the connect line is byte-for-byte `connected to <endpoint>` or
`connected to local unix client <endpoint>` with no failed line at all. The
same commit qualifies the cadence wording in the `DIAL_WARN_STRIDE` rustdoc
and the CHANGELOG bullet (the once-a-minute figure holds for a peer that
refuses at once; a dial that only times out adds the connect timeout to
every cycle) and names both connect-line forms in the README's
shared-instance paragraph.
`e18dc0d9` pins the stride outside the unit tests and tightens two
fixtures. `tests/dial_failure_events_api.rs` gains
`tcp_client_warns_again_on_the_thirtieth_failed_attempt`, which drives 30
refused TCP dials and asserts attempt 30 warns again with attempts 2 to 29
at debug; the unix warns-once twin checks the unchanged prefix as the TCP
twin does; and the kind-change fixture binds and drops its listener on a
staging path and renames it into place, so a dial can no longer succeed
into the listener's own bind-to-close window and clear the count.
`crate_readme_sections.rs` of the reticulumd `fork_release_docs_contract`
gains `dial_warn_stride_docs_name_the_source_literal`, which reads the
`DIAL_WARN_STRIDE` literal from `dial_log.rs` and requires the README
register row, the README shared-instance paragraph and the CHANGELOG bullet
to name that stride, and the bullet and the rustdoc to name the 150 s
cadence of the clients' 5 s default, which the same commit adds to the
bullet beside the 2 s figure. `tests/dial_log_status_probe.rs` (adopted)
reads the TCP runtime status after debug-level attempts, so
`reconnect_attempts` and `last_error` are pinned to move on every attempt,
and drives the `Timeout` arm against TEST-NET-1 through the same cadence
and count. The cadence probe's check of the line after each warn is
unconditional. `tests/dial_log_text_probe.rs` (adopted with the connect
counter commits) compares each failed line in full against the unchanged
prefix, the bare OS error text a plain `std` connect against the same
endpoint yields, and ` (attempt N)`, for the TCP client against a closed
loopback port and the unix client against a missing path, and pins the TCP
`last_error` to that same text with no attempt suffix.

Fork commits `f5364b3d`, `19e78108`, `bf3433a3`, `55bc9720`, `0519d338`,
`3ca7f727`: M2, connect counter.
Nothing counted how many streams a stream client had established, so a
watcher that fell behind on `interface_events()` and read
`RecvError::Lagged` could not tell whether a reconnect had happened in the
gap. `InterfaceChannel` (`src/iface_parts/txmessagetype.rs`) gains a
private `connected_streams: Arc<AtomicU64>` minted beside `online` (the
two travel together as a private `CarrierState`, the shape `IfacRuntime`
already uses for the IFAC trio); the manager's record
(`src/iface_parts/interfacemanager.rs`) clones it the way it clones
`online`, and `register_virtual_iface` shares the host's. `TcpClient::spawn`
(`src/iface/tcp_client.rs`) and `LocalUnixClient::spawn`
(`src/iface/local.rs`) `fetch_add` it immediately before they publish
`InterfaceEventKind::Connected`, pre-supplied-stream clients included.
Reads: `InterfaceManager::connected_streams(&address) -> Option<u64>`
(`src/iface_parts/interfacemanager_events.rs`) and
`Transport::interface_connect_count(&iface) -> Option<u64>`
(`src/transport/core_parts/interface_events.rs`), `None` once no manager
record carries the address: never minted, built with
`InterfaceChannel::new`, or already stopped and pruned.
`TcpRuntimeStatus` is an all-pub constructible struct, so it is
untouched; the TCP read hangs off `TcpClient` and `TcpRuntimeStatusHandle`
instead, which carry a clone of the client's own counter that `spawn` bumps
beside the channel's: `TcpRuntimeStatusHandle::connected_streams()` and a
`"connected_streams"` key that one private helper merges into the JSON of
both `TcpClient::runtime_status_json` and `TcpRuntimeStatusHandle::to_json`.
`rnstatus-rs` (`crates/apps/rns-tools/src/bin/shared/rnstatus.rs`) appends
`connects=N` to its TCP summary when the key is present. Python keeps only
a per-burst local `attempts` in its reconnect loop
(`RNS/Interfaces/TCPInterface.py:270-298`); the divergence is listed in the
crate README. `19e78108` adds `tests/interface_connect_count_api.rs` (a
plain `TcpClient` reads `Some(0)` before its listener accepts and `None`
for an unminted address, `Some(1)` by the time a subscriber that predates
the spawn reads the first `Connected`, `Some(2)` after an orderly drop and
the redial, the status handle agreeing at each step; the pre-spawn
`runtime_status_json()` equals the handle's JSON; the shared instance goes
`Some(1)` to `Some(2)` across a server-side drop; the unix client goes 0,
1, 2; a manager reads `None` for a channel built with
`InterfaceChannel::new`), extends the `tcp_client.rs` status JSON pins with
the key (0 for a client that never connected, 1 for one built from a
pre-supplied stream, N for a storm of N short streams), extends one
`rnstatus_cli.rs` fixture with `connected_streams` and pins `connects=5`,
and adopts `tests/dial_log_text_probe.rs`, which pins the dial log patch. The
same commit hardens `rnstatus_help_exposes_rpc_options` in
`rnstatus_cli.rs`: it scrubs `CLICOLOR_FORCE` and sets `NO_COLOR=1` so
clap renders plain help, because a shell that exports `CLICOLOR_FORCE=1`
styles the text and the pre-existing substring pins fail under it. The
crate CHANGELOG gains an `### Added` bullet and the README a paragraph
after `interface_events()` and a Known divergences entry. `bf3433a3`
adopts `tests/interface_connect_count_probe.rs`: a `TcpServer`'s accepted
peer counts its pre-supplied stream on its own record while the listening
interface stays at `Some(0)`; a virtual interface reads its host's count
`Some(0)`, `Some(1)`, `Some(2)`; two sibling clients keep separate counts;
a stopped interface reads `None` while a status handle that outlives it
keeps the last count. `55bc9720` sharpens the prose: the rustdoc twins,
the README paragraph and the CHANGELOG bullet state the `None` cases as
above and that a pre-supplied-stream client counts its stream though it
publishes no `Connected`; `TcpRuntimeStatusHandle::connected_streams`
notes that the count and the mutex-backed fields are read independently,
so a `to_json()` taken mid-connect can show `connected` with the count
one behind; the comment at the two `fetch_add`s states the channel's
counter moves first; the `rnstatus_cli.rs` help test names
`CLICOLOR_FORCE` and `NO_COLOR` precedence and drops the inert
`FORCE_COLOR` removal; the in-crate `rnstatus.rs` fixture pins
`connects=5` like its integration twin. `0519d338` makes the private JSON
merge helper in `src/iface/tcp_client.rs` fail loudly: `to_json` always
builds an object, so a non-object result is an impossible state and now
panics with `unreachable!` instead of silently leaving the
`"connected_streams"` key out. `3ca7f727` adopts
`tests/interface_connect_count_lag_probe.rs` (an idle subscriber overflows
the 1024-slot broadcast across 400 accept-and-drop cycles, reads
`RecvError::Lagged`, and two count reads taken either side of the gap show
the reconnects the dropped events would have, while the stream still
delivers a `Connected` from the retained tail), adds the unix server twin to
`tests/interface_connect_count_probe.rs` (a `LocalUnixServer`'s accepted
peer counts its pre-supplied stream on its own record with no event
published, the listener stays `Some(0)`), rows the three new public
methods in the request-layer rustdoc contract and pins the README
paragraph, register row and CHANGELOG bullet in `crate_readme_sections.rs`,
where a twins test also holds the two rustdocs, the README and the bullet
to the same "only `TcpClient` and `LocalUnixClient` move the count"
wording, states that every other manager-spawned interface, the I2P
interface included, reads `Some(0)` and that the JSON key is always
present, and extends the `rnstatus_cli.rs` passthrough fixture and assert.

Fork commits `224da262`, `ede00f4c`, `81947745`, `d607fd51`, `4cfe7649`,
`811fe217`: M3, batch hygiene. No library behaviour changes; one log line's
wording moves.
`224da262` hoists the pure helpers the dial-log and connect-count test
binaries each carried a copy of into one-helper files under
`crates/libs/rns-transport/tests/support/`, included by the binaries that
use them: `attempt_number.rs`, `recv_within.rs` and `recv_failures.rs` (the
interface-checking form, whose 3 s deadline the api and cadence binaries
now share in place of their 2 s one) for
`tests/dial_failure_events_api.rs`,
`tests/dial_log_cadence_probe.rs`, `tests/dial_log_status_probe.rs` and
`tests/dial_log_text_probe.rs`, whose capture logger and the readers of its
per-binary store stay where they were; `wait_until.rs`,
`wait_for_count.rs`, `await_kind.rs` (the predicate form),
`accept_within.rs`, `close_orderly.rs` and `spawn_plain_client.rs` (taking
the reconnect wait) for `tests/interface_connect_count_api.rs`,
`tests/interface_connect_count_probe.rs` and
`tests/interface_connect_count_lag_probe.rs`. The same commit adopts
`tests/interface_connect_count_carrier_probe.rs` (a UDP carrier reads
`Some(0)` for as long as it lives and `None` once `stop_interface` removed
it), retrofitted to the shared helpers rather than carrying its own copies,
tightens the lag probe's bound on `Lagged` to one event of slack (the
`Connected` that follows the count's move), names the server-side
`Transport` of `tests/interface_connect_count_probe.rs` `server_transport`,
has the `rnpath_cli.rs`, `rnprobe_cli.rs` and `rnsd_cli.rs` help tests clear
`CLICOLOR_FORCE` and set `NO_COLOR` like `rnstatus_cli.rs`, and has
`crate_readme_sections.rs` derive the default
cadence needle from `DEFAULT_RECONNECT_WAIT` in `src/iface/tcp_client.rs`,
checking `src/iface/local.rs` agrees, in place of the literal, drop the bare
`Some(0)` README needle the "for as long as it lives" one subsumes and
replace the bare `None` needle with the "`None` once no record" one.
`ede00f4c` lists the KISS carriers among the interfaces that read `Some(0)`
for life at the four wording twins (README, the CHANGELOG bullet, the two
rustdocs), names `TcpClient` and
`LocalUnixClient` in the README dial cadence row in place of "a stream
client", adds the `max_reconnect_tries` give-up clause to the
`interface_connect_count` rustdoc, has the TCP client's give-up error line
read `failed attempt(s)` like its connect line, and orders `dial_log`
alphabetically among the `src/iface.rs` modules. `81947745` adopts
`tests/dial_give_up_text_probe.rs` (a client with a budget of 1 that only
reads refused logs exactly one give-up line in the `failed attempt(s)` form
with N above the budget and keeps `Some(0)` until `Transport::stop` prunes
it; a client that connected once and then gives up keeps `Some(1)`), copies
the give-up clause into the README paragraph and the CHANGELOG bullet, has
`crate_readme_sections.rs` pin the README cadence row's two clients, the
carrier list across the four twins, the give-up clause across the README,
the bullet and the transport getter's rustdoc, and the bullet's new
Pinned-by cites, finishes the carrier probe's retrofit to `accept_within.rs`
and `spawn_plain_client.rs`, has the `await_kind.rs` doc name the skipped
`Lagged` and the `recv_failures.rs` doc name its 3 s deadline.
`d607fd51` corrects that clause at its three twins: giving up cancels the
interface's stop token and the manager's next cleanup pass (every send,
and the announce job's one-second tick) drops cancelled records, so the
read goes `None` within about a second with no `stop` call; the give-up
probe reads the count right after the give-up line as `Some(n)` or already
`None`, polls for the prune, checks `stop` leaves it there, and gains the
short-stream give-up site (a budget of 0 spent by a stream dropped at once,
`after 1 failed attempt(s)`); `crate_readme_sections.rs` derives the
"5 s default" needle beside the cadence; and the carrier probe's header
quotes only the pinned rule clause. `4cfe7649` adopts
`tests/dial_give_up_prune_probe.rs` (the give-up record is an error-level
record whose N is the budget plus one; one `Transport::send_packet` after
the give-up line is enough for the next count read to be `None`) and
`tests/interface_connect_count_kiss_carrier_probe.rs` (a
`KissTcpClientInterface`, which dials and establishes streams without being
a `TcpClient`, reads `Some(0)` across a first stream and a redial, beside a
sibling `TcpClient` at `Some(1)`, and `None` once `stop_interface` removed
it); has the docs contract squash the connect-count README and CHANGELOG
needles; gives `close_orderly.rs` role-neutral peer wording and
`recv_within.rs` a doc naming its 2 s deadline; and adds per-test summaries
to the carrier probe. `811fe217` makes a `TcpClient` the subject of the
give-up clause at its three twins, since only it has `max_reconnect_tries`,
names the cleanup pass as the announce job's 1 s tick and has
`crate_readme_sections.rs` read that literal from
`INTERVAL_ANNOUNCES_RETRANSMIT` in `src/transport/mod.rs`; the give-up
probes paraphrase the clause instead of quoting it, and `accept_within.rs`
and `wait_until.rs` gain item docs.

Fork commits `e18dcc2b`, `4630ce11`, `d0a47981`, `f42185b7`: Python-in-the-loop
connect count interop. A Python rnsd (RNS 1.5.2) is the shared instance on a
free TCP port, and this crate attaches to it as a local client the way a second
Python program does (`RNS/Reticulum.py:420-441`):
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_connect_count.rs`,
included from `crates/apps/reticulumd/tests/python_channel_interop.rs`,
attaches with a 50 ms reconnect wait, disconnect reasons and state events,
reads `Transport::interface_connect_count(shared_instance())` as `Some(1)`
after `Connected` and `None` for a random address, kills rnsd, reads
`DisconnectedWithReason`, `Connecting` and at least three `DialFailed`
while the count stays `Some(1)` and the captured dial log for that endpoint
holds exactly one warn ending `(attempt 1)` with the rest at debug (the
binary installs a capture `log::Log` for it, its first; Python has no
counter and logs each failed dial at `LOG_DEBUG`,
`RNS/Interfaces/TCPInterface.py:288`, `RNS/Interfaces/LocalInterface.py:167`),
respawns rnsd on the same config dir and port (the listener sets
`SO_REUSEADDR` on non-Windows hosts,
`RNS/Interfaces/LocalInterface.py:46-49`, so the rebind is immediate) and
reads `Connected`, `Some(2)` and one info line
`connected to <endpoint> after N failed attempt(s)` with N at least the
`DialFailed` read; the section's Python-in-the-loop proof rows. The same
commit adds the sentence naming the proof to the README
`interface_connect_count` paragraph. The second commit has
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/crate_readme_sections.rs`
require that README sentence name the part, the part's name and the two Python
references in the connect-counter CHANGELOG bullet, and the part's name in
the dial-log bullet, the way the `0.18.0` section pinned its interop proof;
the part's capture logger runs at debug, the lowest level any of its
assertions read, and empties its store before the attach. The third commit
has the part snapshot the dial log right after the third `DialFailed` and
judge the cadence over the first `DialFailed`-many lines, so a slow host
that reaches the thirtieth redial before the read cannot add the stride's
second warn to the proof, and has the two part-name pins carry the words
beside the name in their own bullet, since both bullets share the
`## Unreleased` section the pins read. The fourth commit has the capture
logger store a record only while the run has it armed, reading from a mark
taken after the first `Connected` and disarming with the level filter off
before the teardown, so the binary's other tests keep nothing when they
share the process; it scopes the dial-log CHANGELOG bullet and the README
sentence to the cadence over the first three or more redials the part
reads, in the same words, which `crate_readme_sections.rs` requires of
both, and cites the listener's `SO_REUSEADDR` as `:46-49`, the non-Windows
branch, in the connect-counter bullet, the part's rustdoc and here.

Fork commits `970effab`, `05b7fd8b`, `559e28cd`, `053a23de`, `9782e586`,
`8563a616`, `15725d60` and `8768b905`: release 0.18.1. The first bumps the
crate version to 0.18.1 at every manifest and consumer-snippet site
(`Cargo.toml`,
`crates/libs/rns-transport/Cargo.toml`, `crates/apps/reticulumd/Cargo.toml`,
`crates/apps/rns-tools/Cargo.toml`, the snippet in
`crates/libs/rns-transport/README.md` and `docs/getting-started.md`) and in
`Cargo.lock` and `crates/libs/rns-transport/fuzz/Cargo.lock`; the root
`VERSION` file stays. The second adds the 0.18.1 paragraph to the
`## Patch list` of `crates/libs/rns-transport/README.md`, folding it into
the intro sentence and leaving the 0.18.0 block as a standalone paragraph
with its bullets unchanged. The third promotes `## Unreleased` to
`## 0.18.1 - 2026-11-03` in the crate `CHANGELOG.md` with a version bullet
at the head of `### Changed` (the announce field, the patch-bump reasoning
with no `### Breaking` as every change is additive API a consumer need not
opt into or a log-line change, the `cargo semver-checks` result of 0
findings against `v0.18.0` with the gate that runs it, and the contract
tests that pin the release), a restated test-only bullet for the release
docs contract parts naming all ten, and a CI-only bullet for the lxmd smoke
script's free loopback ports; it retargets the promotion-sensitive pins to
the literal 0.18.1 label:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
expects the full-hash contract to cover `0.18.1`, `0.18.0`, `0.17.0`,
`0.16.0` and `0.15.1` with no `Unreleased` label and the bullet-cite
contract the same five, the two version pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` read `0.18.1`, and
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs`
gains a 0.18.1 twin
(`readme_patch_list_opens_with_the_0_18_1_block_and_keeps_the_0_18_0_paragraph`)
asserting that the 0.18.1 block opens the list, the 0.18.1, 0.18.0, 0.17.0
order and the 0.18.1 items, while the 0.18.0 test
(`readme_patch_list_keeps_the_0_18_0_block_above_the_0_17_0_paragraph`)
keeps its order and its needles through a shared const; and it adds
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_1_probe.rs`,
included from `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`,
which pins the heading date and its place as the first release heading,
the subsection set of a patch release (`### Added` then `### Changed` and
nothing else, so neither `### Breaking` nor `### Fixed`), the connect-count
getter and the `"connected_streams"` status key under `### Added`, the
failed-connect bullet found by its opening words carrying `DIAL_WARN_STRIDE`
and ` (attempt N)`, the patch digit and semver sentence of the version
bullet, the one `- No library behaviour change (CI):` bullet naming the lxmd
smoke script, its `127.0.0.1:0` bind and the probe that pins it, and the
README patch-list order. The
fourth adopts `crates/libs/rns-transport/tests/dial_give_up_needle_probe.rs`
(`one_needle_matches_the_connect_line_and_the_give_up_line`: of every line
a `TcpClient` logs for its endpoint exactly two end in ` failed
attempt(s)`, the info connect line and the error give-up line, and the
give-up count is the budget plus one after a stream dropped before
`MIN_STABLE_CONNECTION`;
`give_up_record_is_pruned_within_about_a_second_of_the_line`: the transport
reads `None` for the client within about a second of the give-up line with
no call made) and cites it from the give-up bullet of the crate
`CHANGELOG.md`. The fifth has
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_connect_count.rs`
disarm its capture logger from a drop guard bound before the rnsd child
guard, so a run that panics leaves the binary's logger off for the tests
that follow as the happy path does, and says so in the test-helpers bullet
of the crate `CHANGELOG.md`. The sixth tightens
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_1_probe.rs`
to the pins listed above: the subsection set is asserted as a whole where
only the first name and the absence of `### Breaking` were, the cadence pin
reads the failed-connect bullet alone where the version bullet's mention of
the cadence used to satisfy it, the status-key needle is the quoted key
rather than the getter name, and the CI-only bullet gains its pin; it also
rewords the full-hash label pin's rustdoc in
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
to name the newest released section without a version literal. The seventh
scopes the Python-in-the-loop bullet of the 0.18.1 block in
`crates/libs/rns-transport/README.md` to the claim the test makes, exactly
one warn over the first three or more redials while rnsd is down, since
`DIAL_WARN_STRIDE` warns again on a longer outage, and names
`tests/dial_give_up_needle_probe.rs` among the `wait_until` and
`accept_within` consumers in the test-helpers bullet of the crate
`CHANGELOG.md`. The eighth folds the arming into `ArmedCapture::arm()` in
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_connect_count.rs`,
so the guard establishes the state it undoes, and has `arm_capture` and
`disarm_capture` take the record mutex poison-tolerantly, so the disarm
running from `Drop` during an unwind cannot abort the binary; and in
`crates/libs/rns-transport/tests/dial_give_up_needle_probe.rs` it asserts
that the refused dials before and after the short stream total exactly the
budget, since every refused dial logs its line before the give-up check and
the short stream is counted without one, and replaces the `rsplit` whose
`None` arm could not fire in `trailing_count` with `rsplit_once`. The
ledger commits that cite the eight commits above touch only this file.

## 0.18.0 (upstream 0.14.0)

Every file changed since the `0.17.0` release and the patch each change
belongs to. Patch ids: K1 is outcome tracker, K2 is response cap, K3 is ledger
contracts, K4 is destination resolve, K5 is reject cadence, K6 is link proof
strategy, K7 is dial failures, K8 is disconnect reasons, K9 is interface
events, K10 is batch hygiene. The `outcome tracker` patch is fork commits
`c3a317d7`, `ca32feac`, `223cdd80`, `716fb2be`, `d3b234e6` and `d36f65df`; the
`response cap` patch is fork commits `355a0ddf`, `ca32feac`, `223cdd80`,
`716fb2be`, `f43321f4`, `9eb35226`, `d3b234e6`, `d36f65df`, `813f421a`,
`2aca9568`, `6fef8927`, `ac5a81ae` and `f9751b59`; the `ledger contracts`
patch is fork commit `ca32feac`; the `destination resolve` patch is fork
commits `3136f1bf`, `d36f65df`, `813f421a`, `2aca9568`, `79308556`,
`6fef8927`, `ac5a81ae`, `f9751b59` and `402598e3`; the `reject cadence` patch
is fork commits `265d6929`, `d36f65df`, `813f421a`, `6fef8927`, `ac5a81ae` and
`f9751b59`; the `link proof strategy` patch is fork commits `8e47a675`,
`1a9e25c4`, `92346ece`, `e0a2feae`, `2624206e`, `ecf809d6`, `ac841458`,
`c38e6b22`, `e8cda738`, `4ed2ebec`, `95ae6d37`, `fdf40d01`, `94c27a5c`,
`1779c8c8`, `3be3b15c`, `719067c4`, `07e98279`, `a02ba4b7`, `bcee2bff` and
`7cba2066`; the `dial failures` patch is fork commits `61429992`, `874c871b`,
`aa6d2fac`, `593fa930`, `7fbd176e`, `7eab8566`, `c492846d`, `9a13ade9`,
`74279dfb`, `b0635aea`, `8fc49d91`, `dd31f874`, `59b0ee7c`, `986dca4a`,
`5188138e`, `8f348131`, `9c0bb5c6` and `b68ef92c`; the `disconnect reasons`
patch is fork commits `45bcadfc`, `fdfa83dd`, `f45595c5`, `b819ab22`,
`bb247215`, `0a8f5cf8`, `cc5c3092`, `3ab8f323`, `200b8810`, `b86af8d6`,
`272c3f2c`, `a1241d2f`, `e07d20d2`, `0d5f60da`, `9c2d173c` and `14893a3f`; the
`interface events` patch is fork commits `8378165f`, `806facd1`, `441dd699`,
`17706293`, `024555a6`, `5f523d82`, `16fbb720`, `0f040752`, `8f128436`,
`f80c4323` and `57fdf117`; the `batch hygiene` patch is fork commits
`27dad245`, `2935b5db`, `62554a8c`, `d55a4f0e`, `1bc1e388` and
`7752a883`; the `Python-in-the-loop link proof strategy interop` patch
carries no other id and is fork commits `92346ece`, `2624206e`, `ac841458`
and `4ed2ebec`, also `link proof strategy` commits; the `release 0.18.0`
patch carries no other id and is fork commits `b5358d0f`, `78fb99eb`,
`bfe21650`, `81cb1d40`, `69bbcd91` and `151b345f`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | release 0.18.0 |
| `Cargo.toml` | release 0.18.0 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.18.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release 0.18.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | ledger contracts, release 0.18.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | dial failures, release 0.18.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/crate_readme_sections.rs` | outcome tracker, response cap, destination resolve, link proof strategy, dial failures, disconnect reasons, interface events, batch hygiene |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | release 0.18.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe2.rs` | release 0.18.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe3.rs` | response cap |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_0_probe.rs` | release 0.18.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs` | outcome tracker, response cap, destination resolve, link proof strategy, dial failures, disconnect reasons, interface events |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | link proof strategy, Python-in-the-loop link proof strategy interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_to_rust_link_proof_strategy.rs` | link proof strategy, Python-in-the-loop link proof strategy interop |
| `crates/apps/reticulumd/tests/support/python_channel_endpoint.py` | link proof strategy, Python-in-the-loop link proof strategy interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.18.0 |
| `crates/libs/rns-transport/CHANGELOG.md` | outcome tracker, response cap, ledger contracts, destination resolve, reject cadence, link proof strategy, dial failures, disconnect reasons, interface events, batch hygiene, release 0.18.0 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.18.0 |
| `crates/libs/rns-transport/README.md` | outcome tracker, response cap, destination resolve, link proof strategy, dial failures, disconnect reasons, interface events, release 0.18.0 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.18.0 |
| `crates/libs/rns-transport/src/delivery.rs` | batch hygiene |
| `crates/libs/rns-transport/src/destination/link/payload.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/link.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/data_proof_tests.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/identify_packet_tests.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/new.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/new_from_request.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/proof_strategy.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/proof_strategy_tests.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/request_dispatch_tests.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/linkhandleresult.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/link_parts/module_prelude.rs` | link proof strategy |
| `crates/libs/rns-transport/src/destination/request/inbound.rs` | outcome tracker |
| `crates/libs/rns-transport/src/destination/request/mod.rs` | outcome tracker |
| `crates/libs/rns-transport/src/destination/request/outcome.rs` | outcome tracker, response cap |
| `crates/libs/rns-transport/src/destination/tests.rs` | response cap |
| `crates/libs/rns-transport/src/destination_parts/destination.rs` | response cap, link proof strategy |
| `crates/libs/rns-transport/src/destination_parts/module_core.rs` | response cap, link proof strategy, batch hygiene |
| `crates/libs/rns-transport/src/error.rs` | dial failures |
| `crates/libs/rns-transport/src/iface.rs` | dial failures, interface events |
| `crates/libs/rns-transport/src/iface/events.rs` | dial failures, disconnect reasons, interface events, batch hygiene |
| `crates/libs/rns-transport/src/iface/local.rs` | dial failures, disconnect reasons, interface events, batch hygiene |
| `crates/libs/rns-transport/src/iface/tcp_client.rs` | dial failures, disconnect reasons, interface events, batch hygiene |
| `crates/libs/rns-transport/src/iface/tcp_client_memory_tests.rs` | disconnect reasons |
| `crates/libs/rns-transport/src/iface_parts/interfacemanager.rs` | interface events |
| `crates/libs/rns-transport/src/iface_parts/interfacemanager_events.rs` | interface events |
| `crates/libs/rns-transport/src/iface_parts/txmessagetype.rs` | interface events, batch hygiene |
| `crates/libs/rns-transport/src/resource.rs` | reject cadence |
| `crates/libs/rns-transport/src/resource/advertisement_limits.rs` | reject cadence |
| `crates/libs/rns-transport/src/resource/link_stats.rs` | reject cadence |
| `crates/libs/rns-transport/src/resource/manager_segments.rs` | batch hygiene |
| `crates/libs/rns-transport/src/resource/manager_start.rs` | batch hygiene |
| `crates/libs/rns-transport/src/resource/receiver.rs` | response cap |
| `crates/libs/rns-transport/src/resource/sender.rs` | response cap |
| `crates/libs/rns-transport/src/resource/tests_advert_limits.rs` | reject cadence |
| `crates/libs/rns-transport/src/resource/tests_split_metadata.rs` | batch hygiene |
| `crates/libs/rns-transport/src/transport/core.rs` | interface events |
| `crates/libs/rns-transport/src/transport/core_parts/interface_events.rs` | interface events |
| `crates/libs/rns-transport/src/transport/links_parts/transport.rs` | destination resolve, link proof strategy |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/await_path.rs` | destination resolve |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs` | destination resolve |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/prove_link_packet.rs` | link proof strategy, dial failures |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/resolve_destination.rs` | destination resolve |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_reconnect.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_reconnect_parts/disconnected_event.rs` | disconnect reasons |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_reconnect_parts/drain_queued.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/mod.rs` | dial failures, interface events |
| `crates/libs/rns-transport/src/transport/mod_parts/transport.rs` | interface events |
| `crates/libs/rns-transport/src/transport/path.rs` | link proof strategy |
| `crates/libs/rns-transport/src/transport/path_requests_parts/module_prelude.rs` | destination resolve |
| `crates/libs/rns-transport/src/transport/request_dispatch.rs` | response cap |
| `crates/libs/rns-transport/src/transport/request_dispatch_parts/response_limits.rs` | response cap |
| `crates/libs/rns-transport/src/transport/resource_wire.rs` | reject cadence |
| `crates/libs/rns-transport/src/transport/shared_instance.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/tests.rs` | outcome tracker, response cap, destination resolve, reject cadence, link proof strategy, dial failures, disconnect reasons, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/request_advert_reject_warn_cadence.rs` | reject cadence |
| `crates/libs/rns-transport/src/transport/tests_parts/request_advert_reject_warn_cadence_probe.rs` | reject cadence |
| `crates/libs/rns-transport/src/transport/tests_parts/request_advert_reject_warn_cadence_probe2.rs` | reject cadence |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_link_proof_strategy.rs` | link proof strategy, dial failures |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_link_proof_strategy_probe.rs` | link proof strategy |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_into_parts.rs` | outcome tracker |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_isolation.rs` | outcome tracker, response cap, reject cadence |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_response_cap.rs` | response cap |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_response_cap_probe.rs` | response cap |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_response_cap_probe2.rs` | response cap |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_response_cap_probe3.rs` | response cap |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_response_cap_probe4.rs` | response cap |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_resolve_destination.rs` | destination resolve, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_resolve_destination_probe.rs` | destination resolve, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_resolve_destination_probe2.rs` | destination resolve, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_dial_failures.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_disconnect_reasons.rs` | disconnect reasons, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe16.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_reconnect.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events.rs` | dial failures, disconnect reasons, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe.rs` | dial failures |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe2.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe3.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe4.rs` | dial failures, disconnect reasons |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_spec.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/breaking_changes_compile_fail.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/destination_desc_api.rs` | destination resolve, batch hygiene |
| `crates/libs/rns-transport/tests/dial_failure_channel_probe.rs` | dial failures, batch hygiene |
| `crates/libs/rns-transport/tests/dial_failure_events_api.rs` | dial failures, batch hygiene |
| `crates/libs/rns-transport/tests/dial_failure_reason_contract_probe.rs` | dial failures, disconnect reasons, batch hygiene |
| `crates/libs/rns-transport/tests/disconnect_reason_events_api.rs` | disconnect reasons |
| `crates/libs/rns-transport/tests/disconnect_reason_log_line_probe.rs` | disconnect reasons |
| `crates/libs/rns-transport/tests/disconnect_reason_receive_queue_probe.rs` | disconnect reasons |
| `crates/libs/rns-transport/tests/interface_events_api.rs` | interface events, batch hygiene |
| `crates/libs/rns-transport/tests/interface_events_give_up_probe.rs` | interface events, batch hygiene |
| `crates/libs/rns-transport/tests/interface_events_last_disconnected_probe.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/interface_events_probe.rs` | interface events, batch hygiene |
| `crates/libs/rns-transport/tests/link_activation_deadline_api.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/link_activation_max_timeout_probe.rs` | release 0.18.0 |
| `crates/libs/rns-transport/tests/link_proof_strategy_api.rs` | link proof strategy, dial failures, batch hygiene |
| `crates/libs/rns-transport/tests/request_handler_api.rs` | outcome tracker |
| `crates/libs/rns-transport/tests/request_receipt_readme.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/resolve_destination_deadline_api.rs` | destination resolve |
| `crates/libs/rns-transport/tests/response_cap_tracker_api.rs` | outcome tracker, response cap, batch hygiene |
| `crates/libs/rns-transport/tests/shared_instance_api.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/shared_instance_disconnect_reasons_api.rs` | disconnect reasons, batch hygiene |
| `crates/libs/rns-transport/tests/shared_instance_first_connect_api.rs` | dial failures, batch hygiene |
| `crates/libs/rns-transport/tests/shared_instance_first_connect_interrupt_probe.rs` | dial failures, disconnect reasons, batch hygiene |
| `crates/libs/rns-transport/tests/shared_instance_first_connect_stop_interface_probe.rs` | dial failures, batch hygiene |
| `crates/libs/rns-transport/tests/support/client_transport.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/compile_fail.rs` | batch hygiene |
| `crates/libs/rns-transport/tests/support/free_loopback_port.rs` | batch hygiene |
| `docs/fork/PATCHSET.md` | outcome tracker, response cap, ledger contracts, destination resolve, reject cadence, link proof strategy, dial failures, disconnect reasons, interface events, batch hygiene, release 0.18.0 |
| `docs/getting-started.md` | release 0.18.0 |

Fork commits `c3a317d7`, `ca32feac`, `223cdd80`, `716fb2be`, `d3b234e6` and
`d36f65df`: K1, outcome tracker. The library behaviour changes are: a
handler can take the request data by value and still decide afterwards
whether to watch the response. `c3a317d7` adds `InboundRequest::into_parts`
(`destination/request/inbound.rs`), which returns the data together with a
`ResponseOutcomeTracker` over the request's outcome slot, and the tracker
itself (`destination/request/outcome.rs`, re-exported beside `InboundRequest`
in `destination/request/mod.rs`); `ResponseOutcomeTracker::outcome` arms the
slot under the same timing rule as `track_outcome`, inside the handler
before it returns, and a tracker dropped unarmed leaves the slot as it was,
so with no earlier `track_outcome` the dispatcher resolves and logs nothing
for it. Pinned by `two_transport_loopback_requests_into_parts.rs` (included
from `tests.rs`):
a packet response and a `Resource` response tracked through the tracker, an
unarmed tracker dropped with no dispatcher line, and an armed slot whose
receiver is dropped logging once as the positive control; the shared
`TestLogger` of `two_transport_loopback_requests_isolation.rs` gains the
store those pins read the dispatcher's dropped-receiver debug lines from;
`tests/request_handler_api.rs` registers a closure that splits the request
with `into_parts` and arms the tracker; `request_layer_api_docs.rs` lists
the tracker among the private-field structs. `ca32feac` describes
`into_parts` and the tracker in the README request-handler section, after
the `track_outcome` paragraph, and pins that prose in
`crate_readme_sections.rs`. `223cdd80` pins the `into_parts` tuple type in
`tests/request_handler_api.rs`, so a rename or un-export of the tracker
fails that file, adds `tests/response_cap_tracker_api.rs`, which pins from
outside the crate that the tracker is `Send + Sync`, implements `Debug`
and is not `Clone`, and names both fillers of the outcome slot in
the `inbound.rs` constructor doc and the receiver doc of `outcome.rs`,
where `ResponseOutcomeTracker::outcome` now says it replaces a sender
`track_outcome` installed earlier and that receiver resolves `NotSent`.
`716fb2be` corrects the header of `tests/response_cap_tracker_api.rs`,
which compares `TooLarge` with `PartialEq`; the outcome enum is not `Copy`.
`d3b234e6` has that header say the tracker implements `Debug` rather than
how it prints (the opaque form is pinned in
`two_transport_loopback_request_into_parts_tracker_armed_after_the_handler_returned_resolves_not_sent`
of `two_transport_loopback_requests_response_cap_probe.rs`), has the unarmed
tracker rustdoc in `inbound.rs` and `outcome.rs` say the slot is left as it
was, and arms the dropped-receiver positive control of
`two_transport_loopback_requests_into_parts.rs` through the `into_parts`
tracker instead of `track_outcome`. `d36f65df` has the README
request-handler section say the same of an unarmed tracker: it leaves the
slot as it was, so with no earlier `track_outcome` the dispatcher logs
nothing and resolves nothing.

Fork commits `355a0ddf`, `ca32feac`, `223cdd80`, `716fb2be`, `f43321f4`,
`9eb35226`, `d3b234e6`, `d36f65df`, `813f421a`, `2aca9568`, `6fef8927`,
`ac5a81ae` and `f9751b59`: K2, response cap. The library behaviour changes
are: a destination can bound the size of the responses it sends.
`355a0ddf` adds `set_max_response_size`, `clear_max_response_size` and
`max_response_size` to the single input destination
(`destination_parts/destination.rs`, the field in
`destination_parts/module_core.rs`) and enforces the cap in the request
dispatcher (`transport/request_dispatch.rs`, the limits value and its
refusal in `transport/request_dispatch_parts/response_limits.rs`): the cap
is read under the same destination guard as `max_request_size`; a `Value`
or `Bytes` response is measured as its packed `[request_id, body]` frame
before the MDU check that would turn an oversize frame into a Resource; a
`RequestResponse::Resource` is measured as its data plus the packed
metadata, uncompressed, like `max_request_size`, which reads the advertised
size `d` rather than the compressed `t`; at the cap the response goes out;
over it nothing is sent, one warn names the request id, the link, the
measured length and the cap, and a tracked
outcome resolves the new `ResponseOutcome::TooLarge { len, max }` variant
(`destination/request/outcome.rs`, additive under `#[non_exhaustive]`).
Pinned by `two_transport_loopback_requests_response_cap.rs` (included from
`tests.rs`): a packet response at the cap and over it, a `Resource`
response at the cap and over it, and an oversize `Bytes` body refused
before the Resource transfer it would otherwise start, each refusal with
nothing on the wire and exactly one warn, read from the refused-response
store the shared `TestLogger` of
`two_transport_loopback_requests_isolation.rs` gains; the destination unit
test in `destination/tests.rs` covers the accessors. `355a0ddf` also
re-bases `release_0_17_0_probe3.rs` so it compares the README's 0.17.0
register of `ResponseOutcome` variants against the enum at the
`coyote-rns-transport-v0.17.0` tag, so the additive variant leaves the
frozen register green while every name it lists must still be declared.
`ca32feac` describes the cap in the README request-handler section, beside
the `max_request_size` paragraph, lists `TooLarge` with the other outcomes,
and pins that prose in `crate_readme_sections.rs`. `223cdd80` adds
`two_transport_loopback_requests_response_cap_probe.rs` (included from
`tests.rs`): clearing the cap lifts the gate for the next request, a
`Resource` of zeros that bz2 would shrink under the cap is still refused
because the measure is uncompressed, a metadata-less `Resource` at the cap
measures exactly its data and goes out, an untracked refusal costs one warn
and answers nothing, an `into_parts` tracker resolves `TooLarge`, and a
tracker armed after the handler returned resolves `NotSent` at once; the
cap accessors and `TooLarge` are pinned from outside the crate in
`tests/response_cap_tracker_api.rs`. The same commit makes the
`assert_nothing_sent_for` helper of
`two_transport_loopback_requests_response_cap.rs` panic on a lagged
resource event receiver, states the measure above in the
`set_max_response_size` and `TooLarge` docs and the README, with the
disclosure that the Resource measure then left out the metadata length
prefix (removed by `9eb35226` below), qualifies the README's requester-cap
mentions, notes at the dispatcher's debug and warn lines that the shared
`TestLogger` matches their text by substring, and notes in
`release_0_17_0_probe3.rs` that `enum_variants` yields one entry per body
line, so a brace variant such as `TooLarge` appears as its lines.
`716fb2be` widens the note at the warn in `response_limits.rs` to name
`assert_one_refusal_warn` of `two_transport_loopback_requests_response_cap.rs`
as a second substring matcher of that text. `f43321f4` adds
`two_transport_loopback_requests_response_cap_probe2.rs` (included from
`tests.rs`): a cap tightened while the handler runs lets that response out
and refuses the next request, an `into_parts` tracker armed after an
earlier `track_outcome` retires that first receiver with `NotSent`, and a
both-ends pin over the requester's and the responder's caps on a
metadata-bearing response; routes the probe file's refusal warn check
through `assert_one_refusal_warn`, so the warn text has exactly the two
matchers the note names; makes `assert_nothing_sent_for` panic on a closed
resource event channel as it does on a lagged one; pins the three cap
accessors by name in `request_layer_api_docs.rs` and raises its walker
floor to the current count; and states in the `set_max_response_size`
rustdoc and the README that the cap covers the responses the dispatcher
sends for the destination's registered handlers, while
`Transport::send_response` and `Transport::send_response_resource` are
addressed to a link and are not measured, with the README also noting that
a packet response is measured as the whole frame here and as the packed
body by the requester. `9eb35226` makes the Resource measure equal the
advertised size `d`: `resource/sender.rs` names the metadata length prefix
it writes ahead of the metadata block as `METADATA_LENGTH_PREFIX_LEN`, and
the gate in `transport/request_dispatch.rs` counts it, so a
metadata-bearing Resource response measures at the number the requester's
`RequestOptions::with_max_response_size` reads and the two caps compose at
one number (a metadata-less Resource still measures as its data alone); the
`send_response` rustdoc, the `set_max_response_size` rustdoc and the README
say so in place of the prefix disclosure; `resource_response_len` of
`two_transport_loopback_requests_response_cap.rs` counts the prefix so the
at-cap and over-cap pins keep measuring what the dispatcher measures; and
the both-ends pin of
`two_transport_loopback_requests_response_cap_probe2.rs` becomes
`two_transport_loopback_request_equal_requester_and_responder_caps_compose`:
equal caps admit the response
with outcome `Resource(Complete)`, a requester cap one under rejects the
advertisement with `Oversize` and outcome `Rejected(PeerCancelled)`, and a
responder cap one under resolves `TooLarge { len, max }` with nothing
sent and one warn; the flipped pin fails against the previous measure, since
with the gate reverted to data plus packed metadata the responder-cap arm of
that test sees the response go out instead of
`TooLarge { len: measure, max }` and panics there, so the pin discriminates
the fix. `d3b234e6` adds
`two_transport_loopback_requests_response_cap_probe3.rs` (included from
`tests.rs`): a request that arrived as a Resource earns a response measured
like any other, one byte over the cap refused with `TooLarge` and one at
the cap sent as a packet; `into_parts` on such a request yields the
assembled bytes; a cap of zero refuses even a `Nil` body; a handler that
answers `None` under a cap stays `NotSent` with no refusal warn; and
`Transport::send_response` on the listener goes out untouched by a
destination cap of zero that would refuse the same frame from a handler.
The same commit has the metadata-less pin of
`two_transport_loopback_requests_response_cap_probe.rs` install the test
logger before it reads the refused-response store, and states in the module
doc of `release_0_17_0_probe3.rs` that its enum pin reads the
`coyote-rns-transport-v0.17.0` tag with `git show`, as the full-depth
contracts job can, and fails rather than skips on a clone without it.
`d36f65df` adds to the README cap paragraph that a metadata-less Resource
measures as its data alone, and raises the walker floor of
`request_layer_api_docs.rs` to the current count of 155 public items.
`813f421a` qualifies the compose sentence of the `set_max_response_size`
rustdoc to the Resource form and adds that for the packet form the cap
measures the whole `[request_id, body]` frame while the requester measures
the packed body alone, so the responder refuses first, as the README says.
`2aca9568` adds `two_transport_loopback_requests_response_cap_probe4.rs`
(included from `tests.rs`), which pins that packet-form split on the wire:
with the responder's cap at the frame length a requester cap at the packed
body length admits the response and one byte under it rejects the packet
with `Oversize` while the responder refused nothing, and with both caps at
the body length the responder measures the frame and refuses first with
`TooLarge`, nothing sent and one warn. The same commit adds needles to
`crate_readme_sections.rs` for the README cap and slot sentences: the caps
compose at one number, a metadata-less Resource measures as its data alone,
and an unarmed tracker leaves the slot as it was. `6fef8927` has the
`ResponseOutcome::TooLarge` rustdoc (`destination/request/outcome.rs`)
describe the Resource measure as the `set_max_response_size` rustdoc and
the README do, the uncompressed data together with the packed metadata and
its length prefix, with a metadata-less resource measuring as its data
alone; adds that phrase as a needle to `crate_readme_sections.rs` and the
test `response_cap_rustdoc_twins_describe_the_resource_measure_alike`, which
reads the two rustdocs and the README section and fails if any of the three
drops it; has `resource/receiver.rs` parse the metadata length prefix
through `METADATA_LENGTH_PREFIX_LEN` (a zero-padded big-endian read of that
many bytes and bounds checks through the constant, behaviour unchanged, the
existing split-metadata tests pinning it) and the `send_response_resource`
rustdoc of `transport/request_dispatch.rs` cite the constant in place of
the literal width. `ac5a81ae` changes `resource_response_len` of
`two_transport_loopback_requests_response_cap.rs` to take
`Option<&rmpv::Value>` and apply the dispatcher's `map_or(0, ..)`, so the
metadata-less pin of
`two_transport_loopback_requests_response_cap_probe.rs` measures through it
and the metadata-bearing callers there and in
`two_transport_loopback_requests_response_cap_probe2.rs` pass `Some`; and
has the `RESOURCE_LOG_TARGET` comment of
`two_transport_loopback_requests_isolation.rs` name both `include!`d
sources of the lines it captures, `resource/outcome.rs` and
`resource/advertisement_limits.rs`, and say the request dispatcher's
dropped-receiver line logs under its own target. `f9751b59` has the
`send_response` rustdoc of `transport/request_dispatch.rs` describe the
Resource measure in the twins' words, the uncompressed data together with
the packed metadata and its length prefix, and has
`response_cap_rustdoc_twins_describe_the_resource_measure_alike` of
`crate_readme_sections.rs` read that rustdoc and the first changelog section
that names `set_max_response_size` beside the two it already held to the
phrase; `resource/receiver.rs` pads the length prefix from the array's own
length as `resource/sender.rs` slices it, behaviour unchanged.

Fork commit `ca32feac`: K3, ledger contracts. No library behaviour changes.
`ca32feac` extends the full-hash ledger pin in `ledger_contract.rs` to the
reopened `Unreleased` section beside the released ones.

Fork commits `3136f1bf`, `d36f65df`, `813f421a`, `2aca9568`, `79308556`,
`6fef8927`, `ac5a81ae`, `f9751b59` and `402598e3`: K4, destination resolve. The library
behaviour changes are: a caller can look up a destination and wait for its
path in one call, and `await_path` holds any timeout and returns at its
deadline.
`3136f1bf` adds
`Transport::resolve_destination` in the new include
`links_parts/transport_sections/resolve_destination.rs` (registered in
`links_parts/transport.rs`), which takes an `AddressHash` and a `Duration`
timeout and returns the `Option<DestinationDesc>` that `destination_desc`
returns: a destination the transport already knows answers at once and no
path request goes out; a zero timeout is a cached lookup alone and returns
`None` for an unknown destination without sending anything; otherwise
exactly one path request is attempted through `await_path`, a `Broadcast`
on every outgoing interface as `request_path` sends it, and the call polls
every 50 ms until the announce is learned or the timeout passes, then
returns `None`. The learned entry and the path table can part ways, and the
call follows the entry: a destination `deregister_destination` removed while
its path table entry stands answers `None` at once with no request, since
`await_path` takes the standing path as its answer; a destination whose entry
is still held but whose path `expire_path` or aging removed answers `Some` at
once with no request, so a caller that then needs a next hop for `link`
still calls `await_path` itself. The same commit adds the test-only
`PathRequests::outgoing_request_count` (`path_requests_parts/module_prelude.rs`),
which counts the `outgoing_request_queue` entries for a destination, one per
send. Pinned by `two_transport_resolve_destination.rs` (included from
`tests.rs`): a known destination answers with no path request sent and no
path response following; a destination registered without announcing is
learned through exactly one path request, the one announce that arrives
being a path response and the count rising by one; an unreachable
destination returns `None` after the timeout with one request sent; and a
zero timeout sends nothing for an unknown destination while still answering
a known one. `tests/destination_desc_api.rs` exercises the known, the
silent-but-reachable and the zero-timeout arms from outside the crate; the
README link-opening section describes the call beside `destination_desc`,
pinned by `crate_readme_sections.rs`; `request_layer_api_docs.rs` names the
method among the items whose rustdoc must cite Python or say fork-only.
`d36f65df` adds `two_transport_resolve_destination_probe.rs` (included from
`tests.rs`): a caller that retries after a miss sends exactly one more path
request per call; a second call on a learned destination answers from the
table and sends nothing; the deregistered-with-standing-path arm answers
`None` at once with no request; and the held-desc-with-expired-path arm
answers `Some` at once with no request. The same commit adds to
`tests/destination_desc_api.rs` a black-box pin that a miss is bounded by
the caller's timeout and is not remembered against the
next lookup, states both splits in the `resolve_destination` rustdoc and
the README link-opening paragraph, adds a README needle for each to
`crate_readme_sections.rs`, and has the `outgoing_request_count` rustdoc
say the entries it counts are the ones not yet pruned by the job that
applies the throttle window. `813f421a` adds to
`tests/destination_desc_api.rs` both splits walked as a consumer would:
`readme_split_expired_path_answers_at_once_and_await_path_relearns_the_next_hop`
(an expired path answers `Some` at once with no path response following,
then `await_path` sends the one request that draws exactly one path
response and the desc opens a link that activates on the announcing side)
and
`readme_split_deregistered_with_a_standing_path_answers_none_until_the_path_expires`
(a deregistered destination with a standing path answers `None` at once on
repeated calls with no request, and `expire_path` turns it back into the
reachable case, one request drawing one path response); tightens the miss
pin so a miss returns no sooner than the timeout and within 150 ms, three
poll intervals, of it; adds needles to `crate_readme_sections.rs` that only
the README's split sentences carry; and has the rustdoc and the README say
the one path request is attempted, a `Broadcast` on every outgoing
interface, since `request_path` records a request only when an interface
took it.
`2aca9568` adds to `tests/destination_desc_api.rs`
`resolve_destination_without_an_interface_misses_on_the_timeout`: a
transport with no interface at all answers `None` at once on a zero timeout
and misses on the timeout otherwise, leaving no path and no desc behind;
widens both miss bounds to the file's quiet window of 300 ms past the
budget, so CI load does not flake them; and backticks `Broadcast` in the
README paragraph as the rustdoc does. `79308556` adds to
`crate_readme_sections.rs`
`crate_readme_link_section_carries_one_rust_fence` (the link-opening
section carries one rust fence, the `destination_desc` snippet, and no
other) and
`crate_readme_resolve_destination_prose_matches_the_rustdoc_and_the_changelog`
(the README paragraph, the `Unreleased` changelog bullet and the method's
rustdoc each say exactly one path request is attempted, a `Broadcast` on
every outgoing interface, with the message type backticked in all three).
`6fef8927` fixes two edges of `Transport::await_path`, which
`resolve_destination` delegates its wait to: the deadline was a plain
`Instant` add that panics on `Duration::MAX`, and every poll slept a full
50 ms, so a timeout shorter than one poll returned a poll late. The method
moves from `links_parts/transport_sections/close_channel.rs` into the new
include `links_parts/transport_sections/await_path.rs` (registered in
`links_parts/transport.rs`), computes its deadline with a checked add that
saturates to a far future, so a timeout the clock cannot hold waits
indefinitely, and sleeps the shorter of 50 ms and the time left; the
`has_path` short-circuit, the single `request_path` and the final
`has_path` read are as they were. Its rustdoc says so, and the
`resolve_destination` rustdoc and the README link-opening paragraph say
the call waits until a path is learned, polling every 50 ms or the time
left, whichever is shorter, and that `Duration::MAX` waits instead of
panicking. Pinned in `two_transport_resolve_destination_probe.rs`:
`resolve_destination` and `await_path` with `Duration::MAX` on an
unreachable destination outlive an outer one-second bound instead of
panicking, each having sent one request (both fail against the plain add),
and a 10 ms miss returns no sooner than 10 ms, inside 200 ms, after one
request. The same commit has
`crate_readme_resolve_destination_prose_matches_the_rustdoc_and_the_changelog`
of `crate_readme_sections.rs` read the newest changelog section by
position, the text after the first `## ` heading, rather than by the
`Unreleased` label, so the pin survives the release cut that promotes the
stub. `ac5a81ae` adds `two_transport_resolve_destination_probe2.rs`
(included from `tests.rs`): a 1 ms timeout on a destination registered
without announcing spends exactly one path request whether it hits or
misses, the path response lands afterwards, and a zero-timeout retry
answers `Some` from the cache with no second request; and two callers
resolving the same unknown destination at once each spend one request,
both resolve, and both read the one entry the table holds. The same commit
widens the two miss upper bounds of `tests/destination_desc_api.rs` from
the 300 ms quiet window to two seconds past the budget, the lower bound
unchanged, so CI load cannot flake them. `f9751b59` adds
`tests/resolve_destination_deadline_api.rs`, the pin that tells the cut
poll from a full one: on a transport with no interface, so every miss is
decided by the deadline alone, the fastest of three runs of a 10 ms
`resolve_destination` and of a 10 ms `await_path` lands under 40 ms, a
120 ms `resolve_destination` lands under 140 ms (two polls and a remainder,
the last sleep cut rather than rounded up), every run waits out its timeout,
and `Duration::MAX` on both calls outlives an outer one-second bound with
nothing to broadcast on. The same commit adds the wait phrases to
`crate_readme_resolve_destination_prose_matches_the_rustdoc_and_the_changelog`
(until a path is learned; polling every 50 ms or the time left, whichever
is shorter; `Duration::MAX` included, waits indefinitely instead of
panicking), has that test read the first `## ` section that names
`Transport::resolve_destination` rather than the first section by position,
through a `changelog_section_naming` helper that takes the anchor phrase so
the response-cap twin test anchors on `set_max_response_size` instead, each
pin skipping a reopened `## Unreleased` stub that does not name its call,
and has the `await_path` rustdoc say one request is attempted rather than
goes out, since `request_path` can find no interface, and cite
`RNS/Transport.py:3279` and `:3126`. `402598e3` pins that helper on two
fixtures in `crate_readme_sections.rs`: a reopened empty `## Unreleased` stub
above a promoted section is skipped and the newest section naming the anchor
wins, with the preamble never a candidate, and a changelog naming the anchor
nowhere panics naming it.

Fork commits `265d6929`, `d36f65df`, `813f421a`, `6fef8927`, `ac5a81ae` and
`f9751b59`: K5, reject cadence. The library behaviour changes are: the warn
for a request advertisement refused over the destination's
`max_request_size` has a per-link cadence. `265d6929` adds the
`LinkStats.rejected_request_advertisements` counter and moves `LinkStats`
with `ewma` from `resource.rs` into the new include
`resource/link_stats.rs`, so `resource.rs` stays under the module-size
budget (the move normalised two doc-comment glyphs, an arrow to "to" and an
em dash to a comma, and changed no code); adds
`ResourceManager::record_rejected_request_advertisement`
(`resource/advertisement_limits.rs`), which counts the refusal against the
link and logs the same diagnostic line with a `rejected=<n>` suffix, at warn
on the first refusal and on every 64th after it and at debug otherwise; and
calls it from `transport/resource_wire.rs` where the unconditional warn
was, the receiver cancel that rejects the advertisement unchanged. The
cadenced line is emitted from the `include!`d `advertisement_limits.rs`, so
its log target moves from `rns_transport::transport::resource_wire` to
`rns_transport::resource`.
`FLAG_REQUEST` becomes `pub(crate)` so the wire-side test can build a
request advertisement. Pinned by `request_advert_reject_warn_cadence.rs`
(included from `tests.rs`): 65 over-limit request advertisements on one
link produce 65 records, the first and the 64th at warn and every other at
debug, each naming the link and the running count; a second link to the
same transport starts its own count and is warned on its first refusal; and
the sibling `rejected_advertisements` count stays untouched. The shared
`TestLogger` of `two_transport_loopback_requests_isolation.rs` gains the
store those records are read from, keyed by link;
`resource_advert_reject_warn_cadence.rs`, which pins the over-cap
advertisement cadence, is unchanged. `d36f65df` adds
`request_advert_reject_warn_cadence_probe.rs` (included from `tests.rs`):
129 refusals on one link cross the second stride, warning at the first,
the 64th and the 128th and debug otherwise, and adds to
`resource/tests_advert_limits.rs` a counter-level pin that two calls to
`record_rejected_request_advertisement` leave
`rejected_request_advertisements` at 2 and `rejected_advertisements` at 0,
with the mirror assertion in the over-cap sibling. `813f421a` has both
cadence pins match the `rejected=<n>` field as the record's tail with
`ends_with` rather than by substring, and has the probe's seed-offset
comment say the offset only keeps a mixed log readable, since records are
attributed by link id. `6fef8927` names the stride once:
`REJECT_WARN_STRIDE` in `resource/advertisement_limits.rs`, read by both
`record_rejected_advertisement` and
`record_rejected_request_advertisement`, the tests keeping their literal
64 and 128. `ac5a81ae` adds `request_advert_reject_warn_cadence_probe2.rs`
(included from `tests.rs`): an at-limit request advertisement the
destination accepts and a plain data round trip between the 63rd and the
64th refusal leave no refusal record and neither reset nor advance the
count, so the 64th refusal still warns and the 65th is debug, with the
over-cap count untouched. `f9751b59` has that probe show the at-limit
advertisement was accepted: an initiator cancel naming it draws the
`InboundFailed` only a receiver the destination created can publish, where
a refused advertisement leaves none to cancel.

Fork commits `8e47a675`, `1a9e25c4`, `92346ece`, `e0a2feae`, `2624206e`,
`ecf809d6`, `ac841458`, `c38e6b22`, `e8cda738`, `4ed2ebec`, `95ae6d37`,
`fdf40d01`, `94c27a5c`, `1779c8c8`, `3be3b15c`, `719067c4`, `07e98279`,
`a02ba4b7`, `bcee2bff` and `7cba2066`: K6,
link proof strategy. The library behaviour changes are: a link proves the plain
Data packets it receives by a strategy of its own instead of always, and an
application can prove a received packet later. `8e47a675` pins, in
`crate_readme_sections.rs`, that the changelog section selector stops at
the next `## ` heading and does not read a `### ` sub-heading as a section
boundary. `1a9e25c4` adds the `proof_strategy` and
`proof_requested_callback` fields to `Link` (`link_parts/linkhandleresult.rs`),
set to `ProofStrategy::All` and `None` by both constructors
(`link_sections/new.rs`, `link_sections/new_from_request.rs`), imports
`ProofStrategy`, `ProofRequestedHandler` and `Arc` into the link module
(`link_parts/module_prelude.rs`), and adds the include
`link_sections/proof_strategy.rs` (registered in `link_parts/link.rs`) with
`Link::set_proof_strategy`, `Link::proof_strategy`,
`Link::set_proof_requested_callback`, the crate-private `set_proof_policy`
and `should_auto_prove`, and `Link::prove_hash`, which takes over the body
of `Link::prove_packet`; the plain-Data arm of `handle_data_packet` in
`new.rs` proves only when `should_auto_prove` says so, after the
`LinkEvent::Data` is posted, the Channel arm unchanged. `LinkPayload`
(`destination/link/payload.rs`) gains `packet_hash`, `with_packet_hash` and
a `packet_hash` field every existing constructor leaves `None`, and `new.rs`
sets it from the received packet. `Destination`
(`destination_parts/module_core.rs`)
gains `link_proof_strategy`, `All` in all three constructors, with
`set_link_proof_strategy` and `link_proof_strategy` on the single IN
destination (`destination_parts/destination.rs`), and
`handle_link_request_as_destination` (`transport/path.rs`) copies it and the
destination's `proof_requested_callback` onto the accepted link.
`Transport::prove_link_packet` is added in the new include
`links_parts/transport_sections/prove_link_packet.rs` (registered in
`links_parts/transport.rs`): it finds the link by id, builds the proof with
`prove_hash` under the link lock and sends it on the link's bound
interface, `InvalidArgument` for an unknown link and `ConnectionError` when
nothing is sent. `92346ece` adds `link_sections/proof_strategy_tests.rs`
(registered in `link_parts/link.rs`; `data_proof_tests.rs` opens
`packet_proven_events` to it): the default on both constructors, each
strategy with and without a callback and the callback counted, `None` not
consulting the callback, Channel frames proved under `App` and `None`, the
posted payload naming the packet and `prove_hash` matching `prove_packet`;
adds `two_transport_loopback_link_proof_strategy.rs` (registered in
`transport/tests.rs`): the destination default copied onto the accepted
link, no `PacketProven` under `App` until `prove_link_packet` and exactly
one after it, the consenting and the refusing callback, an out-link set to
`None` by hand proved from the connector, and the unknown-link refusal;
and adds the Python-in-the-loop `python_to_rust_link_proof_strategy.rs`
(registered in `python_channel_interop.rs`) with the `link-data-receipt`
client arm of `support/python_channel_endpoint.py`, which raises the
receipt timeout and prints each receipt status change, so a Python
initiator's `PacketReceipt` is seen to stay `SENT` until the Rust
application proves the packet. `e0a2feae` describes the strategy, the
destination default and the deferred proof in the crate README's link proof
section and divergence register, pins those names and the changelog's in
`crate_readme_sections.rs`, lists the new public items in
`request_layer_api_docs.rs`, and gives the two getters their rustdoc cites.
`2624206e` adds `link-data-receipt` to the client's accepted payload kinds in
`python_channel_endpoint.py`, which argparse had refused before the arm ran.
`ecf809d6` narrows `LinkPayload::with_packet_hash` to `pub(crate)`
(`destination/link/payload.rs`), its one caller being `new.rs`, and refreshes
the rustdoc of `ProofStrategy` and `ProofRequestedHandler`
(`destination_parts/module_core.rs`), `link_proof_strategy`
(`destination_parts/destination.rs`) and `prove_link_packet`
(`transport_sections/prove_link_packet.rs`), whose `ConnectionError` covers
every unsent proof. `ac841458` replaces the `prove_hash` twin test in
`proof_strategy_tests.rs` with a pin of the proof's wire shape and has its
counting callback record the packet hash; adds
`two_transport_loopback_link_proof_strategy_probe.rs` (registered in
`transport/tests.rs`): the destination default copied at accept only, an
out-link under `App` waiting for its own callback, and `prove_link_packet`
under `All` as a quiet second proof; and in `python_channel_endpoint.py`
raises the link's `traffic_timeout_factor` before the send and reports
`CULLED` by name, while `python_to_rust_link_proof_strategy.rs` derives
its threshold from the deferred delay and tolerates a lagged event stream.
`c38e6b22` adds the accept-time snapshot to the README divergence register
and reworks the changelog bullets to match. `e8cda738` has the
`proof_strategy()` rustdoc and the `Link` field doc say that a link a
destination accepts starts with that destination's strategy and callback,
marks `set_link_proof_strategy` fork-only like its getter, and has `new.rs`
hash the inbound packet once. `4ed2ebec` adds
`tests/link_proof_strategy_api.rs`, which drives the README proof surface as
a downstream crate and compiles a consumer with `rustc` to pin that
`with_packet_hash` stays private; has `crate_readme_sections.rs` read the
divergence register for the `All` default, the accept-time copy, the Python
cite and the absence of "always proves"; pins `packet_hash` under `All` and
in the Request context (`request_dispatch_tests.rs`), closes the deferred
loop under `None`, reads the refused payload, filters the loopback pair's
`Activated` on its own link id and denies `await_holding_invalid_type` on
`wait_for_in_link_payload`. `95ae6d37` has the README say the peer proves by
default, names the link strategy and the callback as what is copied at
accept, and cites the new pins in the changelog. `fdf40d01` pins, in
`tests/link_proof_strategy_api.rs`, that an in-link accepted under `App` keeps
asking the callback it copied at accept after the destination is switched to
`All` and handed another callback, and has the quiet drain fail on a closed
event channel instead of reporting no events. `94c27a5c` cites
`RNS/Link.py:961-968` in the divergence register, the changelog, the
`link_proof_strategy` and `set_proof_requested_callback` rustdoc and the
register pin needle, and has the changelog and the test header say the
`rustc` consumer covers every new proof item the README names. `1779c8c8`
pins, in `tests/link_proof_strategy_api.rs`, that a destination's `None`
reaches the in-link it accepts while the out-link keeps `All`, that the link
never asks the callback and never proves on its own, and that
`prove_link_packet` then earns exactly one `PacketProven`; it reads the
callback counts after the quiet window and asserts the Response payload's
`packet_hash` in `identify_packet_tests.rs`. `3be3b15c` has
`Transport::prove_link_packet` refuse a link that is not `Active` with
`ConnectionError`, as `Transport::request` does, and pins it on a link closed
after it carried a proof. `719067c4` has the README say `App` proves nothing
without a callback and names the new arm and pins in the changelog. `07e98279`
formats the closed-link pin as `rustfmt` lays it out. `a02ba4b7` has that pin's
doc comment credit the refusal to the status guard in `prove_link_packet`, since
the interface stays bound after close. `bcee2bff` pins, in
`tests/link_proof_strategy_api.rs`, that an in-link the application closed
locally refuses the proof as `ConnectionError` and lets none reach the sender,
whose out-link is still `Active`, and takes the `None` in-link pin's positive
`PacketProven` through `await_event`. `7cba2066` has the `prove_link_packet`
rustdoc, the loopback closed-link pin, the changelog and the README proof
section say a closed link reads `ConnectionError` only until the 1 s
link-maintenance pass evicts it, after which it is unknown and reads
`InvalidArgument`.

Fork commits `61429992`, `874c871b`, `aa6d2fac`, `593fa930`, `7fbd176e`,
`7eab8566`, `c492846d`, `9a13ade9`, `74279dfb`, `b0635aea`, `8fc49d91`,
`dd31f874`, `59b0ee7c`, `986dca4a`, `5188138e`, `8f348131`, `9c0bb5c6` and
`b68ef92c`: K7, dial failures. The library behaviour changes are: a stream
client reports each failed connect attempt with a typed reason, the
shared-instance state stream carries it, and an attach can be told to give up
when the first connect does not come, giving up also when its consumer ends
first and releasing the slot only while it still holds its own interface.
`61429992` adds `iface::events`
(`iface/events.rs`, registered in `iface.rs`, re-exported from
`transport/mod.rs`) with `DialFailureKind`
(`Timeout`, `Refused`, `NotFound`, `Io(ErrorKind)`, the last never carrying
the three named kinds), `DialFailure` (the interface address and the kind of
one failed attempt, private fields) and `DisconnectReason`, reserved for the
clients' disconnect reporting and emitted by none yet; adds
`TcpClient::with_dial_failure_events` (`iface/tcp_client.rs`) and
`LocalUnixClient::with_dial_failure_events` (`iface/local.rs`), which send
one `DialFailure` per failed attempt with the connect events' debug-on-full
discipline; and has the TCP connect loop keep the failure apart from the
stream result, so the "couldn't connect" warn carries the io error's text,
or the elapsed connect timeout, where it dropped both before. `874c871b`
adds `SharedInstanceEvent::DialFailed { reason }`
(`transport/shared_instance.rs`), sent once per failed attempt by the
client the attach spawned; has the reconnect consumer
(`links_parts/transport_sections/shared_instance_reconnect.rs`) take the
client's dial-failure receiver as a fourth channel, served last in the
biased select and in the post-exit drain, which moves to
`shared_instance_reconnect_parts/drain_queued.rs`; adds
`SharedInstanceOptions::with_first_connect_timeout`, under which
`attach_shared_instance` (`links_parts/transport_sections/shared_instance.rs`)
waits for the first served connect and,
without one, detaches and returns the new
`RnsError::SharedInstanceConnectTimeout` (`error.rs`); and has the
hand-driven consumer callers and the state-event pins in `tests_parts` take
the new channel, read cycle events past any `DialFailed`, and count the
full-channel drops without them. `aa6d2fac` adds
`tests/dial_failure_events_api.rs` (both clients report two failures with
the expected kind and the interface address, the TCP warn carries
"Connection refused", and the connect fires once the socket is bound with
no failure after it; `DialFailure` is `Copy + Send + Sync` and
`SharedInstanceEvent` stays `Copy`) and
`two_transport_shared_instance_dial_failures.rs`, included from `tests.rs`
(`Connecting` then `DialFailed` per attempt over TCP and unix, `Connected`
once the socket exists, the first-connect timeout against a closed port and
its positive control, the hand-driven consumer serving dial failures last).
`593fa930` describes all of it in the README shared-instance section and the
changelog, adds `iface/events.rs` to the docs contract's fork-new walk set,
`DialFailure` to its private-field structs, both enums to its
`#[non_exhaustive]` list and the three builders to its cited-rustdoc list,
and pins the new README needles with a changelog twin.
`7fbd176e` moves the first-connect wait in `attach_shared_instance` to run
before the tunnel is synthesized rather than after it, so a timed-out attach
synthesizes no tunnel on the interface it detaches, and rewords the attach
rustdoc and the changelog bullet to match. `7eab8566` records in the
changelog bullet and the variant rustdoc that `SharedInstanceEvent` carries
data from `DialFailed` on, which cargo-semver-checks reports as
`enum_discriminants_undefined_non_unit_variant`, the one finding the
release's semver gate names. `c492846d` has the attach that gives up waiting
release the slot through the new slot-guarded `detach_shared_instance_if`
(`links_parts/transport_sections/shared_instance.rs`), which takes the slot
only while it still holds the attach's own interface and shares its
unflag-and-stop tail with `detach_shared_instance`, splits the consumer-gone
arm (a stop or detach during the wait, logged at debug) from the elapsed
timer while both return `SharedInstanceConnectTimeout`, adds
`dial_failure_events_enabled` to `TcpClient` (`iface/tcp_client.rs`) and
`LocalUnixClient` (`iface/local.rs`), has the TCP dial-failure rustdoc claim
`NotFound` only when the OS reports it, appends the connect error text to
the `mark_reconnecting` reason, moves `pub mod events;` in `iface.rs` to its
alphabetical place, and rewords the attach, option and error rustdocs with
the consumer-gone clause and one late-connect caveat. `9a13ade9` reads the
reconnect-budget unit test's `last_error` on its endpoint prefix, since the
text that follows is the OS's. `74279dfb` adopts
`tests/dial_failure_channel_probe.rs` (a full or dropped dial-failure channel
leaves the client dialing, a stale socket file reads `Refused`, the reason
types are one set under both paths) and
`tests/shared_instance_first_connect_api.rs` (the README's default attach,
the timed-out attach leaving nothing behind, a detach and replacement attach
surviving the timed-out attach's cleanup, the attach returning on the
connect), restores the strict `shared_instance_state_next` and moves the
`DialFailed`-skipping read into `shared_instance_state_next_cycle_event`
with a 64-slot state channel for the pins that redial a closed port, gives
the hand-driven consumer's `DriveSpec` a first-connect notifier and pins
the live dial-failure arm and the abandoned notifier, pins
`dial_failure_events_enabled` on both clients, and makes the `None` proof
test compare the proven hash. `b0635aea` describes the slot-guarded detach,
the consumer-gone clause, the getter and the error text in the README and
the changelog, has the four eviction-clause twins read "until the
link-maintenance pass (at most 1 s later) evicts it", pins the proof
section's refusal arms and the new shared-instance needles in
`crate_readme_sections.rs`, and names `RnsError::SharedInstanceConnectTimeout`
in `request_layer_api_docs.rs` at a walker floor of 181; it also drops
`with_first_connect_timeout` from that file's named cited-rustdoc list,
since `transport/shared_instance.rs` is walked wholesale and the named
entry checked nothing the walk did not. `8fc49d91` is the
standalone rustfmt pass over the two shared-instance test parts, one
`assert_eq!` joined and one `run` call wrapped per argument, no test changed.
`dd31f874` extracts the TCP connect loop's dial-error classification into
`classify_dial_error` (`iface/tcp_client.rs`) with a unit test per arm,
pins the `Timeout` arm from outside the crate in
`tests/dial_failure_events_api.rs` against the black-holed TEST-NET-1
address, has both first-connect wait arms log the slot-guarded detach's
`detached=` result, and rewords the `SharedInstanceConnectTimeout` Display
(`error.rs`) to cover the consumer-gone arm. `59b0ee7c` adopts
`tests/shared_instance_first_connect_interrupt_probe.rs` (a detach or a
`stop` during a 10 s first-connect wait answers within 5 s with the slot
empty), lets a stale refusal trail `Connected` by one reconnect wait in the
dial-failure pins, widens the README-default api pin's state channel to 64
slots, and names the warn text of the `Timeout` arm in the README.
`986dca4a` adopts `tests/dial_failure_reason_contract_probe.rs` (both
reason enums `#[non_exhaustive]`, `Eq` and `Debug` from outside the crate; a
rustc harness over the linked rlib that compiles the migrated consumer and
rejects the `isize` cast, a `DialFailure` literal and exhaustive matches;
the first-connect timeout over an unbound unix path) and folds the unix
`Io(PermissionDenied)` pin, a bound socket inside a mode-000 directory with
the OS error's text in the warn, into `tests/dial_failure_events_api.rs`,
has the two redialing dial-failure pins pass
`SHARED_INSTANCE_STATE_REDIAL_CAPACITY` where they wrote the literal, turns
the strict stream-end reads that follow a leniently read redial-era
`Connected` into `shared_instance_state_next_cycle_event` reads, and names
that second use in the helper's doc. `5188138e` renames the shadowing
`try_send` error in `iface/local.rs` to `send_err` and the attach's local
timeout binding to `first_connect_timeout`, adds `kind=` to the
consumer-gone debug line, and has the three consumer-gone rustdoc twins name
`stop_interface` beside stop and detach. `8f348131` cites the adopted probes
and the unix `Io(PermissionDenied)` pin in the changelog's `iface::events`,
`with_dial_failure_events` and `with_first_connect_timeout` bullets, says
the drain serves dial failures behind disconnects and connects while
reconnects are served live only, records the `8fc49d91` rustfmt pass as a
test-only Changed bullet, ends the README's closed-link prove sentence on
`InvalidArgument`, and pins the new cites and the "connect timed out after"
warn text in `crate_readme_sections.rs`. `9c0bb5c6` adopts
`tests/shared_instance_first_connect_stop_interface_probe.rs`, which holds
that a `stop_interface` taken during a 10 s first-connect wait answers
`SharedInstanceConnectTimeout` well ahead of the timer with the slot empty
and the posture off, cites it from the `with_first_connect_timeout` bullet
and needles the cite in `crate_readme_sections.rs`. `b68ef92c` names
`stop_interface` in the README, CHANGELOG and interrupt-probe wording twins,
says in `with_state_events` that `DialFailed` interleaves after
`Connecting` while nothing answers, re-wraps two README lines to 80 columns
and needles the README wording in `crate_readme_sections.rs`.

Fork commits `45bcadfc`, `fdfa83dd`, `f45595c5`, `b819ab22`, `bb247215`,
`0a8f5cf8`, `cc5c3092`, `3ab8f323`, `200b8810`, `b86af8d6`, `272c3f2c`,
`a1241d2f`, `e07d20d2`, `0d5f60da`, `9c2d173c` and `14893a3f`: K8,
disconnect reasons. The library behaviour changes are: the HDLC stream
runner reports how a stream ended, `TcpClient` and `LocalUnixClient` can
send that as a typed `DisconnectReason` on a channel of their own beside
the plain disconnect event, the shared-instance attach installs that
channel on its client, and an attach that opts in reads
`DisconnectedWithReason { reason }` where its state stream read
`Disconnected`; without the opt-in the stream is unchanged. A stop, detach
or `stop_interface` still reports nothing, and the attach's clients run no
read watchdog, so `Timeout` reaches the stream only for a read or write
that failed with `TimedOut`, never for a quiet socket. The
`DisconnectReason` enum itself arrived with K7 (`61429992`). `45bcadfc`
has `run_hdlc_stream_with_runtime_and_ifac` return an `HdlcStreamExit`
(`PeerClosed`, `ReadTimeout`, `ReadError`, `WriteError` or `Cancelled`),
the rx side's exit unless that side only followed the tx side's stop, and
pins `PeerClosed`, `Cancelled` and `ReadTimeout` in the `tcp_client` unit
tests beside the earlier `ReadError` pin. `fdfa83dd` adds
`DisconnectReason::from_stream_exit`, which reads an exit as `PeerClosed`,
`Reset`, `Timeout` or `Io(kind)` and a locally ended stream as nothing, and
gives `TcpClient` and `LocalUnixClient` a `with_disconnect_reason_events`
builder and `disconnect_reason_events_enabled` getter that send
`(interface address, reason)` beside the plain disconnect event. `f45595c5`
adds `tests/disconnect_reason_events_api.rs`, which holds that a TCP peer's
orderly close reads `PeerClosed` and its linger-zero close `Reset`, that a
cancel while connected sends nothing, that the unix client reports
`PeerClosed`, and that a full channel drops the reason while the client
keeps reconnecting. `b819ab22` adds `SharedInstanceEvent::DisconnectedWithReason`
and `SharedInstanceOptions::with_disconnect_reasons`
(`transport/shared_instance.rs`): the attach
(`links_parts/transport_sections/shared_instance.rs`) installs
`with_disconnect_reason_events` on both clients in place of the plain
disconnect channel, the consumer's `run`, `serve_disconnected` and
`drain_queued` carry the reason, and the new
`shared_instance_reconnect_parts/disconnected_event.rs` picks
`DisconnectedWithReason` or the plain `Disconnected` by the attach's opt-in;
the hand-driven consumer fixtures in `two_transport_shared_instance_reconnect.rs`,
`two_transport_shared_instance_probe16.rs`,
`two_transport_shared_instance_state_events.rs` and the `DriveSpec` literals of
its probes and `two_transport_shared_instance_dial_failures.rs` gain the
field. `bb247215` adds
`two_transport_shared_instance_disconnect_reasons.rs`, included from
`tests.rs`, which holds over a raw listener that an orderly close reads
`DisconnectedWithReason { PeerClosed }` and a linger-zero close
`DisconnectedWithReason { Reset }`, each before `Connecting`, that the same
closes read the plain `Disconnected` without the opt-in, that the unix
client reads `PeerClosed` the same way, and that the hand-driven consumer
puts the reason where `Disconnected` sits in the cycle. `0a8f5cf8` corrects
the `DisconnectedWithReason` rustdoc: `Timeout` is read for a read or write
that failed with `ErrorKind::TimedOut`, watchdog or not. `cc5c3092` lists
the two `with_disconnect_reason_events` twins in `request_layer_api_docs.rs`,
adds the README paragraph on `with_disconnect_reasons` and the two
changelog bullets (the clients' reason channel and stream exit, the
shared-instance variant and option), and needles both in
`crate_readme_sections.rs`. `3ab8f323` has the unix pin in
`two_transport_shared_instance_disconnect_reasons.rs` shut its accepted
socket down and drain it before the drop: Linux marks the peer of a unix
socket closed with an unread receive queue `ECONNRESET`, which read as
`Reset` where macOS read EOF. `200b8810` pins `WriteError` in the
`tcp_client` unit tests (a failing writer, borrowed from
`tcp_client_memory_tests.rs`, exits as `WriteError(BrokenPipe)` over the
rx side's `Cancelled`) and `Timeout` at client level (a `TcpClient` built
with a read watchdog reports a held-silent peer as `Timeout`; the attach's
clients configure none, so no black-box test can), has the hand-driven
consumer serve a drop queued before it ran as
`DisconnectedWithReason { PeerClosed }`, renames the cancel test in
`tests/disconnect_reason_events_api.rs` for what it drives and gives it a
unix twin of the full-channel pin, and adopts
`tests/shared_instance_disconnect_reasons_api.rs`, which holds from outside
the crate that the opt-in reads `PeerClosed` and `Reset` over a raw
listener, that a socket held quiet sends nothing, that the default attach
and one switched back off read the plain `Disconnected`, and that a
README-shaped consumer labels every reason. `b86af8d6` tightens the
rustdoc (both `with_disconnect_reason_events` builders name the receive
queue's close among the silent exits and a write's kind after the peer
went away, `Timeout` names the `TimedOut` io error, the `Disconnected` and
`with_state_events` tails name `DisconnectedWithReason` for a queued drop
under the opt-in), names the new pins and the adopted file in the
changelog, and drops the byte-identical claim for the opt-out stream in
favour of "unchanged for every disconnect the client reports".
`272c3f2c` moves the comment on why each close lands on a held stream
onto the accept-and-close sequence it describes in
`tests/shared_instance_disconnect_reasons_api.rs`.
`a1241d2f` adopts `tests/disconnect_reason_receive_queue_probe.rs` (a
stream ended by the transport's receive queue closing fires the plain
disconnect channel, leaves the reason channel empty and the client
redials), cites it in the changelog and the README needle list, and puts
the stream exit on both clients' `disconnected from` info log lines.
`e07d20d2` makes the Reset pins (the in-crate test and its black-box
twin) read the redial's tunnel bytes from the second accepted stream
before the linger-zero close, so the reset can only reach the client as
a read-side `ConnectionReset`, and tightens the surrounding test rustdoc
and headers. `0d5f60da` says in the README paragraph and the changelog
bullet that a write failing before the read side sees the reset reads
`Io(BrokenPipe)` rather than `Reset`, adds the receive queue's close to
the README's list of silent stream ends, needles the paragraph-form
variant name, and moves the unreleased `LocalInterface.py` drop-path
cites to `:255-266`. `9c2d173c` adds
`tests/disconnect_reason_log_line_probe.rs`, which holds that both
clients' `disconnected from` info line carries the stream exit
(`exit=PeerClosed`, `exit=ReadError(ConnectionReset)`, and `exit=Cancelled`
for a stream the transport's receive queue closed), read beside the reason
channel. `14893a3f` tightens the reason rustdoc twins (the write-first
reset clause on `DisconnectReason::Reset` and `DisconnectedWithReason`, the
receive-queue arm in the `DisconnectReason` header) and replaces the
runner's `unwrap` on the rx task with an `expect`.

Fork commits `8378165f`, `806facd1`, `441dd699`, `17706293`, `024555a6`,
`5f523d82`, `16fbb720`, `0f040752`, `8f128436`, `f80c4323` and `57fdf117`:
K9, interface events. The library behaviour change is: a transport carries
one broadcast stream of its stream clients' connection state, each event
tagged with the interface it belongs to, and only dialing clients publish on it.
`8378165f` adds `InterfaceEvent`, `InterfaceEventKind` and the
crate-private `InterfaceEventPublisher` (`iface/events.rs`, the two public
types re-exported from `transport`), threads the broadcast sender from
`InterfaceManager::set_interface_events`
(`iface_parts/interfacemanager_events.rs`) into every channel the manager
mints with `InterfaceChannel::publish_event` as the public path
(`iface_parts/txmessagetype.rs`), adds `Transport::interface_events`
(`transport/core_parts/interface_events.rs`, the sender created and
installed in `Transport::new`), has `TcpClient::spawn` and
`LocalUnixClient::spawn` clone the publisher out of the channel before
`split()` and publish `Connecting`, `Connected`, `Disconnected { reason }`
and `DialFailed { reason }` beside their per-client senders, and registers
the three methods and the two types in `request_layer_api_docs.rs`.
`806facd1` adds `tests/interface_events_api.rs`, which holds from outside
the crate that one stream carries a shared instance and a plain `TcpClient`
tagged by interface through `Connecting`, `Connected`,
`Disconnected { PeerClosed }`, the redial and `DialFailed { Refused }`, that
the shared-instance state stream and the per-client senders are unchanged
beside it, that a dropped receiver costs the client nothing, that a
capacity-one receiver reads `Lagged(1)`, that publishing with no subscriber
or no stream is a no-op and that the unix client publishes the same four
kinds, plus unit tests on the event getters and the publisher in
`iface/events.rs`. `441dd699` detaches the publisher of a client built from
a pre-supplied stream (`TcpClient::new_from_stream`,
`LocalUnixClient::new_from_stream`), so a `TcpServer`'s or
`LocalUnixServer`'s accepted peers publish nothing, says so once each in
the `InterfaceEventKind`, `InterfaceEventPublisher` and
`Transport::interface_events` rustdoc, and pins the detached publisher in
the unit tests. `17706293` pins that from outside the crate: a listening
transport's stream stays empty through a `TcpServer`'s accept and through
the accepted peer's exit, and a `TcpClient::new_from_stream` spawned
through a transport publishes nothing through the peer's close. `024555a6`
documents the stream in the README's shared-instance section and
divergence register, the changelog and this ledger, and adds the
`crate_readme_sections.rs` pin that holds the README paragraph and the
changelog bullet to the same claims. `5f523d82` wraps the sender
`InterfaceChannel` carries in `std::panic::AssertUnwindSafe` so the channel
and `InterfaceContext` keep the `UnwindSafe` and `RefUnwindSafe` they had
before the field, and pins that at compile time in
`tests/interface_events_api.rs`. `16fbb720` adds
`tests/interface_events_probe.rs` (two receivers each read the whole
sequence, a `stop_interface` or `Transport::stop` publishes no
`Disconnected`, a late subscriber reads nothing it missed, the stream holds
1024 unread events), pins a `LocalUnixClient::new_from_stream` publishing
nothing beside its TCP twin, and runs the two socket-free pins without a
runtime. `0f040752` has `InterfaceChannel::publish_event` send through the
channel's own sender instead of cloning it into a publisher first.
`8f128436` says at the `InterfaceEventKind`, `Transport::interface_events`
and README sites that a client that stops or gives up publishes no further
event, raises the `request_layer_api_docs.rs` walker floor to the 196
items it counts, and names `InterfaceEventPublisher` in this narrative.
`f80c4323` adds `tests/interface_events_give_up_probe.rs` (a client that
gives up after `max_reconnect_tries` and a client stopped inside its redial
wait each publish nothing after the `DialFailed` they had already
published), and has `tests/interface_events_probe.rs`'s quiet-window drain
assert the stream stayed open. `57fdf117` adds the `Disconnected { reason }`
of a stream that ended just before the stop or give-up to the last-event
sentence at its three sites, says a later `set_interface_events` reaches
only channels minted from then on, and pins the `exit=Cancelled` log-line
clause to the TCP client.

Fork commits `27dad245`, `2935b5db`, `62554a8c`, `d55a4f0e`, `1bc1e388` and
`7752a883`: K10, batch hygiene. The library behaviour change is:
`delivery::await_link_activation` with a timeout the clock cannot hold,
`Duration::MAX` included, waits instead of panicking. `27dad245` has
`await_link_activation` (`src/delivery.rs`) compute its deadline with
`checked_add`, falling back to the thirty-year far future
`Transport::await_path` already uses, pinned by
`tests/link_activation_deadline_api.rs`
(`max_timeout_waits_and_short_timeout_times_out`: a pending link on a
broadcasting transport with no interface outlives a one-second outer bound
under `Duration::MAX`, and a 100 ms timeout answers `TimedOut` at its
deadline). `2935b5db` moves `HdlcStreamExit` from `iface/tcp_client.rs` to
`iface/events.rs` beside `DisconnectReason::from_stream_exit`, removing the
two-way import between the files, and makes its join rule the pure
`HdlcStreamExit::join` (the read side's exit unless it only followed the
write side's stop) with three unit pins in `iface/events.rs`
(`the_read_side_exit_wins_when_both_sides_failed`,
`a_read_side_that_only_followed_the_write_side_yields_the_write_exit`,
`two_cancelled_sides_join_as_cancelled`); adds
`InterfaceChannel::event_publisher_unless_detached`
(`iface_parts/txmessagetype.rs`) in place of the identical five-line
detached-publisher block in `TcpClient::spawn` and `LocalUnixClient::spawn`;
has the TCP client publish `Connecting` after `mark_connecting()`, as its
`DialFailed` and `Connected` publishes follow their status marks; and names
the literal `3` at the four metadata-size sites in
`resource/manager_start.rs` and `resource/manager_segments.rs`
`METADATA_LENGTH_PREFIX_LEN`. No behaviour change. `62554a8c` adds
`tests/interface_events_last_disconnected_probe.rs`
(`a_client_stopped_after_its_stream_ended_leaves_disconnected_as_its_last_event`,
`a_client_with_no_retries_left_leaves_disconnected_as_its_last_event`),
makes `drain_quiet` in `tests/interface_events_give_up_probe.rs` assert the
stream stayed open like its twin in `tests/interface_events_probe.rs`, moves
`Queued`, `DriveSpec` and `shared_instance_state_drive_consumer_with` from
`tests_parts/two_transport_shared_instance_state_events.rs` into
`tests_parts/two_transport_shared_instance_state_events_spec.rs`
(`include!`d from `transport/tests.rs`), adds
`Queued::DisconnectWith(DisconnectReason)` and pins it in
`two_transport_shared_instance_disconnect_reasons.rs`
(`shared_instance_disconnect_reasons_consumer_sends_the_reason_the_drop_carried`:
a queued `Reset` reads `DisconnectedWithReason { Reset }`), renames the test
helper `outgoing_request_count` to `sent_path_request_count` in the three
`two_transport_resolve_destination*.rs` files so it no longer shadows the
`PathRequests` method it wraps, rewords the `tests/response_cap_tracker_api.rs`
header (a zero cap refuses every packet-form response; a Resource response
with no data and no metadata measures zero and goes out), and registers the
new probe in `crate_readme_sections.rs`. `d55a4f0e` has the
`ProofRequestedHandler` rustdoc (`destination_parts/module_core.rs`) state
that the callback must not panic because it runs without a panic guard,
unlike `RNS/Link.py:966-968`; names `METADATA_LENGTH_PREFIX_LEN` in
`resource/tests_split_metadata.rs` instead of "3-byte"; and has the
CHANGELOG cite `HdlcStreamExit` at its new file and name the adopted probe.
`1bc1e388` shares three integration-test helpers that each test binary had
carried its own copy of, one helper per file under `tests/support/`, pulled
in with a `#[path]` include by the binaries that use it:
`tests/support/free_loopback_port.rs` replaces the eleven copies of
`free_loopback_port`, `tests/support/client_transport.rs` the eight copies
of `client_transport`, and `tests/support/compile_fail.rs` the three copies
of the `rustc` harness (`Scratch`, `deps_dir`, `candidate_rlibs`, `rustc`) in
`tests/breaking_changes_compile_fail.rs`, `tests/link_proof_strategy_api.rs`
and `tests/dial_failure_reason_contract_probe.rs`, with `Scratch::new`
taking the per-file scratch label and `link_proof_strategy_api`'s scratch
directory gaining the thread-name component the other two already had.
`7752a883` has the module header of `tests/response_cap_tracker_api.rs` say
that a zero cap puts every packet-form response over it, agreeing with the
test doc comment `62554a8c` reworded in the same file.

Fork commits `92346ece`, `2624206e`, `ac841458` and `4ed2ebec`:
Python-in-the-loop link proof strategy interop. Four link-proof-strategy
commits above: a Python RNS initiator sends one plain link packet to a Rust
destination held at `ProofStrategy::App` with no callback and watches its
`PacketReceipt` stay `SENT` until the Rust application proves the packet
through `Transport::prove_link_packet`, after which it reads `DELIVERED`
(`crates/apps/reticulumd/tests/python_channel_interop_parts/python_to_rust_link_proof_strategy.rs`
included from `crates/apps/reticulumd/tests/python_channel_interop.rs`, with
the `link-data-receipt` client arm of
`crates/apps/reticulumd/tests/support/python_channel_endpoint.py`), the
release section's Python-in-the-loop proof rows.

Fork commits `b5358d0f`, `78fb99eb`, `bfe21650`, `81cb1d40`, `69bbcd91` and
`151b345f`: release 0.18.0. The first retargets the promotion-sensitive pins
to the literal 0.18.0 label, since a released section is frozen:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
expects the full-hash contract to cover `0.18.0`, `0.17.0`, `0.16.0` and
`0.15.1` with no `Unreleased` label and the bullet-cite contract the same
four, and the two version pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` read `0.18.0`. The
same commit has the include-set pin of
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe2.rs`
read the release-docs-contract bullet of the newest release section that
carries one, through `newest_release_docs_contract_bullet`, in place of the
literal 0.17.0 section, with a fixture
(`newest_release_docs_contract_bullet_skips_releases_without_one`) for the
newest-first selection; gives
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs`
a 0.18.0 twin
(`readme_patch_list_opens_with_the_0_18_0_block_and_keeps_the_0_17_0_paragraph`)
asserting that the 0.18.0 block opens the list, the 0.18.0, 0.17.0, 0.16.0
order and the 0.18.0 items, while the 0.17.0 test
(`readme_patch_list_keeps_the_0_17_0_block_above_the_0_16_0_paragraph`)
keeps its order and its needles through a shared const; and adds
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_18_0_probe.rs`,
included from `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`,
which pins the heading date, the one `### Breaking` bullet with its lint
name, cast and `Migration:` clause, the semver sentence of the version
bullet, the `### Fixed` subsection and the README patch-list order. The
second bumps the crate version to 0.18.0 at every manifest and
consumer-snippet site (`Cargo.toml`, `crates/libs/rns-transport/Cargo.toml`,
`crates/apps/reticulumd/Cargo.toml`, `crates/apps/rns-tools/Cargo.toml`,
the snippet in `crates/libs/rns-transport/README.md` and
`docs/getting-started.md`) and in `Cargo.lock` and
`crates/libs/rns-transport/fuzz/Cargo.lock`; the root `VERSION` file stays.
The third promotes `## Unreleased` to `## 0.18.0 - 2026-11-01` in the crate
`CHANGELOG.md` with a `### Breaking` subsection first, listing the one
break (the data-carrying `SharedInstanceEvent` variants end the integer
cast of its unit variants) with its migration, a version bullet at the head
of `### Changed` (the announce field, the minor-bump reasoning, the `cargo
semver-checks` result against `v0.17.0` with its one tolerated lint, and
the contract tests that pin the release), a test-only bullet for the
release docs contract parts, and a new `### Fixed` holding the
`Transport::await_path` deadline fix beside the
`delivery::await_link_activation` bullet moved out of `### Changed`. The
fourth adds the 0.18.0 paragraph to the `## Patch list` of
`crates/libs/rns-transport/README.md`, folding it into the intro sentence
and leaving the 0.17.0 block as a standalone paragraph with its bullets
unchanged. The fifth adopts
`crates/libs/rns-transport/tests/link_activation_max_timeout_probe.rs`
(`max_timeout_resolves_when_the_link_activates`: a link that activates over
loopback TCP returns `Ok(())` under `Duration::MAX`, and a second unbounded
wait on the active link returns at once), the positive control of
`tests/link_activation_deadline_api.rs`. The sixth extends
`release_0_18_0_probe.rs` with three pins over the release notes a reader
relies on: every one of the seven `### Added` items is named by the
identifiers a consumer greps for, the version bullet says the semver run
found the one tolerated lint and 0 others, and the `### Fixed` bullet for
`delivery::await_link_activation` cites the adopted positive control at a
path that exists. The ledger commits that cite the six commits above touch
only this file and the crate `CHANGELOG.md`.

## 0.17.0 (upstream 0.14.0)

Every file changed since the `0.16.0` release and the patch each change
belongs to. Patch ids: J1 is destination lookup, J2 is ledger contracts,
J3 is response outcomes, J4 is shared-instance state, J5 is batch hygiene.
The `destination lookup` patch is fork commits `5246fc9c`, `15278355`,
`e8e64626`, `20d67e43`, `1c74645b`, `49a5b27f`, `fad0f72e`, `f24e4ec3`,
`5093b5b6`, `338811b0` and `94d76ac8`; the `ledger contracts` patch is fork
commits `d2f871f7`, `e8e64626`, `f24e4ec3`, `0b86c14b`, `338811b0` and
`94d76ac8`; the `response outcomes` patch is fork commits `d6cfbb58`,
`7ef891be`, `79aae7ed`, `72242c71`, `c627c6d7`, `dea9af76`, `d2854884`
and `c18ea340`; the `shared-instance state` patch is fork commits
`b87cd69a`, `42795c1c`, `c4704519`, `43b03644`, `d62ab8b3`, `80b0c73e`,
`28c9973d`, `53c6267a`, `32bd4b00`, `f36f1b7b` and `24f178dd`; the `batch
hygiene` patch is fork commits `0b5b2dff`, `09ee7c45` and `7cfab1ef`; the
`Python-in-the-loop request outcome interop` patch carries no other id and is
fork commit `79aae7ed`, also a `response outcomes` commit; the `release 0.17.0`
patch carries no other id and is fork commits `972318f6`, `a3451134`,
`4b2208f3`, `f0c32509`, `7fc78269`, `e2e9cdc6`, `8b7619b7`, `e6f5dc52`,
`92568aa7`, `1facb7a4`, `81d19f77`, `3fc9bbd4`, `5e64379e`, `b724477f`,
`c9ed6456`, `ea1b3446`, `ced5eeb1`, `1f69d695`, `26c1fdc7`, `cd22920e`,
`e48b07d4` and `fc5cf7f5`.

| File | Patch |
| --- | --- |
| `Cargo.lock` | release 0.17.0 |
| `Cargo.toml` | release 0.17.0 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | ledger contracts, release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/release_frozen_sections_probe2.rs` | ledger contracts |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/crate_readme_sections.rs` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/readme_patch_list.rs` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe.rs` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe2.rs` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe3.rs` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe4.rs` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_notes_breaking.rs` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs` | release 0.17.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | destination lookup, ledger contracts, response outcomes, shared-instance state, release 0.17.0 |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | response outcomes, Python-in-the-loop request outcome interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_to_rust_request_handler.rs` | batch hygiene |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_to_rust_request_outcome.rs` | response outcomes, batch hygiene, Python-in-the-loop request outcome interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.17.0 |
| `crates/libs/rns-transport/CHANGELOG.md` | destination lookup, response outcomes, shared-instance state, batch hygiene, release 0.17.0 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.17.0 |
| `crates/libs/rns-transport/README.md` | destination lookup, response outcomes, shared-instance state, release 0.17.0 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.17.0 |
| `crates/libs/rns-transport/src/destination/request/inbound.rs` | response outcomes |
| `crates/libs/rns-transport/src/destination/request/mod.rs` | response outcomes |
| `crates/libs/rns-transport/src/destination/request/outcome.rs` | response outcomes |
| `crates/libs/rns-transport/src/iface/local.rs` | shared-instance state |
| `crates/libs/rns-transport/src/iface/tcp_client.rs` | shared-instance state |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs` | destination lookup, batch hygiene |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance.rs` | shared-instance state |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_reconnect.rs` | shared-instance state |
| `crates/libs/rns-transport/src/transport/mod.rs` | shared-instance state |
| `crates/libs/rns-transport/src/transport/request_dispatch.rs` | response outcomes |
| `crates/libs/rns-transport/src/transport/shared_instance.rs` | shared-instance state |
| `crates/libs/rns-transport/src/transport/tests_parts/reticulum_path_restore_destination_desc_probe.rs` | destination lookup |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_destination_desc.rs` | destination lookup |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_destination_desc_probe.rs` | destination lookup |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_destination_desc_probe2.rs` | destination lookup, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback.rs` | batch hygiene, release 0.17.0 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_outcome.rs` | response outcomes |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_outcome_probe.rs` | response outcomes |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_outcome_probe2.rs` | response outcomes, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_outcome_probe3.rs` | response outcomes, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe16.rs` | shared-instance state |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_reconnect.rs` | shared-instance state |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events.rs` | shared-instance state, batch hygiene, release 0.17.0 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe.rs` | shared-instance state |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe2.rs` | shared-instance state, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe3.rs` | shared-instance state, batch hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe4.rs` | shared-instance state, batch hygiene, release 0.17.0 |
| `crates/libs/rns-transport/src/transport/tests.rs` | destination lookup, response outcomes, shared-instance state, batch hygiene |
| `crates/libs/rns-transport/tests/connect_events_api.rs` | release 0.17.0 |
| `crates/libs/rns-transport/tests/connect_events_log_api.rs` | release 0.17.0 |
| `crates/libs/rns-transport/tests/destination_desc_api.rs` | destination lookup |
| `crates/libs/rns-transport/tests/request_handler_api.rs` | response outcomes |
| `crates/libs/rns-transport/tests/request_receipt_api.rs` | response outcomes |
| `crates/libs/rns-transport/tests/shared_instance_api.rs` | shared-instance state |
| `docs/fork/PATCHSET.md` | destination lookup, response outcomes, shared-instance state, batch hygiene, release 0.17.0 |
| `docs/getting-started.md` | release 0.17.0 |

Fork commits `5246fc9c`, `15278355`, `e8e64626`, `20d67e43`, `1c74645b`,
`49a5b27f`, `fad0f72e`, `f24e4ec3`, `5093b5b6`, `338811b0` and `94d76ac8`:
J1, destination lookup. `5246fc9c` adds `Transport::destination_desc`
beside `destination_identity` in
`links_parts/transport_sections/close_channel.rs`: the same lookup in the
announced-destination map, returning the stored `DestinationDesc` (whose
`name` is the announce's truncated name hash, so callers compare with
`as_name_hash_slice()`) instead of the identity alone; the entry outlives
`expire_path` and is pruned only by `deregister_destination`. Pinned by
`two_transport_destination_desc.rs`; the README link section and the crate
CHANGELOG describe it. `15278355` adds
`two_transport_destination_desc_probe.rs`, which opens a link with the desc
the accessor returns, checks the zero-padded name, and shows
`deregister_destination` pruning the desc and the identity together.
`e8e64626` pins the README's description of `destination_desc` in
`fork_release_docs_contract.rs`. `20d67e43` records the restore of a cached
path table as the map's other fill site in the accessor's rustdoc, qualifies
the README's link claim with the path it still needs, and adds the test-only
Changed bullet to the crate CHANGELOG. `1c74645b` adds
`reticulum_path_restore_destination_desc_probe.rs`, which shows a restored
path table filling the map with the announced identity and a desc that has
outlived `expire_path` still refused by `link` with `NoPath`. `49a5b27f`
moves the map lookup both accessors share into a private
`single_out_destination` helper in `close_channel.rs`, names the restore
fill site in the README and CHANGELOG prose, pins the README's
`DestinationName::new` contrast in `fork_release_docs_contract.rs`, and
renames the loopback test to say it survives `expire_path`. `fad0f72e` adds
`two_transport_destination_desc_probe2.rs`, which resolves two announced
peers to their own entries through the shared lookup and calls the two
accessors concurrently. `f24e4ec3` adds a `destination_desc` snippet to the
README link section, run verbatim by `tests/destination_desc_api.rs` over a
loopback `TcpServer`/`TcpClient` pair and registered with the README snippet
pin in `fork_release_docs_contract.rs`, and names `Identity.recall` as the
loose Python analogue in the accessor's rustdoc. `5093b5b6` runs the
concurrent accessor pin on a two-worker runtime with the accessor batches as
spawned tasks, turns ingress control off on the two-peer probe's connector
in place of a one-second announce spacing, and makes the link probe assert
that neither accessor self-learns on the announcing side. `338811b0` adopts
the README snippet block pin in `fork_release_docs_contract.rs`, which wants
the link-section snippet as one contiguous block in
`tests/destination_desc_api.rs`, and the cold-start test in that file, which
runs the snippet before the announce is learned and again after. `94d76ac8`
cites the Python analogue as `RNS/Identity.py::recall` in the accessor's
rustdoc, names the snippet's free variables in the README lead-in, and wraps
the link-section paragraph at its neighbours' width. No library behaviour
changes beyond the new accessor.

Fork commits `d2f871f7`, `e8e64626`, `f24e4ec3`, `0b86c14b`, `338811b0` and
`94d76ac8`:
J2, ledger contracts. No library behaviour changes. `d2f871f7` extends the
full-hash ledger pin in `ledger_contract.rs` to the open `Unreleased`
section and lets the manifest-version pin in
`release_frozen_sections_probe2.rs` admit an `## Unreleased` stub while the
manifest version is the newest fork tag reachable from HEAD, with fixtures
for both arms. `e8e64626` makes the manifest-version pin say when it skips
the stub rule for want of a reachable fork tag. `f24e4ec3` and `338811b0`
extend the README snippet pins in `fork_release_docs_contract.rs` to the
link-section block. `0b86c14b` pins the stub above the first release
section, refusing one that sits below the manifest-version heading, with a
fixture for the misplaced case; `94d76ac8` makes that fixture assert the
position message's own wording rather than a word the release-tree message
shares.

Fork commits `d6cfbb58`, `7ef891be`, `79aae7ed`, `72242c71`, `c627c6d7`,
`dea9af76`, `d2854884` and `c18ea340`:
J3, response outcomes. The library behaviour changes are: a request handler
can learn what became of the response it returned. `d6cfbb58` adds
`InboundRequest::track_outcome` (`destination/request/inbound.rs`), which
arms a slot the request dispatcher (`transport/request_dispatch.rs`) resolves
after the handler has returned, and the `ResponseOutcome` enum with its
`ResponseOutcomeReceiver` future (`destination/request/outcome.rs`,
re-exported beside `InboundRequest`). `Packet` means the `RESPONSE` packet
reached at least one interface, which is all a packet response can report
since RNS proves no packet response (crate README, `## Delivery proofs on a
link`); `Resource` carries the `OutboundResult` of every response that leaves
as a resource, the `Resource` form and an oversize `Value` or `Bytes` alike;
`NotSent` covers a handler that returned `None`, a link no longer able to
exchange data, a send that failed before dispatch (a packet that would not
build, a link without an ingress interface, metadata that does not pack, a
packet that reached no interface), a handler that panicked after tracking,
and a response task that `Transport::stop` or `cancel` aborted: every path
that drops the sender. A handler that never calls `track_outcome` keeps the
dispatcher's previous control flow: the transfer's `OutboundOutcome` is
dropped unawaited and the task ends once the response is registered; only a
tracked response makes the task await the verdict, outside every guard.
`InboundRequest::new`, which is crate-private, now takes the decoded
`RequestFrame` and the slot. `RequestHandler`, `RequestResponse` and every
`InboundRequest` getter are unchanged. The README request-handler section
describes the accessor; `fork_release_docs_contract.rs` scans the new file,
lists `ResponseOutcomeReceiver` among the private-field structs and
`ResponseOutcome` among the `non_exhaustive` enums;
`tests/request_handler_api.rs` registers a handler that tracks its outcome
and `tests/request_receipt_api.rs` matches `ResponseOutcome` with a wildcard
arm. `7ef891be` pins the verdicts on the loopback request pair in
`two_transport_loopback_requests_outcome.rs` (included from `tests.rs`),
including the packet that reaches no interface and the responder that stops
mid-transfer. `79aae7ed` adds `python_to_rust_request_outcome.rs` (included
from `python_channel_interop.rs`): a Python requester taking a 48 KiB reply
as a response Resource resolves `Resource(Complete)` on the Rust handler, a
short reply resolves `Packet`. `72242c71` adds
`two_transport_loopback_requests_outcome_probe.rs`: a dropped receiver still
delivers the response, a link the handler closed before answering resolves
`NotSent` for both response forms, a handler awaiting its own receiver wedges
only itself, and a `track_outcome` call made after the handler returned
resolves `NotSent` once the request drops. `c627c6d7` pins the README
request-handler paragraph in `fork_release_docs_contract.rs`, raises its
docs-walker floor, says in the `track_outcome` rustdoc that the call belongs
inside the handler, names the two types in the module doc, pins the receiver
as `Send + Sync` and as a future in `tests/request_receipt_api.rs`, and
makes the crate CHANGELOG cite the README's proofs section by heading alone;
it also waits for the oversize verdicts under the resource budget and marks
the last loopback test with the lock lint. `dea9af76` adds
`two_transport_loopback_requests_outcome_probe2.rs`: a receiver awaited in a
task the handler spawned, two requests in flight on one link each resolving
their own verdict, and a request that arrived as a request Resource; it also
formats the included outcome test files with the repo rustfmt config.
`d2854884` names the rule behind `NotSent` in the rustdoc and the README,
every path that drops the sender, a handler that panics after tracking
included, and pins that arm in the second probe file while a sibling request
on the link is still answered. `c18ea340` adds
`two_transport_loopback_requests_outcome_probe3.rs`: a handler that panics
after tracking while a second tracked request on the same link is still
parked, the reap of the panicked task leaving that sibling to resolve
`Packet`; a request that arrived as a request Resource whose handler panics
after tracking; and the README's spawned awaiter on a multi-thread runtime;
it also makes the README paragraph pin in `fork_release_docs_contract.rs`
require the panicking-handler arm and the dropped-sender rule.

Fork commits `b87cd69a`, `42795c1c`, `c4704519`, `43b03644`, `d62ab8b3`,
`80b0c73e`, `28c9973d`, `53c6267a`, `32bd4b00`, `f36f1b7b` and `24f178dd`:
J4, shared-instance state. The library behaviour changes are: a client
attached to a shared instance can follow its connection state. `b87cd69a`
adds the `SharedInstanceEvent` enum, `#[non_exhaustive]` with `Connecting`,
`Connected` and `Disconnected`, and
`SharedInstanceOptions::with_state_events` (`transport/shared_instance.rs`,
the enum re-exported in `transport/mod.rs`), and the additive
`TcpClient::with_connect_events` and `LocalUnixClient::with_connect_events`
with their `connect_events_enabled` getters (`iface/tcp_client.rs`,
`iface/local.rs`), which fire on every established stream, the first
included, where `with_reconnect_events` fires from the second on.
`attach_shared_instance` (`links_parts/transport_sections/shared_instance.rs`)
opens a third `mpsc::channel(8)` for the connects beside the reconnect and
disconnect channels and sends the first `Connecting` after the slot is
taken and before the consumer is spawned, so it precedes every `Connected`
even when the client has already connected. The consumer's `run`
(`links_parts/transport_sections/shared_instance_reconnect.rs`) takes the
connect receiver and the state sender as parameters; its select is biased
disconnects, then connects, then reconnects, and it sends `Disconnected`
then `Connecting` once a disconnect's flush, which runs only while attached,
has run and `Connected` on each connect, every event with `try_send` and a
debug line when the channel is full. The sender is a parameter rather than
a field so that it drops when
the task returns: the re-announce task clones the consumer and outlives a
detach by `reconnect_wait` plus the grace, and must not hold the stream
open. `connected_to_shared_instance`, the tunnel synthesis, the flush and
the re-announce are unchanged. `42795c1c` adds
`two_transport_shared_instance_state_events.rs` (included from
`tests.rs`): `shared_instance_state_events_follow_a_tcp_restart`,
`shared_instance_state_consumer_reports_connected_and_serves_the_reconnect`,
`shared_instance_state_consumer_orders_a_whole_cycle`,
`shared_instance_state_events_wait_in_connecting_while_the_listener_is_down`,
`shared_instance_state_events_follow_a_unix_restart` on unix targets and
`shared_instance_state_events_full_channel_drops_at_debug_without_stalling`;
the hand-driven consumer tests in
`two_transport_shared_instance_reconnect.rs` and
`two_transport_shared_instance_probe16.rs` gain the third channel.
`c4704519` describes the stream in the README shared-instance section, with
a second snippet that reads it until the detach ends it, run verbatim by
`tests/shared_instance_api.rs`, extends the `LocalUnixClient` getter list
with `connect_events_enabled`, and pins the paragraph, the second fence,
the `non_exhaustive` attribute and the five new public items in
`fork_release_docs_contract.rs`. `43b03644` adds
`two_transport_shared_instance_state_events_probe.rs` (included from
`tests.rs`):
`shared_instance_state_stream_ends_on_stop_without_a_disconnected`,
`shared_instance_state_refused_attach_sends_nothing_and_ends_the_stream`,
`shared_instance_state_dropped_receiver_keeps_the_consumer_serving`,
`shared_instance_state_events_follow_two_tcp_restarts` and
`shared_instance_state_detach_while_connecting_ends_the_stream`; adds the
client-level connect-event pins
`tcp_client_reports_connect_events_on_every_connection_the_first_included`
(`iface/tcp_client.rs`, which also gains the `connect_events_enabled`
rustdoc its unix twin had) and
`local_unix_connect_client_reports_connect_events_on_every_connection_the_first_included`
(`iface/local.rs`, whose getter test also reads `connect_events_enabled`);
and in `two_transport_shared_instance_state_events.rs` reuses the sibling
`SHARED_INSTANCE_RECONNECT_WAIT` in place of its own copy, mirrors the
posture and slot asserts into the unix restart and the listener-down test,
and pins the skipped-flush record of the hand-driven cycle, whose consumer
runs unattached. `d62ab8b3` qualifies the `Disconnected` and
`with_state_events` rustdoc (`transport/shared_instance.rs`) and the README
paragraph for the unattached drop (the flush runs only while attached; a
drop queued before a detach is still served), retained sender clones (a
kept `SharedInstanceOptions` clone holds the stream open) and storm
interleaving (cycles may nest), extends the `run` rustdoc's loss argument
to the connect channel, and adds the two README claims to
`fork_release_docs_contract.rs`. `80b0c73e` adds
`two_transport_shared_instance_state_events_probe2.rs` (included from
`tests.rs`):
`shared_instance_state_retained_options_clone_keeps_the_stream_open_after_detach`,
`shared_instance_state_consumer_serves_a_queued_drop_before_the_stream_ends`
and `shared_instance_state_consumer_nests_the_cycles_under_a_storm`; aligns
the remaining doc twins (the `run` and `attach_shared_instance` rustdoc,
the state-events test-file header and the `transport/mod.rs` module
comment) with those qualifications and gives `reconnect_events_enabled` in
`iface/tcp_client.rs` the getter rustdoc its unix twin had; names the shape a
drop queued before a detach reads
as, `Disconnected`, `Connecting`, in the `Disconnected` and
`with_state_events` rustdoc and the README; pins the retained `Connecting`
in the full-channel test and the exact reconnect record of the hand-built
consumer; and shares the README rust-fence collector between the two pin
tests in `fork_release_docs_contract.rs`. `28c9973d` makes the consumer's
`run` (`links_parts/transport_sections/shared_instance_reconnect.rs`)
serve what the exited worker left queued before it returns: the select
broke on the first closed channel, so with the worker's three senders gone
the empty and closed disconnect channel ended the task before a queued
connect was polled; now a closed channel leads into a `try_recv` drain of
the queued disconnects, each served as the live arm serves it, then the
queued connects, each `Connected`, while a cancel still returns at once
and queued reconnects are left; `attach_shared_instance`
(`links_parts/transport_sections/shared_instance.rs`) sets
`connected_to_shared_instance`, when the slot still holds the interface,
before it sends `Connecting`, so a reader of that event finds the posture
on; a refused attach sends nothing, and in the documented attach/stop race
the attach returns `Ok` and `Connecting` goes out with the posture off, the
stream ending at once; and it adds
`two_transport_shared_instance_state_events_probe3.rs` (included from
`tests.rs`):
`shared_instance_state_consumer_serves_a_queued_connect_before_the_stream_ends`
and
`shared_instance_state_consumer_reads_a_queued_connect_while_disconnects_stay_open`.
`53c6267a` pins the full-channel test's drop record to its four events in
`two_transport_shared_instance_state_events.rs`, which also gains the
read-to-end helper the hand-driven consumer tests there and in
`two_transport_shared_instance_state_events_probe2.rs` and
`two_transport_shared_instance_state_events_probe3.rs` share, and adds the
queued-drop and queued-connect README claims to
`fork_release_docs_contract.rs`. `32bd4b00` names the closed channel in
the `with_connect_events` rustdoc twins (`iface/tcp_client.rs`,
`iface/local.rs`), wraps the `transport/mod.rs` module comment and
corrects the snippet-runner doc in `tests/shared_instance_api.rs`.
`f36f1b7b` adds `two_transport_shared_instance_state_events_probe4.rs`
(included from `tests.rs`), which pins the drain and the posture order:
`shared_instance_state_consumer_drains_a_queued_drop_then_the_queued_connect`,
`shared_instance_state_consumer_leaves_a_queued_reconnect_when_the_worker_is_gone`,
`shared_instance_state_consumer_cancelled_before_it_polls_serves_nothing_queued`
and
`shared_instance_state_connecting_is_not_sent_before_the_connected_posture_is_set`.
`24f178dd` qualifies the posture-before-`Connecting` claim in the
`with_state_events` rustdoc (`transport/shared_instance.rs`), the attach
comment (`links_parts/transport_sections/shared_instance.rs`), the README
and the CHANGELOG: the posture is set before `Connecting` only when the
slot still holds the interface, and in the documented attach/stop race
`Connecting` goes out with the posture off; pins the README's qualified
sentence in `fork_release_docs_contract.rs`; and has the consumer's drain
(`links_parts/transport_sections/shared_instance_reconnect.rs`) log the
disconnects and connects it served at debug when it served anything, the
quiet exit staying silent.

Fork commits `0b5b2dff`, `09ee7c45` and `7cfab1ef`:
J5, batch hygiene. No library behaviour changes. `0b5b2dff` shares three
test helpers that had grown a per-file twin: `connector_with` in
`two_transport_loopback.rs` takes an optional `InterfaceSharedConfig` for
the `TcpClient` iface, so `two_transport_destination_desc_probe2.rs` drops
its ingress-control copy of `connector`; `RequestHandlerRecord::handler_with`
in `python_to_rust_request_handler.rs` runs a hook on each request before it
answers, so `TrackedHandlerRecord` in `python_to_rust_request_outcome.rs`
delegates its `track_outcome` call instead of repeating the handler body;
and `shared_instance_state_drive_consumer_with` in
`two_transport_shared_instance_state_events.rs` drives the hand-built
consumer from a `DriveSpec` (the events queued, the senders closed before
the run, a cancel before the first poll, the exit message), so the eight
hand-driven arrange blocks (the wrapper in that file and seven probe sites
in
`two_transport_shared_instance_state_events_probe2.rs`,
`two_transport_shared_instance_state_events_probe3.rs` and
`two_transport_shared_instance_state_events_probe4.rs`) become calls with the
same queued order, channel capacities and asserts. `09ee7c45` drops three
outcome probe tests that re-pinned a sibling:
`two_transport_loopback_request_outcome_awaited_in_a_task_the_handler_spawned`
in `two_transport_loopback_requests_outcome_probe2.rs` repeated
`two_transport_loopback_request_packet_response_outcome_is_packet` from
`two_transport_loopback_requests_outcome.rs` (the receiver's `Send +
'static` bound is pinned by `tests/request_receipt_api.rs`), and
`two_transport_loopback_request_resource_form_request_panic_after_tracking_resolves_not_sent`
and
`two_transport_loopback_request_panic_after_tracking_reaches_a_spawned_awaiter_multi_thread`
in `two_transport_loopback_requests_outcome_probe3.rs` both repeated
`two_transport_loopback_request_handler_panicking_after_tracking_resolves_not_sent`
from the second probe file (the packet and Resource request forms converge
on one spawned task in `transport/request_dispatch.rs`, and the multi-thread
flavour changes no code path). `7cfab1ef` moves the `#[cfg(test)]`
`get_handler` accessor from `links_parts/transport_sections/close_channel.rs`
into `transport/tests.rs`, which is already compiled only under test.

Fork commit `79aae7ed`: Python-in-the-loop request outcome interop. The
third response-outcomes commit above: a Rust handler that tracks its
outcome against a Python requester
(`crates/apps/reticulumd/tests/python_channel_interop_parts/python_to_rust_request_outcome.rs`
included from `crates/apps/reticulumd/tests/python_channel_interop.rs`)
resolves `Resource(Complete)` for a 48 KiB reply and `Packet` for a short
one, the release section's Python-in-the-loop proof rows.

Fork commits `972318f6`, `a3451134`, `4b2208f3`, `f0c32509`, `7fc78269`,
`e2e9cdc6`, `8b7619b7`, `e6f5dc52`, `92568aa7`, `1facb7a4`, `81d19f77`,
`3fc9bbd4`, `5e64379e`, `b724477f`, `c9ed6456`, `ea1b3446`, `ced5eeb1`,
`1f69d695`, `26c1fdc7`, `cd22920e`, `e48b07d4` and `fc5cf7f5`:
release 0.17.0. The first retargets the promotion-sensitive pins to the
literal 0.17.0 label, since a released section is frozen:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
expects the full-hash contract to cover `0.17.0`, `0.16.0` and `0.15.1`
and the bullet-cite contract the same three, and the two version pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` read `0.17.0`. The
same commit relaxes the minor-bump rule in
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs` for an
additive minor: the `### Breaking` verdict moves into
`breaking_subsection_verdict`, a pure helper over the lines of the release
section, which still requires a `Migration:` clause on every bullet when
bullets are present and, when none are, requires the prose to open with
the exact `None. This minor release is additive;` sentence followed by a
non-empty reason; five fixture tests pin a bare `None.`, the additive
sentence with a reason, a bullet without and with a migration, and an
empty subsection. The same file gains a 0.17.0 twin of the patch-list
test, asserting the 0.17.0, 0.16.0, 0.15.1 order and the 0.17.0 block's
items, with the 0.16.0 needle list shared through a const. The second
bumps the crate version to 0.17.0 at every manifest and consumer-snippet
site (`Cargo.toml`, `crates/libs/rns-transport/Cargo.toml`,
`crates/apps/reticulumd/Cargo.toml`, `crates/apps/rns-tools/Cargo.toml`,
the snippet in `crates/libs/rns-transport/README.md` and
`docs/getting-started.md`) and regenerates `Cargo.lock` and
`crates/libs/rns-transport/fuzz/Cargo.lock`; the root `VERSION` file and
the `x509-parser` pin stay. The third promotes `## Unreleased` to
`## 0.17.0 - 2026-10-27` in the crate `CHANGELOG.md` with a `### Breaking`
subsection first, whose one sentence says the release is additive and
why in place of a list, and a version bullet at the head of `### Changed`
(the announce field, the minor-bump reasoning, the `cargo semver-checks`
result against `v0.16.0`, 0 major and 0 minor with the additive changes
below the tool's default lint level (as `a11e4c23` later words it), and the
contract tests that pin the release). The fourth amends the versioning
paragraph of
`crates/libs/rns-transport/README.md`: a fork release that only fixes bugs, or
adds API a consumer need not opt into, bumps the patch digit (as `92568aa7`
later words it), a fork release that adds public API may bump the minor digit
so the digit tells a consumer there is new surface to opt into, and `0.17.0`
is the first such additive minor; the 0.15.0 clause and the upstream-rebase
sentence are kept. It also adds the 0.17.0 paragraph to the `## Patch list`,
folding it into the intro sentence (the destination lookup, the responder
outcome, the shared-instance state events, the line telling consumers
`AddressHash::new_from_hex_string` has validated its input since 0.14.1, and
the test-only hygiene) and leaving the 0.16.0 block as a standalone paragraph
with its bullets unchanged. The fifth carries two test-only precision edits:
`connector_with` in
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback.rs`
asserts the `bool` that `set_shared_config` returns instead of discarding
it, and the `DriveSpec` doc in
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events.rs`
and the cancel test header in
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_state_events_probe4.rs`
say the consumer's cancel token is cancelled before the poll, not the
transport. The ledger promotion itself touches only this file and names
the Python-in-the-loop request outcome interop patch above. The sixth
splits `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` into
included parts: the root keeps the shared helpers and includes
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/request_layer_api_docs.rs`
(the rustdoc citation, private-field and `non_exhaustive` pins),
`crate_readme_sections.rs` (the README section and snippet pins),
`release_notes_breaking.rs` (the `### Breaking` verdict, the minor-bump
test and its fixtures) and `readme_patch_list.rs` (the patch-list and
Codex bullet pins), with every test name and body unchanged. The seventh
adopts
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe.rs`,
included from the same root, whose four tests hold the 0.17.0
`### Breaking` body to the whole additive sentence
(`release_0_17_0_breaking_is_exactly_the_additive_sentence`), the
version bullet to the semver verdict
(`release_0_17_0_version_bullet_records_the_semver_verdict`), the README
policy to the digit each kind of release bumps
(`crate_readme_release_policy_names_the_digit_each_release_kind_bumps`)
and the register's `AddressHash::new_from_hex_string` claim against the
crate (`release_0_17_0_register_hex_parsing_claim_holds_against_the_crate`).
The eighth adds two fixtures to `release_notes_breaking.rs`, the additive
sentence without a reason clause and the additive sentence beside bullets,
and the rule the second needs: prose beside bullets must not open with the
additive sentence, since a section cannot both say `None.` and list
changes; the minor-bump test also requires the README policy to say an
additive release may bump the minor digit; and in `readme_patch_list.rs`
the 0.16.0 block test is renamed
`readme_patch_list_keeps_the_0_16_0_block_above_the_0_15_1_paragraph` for
what it pins, while the 0.17.0 twin drops its copy of the 0.16.0 needle
loop. The ninth tightens the release prose: the versioning paragraph of
`crates/libs/rns-transport/README.md` says a release that only fixes bugs,
or adds API a consumer need not opt into, bumps the patch digit (the
probe's needle follows), the version bullet of the crate `CHANGELOG.md`
names the probe, its ledger-contracts bullet says the full-hash pin covered
`## Unreleased` during the cycle and names `0.17.0` now, a new test-only
bullet records the split, the fixtures, the README needle and the rename,
and the legend above says the interop patch's commit is also a `response
outcomes` commit. The tenth renames the probe's first test to
`release_0_17_0_breaking_is_exactly_the_additive_sentence` and its
constant to `ADDITIVE_BREAKING_SENTENCE`, so the probe reads on its own
terms. The eleventh narrows the probe's semver pin to the version bullet
itself, the one `### Changed` bullet that opens with the crate version, and adds
`release_0_17_0_ledgers_name_the_shared_interop_commit_and_the_promoted_pin`,
which holds this file's legend to the shared interop commit wording and the
CHANGELOG ledger-contracts bullet to the promoted pin wording. The twelfth
adopts
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe2.rs`,
included from the same root, whose four tests require the `### Breaking`
verdict to reject prose placed before the additive sentence
(`breaking_verdict_rejects_prose_placed_before_the_additive_sentence`) and
bullets followed by it
(`breaking_verdict_rejects_bullets_followed_by_the_additive_sentence`), and
hold the CHANGELOG release headings to newest-first order with ISO dates
(`changelog_release_headings_read_newest_first_with_iso_dates`) and the
root's include list to the part files on disk, each named by the CHANGELOG
bullet that records the split
(`every_release_docs_contract_part_is_included_once_and_named_by_the_changelog`);
the same commit makes the 0.17.0 patch-list test in `readme_patch_list.rs`
require its block to be the first in the list, and adds the README's
upstream-rebase sentence to the policy needles in `release_0_17_0_probe.rs`.
The thirteenth corrects the 0.17.0 register of
`crates/libs/rns-transport/README.md`, whose responder-outcome item named the
`Resource` variant's payload `OutboundOutcome` where the type is
`OutboundResult`, and adds the `Resource(OutboundResult)` needle to the 0.17.0
block test in `readme_patch_list.rs`. The fourteenth changes the release
headings pin in `release_0_17_0_probe2.rs` to read only the digit-leading
`## ` headings, so an `## Unreleased` stub above them is skipped while a
digit-leading heading that does not read `## X.Y.Z - YYYY-MM-DD` is still
rejected, with the parse in a `release_headings` helper that
`release_headings_skip_an_unreleased_stub_and_reject_a_malformed_release_heading`
exercises on fixtures. The fifteenth adds
`crates/libs/rns-transport/tests/connect_events_api.rs`, whose two tests drive
`TcpClient::with_connect_events` and `LocalUnixClient::with_connect_events`
from outside the crate: the `connect_events_enabled` getter reports the
installed sender, the first established stream fires a connect event carrying
the interface address while the reconnect channel stays silent, and the second
stream fires both; the register's shared-instance item cites the file. The
sixteenth names the heading `release_0_17_0_probe2.rs` parses:
`release_headings` returns a `ReleaseHeading` (line, version triple, date) in
place of a nested tuple. The seventeenth adopts
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe3.rs`,
included from the same root, whose three tests hold the 0.17.0 register's
`ResponseOutcome` variant list to the enum's declared variants, payload
included
(`readme_0_17_0_register_names_exactly_the_response_outcome_variants`),
require every `tests/*.rs` the README 0.17.0 block and the CHANGELOG 0.17.0
section name to exist under the crate
(`readme_0_17_0_register_and_changelog_0_17_0_point_at_test_files_that_exist`),
and require `tests/connect_events_api.rs` to carry the two tests and the five
call shapes the three ledgers describe
(`connect_events_api_pins_carry_what_the_three_ledgers_describe`). The
eighteenth gives the TCP twin in
`crates/libs/rns-transport/tests/connect_events_api.rs` the same 50 ms
reconnect wait as the unix twin and has both twins check that exactly one
connect event arrives per stream. The nineteenth adds four tests to
`crates/libs/rns-transport/tests/connect_events_api.rs`: for each client a
connect receiver dropped before the first stream and a capacity-one connect
channel left unread while both streams come up both leave the second stream
established and the reconnect channel served, the full channel buffering
exactly the first connect event
(`tcp_client_keeps_serving_when_the_connect_receiver_is_gone`,
`tcp_client_drops_the_connect_event_on_a_full_channel_and_keeps_serving` and
their unix twins); the count pin in `release_0_17_0_probe3.rs` reads six. The
twentieth adds `crates/libs/rns-transport/tests/connect_events_log_api.rs`,
whose four tests hold the level and the line of the drop the CHANGELOG
promises "at debug": a capacity-one connect channel left unread yields exactly
one debug line naming the interface and the endpoint
(`tcp_client_logs_a_dropped_connect_event_at_debug_once_per_drop`), a
receiver dropped before the first stream yields one such line per dropped
event, two in all
(`tcp_client_logs_each_connect_event_dropped_on_a_closed_channel_at_debug`),
and their unix twins the same; no dropped connect event reaches warn or
error. The file is its own test target because `log::set_logger` is
process-wide and the register pins in `tests/connect_events_api.rs` must not
run under a capturing logger. The twenty-first adds
`crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_17_0_probe4.rs`,
included from the same root, whose two tests require every backticked
snake_case name of five or more segments in this narrative to be a `fn` under
`crates/`
(`release_0_17_0_narrative_names_only_test_functions_that_exist`) and
require both connect-event test files to pair every `tcp_client_<x>` test
with a `local_unix_client_<x>` twin, three pairs and two
(`connect_event_tcp_pins_each_have_a_unix_twin`); the same commit has the
contract's module doc state the additive-minor rule for `### Breaking`, slices
the PATCHSET needle of
`connect_events_api_pins_carry_what_the_three_ledgers_describe` to the 0.17.0
section, and reads the CHANGELOG `tests/*.rs` pointers from whitespace-joined
prose so a span wrapped across two lines is still one span. The twenty-second
hoists the `#[cfg(unix)]` imports of
`crates/libs/rns-transport/tests/connect_events_api.rs` to module level,
copies the ordering comment on the full-channel pin to its unix twin, and
says above the first 50 ms reconnect wait that it is a safety net against a
future back-off. The ledger commits that cite the twenty-two commits above
touch only this file and the crate CHANGELOG.

## 0.16.0 (upstream 0.14.0)

Every file changed since the `0.15.1` release and the patch each change
belongs to. Patch ids: H1 is test hygiene, H2 is release tooling, H3 is
ledger conventions, H4 is guard discipline, H5 is shared-instance
hardening, H6 is carried hygiene. The `test hygiene` patch is
fork commit `08362717`; the
`release tooling` patch is fork commits `7e63de1a`, `7fbc97cb`, `fbd4da9d`,
`f206f31c`, `8e3e587f`, `0e034698`, `3008c9fb`, `72a3a4ab`, `b48e5d81`,
`9b7bf2e6`, `ab8673b8`, `824b1388`, `bf35ab79`, `d6c59496`, `1405ea9e`,
`4b11d3c0`, `1ee6045e`, `2f41f29e`, `b91113d6` and `cbab03dc`; the
`ledger conventions` patch is fork commit `c45a4e5c`; the
`guard discipline` patch is fork commits `f7be0f41`, `ae4f16d8`, `5f6c230f`,
`e916ce9e`, `39d107b9`, `882baabc`, `e9c2ea93`, `7908fcff`, `044b64f4`,
`fd3b249e`, `d4e1634d`, `71c25285`, `1b7ce1cb`, `6c0ea58e`, `66a703e9`,
`719bff37`, `0d42d2e4`, `e29addcb`, `0c4457e2`, `3e77860a`, `c80d6996`,
`120956aa`, `3b2352c0`, `c6d28577`, `05989491`, `5366399d`, `b879fc9b`,
`d36f611c`, `31299980`, `1b02e70a`, `1393cecd`, `4576a35e`, `57cd07fa`,
`f0e02c44`, `10888bf2`, `b785306b`, `f2bdb2ac`, `23f196ea`, `a594ebb7`,
`64f4fa37`, `b7ddb0ee`, `45d4a0dd`, `2997ad2a`, `9e1145fc`, `2293a968`,
`d9b5ad57`, `47350e23`, `9136c972` and `02316362`; the
`shared-instance hardening` patch is fork commits `829c8e6d`, `d629ac08`,
`cb818b0a`, `a55eaf6f`, `e4046601`, `0c553858`, `f5f8b639`, `6ecb0340`,
`c78bdc7d`, `ca66c50d`, `00bd6579`, `24cf2089`, `31ce6211`, `615d9e45`,
`16850244`, `f8b74067`, `4d6d7280`, `320720af`, `ba84a543`, `597fb2b8`,
`46f5cb21`, `59acbc9f`, `e19fc0ba`, `c0348634`, `0c49f2d9`, `a31cb1a0`,
`91ba55f9`, `b4e0cf47`, `6d6f7aa8`, `f55e9ab2`, `03639529` and
`ea67d176`; the `carried hygiene` patch is fork commits `985bd5bd`,
`81c9ed73`, `faacb7fd`, `9877bb6e`, `5631defa`, `1f321d0d`, `8f6b847c`,
`218d784a`, `dbe495ca`, `4783f1ef`, `db4c5a5e`, `44962a96`, `ce8ed659`,
`9865dbdd`, `e5ba2807`, `1b04a361`, `f890dbf9`, `fd6322b5`, `05975d7d`,
`5cca182d`, `42f988ce`, `f2ea78f9`, `6c5ca548`, `012f7337`, `63bbbc87`,
`2c89e7ba`, `f6c0b59c`, `842feae6`, `c296bb84`, `ceccaeb1`, `22961b3b`,
`71c9e7c6`, `eb45dc62`, `8b3e02eb`, `e1804e1c`, `07c1fe37`, `cbe20719`,
`90ec6e86`, `a2333881`, `18452f13`, `4072932d`, `50db3da3`, `a284f96a`,
`c926a2e6`, `93d28bc6`, `95467e04` and `a30aa093`; the
`Python-in-the-loop identify allow-list interop` patch is the
carried-hygiene cell fork commits `9865dbdd` and `eb45dc62` add, named so
the release's Python-in-the-loop proof rows are attributed to it; the
`release 0.16.0` patch carries no other id and is fork commits `c281063e`,
`a6ad4884`, `1a39183c`, `e14ead8d`, `44c19d48`, `5b9f69a8`, `704cd444`,
`4ebfcc62`, `4e40639e`, `129c96ed`, `6f5cb046`, `95298884`, `7b168319`,
`00c419a0`, `43e30bdc` and `79c27d82`.

| File | Patch |
| --- | --- |
| `.github/workflows/ci-full.yml` | release tooling, carried hygiene |
| `.github/workflows/ci.yml` | release tooling, carried hygiene |
| `AGENTS.md` | ledger conventions |
| `Cargo.lock` | release 0.16.0 |
| `Cargo.toml` | guard discipline, release 0.16.0 |
| `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay.rs` | release 0.16.0 |
| `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/ifac_shared_instance.rs` | release 0.16.0 |
| `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/python_router_restart.rs` | release 0.16.0 |
| `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_daemon.rs` | release 0.16.0 |
| `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_local_client_count_probe.rs` | release 0.16.0 |
| `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_two_peer_relay.rs` | release 0.16.0 |
| `crates/apps/lxmf-cli/tests/support/python_lxmd_remote_relay_parts/module_prelude.rs` | release 0.16.0 |
| `crates/apps/lxmf-cli/tests/support/python_lxmd_remote_relay_parts/status_hash.rs` | release 0.16.0 |
| `crates/apps/lxmf-cli/tests/support/python_lxmf_endpoint.py` | release 0.16.0 |
| `crates/apps/reticulumd/Cargo.toml` | guard discipline, release 0.16.0 |
| `crates/apps/reticulumd/examples/interfaces-reference.toml` | shared-instance hardening |
| `crates/apps/reticulumd/src/bin/reticulumd/announce_ingest.rs` | guard discipline |
| `crates/apps/reticulumd/src/bin/reticulumd/announce_worker.rs` | carried hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup.rs` | shared-instance hardening |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup_parts/module_prelude.rs` | shared-instance hardening |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup_parts/shared_instance_attach.rs` | shared-instance hardening |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup_parts/shared_instance_attach_options_tests.rs` | shared-instance hardening |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup_parts/shared_instance_attach_probe2_tests.rs` | shared-instance hardening |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup_parts/shared_instance_attach_probe_tests.rs` | shared-instance hardening |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_interface_startup_parts/shared_instance_attach_tests.rs` | shared-instance hardening, carried hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_parts/configure_startup_rpc_token_auth.rs` | carried hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_parts/module_core.rs` | carried hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/bootstrap_transport.rs` | shared-instance hardening |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_announce.rs` | carried hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_propagation.rs` | guard discipline |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_service_identity.rs` | carried hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_control_parts/module_core.rs` | carried hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_control_parts/test_validated_peer_links_sections/core_tests.rs` | carried hygiene |
| `crates/apps/reticulumd/src/bin/reticulumd/tests/interface_hot_apply.rs` | guard discipline |
| `crates/apps/reticulumd/src/config_parts/interfaceconfig_sections/enabled.rs` | shared-instance hardening |
| `crates/apps/reticulumd/tests/config.rs` | shared-instance hardening |
| `crates/apps/reticulumd/tests/config_parts/shared_instance_client_knobs.rs` | shared-instance hardening |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release tooling, guard discipline, shared-instance hardening, carried hygiene, release 0.16.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs` | release tooling, release 0.16.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract_fixtures.rs` | release tooling |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe.rs` | guard discipline |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe10.rs` | guard discipline, shared-instance hardening, carried hygiene, release 0.16.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe11.rs` | carried hygiene |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe12.rs` | carried hygiene |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe2.rs` | guard discipline |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe3.rs` | guard discipline |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe4.rs` | guard discipline |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe5.rs` | guard discipline |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe6.rs` | guard discipline |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe7.rs` | guard discipline |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe8.rs` | guard discipline |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe9.rs` | guard discipline, release 0.16.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmf_cli_cite_root_probe.rs` | release 0.16.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmf_cli_cite_root_probe2.rs` | release 0.16.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/release_frozen_sections_probe.rs` | release 0.16.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/release_frozen_sections_probe2.rs` | release 0.16.0 |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/release_tooling_probe.rs` | release tooling |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/release_tooling_probe2.rs` | release tooling |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/release_tooling_probe3.rs` | release tooling |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/release_tooling_probe4.rs` | release tooling |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/release_tooling_probe5.rs` | release tooling |
| `crates/apps/reticulumd/tests/fork_publish_contract_parts/release_tooling_probe6.rs` | shared-instance hardening |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release tooling, release 0.16.0 |
| `crates/apps/reticulumd/tests/local_interface_smoke_contract.rs` | release 0.16.0 |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | guard discipline, carried hygiene, Python-in-the-loop identify allow-list interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/multi_segment_python_interop.rs` | test hygiene |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_request_late_reply.rs` | carried hygiene |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/rust_identify_python_allow_list.rs` | carried hygiene, Python-in-the-loop identify allow-list interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/rust_to_python_raw_resource_roundtri.rs` | carried hygiene |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/rust_to_python_request_receipt.rs` | carried hygiene |
| `crates/apps/reticulumd/tests/python_tcp_ifac_lifecycle.rs` | guard discipline |
| `crates/apps/reticulumd/tests/support/python_channel_endpoint.py` | carried hygiene, Python-in-the-loop identify allow-list interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.16.0 |
| `crates/apps/rns-tools/src/bin/independent_interop_node/events.rs` | carried hygiene |
| `crates/apps/rns-tools/src/bin/independent_interop_node/model.rs` | carried hygiene |
| `crates/apps/rns-tools/src/bin/independent_interop_node/node.rs` | carried hygiene |
| `crates/apps/rns-tools/src/bin/rncp_parts/network.rs` | carried hygiene |
| `crates/apps/rns-tools/src/bin/rngit_parts/network.rs` | carried hygiene |
| `crates/apps/rns-tools/src/bin/rnsh_parts/network.rs` | carried hygiene |
| `crates/libs/lxmf-sdk/src/backend/zmq_pipeline/transport.rs` | guard discipline |
| `crates/libs/lxmf-sdk/src/backend/zmq_pipeline/tests/mod.rs` | guard discipline |
| `crates/libs/lxmf-sdk/src/client/async_ops.rs` | guard discipline |
| `crates/libs/meshchat-api/src/chat.rs` | guard discipline |
| `crates/libs/meshchat-api/src/control.rs` | guard discipline |
| `crates/libs/meshchat-api/src/lib.rs` | guard discipline |
| `crates/libs/rns-transport/CHANGELOG.md` | test hygiene, release tooling, ledger conventions, guard discipline, shared-instance hardening, carried hygiene, release 0.16.0 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.16.0 |
| `crates/libs/rns-transport/README.md` | release tooling, guard discipline, shared-instance hardening, carried hygiene, release 0.16.0 |
| `crates/libs/rns-transport/examples/tcp_connection_memory.rs` | guard discipline |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.16.0 |
| `crates/libs/rns-transport/src/destination/link_parts/link.rs` | carried hygiene |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/data_proof_tests.rs` | carried hygiene |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/new.rs` | carried hygiene |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/next_watchdog_deadline.rs` | carried hygiene |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/pending_requests.rs` | carried hygiene |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/pending_requests_resolve_tests.rs` | carried hygiene |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/remove_channel_handler.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/response_packet.rs` | carried hygiene |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/response_record_tests.rs` | carried hygiene |
| `crates/libs/rns-transport/src/destination/link_parts/link_status_predicates_make_lifecycl.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/destination/link_parts/link_status_predicates_make_lifecycl_sections/core_tests.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/destination/link_parts/link_status_predicates_make_lifecycl_sections/teardown_sends_link_close_for_handshake_link_tests.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/destination/link_parts/module_prelude.rs` | shared-instance hardening, carried hygiene |
| `crates/libs/rns-transport/src/destination/request/receipt.rs` | carried hygiene |
| `crates/libs/rns-transport/src/error.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/hash.rs` | carried hygiene |
| `crates/libs/rns-transport/src/identity/tests.rs` | carried hygiene |
| `crates/libs/rns-transport/src/iface/auto_parts/default_multicast_discovery_address_sections/core_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_parts/module_prelude.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/autoruntimeplan_sections/runtime_json.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/autoruntimeplan_sections/send_due_multicast_peer_announces_wi.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/autoruntimeplan_sections/spawn_peer_data_receive_loop.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/module_prelude.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/module_prelude_sections/transport_bridge.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/auto_peer_data_transport_bridge_regi.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/auto_peer_route_origination.rs` | carried hygiene |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/core_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/peer_data_receive_loop_progress.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/peer_data_receive_loop_progress_probe.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/peer_route_table_expiry.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/auto_runtime_parts/tests_sections/peer_route_table_probe.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/iface/i2p.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/kiss.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/iface/kiss_parts/ifac_runtime_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/kiss_parts/kisstcpclientinterface.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/kiss_parts/module_prelude.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/kiss_parts/shared_receiver_lease_probe_tests.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/iface/kiss_parts/tx_queue_survives_reconnect_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/local.rs` | guard discipline, shared-instance hardening |
| `crates/libs/rns-transport/src/iface/local/tests/tx_queue_survives_reconnect.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/lora_parts/ifac_runtime_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/lora_parts/lorainterface.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/lora_parts/module_extra.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/lora_parts/module_prelude.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/meshtastic_parts/ifac_runtime_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/meshtastic_parts/interface.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/pipe.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/pipe_parts/status.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/pipe_parts/stream.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/pipe_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/pipe_tests_parts/transmit_join_probe.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/pipe_tests_parts/transmit_panic.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/rnode_bearer_interface_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/rnode_ble.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/rnode_multi.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/rnode_multi_ifac_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/serial.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/serial_parts/ifac_runtime_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/serial_parts/module_prelude.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/serial_parts/run_serial_stream.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/serial_parts/transmit_join_probe_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/tcp_client.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/iface/tcp_client/tests/connect_cancel.rs` | carried hygiene |
| `crates/libs/rns-transport/src/iface/tcp_client/tests/tx_queue_survives_reconnect.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/tcp_client_memory_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/tcp_server.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/udp.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/weave.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/weave_ifac_runtime_tests.rs` | guard discipline |
| `crates/libs/rns-transport/src/iface/weave_management_handle_tests.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/iface_parts/interfacemanager_management.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/iface_types.rs` | guard discipline |
| `crates/libs/rns-transport/src/resource.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/advertisement_limits.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/manager.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/manager_cleanup.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/manager_polling.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/manager_proof.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/manager_segments.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/outcome.rs` | shared-instance hardening, carried hygiene |
| `crates/libs/rns-transport/src/resource/sender.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/sender_parts/collision_free_hash.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/tests.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/tests_advert_limits.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/tests_confirm_advertised.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/tests_link_scope.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/tests_link_scope_outbound.rs` | carried hygiene |
| `crates/libs/rns-transport/src/resource/tests_link_scope_probe.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/announce.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/core.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/transport/core_parts/stop_interface.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/handler.rs` | guard discipline, shared-instance hardening, carried hygiene |
| `crates/libs/rns-transport/src/transport/handler_parts/path_request.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/handler_parts/unicast_gc.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/inbound_processing.rs` | guard discipline, shared-instance hardening |
| `crates/libs/rns-transport/src/transport/inbound_processing_tests.rs` | guard discipline, shared-instance hardening |
| `crates/libs/rns-transport/src/transport/jobs.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/transport/jobs_parts/link_maintenance.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/jobs_parts/link_table_cleanup.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/link_table.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/path_table.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/reset_out_link.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/resource_reader.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_announce.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_reconnect.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/links_parts/transportchannel.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/mod.rs` | guard discipline, shared-instance hardening, carried hygiene |
| `crates/libs/rns-transport/src/transport/mod_parts/transport.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/next_hop_metrics.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/packet_disk_cache.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/path.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/request_dispatch.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/transport/resource_wire.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/transport/resource_wire_parts/proof.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/reticulum_path_store.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/runtime_management.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/shared_instance.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests.rs` | guard discipline, shared-instance hardening, carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_broadcast_policy.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_identity_drift.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/announce_table_retransmission_gate.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/blackhole_path_eviction.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/blackholed_path_restore.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/disabled_shared_child_local_announce.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/disabled_transport_shared_child_local_destination.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/enabled_shared_child_local_announce.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/enabled_transport_shared_child_local_destination.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/encrypted_resource_control_packet.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/expired_route_restart_recovery.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/held_udp_announce_preserves_peer_sou.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/inbound_link_request_registers_unicast.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/inbound_proof_link_selection.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/link_broadcast_helpers_route_via_bound_iface.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/module_prelude.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/ordinary_proof_duplicate.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/packet_hashlist_flush.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/packet_hashlist_flush_probe.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/packet_hashlist_flush_probe2.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/packet_replay_restart.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/pending_out_link_establishment_timeout.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/pending_out_link_rediscovery.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/pinned_python_local_announce_schedule.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/prepared_broadcast_link_contract.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/request_dispatch_closed_link.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/request_dispatch_closed_link_probe.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/resource_advert_reject_warn_cadence.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/resource_retry_dispatch.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/reticulum_path_restore_bad_cache.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/reticulum_runtime_management.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/rns_1_5_ingress_admission.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/send_packet_outcome_and_resource_request_responses.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/shared_child_remote_link_request.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/shared_owner_unknown_link_request.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/single_destination_delivery_proof.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/tcp_connect_cancel.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/transport_register_channel_handler_e.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_lifecycle.rs` | guard discipline, carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_lifecycle_probe.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_isolation.rs` | shared-instance hardening, carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_probe.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_orders.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_probe.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_cancel.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_cancel_probe.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe12.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_routing.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_directions.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_gone_link.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_outcome.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_outcome_probe.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_reject.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_retries.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_endpoint_warn.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_options.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe10.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe11.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe12.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe13.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe14.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe15.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe16.rs` | shared-instance hardening, carried hygiene, release 0.16.0 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe17.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe17_unix.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe2.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe3.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe4.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe5.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe6.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_reconnect.rs` | carried hygiene |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_storm.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_tasks.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/tunnels.rs` | shared-instance hardening |
| `crates/libs/rns-transport/src/transport/wire.rs` | guard discipline |
| `crates/libs/rns-transport/src/transport/wire_receipt.rs` | carried hygiene |
| `crates/libs/rns-transport/tests/breaking_changes_compile_fail.rs` | shared-instance hardening, release 0.16.0 |
| `crates/libs/rns-transport/tests/multicast_tx_guard.rs` | guard discipline |
| `crates/libs/rns-transport/tests/outbound_outcome_api.rs` | test hygiene, shared-instance hardening, carried hygiene |
| `crates/libs/rns-transport/tests/tcp_client_reconnect.rs` | guard discipline |
| `crates/libs/rns-transport/tests/tcp_connection_memory.rs` | guard discipline |
| `docs/fork/PATCHSET.md` | test hygiene, release tooling, ledger conventions, guard discipline, shared-instance hardening, carried hygiene, release 0.16.0 |
| `docs/getting-started.md` | release 0.16.0 |
| `docs/goals/reticulum-reference-parity-605/evidence/609-transport-local-shared.md` | release 0.16.0 |
| `docs/runbooks/release-runbook.md` | release tooling |
| `docs/runbooks/reticulumd-local-interface.md` | release 0.16.0 |
| `docs/status/current-roadmap.md` | release 0.16.0 |
| `docs/status/reticulum-parity-matrix.md` | ledger conventions, release 0.16.0 |
| `docs/status/rns-1.5.4-delta.md` | release 0.16.0 |
| `tools/scripts/cross-target-clippy-classify.sh` | guard discipline |
| `tools/scripts/local-interface-python-shared-smoke.sh` | release 0.16.0 |
| `tools/scripts/old-name-tracked-scan.sh` | release tooling |
| `tools/scripts/patchset-ledger-check.sh` | release tooling, shared-instance hardening |
| `tools/scripts/python-interop-classify.sh` | guard discipline |
| `tools/scripts/semver-major-findings-check.sh` | release tooling, shared-instance hardening |
| `tools/scripts/workspace-clippy-classify.sh` | release tooling, guard discipline |
| `xtask/src/main.rs` | release tooling |
| `xtask/src/main_parts/capture_platform_descriptor.rs` | release tooling |
| `xtask/src/main_parts/release_version_tests.rs` | release tooling |
| `xtask/src/main_parts/run_unused_deps.rs` | release tooling |

Fork commit `08362717`: H1, test hygiene. Rewords the
`tests/outbound_outcome_api.rs` module doc so the plain senders' argument
lists are described as the ones from before this release rather than by a
label from the fork's own planning, and drops the
`multi_segment_python_interop.rs` copy of the interop harness's
`digest_hex` in favour of the shared helper at its three call sites. No
library behaviour changes.

Fork commits `7e63de1a`, `7fbc97cb`, `fbd4da9d`, `f206f31c`, `8e3e587f`,
`0e034698`, `3008c9fb`, `72a3a4ab`, `b48e5d81`, `9b7bf2e6`, `ab8673b8`,
`824b1388`, `bf35ab79`, `d6c59496`, `1405ea9e`, `4b11d3c0`, `1ee6045e`,
`2f41f29e`, `b91113d6` and `cbab03dc`: H2, release tooling. No library behaviour
changes. `7e63de1a` commits the release
checks that lived in the release operator's home directory under
`tools/scripts/`: `patchset-ledger-check.sh` (this ledger's file table
against `git diff --name-only --diff-filter=d <base>..<head>` and a citation
of every non-ledger commit in the range, with a zero-argument form that
takes the latest `coyote-rns-transport-v*` tag as the base),
`workspace-clippy-classify.sh` (the CI clippy invocation with every
diagnostic classified), `old-name-tracked-scan.sh` (the `git ls-files`
twin of the old-package-name contract walk) and
`semver-major-findings-check.sh` (the `cargo-semver-checks` verdict for a
release); the crate README rebase recipe, this preamble and
`docs/runbooks/release-runbook.md` name them. `7fbc97cb` makes the
`contracts` job of `.github/workflows/ci.yml` check out the full history,
run `cargo test -p coyote-rns-transport --tests` (every test target of this
crate, every `crates/libs/rns-transport/tests/*.rs` target and the lib unit
tests, on the pull-request path) and
run the ledger check, mirrors the steps into `.github/workflows/ci-full.yml`,
and deletes `.github/workflows/codex-review.yml` with its prompt
`.github/codex/prompts/review.md`; the contract pin keeps only its `ci.yml`
clauses, the twin pin mirrors every `run:` line of the job, and a new pin
requires the external-test and ledger steps and the full-history checkout.
`fbd4da9d` closes the ledger contract gaps in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` and its new
include!'d part `fork_publish_contract_parts/ledger_contract.rs`: every
patch-header hash must be named by its section's legend, the all-legend-hash
and header-to-legend checks run over `Unreleased` and every released
section from `0.15.1` up, the per-bullet CHANGELOG cite check runs over
every released section from `0.15.1` up (earlier sections keep their
published text), patch ids take one or two digits, the Python-in-the-loop
trap names its rule when it fires, the old-package-name scan reads
`git ls-files --cached --others --exclude-standard`, and a pin requires the
four scripts to exist as bash under `set -euo pipefail` and to be named by
the runbooks. `f206f31c` makes `resolve_release_version` in
`xtask/src/main_parts/capture_platform_descriptor.rs` accept a
`coyote-rns-transport-v*` tag when its version equals the crate manifest
version (returned as written, the fork-tag form
`tools/scripts/check-publish-tag-version.sh` also guards), keeps `v*` and
bare tags on the root `VERSION` comparison, and moves the release-version
unit tests out of `xtask/src/main_parts/run_unused_deps.rs` to
`xtask/src/main_parts/release_version_tests.rs`, included from
`xtask/src/main.rs`. `8e3e587f` makes the zero-argument
`patchset-ledger-check.sh` take the newest `coyote-rns-transport-v*` tag
that is an ancestor of HEAD and grep each commit hash inside the labelled
section, rewrites `old-name-tracked-scan.sh` as one `grep -F -f` pass over
the filtered file list, disables colour in
`semver-major-findings-check.sh` (`CARGO_TERM_COLOR=never NO_COLOR=1`)
instead of stripping it, notes the python3 dependency of
`workspace-clippy-classify.sh`, and names the CI step for what it runs
(`Crate test targets`). `0e034698` adopts the usage pins in
`fork_publish_contract_parts/release_tooling_probe.rs` (script usage
errors and the zero-argument ledger run, the scan script's needles and
filters against the contract constants, the manifest shape
`cargo test --tests` relies on, the `AGENTS.md` carve-out, the
parity-matrix pointer and the CHANGELOG preamble rule), requires the four
scripts to be tracked, compares the shebang line without its newline, pins
the CHANGELOG bullet-cite gate's labels and makes the ci-full twin pin
require the full-history checkout. `3008c9fb` returns the fork tag as
written in `resolve_release_version`, corrects its rustdoc about the tag
guard and adds unit tests for `crate_manifest_version`. `72a3a4ab` orders
the README rebase recipe's ledger check after the bump commit, mirrors the
script's usage shape and covers patch and minor bumps for the semver
script. `b48e5d81` adds
`fork_publish_contract_parts/release_tooling_probe2.rs`, which clones the
repository into a temporary directory and proves the zero-argument ledger
check bases on the newest fork tag reachable from HEAD, cites commits per
section and that the old-name scan reports tracked hits only; aligns the
usage probe's skip guard with the script's `--merged HEAD` predicate and
pins its no-tag failure; scopes the parity-matrix pin to the `0.14.1`
legend; and states the `VERSION` token rule and the dual-tag tiebreak in
the xtask rustdoc with two more `crate_manifest_version` cases. `9b7bf2e6`
moves the README recipe's ledger check into the commit step with the
script's own usage shape, names the python3 dependency of the clippy
classifier, admits a `Removed` bullet in the CHANGELOG rule and points the
parity-matrix row at the `0.14.1` section, and words the ledger script's
header for the table it checks. `ab8673b8` pins in
`xtask/src/main_parts/release_version_tests.rs` the `VERSION` token rule
under a fork tag, the `--version` escape hatch and the flag's spelling, makes
the unparsable-manifest case check the path the xtask context adds, and
gives the clone probe the script's own reachable-tag skip predicate.
`824b1388` adds `fork_publish_contract_parts/release_tooling_probe3.rs`,
which moves every fork tag of a clone onto a commit HEAD does not contain
and proves the zero-argument ledger check fails naming the unmerged-branch
case while the probes' skip predicate reports no reachable tag. `bf35ab79`
adds `fork_publish_contract_parts/ledger_contract_fixtures.rs`, which
exercises the ledger-contract helpers on synthetic sections and changelogs
so a helper that reports nothing could not pass, anchors `ledger_section` on
the heading's trailing space so `0.15.1` cannot match a `0.15.10` heading,
and marks the usage probe's script helpers `#[cfg(unix)]` like their
callers. `d6c59496` appends to the crate README's `0.15.0` register bullet
that the Codex workflow was removed after `0.15.1`, pinned in
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs`. `1405ea9e`
makes `patchset-ledger-check.sh` name a missing previous-release heading
before slicing the section and state that merge commits are never cited,
makes `old-name-tracked-scan.sh` pass without running grep when no tracked
file is scanned, and makes `semver-major-findings-check.sh` reject a
non-numeric expected count as a usage error. `4b11d3c0` gives the
throwaway clone of `fork_publish_contract_parts/release_tooling_probe2.rs`
a clone-local git identity so its `commit-tree` calls do not depend on the
host's, pins that the clone commits with the global and system config out
of reach and auto-detection disabled, and makes the reachable-higher-tag
case assert the missing `9.9.9` heading the ledger check now names.
`1ee6045e` anchors the summary match of `semver-major-findings-check.sh`
so an expected count of 1 cannot match 11, factors its usage line into a
function, names a non-integer count before the usage line, makes
`old-name-tracked-scan.sh` report a tree with nothing to scan as
`old-name scan skipped:` so `old-name scan ok:` stays a pass over scanned
files, and pins the non-numeric count in
`fork_publish_contract_parts/release_tooling_probe.rs`. `2f41f29e` adds
`fork_publish_contract_parts/release_tooling_probe4.rs`, which pins the
scripts' refusals of a previous version with no ledger heading, a scan over
an empty index and a non-numeric semver count. `b91113d6` makes the README
Codex pin in `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`
require every `CODEX_REVIEW_ENABLED` mention to sit in a bullet that says
the workflow was removed, and documents the bare-heading case of
`ledger_section` in `crates/apps/reticulumd/tests/fork_publish_contract.rs`.
`cbab03dc` adds `fork_publish_contract_parts/release_tooling_probe5.rs`,
which answers `cargo semver-checks` from a stub placed first on `PATH` so
the semver script's summary match is pinned as a whole-number count (an
expected 1 is not satisfied by 11), the zero-expected form is pinned to
follow the cargo exit status, and a source walk requires every `commit-tree`
the probes issue to go through the identity-bearing clone; makes the
per-section cite probe of `release_tooling_probe2.rs` read the newest
ledger label instead of the `Unreleased` literal so it survives a release
promotion; removes `GIT_AUTHOR_*`, `GIT_COMMITTER_*` and `EMAIL` from the
clone's git environment so an identity exported by the host cannot satisfy
the identity pin in the clone's place; normalises the semver script's
expected count to decimal after the integer guard so `01` matches `1`; and
drops the non-numeric count case from `release_tooling_probe.rs`, which
`release_tooling_probe4.rs` covers.

Fork commit `c45a4e5c`: H3, ledger conventions. No library behaviour
changes. `AGENTS.md` records that fork-only parity rows live in this file
and the crate README `## Known divergences from Python RNS` while the
`docs/status/*` matrices track upstream rows only; the `#610` compression
row of `docs/status/reticulum-parity-matrix.md` points at the B1 patch
instead of carrying fork hashes; the crate `CHANGELOG.md` preamble widens
its test-only exception from a fixture hardening to any test-only change
that alters no library behaviour (later widened to release tooling and CI).

Fork commits `f7be0f41`, `ae4f16d8`, `5f6c230f`, `e916ce9e`, `39d107b9`,
`882baabc`, `e9c2ea93`, `7908fcff`, `044b64f4`, `fd3b249e`, `d4e1634d`,
`71c25285`, `1b7ce1cb`, `6c0ea58e`, `66a703e9`, `719bff37`, `0d42d2e4`,
`e29addcb`, `0c4457e2`, `3e77860a`, `c80d6996`, `120956aa`, `3b2352c0`,
`c6d28577`, `05989491`, `5366399d`, `b879fc9b`, `d36f611c`, `31299980`,
`1b02e70a`, `1393cecd`, `4576a35e`, `57cd07fa`, `f0e02c44`, `10888bf2`,
`b785306b`, `f2bdb2ac`, `23f196ea`, `a594ebb7`, `64f4fa37`, `b7ddb0ee`,
`45d4a0dd`, `2997ad2a`, `9e1145fc`, `2293a968`, `d9b5ad57`, `47350e23`,
`9136c972` and `02316362`:
H4, guard discipline. The library behaviour changes are: the two
auto-interface peer-table fixes of the eighth and thirteenth commits; the
pipe and serial pump fixes of the eighteenth (a panicking half no longer
leaves the other waiting); `WeaveManagementHandle::try_set_remote_display`
reporting the closed queue at once after the driver has stopped where it
used to buffer up to the channel capacity (fifth); a pipe or serial
transmit-task panic ending the interface instead of respawning it without
a transmit side (fifth, settled by the thirty-first, which replaced the
fifteenth's poll-level panic adapter); and the auto interface's unicast
discovery port stepping down to 65534 when the discovery port is 65535
where it used to overflow (thirty-second). Everything else keeps its
behaviour (the thirty-ninth's one-await lock form, which let two peer-data
receive loops wait on each other, lived only until the forty-third and
never in a release); `clippy::await_holding_invalid_type` (the tokio
`MutexGuard`, `RwLockReadGuard` and `RwLockWriteGuard` types named in
`clippy.toml`) now runs at its default level under the workspace clippy
invocation, and the production code of this crate holds no tokio guard
across an await except where a fn-level allowance names the reason. The
first commit moves
`NextHopMetrics` and the medium path timeout out of `transport/mod.rs`
into `transport/next_hop_metrics.rs` (re-exported at the same path) so the
lock-discipline rustdoc fits under the module cap. The second shortens the
guards that could be shortened without changing the order of effects:
`send_announce` builds its packet under a scoped destination guard and
hands it to `send_packet`, the shape `try_send_announce` already had, so
the destination guard no longer spans the handler lock; `outbound` reads
the broadcast flag under a scoped guard and sends through
`send_broadcast`; the path-table exporters snapshot each interface's mode,
hash and display name under the `iface_manager` guard before taking the
handler guard; `send_resource_from_reader_observed` scopes its first
handler guard in a block. The third documents the lock discipline once, on
`TransportHandler` (the guard spans one job; lock order handler, then
`packet_cache`; handler, then `iface_manager`, then the interface tx
channel; handler, then a link; handler, then a destination), and marks
each of the 36 transport fns whose handler guard crosses an await, the
`Transport::send_*` wrappers and the job fns alike, with the fn-level
allowance; `request_dispatch::send_on_iface` and
`shared_instance_announce::send_packet` lose their special status in
rustdoc. The fourth splits the auto-interface listener supervisors into a
sync take phase under the guard and an async finish phase after it (stop
and join the retired handles, prune the retired socket's outbound routes,
join the pending stops, in that order), hoists the `peer_ifaces` lookup in
`ensure_peer_iface` out of the `if let` scrutinee, and marks the peer-data
receive loop whose one sync body needs both the state and the dedupe
guard. The fifth lets every interface driver own the `InterfaceTxReceiver`
it gets from `InterfaceChannel::split` and lend it into the per-connection
code (`&mut` into the stream fn for tcp_client, local, weave, rnode_multi,
kiss and i2p; the tx loop runs inline on the driver's task for pipe and
serial, so a panic in it now unwinds the driver instead of being recorded
as the `transmit_task_failed` status; moved into the drain task and taken
back through the `JoinHandle` for tcp_server and the local server, whose
tasks were joined, never aborted), hoists udp's nested `PeerRouting`
lookup into a scoped binding, routes management frames through
`recv_optional_management_frame(Option<&mut Receiver<T>>)` for weave and
rnode_multi (kiss reads its own through the private `recv_optional_leased`
since the thirty-third), and keeps two
pub items with the allowance: `run_kiss_stream_with_ifac` (shared-receiver
signature, kept as a wrapper; since the thirty-third the allowance sits on
the private `ReceiverLease::recv` behind it rather than on the wrapper) and
`MeshtasticInterfaceHandle::recv_transmit`. The sixth adds one
module-level allowance per test root (test code holds guards across awaits
on purpose). The seventh removes the `[workspace.lints.clippy]` allow from
`Cargo.toml`, gives `meshchat-api` and `lxmf-sdk` a crate-root allowance
naming the sites a follow-up restructures, rewords the `reticulumd`
package allowance the same way, and rewords
`tools/scripts/workspace-clippy-classify.sh` so its zero-diagnostic
verdict describes the lint as live. The eighth puts the auto-interface
bridge's `peer_ifaces` and `outbound_routes` maps under one
`tokio::sync::Mutex<PeerRouteTable>`, so `ensure_peer_iface` looks up
and inserts under the same guard and expiry clears both halves at once;
the split locks had let a route be re-inserted for a virtual iface that
`remove_expired_peer_routes` had just stopped. The ninth lets the LoRa
driver own its receivers and call `run_kiss_stream_owned` (its management
channel moves to the take-once shape weave and rnode_multi use), makes a
second take of a weave, rnode_multi or LoRa management receiver log a
warning naming the interface, has the serial stream return the caller's
receiver, and adopts the local unix client reconnect fixture. The tenth
makes each allowance comment name the guard that actually crosses the
await (`iface_manager` in `TransportHandler::send`,
`send_recursive_path_request_with_modes`, `announce_retransmit_tick` and
`request_path`; the shared `InterfaceRxReceiver` in `manage_transport`;
the `Link` in `handle_link_resource_packet`), narrows the rustdoc to fns
that own a handler guard, pins `outbound` on the pathless broadcast-on
and broadcast-off cases, and drops the production-code clause from the
test-root comments. The eleventh replaces the `reticulumd` package
allowance and the `meshchat-api` and `lxmf-sdk` crate-root allowances
with a same-line fn-level allowance on each production fn the live lint
reports (thirteen fns; the ninth `meshchat-api` site is a scoped read
instead), and makes the classify script refuse any tracked `Cargo.toml`
that mentions the lint. The twelfth adopts the lint discipline probe into
the publish contract; the fourteenth names the probe's marked-crate table
entry type with an alias so the workspace clippy invocation accepts it.
The thirteenth makes the peer table the authority
on `ensure_peer_iface`'s miss path: when the discovery and data tasks
both miss the first lookup for one peer, the first registration to reach
the table wins, the loser's route folds onto it and the losing virtual
iface is stopped after the guard drops, where before the second insert
overwrote the first and the peer received every broadcast twice. The
fifteenth wrapped the inline pipe and serial transmit loops in a
poll-level panic adapter, `CatchUnwind` (removed again by the
thirty-first), so a panic was logged,
recorded (the pipe `transmit_task_failed` status, the serial
`transmit task failed` last error) and the driver returned with its
receiver, as the spawned task of old did through its `JoinError`; it also
gives `pipe_tests.rs`, whose Linux-only test holds a guard across an
await, the test-root allowance (cross-target clippy on
`x86_64-unknown-linux-gnu` then reports zero diagnostics of the lint for
the workspace minus the two crates that pull `libdbus`). The sixteenth
names the `iface_manager` guard on `send_prepared_packet_broadcast_with_trace`,
credits the `entry()` fold in the transport bridge comment and adopts the
peer-table probe fixture. The seventeenth hardens the lint discipline
probe (allowances counted by owner tag with slack, the open
`allow(clippy::await_holding_invalid_type` form, no production allowance
outside the four pinned crates, a floor on the fn-level deny carriers,
the CHANGELOG section read label-aware, the `reticulumd` manifest checked
for neither a lint table nor workspace inheritance, and the classify
manifest gate exercised against a throwaway clone with a staged allowing
manifest) and makes the classify script's manifest listing fatal on
failure. The eighteenth makes the pipe and serial pumps finish on
whichever half ends first: both select over the caught writer and the
reader `JoinHandle`, cancel `stop` as soon as either ends and then collect
the other, so a reader panic, which never reaches its own `stop.cancel()`,
is recorded promptly instead of leaving the writer waiting on an idle
receiver (the base pipe pump awaited the reader first, so there a writer
panic left the reader waiting on the child's stdout; the base serial pump
awaited the writer first, so there a reader panic left the writer idle;
both are fixes); `CatchUnwind` drops its inner future on a caught panic and refuses a
second poll, and the serial panic arm records `tx_errors` and `link_state`
like its write-error arm. The transmit-loop panic probes move to
`pipe_tests_parts/transmit_panic.rs`, included from `pipe_tests.rs` under
its root attribute. The nineteenth re-attributes the double-broadcast fix
in the transport bridge comment to the bridge's own fan-out, which the
`entry()` fold prevents (the manager already skips `VirtualUnicast`),
widens the `manage_transport` allowance to the
three worker guard families it covers and notes in the `TransportHandler`
rustdoc that `handle_check_links` nests a link guard, then
`iface_manager`. The twentieth records two checks that had only been run
by hand as scripts: `tools/scripts/cross-target-clippy-classify.sh` (the
workspace minus the two crates that pull `libdbus`, linted for
`x86_64-unknown-linux-gnu` with `zig cc` as the C cross-compiler; `SKIP:`
when zig or the target is absent) and `tools/scripts/python-interop-classify.sh`
(the Python-in-the-loop batch, passing only when every failure is one of
the named macOS environment reds or the reference-pin test while the
reference checkout is off its pin). The twenty-first adopts the classify
manifest-gate probes (`lint_discipline_probe2.rs`: an untracked manifest
is ignored and clippy is reached through a stub `cargo`, a `warn`-level
mention is refused, a dangling `gitdir:` makes the listing fatal) and pins
the two scripts (`lint_discipline_probe3.rs`). The twenty-second pins the
stopped weave handle (`weave_management_handle_tests.rs`: before spawn the
`WeaveInterface` value holds the receiver and a remote display command
queues; after `stop_interface` the same call fails at once with
`WouldBlock` naming the closed queue) and drops the serial transmit-panic
arm's `link_state` write, which the unconditional `closed` write a few
lines later always overwrote. The twenty-third makes the interop script
classify every nextest status token (`SIGABRT`, `SIGSEGV`, `TIMEOUT` and
`TRY n FAIL` count as failures; `LEAK`, `SLOW`, `FLAKY` and `TRY n PASS` as passes)
and cross-check its counts against the nextest `Summary` line, captures
the manifest grep's exit code in the classify script and reads the
installed targets through a here-string in the cross-target script. The
twenty-fourth adopts the verdict probes for both scripts
(`lint_discipline_probe4.rs`, a stub toolchain that never runs cargo or
nextest). The twenty-fifth rewords the weave handle fixture so it says the
`WeaveInterface` value, not a driver, holds the receiver before spawn. The
twenty-sixth scopes the classify script's `dead_code` tolerance to macOS
(`uname -s` reports `Darwin`) so a Linux run fails on real dead code, tails
cargo's stderr there too, and makes the interop script keep each outcome's
status token: a listed name is tolerated only on `FAIL` or `TIMEOUT`, the
verdict lists print `name (TOKEN)`, and a `RETICULUM_PY_REPO` that is not
a git checkout fails with a `FAIL:` line. The twenty-seventh tightens the
verdict probes (the cross-build failure arm asserts the stderr tail, the
signal-token arm asserts the exact failure line and counts, the synthetic
`Summary` lines take nextest's shape) and adopts `lint_discipline_probe5.rs`
(`TIMEOUT` and `TRY n FAIL` tokens, a crash in a tolerated name, a cancelled
run, a missing tracked manifest making the listing exit 2, and a Linux
`uname` refusing the macOS tolerance). The twenty-eighth makes the
classify script count codeless error-level diagnostics (a parse, macro or
link error carries no lint code) as failures, so a non-zero cargo exit
passes only when every error-level record is a tolerated `dead_code` one,
and adds the `set -u` guard its cross-target twin had. The twenty-ninth
pins the kiss wrapper's lock span: while `run_kiss_stream_with_ifac` runs
on a duplex stream the shared receiver cannot be locked, and it can once
the stream has been cancelled and joined (the idle stream's pending
receive holds the guard; the thirty-third renames the pin to say so). The
thirtieth adopts
`lint_discipline_probe6.rs` (the stderr tail of the classify script, a
listed macOS name tolerated on `TIMEOUT`, the codeless-error arms) and
teaches the discipline probe that `_tests_parts/` directories are test
code. The thirty-first replaces the fifteenth's
adapter: the pipe and serial transmit loops are spawned tasks again that
carry the receiver in and hand it back through their `JoinHandle`, the
pump still finishes on whichever half ends first, and a transmit-task
panic, which takes the receiver with it, logs and records the failure as
before and then ends the interface (the respawn and reconnect loops
stop); `run_pipe_stream` moves to `pipe_parts/stream.rs` so
`pipe.rs` stays under the module cap, and the adapter module is deleted.
The thirty-second fixes `AutoInterfaceConfig::unicast_discovery_port`
(`auto_parts/module_prelude.rs`): it computed `discovery_port + 1`, which
overflowed in debug builds when a fixture drew the ephemeral port 65535
(Python has no answer either; its bind of `discovery_port + 1` raises,
`RNS/Interfaces/AutoInterface.py:173`), and now uses
`checked_add(1).unwrap_or(u16::MAX - 1)` so the pair stays adjacent and
distinct at the top of the range; pinned by
`unicast_discovery_port_is_the_next_port_and_steps_down_at_the_top_of_the_range`
in `default_multicast_discovery_address_sections/core_tests.rs` (48555 to
48556, 0 to 1, 65535 to 65534), and the three loopback fixtures in
`auto_runtime_parts/tests_sections/core_tests.rs` re-draw a 65535
discovery port through `reserve_loopback_udp_port_below_max`. The
thirty-third returns the pub `run_kiss_stream_with_ifac` to locking each
shared receiver per receive: a private `ReceiverLease` enum (an owned
driver receiver, or a shared mutex receiver re-locked per receive) feeds
the loop body, now `run_kiss_stream_leased`, and `run_kiss_stream_owned`
and the pub wrapper keep their signatures and wrap it, so a co-consumer
queued on the mutex is served between passes (tokio's `Mutex` is fair, so
the guard passes to a queued waiter at the pass boundary); before the
drivers took owned receivers the wrapper locked the tx receiver per pass
and the management receiver per receive, and both are now leased per
receive; the allowance moves
from the wrapper onto `ReceiverLease::recv`, the one span left. Pinned by
`kiss_stream_with_ifac_holds_the_tx_receiver_lock_while_idle_and_frees_it_on_stop`
(`kiss_parts/ifac_runtime_tests.rs`, renamed; both shapes satisfy it) and
`kiss_stream_with_ifac_serves_a_queued_locker_between_transmit_passes` in
`kiss_parts/shared_receiver_lock_span_probe_tests.rs`, which queues a
locker, drives one transmit pass and asserts the waiter is served while
the stream runs (a life-of-stream hold fails it). The thirty-fourth adopts
the transmit-join probes, `pipe_tests_parts/transmit_join_probe.rs`
(included from `pipe_tests.rs`) and
`serial_parts/transmit_join_probe_tests.rs` (a `mod` in `serial.rs`): the
transmit loop is a spawned task that is joined, never aborted, so a write
in flight when the reader ends first still reaches the child or port and
the receiver comes back, and a writer that ends first on a write error
cancels the stop token so a parked reader is collected (pinned on the
pipe side; the serial twin pins only the EOF-first join). The thirty-fifth
makes each of the thirteen app-crate allowance markers (`reticulumd`
`announce_ingest.rs` and `bridge_propagation.rs`, `meshchat-api` `chat.rs`,
`control.rs` and `lib.rs`, `lxmf-sdk` `zmq_pipeline/transport.rs` and
`client/async_ops.rs`) name its guard, the await it spans and whether the
site is to be scoped away or kept by design (the `lxmf-sdk` slot-ownership
and per-key idempotency holds), has the two remaining category sites in
`rns-transport` (`spawn_peer_data_receive_loop.rs`, the documented lock-order
nest; `meshtastic_parts/interface.rs`, the public-API-pinned shared
receiver) name their category (the former went in the thirty-ninth and
came back, with the order documented, in the forty-third), and makes
`lint_discipline_probe.rs` ask
every marked crate for the owner tag plus a non-empty reason instead of
one fixed sentence (the per-file site counts are unchanged). The
thirty-sixth has `tools/scripts/workspace-clippy-classify.sh` describe the
Darwin tolerance precisely (the interop test target builds on macOS; only
its linux-only cases are cfg'd out there, which strands their helpers as
`dead_code`) and has `tools/scripts/python-interop-classify.sh` follow its
`OK:` verdict with `tolerated but did not run: <names|none>` so a stale
tolerated name is visible; pinned in `lint_discipline_probe5.rs` and
`lint_discipline_probe6.rs`
(`interop_script_reports_tolerated_names_that_did_not_run_after_the_ok_line`).
The thirty-seventh drops the dead `process_state = "closed"` write in
`pipe.rs`'s lost-receiver arm (the post-loop block overwrote it with
`stopped`; the log line and `pipe_is_open=false` stay), names the receiver
the unix server in `local.rs` drops after its listener exits, gives the
`TransportHandler` rustdoc in `transport/mod.rs` a `# Lock discipline`
heading that lists two more nests (`iface_manager` before link in `send`'s
announce arm through `note_link_packet_sent`, inert because an announce
never addresses a link; link before destination in the resource request
size check in `resource_wire.rs`), documents on `ExportedIface` in
`transport/reticulum_path_store.rs` the snapshot window between the
`iface_manager` guard and the handler guard (Python reads
`Transport.interfaces` unlocked, `RNS/Transport.py:2983-2984` and
`:3820-3822`) and its unreachable `?` arms, and makes the negative pin in
`tests_parts/two_transport_loopback_lifecycle.rs` use `try_recv`.
The thirty-eighth adopts the shared-receiver lease probes,
`kiss_parts/shared_receiver_lease_probe_tests.rs` (a `mod` in `kiss.rs`):
a co-consumer holding the tx lock parks neither inbound decoding nor
cancellation (a per-pass lock parks the whole loop on the mutex), a
co-consumer that takes the lock after a pass consumes the next queued
packet itself and the stream resumes transmitting once it releases, and
the shared management receiver is leased per receive too (a frame fed
through it reaches the wire byte for byte and a locker queued on its
mutex is served); and the allowance-reason probe,
`fork_publish_contract_parts/lint_discipline_probe7.rs` (included from
`fork_publish_contract.rs`): every production allowance reason names a
guard noun, an await verb and a code identifier or one of the two
sanctioned category phrases, and under `kiss_parts/` the pub wrapper
carries no allowance while the one allowance sits on the lease `recv`
whose shared arm is `.lock().await.recv().await`. The thirty-ninth has
`spawn_peer_data_receive_loop.rs` take its `state` and `dedupe` guards
through one `join!` over the two lock futures and drops the fn's
`await_holding_invalid_type` allowance on the premise that `dedupe.lock()`
has a single production site so no order could invert; the premise
counted sites, not tasks (one receive loop is spawned per adopted NIC and
all of them share both mutexes), and the joined form parks the first-won
guard while the other lock pends, so two loops could wait on each other
on a multi-thread runtime; the forty-third undoes it. The thirty-ninth
also drops two stale `#[allow(dead_code)]`, on that fn (live from
`send_due_multicast_peer_announces_wi.rs`) and on
`transport/jobs_parts/link_table_cleanup.rs` (live from `jobs.rs`); the
production census went from 52 to 51 markers there and back to 52 in the
forty-third (39 in `rns-transport`, 13 in the app crates). The fortieth
drops the lost-receiver arm's
own `pipe_is_open = false` write in `pipe.rs` (the post-loop block writes
it; the log line and the `break` stay), has
`serial_parts/transmit_join_probe_tests.rs` assert `last_error == None`
after the in-flight write is joined and drop its inert root allowance
(the file holds no guard across an await), and has the
`pipe_tests_parts/transmit_join_probe.rs` header state what the
write-error test pins: the status record and the returned receiver, the
parked reader being released by the writer's own `tx_stop.cancel()`
rather than by pump ordering. The forty-first has the `# Lock discipline`
heading in `transport/mod.rs` name the two extra nests by fn (`send`'s
announce arm; the `max_request_size` check in
`handle_link_resource_packet`) instead of by line range and say both run
under the handler guard so they cannot interleave, has the
`transport/resource_wire.rs` marker name the destination
(`max_request_size`) and `iface_manager` (MTU) lock awaits its link
guard spans, and corrects the `transport/reticulum_path_store.rs` cite
to `RNS/Transport.py:3819-3821` (the throttle `if` plus the refresh). The
forty-second adds the `unicast_discovery_port` step-down to the crate
README's divergence register (Python computes `discovery_port + 1`,
`RNS/Interfaces/AutoInterface.py:173`, and its unicast bind fails there)
and has step 7 of the release recipe say that
`workspace-clippy-classify.sh` refuses any tracked manifest that mentions
`await_holding_invalid_type` and tolerates, on macOS only, the
`dead_code` of the interop test target whose linux-only cases are cfg'd
out there; the README cite is walked by `fork_release_docs_contract.rs`.
The forty-third has `spawn_peer_data_receive_loop.rs` take `state` and
then `dedupe` in sequence again, under a fn-level
`await_holding_invalid_type` allowance whose reason names the documented
lock-order nest (state, then dedupe; dedupe has no other locker), and
writes that order on the `dedupe` field of `AutoPeerDataReceiveLoopRuntime`
in `auto_runtime_parts/module_prelude.rs` so the category is now true;
the pin is `tests_sections/peer_data_receive_loop_progress.rs` (included
from `auto_runtime_parts/tests.rs`), a four-worker multi-thread test that
blasts four loopback data sockets under one `spawn_peer_data_receive_loops`
with four hundred datagrams at once and expects every `Processed` event
within two seconds (the joined form can fail this pin; the repeated-burst
twin of the forty-sixth is the one it fails every time, and the sequential
form passes both). The forty-fourth adopts
`fork_publish_contract_parts/lint_discipline_probe8.rs` (included from
`fork_publish_contract.rs`): exactly one production allowance claims the
lock-order-nest category and it sits on `spawn_peer_data_receive_loop`,
whose body takes `state` then `dedupe` sequentially while no `join!` or
`try_join!` over lock futures exists under `auto_runtime_parts` and
`dedupe.lock()` has one production site; `link_table_cleanup.rs` opens
with its marker and carries no `dead_code` allow; the `# Lock discipline`
rustdoc names fns that exist and cites no line ranges; the README register
names the unicast-port step-down with its `AutoInterface.py:173` cite; and
the serial transmit-join probe root binds no tokio guard and carries no
allowance. It also tightens `lint_discipline_probe7.rs` (`held` dropped
from the await verbs, the kiss window bounded by the file length, `e.g.`
and `i.e.` excluded from the dotted-identifier rule, the `sites >= 50`
floor annotated as tracking the census) and has the
`tests_parts/two_transport_loopback_lifecycle.rs` header name its three
announce and outbound pins. The forty-fifth rewords the `dedupe` field
rustdoc to name `spawn_peer_data_receive_loop` as the only locker and
has the probe8 README pin's doc comment describe the cite it checks.
The forty-sixth adopts
`tests_sections/peer_data_receive_loop_progress_probe.rs` (included from
`auto_runtime_parts/tests.rs`), a four-worker multi-thread test that runs
thirty rounds, each binding eight fresh loopback data sockets with a
backlog queued before the loop starts and live sends with no yield, under
one busy thread per core; each round must drain within two seconds and
its loops must shut down (the joined form stalls, the sequential form
passes), and adopts `fork_publish_contract_parts/lint_discipline_probe9.rs`
(included from `fork_publish_contract.rs`): the progress pin keeps the
shape that can see a deadlock (several sockets, a multi-thread runtime, a
bounded wait); the `dedupe` field rustdoc names the only locker and that
name resolves to the fn under the nest marker; no production source in
any crate joins lock futures; the census sentence above adds up and,
while it stood in an Unreleased section, matched the measured production
allowances and their split (the live compare has since been confined to
an Unreleased census, see the sixth narrative of the release 0.16.0 patch
below); the probe sources and auto-runtime test sections are ASCII with
headers that cite no task or lane; and the lifecycle fixture header names
each pin its file holds. The
forty-seventh adopts `fork_publish_contract_parts/lint_discipline_probe10.rs`
(included from `fork_publish_contract.rs`): the CHANGELOG Unreleased entry
describes the sequential order under its allowance and no longer vouches
for the joined form; the thirty-ninth narrative above says the premise
counted sites, not tasks, and that the forty-third undoes it; the header's
behaviour sentence confines the joined form to the thirty-ninth through
forty-third and says never in a release; the README row is attributed to
`release tooling, guard discipline` and every row's attribution is a
legend phrase; and the code-identifier rule treats `e.g.` and `i.e.` as
prose and keeps dotted paths. It also tightens `lint_discipline_probe8.rs`
(its rustdoc needle now checks the order itself, `state` before `dedupe`
after `Lock order:`, plus `only locker`; the dead `_probe` path skip is
dropped), has the `peer_data_receive_loop_progress.rs` expect message name
a loopback drop as the other cause and replaces its local plan fixture
with a new `core_tests.rs` `plan_with_data_listeners(Vec<..>)`, to which
the existing `plan_with_data_listener` now delegates, adds one rustdoc line on
`AutoPeerDataListenerSupervisor.dedupe` in `module_prelude.rs` pointing at
the runtime field for the lock order, and has the
`tests_parts/two_transport_loopback_lifecycle.rs` header also name
`try_send_announce` surfacing the build error as `Err`.
The forty-eighth (`9136c972`) has
`fork_publish_contract_parts/lint_discipline_probe9.rs` pin the
repeated-burst twin's shape (a multi-thread flavour, at least two workers,
at least ten rounds, at least two sockets, `CpuPressure::start()`, the
two-second bound and its include from `auto_runtime_parts/tests.rs`), pin
the one-line `AutoPeerDataListenerSupervisor.dedupe` rustdoc that points at
`AutoPeerDataReceiveLoopRuntime::dedupe` for the lock order, add the
`try_send_announce` clause to the lifecycle header pin, drop the dead
`_probe` path filters from both workspace-wide scans, skip intervening
attributes when locating the marked fn, and name the leading-number parse;
has `lint_discipline_probe10.rs` read only the slice between the
thirty-ninth and fortieth narratives for its thirty-ninth pins (so a later
narrative quoting the needles cannot vouch for them) and keep only the
README row equality (the root ledger contract owns the every-row legend
sweep); caps `tests_sections/peer_data_receive_loop_progress_probe.rs` at
a backlog of sixty-four and ninety-six live datagrams per socket (at most
160 datagrams, about 120 KiB by kernel accounting, below the 208 KiB Linux
default receive buffer), has a stalled round report whether
it drained, whether its loops shut down and whether either mutex is still
held, and names a loopback drop as the other cause in its assert; rewords
the `peer_data_receive_loop_progress.rs` sender-registration comment (both
locks are taken either way); and backticks the identifier in the
supervisor pointer rustdoc in `auto_runtime_parts/module_prelude.rs`.
Against the joined form the capped twin fails five of five runs with every
stalled round reporting both mutexes held; the sequential form passes five
of five in under a second.
The forty-ninth has `lint_discipline_probe9.rs` pin that cap (backlog plus
live datagrams per socket at most 160) on the twin's shape test and has the
twin's `drain_burst` rustdoc state the margin in the same terms.
Pinned by
`tcp_client/tests/tx_queue_survives_reconnect.rs`,
`kiss_parts/tx_queue_survives_reconnect_tests.rs`,
`local/tests/tx_queue_survives_reconnect.rs`,
`tests_sections/peer_route_table_expiry.rs`,
`tests_sections/peer_route_table_probe.rs`,
`tests_sections/peer_data_receive_loop_progress.rs` (four receive loops
on one `state`/`dedupe` pair keep making progress under concurrent load),
`tests_sections/peer_data_receive_loop_progress_probe.rs` (thirty bursts
on eight sockets under CPU pressure each drain within two seconds; a
stalled burst reports whether either mutex is still held),
`tests_parts/two_transport_loopback_lifecycle.rs`,
`pipe_tests_parts/transmit_panic.rs` and `serial_parts/run_serial_stream.rs`
(the transmit-loop and reader panic pins),
`pipe_tests_parts/transmit_join_probe.rs` and
`serial_parts/transmit_join_probe_tests.rs` (the transmit-join pins),
`weave_management_handle_tests.rs`,
`fork_publish_contract_parts/lint_discipline_probe.rs`,
`fork_publish_contract_parts/lint_discipline_probe2.rs`,
`fork_publish_contract_parts/lint_discipline_probe3.rs`,
`fork_publish_contract_parts/lint_discipline_probe4.rs`,
`fork_publish_contract_parts/lint_discipline_probe5.rs`,
`fork_publish_contract_parts/lint_discipline_probe6.rs`,
`fork_publish_contract_parts/lint_discipline_probe7.rs` (every
allowance reason names its guard and await; the kiss wrapper holds no
allowance),
`fork_publish_contract_parts/lint_discipline_probe8.rs` (one
lock-order-nest allowance, on the peer-data loop, with the order on the
`dedupe` field; no join over lock futures in the auto runtime),
`fork_publish_contract_parts/lint_discipline_probe9.rs` (the progress pin
and its repeated-burst twin keep their deadlock-visible shape and the
twin's depth cap; the
supervisor's `dedupe` field points at the lock-order doc; no production
source joins lock futures; every census sentence the ledger states adds
up, and the one an Unreleased section states equals the census the tree
carries),
`fork_publish_contract_parts/lint_discipline_probe10.rs` (the ledger and
changelog prose on the lock order, read from the thirty-ninth narrative
itself; the README row's attribution; the probe9 parentheticals of both
0.16.0 sections state the split census pin; both 0.16.0 sections cite the
frozen-sections probe),
`kiss_parts/ifac_runtime_tests.rs` and
`kiss_parts/shared_receiver_lease_probe_tests.rs` (the per-receive lease
of both shared receivers, including a queued locker served across a
transmit pass).

Fork commits `829c8e6d`, `d629ac08`, `cb818b0a`, `a55eaf6f`, `e4046601`,
`0c553858`, `f5f8b639`, `6ecb0340`, `c78bdc7d`, `ca66c50d`, `00bd6579`,
`24cf2089`, `31ce6211`, `615d9e45`, `16850244`, `f8b74067`, `4d6d7280`,
`320720af`, `ba84a543`, `597fb2b8`, `46f5cb21`, `59acbc9f`, `e19fc0ba`,
`c0348634`, `0c49f2d9`, `a31cb1a0`, `91ba55f9`, `b4e0cf47`, `6d6f7aa8`,
`f55e9ab2`, `03639529` and `ea67d176`:
H5, shared-instance hardening. The library behaviour changes are:
`Transport::attach_shared_instance` refuses a `SharedInstanceEndpoint::Tcp`
whose address is not loopback with the new
`RnsError::SharedInstanceEndpointNotLoopback`, before any lock is taken and
with one warning, where it used to attach it with a warning; a caller that
sets `SharedInstanceOptions::allow_remote_endpoint(true)` gets the old
attach with one warning per attach, now in key=value form (first,
breaking); `RejectReason::Oversize` and `RejectReason::Unknown` are gone
from `resource/outcome.rs`, and the storage-feature module
`transport::test_bridge` is gone with its declaration (second, both
breaking); while attached, the duplicate filter is skipped only for packets
arriving on the interface flagged as the shared instance, or on every
interface when none is flagged, where it was skipped on every interface
(third); `Link::teardown` sends the LINKCLOSE packet for a link in
`Handshake` as well as `Active` and `Stale`, and the drop flush would
inherit it, though no `in_links`/`out_links` entry is observable in
`Handshake`: the responder proves, which makes it `Active`, before the
insertion (`transport/path.rs:372` vs `:383`;
`destination/link_parts/link_sections/new.rs:137-138`)
(fourth), and building that LINKCLOSE no longer warns `can't create data
packet for closed link` for a `Handshake` or `Stale` link (thirteenth); the
reconnect consumer's rule that treated a reconnect event arriving without
its disconnect as a lost disconnect and flushed first (fifth) is superseded
by the thirteenth, which restores the plain biased loop and records the
proof that the case cannot occur; the drop flush sends no LINKCLOSE for a link that rode the
dropped interface itself, where the packet used to be queued on the
client's channel and reach the restarted instance as a close for a link it
never knew (sixth); and reticulumd's shared-instance client posture goes
through `Transport::attach_shared_instance`, so the daemon gains the drop
flush and the reconnect re-announce, its unix and TCP shared-instance
clients wait the library default 8 s after a drop instead of the clients'
own 5 s, one shared instance per process is the rule and a second
client-posture entry is a recorded startup failure naming the one already
attached (`iface=<hash>`), a configured non-loopback shared-instance host is refused by the
daemon's own config before any attach, a host name such as `localhost`
resolves to its IPv4 loopback address first (twelfth), the per-interface `fixed_mtu`,
`force_shared_instance_bitrate` and mode reach the client through the
options, `prefer_ipv6` drives the address pick (IPv6 loopback first, then
any IPv6, then the IPv4 order) while `connect_timeout` and
`max_reconnect_tries`, which the shared-instance client has no setting for,
are warned about at startup, left out of the reference TOML's `local` and
`local_client` blocks and no longer echoed in settings JSON for those kinds
(nineteenth), and the daemon's own
stream-reconnect tunnel synthesizer serves only its `tcp_client` and
`backbone_client` interfaces (ninth); under `--strict-interface-startup`
the preflight dials the picked `SocketAddr` rather than the host string, so
a shared instance on the other loopback family is a recorded startup
failure instead of a pass (twenty-fourth); and `prefer_ipv6` is advertised
in the reference TOML's `local` and `local_client` blocks and echoed in
settings JSON for those kinds (twenty-sixth). The fork-only `SharedInstanceOptions`
builders `with_mtu`, `with_forced_bitrate` and `with_interface_mode` reach
the spawned client and `with_reconnect_wait` clamps at origin (first), and
`LocalUnixClient` gains inspection getters (seventh) and
`SharedInstanceOptions` the public `mtu` and `forced_bitrate_bps` getters
(twenty-fifth); everything else keeps its behaviour. The first commit adds
`RnsError::SharedInstanceEndpointNotLoopback` to `error.rs`, has the attach
in `links_parts/transport_sections/shared_instance.rs` refuse a
non-loopback TCP endpoint and warn in key=value form (`endpoint=<addr>`)
for one the options admit, gives `SharedInstanceOptions`
(`transport/shared_instance.rs`) `allow_remote_endpoint`, `with_mtu`,
`with_forced_bitrate` and `with_interface_mode` and has
`with_reconnect_wait` clamp its wait to at least 1 ms at origin as the
clients already did; rewrites
`tests_parts/two_transport_shared_instance_endpoint_warn.rs` around the
refusal and the admitted warn, has `two_transport_shared_instance_probe12.rs`,
`two_transport_shared_instance_probe13.rs` and
`two_transport_shared_instance_probe14.rs` opt in, pins the clamp in
`two_transport_shared_instance_probe10.rs`, adds
`two_transport_shared_instance_options.rs` (included from
`transport/tests.rs`), and gives the README its shared-instance paragraph
and the register row. The second removes `RejectReason::Oversize` and
`RejectReason::Unknown` from `resource/outcome.rs` (both reserved with no
producer; `PeerCancelled` is the one variant and the enum stays
`non_exhaustive`), deletes the storage-feature `transport/test_bridge.rs`
(`InboundTestBridge`, `register`, `reset`, `deliver_outbound`) and its
declaration in `transport/mod.rs`, drops the two arms from
`tests/outbound_outcome_api.rs` and rewords the README outcome sentence;
the deleted `transport/test_bridge.rs` is no longer in the tree and so has
no row in the table above. `cargo semver-checks` against `v0.15.1` reports
four major findings and no minor: `enum_variant_missing` for the two
variants, `function_missing` for `reset`, `register` and
`deliver_outbound`, `module_missing` for `test_bridge` and `trait_missing`
for `InboundTestBridge`. The third gates the duplicate filter in
`transport/inbound_processing.rs` per arriving interface
(`skip_duplicate_filter`), adds `InterfaceManager::has_shared_instance_interface`
to `iface_parts/interfacemanager_management.rs`, updates the test caller in
`transport/handler.rs`, adds a two-interface fixture to
`transport/inbound_processing_tests.rs` and the sentence to the README. The
fourth has `can_send_teardown` in `destination/link_parts/module_prelude.rs`
admit `Handshake`, splits the pin in
`link_status_predicates_make_lifecycl_sections/core_tests.rs`, adds
`link_status_predicates_make_lifecycl_sections/teardown_sends_link_close_for_handshake_link_tests.rs`
(included from `link_parts/link_status_predicates_make_lifecycl.rs`),
rewords the drop-flush rustdoc in
`links_parts/transport_sections/shared_instance_reconnect.rs` and the
README sentence to say every link past `Pending`, and removes the README
register row that had recorded the gap. The fifth tracks the pending
disconnect in `shared_instance_reconnect.rs` (`disconnect_pending`) so a
reconnect that arrives without it flushes first and records the lost event
at debug, adds `tests_parts/two_transport_shared_instance_storm.rs`
(included from `transport/tests.rs`) with the lost-disconnect fixture and a
storm of six restarts that loses no event, and adds the README clause; the
thirteenth supersedes its consumer rule and its fixture. The
sixth has the drop flush in `shared_instance_reconnect.rs` skip the close
packet of a link whose interface is the dropped one
(`close_packets_skipped`) and has the drop line read `N close packet(s)
sent, M skipped on the dropped interface`, re-pins
`two_transport_shared_instance_probe11.rs` on the new line, adds the
skipped-close fixture to the storm file and the README clause. The seventh
gives `LocalUnixClient` (`iface/local.rs`) the inspection getters `addr`,
`mtu_value`, `forced_bitrate_bps`, `reconnect_wait`,
`reconnect_events_enabled` and `disconnect_events_enabled` with a pin in
its test module, makes the re-announce select in
`shared_instance_reconnect.rs` `biased` towards cancel, rewords the
`reverse_table` wording in `transport/link_table.rs`,
`shared_instance_reconnect.rs` and the README (the received-packet entries,
not the receipt guard), extends the `TunnelTable::clear` rustdoc in
`transport/tunnels.rs` with the interface-to-tunnel index and the
`log_shared_instance_task_join_failed` rustdoc in
`links_parts/transport_sections/shared_instance.rs` with the aborted-handle
case. The eighth, test-only, has the lib test logger in
`tests_parts/two_transport_loopback_requests_isolation.rs` admit the
resource target and keep its dropped-outcome-receiver lines, pins in
`two_transport_loopback_resources_outcome_probe.rs` that a verdict whose
receiver was dropped is recorded once at debug, and pins in
`two_transport_shared_instance_tasks.rs` that a task aborted through its own
handle is reported once at warn by `stop`. The ninth adds
`bootstrap_interface_startup_parts/shared_instance_attach.rs` and
`shared_instance_attach_tests.rs` to reticulumd, routes the five
client-posture arms of `bootstrap_interface_startup_parts/module_prelude.rs`
through it, includes both from `bootstrap_interface_startup.rs`, drops the
connected-flag plumbing from `bootstrap_transport.rs` and adds the README
sentence. The tenth widens the README row pin in
`fork_publish_contract_parts/lint_discipline_probe10.rs` to the three
patches that touched the README. The eleventh has
`tools/scripts/patchset-ledger-check.sh` test each commit cite with a bash
substring match instead of a `printf | grep -q` pipe: with this section
past the pipe buffer, `grep -q` exited on an early match while `printf` was
still writing, and under `pipefail` the SIGPIPE read as an uncited commit,
a different one on every loaded run. The twelfth has reticulumd's
`bootstrap_interface_startup_parts/shared_instance_attach.rs` resolve a
shared-instance host name to every address and pick the IPv4 loopback
first, then any IPv4 address, then the first resolved
(`pick_shared_instance_tcp_addr`), where it took the resolver's first
address and so could dial `[::1]` for `localhost` while the shared instance
listened on `127.0.0.1`; it adds the picker's unit test, a `localhost`
attach, the config-refuses-a-remote-host test and the `::1` attach to
`shared_instance_attach_tests.rs`. The thirteenth restores the plain biased
loop in `shared_instance_reconnect.rs` and replaces the fifth's rule with
the proof in its rustdoc (two `mpsc::channel(8)` queues, the disconnect
emitted before the reconnect each cycle, every queued disconnect served
before any reconnect, so a disconnect is never dropped while its reconnect
lands and the realistic storm loss is a reconnect, healed by the next one
that lands; a per-cycle sequence number would change the
`Sender<AddressHash>` payload and is deferred), removes the hand-built
consumer fixture from `tests_parts/two_transport_shared_instance_storm.rs`
and keeps the six-restart storm; adds `LinkStatus::can_build_packet` to
`destination/link_parts/module_prelude.rs` and makes it the guard of
`packet_with_context` in `link_sections/remove_channel_handler.rs`, so a
LINKCLOSE built for a `Handshake` or `Stale` link no longer warns `can't
create data packet for closed link`, pinned in
`link_status_predicates_make_lifecycl_sections/core_tests.rs`, from which
the fourteenth moves that pin to
`teardown_sends_link_close_for_handshake_link_tests.rs` as its own test
since the file sat at the module-size budget; adopts
`tests_parts/two_transport_shared_instance_probe15.rs` (included from
`transport/tests.rs`), the no-consult case in
`transport/inbound_processing_tests.rs` and the Unreleased migration pins
in `tests/breaking_changes_compile_fail.rs`; and corrects the CHANGELOG
and README prose (the proof replaces the lost-disconnect sentence, the
daemon's own loopback refusal is named ahead of the library's, the
`rns-rpc` bridge is no longer called the same shape, the register gains the
dedup-gate row and the attach section names the remaining builders and
getters). The fifteenth, test-only, adopts
`tests_parts/two_transport_shared_instance_probe16.rs` (included from
`transport/tests.rs`): a `Handshake` teardown builds its LINKCLOSE with no
`can't create data packet for closed link` warning, with a data packet
built from the same `Handshake` link as the positive control that still
warns; and a reconnect served without its disconnect, the shape the fifth's
rule read as a lost disconnect, re-synthesizes the tunnel, runs no flush,
infers no lost event and keeps the learned path. That is the one pin of the
thirteenth's reverted rule: both storm tests stay green under the fifth's
consumer, so this fixture is what discriminates. The lib test logger in
`tests_parts/two_transport_loopback_requests_isolation.rs` gains the
closed-link packet warning family the count reads. The sixteenth has the
attach debug line in `links_parts/transport_sections/shared_instance.rs`
name the endpoint kind as `kind=`
(`iface=<hash> kind=tcp reconnect_wait=<wait>`) where it used `endpoint=`,
the key the warn lines use for the address, and re-pins the line's shape in
`tests_parts/two_transport_shared_instance_probe5.rs` and
`tests_parts/two_transport_shared_instance_probe6.rs`. The seventeenth,
doc-only, corrects three rustdocs: the `TunnelTable::clear` doc in
`transport/tunnels.rs` names the interface-to-tunnel index's Python twin,
`interface.tunnel_id` (`RNS/Transport.py:2827`, `:2834`, read at `:2467`),
which `shared_connection_disappeared` (`:3690-3702`) leaves set so Python's
`note_path` on a vanished tunnel logs the `:2469` warning where the fork's
does nothing; the no-flag arm comment in `transport/inbound_processing.rs`
names both routes to it, a posture set by hand and `stop_interface` of the
attached interface; and the `SharedInstanceOptions` doc in
`transport/shared_instance.rs` says loopback is recognised in any notation
after `to_canonical()`. The eighteenth, test-only, anchors the storm's
cycle counter in `tests_parts/two_transport_shared_instance_storm.rs` on
the drop summary's `reverse route(s) cleared` tail, since the per-link
close-packet line shares the `disconnected,` prefix and must not count as a
cycle, rewords the file header to say the storm pins the ordering and the
loss-free service at restart rate, and adds the `#[cfg(unix)]` twin of the
mode-and-MTU options pin to
`tests_parts/two_transport_shared_instance_options.rs`. The nineteenth has
reticulumd's `bootstrap_interface_startup_parts/shared_instance_attach.rs`
honour `prefer_ipv6` in `pick_shared_instance_tcp_addr` (IPv6 loopback
first, then any IPv6, then the IPv4 order) and warn at startup for
`connect_timeout` and `max_reconnect_tries` (`ignored_shared_instance_keys`;
`[daemon] <posture> name=<label> ignores <key>`), drops the two keys from
the `local` and `local_client` blocks of `examples/interfaces-reference.toml`
and from the settings JSON echo for those kinds in
`config_parts/interfaceconfig_sections/enabled.rs`, deletes the dead
`local | local_client` branch of `build_tcp_client_adapter` in
`bootstrap_interface_startup_parts/module_prelude.rs` and retargets its
bitrate test as `local_client_attach_registers_the_mode_and_mtu_from_the_entry`
in `shared_instance_attach_tests.rs`, which also gains the `prefer_ipv6`
pick, the ignored-key list and
`local_client_localhost_host_connects_to_the_ipv4_loopback_listener` (a
listener on `127.0.0.1` alone sees the accept). The twentieth has
`tools/scripts/semver-major-findings-check.sh` test each expected lint with
a bash substring match instead of `printf | grep -q`, the pipe shape the
eleventh dropped from the ledger script. The twenty-first reflows two
lines of `tests_parts/two_transport_shared_instance_probe6.rs` and
`tests_parts/two_transport_shared_instance_probe16.rs` that the shorter
`kind=` key and a long test name let `rustfmt` put on one line. The
twenty-second writes the README's drop-flush paragraph (the `Handshake`
LINKCLOSE would be inherited; `interface.tunnel_id` is the index's twin)
and the register's responder-`Active`-on-prove row. The twenty-third,
test-only, adds three files: reticulumd's
`bootstrap_interface_startup_parts/shared_instance_attach_probe_tests.rs`,
mounted from `shared_instance_attach_tests.rs` (`prefer_ipv6` dials the
`[::1]`-only listener for `localhost`; one startup warning per ignored key
under either client posture and none without the knobs;
`force_shared_instance_bitrate` paces the first frame on the new stream),
`crates/apps/reticulumd/tests/config_parts/shared_instance_client_knobs.rs`,
included by `tests/config.rs` (the two knobs still parse on the local
kinds, `connect_timeout = 0` is still refused, the echo drops them for
those kinds alone and the reference TOML's local blocks no longer advertise
them), and `tests_parts/two_transport_shared_instance_probe17.rs` (the
forced bitrate paces the first frame on a fresh stream), and points the
header of `tests_parts/two_transport_shared_instance_options.rs` at it.
The twenty-fourth has `startup_local_tcp_attach_endpoint` in
`bootstrap_interface_startup_parts/module_prelude.rs` resolve and pick the
address before the `--strict-interface-startup` preflight, which now dials
the picked `SocketAddr` rather than the host string, whose
`TcpStream::connect(&str)` tried every resolved family and so passed on a
loopback the attach never dialled; two pins in
`shared_instance_attach_probe_tests.rs` (a listener on the other loopback
family alone is a recorded startup failure naming the picked address; the
picked family listening passes and sees the accept). The twenty-fifth
widens `SharedInstanceOptions::mtu` and
`SharedInstanceOptions::forced_bitrate_bps` in `transport/shared_instance.rs`
to `pub`, factors `shared_instance_options_for` out of
`attach_shared_instance_client` in
`bootstrap_interface_startup_parts/shared_instance_attach.rs` and pins it
in the new `shared_instance_attach_options_tests.rs`, mounted next to the
probe child (the client's default MTU and no forced bitrate on a bare
entry; the entry's `mtu` and bitrate otherwise). The twenty-sixth
advertises `prefer_ipv6` in the `local` and `local_client` blocks of
`examples/interfaces-reference.toml`, echoes it for those kinds in
`config_parts/interfaceconfig_sections/enabled.rs`, documents the pick
order on `pick_shared_instance_tcp_addr` (loopback of the preferred family,
any address of it, the other family likewise, then the resolver's first
answer, reached by an IPv6-only answer under the default order) and pins
the single-family non-loopback arms in
`shared_instance_attach_options_tests.rs` and the advert and the echo in
`shared_instance_client_knobs.rs`. The twenty-seventh tightens the
endpoint-warn pins in
`tests_parts/two_transport_shared_instance_endpoint_warn.rs` (the refusal
names `allow_remote_endpoint`; the accepted-remote line names the
interface), has `data_packet_into` in
`link_sections/remove_channel_handler.rs` guard with
`can_build_packet(PacketContext::None)` as `packet_with_context` does,
documents `has_shared_instance_interface` in
`iface_parts/interfacemanager_management.rs` (the duplicate filter's
per-interface skip falls back to every interface while it is false) and
`remove_stale`'s pruning of the interface-to-tunnel index in
`transport/tunnels.rs`, says in the header of
`tests_parts/two_transport_shared_instance_storm.rs` that the fixture sits
below the drop regime by construction (each restart waits for the
re-accept, so the two `mpsc::channel(8)` queues never hold more than two
events), and has `lint_discipline_probe10.rs` say the README row carries
every patch attribution that touched it. The twenty-eighth has
`tools/scripts/semver-major-findings-check.sh` run `cargo semver-checks`
under its own `<CARGO_TARGET_DIR or target>/semver-findings-check` target
dir: both placeholder builds wrote their rustdoc JSON to the workspace
`target/doc` the rustdoc gate also uses, where a fresh `cargo doc` let one
side parse the other side's JSON and the verdict became a false "no semver
update required"; the new
`fork_publish_contract_parts/release_tooling_probe6.rs`, included from
`fork_publish_contract.rs`, pins the dir and the unchanged check-release
arguments with a recording `cargo` stub, with and without an operator-set
`CARGO_TARGET_DIR`. The twenty-ninth, test-only, adds reticulumd's
`bootstrap_interface_startup_parts/shared_instance_attach_probe2_tests.rs`,
mounted from `shared_instance_attach_tests.rs` (the default pick rejects an
IPv6-only listener for `localhost`; an IP-literal host passes strict
startup and attaches; the lenient path never preflights). The thirtieth
has the second-entry refusal in
`bootstrap_interface_startup_parts/shared_instance_attach.rs` end with
`iface=<hash>` of the entry holding the slot, read from
`Transport::shared_instance`, and has
`second_client_posture_entry_is_recorded_as_already_attached` in
`shared_instance_attach_tests.rs` assert it on the batch failure and the
runtime record. The thirty-first marks `SharedInstanceOptions::mtu` and
`SharedInstanceOptions::forced_bitrate_bps` in `transport/shared_instance.rs`
`#[must_use]` as the builders are, names the two getters in the crate
README, adds `tests_parts/two_transport_shared_instance_probe17_unix.rs`,
included from `transport/tests.rs` (the forced bitrate paces the first
frame on a fresh stream over a raw `UnixListener`, the unix arm of the
spawned client), and has the header of
`tests_parts/two_transport_shared_instance_options.rs` name both wire
pins. The thirty-second has every skip note in
`shared_instance_attach_tests.rs`, `shared_instance_attach_probe_tests.rs`
and `shared_instance_attach_probe2_tests.rs` print `skipped:` and adds to
`shared_instance_attach_probe2_tests.rs` a pin that feeds the `[::1]`
`pick_shared_instance_tcp_addr` returns under `prefer_ipv6` straight into
`attach_shared_instance_client` and sees the accept on the `[::1]`-only
listener, so it needs no resolver and cannot skip where `localhost` has no
AAAA record. Pinned by
`tests_parts/two_transport_shared_instance_endpoint_warn.rs`,
`tests_parts/two_transport_shared_instance_options.rs`,
`tests_parts/two_transport_shared_instance_probe10.rs`,
`tests_parts/two_transport_shared_instance_probe11.rs`,
`tests_parts/two_transport_shared_instance_probe12.rs`,
`tests_parts/two_transport_shared_instance_probe13.rs`,
`tests_parts/two_transport_shared_instance_probe14.rs`,
`tests_parts/two_transport_shared_instance_probe15.rs` (the refusal wins
over a held slot and over a stopped transport, and the error's `Display`
names the rule),
`tests_parts/two_transport_shared_instance_probe16.rs` (the quiet
`Handshake` LINKCLOSE with its data-packet positive control, and the lone
reconnect that keeps the tables),
`tests_parts/two_transport_shared_instance_probe17.rs` (the forced bitrate
paces the first frame on a fresh stream) with
`tests_parts/two_transport_shared_instance_probe17_unix.rs` (the same over
the unix arm),
`tests_parts/two_transport_shared_instance_probe5.rs` and
`tests_parts/two_transport_shared_instance_probe6.rs` (the `kind=` line),
`tests_parts/two_transport_shared_instance_storm.rs` (the skipped close
packet and the storm of six restarts),
`tests_parts/two_transport_shared_instance_tasks.rs`,
`tests_parts/two_transport_loopback_resources_outcome_probe.rs`,
`transport/inbound_processing_tests.rs` (the two-interface dedup gate and
the no-consult case), `tests/breaking_changes_compile_fail.rs` (the
Unreleased migrations),
`link_status_predicates_make_lifecycl_sections/teardown_sends_link_close_for_handshake_link_tests.rs`
and `link_status_predicates_make_lifecycl_sections/core_tests.rs`,
`tests/outbound_outcome_api.rs`, the `iface/local.rs` test module and
reticulumd's `bootstrap_interface_startup_parts/shared_instance_attach_tests.rs`
(the attached record's interface fills the transport's slot and sets the
connected posture for the TCP, `LocalClientInterface` TCP and unix arms;
two client entries leave one attached record and one failure; a remote
host is refused by the config before any attach; `::1` and `localhost`
attach, the latter on the IPv4 loopback address, whose listener sees the
accept; the pick with and without `prefer_ipv6`; the ignored-key list; the
mode and MTU on the attached interface),
`bootstrap_interface_startup_parts/shared_instance_attach_probe_tests.rs`
(`prefer_ipv6` reaches the dial, one warning per ignored key, the forced
bitrate paces the first frame, strict startup passes iff the picked family
listens),
`bootstrap_interface_startup_parts/shared_instance_attach_probe2_tests.rs`
(the default pick, the IP-literal host and the lenient path under the
strict preflight order; the `[::1]` pick fed straight into the attach),
`bootstrap_interface_startup_parts/shared_instance_attach_options_tests.rs`
(the options an entry asks for; the single-family pick arms) and
`crates/apps/reticulumd/tests/config_parts/shared_instance_client_knobs.rs`
(parse, echo, zero-timeout refusal, reference TOML text).

Fork commits `985bd5bd`, `81c9ed73`, `faacb7fd`, `9877bb6e`, `5631defa`,
`1f321d0d`, `8f6b847c`, `218d784a`, `dbe495ca`, `4783f1ef`, `db4c5a5e`,
`44962a96`, `ce8ed659`, `9865dbdd`, `e5ba2807`, `1b04a361`, `f890dbf9`,
`fd6322b5`, `05975d7d`, `5cca182d`, `42f988ce`, `f2ea78f9`, `6c5ca548`,
`012f7337`, `63bbbc87`, `2c89e7ba`, `f6c0b59c`, `842feae6`, `c296bb84`,
`ceccaeb1`, `22961b3b`, `71c9e7c6`, `eb45dc62`, `8b3e02eb`, `e1804e1c`,
`07c1fe37`, `cbe20719`, `90ec6e86`, `a2333881`, `18452f13`, `4072932d`,
`50db3da3`, `a284f96a`, `c926a2e6`, `93d28bc6`, `95467e04` and
`a30aa093`: H6, carried hygiene. The library behaviour
changes are: an inbound resource cancel, hash update, part or
split-segment advertisement reaches only a transfer on the link it
arrived on (first); a rejected resource advertisement is counted per link
and warned on the first and every 64th, where the only warn for it sat in
a branch that could not run (second); an in-limit response packet for a receipt
already `Receiving` cancels the response Resource still in flight instead
of leaving it to complete (third); a link restart or close forgets the
unproven data hashes (fourth); a response whose link is no longer `Active`
is dropped before a packet is built (fifth), the resource form under its
second link guard too (thirty-eighth); a resource retry is recorded
as not dispatched only when no interface sent or queued it (sixth); the
packet hashlist flush waits for the packet cache and replaces the file by
rename (seventh); the `TcpClient` connect await breaks out on cancel
(eighteenth); a split assembly is torn down, and an outgoing resource
served, only on the link that owns it, and an advertisement the receiver
constructor refuses joins the per-link count (twenty-eighth); a response
record no receipt owns cancels its overtaken Resource as a receipt's does
(twenty-ninth); each hashlist save writes its own temporary file
(thirtieth); and the load-time orphan sweep tolerates an orphan another
process removed first (fortieth) and warns about, instead of failing the
load on, one it cannot remove (forty-third). `RejectReason` gains `Display` (eleventh). In the apps,
reticulumd control requests decode through `RequestFrame::decode`
(tenth), the app announce sites report a failed announce build with the
role that asked for it (twelfth, thirty-sixth) and the rns-tools
independent interop node merges link snapshots instead of replacing them
(thirteenth) and reports `is_path_response` from the announce most
recently seen for the link's destination when the link is first recorded
(thirty-second).
Everything else keeps its behaviour. The first commit makes every lookup
in the packet path of `resource/manager.rs` require the entry's `link_id`
to equal the arriving link's: the split-segment expected-segment check in
admission, the hash update, the part loop and both `cancel_into` arms,
which now take the link id from the dispatcher; before, inbound receivers
and segment assemblies were keyed by hash alone, so a peer naming a
sibling link's resource hash could tear down or alias that link's
assembly, and a receiver cancel for an outgoing resource was open the
same way. Pinned by the two cross-link cancel cases in
`resource/tests_link_scope.rs` (written into
`resource/tests_timeouts_lifecycle.rs` and moved by the seventeenth). The
second drops from `resource/advertisement_limits.rs` the transfer-size
warn branch that the smaller reference cap ahead of it made unreachable,
turns the part-count line into a debug line, and has
`ResourceManager::record_rejected_advertisement` count each drop in
`LinkStats::rejected_advertisements` (`resource.rs`), warning on the first
and on every 64th. Pinned by
`resource_manager_counts_rejected_advertisements_per_link` in
`resource/tests_advert_limits.rs`. The third has `resolve_pending_request`
(`link_sections/pending_requests.rs`) hand back the receipt's inbound
response Resource on the packet arm as well as the oversize one, so the
accepted-packet arm of `link_sections/new.rs`, which already queues what
that fn returns as an owed cancel the transport sends on the same packet,
now owes it too; Python's receipt is
single-outcome, the packet sets READY (`RNS/Link.py:873`) and removes the
pending request (`:881-883`), the Resource's later conclusion finds
nothing (`:897-912`) and only a FAILED receipt's Resource is cancelled
(`:1417-1435`), so the crate README register row is rewritten to say the
Resource is cancelled here. Pinned by
`link_sections/pending_requests_resolve_tests.rs` and by
`tests_parts/two_transport_loopback_requests_resource_form_sizes_cancel_probe.rs`,
whose in-limit case now expects one receiver cancel where it expected
none. The fourth has `Link::restart` and `finalize_local_close`
(`link_sections/next_watchdog_deadline.rs`) clear `unproven_data_hashes`
beside the other per-session state, so a hash recorded for a finished
session cannot match a late proof. Pinned by
`link_sections/data_proof_tests.rs`. The fifth has `send_packet_response`
and `send_response_resource` (`transport/request_dispatch.rs`) read the
link status under the guard they already hold and drop the response with
a debug line when `LinkStatus::can_exchange_data` (widened to `pub(crate)`
in `link_parts/module_prelude.rs`) is false; the resource form returns
`ConnectionError`, as it does when the advertisement never leaves (the
thirty-eighth repeats the check under the resource form's second guard).
Pinned by `tests_parts/request_dispatch_closed_link.rs`, whose oracle the
thirty-ninth widens to the swept-link arm. The sixth has
`send_resource_retry` (`transport/jobs.rs`) log `retry_not_dispatched`
only when `sent_ifaces == 0 && queued_ifaces == 0`, the pairing the
delivery-proof dispatch already used, opens the fn to the transport tests
as `pub(super)`, and teaches the shared `TestLogger` in
`tests_parts/two_transport_loopback_requests_isolation.rs` the jobs
target. Pinned by `tests_parts/resource_retry_dispatch.rs` (an interface
that matches nothing records the miss; a link without a bound interface
still leaves through path routing). The seventh has
`Transport::save_packet_hashlist` (`transport/runtime_management.rs`)
clone the packet cache out of the handler guard and await its lock in a
statement of its own, where it used `try_lock` under the handler guard
and failed `packet cache is busy` whenever an inbound packet was in
flight, and has `ReticulumPacketDiskCache::save_packet_hashlist`
(`transport/packet_disk_cache.rs`) write `packet_hashlist.raw.tmp` and
rename it over the target. Pinned by
`tests_parts/packet_hashlist_flush.rs`. The eighth documents
`Transport::send_prepared_packet_broadcast_with_trace` (`transport/core.rs`)
as the send for already-prepared, non-link packets that records nothing
in the packet cache or the link tables; the body is unchanged. Pinned by
`tests_parts/prepared_broadcast_link_contract.rs`. The ninth has
`transport/wire_receipt.rs` resolve proof links through
`resource_wire::link_by_id` instead of its own copy of the lookup, and
drops from that helper (`transport/resource_wire.rs`) the
`out_links.get(link_id)` step, which never hit because `out_links` is
keyed by destination hash. The tenth has reticulumd's
`parse_control_request_payload`
(`src/bin/reticulumd/inbound_control_parts/module_core.rs`) decode through
`RequestFrame::decode`, which bounds depth and lengths before allocating
and refuses trailing bytes and reserved markers, where `rmp_serde` had
accepted trailing bytes, and refuses a `requested_at` that is not
`float64`, so the control-request fixture in
`inbound_control_parts/test_validated_peer_links_sections/core_tests.rs`
sends an f64 `requested_at` instead of Nil; it also pins the trailing-byte
and reserved-marker refusals. The eleventh implements `Display` for
`RejectReason` (`resource/outcome.rs`), points the `RequestError::Receive`
rustdoc (`destination/request/receipt.rs`) at the crate README register,
and adds that register row: a response Resource failing in transfer fails
the receipt here, where Python leaves the receipt in its last status
(`RNS/Link.py:1367`, `:1377-1381`, `:1435`). Pinned by the `to_string`
assertion in `tests/outbound_outcome_api.rs`. The twelfth moves the 19
app `send_announce` calls across nine files to `try_send_announce`, so a
failed announce build is reported with the role that asked for it:
reticulumd's `announce_worker.rs`, `bridge_announce.rs`,
`bridge_service_identity.rs`, `bootstrap_parts/module_core.rs` and
`bootstrap_parts/configure_startup_rpc_token_auth.rs` warn, rns-tools'
`rncp_parts/network.rs` and `rngit_parts/network.rs` print under the
silent flag, `rnsh_parts/network.rs` warns and
`independent_interop_node/node.rs` returns the error from its announce
RPC; `send_announce` itself is unchanged. The thirteenth has the
independent interop node's `links` snapshot
(`independent_interop_node/events.rs`) merge each event into the
first-seen entry: identity fields stay, `state` moves, a `states` history
keeps the last 16 event names, and an `is_path_response` field is emitted
as null because the transport's `PathEntry` does not record the announce
context that created the path. The fourteenth is a test-only
Python-in-the-loop cell: the Python endpoint
(`tests/support/python_channel_endpoint.py`) gains `--allow-identified`,
which registers the request handler with `ALLOW_LIST` over a list filled
from the remote-identified callback, and
`python_channel_interop_parts/rust_identify_python_allow_list.rs` sends a
request before identifying, sees Python stay silent, identifies and gets
the reply on the same link. The fifteenth hoists four blocks token for
token into new part files under the module cap: the `Transport` struct
into `transport/mod_parts/transport.rs`, `gc_unicast_ifaces` into
`transport/handler_parts/unicast_gc.rs`, `stop_interface` into
`transport/core_parts/stop_interface.rs` and the collision-free hash
selection into `resource/sender_parts/collision_free_hash.rs`. The
sixteenth removes six `#[allow(dead_code)]` that suppressed nothing
(`request_path` in `transport/handler.rs`; `remove_listener` and
`shutdown_all` on both listener supervisors and
`restart_link_local_listener` on the peer-data one in
`iface/auto_runtime_parts/autoruntimeplan_sections/send_due_multicast_peer_announces_wi.rs`,
all still public) and documents `handle_inbound_for_test`
(`transport/core.rs`) as the test seam it is. The seventeenth keeps the
touched modules under the size cap: the link-scope tests move into
`resource/tests_link_scope.rs` (included from `resource/tests.rs`) and
the two rns-tools announce sites of the twelfth fold into fewer lines,
rngit's page and git calls becoming one loop, so the twelfth's 19 call
expressions are 18 sites from here on.
The eighteenth puts the `TcpClient` connect (`iface/tcp_client.rs`) in
a biased `select!` over the two cancel tokens, cancel arms ahead of the
timed connect, so `Transport::stop` on a client whose connect is in
flight against a black-holed endpoint returns inside the stop budget
instead of after the connect timeout. Pinned by the nineteenth's `iface/tcp_client/tests/connect_cancel.rs`
(which from the thirty-ninth on asserts the runtime status reads
`connecting` before the cancel lands) and
`tests_parts/tcp_connect_cancel.rs`. The nineteenth is test-only:
besides the connect-cancel pins it adds `resource/tests_confirm_advertised.rs`
(`confirm_advertised` keeps the serve-time timestamps once a part was
served and clamps the awaiting-proof retry budget), the no-event check on
the rejecting side in `tests_parts/two_transport_loopback_resources_reject.rs`
(helper in `tests_parts/two_transport_loopback_resources.rs`), the 64 MiB
`data_size` refusal in `resource/tests_advert_limits.rs`, and the
plus-prefixed hex pair refusals in `hash.rs` and `identity/tests.rs`. The
twentieth is test-only: the publish contract gains
`fork_publish_contract_parts/lint_discipline_probe11.rs`, the
free-function `join`/`join3`/`join_all` twin of the macro lock sweep, and
the three auto-interface tests in
`iface/auto_runtime_parts/tests_sections/peer_route_table_probe.rs` and
`auto_peer_route_origination.rs` that left a peer data tx loop running
now shut it down and join it under a one second timeout. The
twenty-first is test-only and consolidates weaker twins: the
`remove_interface` and `stop_interface` slot tests share one body in
`tests_parts/two_transport_shared_instance_probe4.rs` selected by
`SharedInstanceRemoval` and called from
`two_transport_shared_instance_probe2.rs`; the single-receipt test of
`two_transport_loopback_requests_resource_form_sizes_cancel.rs` goes,
its two-receipt probe twin being a strict superset; the prove-all interop
test in `python_channel_interop_parts/rust_to_python_request_receipt.rs`
goes in favour of the late-reply twin in `python_request_late_reply.rs`,
whose proof wait moves into `await_python_proof_of`; probe3 and probe4
share `shared_instance_attach_inside_a_stop`; `stall_transport_for` in
`two_transport_loopback_resources_retries.rs` is re-expressed on
`stall_transport_until_released` with a timed release and `stall_handler`
goes; and `rust_to_python_raw_resource_roundtri.rs` folds its two inline
sha2 report checks into `assert_python_response_report`. The
twenty-second is test-only: the four exact status-order fixtures in
`tests_parts/two_transport_loopback_requests_receipt_orders.rs` gate the
responder on `observe_statuses_releasing_at` (release once the subscriber
has read `Delivered` for the resource form, `Sent` for the packet form)
instead of a 300 ms `HANDLER_DELAY`, which
`two_transport_loopback_requests_receipt.rs` drops. The twenty-third is
test-only and dedups fixtures: `await_outbound_terminal` moves from
`two_transport_loopback_requests_resource_form_probe.rs` into
`two_transport_loopback_resources.rs` and replaces the inline matcher at
five sender-terminal sites (one in that fixture, one in
`two_transport_loopback_resources_directions.rs`, two in
`two_transport_loopback_resources_reject.rs` and one in
`two_transport_loopback_resources_outcome.rs`);
`loopback_link_pair_with_request_limit` takes an `Option<usize>` in the
directions fixture with `loopback_link_pair` as its wrapper, deleting the
reject copy; and `shared_instance_client_with_options` in
`two_transport_shared_instance.rs` serves
`two_transport_shared_instance_probe2.rs` and
`two_transport_shared_instance_reconnect.rs`. The twenty-fourth is
test-only: the six tests unrelated to
`tests_parts/held_udp_announce_preserves_peer_sou.rs` move, bodies
verbatim and with the advertisement helper include they use, into
`tests_parts/send_packet_outcome_and_resource_request_responses.rs`. The
twenty-fifth is test-only: rustfmt over the 37 include!'d fixtures under
`transport/tests_parts/` that failed `rustfmt --check` (the 38th was split
first); the diff is line
joins and splits plus five single-expression closure bodies losing their
braces, with the token stream otherwise identical. The twenty-sixth is a
style-only rustfmt pass over the hoisted
`resource/sender_parts/collision_free_hash.rs` (one type alias re-joined):
the hoisted part files are rustfmt-canonical and token-identical to the
bodies they replace, which is the sense in which the hoists are byte for
byte; a newly created include!'d file may be rustfmt-canonical where its
parent was not.
The twenty-seventh is test-only: it adopts
`tests_parts/resource_advert_reject_warn_cadence.rs` (65 over-cap
advertisements on one loopback link warn exactly twice, at `rejected=1`
and `rejected=64`, a second link starts its own count and no rejection
creates receiver state), has the shared `TestLogger` in
`tests_parts/two_transport_loopback_requests_isolation.rs` keep the
rejected-advertisement warns filtered by link id, and adds two manager
pins to `resource/tests_link_scope.rs` (a part arriving on another link is
not fed to the receiver advertised on the first; a split segment arriving
on another link naming the first link's original hash is dropped
unanswered). The twenty-eighth has `fail_inbound_segments` and
`take_inbound_segments` (`resource/manager_segments.rs`) and
`take_cancelled_incoming` (`resource/manager_cleanup.rs`) take the
receiver's link id and remove a split assembly only when it belongs to
that link, the pre-filter in `cancel_incoming_response` folding into that
gate and the callers in `resource/manager.rs` and
`resource/manager_polling.rs` passing the id; before, a receiver admitted
on one link could name any original hash, and failing or cancelling it
removed whatever assembly sat under that hash, another link's included,
and reported the failure under that link. The same commit counts an
advertisement the receiver constructor refuses (the 64 MiB data cap, a
malformed segmentation header, the parts bound) through
`record_rejected_advertisement` like the manager's
own guards, with `data_size` beside `transfer_size` in the warn
(`resource/manager.rs`, `resource/advertisement_limits.rs`); serves a
`ResourceRequest` or `ResourceProof` only when the sender belongs to the
link it arrived on (`resource/manager.rs`, `resource/manager_proof.rs`),
so a sibling link can neither draw parts nor conclude a transfer it does
not own; and pairs the READY cite in the `resolve_pending_request`
rustdoc (`link_sections/pending_requests.rs`) with the
`response_received` transition (`RNS/Link.py:1437-1443`) and the
`handle_response` entry (`:857-866`). Pinned by the teardown cases in
`resource/tests_link_scope.rs`, the new
`resource/tests_link_scope_outbound.rs` (another link's request earns no
parts and its proof concludes nothing; the same packets on the sender's
own link are served), the refused-advertisement count in
`resource/tests_advert_limits.rs` and, from the fortieth, the aliasing
receiver cases in `resource/tests_link_scope_probe.rs`. The twenty-ninth has the packet arm of
`link_sections/new.rs` spend a response record through the new
`take_response_limit_for_packet` (`link_sections/response_packet.rs`),
which hands back the Resource the record was receiving whether it admits
or refuses the packet, so a response record no receipt owns is cancelled
by the packet that answers it as a receipt's is under the third; the
Resource-arrival gate keeps admitting without a cancel, since the arrival
it admits is that Resource itself, and the README register row says the
rule covers both record kinds. Pinned by
`link_sections/response_record_tests.rs` and the two pins in
`tests_parts/two_transport_loopback_requests_resource_form_sizes_probe12.rs`,
which flip from no cancel to one (the thirty-ninth has the real-resource
pin wait for the overtaken transfer's cancel event). The thirtieth has
`ReticulumPacketDiskCache::save_packet_hashlist`
(`transport/packet_disk_cache.rs`) write `packet_hashlist.raw.tmp-<pid>-<n>`
from a process-wide counter, where the debounced persistence worker and
the shutdown flush wrote one `packet_hashlist.raw.tmp` and whichever
renamed second found its source gone and failed with `NotFound`; a failed
save removes its own temporary, `load_packet_hashlist` sweeps the
`packet_hashlist.raw.tmp-*` orphans a crash left, and the Windows
pre-remove goes since rename replaces the target there too. Pinned by
`tests_parts/packet_hashlist_flush.rs` (two saves under `tokio::join!`, a
stranger's `packet_hashlist.raw.tmp` left with its bytes untouched, the
error-path removal and the load sweep) and, from the fortieth, the
first-boot sweep shapes in `tests_parts/packet_hashlist_flush_probe.rs`.
The thirty-first is rustdoc and a
test: `Transport::send_prepared_packet_broadcast_with_trace`
(`transport/core.rs`) now says nothing sent through it is recorded,
whatever the destination type, where the eighth singled out link packets,
and names its caller as the one matching proofs by the hash in the trace;
`tests_parts/prepared_broadcast_link_contract.rs` gains a
`DestinationType::Single` twin built the way the opportunistic sender
builds its packet. The thirty-second has the independent interop node's
`links` snapshot report `is_path_response` from the announce most
recently seen for the link's destination at the moment the link's first
event creates its entry: `SharedState` (`independent_interop_node/model.rs`)
gains `announce_path_response`, the announce collector in
`independent_interop_node/events.rs` writes each `AnnounceEvent`'s flag
under a short guard and the link collector reads it before taking the
links lock; the field is null only when no announce for the destination
had been seen, where the thirteenth emitted null for every link on the claim
that the transport did not expose the flag. Pinned from the fortieth by
the announce-flag test in `independent_interop_node/events.rs`. The thirty-third is test and
comment only: `python_channel_interop_parts/rust_identify_python_allow_list.rs`
cites `RNS/Link.py:820-822` and `:853-855` where it pointed one line
early at both; the header of `tests_parts/request_dispatch_closed_link.rs`
says the pre-gate response was encrypted under the all-zero session key
`finalize_local_close` had left and sent anyway, where it said the build
failed at encryption; and `send_resource_retry` (`transport/jobs.rs`)
carries one comment saying `queued_ifaces` counts paced announces and
stays zero for a Direct retry. The thirty-fourth is test-only:
`assert_transfer_completes` moves from
`tests_parts/two_transport_loopback_resources_directions.rs` into
`tests_parts/two_transport_loopback_resources.rs` and takes an
`Option<u32>` segment count (`None` for a single-segment transfer, which
emits no `SegmentComplete`), `assert_small_transfer_completes` goes, its
callers in `two_transport_loopback_resources_retries.rs` and
`two_transport_loopback_resources_gone_link.rs` pass `None` and call
`assert_no_further_complete` themselves as the directions tests already
did, and the two inline sender-terminal match blocks in those two fixtures become
`await_outbound_terminal` calls. The thirty-fifth is test-only: the
publish contract gains `fork_publish_contract_parts/lint_discipline_probe12.rs`
(included from `fork_publish_contract.rs`), which walks the tracked
sources under `crates/apps/` and fails on any production call of the bare
`send_announce`, the test helper `tests/support/python_channel_events.rs`
being the one sanctioned call. The thirty-sixth has reticulumd's
`spawn_destination_announce_scheduler`
(`bootstrap_parts/configure_startup_rpc_token_auth.rs`) take the role its
two callers in `bootstrap_parts/module_core.rs` pass, so an undelivered
scheduled announce warns as `propagation` or `control` like the sibling
warns of the twelfth. The thirty-seventh is a style-only rustfmt pass over
the new `resource/tests_link_scope_outbound.rs` fixture (one call
re-wrapped). The thirty-eighth has `send_response_resource`
(`transport/request_dispatch.rs`) re-check `can_exchange_data` at the top
of its second link guard, the one taken after the MTU lookup released the
first, and return `ConnectionError` with the fifth's debug line when a
close landed in between, where it encrypted the advertisement under the
key `finalize_local_close` had zeroed; the window sits between two lock
acquisitions in one async fn and has no deterministic pin, the fifth's
loopback cases covering the common path. The thirty-ninth is test and
doc only: both tests in `iface/tcp_client/tests/connect_cancel.rs`
deny `clippy::await_holding_invalid_type` and assert the runtime status
reads `connecting` before the cancel, so they prove an in-flight connect
was interrupted; the shared `TestLogger` in
`tests_parts/two_transport_loopback_requests_isolation.rs` records the
`is gone` arm beside `closed before transmit`, since a maintenance tick
can sweep the closed link before the handler of
`tests_parts/request_dispatch_closed_link.rs` answers; the header of
`tests_parts/two_transport_loopback_requests_resource_form_sizes_probe12.rs`
states the cancel contract of the twenty-ninth and its real-resource test
waits for the overtaken transfer's `InboundFailed` cancel event and then
drains `resource_events()` for a `Complete` under the id, where a 500 ms
negative wait had passed on the pre-fix code as well; and the
`RequestError::Receive` rustdoc (`destination/request/receipt.rs`) and the
README register row cite the response arm, `request_timed_out`
(`RNS/Link.py:914-918`) failing only a receipt still `DELIVERED` (`:1398`)
and leaving a `RECEIVING` one (`:1420`), where the eleventh cited the
request-Resource arm. The fortieth is test-only but for one arm: it adopts
`resource/tests_link_scope_probe.rs` (a receiver on one link aliasing
another link's split assembly fails through the retry sweep and through
the local response cancel while the assembly it named completes),
`tests_parts/packet_hashlist_flush_probe.rs` (an orphan beside no saved
list; a storage directory that does not exist yet) and the announce-flag
test in `independent_interop_node/events.rs`; the one arm is
`remove_orphaned_hashlist_temporaries` (`transport/packet_disk_cache.rs`)
treating a `NotFound` from `remove_file` as success, since another process
sharing the storage may have swept the orphan first, other errors
failing the load until the forty-third. The forty-first is docs and a test pin: the ledger rows
this patch touched carry its phrase, the publish contract's pin on the
README row (`fork_publish_contract_parts/lint_discipline_probe10.rs`)
follows, and the README's `RejectReason` sentence and the in-limit packet
register row (now citing `handle_response`, `RNS/Link.py:857-866`) are
reworded. The forty-second is test-only: the announce-flag test in
`independent_interop_node/events.rs` carries the fn-level guard deny its
siblings carry, and the probe12 cancel test matches the `cancelled` reason
exactly. The forty-third is the one behaviour change of the close-out:
`remove_orphaned_hashlist_temporaries` (`transport/packet_disk_cache.rs`)
warns, with the path, about an orphan `remove_file` cannot remove and
carries on, where it failed the whole load and hid the valid list beside
the orphan; the file name is `HASHLIST_FILE`, and
`Transport::restore_packet_hashlist` (`transport/runtime_management.rs`)
carries the fn-level `await_holding_invalid_type` deny its save twin has.
Pinned by `tests_parts/packet_hashlist_flush_probe2.rs` (a directory
carrying the temporary prefix beside a saved list: the load warns once and
returns the list; it loads without a further warning once the entry is
gone), through a packet-disk-cache warn store on the shared `TestLogger`
in `tests_parts/two_transport_loopback_requests_isolation.rs`. The
forty-fourth is test-only but for log lines: it adopts
`tests_parts/request_dispatch_closed_link_probe.rs` (a close landing
inside the MTU lookup of `send_response_resource`, forced by holding the
interface manager the lookup needs, is refused with `ConnectionError`,
recorded once and publishes no resource event; the same stall on a live
link sends); `send_response_resource` (`transport/request_dispatch.rs`)
logs the swept-link arm as `is gone` beside the two `closed before
transmit` gates, the second tagged `(after MTU lookup)`, so every drop
lands in the test store; and the three connect-cancel tests
(`iface/tcp_client/tests/connect_cancel.rs`,
`tests_parts/tcp_connect_cancel.rs`) assert the `connecting` precondition
with a message saying a fast failure against TEST-NET-1 would not exercise
the cancel arm. The forty-fifth is hygiene: the split-assembly failure
warn (`resource/manager_segments.rs`) names the link; the response-limit
locals in `link_sections/new.rs` and `link_sections/response_packet.rs`
are `receiving_record_hashes`; the four `#[allow(dead_code)]` on live
interval and keep-alive constants in `transport/mod.rs` go;
`handle_inbound_for_test` (`transport/core.rs`) is documented as public
API; probe11 says the futures combinators poll in declaration order and
classifies a definition by `fn ` ahead of the match; and probe12 drops the
sanctioned-path clause the test-path skip already covers. The forty-sixth
is the run-closing hygiene pass over the whole batch, test-only: it
removes `iface/kiss_parts/shared_receiver_lock_span_probe_tests.rs` (and
its mount in `iface/kiss.rs`), whose queued-locker scenario
`shared_receiver_lease_probe_tests.rs` reproduces (spec 1 the pass and
the handoff, spec 2 the queued wait); removes the
slot-only `host = "localhost"` attach test from
`shared_instance_attach_tests.rs`, whose accept-oracle sibling subsumes it;
drops the named compile-fail step from the `contracts` job of both
workflows, the crate test-targets step already running that harness
(`fork_publish_contract.rs` now asks for four steps); and rewords three
test-file comments (`two_transport_shared_instance_probe16.rs`,
`weave_management_handle_tests.rs`, `shared_receiver_lease_probe_tests.rs`)
to state the contract rather than the change history. The forty-seventh
answers the review of the forty-sixth, test-only: spec 1 of
`shared_receiver_lease_probe_tests.rs` says what it discriminates beside
the idle pin, the probe16 negative assert states its contract, the weave
handle header paraphrases the CHANGELOG without quote marks, and the
CHANGELOG files the deleted fixture and CI step under Removed.

Fork commits `9865dbdd` and `eb45dc62`: Python-in-the-loop identify
allow-list interop. The fourteenth and thirty-third carried-hygiene commits
above: a Rust client identifies against a Python request handler whose
`allowed_list` names it
(`crates/apps/reticulumd/tests/python_channel_interop_parts/rust_identify_python_allow_list.rs`
included from `crates/apps/reticulumd/tests/python_channel_interop.rs`,
the `--allow-identified` flag of
`crates/apps/reticulumd/tests/support/python_channel_endpoint.py`), the
release section's Python-in-the-loop proof rows.

Fork commits `c281063e`, `a6ad4884`, `1a39183c`, `e14ead8d`, `44c19d48`,
`5b9f69a8`, `704cd444`, `4ebfcc62`, `4e40639e`, `129c96ed`, `6f5cb046`,
`95298884`, `7b168319`, `00c419a0`, `43e30bdc` and `79c27d82`:
release 0.16.0. The first retargets the promotion-sensitive pins to the
literal 0.16.0 label, since a released section is frozen:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
expects the full-hash and bullet-cite contracts to cover `0.16.0` and
`0.15.1`,
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe9.rs`
and
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe10.rs`
read the `0.16.0` ledger and changelog sections (probe10 expects the
README row to carry `release 0.16.0`),
`crates/libs/rns-transport/tests/breaking_changes_compile_fail.rs` names
its migrated consumer and rejected shapes after 0.16.0, and the header of
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe16.rs`
stops attributing the biased-loop wording to the README. The second bumps
the crate version to 0.16.0 at every manifest, consumer-snippet and
contract-test site (`Cargo.toml`, `crates/libs/rns-transport/Cargo.toml`,
`crates/apps/reticulumd/Cargo.toml`, `crates/apps/rns-tools/Cargo.toml`,
the snippet in `crates/libs/rns-transport/README.md` and
`docs/getting-started.md`, the two pins in
`crates/apps/reticulumd/tests/fork_publish_contract.rs`) and regenerates
`Cargo.lock` and `crates/libs/rns-transport/fuzz/Cargo.lock`. The third
promotes `## Unreleased` to `## 0.16.0 - 2026-10-25` in the crate
`CHANGELOG.md` with a version bullet at the head of `### Changed`, the
`### Breaking` subsection first, and the compile-fail cross-reference
renamed with its test. The fourth adds the 0.16.0 paragraph to the
`## Patch list` of `crates/libs/rns-transport/README.md`, folding it into
the intro sentence and leaving the 0.15.1 block as a standalone paragraph
with its bullets unchanged. The fifth tightens the register: the README
0.16.0 block drops the reconnect-consumer clause (that consumer is
unchanged since 0.15.1) and describes the host pick as loopback-first in
the family `prefer_ipv6` selects, the CHANGELOG version bullet attributes
the four semver findings to the two removals,
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs` pins the
patch-list order, the 0.16.0 block's items and the surviving 0.15.1
sentences, and
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe10.rs`
pins the forty-sixth narrative's spec split. The ledger promotion itself
names the Python-in-the-loop identify allow-list interop patch above. The
sixth splits the probe9 census pin in
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe9.rs`:
every ledger census sentence must be arithmetically consistent, and the
live production count is compared only against an Unreleased section that
states one, so a later marker retirement never asks for an edit to a
released section; and the README register pin in
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs` names the
reticulumd-migration bullet by its own words. The seventh adds
`crates/apps/reticulumd/tests/fork_publish_contract_parts/release_frozen_sections_probe.rs`,
included from `crates/apps/reticulumd/tests/fork_publish_contract.rs`:
every `## <version>` section of the crate CHANGELOG and of this ledger that
existed at the newest fork tag reachable from HEAD must still read byte for
byte as it did there, in order and contiguous, and the README patch-list
block of that release keeps its bullets; the README register pin in
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs` also asks for
the `prefer_ipv6` host-pick wording and refuses the superseded
reconnect-consumer clause, and the header of
`crates/libs/rns-transport/tests/breaking_changes_compile_fail.rs` names
its per-release constant pairs. The eighth rewords the probe9
parentheticals of the 0.16.0 sections to the split census pin, names the
root test file in the Python-in-the-loop patch header, and has the 0.15.0
register of `crates/libs/rns-transport/README.md` name 0.16.0 as the
release that records the Codex workflow removal. The ninth pins the
eighth's wording:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe10.rs`
reads the probe9 parenthetical of both 0.16.0 sections and refuses the
superseded census phrases,
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs` asks the Codex
bullet to name 0.16.0 and refuses the by-position wording, and the
lane-free-header scan in
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe9.rs`
covers every probe file under `fork_publish_contract_parts/`. The tenth
pins the ledger citations of the frozen-sections probe:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lint_discipline_probe10.rs`
asks the CHANGELOG 0.16.0 section to name
`release_frozen_sections_probe.rs` and state its byte-for-byte and
README-bullets clauses after it, and asks this ledger's 0.16.0 section for
the probe's table row and the narrative sentence that names its include
site; alongside, the split-census rustdoc no longer claims a tree-wide
search for the superseded phrases finds only the ledgers (probe9's own
live-compare message matches too), two no-op fallbacks after a split (one
in `lint_discipline_probe10.rs`, one in `release_frozen_sections_probe.rs`)
become find-based slices, and the probe9 header says census sentence as
both ledgers do. The eleventh adds
`crates/apps/reticulumd/tests/fork_publish_contract_parts/release_frozen_sections_probe2.rs`,
included from `crates/apps/reticulumd/tests/fork_publish_contract.rs`:
synthetic ledgers state what the two slicers behind the frozen-sections
pins do at the boundaries the rule names (an `## Unreleased` heading is
not a release, a non-release heading below the releases closes the last
one, the last release runs to the end of the file, and a README block
stops at the next `What <version> carries` marker or `## ` heading), and
the newest release section of each ledger is the crate manifest version
with no Unreleased stub above it;
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs` reads the
`### Removed` subsection of the CHANGELOG 0.16.0 section for the one
bullet that records the Codex review workflow the README 0.15.0 register
points at; `lint_discipline_probe10.rs` refuses the pre-split census
wording the forty-sixth guard-discipline narrative carried, and that
narrative now says where the live compare went; and the header of
`release_frozen_sections_probe.rs` says the ledger script refuses on the
no-tag precondition the probe skips on. The twelfth makes the pinned-Python
shared-instance smoke, `tools/scripts/local-interface-python-shared-smoke.sh`,
start one `reticulumd` per Python shared instance. The smoke used to start
one daemon carrying two `LocalClientInterface` entries under
`--strict-interface-startup`; since the shared-instance hardening patch the
daemon attaches exactly one shared instance per process
(`bootstrap_interface_startup_parts::shared_instance_attach` records the
second entry as a startup failure), so strict startup exited the daemon
before the smoke's attach poll could see it. Each daemon now has its own
attach entry, RPC TCP address (the three loopback ports are picked in one
pass, replacing the `RPC_ADDR` environment override nothing set), RPC unix
socket in a short temp directory (the daemon binds it through a staging
path beside it, and a path over `sun_path` fails to bind; the smoke now
fails on that bind message in either daemon log), database directory (the
daemon keeps its packet hashlist, path table and service identities beside
the database), log, config and `rnstatus-rs` snapshots, both under
`--strict-interface-startup`; the teardown-and-restart checks SIGINT only
the matching daemon; and the report groups the per-daemon RPC address,
paths and `rnstatus-rs` output under a `daemons` key (adding `rpc_unix`
and `db_path`) and says one shared instance per `reticulumd` process,
mirroring Python's one-shared-instance-per-process rule, while every other
top-level key, the evidence scope and the interface rows are unchanged.
`crates/apps/reticulumd/tests/local_interface_smoke_contract.rs` pins the
two-daemon shape (the launch and snapshot helper calls, the cleanup loop
over both daemon PIDs, the per-daemon SIGINT and wait, the traffic gate,
the boundary phrase, the `daemons` key with `rust_config_path` and
`reticulumd_log` written once each inside its helper, and the bind check
together with the daemon panic message it greps for), and
`docs/runbooks/reticulumd-local-interface.md` and
`docs/status/reticulum-parity-matrix.md` describe it. The thirteenth
restructures two Python-in-the-loop lxmf-cli tests around behaviour the
library already had; no library behaviour changed.
`python_shared_instance_two_peer_relay_recovers_after_daemon_restart_e2e`
moves out of
`crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_daemon.rs`
into
`crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_two_peer_relay.rs`,
included from `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay.rs`.
It used one `reticulumd` carrying two `LocalClientInterface` attach
entries; the daemon attaches exactly one shared instance per process and
records the second entry as a startup failure, so the second Python peer
was never reachable. The test now runs one transport-enabled relay per
Python shared instance, bridged over a Rust TCP uplink, replaces both
relays while the Python endpoints and the queued message stay alive, lets
only the Python peers announce (a relay's own `announce_now` puts two
announces on the uplink at once and trips the peer relay's announce
ingress control), and opens the retry observation window as soon as the
replacement relay A is attached, since the LXMRouter retry can fire within
seconds of the drop.
`python_lxmf_router_delivery_cache_survives_process_restart_e2e`
(`crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/python_router_restart.rs`)
announced from the restarted Python shared instance while the Rust
client's redial was still inside its 8 s reconnect wait, so the announce
never reached the Rust side. The Python endpoint helper
`crates/apps/lxmf-cli/tests/support/python_lxmf_endpoint.py` now reports
`local_client_count` (the length of
`RNS.Transport.local_client_interfaces`) in its status reply,
`wait_for_python_local_client_count` in
`crates/apps/lxmf-cli/tests/support/python_lxmd_remote_relay_parts/status_hash.rs`
polls it, and the test waits for the re-attached Rust local client before
the single post-restart announce; the Python RNS config also reserves a
dedicated `instance_control_port` instead of sharing the default.
`crates/apps/reticulumd/tests/fork_publish_contract.rs` extends the
release-notes cite roots with `crates/apps/lxmf-cli/tests` so the bullet
for this change resolves (`crates/apps/reticulumd/tests/fork_publish_contract_parts/ledger_contract.rs`
only rewords its assertion to name the new root), and
`docs/goals/reticulum-reference-parity-605/evidence/609-transport-local-shared.md`
and `docs/status/reticulum-parity-matrix.md` describe the two-relay shape
and the re-attach wait. The fourteenth gives the last two Python
shared-instance owners in the same test target a reserved
`instance_control_port`:
`crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/ifac_shared_instance.rs`
and the application-and-restart test in
`crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_daemon.rs`
bound Reticulum's default control port, so a user `rnsd` on the same
host made the owner exit at startup with the address in use and both
tests failed before any traffic flowed. With no caller left for the
no-port variant, the shared-instance config writer in
`crates/apps/lxmf-cli/tests/support/python_lxmd_remote_relay_parts/module_prelude.rs`
keeps only the form that takes the control port.
The fifteenth adopts the two spec pins for the thirteenth and fourteenth:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmf_cli_cite_root_probe.rs`
(included from `crates/apps/reticulumd/tests/fork_publish_contract.rs`)
pins that the lxmf-cli test tree is a cite root, that the 0.16.0 bullet's
cites resolve, that the two-peer relay test lives only in its part and
the CI workflow still names it, that the router-restart test waits on the
live count before its announce, and that the ledger carries both commits
and the config writer no port-less form;
`crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_local_client_count_probe.rs`
(included from `crates/apps/lxmf-cli/tests/python_lxmd_remote_relay.rs`)
pins the Python `local_client_count` observable across attach and exit and
the helper's bounded failure shape. It also fixes the wording around the
two-peer relay test: the announce-ingress comment in
`crates/apps/lxmf-cli/tests/python_lxmd_remote_relay_parts/shared_instance_two_peer_relay.rs`
cites the Python constants, the retry-window comment says why the window
opens before relay B returns, the post-restart path labels and the retry
error text name what was observed, `wait_for_python_local_client_count` in
`crates/apps/lxmf-cli/tests/support/python_lxmd_remote_relay_parts/status_hash.rs`
gains a rustdoc sentence, and the cite-root rustdoc in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` names the lxmf-cli
tests. `docs/status/current-roadmap.md`, `docs/status/rns-1.5.4-delta.md`
and `docs/status/reticulum-parity-matrix.md` now describe both relays being
replaced, and
`docs/goals/reticulum-reference-parity-605/evidence/609-transport-local-shared.md`
re-records the two-peer and router-restart runs at `1ac076b3`.
The sixteenth adopts the spec pin for the fifteenth:
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmf_cli_cite_root_probe2.rs`
(included from `crates/apps/reticulumd/tests/fork_publish_contract.rs`)
pins that the 0.16.0 bullet cites `status_hash.rs`, `module_prelude.rs`
and both probe files inside its `Pinned by` clause, that the legend and
header carry the three test commits, that the table has a row for each
probe and the fifteenth narrative names both, that each probe part is
included once from its root and defines its tests, and that the
parity-matrix row and the evidence section for the two-relay shape cite
files that exist. It adds one test to
`crates/apps/reticulumd/tests/fork_publish_contract_parts/lxmf_cli_cite_root_probe.rs`
that pins the two-peer relay part itself: no quoted `announce_now` RPC
name, relay A re-attached and the retry window marked before relay B is
respawned, the `attempts < 2`, `matching != 1` and `transmitted_packets`
checks still present, and each relay config attaching exactly one shared
instance with the uplink on relay B. The rustdoc of
`wait_for_python_local_client_count` in
`crates/apps/lxmf-cli/tests/support/python_lxmd_remote_relay_parts/status_hash.rs`
states its 60 s bound; `docs/status/rns-1.5.4-delta.md` says the queued
message's first packet is dropped before the relays are replaced and names
the upstream-restart test it refers to; `docs/status/reticulum-parity-matrix.md`
records the re-attach wait and the Rust test base of the router-restart
row; `docs/status/current-roadmap.md` only re-wraps a paragraph.

## 0.15.1 (upstream 0.14.0)

Every file changed since the `0.15.0` release and the patch each change
belongs to. Patch ids: F4 is shared-instance client packaging, F5 is
shared-instance client parity. The
`shared-instance client packaging` patch is fork commits `2a027a9d`,
`b306b2a1`, `17b41d6a`, `ff8a8e8a`, `ff67110d`, `e4494576`, `21e4dacc`,
`a6036013`, `8a1c2d16`, `9247525e`, `afa72a00`, `c05832b9`, `013d0dd2`,
`b7df209e`, `6baf2e34`, `2e62274d`, `eba27ade`, `a4fdb0bb`, `952d6ca9`,
`18e2ccb5`, `52be26ad`, `428a699a`, `4b67a5e9`, `5319bcde` and `114cd382`;
the `shared-instance client parity` patch is fork commits `5af0c425`,
`c8a296f3`, `60656cdb`, `54035599`, `9dfc446e`, `8e20e0d4`, `4f41b2f2`,
`c972552f`, `867264ef`, `cce0a328`, `0f581ef3`, `41064bcb`, `6089ea85`,
`a9ce646f`, `98f4073f`, `2b44522c`, `8a33660f`, `f3613fba`, `fbfa0589`,
`1bb9b2cc`, `47cf9313`, `05337466`, `3239bf09`, `ef3827a6`, `f38a8b81`,
`abf09730`, `7eeaafb0`, `e790cb55` and `6ca33e3f`; the
`proof cap stall on signal`
patch carries no other id and is fork commit `cccc40e4`; the
`Python-in-the-loop shared-instance interop` patch carries no other id and
is fork commit `eceeb9ad`; the `release 0.15.1` patch carries no other id
and is fork commits `e529730c`, `84d90f75`, `9b2e20a6`, `0df584b1`,
`b4a941d8`, `59b66d8e`, `257c180d`, `8559e395`, `6fed34de`, `dffe6f9b`,
`134140fb`, `df914502`, `692d9327`, `e5e3bc88`, `d632c5e9`, `4fd3a8dc`,
`4994a8f1`, `cfb0f62f`, `220a4794` and `fd10554b`.

| File | Patch |
| --- | --- |
| `.github/workflows/ci-full.yml` | release 0.15.1 |
| `Cargo.lock` | release 0.15.1 |
| `Cargo.toml` | release 0.15.1 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.15.1 |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | shared-instance client packaging, release 0.15.1 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | shared-instance client packaging, shared-instance client parity, release 0.15.1 |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | Python-in-the-loop shared-instance interop, release 0.15.1 |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_client_emit.rs` | release 0.15.1 |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs` | Python-in-the-loop shared-instance interop, release 0.15.1 |
| `crates/apps/reticulumd/tests/support/python_channel_process.rs` | Python-in-the-loop shared-instance interop, release 0.15.1 |
| `crates/apps/reticulumd/tests/support/python_shared_instance_client.py` | Python-in-the-loop shared-instance interop, release 0.15.1 |
| `crates/apps/rns-tools/Cargo.toml` | release 0.15.1 |
| `crates/libs/rns-transport/CHANGELOG.md` | shared-instance client packaging, shared-instance client parity, release 0.15.1 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.15.1 |
| `crates/libs/rns-transport/README.md` | shared-instance client packaging, shared-instance client parity, release 0.15.1 |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | release 0.15.1 |
| `crates/libs/rns-transport/src/destination_parts/destination.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/iface/local.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/iface/tcp_client.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/resource/outcome.rs` | release 0.15.1 |
| `crates/libs/rns-transport/src/transport/announce_table.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/core.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/handler.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/handler_parts/path_request.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/inbound_processing.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/inbound_processing_tests.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/lifecycle.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/link_table.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/links_parts/transport.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance.rs` | shared-instance client packaging, shared-instance client parity, release 0.15.1 |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_announce.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance_reconnect.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/mod.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/packet_cache.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/path_table.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/path_table_codec.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/request_dispatch.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/shared_instance.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests.rs` | shared-instance client packaging, shared-instance client parity, release 0.15.1 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_link_packet_proven_probe2.rs` | proof cap stall on signal, shared-instance client packaging |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_isolation.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_endpoint_warn.rs` | release 0.15.1 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_flush.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_parity.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe.rs` | shared-instance client packaging |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe2.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe3.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe4.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe5.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe6.rs` | shared-instance client packaging, shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe7.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe8.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe9.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe10.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe11.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe12.rs` | release 0.15.1 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe13.rs` | release 0.15.1 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe14.rs` | release 0.15.1 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_reconnect.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_stop.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_tasks.rs` | shared-instance client parity |
| `crates/libs/rns-transport/src/transport/tunnels.rs` | shared-instance client parity |
| `crates/libs/rns-transport/tests/shared_instance_api.rs` | release 0.15.1 |
| `docs/fork/PATCHSET.md` | shared-instance client packaging, shared-instance client parity, release 0.15.1 |
| `docs/getting-started.md` | release 0.15.1 |
| `tools/scripts/check-publish-tag-version.sh` | release 0.15.1 |

Fork commits `2a027a9d`, `b306b2a1`, `17b41d6a`, `ff8a8e8a`, `ff67110d`,
`e4494576`, `21e4dacc`, `a6036013`, `8a1c2d16`, `9247525e`, `afa72a00`,
`c05832b9`, `013d0dd2`, `b7df209e`, `6baf2e34`, `2e62274d`, `eba27ade`,
`a4fdb0bb`, `952d6ca9`, `18e2ccb5`, `52be26ad`, `428a699a`, `4b67a5e9`,
`5319bcde` and `114cd382`: F4, shared-instance client packaging. The first
lands `SharedInstanceEndpoint`
and `SharedInstanceOptions`, the four `Transport` methods
`attach_shared_instance`, `detach_shared_instance`,
`shared_instance` and `connected_to_shared_instance`, the `Transport::stop`
teardown of an attached shared instance, and moves
`local_hops_delta_for_packet` from `transport/mod.rs` to
`transport/handler.rs` to stay under the module-size cap; the second lands
the two-transport fixture; the third lands the README section, the release
notes and the contract-test registrations. The fourth gates the
`SharedInstanceEndpoint::Unix` variant, its `LocalUnixEndpoint` import and
its attach arm behind `cfg(unix)`, clears the shared-instance posture in
`Transport::stop` under the existing 5 s budget instead of an unbounded
handler lock, makes detach take the slot and clear the connected flag in
one handler-guarded critical section, warns when the tunnel cannot be
synthesized at attach, and corrects the Python cites in the rustdoc. The
fifth adopts the probe fixture (option default and builder, detach on
a never-attached transport, concurrent attaches admit one, attach before
the server listens connects once it does, detach silences the relay and
re-attach restores one-hop paths) and pins the shared instance's tunnel
table and the unix client's connect within the configured reconnect wait.
The sixth qualifies the README and release notes for unix targets, the
fixed TCP retry, the posture cites, the bool detach and the forced-off
flags and tunnel synthesis Python does not share, and pins the README
section as fence-free prose. The seventh corrects the probe fixture's
header and its late-server detach message. The eighth makes
`attach_shared_instance` set the connected posture under the handler lock
only while the slot still holds the new interface, so a detach or stop
running between the slot write and the posture write cannot leave the
posture set with the slot empty, and moves the posture clearing in
`Transport::stop` after the management-task join so a handler the task
still holds no longer eats the stop budget ahead of it. The ninth adopts
the second probe fixture (unix flavour end to end, TCP client keeps its
fixed retry under a short reconnect wait, stop with a wedged handler still
forgets the slot within budget, `stop_interface` leaves the slot held
until detach) and adds a probe that joins an attach with a detach on a
held slot five times and asserts only that the slot and the posture agree
afterwards. The tenth extends the release-notes cite check to the
`## Unreleased` section through two shared helpers, names the
`Tcp(SocketAddr)` endpoint and the slot-release rule in the README, and
rewords the release notes for the reconnect wait, the new pins and the
posture ordering. The eleventh makes the stop-budget warning name the
interface it left behind and fire only when a slot was actually held,
carries the endpoint kind in the attach debug line so a TCP trace does not
read as if the reconnect wait were in force, and documents on
`attach_shared_instance` and `stop` that reticulumd also re-synthesizes
the tunnel on reconnect and that an interface spawned after stop's sweep
but before it takes the slot stays registered until a second stop. The
twelfth adopts the third probe fixture (a detach queued on the handler
before the attach's posture write wins the slot and the posture stays off,
a stop racing an attach keeps the slot and the posture consistent,
attach/detach cycles leave no interface behind), gates the two probe2
helpers only the unix test calls behind `cfg(unix)`, guards the plain
empty-detach await with the stop timeout, and rewords the first probe's
race test as a refused attach racing a detach, since the slot is held
when its join starts. The thirteenth rewords the detach sentence in the
release notes, pins the third fixture there and records the gated warning
and the stop-vs-attach window. The fourteenth adopts the fourth fixture
(`remove_interface` leaves the slot held until detach, a second stop
detaches an interface spawned inside the first stop's window), bounds
every joined attach, detach or stop await in the earlier fixtures with the
stop timeout, makes their stall releases consistent, notes on the stall
helper's rustdoc that the shared-instance fixtures hold the handler with
it, and reuses the `LocalUnixEndpoint` import in the second fixture. The
fifteenth rewords the `stop` rustdoc so the repeated-stop sentence names
its exception, quiets the missing-interface warning at attach to a debug
line naming the racing detach or stop, labels the reconnect wait as in
force only for unix endpoints and says so when a detach finds a stale slot.
The sixteenth keeps the TCP attach line reading the configured reconnect
wait, which the TCP client ignores, so the options stay used when the
unix arm is compiled out. The seventeenth holds the `## Unreleased` ledger
section to the release-section contracts (files exist, rows name a legend
patch, legend hashes head a patch), requires an undated heading and a pin
clause per bullet in the Unreleased release notes, pins the
request-layer walker floor at its measured count and renames the README
fence test. The eighteenth cites
the fourth fixture, the two contract tests and the proof-cap stall in the
release notes. The nineteenth makes the Unreleased ledger checks fail on
a `## Unreleased` heading that lacks its `(upstream <base>)` suffix
instead of skipping. The twentieth writes the TCP attach line as
space-separated key=value like the unix arm, marking the reconnect wait
as ignored by the tcp client, names `stop_interface` among the racers in
the tunnel-miss debug line, starts the ledger header-hash walk at the
table so a legend sentence cannot vouch for its own hashes, and says on
the third and fourth fixtures' stop guards why they outlast the stop
timeout. The twenty-first extends the binary's one logger in
`two_transport_loopback_requests_isolation.rs` with a shared-instance
record store keyed by transport name and adopts the fifth fixture that
reads it (the attach never warns, the tcp line marks the reconnect wait
as ignored while the unix line reports it, a stale-slot detach and an
attach whose interface vanished between its sections log at debug). The
twenty-second admits the test-only fixture-hardening exception to the
release-notes listing rule, attributes the release notes and the ledger
section to the publish contract, and pins the fifth fixture and the
record store on the `Transport::stop` bullet. The twenty-third renames
that logger, its static and its install function for the two record
families they now serve. The twenty-fourth adopts the sixth fixture (the
attach line is space-separated key=value tokens and only the tcp arm
appends the ignored-wait parenthetical), scopes the never-warned oracle
and test logger rustdocs to the records they read, sharpens the publish
contract's cite message and the ledger header walk's missing-table
panic. The twenty-fifth pins the sixth fixture on the `Transport::stop`
bullet in the release notes. The file sites below describe the combined
result.
Upstream sites:
`crates/libs/rns-transport/src/transport/mod.rs` registers the
`shared_instance` module, re-exports its two types and gains the
`shared_instance` slot on `Transport`; `transport/core.rs` initialises
that slot; `transport/handler.rs` receives the moved
`local_hops_delta_for_packet`; `transport/lifecycle.rs` clears the slot
and the connected flag in `stop` after the management task has joined and
warns, naming the interface, only when a slot was held past the budget;
`links_parts/transport.rs` includes the new method section;
`transport/tests.rs` includes the seven fixtures;
`transport/tests_parts/two_transport_loopback_requests_isolation.rs`
keeps the shared-instance client's log records next to the link's drop
records;
`crates/apps/reticulumd/tests/fork_publish_contract.rs` scans the
`## Unreleased` release notes for file cites and checks the
`## Unreleased` ledger section. New files:
`src/transport/shared_instance.rs`,
`src/transport/links_parts/transport_sections/shared_instance.rs`,
`src/transport/tests_parts/two_transport_shared_instance.rs`,
`src/transport/tests_parts/two_transport_shared_instance_probe.rs`,
`src/transport/tests_parts/two_transport_shared_instance_probe2.rs`,
`src/transport/tests_parts/two_transport_shared_instance_probe3.rs`,
`src/transport/tests_parts/two_transport_shared_instance_probe4.rs`,
`src/transport/tests_parts/two_transport_shared_instance_probe5.rs` and
`src/transport/tests_parts/two_transport_shared_instance_probe6.rs`. The
crate `CHANGELOG.md` carries the release notes.

Fork commits `5af0c425`, `c8a296f3`, `60656cdb`, `54035599`, `9dfc446e`,
`8e20e0d4`, `4f41b2f2`, `c972552f`, `867264ef`, `cce0a328`, `0f581ef3`,
`41064bcb`, `6089ea85`, `a9ce646f`, `98f4073f`, `2b44522c`, `8a33660f`,
`f3613fba`, `fbfa0589`, `1bb9b2cc`, `47cf9313`, `05337466`, `3239bf09`,
`ef3827a6`, `f38a8b81`, `abf09730`, `7eeaafb0`, `e790cb55` and
`6ca33e3f`: F5,
shared-instance client parity.
The first gives `TcpClient` a configurable
reconnect wait, `with_reconnect_wait` and `reconnect_wait` with the default
kept at 5 s, used at both backoff sleeps of its spawn loop, and pins it
with a fast-retry twin of the reconnect-storm test. The second adds the
disconnect-event seam to both stream clients, `with_disconnect_events` on
`TcpClient` and `LocalUnixClient`: a sender, sibling of
`with_reconnect_events`, that fires once per established stream that ends
while the client is neither cancelled nor stopped, before the reconnect
loop runs again; connect failures and detach or stop fire nothing. The
third makes the TCP attach arm pass the configured reconnect wait to the
client, so the attach debug line reports the wait as in force for both
endpoints and the options rustdoc no longer calls it unix-only, and
updates the three log and retry pins (the tcp attach line ends at the wait;
a TCP client attached with a 50 ms wait reaches a late-bound shared
instance within 2 s). The fourth announces a destination registered on an
attached client as a path response 0.25 s later
(`RNS/Transport.py:2911-2916`), adds
`SingleInputDestination::announce_with_context` for the path-response
context (`RNS/Destination.py:308-315`) and
`Transport::announce_destinations_to_shared_instance`, which re-announces
every registered destination the same way, and adopts the parity fixture.
The fifth wires both clients' reconnect events into a per-attach consumer
task that re-synthesizes the tunnel at once and, `reconnect_wait` plus two
seconds later, announces every registered single destination as a path
response while the transport is still attached
(`RNS/Interfaces/LocalInterface.py:178-181`, `RNS/Transport.py:3705-3709`);
`Transport::synthesize_tunnel_on_interface` now delegates to a free
function that takes the handler and the iface_manager guards one after
the other, and the reconnect fixture restarts the shared instance on the
same port. The sixth serves the disconnect events in the same consumer: a
dropped stream, while the transport is connected and the interface is
still flagged as the shared instance, closes every in and out link with
the reason of its own side, drops their resource state and empties the
path, announce, link and tunnel tables plus the held announces
(`RNS/Transport.py:3690-3702`, `RNS/Interfaces/LocalInterface.py:255-261`);
`PathTable`, `AnnounceTable`, `LinkTable` and `TunnelTable` gain `clear`,
the msgpack decoders duplicated in `tunnels.rs` move to the path table
codec, and the fixture adds the flushed path, the closed-link event, the
surviving attach and the three no-flush cases (detach, dropped posture,
unflagged interface). The seventh returns early from
`filter_duplicate_packet` while attached, so nothing is inserted into the
local packet cache and nothing rolled back (`RNS/Transport.py:1618-1627`).
The eighth biases the consumer's select so a queued disconnect is served
before the reconnect behind it, and drives the consumer directly to pin
the order. The ninth refuses `attach_shared_instance` once `stop` has
cancelled the transport, logs the slot `stop` clears at debug under the
links target, parks the stop of the fourth probe fixture on a held worker
so the attach lands inside the sweep-to-cancel window for certain, pins
the refused racing attach in the third, adds
`two_transport_shared_instance_stop.rs` for the refused attach and the
cleared-slot line, and makes the test logger keep every Warn-or-above
record on the links target so the never-warned oracle covers any warning
naming the transport. The tenth rewrites the README's
attach section for the behaviour above, trims the divergence register to
the two claims that still hold, and loops the reconnect-order test over
twelve rounds. The eleventh gives `Transport` a private `JoinSet` that the
registration announce, the per-attach reconnect consumer and the delayed
re-announce are spawned through, reaped of finished tasks before each
spawn, and makes `stop` take the set out of its std guard right after the
cancel and join it under the existing budget, aborting and warning only on
expiry, pinned by `two_transport_shared_instance_tasks.rs`. The twelfth
adds `PacketCache::clear_reverse_routes`, the twin of Python's
`reverse_table` flush that empties the proof-destination index and the
source notes while keeping the duplicate-filter hashes, calls it from the
drop handler in its own scoped lock after the handler block, takes the
links out of both maps under the first handler guard before closing them
so a link opened on the `Closed` event survives the clears, corrects the
two docstrings that placed `reverse_table` on the link-table entries, and
adds `two_transport_shared_instance_flush.rs`, which seeds every table and
asserts each empty on its own after the drop. The thirteenth pins the
widened logger with a needle-less warning, adds a release-docs contract
test that the README's shared-instance section cites the five Python
ranges and calls nothing pending, puts `await_holding_invalid_type` on
every async test the parity commits added, runs the reconnect-order test
over twenty rounds and adopts the seventh probe fixture (the registration
announce waits its quarter second, the re-announce waits `reconnect_wait`
plus two seconds, a posture dropped after the reconnect re-announces
nothing, every restart re-announces again, a pending link is torn down,
and the `TcpClient` wait defaults to five seconds). The fourteenth moves
the cites to `LocalInterface.py:160`, `:178-181` and
`Destination.py:308-315` as checked at ea98db4f, narrows the hashlist
claim in the README, the duplicate-filter comment and the release notes to
the duplicate filter alone, says the tunnel is synthesized at attach and
on every reconnect, names the transport in the re-announce warning,
clamps `LocalUnixClient::with_reconnect_wait` to 1 ms like the TCP knob,
and refreshes two fixture comments. The fifteenth narrows
`clear_reverse_routes` to the index entries of received packets, so the
entry of a packet this node sent, its receipt guard, survives the drop as
Python's `receipts` list does, and has the flush fixture send data from
the client before the drop and assert that entry kept. The sixteenth adds
the two new section files to the release-docs contract's fork-new list,
cites `Transport.py:3697-3702` on the three `clear` methods that lacked
one, has `request_dispatch::send_on_iface` name the announce broadcast as
the other sanctioned guard-holding transmit seam, and puts the
`await_holding_invalid_type` deny on the registration announce spawn. The
seventeenth moves the two task warnings of stop's join loop into helpers
on the links target and threads the transport's name into
`spawn_shared_instance_task`, so every shared-instance task warning reads
`tp(<name>)` on the links target (stop's own budget warning for a handler
that stays locked keeps its `[tp]` prefix on the lifecycle target) and the
never-warned oracle of the tasks fixture catches a join that regresses to
an abort. The eighteenth narrows the
duplicate-filter claim: the filter neither inserts nor consults while
attached, but the source notes `handle_data` leaves share the cache and
count as seen once detached, now a divergence entry against Python's
separate `packet_hashlist`; it also says a posture set directly gets the
registration announce but not the reconnect consumer's work, adopts the
eighth probe fixture (the receipt guard survives a drop as the consumer
sees it), moves the unix client's clamp sentence to Changed, says when
`with_disconnect_events` fires for a pre-supplied stream, and derives the
fixtures' timing bounds from the waits they are built on. The nineteenth
adopts the ninth probe fixture (a posture set directly announces on
registration, a stop that runs out of budget on a pending announce warns
as `tp(<name>)` on the links target, a posture switched off announces
nothing, and a directly set posture neither flushes nor re-announces on a
restart), pins in `inbound_processing_tests.rs` that a Data packet
received while attached counts as seen once detached, and pins in both
stream clients that a client built from a pre-supplied stream reports its
disconnect once and finishes without reconnecting. The twentieth biases
the registration announce select toward its cancel, counts the link table
entries the drop flush clears on the disconnected debug line, and says
the tunnel re-synthesis is not posture gated. The twenty-first bounds the
seventh probe's registration announce from above, derives its two floors
from the production delay and the fixture's reconnect wait, and adds the
unflagged-interface twin of its dropped-posture test. The twenty-second
tidies the rustdoc and comments: the join-failed warning sees only a
panic, `LinkTable::clear` cites `Transport.py:3700`, stop's join no
longer claims every task saw the cancel, `with_reconnect_wait` notes the
clamp and the TCP client's immediate first redial, the two unguarded
packet-cache updates name the receipt guard, and the README carries the
clamp and the two fork-only collections the flush empties. The
twenty-third has the drop handler tear each drained link down with
`Link::teardown` instead of `close`, as `shared_connection_disappeared`
does (`RNS/Transport.py:3692`, `:3695`, `RNS/Link.py:657-668`): the
LINKCLOSE packet of every active link is sent on the interface the link
rides through `request_dispatch::send_on_iface` once every guard is
released, a packet that does not go out is logged at debug, the
disconnected line counts the ones sent, and the flush fixture gains a
third transport over plain TCP whose link sees `Closed` with the
initiator-side reason when the shared instance drops. The twenty-fourth
makes `LocalUnixClient` sleep `reconnect_wait` before every redial after
an established stream drops, selected against cancel and stop, as
Python's reconnect loop sleeps before every attempt
(`RNS/Interfaces/LocalInterface.py:159-160`), while a client built from a
pre-supplied stream still finishes at once, and adopts the tenth probe
fixture (the TCP clamp reads 1 ms, the TCP client redials at once after
the first drop and waits from the second, the unix client's re-accept
lands no sooner than the wait, the drop line counts the link table
entries, a posture dropped before the restart still re-synthesizes the
tunnel). In this workspace the change reaches reticulumd's unix
`LocalClientInterface` bootstrap
(`bootstrap_interface_startup_parts::module_prelude`), which builds
`LocalUnixClient::new_connect` without `with_reconnect_wait` and so
redials 5 s (`DEFAULT_RECONNECT_WAIT`) after a shared-instance drop rather
than at once. The twenty-fifth pins that a shared-instance task that ended by
panic is warned about once as `tp(<name>)` while stop completes. The
twenty-sixth carries the three into the README and the release notes. The
twenty-seventh adds the eleventh probe fixture (the drop's LINKCLOSE
reaches the initiator of a link the client accepted, a `stop` inside the
unix redial wait completes at once, a from-stream unix client ends at once
when its stream drops). The twenty-eighth registers the Handshake teardown
without a LINKCLOSE and the TCP client's immediate redial as divergences,
names `MIN_STABLE_CONNECTION` in the redial wording of the README, the
release notes and the `with_reconnect_wait` rustdoc, and notes in the
`on_disconnected` rustdoc why a teardown without an interface is a no-op.
The twenty-ninth pins the teardown and redial cites in the README
contract. The file sites below describe the combined result.
Upstream sites: `src/iface/tcp_client.rs` and `src/iface/local.rs` carry
the reconnect wait, its 1 ms clamp and the disconnect seam;
`src/destination_parts/destination.rs` gains `announce_with_context`;
`transport/mod.rs` gains the shared-instance task set on `Transport` and
`transport/core.rs` initialises it and delegates its tunnel synthesis to
the free function; `transport/inbound_processing.rs` returns early while
attached and `transport/inbound_processing_tests.rs` pins it;
`transport/lifecycle.rs` logs the slot `stop` clears and joins the task
set; `transport/packet_cache.rs` gains `clear_reverse_routes`;
`transport/announce_table.rs`, `transport/link_table.rs`,
`transport/path_table.rs` and `transport/tunnels.rs` gain `clear` and
`transport/request_dispatch.rs` names the second transmit seam,
`transport/handler.rs` and `transport/handler_parts/path_request.rs` mark
their packet-cache updates as the receipt guard, with
`transport/path_table_codec.rs` exposing the shared decoders;
`links_parts/transport.rs` includes the two new sections;
`links_parts/transport_sections/close_channel.rs` spawns the registration
announce from `register_destination`;
`links_parts/transport_sections/shared_instance.rs` wires the seams and
refuses the post-stop attach; `transport/shared_instance.rs` drops the
unix-only wording and notes the clamp; `transport/tests.rs` includes the ten new fixtures;
`transport/tests_parts/two_transport_loopback_requests_isolation.rs`
keeps every links-target warning; the shared-instance fixture and probe
fixtures two to six follow the new attach line, stop window and oracle;
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs` holds the
README's shared-instance section to its eight parity cites, walks the two
new section files for cites and holds the request-layer walker to its
measured floor.
New files:
`src/transport/links_parts/transport_sections/shared_instance_announce.rs`,
`src/transport/links_parts/transport_sections/shared_instance_reconnect.rs`,
`src/transport/tests_parts/two_transport_shared_instance_parity.rs`,
`src/transport/tests_parts/two_transport_shared_instance_reconnect.rs`,
`src/transport/tests_parts/two_transport_shared_instance_stop.rs`,
`src/transport/tests_parts/two_transport_shared_instance_tasks.rs`,
`src/transport/tests_parts/two_transport_shared_instance_flush.rs`,
`src/transport/tests_parts/two_transport_shared_instance_probe7.rs`,
`src/transport/tests_parts/two_transport_shared_instance_probe8.rs`,
`src/transport/tests_parts/two_transport_shared_instance_probe9.rs`,
`src/transport/tests_parts/two_transport_shared_instance_probe10.rs` and
`src/transport/tests_parts/two_transport_shared_instance_probe11.rs`.
The README and the crate `CHANGELOG.md` carry the prose.

Fork commit `cccc40e4`: proof cap stall on signal. The cap fixture of
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_link_packet_proven_probe2.rs`
stalled the listener's handler for a fixed 1500 ms while the connector
sent its 1027 plain Data packets; under full-suite load the burst outran
the stall, the listener proved early hashes before the cap could drop
them, and the proven set no longer matched the newest 1024. The stall is
now held on a blocking thread until the test releases it after the burst
(`stall_handler_until_released` holds the guard, spawned by
`stall_transport_until_released`, both defined in that file and reused by
the third, fourth and fifth shared-instance fixtures), so its length
no longer depends on runner speed. The pinned counts and hashes are
unchanged. Upstream site: that fixture file only.

Fork commit `eceeb9ad`: Python-in-the-loop shared-instance interop. A
Python `rnsd` (RNS 1.5.2) runs as the shared instance on free ports, the
library attaches through `Transport::attach_shared_instance`, and a second
Python local client of the same `rnsd` exchanges announces and
`Link.request` calls with the Rust transport in both directions. The new
fixture
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs`,
included from `crates/apps/reticulumd/tests/python_channel_interop.rs`,
drains the `rnsd` log on background threads so it gates on the readiness
line and on the line that files the Rust announce under a
`LocalInterface`, and dumps both child logs on failure; the abstract
AF_UNIX variant is Linux only, since Python's `use_af_unix()` is false
elsewhere. The new
`crates/apps/reticulumd/tests/support/python_shared_instance_client.py`
registers an echoing request handler, reports the Rust announce, sends one
`Link.request` to the Rust destination and then keeps announcing its own
destination until stdin closes so the Rust side can run the reverse
direction, one JSON object per stdout line.
`crates/apps/reticulumd/tests/support/python_channel_process.rs` gains
`spawn_rnsd` and `spawn_shared_instance_client`. Upstream site: test
files only.

Fork commits `e529730c`, `84d90f75`, `9b2e20a6`, `0df584b1`, `b4a941d8`,
`59b66d8e`, `257c180d`, `8559e395`, `6fed34de`, `dffe6f9b`, `134140fb`,
`df914502`, `692d9327`, `e5e3bc88`, `d632c5e9`, `4fd3a8dc`, `4994a8f1`,
`cfb0f62f`, `220a4794` and `fd10554b`: release 0.15.1. The first pins a shared-instance
usage example in the crate README (`crates/libs/rns-transport/README.md`):
the `## Attaching to a shared instance` section gains one rust fence
showing attach, destination plus request handler, the on-demand announce
and detach, which the new `crates/libs/rns-transport/tests/shared_instance_api.rs`
runs verbatim against an in-process loopback `TcpServer` shared instance
and reads the announce back as a path response at one hop;
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs` adds that
file to the pin list, raises the snippet floor to five and requires
exactly one rust fence in the section, pinned by that test. The second
makes `attach_shared_instance`
(`crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance.rs`)
warn once under the links target, naming the transport and the address,
when a `Tcp` endpoint's address is not loopback, before any lock is taken;
the attach proceeds unchanged, the rustdoc, the README section and the
divergence register say so, and the fixture
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_endpoint_warn.rs`,
included from `crates/libs/rns-transport/src/transport/tests.rs`, pins
one warning for `10.255.255.1:1` and a quiet detach and stop. The third
makes `ResourceManager::conclude_outbound`
(`crates/libs/rns-transport/src/resource/outcome.rs`) log a debug line
naming the resource hash and the link when the `OutboundOutcome` receiver
was dropped before the verdict, in place of an ignored send. The fourth
adds the fork publish and release-docs contract tests and the
breaking-change compile-fail harness to the contracts job of
`.github/workflows/ci-full.yml`, as the pull-request lane already ran
them. The fifth makes `tools/scripts/check-publish-tag-version.sh` strip
a leading `refs/tags/` from `PUBLISH_REF` before the prefix test, so a
caller passing `github.ref` is checked rather than let through; the
mismatched-tag test in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` covers the
full-ref accept and reject cases and the README release section names
the accepted form. The sixth adds the release notes for the endpoint
warning and the outcome fix to the crate `CHANGELOG.md`. The seventh
bumps the crate version to 0.15.1 at every manifest, consumer-snippet and
contract-test site, regenerates `Cargo.lock` and
`crates/libs/rns-transport/fuzz/Cargo.lock`, promotes `## Unreleased` to
`## 0.15.1 - 2026-10-21` in the crate `CHANGELOG.md` with a version bullet
and no `### Breaking` subsection, and adds the 0.15.1 paragraph to the
README patch list. The eighth adds
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe12.rs`,
included from `crates/libs/rns-transport/src/transport/tests.rs`, pinning
the warning's boundary (`[::1]` never warns, `[::ffff:10.255.255.1]` warns
once, an attach after a detach warns once per attach), and a test in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` that the
`contracts` job of `.github/workflows/ci-full.yml` carries every `cargo
test` step the one in `ci.yml` runs. The ninth moves the warning in
`crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance.rs`
after the first critical section, so an attach refused by the slot or the
cancel warns nothing, and reads the address through
`IpAddr::to_canonical`, so `[::ffff:127.0.0.1]` is quiet; the endpoint
warn fixture gains the refused-attach pin and the rustdoc says the warning
is per accepted attach. The tenth makes the live test's announce oracle a
genuine rebroadcast:
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs`
announces again once the Python client's ready line is seen, after waiting
out the first announce's emitted second, and
`crates/apps/reticulumd/tests/support/python_shared_instance_client.py`
drops `receive_path_responses` from its handler so `announce_received`
fires only on rnsd's live re-send to its other local clients
(`RNS/Transport.py:2398-2430`); the client also takes `--app-name`,
`--aspect`, `--request-path` and `--request-data`, passed by
`spawn_shared_instance_client` in
`crates/apps/reticulumd/tests/support/python_channel_process.rs` from the
Rust constants, and refuses to build the link when the recalled identity
under that name does not hash to the argv hash; the same commit renames
the rnsd config string, names the `LOG_PATHING` floor on the loglevel
line and joins the log tail's drain threads in `Drop`. The eleventh makes
the full-ref accept case in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` assert the skip
line is absent and adds the `refs/tags/` strip line to the token pin. The
twelfth rewords `crates/libs/rns-transport/tests/shared_instance_api.rs`
and the README section so the one-hop reading is attributed to the plain
`TcpServer`, with rnsd and reticulumd reading zero
(`RNS/Transport.py:1938`), leaving the pinned snippet lines untouched. The
thirteenth applies review nits: the CHANGELOG parenthetical that still
named the Unreleased checks, a README paragraph break before the endpoint
warning, the divergence register's sentence naming itself plus this file
as the parity ledger for fork-only rows, and the undelivered verdict on
the debug line in `crates/libs/rns-transport/src/resource/outcome.rs`.
The fourteenth adds the release notes for the warning placement, the
live-rebroadcast oracle and the ci-full twin pin to the crate
`CHANGELOG.md`. The fifteenth registers the live test's destination before
the attach, so the registration announce a destination added under the
posture gets 250 ms later cannot land in the second after the explicit
early announce and move rnsd's timebase past the second announce
(`RNS/Transport.py:2238`), and takes the guard instant after the early
announce returns so it bounds the emission time from above.
The sixteenth adds
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe13.rs`,
included from `crates/libs/rns-transport/src/transport/tests.rs`, pinning
the two edges the warning's rustdoc states: `[::ffff:127.0.0.1]` never
warns, and an attach refused after stop returns `InvalidArgument` and
warns nothing even for a non-loopback endpoint. The seventeenth makes
`emit` in `crates/apps/reticulumd/tests/support/python_shared_instance_client.py`
write under `RNS.logging_lock` (`RNS/__init__.py:89`, held by `RNS.log` at
`:129-133`) so a report cannot interleave with an RNS log line, adds the
zero-hop assertion on the Python client's announce report to
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs`,
adds `RNS/Interfaces/LocalInterface.py:109` and `RNS/Transport.py:1938` to
the README cite list in `crates/apps/reticulumd/tests/fork_release_docs_contract.rs`,
and makes this section's closing sentence plural. The eighteenth adopts
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_client_emit.rs`,
included from `crates/apps/reticulumd/tests/python_channel_interop.rs`,
which imports the Python client helper as a module through
`run_shared_instance_client_helper_script` in
`crates/apps/reticulumd/tests/support/python_channel_process.rs` and races
`emit` against four `RNS.log` threads for a second, asserting every stdout
line is a whole log line or a whole report. The nineteenth adds the
`iface=<hash>` field to the non-loopback endpoint warning in
`crates/libs/rns-transport/src/transport/links_parts/transport_sections/shared_instance.rs`,
as its sibling lines carry, and rewords
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_endpoint_warn.rs`
to say the detach and the stop add no warning on the links target; makes
the `--app-name`, `--aspect`, `--request-path` and `--request-data` arguments of
`crates/apps/reticulumd/tests/support/python_shared_instance_client.py`
required and names the mismatch report's hash `derived`; pins the
tag-guard mismatch cases in `crates/apps/reticulumd/tests/fork_publish_contract.rs`
to exit 1; and drops the redundant port wait in
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs`,
which followed rnsd's "Started shared instance interface" line, logged
after the listener is already bound.
The twentieth adopts
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_shared_instance_probe14.rs`,
included from `crates/libs/rns-transport/src/transport/tests.rs`, pinning
the `iface=<hash>` token the nineteenth added: it is the interface the
attach returned, whole, placed before the `endpoint <addr>` clause, equal
to the token on the attach debug line, and a second attach after a detach
names its own interface; the same commit makes the header of
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_client_emit.rs`
state the measured glued-line rate of the unlocked `emit` as under one per cent.
The ledger-only commits that complete this section are
omitted by convention.

## 0.15.0 (upstream 0.14.0)

Every file changed since the `0.14.1` release and the patch each change
belongs to. Patch ids: F1 is request wire frames and fuzz, F2 is link
proof event and receipt link id, F3 is outbound outcomes with link fast
fail and accept hook. The
`request wire frames and fuzz` patch is fork commits `8e9970ac`,
`afc56836`, `71365159`, `f875aff7` and `30d8dfde`; the request handlers
and dispatch patch carries no other id and is fork commits `08a5cff6`,
`21ab1981`, `c1a98ff1`, `12d2080c`, `7bbb0197`, `73f177b4`, `1fd1192a`,
`febec3db`, `7e9e5904`, `5544c49c`, `816032c5` and `c82dcd0d`; the
request receipts and timeouts patch carries no other id and is fork
commits `1ddd5273`, `a2a40de7`, `3805fe7f`, `3ed78582`, `415d67c8`,
`afdf0f18`, `fe55cb71`, `10dc355e`, `8909d956`, `642dfc2b`, `7ce1601c`,
`40409738`, `2f2c11c7`, `140a4fd2`, `3035e470`, `8a8c7a4e`, `6a0fc9cb`,
`bbd34e72`, `114dbe1c`, `6f8cba34`, `1ef4cddd`, `f732e7d4`, `abd9187d`,
`938d2852`, `6b5e9a4e`, `9521e2c0`, `b8ec835a`, `8b7557bd`, `f2ff9922`,
`60cb3755`, `e28c5a03`, `1da7243b`, `7aaf7a50`, `f575a790`, `ad9f6b8a`,
`0d4c9342`, `181c4a27`, `8eebdfab`, `ca4d1aa4`, `6b3ab18e`, `bb8a94ad`,
`d042612c`, `e5183c64`, `64d49999`, `08794d16`, `f7922574`, `8549dd6f`,
`b836157a`, `30f98996`, `55736b0b`, `f10a7843`, `09f6c98b`, `21fc1c3f`,
`f7d8c60d`, `f68479d5`, `c13491a7`, `28d7e69b`, `6ce0e712`, `4309e2ee`,
`62cd6799`, `64ab1317`, `20019b5f`, `1dd36956`, `03f63892`, `032e9142`,
`8b512044`, `9ebd348b`, `9842695a`, `10f67e30`, `c18098c9`, `3568f1ab`,
`f1985d01`, `348cf74d`, `a93e3127`, `c7d5f533` and `d9585ef0`; the
`link proof event and receipt link id` patch is fork commits `6499621f`,
`d4127c6d`, `04de5d71`, `875edf92`, `8c262c9f` and `631203b5`; the
`outbound outcomes with link fast fail and accept hook` patch is fork commits
`50793515`, `4a4a91ae`, `3a5cd726`, `a0a88883`, `9eaafcc1`, `98718b4d`,
`97bd6a91`, `85c20ef5`, `1bd387b4`, `5df575ec`, `873ef34f`, `211d84b8`,
`9a4e8735`, `a4cf4f4b`, `65fb8646`, `01e93fc3` and `17348ca6`; the
`Python-in-the-loop request and proof interop` patch carries no other id
and is fork commits `60e74ffb`, `6e583b50`, `ea6edfaa`, `9223ef43`,
`6e9eedf2`, `3f615a3b`, `28bacbbe`, `dbd4ff7e`, `a0ba6f4a`, `b5dd3255`,
`e4eb444f` and `fdb20280`; the `release 0.15.0` patch carries no other id
and is fork commits `d4a3b2d2`, `5075d765`, `eb0e19f2`, `06068516`,
`ac9c49af`, `8b3ce9e1`, `23bdc1a8`, `ba92e2ba`, `8d70f3e1`, `ccfba204`,
`af1b7e62`, `061141f9`, `0bbccb83`, `eb854ab6`, `c5048353`, `93f417c6`,
`2d2d88e1`, `2432cff5`, `e2a1a28a`, `77024043`, `f326b062` and `44c98d93`.

| File | Patch |
| --- | --- |
| `.github/workflows/ci.yml` | release 0.15.0 |
| `.github/workflows/codex-review.yml` | release 0.15.0 |
| `Cargo.lock` | release 0.15.0 |
| `Cargo.toml` | release 0.15.0 |
| `crates/apps/reticulumd/Cargo.toml` | release 0.15.0 |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_delivery_task_parts/deliverytask_sections/resolve_or_create_propagation_link.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_delivery_task_tests_parts/module_prelude.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_delivery_task_tests_parts/oversized_opportunistic_delivery_fal.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_link_send.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_propagation.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_remote_control_link.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/bridge_remote_control_link_tests.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/direct_backchannel.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_routing.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_worker_link_identification.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_worker_parts/inbound_propagation_payload_is_inges_sections/partial_inbound_resource_teardown.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_worker_parts/inbound_propagation_payload_is_inges_sections/remote_inbound_resource_cancel.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_worker_parts/inbound_propagation_payload_is_inges_sections/resource_terminal_consumer.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/src/bin/reticulumd/inbound_worker_parts/module_core.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/direct_link_delivery.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | release 0.15.0 |
| `crates/apps/reticulumd/tests/fork_release_docs_contract.rs` | release 0.15.0 |
| `crates/apps/reticulumd/tests/fuzz_campaign_contract.rs` | request wire frames and fuzz |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/ax25_kiss_pty.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/ifac_kiss_pty.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/ifac_python_interop.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/module_prelude.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/multi_segment_python_interop.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_request_edges.rs` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_request_forms_matrix.rs` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_request_late_reply.rs` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_request_size_limits.rs` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_request_unknown_path.rs` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_resource_fault_reverse.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/python_to_rust_request_handler.rs` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/reader_resource_interop.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/resource_faults.rs` | outbound outcomes with link fast fail and accept hook, Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/resource_memory_profile.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/resource_size_matrix.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/rust_to_python_raw_resource_roundtri.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/rust_to_python_request_receipt.rs` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/support/python_channel_endpoint.py` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/support/python_channel_events.rs` | outbound outcomes with link fast fail and accept hook, Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/support/python_channel_process.rs` | Python-in-the-loop request and proof interop |
| `crates/apps/reticulumd/tests/support/python_channel_request_forms.py` | Python-in-the-loop request and proof interop |
| `crates/apps/rns-tools/Cargo.toml` | release 0.15.0 |
| `crates/apps/rns-tools/src/bin/independent_interop_node/events.rs` | link proof event and receipt link id, outbound outcomes with link fast fail and accept hook |
| `crates/apps/rns-tools/src/bin/independent_interop_node/node.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/rns-tools/src/bin/rncp_parts/client.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/rns-tools/src/bin/rncp_parts/server.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/rns-tools/src/bin/rngit_parts/native_client.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/apps/rns-tools/src/bin/rnsh_parts/network.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/lxmf-runtime/src/link_delivery.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/lxmf-runtime/src/tests.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/lxmf-runtime/src/tests_link_delivery.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/CHANGELOG.md` | request wire frames and fuzz, request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id, outbound outcomes with link fast fail and accept hook, Python-in-the-loop request and proof interop, release 0.15.0 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.15.0 |
| `crates/libs/rns-transport/README.md` | request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id, outbound outcomes with link fast fail and accept hook, release 0.15.0 |
| `crates/libs/rns-transport/fuzz/.gitignore` | request wire frames and fuzz |
| `crates/libs/rns-transport/fuzz/Cargo.lock` | request wire frames and fuzz, release 0.15.0 |
| `crates/libs/rns-transport/fuzz/Cargo.toml` | request wire frames and fuzz |
| `crates/libs/rns-transport/fuzz/fuzz_targets/request_frame_decode.rs` | request wire frames and fuzz |
| `crates/libs/rns-transport/fuzz/fuzz_targets/resource_advertisement_decode.rs` | request wire frames and fuzz |
| `crates/libs/rns-transport/fuzz/fuzz_targets/response_frame_decode.rs` | request wire frames and fuzz |
| `crates/libs/rns-transport/src/channel_buffer_parts/stream_data_message_roundtrips_compr.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/delivery.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/destination.rs` | request wire frames and fuzz |
| `crates/libs/rns-transport/src/destination/link_parts/link.rs` | request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/data_proof_tests.rs` | link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/handle_proof_packet.rs` | link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/identify_packet_tests.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/new.rs` | request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/new_from_request.rs` | request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/next_watchdog_deadline.rs` | request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/pending_requests.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/pending_requests_tests.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/request_dispatch.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/request_dispatch_tests.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/request_payload.rs` | request wire frames and fuzz |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/response_packet.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/response_packet_tests.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/response_record_tests.rs` | request receipts and timeouts, link proof event and receipt link id, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/destination/link_parts/linkhandleresult.rs` | request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/link_parts/module_prelude.rs` | request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/request/allow.rs` | request handlers and dispatch, release 0.15.0 |
| `crates/libs/rns-transport/src/destination/request/dispatch.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/destination/request/frame.rs` | request wire frames and fuzz, release 0.15.0 |
| `crates/libs/rns-transport/src/destination/request/handler.rs` | request handlers and dispatch, release 0.15.0 |
| `crates/libs/rns-transport/src/destination/request/id.rs` | request wire frames and fuzz, release 0.15.0 |
| `crates/libs/rns-transport/src/destination/request/inbound.rs` | request handlers and dispatch, release 0.15.0 |
| `crates/libs/rns-transport/src/destination/request/mod.rs` | request wire frames and fuzz, request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/request/receipt.rs` | request receipts and timeouts, release 0.15.0 |
| `crates/libs/rns-transport/src/destination/request/receipt_order_tests.rs` | link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/request/receipt_pending.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/destination/request/receipt_tests.rs` | request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/src/destination/request/tests.rs` | request wire frames and fuzz |
| `crates/libs/rns-transport/src/destination/tests.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/destination_parts/destination.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/destination_parts/module_core.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/destination_parts/module_prelude.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/error.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook, release 0.15.0 |
| `crates/libs/rns-transport/src/resource/manager.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/manager_cleanup.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/manager_polling.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/manager_proof.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/manager_segments.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/manager_start.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/outcome.rs` | outbound outcomes with link fast fail and accept hook, release 0.15.0 |
| `crates/libs/rns-transport/src/resource/sender.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/tests.rs` | request wire frames and fuzz, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/tests_advert_kat.rs` | request wire frames and fuzz |
| `crates/libs/rns-transport/src/resource/tests_fault_injection.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/tests_outcome.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/tests_split_lazy.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/tests_split_unconfirmed_served.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/tests_timeouts.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/resource/tests_timeouts_lifecycle.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/announce.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/core.rs` | request handlers and dispatch, link proof event and receipt link id, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/handler.rs` | request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/src/transport/jobs.rs` | request handlers and dispatch, request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/jobs_parts/link_maintenance.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/lifecycle.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/links_parts/transport.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/close_channel.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_fanout.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/link_open.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/request.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/reset_out_link.rs` | request handlers and dispatch, request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/resource_reader.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/links_parts/transport_sections/send_outcome.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/mod.rs` | request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id, outbound outcomes with link fast fail and accept hook, release 0.15.0 |
| `crates/libs/rns-transport/src/transport/path.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/transport/request_dispatch.rs` | request handlers and dispatch, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/resource_accept_hook.rs` | outbound outcomes with link fast fail and accept hook, release 0.15.0 |
| `crates/libs/rns-transport/src/transport/resource_wire.rs` | request handlers and dispatch, request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/resource_wire_parts/accept_hook.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/resource_wire_parts/cancel.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/resource_wire_parts/proof.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/test_bridge.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/transport/tests.rs` | request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/link_no_path_fast_fail.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/pending_out_link_establishment_timeout.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/pending_out_link_rediscovery.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/rns_1_5_ingress_admission.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_announce_path_response.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_lifecycle.rs` | request handlers and dispatch, request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_link_packet_proven.rs` | link proof event and receipt link id |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_link_packet_proven_probe.rs` | link proof event and receipt link id, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_link_packet_proven_probe2.rs` | link proof event and receipt link id, release 0.15.0 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_link_packet_proven_probe3.rs` | link proof event and receipt link id |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests.rs` | request handlers and dispatch, request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_errors.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_isolation.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_malformed.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_probe.rs` | request handlers and dispatch, request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt.rs` | request receipts and timeouts, release 0.15.0 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_orders.rs` | link proof event and receipt link id |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_probe.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_probe2.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_probe3.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_probe4.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_probe5.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_probe6.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_probe7.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_stop.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_receipt_timeouts.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form.rs` | request handlers and dispatch, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_probe.rs` | request handlers and dispatch, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_probe2.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_probe3.rs` | request handlers and dispatch, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook, release 0.15.0 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_cancel.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_cancel2.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_cancel_probe.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe2.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe3.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe4.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe5.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe6.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe7.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe8.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe9.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe10.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe11.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe12.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe13.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe14.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe15.rs` | request receipts and timeouts, release 0.15.0 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_resource_form_sizes_probe16.rs` | request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_requests_routing.rs` | request handlers and dispatch, request receipts and timeouts |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_accept_hook.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_directions.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_gone_link.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_outcome.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_outcome_probe.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_outcome_probe2.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_outcome_probe3.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_outcome_stop.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_receipt_less_receiving.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_reject.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_reject_response.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_retries.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/src/transport/wire.rs` | request receipts and timeouts, link proof event and receipt link id |
| `crates/libs/rns-transport/tests/breaking_changes_compile_fail.rs` | release 0.15.0 |
| `crates/libs/rns-transport/tests/link_event_packet_proven_api.rs` | link proof event and receipt link id |
| `crates/libs/rns-transport/tests/outbound_outcome_api.rs` | outbound outcomes with link fast fail and accept hook |
| `crates/libs/rns-transport/tests/request_frame_wire.rs` | request wire frames and fuzz |
| `crates/libs/rns-transport/tests/request_handler_api.rs` | request handlers and dispatch |
| `crates/libs/rns-transport/tests/request_receipt_api.rs` | request receipts and timeouts, release 0.15.0 |
| `crates/libs/rns-transport/tests/request_receipt_readme.rs` | request receipts and timeouts, outbound outcomes with link fast fail and accept hook |
| `docs/fork/PATCHSET.md` | request wire frames and fuzz, request handlers and dispatch, request receipts and timeouts, link proof event and receipt link id, outbound outcomes with link fast fail and accept hook, Python-in-the-loop request and proof interop, release 0.15.0 |
| `docs/getting-started.md` | release 0.15.0 |
| `docs/runbooks/fuzzing-campaign.md` | request wire frames and fuzz |
| `tools/scripts/fuzz-campaign.sh` | request wire frames and fuzz |
| `xtask/src/main_parts/run_key_management_check.rs` | request wire frames and fuzz |

Fork commits `8e9970ac`, `afc56836`, `71365159`, `f875aff7` and
`30d8dfde`: F1, request wire frames and fuzz. The first lands the frames,
the fuzz crate and the campaign entries; the second corrects the
`request_payload` doc comment; the third makes the campaign script
runnable (`--fuzz-dir` on the nightly toolchain, one `run_target` helper,
a crash-artifact gate), pins the 16-byte `str` request id refusal, makes
`FrameDecodeError::Malformed` a panic in the fuzz targets and the smoke
test, moves the advertisement vector include into `resource/tests.rs`,
adds the split-response vector and the black-box
`tests/request_frame_wire.rs`; the fourth corrects two fixture comments
in that file; the fifth adds two more tests to it and the contract test
`crates/apps/reticulumd/tests/fuzz_campaign_contract.rs`, which pins the
campaign script to the `--fuzz-dir` invocation, the toolchain override and
the artifact gate, and checks every target it runs against the fuzz crate
manifests and the runbook. The file sites below describe the combined
result.
Upstream sites:
`crates/libs/rns-transport/src/destination.rs` registers the new
`destination::request` module; `Link::request_payload` and
`unpack_response_envelope` in `link_sections/request_payload.rs` delegate
to `RequestFrame` and `ResponseFrame` with unchanged signatures;
`resource/tests.rs` includes the advertisement vector test inside its
`mod tests`; `run_key_management_check.rs`, `fuzzing-campaign.md` and
`fuzz-campaign.sh` add the third fuzz crate to the gate, the runbook and
the campaign. New files: `src/destination/request/{mod,frame,id,tests}.rs`,
`src/resource/tests_advert_kat.rs`, `tests/request_frame_wire.rs`,
`crates/apps/reticulumd/tests/fuzz_campaign_contract.rs` and the `fuzz/`
crate with its three targets. The crate `CHANGELOG.md` carries the
release notes.

Fork commits `08a5cff6` and `21ab1981`: request handlers and dispatch.
The first moves the `test_bridge` module out of `transport/mod.rs` into
`transport/test_bridge.rs` unchanged, to make room in that file; the
second lands the responder half of the link request layer in packet
form. The file sites below describe the combined result.
Upstream sites:
`destination/request/{allow,handler,inbound,dispatch}.rs` (new) carry
`RequestAllow`, `RequestHandler` with its closure blanket impl,
`RequestResponse`, `InboundRequest`, the crate-private `RegisteredHandler`
row, the `DispatchItem` message and the queue bound; `request/mod.rs`
declares and re-exports them. `destination_parts/module_core.rs` adds the
`request_handlers` table to the `Destination` struct,
`destination_parts/destination.rs` initialises it in the three
constructors and adds `register_request_handler`,
`deregister_request_handler` and the crate-private lookup, and
`destination_parts/module_prelude.rs` imports the request types and
`HashMap`. `link_parts/linkhandleresult.rs` adds the `request_dispatch`
sender seat to `Link`, `link_sections/{new,new_from_request}.rs`
initialise it to `None`, `link_sections/request_dispatch.rs` (new,
listed in `link_parts/link.rs`) carries `set_request_dispatch` and the
non-blocking `dispatch_request`, which the `Request` arm of
`handle_data_packet` in `link_sections/new.rs` calls while still posting
the `Data` event; `link_parts/module_prelude.rs` imports the message
types. `transport/mod.rs` adds the sender to `TransportHandler` and
declares `transport/request_dispatch.rs` (new): the `request-dispatch`
worker, the hoisted `send_on_iface`, `find_any_link`,
`resource_mtu_for_iface` and `send_response_resource` free functions and
the packet-response path; `transport/core.rs` creates the channel and
passes the receiver to `manage_transport`, which spawns the worker in
`transport/jobs.rs`; `transport/path.rs` sets the sender on every
accepted link beside its ingress interface;
`transport_sections/reset_out_link.rs` and `Transport::send_direct` in
`transport/core.rs` delegate to the hoisted functions. Tests:
`destination/tests.rs` pins the registry;
`tests_parts/two_transport_loopback_requests.rs` and
`two_transport_loopback_requests_isolation.rs` (new, two `include!` lines
in `transport/tests.rs`) pin the allow modes, the silent `None`, the slow
and panicking handler, the full queue, the `Data` event contract and the
oversize response; `two_transport_loopback_lifecycle.rs` keeps the
destination in its fixture and matches plain data only in its round
trip. The crate `README.md` gains the request handler section and the
crate `CHANGELOG.md` carries the release notes.

Fork commit `c1a98ff1`: the fixes for request handlers and dispatch.
Upstream sites: `dispatch_one` in `transport/request_dispatch.rs`
reads the destination's `max_request_size` and the handler row under one
guard and ignores a packet-form request over the limit before any handler
runs (`RNS/Link.py:999-1001`); `find_any_link` in the same file checks
`in_links` under the guard and collects `out_links` only on a miss.
`dispatch_request` in `link_sections/request_dispatch.rs` hands a request
on only while the link is active (`RNS/Link.py:805`). The handler table in
`destination_parts/module_core.rs` holds `Arc<RegisteredHandler>` rows,
`destination_parts/destination.rs` wraps and returns them, and
`request/handler.rs` loses the `Clone` derive. Tests:
`two_transport_loopback_requests.rs` pins the size gate and fails on a
lagged event receiver; `two_transport_loopback_requests_isolation.rs`
sends one more round trip after the panicked handler is joined;
`two_transport_loopback_requests_probe.rs` (new, a third `include!` line
in `transport/tests.rs`) and `tests/request_handler_api.rs` (new) pin the
remaining registry and response-form promises; `destination/tests.rs`
asserts the second registration's `Arc` replaced the first. The crate
`README.md` gains the concurrency note and the `max_request_size`
sentence.

Fork commit `12d2080c`: tests for request handlers and dispatch.
`two_transport_loopback_requests_probe.rs` measures the `max_request_size`
gate against the decrypted request envelope and shows
`clear_max_request_size` lifting it. `link_sections/request_dispatch_tests.rs`
(new, an `include!` line in `link_parts/link.rs`) pins the active-link gate
in `dispatch_request`; `identify_packet_tests.rs` opens its `linked_pair`
harness to that sibling module.

Fork commit `7bbb0197`: routing tests for request handlers and dispatch.
`two_transport_loopback_requests_routing.rs` (new, a fourth `include!`
line in `transport/tests.rs`) pins the allow list reading the link's
identity when each request arrives (`RNS/Link.py:818-824`), a second
`register_request_handler` for a path replacing the whole row including
its allow mode (`RNS/Destination.py:398`), and the handler table
belonging to the destination that owns the link (`RNS/Link.py:810`), so
a sibling destination on the same transport answers only once it has
registered the path itself. Fork commit `73f177b4` corrects the comment
on that file's announce spacing: the two-sample announce rate is the
fork's (`transport/announce_limits.rs:91-114`); Python measures nothing
until a third sample (`RNS/Interfaces/Interface.py:346-348`).

Fork commit `1fd1192a`: malformed-request test for request handlers and
dispatch. `two_transport_loopback_requests_malformed.rs` (new, a fifth
`include!` line in `transport/tests.rs`) sends request bodies that are not
a `[requested_at, path_hash, data]` frame and pins what Python does when
`unpackb` or `handle_request` cannot read one (`RNS/Link.py:1003-1007`,
`:804-807`): the `Data(Request)` event still posts, no handler runs, no
response leaves, and the next well-formed request on the link is
answered. The crate `CHANGELOG.md` names the file in the worker bullet.

Fork commit `febec3db`: the resource form of request handlers and
dispatch. Upstream sites: `handle_link_resource_packet` in
`transport/resource_wire.rs` hands every drained
`ResourceEventKind::Complete(ResourceComplete { is_request: true, .. })` for
the link to `Link::dispatch_request` under the existing link guard, before
the events are published, and compares a request advertisement's data size `d`
rather than its transfer size `t` against `max_request_size`
(`RNS/Link.py:1036-1046`, `RNS/Resource.py:1285-1287`).
`destination/request/dispatch.rs` reshapes `DispatchForm` into
`Packet { request_id }` and `Resource`, drops the `request_id` field of
`DispatchItem` and gives the form a `Display` for the drop logs;
`link_sections/request_dispatch.rs` makes `dispatch_request` crate-visible
and takes the form, `link_sections/new.rs` passes the packet form, and
`dispatch_one` in `transport/request_dispatch.rs` recomputes the
resource form's id with `RequestId::of_packed_request` over the assembled
bytes (`RNS/Link.py:885-889`). `request/handler.rs` and the two
resource-sending functions in `transport/request_dispatch.rs` document
the response forms, their `q`/`p` flags and metadata layout. Tests:
`two_transport_loopback_requests_resource_form.rs` (new, a sixth
`include!` line in `transport/tests.rs`) and
`link_sections/request_dispatch_tests.rs` reads the id from the form. The
crate `CHANGELOG.md` and `README.md` carry the release notes and the
user-facing paragraph.

Fork commit `7e9e5904`: the resource-form review probe adopted, and the
request limit doc in `two_transport_loopback_requests_resource_form.rs`
reworded to describe the behaviour it guards.
`two_transport_loopback_requests_resource_form_probe.rs` (new, a seventh
`include!` line in `transport/tests.rs`) pins the edges of the resource
form: `Complete(ResourceComplete { is_request: true, .. })` still posts
for an answered request Resource; `max_request_size` is inclusive of the
advertised data size `d` (`RNS/Link.py:1039`) and the link a rejection
used goes on carrying request Resources; a `Resource { metadata: None }`
response is raw data without metadata (`RNS/Link.py:839-846`); the
response Resource honours the registration's `auto_compress`
(`RNS/Link.py:846`, `:852`); an unregistered path, an allow list that
denies the unidentified peer (`RNS/Link.py:818-824`) and an assembled body
that is not a request frame all stay silent while the link keeps
answering.

Fork commit `5544c49c`: release notes for the resource form. The crate
`CHANGELOG.md` and `README.md` name
`two_transport_loopback_requests_resource_form_probe.rs`, write the
`Complete` variant in its tuple form, say that a `metadata: None`
resource is read as an envelope by a Python requester
(`RNS/Link.py:902-912`) and that an oversize request Resource surfaces to
the requester as `ResourceEventKind::OutboundRejected`.

Fork commit `816032c5`: the second resource-form review probe adopted,
and the size-constant comment in
`two_transport_loopback_resources_reject.rs` brought in line with the
gate reading the advertised `d`.
`two_transport_loopback_requests_resource_form_probe2.rs` (new, an eighth
`include!` line in `transport/tests.rs`) pins the response-size boundary
from the far side: an envelope one byte over the link MDU goes out as a
response Resource with `p` set and no response packet beside it
(`RNS/Link.py:849-852`); two request Resources in flight on one link are
each answered under their own `q`; and a handler that answers `None` for
a request Resource sends nothing (`RNS/Link.py:844`) while
`Complete(ResourceComplete { is_request: true, .. })` still posts and the
link keeps answering. The crate `CHANGELOG.md` names the file in both
pin clauses.

Fork commit `c82dcd0d`: the third resource-form review probe adopted.
`two_transport_loopback_requests_resource_form_probe3.rs` (new, a ninth
`include!` line in `transport/tests.rs`) pins the response form from the
requester's side of a request Resource: a small `Value` answer to a
request that arrived as a Resource goes out as exactly one `Response`
packet with no response Resource beside it (`RNS/Link.py:849`); a
registration with `RequestAllow::None` runs no handler and answers
nothing on the resource path (`RNS/Link.py:818-824`) while
`Complete(ResourceComplete { is_request: true, .. })` still posts, and
re-registering the path with `All` answers the next request Resource on
the same link; and a request packet, a request Resource and another
request packet interleaved on one link are each answered under their own
id by one handler. The crate `CHANGELOG.md` names the file in both pin
clauses.

Fork commit `1ddd5273`: request receipts and timeouts, the requester half
of the link request layer. `Transport::request` sends a request as
`RNS.Link.request` does (`RNS/Link.py:473-510`) and returns a
`RequestReceipt` modelled on `RNS.RequestReceipt` (`RNS/Link.py:1311-1500`)
without callbacks; the response is matched to the receipt in-path, under
the link lock, and the default timeout is `rtt * 6 + 11.25 s`
(`RNS/Link.py:491`). A timeout fails the receipt in every state, where
Python (`RNS/Link.py:1398`, `:1408`) fails only a `DELIVERED` receipt
(superseded by `3ed78582`: the clock runs from the send or from
`Delivered` and never while `Receiving`).
Upstream sites:
`destination/request/receipt.rs` (new, declared and re-exported by
`request/mod.rs`) carries `RequestOptions`, `RequestStatus`,
`RequestError`, `RequestResponseData`, the `Clone` handle
`RequestReceipt` over a shared outcome cell and status `watch`, and the
crate-private `PendingRequest` entry and `ResponseArrival` input.
`link_parts/linkhandleresult.rs` adds the `pending_requests` table to
`Link`, `link_sections/{new,new_from_request}.rs` initialise it, and
`link_parts/module_prelude.rs` imports the receipt and resource event
types. `link_sections/pending_requests.rs` (new, listed in
`link_parts/link.rs`) carries the synchronous table methods: insert,
remove, resolve, fail, fail-all, receiving, progress, the request
Resource outcome, expiry and the earliest deadline. The `Response` arm of
`handle_data_packet` in `link_sections/new.rs` resolves the receipt an
accepted response names and fails one over its size limit with
`Oversize`, before the `Data` event posts; the link-request reset there
fails every pending receipt with `LinkClosed`, as do `finalize_local_close`
and `restart` in `link_sections/next_watchdog_deadline.rs`, whose
`check_watchdog` expires deadlines first for an `Active` or `Stale` link
and whose `next_watchdog_deadline` folds the earliest pending deadline into
the link check wake-up. `transport/resource_wire.rs` moves a receipt to
`Receiving` with the advertised `d` and `t` when its response
advertisement is admitted and fails it with `Oversize` when it is not,
resolves it from `Complete { is_response }`, records `Progress`, and
hands the request Resource's `OutboundComplete`, `OutboundRejected` and
`OutboundFailed` to the table from both `handle_resource_proof` and
`handle_link_resource_packet`, all under the existing link guard.
`transport_sections/request.rs` (new, listed in `links_parts/transport.rs`)
carries `Transport::request`: the packet form through
`request_packet_with_max_response_size`, the resource form through a
mirror of `send_request_resource_with_max_response_size` that registers
the pending entry with the request Resource hash before the
advertisement leaves; the older helpers are unchanged. Tests:
`two_transport_loopback_requests_receipt.rs` and
`two_transport_loopback_requests_receipt_timeouts.rs` (new, two
`include!` lines in `transport/tests.rs`) pin the round trips in every
form on two clones of one receipt, the status orders, the file response,
`Oversize`, `LinkClosed` from either side, the unknown link, the default
timeout against `Link::rtt()`, the override timeout for both forms and
`Delivered` before the resource-form timeout. The crate `CHANGELOG.md`
and `README.md` carry the release notes and the `Sending requests`
paragraph.

Fork commit `a2a40de7`: corrects the `RNS/Link.py` line cites for the
receipt's progress bookkeeping in `destination/request/receipt.rs` and
`link_sections/pending_requests.rs` (`:1429` and `:1439`); doc comments only.

Fork commits `3805fe7f`, `3ed78582`, `415d67c8`, `afdf0f18`, `fe55cb71`
and `8909d956`:
request receipts and timeouts, the request clock as `RNS.RequestReceipt`
keeps it. The first moves `PendingRequest` and `ReceiptState` out of
`receipt.rs` with no behaviour change. The second anchors the clock: it
runs from the send for a request packet (`RNS/Link.py:1331-1334`) and from
`Delivered` for a request Resource (`RNS/Link.py:1370-1373`), so
`RequestReceipt::started_at` is an `Option` that is `None` until the
request Resource completes or a response is advertised
(`RNS/Link.py:1062-1063`); the watchdog never expires a `Receiving`
receipt (`RNS/Link.py:1389`), whose response Resource failing in transfer
fails it with the new `RequestError::Receive`; a receipt that fails while
a response Resource is inbound cancels that Resource (`RNS/Link.py:1435`)
and sends the receiver cancel only on an `Active` link
(`RNS/Resource.py:1111-1116`); `Transport::stop` fails every pending
receipt `LinkClosed`; a packet response sets both response sizes to the
packed body length (`RNS/Link.py:1016-1017`) and a split response sets
`response_size` once and sums `response_transfer_size` over its segments
(`RNS/Link.py:1057-1061`); response metadata gets the frame depth check.
It also adds the unit-test files `request/receipt_tests.rs`,
`link_sections/pending_requests_tests.rs` and
`resource/tests_timeouts_lifecycle.rs`, and the fixture constructors
`loopback_link_handles_with_mtu` in
`tests_parts/two_transport_loopback_lifecycle.rs` and
`loopback_request_pair_with_mtu` in
`tests_parts/two_transport_loopback_requests.rs`, which build a loopback
pair over interfaces of a given MTU; the MTU-less helpers delegate to them.
The third routes the Resource outcomes the periodic workers drain to the
owning link's pending table, so a request Resource that exhausts its
retries fails `Send` and a response Resource whose receiver gives up fails
`Receive`. The fourth and fifth add the loopback and black-box tests; the
sixth corrects a helper's doc comment in the loopback tests. The file
sites below describe the combined result.
Upstream sites:
`destination/request/receipt_pending.rs` (new, declared by
`request/mod.rs`) carries `PendingRequest`, whose `deadline` is `None`
without a running clock or when the timeout does not fit an `Instant`,
and `ReceiptState`; `receipt.rs` keeps the public types, adds `Receive`,
makes `started_at` an `Option`, has `status` agree with a concluded
`response`, has `subscribe` report only the moves after the call and
walks response metadata with `frame::validate` before decoding it.
`link_sections/pending_requests.rs` hands back the response Resource
segment a failed entry was receiving from `fail_pending_request`,
`fail_all_pending_requests`, `insert_pending_request` (which fails a
displaced entry `Send`) and `note_request_resource_outcome` (which fails
a receipt `Receive` on its response Resource's `InboundFailed`), and
drops `pending_response_limits` entries with every failed entry, while
its expiry and earliest-deadline methods skip entries with no running
clock; `next_watchdog_deadline.rs` clears that table in `restart` and
`finalize_local_close`; the `Response` arm in `link_sections/new.rs`
hands the packed body length to `ResponseArrival::Packet`.
`resource/manager_cleanup.rs` adds `ResourceManager::cancel_incoming`.
`transport/resource_wire.rs` folds
`advertisement_reject` into `receiver_cancel`, cancels the inbound
response of every receipt it fails once the link guard is gone, and adds
`note_resource_events_on_links`, which `transport/jobs.rs` and
`jobs_parts/link_maintenance.rs` call before publishing the events their
drains produce. `transport/lifecycle.rs` adds
`fail_pending_requests_on_stop`; `transport_sections/request.rs` re-checks
the link is `Active` where the resource form registers its receipt and
cancels a displaced receipt's inbound response. Tests:
`request/receipt_tests.rs`, `link_sections/pending_requests_tests.rs` and
`resource/tests_timeouts_lifecycle.rs` (unit), the extended
`two_transport_loopback_requests_receipt.rs` and
`two_transport_loopback_requests_receipt_timeouts.rs`, the new
`two_transport_loopback_requests_receipt_probe.rs` (one more `include!` in
`transport/tests.rs`) and the black-box `tests/request_receipt_api.rs`.
The release notes for these commits are fork commit `10dc355e`, below.

Fork commit `10dc355e`: release notes for the request clock. The crate
`CHANGELOG.md` `Transport::request` bullet states what the receipt
exposes after the clock amendment (`started_at()` as an `Option` anchored
per request form, both response sizes for a packet response and summed
across a split one, cumulative `progress()`, the full `RequestError` set
with `Receive`, the `Stale` link refusal) and its cites move to
`RNS/Link.py:473-510`, `:1311-1500` and `:874-876`; the `Changed` bullet
on the request timeout is rewritten around the divergence from Python's
`DELIVERED` guard. The `README.md` `Sending requests` paragraph carries
the same clock rule and the `Rejected`, `Send`, `Receive` and `Stale`
outcomes, its snippet uses the crate `rmpv` re-export, and the responder
section says a response Resource resolves the requester's
`RequestReceipt` and an oversize request Resource reads
`RequestError::Rejected` on it.

Fork commit `642dfc2b`: a receipt is marked `Receiving` only for an
admitted response advertisement. The transport marked it as soon as the
advertisement passed the size check, before the ResourceManager had seen
it, so an advertisement the manager drops (inbound caps, an out-of-order
or duplicate segment, a receiver build error) left the receipt
`Receiving` with no deadline and no Resource whose failure could fail
it, and a routine advertisement retry over-counted
`response_transfer_size`.
Upstream sites:
`resource/manager_cleanup.rs` adds `ResourceManager::has_active_receiver`.
`transport/resource_wire.rs` marks the receipt `Receiving` after
`handle_packet_into_with_mtu` returns, gated on that method
(`RNS/Link.py:1055-1064` touches the receipt only once `Resource.accept`
returned one), re-drains the manager's events after the cancels it queues
in both `handle_link_resource_packet` and `handle_resource_proof`, so a
cancelled receiver's `InboundFailed` is published with the batch that
caused it, and logs a response advertisement whose `request_id` has the
wrong length. `request/receipt_pending.rs` has
`PendingRequest::mark_receiving` ignore a repeat of the segment in flight
(`RNS/Resource.py:594-598`, `:238-240`). `request/receipt.rs` has
`status` and `concluded_at` conclude `LinkClosed` through the new private
`outcome` when the entry is gone, makes `RESPONSE_GRACE` `pub(crate)`,
and widens the rustdoc on `RequestError::Oversize` (`RNS/Link.py:1017`,
`:876`, `:1408`), `RequestError::Send` and `ResponseArrival::Resource`
(`RNS/Link.py:897-912`). `link_sections/new.rs` and
`link_sections/pending_requests.rs` `debug_assert!` that the
`fail_pending_request` result they discard is `None`;
`link_sections/next_watchdog_deadline.rs` gives `restart` the comment
`finalize_local_close` had; `transport_sections/request.rs` removes the
pending entry after a failed send only when `registered.is_some()`;
`transport/lifecycle.rs` describes the receipt sweep of `stop` as
outside its 5 s budget. Tests: `request/receipt_tests.rs`, whose two
async tests carry the `await_holding_invalid_type` deny, pins a repeated
advertisement counting `t` once and `status()` and `concluded_at()`
concluding a vanished entry on their own;
`resource/tests_timeouts_lifecycle.rs` pins `has_active_receiver` for a
dropped and an admitted advertisement.

Fork commit `7ce1601c`: the `Receiving` loopback tests stall
mid-transfer, and the advertised sizes are pinned exactly.
`two_transport_loopback_requests_receipt_timeouts.rs`: the tests that
stall or drop a response Resource while the receipt reads `Receiving`
run their pair over `LEGACY_MTU`, where the 512 KiB body is about 1100
parts rather than three, so the stall lands with most of the transfer
still to come; the outlasts-the-timeout test is back on the
`current_thread` runtime; `assert_times_out` measures from a
`std::time::Instant` and the resource-form test hands it the receipt's
own `started_at()` rather than the observed `Delivered` instant; the
fixture reads `RESPONSE_GRACE` in place of the `11_250` literal.
`two_transport_loopback_requests_receipt.rs` pins `response_size()` to
the length of the `ResponseFrame` envelope and `response_transfer_size()`
to the `total_bytes` of the receiver's `Progress` events
(`RNS/Link.py:1057-1061`), in place of the `is_some()` and
`> expected.len()` checks.
`two_transport_loopback_requests_receipt_probe.rs` drops its
`DEFAULT_TIMEOUT_BASE` copy for `RESPONSE_GRACE`, which `request/mod.rs`
re-exports under `cfg(test)`.
`two_transport_loopback_requests_receipt_probe2.rs` (new, the fourth
`include!` line this patch adds to `transport/tests.rs`, the
sixty-fourth in the file) pins the usage patterns: a `Duration::MAX`
timeout never expires across two link checks and leaves the link
answering until a close ends the receipt `LinkClosed`; a timed-out
receipt leaves the request beside it and the one after it `Ready` and
the link `Active`, and re-reads `Timeout`; a link that closes from the
requester's side while a response Resource is inbound, over `LEGACY_MTU`
with the responder stalled, fails the receipt `LinkClosed`, not `Receive`
(`RNS/Link.py:1435`); and a response that resolved a receipt in-path
still posts `LinkEvent::Data(Response)` and `ResourceEventKind::Complete`
with `is_response` and the request id.

Fork commit `40409738`: the receipt sweep of `Transport::stop` shares the
stop budget, and `RequestOptions` keeps its getters in the crate. The
sweep ran after the 5 s budget with unbounded handler and link locks, so
a link whose lock was held elsewhere held `stop` open indefinitely.
Upstream sites: `transport/lifecycle.rs` passes the `deadline` of `stop`
into `fail_pending_requests_on_stop`, where every lock waits with
`time::timeout_at` on it: a handler lock that does not come skips the
sweep, or the cancels and the publish, a link lock that does not come
skips that link, each with a `[tp]` warning; `STOP_BUDGET` is
`pub(super)`, and the `stop` rustdoc says the interface wait, the
management wait and the sweep share one budget. tokio's `Timeout` polls
the lock before the deadline, so an uncontended lock is still taken once
the budget is spent. `request/receipt.rs` makes `max_response_size()`
`pub(crate)` and removes the unused `timeout()` getter, so the private
fields and the `with_*` builders are the public surface. Tests:
`two_transport_loopback_requests_receipt_stop.rs` (new, one more
`include!` line in `transport/tests.rs`) holds the connector's link lock
on another thread across `stop` and pins that `stop` returns within the
budget plus slack, leaves the held link's receipt `Sent`, and that the
receipt concludes `LinkClosed` once the lock is released and the
transport dropped; `tests/request_receipt_api.rs` pins the builder chain
and the `Clone + Default + Debug` bounds in place of the getters;
`request/receipt_tests.rs` reads the override through
`timeout_for_rtt`.

Fork commit `2f2c11c7`: a locally cancelled request Resource fails its
receipt `Send`, and the admitted-advertisement gate is keyed by request.
`Link::note_request_resource_outcome` treated `OutboundCancelled` as no
outcome, so a request Resource cancelled through
`Transport::cancel_resource` left its receipt `Sent` with no clock until
the link closed; `ResourceManager::has_active_receiver` was keyed by
segment hash alone, so a responder re-advertising an active segment
under another request id would have marked that other receipt
`Receiving` with nothing to ever fail it. Upstream sites:
`link_sections/pending_requests.rs` maps `OutboundCancelled` to
`RequestError::Send` (`RNS/Link.py:1377-1385` fails the receipt for
every Resource status but complete) and logs at debug the cause
`PendingRequest::resolve` hands back for a response that did not decode;
`transport_sections/reset_out_link.rs` has `cancel_resource` route the
manager's events through the link under the handler-then-link lock order
before publishing; `resource/manager_cleanup.rs`
gives `has_active_receiver` the link id and request id and compares them
with the receiver's, and makes it and `cancel_incoming` `pub(crate)`;
`transport/resource_wire.rs` passes `link.id()` and the request id bytes.
`request/receipt.rs` adds the `pub(crate)` `ResponseDecodeFailure` enum
(`Frame`, `Metadata`, `MetadataRead`, `MetadataTrailing`) that
`ResponseArrival::decode` returns and widens the `RequestError::Send`
rustdoc; `request/receipt_pending.rs` has `resolve` conclude `Decode` and
return the cause, and its `mark_delivered` rustdoc records that a receipt
already `Receiving` keeps its state where `RNS/Link.py:1372` sets
`DELIVERED`. `link_sections/next_watchdog_deadline.rs` and
`link_sections/new.rs` say a receiver left inbound fails on its own retry
limit (`RNS/Resource.py:1111`); the oversize response gate cite in
`two_transport_loopback_requests_receipt_probe.rs` is
`RNS/Link.py:1048-1053`. Tests: `link_sections/pending_requests_tests.rs`
pins the cancel failing `Send` and leaving an unrelated entry `Sent`;
`request/receipt_tests.rs` pins `mark_delivered` after `mark_receiving`
changing nothing, a non-envelope response failing `Decode` with a
`Frame` cause, and the depth refusal as a `Metadata` cause;
`resource/tests_timeouts_lifecycle.rs` pins `has_active_receiver` false
for another request id and for another link.

Fork commit `140a4fd2`: the dropped-advertisement probe and the README
usage tests. `two_transport_loopback_requests_receipt_probe3.rs` (new,
one more `include!` line in `transport/tests.rs`) injects a response
advertisement the ResourceManager refuses, a part count over the inbound
cap, for a pending receipt and pins that the receipt stays `Sent` with
no sizes and its clock running, then fails `Timeout`
(`RNS/Link.py:1055-1064`), and that the link keeps answering.
`tests/request_receipt_readme.rs` (new) drives the README's handler and
request snippets verbatim from outside the crate over a loopback TCP
pair: a packet-form request goes `Sent` to `Ready` without `Delivered`,
a response over the link MDU arrives as a Resource through `Receiving`,
a closed link fails its receipt `LinkClosed` and refuses the next
request with `RnsError::ConnectionError`, and `Transport::stop` fails
every pending receipt on every link whatever state it is in.

Fork commit `3035e470`: release notes for the stop budget, the cancel
outcome and the keyed gate. The crate `CHANGELOG.md` says `started_at()`
of a request Resource starts when a response advertisement is admitted,
adds `RNS/Link.py:1048-1053` to the `Oversize` cite, names the local
cancel under `Send`, the shared 5 s budget and the held-link skip under
`Transport::stop`, and the request id and link in the admitted gate. The
`README.md` `Sending requests` paragraph says a request Resource cancelled
through `Transport::cancel_resource` fails `Send` and that
`Transport::stop()` fails every pending receipt within its budget.

Fork commit `8a8c7a4e`: a request Resource cancelled while its receipt is
already `Receiving` cancels the response inbound for it. The request
Resource stays in the manager's outgoing table until its proof arrives,
and a response advertisement admitted ahead of a lost or late proof
already moves the receipt to `Receiving`, so `Transport::cancel_resource`
could fail a receipt whose response receiver was running and leave that
receiver in place. Upstream site: `transport_sections/reset_out_link.rs`
has `cancel_resource` collect the segments
`Link::note_request_resource_outcome` hands back under the lock scope and
pass them to `cancel_inbound_responses` once both guards are gone, so the
receiver is dropped and, on an active link, the peer is sent a receiver
cancel (`RNS/Link.py:1435`, `RNS/Resource.py:1111-1116`). Tests:
`link_sections/pending_requests_tests.rs` pins `OutboundCancelled` for an
entry already `Receiving` failing it `Send` and naming the segment in
flight.

Fork commit `6a0fc9cb`: the cancelled-request probe adopted and the receipt
fixtures tidied. `two_transport_loopback_requests_receipt_probe4.rs` (new,
one more `include!` line in `transport/tests.rs`) cancels a request
Resource through `Transport::cancel_resource` while the responder is
stalled and pins the receipt failing `Send` on every clone with no clock
started and no sizes, the `OutboundCancelled` event for the hash, a cancel
naming nothing in flight leaving the receipt as it was, a second cancel of
the same hash finding nothing, and the link answering afterwards.
`resource.rs` makes `FLAG_RESPONSE` `pub(crate)` and
`two_transport_loopback_requests_receipt_probe3.rs` reads it instead of
its own copy; `two_transport_loopback_requests_receipt_stop.rs` spells its
link-drop bound as `LOOPBACK_TIMEOUT`, says what the holder's `Err` means
and pins `stop` returning no earlier than the budget;
`two_transport_loopback_requests_receipt_probe.rs` drops two asserts the
surrounding `timeout` and the `expected` bound already carry;
`resource/tests_timeouts_lifecycle.rs` sizes its request ids by
`ADDRESS_HASH_SIZE`; the `tests/request_receipt_api.rs` header claims
only what it pins. The `RNS/Link.py` failure-branch cite is `:1377-1385`
in `link_sections/pending_requests_tests.rs` and the crate `CHANGELOG.md`.

Fork commit `bbd34e72`: the receiver-drop comments say which close path
they belong to, and `resolve` is `#[must_use]`.
`link_sections/next_watchdog_deadline.rs` had the two sentences crossed:
`finalize_local_close` now says the transport drops the link's receivers
with its state on the next link check, and `restart()` that the link
stays so a receiver left inbound fails on its own retry limit;
`link_sections/new.rs` keeps only the sentence about the id changing
below. `request/receipt_pending.rs` marks `PendingRequest::resolve`
`#[must_use]`, the cause being for the caller to log, and
`request/receipt_tests.rs` asserts the `Ready` path hands back `None`;
`request/receipt.rs` records that `MetadataRead` and `MetadataTrailing`
are defence in depth behind the walker, kept without a synthetic pin.

Fork commit `114dbe1c`: the receipt re-read probe adopted, and what a
dropped sender does to a subscriber.
`two_transport_loopback_requests_receipt_probe5.rs` (new, one more
`include!` line in `transport/tests.rs`) pins `response()` as a read that
returns the same body or the same failure on every repeat, on the same
clone or on one taken after the conclusion, with `concluded_at()`
unmoved; a subscriber taken after the conclusion reading the final status
and being reported no change; and a receipt every clone of which is
dropped before the response arrives leaving the link answering the next
request in both forms: in packet form its response still reaches the
link's broadcast, in resource form the responder still serves the request
under the id the receipt reported (the response Resource's own arrival on
the broadcast is pinned by `6f8cba34` below). Upstream site:
`request/receipt.rs` has `subscribe()` say that a link which goes away
without concluding the request drops the sender, so `changed()` returns
an error rather than a `Failed` change and `borrow()` keeps the last
status, with `status()` and `response()` concluding the receipt
`LinkClosed`, and the `ResponseDecodeFailure` doc drops its
review-process clause; `request/receipt_tests.rs` binds its shallow metadata
vector mutable in one step. The crate `CHANGELOG.md` names the fixture
in the `### Added` pin clause and `probe4` and `pending_requests_tests.rs`
in the `### Changed` one.

Fork commit `6f8cba34`: the vanished-link subscriber probe adopted, and
dropping a receipt said to cancel nothing.
`two_transport_loopback_requests_receipt_probe6.rs` (new, one more
`include!` line in `transport/tests.rs`) pins what a `subscribe()`
receiver sees when the link goes away without concluding the request,
held through `Transport::stop` the way the stop fixture does and dropped
afterwards: `changed()` errors out rather than reporting a `Failed`
change, `borrow()` keeps the last status the link published, `Sent` for
a packet-form receipt and `Delivered` for a resource-form one, and
`status()`, `concluded_at()` and `response()` conclude the receipt
`LinkClosed` on either clone without moving any subscriber.
`two_transport_loopback_requests_receipt_probe5.rs` has its dropped
resource-form receipt's response observed on `resource_events()` as a
`Complete` with `is_response` and the dropped id, carrying the echoed
envelope; its late subscriber asserts that the conclusion dropped the
sender (`changed()` is `Err` at once); its one-tick bound is
`one_tick_bound()`. Upstream site: `request/receipt.rs` has `subscribe()`
say the sender is dropped once the request concludes or the link goes
away unconcluded, and `RequestReceipt` say that dropping every clone
cancels nothing. The crate README says the same after its
`Sending requests` paragraph, and the crate `CHANGELOG.md` names the new
fixture in the `### Added` pin clause and the `*_with_mtu` constructors
in the `### Changed` one.

Fork commit `1ef4cddd`: the early-subscriber probe for a normal conclusion
adopted. `two_transport_loopback_requests_receipt_probe7.rs` (new, one
more `include!` line in `transport/tests.rs`) pins what a `subscribe()`
receiver taken before the request concludes sees once it does, as the
`subscribe()` doc says: the terminal status is reported as the last
change, then `changed()` returns an error rather than a further change,
`borrow()` keeps the terminal status, `has_changed()` keeps erroring, and
reading the receipt afterwards (`status()`, `response()`,
`concluded_at()`) on two clones moves nothing the receiver sees. Covered
for a packet-form `Ready`, a resource-form `Ready` that passed through
`Delivered`, and a `Timeout` failure, where a subscriber taken after the
failure reads `Failed` and no change. The crate `CHANGELOG.md` names the
fixture in the `### Added` pin clause.

Fork commit `f732e7d4`: the receiver-cancel helpers of
`transport/resource_wire.rs` (`receiver_cancel_packet`, `receiver_cancel`,
`cancel_inbound_response`, `note_resource_events_on_links`) move verbatim
to `transport/resource_wire_parts/cancel.rs`, an `include!`d part spliced
in at the same position, so `resource_wire.rs` stays under the 500-line
module cap once the response-size gate grows. No behaviour change.

Fork commit `abd9187d`: the `max_response_size` gate on a response
Resource reads the advertised data size `d` (`RNS/Link.py:1049`,
`RNS/Resource.py:1285-1287`) instead of the compressed transfer size
`t`, so a compressible response over the limit is refused however small
its transfer, and reads it at every segment advertisement without
spending it: `Link.pending_response_limits` becomes
`HashMap<Vec<u8>, Option<usize>>` (`Some` the limit the request went out
with, `None` a request sent without one), `Link::response_size_allowed`
reads an entry without removing it, and the entry goes when the response
resolves, fails or is refused; `take_response_limit_if_allowed` keeps its
one-shot shape for the packet-response path. A response advertisement
whose `q` names neither a pending receipt nor an entry recorded by the
new `Link::expect_response` is dropped before the ResourceManager, logged
at debug and not rejected, as Python's pending-request loop
(`RNS/Link.py:1046-1047`) falls through it;
`request_packet_with_max_response_size` and `send_request_resource*`
record their id so the responses they solicit are admitted, and the
record is dropped when the advertisement is not sent. Failing a receipt
that was receiving a response hands back
`InboundResponseHashes { segment, original }` (`request/receipt_pending.rs`)
instead of the bare segment hash, and
`ResourceManager::cancel_incoming_response` (`resource/manager_cleanup.rs`)
cancels whichever form the transfer is in: the live receiver under the
segment hash, or, between one segment's completion and the next admitted
advertisement, only the partial assembly under the original hash; the
peer is owed a receiver cancel only when a segment was in flight
(`resource_wire_parts/cancel.rs`, `transport_sections/request.rs`,
`transport/lifecycle.rs`). `SendPacketOutcome::is_sent` (`transport/mod.rs`)
replaces the same `matches!` in `delivery.rs`, `link_fanout.rs`,
`reset_out_link.rs`, `resource_reader.rs` and `request.rs`. New fixture
`two_transport_loopback_requests_resource_form_sizes.rs` (one `include!`
line in `transport/tests.rs`) pins the status order in all four
request/response form pairs, a three-segment response's sizes and
monotone progress, the zeros-body `Oversize` refusal by `d`, admission
within the limit by `d`, the silent unsolicited drop and a split response
admitted whole. `pending_requests_tests.rs` and `receipt_tests.rs` follow
the `InboundResponseHashes` shape and pin the per-advertisement gate; the
`two_transport_loopback_resources*.rs` fixtures that sent a bare response
now solicit it with a request Resource first. The crate README says what
`max_response_size` is measured against; the crate `CHANGELOG.md` gains
a `### Changed` clause naming every fixture above.

Fork commit `938d2852`: `pending_requests_tests.rs` pins `Failed(Decode)`
through `Link::resolve_pending_request`: a response that is not an
envelope fails its receipt `Decode`, the entry and its response size
limit go with it, and a second copy of the response finds nothing
waiting.

Fork commit `6b5e9a4e`: `OutboundRequestForm::Packet` in
`transport_sections/request.rs` holds its `Packet` behind a `Box`, as
`delivery.rs` and `resource/sender.rs` hold theirs, since carrying
`InboundResponseHashes` in `displaced` pushed the variant past clippy's
`large_enum_variant` threshold. No behaviour change.

Fork commit `9521e2c0`: a response Resource without metadata carries the
`[request_id, body]` envelope, and its advertisement's `q` chose the
receipt; Python reads the id out of the envelope and keys
`handle_response` on it (`RNS/Link.py:908-912`). `ResponseArrival::decode`
(`request/receipt.rs`) now takes the receipt's id from
`PendingRequest::resolve` (`request/receipt_pending.rs`) and, for that
form only, fails a mismatching envelope with the new
`ResponseDecodeFailure::RequestIdMismatch { expected, actual }`, which the
receipt reports as `Failed(Decode)` and `Link::resolve_pending_request`
logs with both ids. The packet form is keyed on its own envelope and the
file form has no envelope, so neither is checked. `receipt_tests.rs` pins
the mismatch and the match; the crate `CHANGELOG.md` names the mismatch
under `Decode`.

Fork commit `b8ec835a`: `RequestResponseData` (`request/receipt.rs`)
wraps its body in an `Arc`, so the clone `RequestReceipt::response` hands
every caller, and any clone of the result, shares one body instead of
copying a file response; `into_value` moves the body out of the last
handle and clones it out of a shared one. The three `#[allow(dead_code)]`
on `MIN_LINKS_CHECK_DELAY`, `link_check_delay_from_deadline` and
`next_link_check_delay` in `transport/jobs.rs` go: all three are live,
`jobs_parts/tests.rs` pins `link_check_delay_from_deadline` with
`MIN_LINKS_CHECK_DELAY` as one expected value, and `next_link_check_delay`
is reached only through the link check job. `receipt_tests.rs` pins the
sharing and both `into_value` paths; the crate `CHANGELOG.md` says the
handle is cheap.

Fork commit `8b7557bd`: new fixture
`two_transport_loopback_requests_errors.rs` (one `include!` line in
`transport/tests.rs`) pins `Transport::request` on a link the connector
knows but that is not `Active`: `RnsError::ConnectionError`, staged with
a `Pending` out-link toward a destination nobody serves, which stays in
the table for its establishment timeout where a `close()`d link is
removed by the link maintenance job within a second.
`two_transport_loopback_requests_receipt_stop.rs` gains a second connector
link to a sibling destination: through `Transport::stop` the held link's
receipt stays `Sent` while the other link's receipt concludes
`LinkClosed` inside `stop`. The displaced same-id case is not stageable
through `Transport::request` (the packet-form id is the hash of a freshly
encrypted packet and both forms pack the send time into the request) and
stays pinned at the link level in `pending_requests_tests.rs`. The crate
`CHANGELOG.md` names the new fixture in the receipts pin clause and says
the sweep skips only the held link.

Fork commit `f2ff9922`: every request packet the link sends solicits its
response, however it was built. The unsolicited-advertisement drop of
`abd9187d` admitted a response Resource only when its `q` named a pending
receipt or an entry written by `Link::expect_response`, and only
`request_packet_with_max_response_size`, `set_response_size_limit` and
`send_request_resource*` wrote one, so a response too large for a packet
to a request built with the public `Link::request_packet` was dropped.
`TransportHandler::note_link_packet_sent` (`transport/handler.rs`), which
already locks the link for every outbound link packet, records the
truncated packet hash of a `Request`-context packet through the new
`Link::note_request_sent` (`link_sections/response_packet.rs`), an entry
that never overwrites a limit recorded before the send
(`RNS/Link.py:473-510`, `:1365`). The `requests`, `requests_probe` and
`requests_routing` fixtures go back to the bare `request_packet` builder,
leaving them as they were before `abd9187d`, and
`two_transport_loopback_requests_resource_form_sizes.rs` gains
`..._sizes_bare_request_packet_solicits_its_response`. The crate README
and `CHANGELOG.md` say what solicits a response.

Fork commit `60cb3755`: `send_request_as_resource`
(`transport_sections/request.rs`) calls `Link::expect_response`
unconditionally, so a request sent without a limit under an id a
displaced entry recorded one for does not inherit it;
`Link::fail_pending_request` (`link_sections/pending_requests.rs`) drops
the response size limit before the receipt lookup, so a limit with no
receipt under the id goes too, and the `clear_response_size_limit` in
the `Oversize` branch of `transport/resource_wire.rs` stays for a
`send_request_resource*` id of another length.
`ResourceManager::cancel_incoming_response` (`resource/manager_cleanup.rs`)
takes the link id the hashes came from and fails a receiver or a partial
assembly only when it belongs to that link; `resource_wire_parts/cancel.rs`,
`transport_sections/request.rs` and the receipt sweep in
`transport/lifecycle.rs` pass it. `PendingRequest::fail`
(`request/receipt_pending.rs`) and `Link::fail_pending_request`,
`fail_all_pending_requests` and `note_request_resource_outcome` are
`#[must_use]`; the close and restart paths of `link_sections/new.rs` and
`next_watchdog_deadline.rs`, which hold the link alone, go through the
new `Link::abandon_pending_requests`, which logs the response Resources
left inbound. `PendingRequest::resolve` records that the packet-form
sizes diverge from Python's `len(packb(response)) - 2`
(`RNS/Link.py:1016-1017`) by two bytes. `resource/tests_timeouts_lifecycle.rs`
pins the link-scoped cancel; `pending_requests_tests.rs` and
`receipt_tests.rs` assert the results they discarded.

Fork commit `e28c5a03`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe.rs` (one
`include!` line in `transport/tests.rs`) pins, on the response Resource
path, a hand-built envelope naming another request failing the receipt
`Decode` with no reject on the wire and one naming the receipt resolving
it, every `response()` handle sharing one body, a response advertised
under the id of a resolved receipt dropped as unsolicited, and a
packet-form request whose Resource response is over `max_response_size`
failing `Oversize` while the responder sees `OutboundRejected`. The crate
`CHANGELOG.md` names it in the receipts and the `max_response_size` gate
pin clauses.

Fork commit `1da7243b`: formatting only, `rustfmt` run over
`two_transport_loopback_requests_resource_form_sizes.rs`, which is
`include!`d into `transport/tests.rs` and so is never seen by `cargo fmt`;
six hunks: four lines ran past the 100-column width and two took
rustfmt's preferred shape.

Fork commit `7aaf7a50`: an over-limit response packet for a receipt
already receiving a response Resource fails it `Oversize` and cancels
that Resource with a receiver cancel to the peer (`RNS/Link.py:1435`);
the Response branch of `Link::handle_packet` (`link_sections/new.rs`)
had asserted that nothing was inbound, a premise the non-consuming gate
of `abd9187d` broke. `handle_packet` holds the link alone and its
public `LinkHandleResult` is unchanged, so the hashes queue on a new
private `Link::owed_response_cancels` (`linkhandleresult.rs`,
initialised in `new.rs` and `new_from_request.rs`), drained by
`Link::take_owed_response_cancels` (`pending_requests.rs`);
`transport/wire.rs` drains it after each `handle_packet` call and, once
the proofs are sent, re-locks each link to run
`resource_wire::cancel_inbound_response` (`resource_wire_parts/cancel.rs`,
now `pub(super)`), publishes the resource events and sends the cancels.
`pending_requests_tests.rs` drives the over-limit packet from the peer
link through `handle_packet`; the new fixture
`two_transport_loopback_requests_resource_form_sizes_cancel.rs` (one
`include!` line in `transport/tests.rs`) admits an unbacked response
advertisement, sends the oversize packet from the listener's in-link
and counts one receiver cancel on the listener tap. Also:
`SendPacketOutcome::is_sent` (`transport/mod.rs`) and
`Link::insert_pending_request` are `#[must_use]`;
`Link::note_request_sent` (`link_sections/response_packet.rs`) is
`pub(crate)`; the rustdoc of `request_packet_with_max_response_size` no
longer says a `request_packet` requester's response is dropped; the
send seam in `transport/handler.rs` cites `RNS/Link.py:473-510`; the
gate test pins that `note_request_sent` keeps a prior limit. The crate
`CHANGELOG.md` gains the cancel clause and an `is_sent` bullet.

Fork commit `f575a790`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe2.rs` (one
`include!` line in `transport/tests.rs`) pins the solicited-response
marker from the consumer's side: a bare request packet sent through
`send_packet_broadcast_with_trace` is answered by a Resource response,
`request_packet_with_max_response_size` refuses `d` over its limit and
admits `d` at the limit and any `d` without one, and a receipt and a
bare request packet interleaved on one link each get their own response.
The header of `two_transport_loopback_requests_resource_form_sizes_probe.rs`
names the divergence its first test pins: Python resolves the receipt
the envelope's id names and leaves `q`'s receipt pending
(`RNS/Link.py:908-912`); here the two must agree or `q`'s receipt fails
`Decode`. The crate `CHANGELOG.md` names the fixture in the
`max_response_size` gate pin clause.

Fork commit `ad9f6b8a`: new fixture
`two_transport_loopback_requests_resource_form_sizes_cancel_probe.rs`
(one `include!` line in `transport/tests.rs`) pins the packet-form
Response arm of a receipt already receiving a response Resource from
three sides: an in-limit packet resolves it `Ready` with the packed
length as its size and no receiver cancel leaves; an oversize packet
fails only the receipt it names, leaves a second receiving receipt on
the same link untouched and sends exactly one receiver cancel; an
oversize packet for a receipt still `Sent` fails it `Oversize` and owes
no cancel. The second test panicked on the assertion `7aaf7a50`
replaced. The crate `CHANGELOG.md` names the fixture in the receipts
`Changed` pin clause.

Fork commits `0d4c9342` and `8eebdfab`: the solicited-response record
gets a lifetime. `Link::pending_response_limits`
(`link_parts/linkhandleresult.rs`) is keyed as before but its value is
the new crate-private `PendingResponseLimit { limit, expires_at }`;
`expect_response` and `note_request_sent`
(`link_sections/response_packet.rs`) stamp `expires_at` with the default
request timeout (`RequestOptions::default().timeout_for_rtt(Link::rtt())`,
`RNS/Link.py:491`) from now, the send refreshing the stamp of a limit
recorded before it, and the three readers read `.limit`.
`Link::expire_pending_requests` (`link_sections/pending_requests.rs`)
prunes an entry past its stamp unless a live receipt owns the id, and
`earliest_pending_request_deadline` folds the unowned stamps in so the
watchdog wakes for them; a receipt's entry still goes with the receipt.
Python's record is the `RequestReceipt`, pruned by its own timeout job
when `DELIVERED` (`RNS/Link.py:1397-1405`). `module_prelude.rs` imports
`RequestOptions`.
`pending_requests_tests.rs` pins a bare-send record and a
`send_request_resource*` record gone after the timeout while a `Sent`
and a `Receiving` receipt keep theirs. `8eebdfab` rewords the field doc.
The crate `CHANGELOG.md` gains the lifetime sentence in the
`max_response_size` gate bullet.

Fork commit `181c4a27`: `Link::resolve_pending_request`
(`link_sections/pending_requests.rs`) measures an assembled response
Resource against the limit the request went out with once more, metadata
excluded, and fails the receipt `Oversize` when it is over, returning the
segment it was receiving like the sibling failers (`#[must_use]`); the
advertised `d` the gate read was the peer's claim, and an uncompressed
response carries up to `t` bytes. Python trusts the advertisement
(`RNS/Link.py:1049`). `transport/resource_wire.rs` routes the returned
hashes through `cancel_inbound_response`; `link_sections/new.rs` extends
`owed_response_cancels` from the Response packet arm's result.
`pending_requests_tests.rs` pins a `d = 10` advertisement whose assembled
envelope is 2000 bytes against a 1024 limit, and an envelope of exactly
1024 bytes admitted. The crate `CHANGELOG.md` gains the sentence in the
`max_response_size` gate bullet.

Fork commit `ca4d1aa4`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe3.rs` (one
`include!` line in `transport/tests.rs`) pins the packet-form limit as
inclusive of the `response_size()` an unlimited request reports, three
Resource responses in flight on one link each under their own limit all
resolving `Ready`, and one refused response leaving its two neighbours
and the link intact with the same body admitted again under a covering
limit. The crate `CHANGELOG.md` names the fixture in the
`max_response_size` gate pin clause.

Fork commits `6b3ab18e` and `bb8a94ad`: `RequestResponseData::into_value`
(`destination/request/receipt.rs`) returns `None` for a file response
before touching the `Arc`; the two `[resource-diag]` lines
`drop_unsolicited_response_advertisement` and
`response_advertisement_request_id_len` (`transport/resource_wire.rs`)
carry `node=`; `transport/handler.rs` and
`link_sections/response_packet.rs` derive the request id through
`RequestId::from_packet_hash`; `resource/tests_timeouts_lifecycle.rs`
pins `cancel_incoming_response` for a live receiver (another link's
cancel is a no-op, its own link's drops it and owes one receiver cancel);
`two_transport_loopback_resources_reject_response.rs` sends its bounded
request under a 19-byte id so the non-`RequestId` clear arm in
`resource_wire.rs` is reached; the
`two_transport_loopback_requests_resource_form_sizes_probe2.rs` header
names `send_prepared_packet_broadcast_with_trace` as the seam the marker
does not see. `bb8a94ad` rewords the crate README on the `Oversize`
paths and the not-`Active` refusal and adds the crate `CHANGELOG.md`
sentence on an in-limit response packet for a receipt already receiving
a response Resource (`RNS/Link.py:873`, `:1437-1443`).

Fork commit `d042612c`: the rustdoc of
`request_packet_with_max_response_size` names the crate-private
`Link::note_request_sent` in a code span instead of an intra-doc link.

Fork commit `e5183c64`: the receipt-less solicited-response record
follows a receipt's lifetime. `PendingResponseLimit`
(`link_parts/linkhandleresult.rs`) carries `clock: RecordClock` and
`request_resource: Option<Hash>` in place of `expires_at`; the new
crate-private `enum RecordClock { Expires(Instant),
Receiving(InboundResponseHashes), Unarmed }` with `has_run_out(now)`
runs from the send for a request packet and from the request Resource's
`OutboundComplete` for the resource form (`RNS/Link.py:1370-1373`),
stops while a response Resource is inbound (`:1389` never times out
`RECEIVING`), and only a run-out `Expires` entry is pruned
(`:1397-1405`, a `DELIVERED` receipt past its timeout). In
`link_sections/response_packet.rs`, `expect_response` arms `Expires`,
the new crate-private `expect_response_to_resource(request_id, limit,
request_resource)` leaves `Unarmed`, `note_request_sent` re-arms an
existing entry and keeps its limit, `pending_response_expiry` returns
the `RecordClock`, and `response_size_allowed` returns `None` for an
entry whose clock ran out ahead of the watchdog. In
`link_sections/pending_requests.rs`,
`mark_pending_request_receiving(&[u8], &ResourceAdvertisement)` takes
the receipt when one exists and otherwise moves the entry to
`Receiving`; `note_request_resource_outcome` clears a `Receiving` entry
on `InboundFailed` by its original hash and arms (`OutboundComplete`)
or drops (`OutboundRejected`, `OutboundFailed`, `OutboundCancelled`) an
entry by its request Resource hash; `expire_pending_requests` prunes
only run-out `Expires` entries and `earliest_pending_request_deadline`
folds only unowned `Expires` stamps. `transport/resource_wire.rs`
carries `(Vec<u8>, ResourceAdvertisement)` for any admitted id into the
receiving hook, not only a 16-byte one;
`transport_sections/reset_out_link.rs` has
`send_request_resource_with_max_response_size` record through
`expect_response_to_resource` with the tracked hash. The four parity
glosses that cited `RNS/Link.py:1398-1411` now state the rule against
`:1397-1405`, `:1389` and `:1370-1373`. `pending_requests_tests.rs`
pins an entry without a receipt held while its response is inbound, a
resource-form entry armed by its request Resource, a run-out clock
admitting nothing until the send restarts it, and the reworded expiry
on the default request timeout. The crate `CHANGELOG.md` restates the
record's lifetime in the `max_response_size` gate bullet.

Fork commit `64d49999`: new fixture
`two_transport_loopback_resources_receipt_less_receiving.rs` (one
`include!` line in `transport/tests.rs`) solicits a response under a
17-byte id over `LEGACY_MTU`, answers with the two-segment body
`two_transport_loopback_resources_two_segments` sends, and stalls the
listener for the default request timeout plus margin once the first
`Progress` has landed, so the second segment's advertisement follows
the deadline a running clock would have set at delivery; both segments
must still assemble. On 32a35552 the receiver timed out waiting for
`Complete`.
`two_transport_loopback_resources_retries.rs` gains
`stall_transport_for(transport, Duration)`, with `stall_transport`
delegating under `RETRY_STALL`. The crate `CHANGELOG.md` names the
fixture in the `max_response_size` gate pin clause.

Fork commit `08794d16`: the legacy `Err(_)` arm of the response
`Complete` in `transport/resource_wire.rs` measures an assembled
response to a `send_request_resource*` id of another length against the
limit the request went out with, as `resolve_pending_request` does for
a receipt: it reads `response_size_limit`, calls
`take_response_limit_if_allowed(request_id, complete.data.len())`,
which drops the entry either way, warns when over and records the event
index in `suppressed`, and those indices are removed from `events`
before `publish_resource_events`. The Resource is already assembled and
gone from the ResourceManager, so the withheld event is the failure and
no cancel is owed. `pending_requests_tests.rs` pins the verdict and the
removal for a 17-byte id over its limit. The crate `CHANGELOG.md` gains
the sentence in the `max_response_size` gate bullet.

Fork commit `f7922574`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe4.rs` (one
`include!` line in `transport/tests.rs`) pins the receipt-less record's
lifetime as a slow responder sees it: a bare request packet answered
halfway through the default request timeout is admitted while one
answered past it is dropped without a reject, a receipt-owned record
outlives the default timeout, and `into_value` of a file response is
`None` on every handle. The expiry test anchors its wait at the legacy
request Resource's `OutboundComplete` on the connector, so it covers
the packet record's clock from the send and the Resource record's from
delivery. The crate `CHANGELOG.md` names the fixture in the
`max_response_size` gate pin clause.

Fork commit `8549dd6f`: the reject test in
`two_transport_loopback_resources_reject_response.rs` sends a second
response under the rejected id before its recovery block and pins that
the reject cleared the requester's record: no `Complete` reaches the
requester within `RESOURCE_SETTLE` and no receiver cancel lands on the
listener's interface tap. The
`two_transport_loopback_requests_resource_form_sizes_probe3.rs` header
drops the claim that its retry observes a leftover limit (the retry is
keyed by a fresh id) and its two helpers carry the `sizes_probe3_`
prefix. `request/receipt_tests.rs` renames
`into_value_moves_the_body_out_of_a_shared_handle_too` to
`into_value_clones_out_of_a_shared_handle_and_moves_out_of_the_last`.
The crate `CHANGELOG.md` names the second-response drop in the
`max_response_size` gate pin clause.

Fork commit `b836157a`: the crate README names the three `Oversize`
paths (a response Resource refused at its advertisement, a response
packet dropped, a response Resource failed after it assembles over the
limit) and states how long a solicitation lasts. The
`two_transport_loopback_requests_resource_form_sizes_probe2.rs` header
names the mechanism that keeps
`send_prepared_packet_broadcast_with_trace` out of the record: it hands
the packet to the interface manager and never passes
`TransportHandler::send`. Comments: the receipt arm in
`transport/resource_wire.rs` says why its cancel call cancels nothing,
the Response arm in `link_sections/new.rs` says why only its `Oversize`
branch can owe one, and the initiator retry test in
`two_transport_loopback_resources_retries.rs` says why `RETRY_STALL`
leaves the record armed. `rustfmt` also reflowed one pre-existing line
in `new.rs`.

Fork commit `30f98996`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe5.rs` (one
`include!` line in `transport/tests.rs`) pins the end of a request
record's life and a response Resource whose advertised `d` was a lie: a
response admitted on an advertised size under the receipt's bound and
assembled over it fails the receipt `Oversize`; a completed and a
remotely cancelled response each end a receipt-less
`send_request_resource` record, so a second response under the id is
dropped without a reject while a fresh request on the link is still
answered; a bare `request_packet` record ends the same way on
completion; and the legacy-id limit is inclusive, a response of exactly
the limit admitted at its advertisement and delivered after assembly
while one byte more is refused at the advertisement with
`OutboundRejected` on the responder. The crate `CHANGELOG.md` names the
fixture in the `max_response_size` gate pin clause.

Fork commit `55736b0b`: the response `Complete` arm in
`transport/resource_wire.rs` measures the assembled response against the
record's limit before the id-length split, so the `Complete` for a
receipt-owned or a receipt-less 16-byte id over its limit is withheld
from `resource_events()` as the legacy-length id's already was; the warn
moves with the measurement, the `Err(_)` arm keeps only its
`take_response_limit_if_allowed` call, and
`Link::resolve_pending_request` (`link_sections/pending_requests.rs`)
logs the same case at debug. The probe5 `Oversize` test now also asserts
that no `Complete` for the receipt's id reaches the connector's
`resource_events()`. New `response_packet_tests.rs` (one `include!` line
in `link_parts/link.rs`, since `pending_requests_tests.rs` is at the
module-size cap) pins a receipt-less 16-byte entry reporting its limit
through `response_size_limit` and going when
`take_response_limit_if_allowed` refuses the assembled size. The crate
`CHANGELOG.md` `max_response_size` gate bullet now states the recheck
for every id form.

Fork commit `f10a7843`: `Link::set_response_size_limit`
(`link_sections/response_packet.rs`) edits only the limit of a record
already under the id (`entry().and_modify().or_insert()`), leaving its
clock and request Resource as they were, and `expect_response` and
`expect_response_to_resource` keep a limit already recorded when given
`None`, so the limit and the record a request makes compose in either
order. New crate-private `Link::replace_response_record` does the
unconditional insert, and both forms of `Transport::request`
(`transport_sections/request.rs`) use it so a request sent without a
limit under a displaced id does not inherit the stale one; the packet
form builds with `request_packet` and then writes the record itself.
`response_packet_tests.rs` gains rows for both orderings and for the
writer replacing the record whole. The crate `CHANGELOG.md` gains a
bullet for the composition.

Fork commit `09f6c98b`:
`two_transport_loopback_resources_receipt_less_receiving.rs` stalls for
a 2 s margin instead of 3 s, so the stall still outlasts the record's
deadline by an `INTERVAL_LINKS_CHECK` tick but ends inside the connector
link's stale window (the header works out the ceiling from `stale_time`,
`STALE_GRACE_SECS` and `KEEPALIVE_TIMEOUT_FACTOR`). The record timeout
comes from `RequestOptions::default().timeout_for_rtt`, the `Progress`
predicate is keyed on the first segment's hash rather than the link id,
and `assert_ne!(status, LinkStatus::Closed)` after the stall pins that
the link survived it.

Fork commit `21fc1c3f`: `Link::note_request_sent` re-anchors only an
`Expires` clock, so a request packet re-sent under the id of a record
receiving its response, or of a request Resource still in flight, leaves
that record as it is. New crate-private `Link::take_response_record`
removes a record and returns the inbound hashes it was receiving, and the
rejected-advertisement path in `transport/resource_wire.rs` cancels that
partial assembly instead of leaving it in the ResourceManager. New
`response_record_tests.rs` (one `include!` line in `link_parts/link.rs`)
pins the re-send, the take, and `note_request_resource_outcome` handing
back the response a rejected request Resource's entry was receiving; the
`hash`, `hashes` and `response_segment` helpers in
`pending_requests_tests.rs` become `pub(super)` for it. The
`two_transport_loopback_requests_resource_form_sizes_probe4.rs` helpers
carry the `sizes_probe4_` prefix and its silence check delegates to
`sizes_assert_no_response_activity`; the
`two_transport_loopback_requests_resource_form_sizes_probe3.rs` doc drops
the clause about a retry under a covering limit. The crate README says
an id a `Transport::request` receipt owns is solicited for the receipt's
own timeout. Comments: `InboundResponseHashes`
(`request/receipt_pending.rs`) says a receipt-less record carries the
same pair in `RecordClock::Receiving`, and
`resource/tests_timeouts_lifecycle.rs` says a first segment's original
hash is its own. The crate `CHANGELOG.md` gains a bullet for the clock
and the cancel.

Fork commit `f7d8c60d`: new fixtures
`two_transport_loopback_requests_resource_form_sizes_probe6.rs` and
`two_transport_loopback_requests_resource_form_sizes_probe7.rs` (two
`include!` lines in `transport/tests.rs`). probe6 pins
`Link::set_response_size_limit` composed with the public request builders:
a limit set before or after a `send_request_resource` call, or before a
bare `request_packet` is sent, is kept when the send seam re-arms the
record's clock, one byte over it refused with `OutboundRejected` on the
responder and exactly the limit delivered; and a response whose advertised
`d` lied under the limit of a receipt-less 16-byte or a legacy-length
record is caught at the post-assembly measurement, its `Complete`
withheld, the record cleared.
probe7 pins the public `expect_response` keeping a prior limit when given
`None` and replacing it when given `Some`, in both directions. The probe5
header splits the Python cite (`d` measured and trusted at the
advertisement) from this crate's assembled-bytes recheck, its size
constants say what each length buys under the 256 KiB loopback MTU, and
the lying-`d` re-advertisement notes that the payload has to be
incompressible because the receiver caps decompression by the advertised
`d`. The crate `CHANGELOG.md` names probe6 in the `max_response_size`
gate pin clause and probe7 under the `set_response_size_limit` bullet.

Fork commit `f68479d5`: every writer in
`link_sections/response_packet.rs` that removes or replaces a record
hands back the `InboundResponseHashes` a `RecordClock::Receiving` record
held, so a receipt-less record displaced while its response Resource is
inbound has that transfer cancelled as a receipt's would be. New
crate-private `Link::take_response_limit` returns `(allowed, hashes)`,
the hashes only on refusal; the public `take_response_limit_if_allowed`
keeps its signature as a wrapper that owes them on the link. `replace_response_record`
and `expect_response_to_resource` return the displaced hashes under
`#[must_use]`, and the public `expect_response` owes them itself.
`PendingResponseLimit::into_receiving` (`link_parts/linkhandleresult.rs`)
is the shared projection. The Response arm in `link_sections/new.rs`
calls the crate-private writer and owes the hashes, with its comment
covering both sources of the one cancel and the legacy-length id's
exemption from the packet-path gate; both forms of `Transport::request`
(`transport_sections/request.rs`, `displaced` now a `Vec`) fold the
record's hashes into the cancel they already send, and
`send_request_resource_with_max_response_size`
(`transport_sections/reset_out_link.rs`) cancels them after the link
guard is released. `response_record_tests.rs` gains rows for each writer
and for the packet handled under a receipt-less receiving record owing
exactly one cancel; `response_packet_tests.rs` and
`pending_requests_tests.rs` assert `None` where the new returns were
ignored. New fixture
`two_transport_loopback_requests_resource_form_sizes_cancel2.rs` (one
`include!` line in `transport/tests.rs`) pins one
`ResourceReceiverCancel` reaching the responder and the transfer
reported `InboundFailed` on the connector. `rustfmt` also reflowed one
pre-existing line in `request.rs`. The crate `CHANGELOG.md` gains a
bullet for the hand-back.

Fork commit `c13491a7`: new
`sizes_assert_no_response_activity_under(events, link_id, ids)` in
`two_transport_loopback_requests_resource_form_sizes.rs` watches every
id in one silence window, since an event read off the receiver in a
window for one id is gone for the next; `sizes_assert_no_response_activity`
wraps it for one id, and a closed event channel panics as in
`sizes_sample_progress` while the timeout stays the clean return.
`two_transport_loopback_requests_resource_form_sizes_probe4.rs` passes
both late ids in one call and its doc says why; the local copy in
`two_transport_loopback_requests_resource_form_sizes_probe5.rs` is gone
and its call sites there and in probe6 use the shared helper. The sizes
header names `two_transport_loopback_requests_receipt_probe3.rs` as the
fixture behind its not-spent clause, and the `windows(2)` closure in
`two_transport_loopback_requests_resource_form_sizes_probe3.rs` binds
`window`.

Fork commit `28d7e69b`: the legacy-length arm of the response `Complete`
handling in `transport/resource_wire.rs` takes its record through the
crate-private `take_response_limit` and consumes the hashes through
`cancel_inbound_response` as the 16-byte arm does, instead of owing a
cancel for a Resource already assembled; and the manager events a
receiver cancel produces are drained and published with the packet that
caused them on the rejected branch too, not left for the next resource
packet or the periodic worker.

Fork commit `6ce0e712`: the crate `README.md`, the crate `CHANGELOG.md`
receipt bullet and the `RequestReceipt` rustdoc
(`destination/request/receipt.rs`) qualify the dropped-receipt sentence:
a response assembling over the receipt's `max_response_size` has its
`Complete` withheld. The refused-segment cancel bullet in the
`CHANGELOG.md` claims only the Link half its unit rows pin. The
`note_request_sent` rustdoc (`link_sections/response_packet.rs`) says an
`Expires` clock is re-armed whether or not it has run out.

Fork commit `4309e2ee`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe8.rs` (one
`include!` line in `transport/tests.rs`) pins the public
`expect_response` over a receipt-less record receiving its response: the
displaced transfer is cancelled with one receiver cancel on the link's
next inbound packet and the replacing record keeps or sets the limit; a
later advertisement over the limit of a record receiving again cancels
that partial assembly too. Of the two `CHANGELOG.md` pin clauses it
touches, the one that named the reject path as unpinned now cites it and
the other gained it as a pin.

Fork commit `62cd6799`: `handle_link_resource_packet`
(`transport/resource_wire.rs`) drains the link's owed response cancels
itself, since the Resource packets it routes never reach `handle_data`'s
drain: the main path through `drain_owed_response_cancels` next to the
cancels of its own, and both early-return arms through
`owed_response_cancels` and `send_owed_response_cancels`
(`resource_wire_parts/cancel.rs`), which take the cancels and the events
they raised under the link guard and send them once it is gone.
`handle_resource_proof` drains them the same way and moves verbatim to
`resource_wire_parts/proof.rs`, an `include!`d part, to keep
`resource_wire.rs` under the 500-line cap. `Link::fail_pending_request`
(`link_sections/pending_requests.rs`) hands back the `Receiving` hashes
of a record no receipt owns, so the 16-byte and legacy-length `Complete`
arms cancel the same transfer, and `abandon_pending_requests` clears the
owed cancels with the rest of the link state. `response_record_tests.rs`
gains rows for the receipt-less hand-back, the over-limit resolve of a
receipt-less record and the cleared owed cancels. Both probe8 tests make
the next inbound packet a response advertisement and count the keepalive
and Response packets that reached the connector's link at zero on its
interface tap, pinning the cancel to the Resource path. `wire.rs` notes
the Resource path drains for itself. The whole-queue `drain_events` that
`owed_response_cancels` returned alongside the cancels is gone since
`10f67e30`: the cancel's event comes back from the manager, and the
queue is left for the next routed drain.

Fork commit `64ab1317`: the crate `README.md`, the crate `CHANGELOG.md`
receipt bullet and the `RequestReceipt` rustdoc
(`destination/request/receipt.rs`) carry one exception clause, word for
word: an over-limit packet Response is not posted as `LinkEvent::Data`,
and a response Resource assembling over the limit has its `Complete`
withheld. The probe6 bare `request_packet` test doc and this ledger's
`f7d8c60d` paragraph say the limit is kept when the send seam re-arms
the record's clock. The `cancel_inbound_responses` rustdoc
(`transport_sections/request.rs`) names displaced records alongside
failed receipts.

Fork commit `20019b5f`: `..._sizes_cancel2.rs` asserts the
`InboundFailed` reason is `cancelled` and the event hash is the
advertisement's original hash; `pending_requests_tests.rs` exports its
`id` helper and `response_record_tests.rs` and `response_packet_tests.rs`
import it; the `OutboundRejected` filters in `..._sizes_probe.rs`,
`..._sizes_probe2.rs` and `..._sizes_probe3.rs` admit a completion or
failure so the assert after them discriminates; the lying-advertisement
test in `..._sizes_probe5.rs` calls `sizes_probe6_readvertise_under_a_lie`
instead of its own copy of the decoy-then-lie block.

Fork commit `1dd36956`: `Link::abandon_pending_requests`
(`link_sections/pending_requests.rs`) clears the whole
`pending_response_limits` table itself, so the records no receipt owns
go with the link state where the receipts and the owed cancels already
went; the follow-up clears after its three callers
(`request_with_mtu_limit` in `link_sections/new.rs`,
`finalize_local_close` and `restart` in
`link_sections/next_watchdog_deadline.rs`) are gone.
`fail_pending_request` asserts in debug builds that a receipt and its
record never both hold the inbound response. The
`fail_all_pending_requests` rustdoc names the stopping transport as a
caller; the `fail_pending_requests_on_stop` rustdoc
(`transport/lifecycle.rs`) says the stop sweep drops what receipts were
receiving and leaves records and owed cancels with the link state.
`response_record_tests.rs` gains a row seeding a bare record, a
receiving record and an owed cancel before a fresh link request, a
restart and a close, and finds nothing of them after.

Fork commit `03f63892`: `handle_link_resource_packet`
(`transport/resource_wire.rs`) drains the link's owed response cancels
before the ResourceManager admits the packet, so a cancel owed to a
displaced assembly fails it before the same packet's advertisement is
admitted under the fresh record, and the `InboundFailed` it raises is
published with this packet's events. It was also routed through the
hash-keyed outcome step; a later fix commit below stopped that.

Fork commit `032e9142`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe9.rs` (one
`include!` line in `transport/tests.rs`) pins where the owed cancel
leaves the link: an over-limit packet response sends it on that packet,
a `send_request_resource*` re-sent under a receiving id cancels it in
the call before the request Resource is advertised and the replacing
record keeps the limit `None` leaves alone or takes the one
`Some` sets, and the cancel `expect_response` owes leaves on the link's
next inbound packet, here the responder's own receiver cancel refusing
an over-`max_request_size` request Resource. The owed-cancel bullet in
the `CHANGELOG.md` names the fixture and says the drain precedes the
packet's own admission.

Fork commit `8b512044`: the `owed_response_cancels` field doc
(`link_parts/linkhandleresult.rs`) and the `take_owed_response_cancels`
rustdoc (`link_sections/pending_requests.rs`) name receipts and records,
failed and displaced, the three producers and the drain on the link's
next inbound packet; the `OutboundRejected` filter in
`..._sizes_probe3.rs` no longer admits a completion, which an earlier
neighbour's transfer could supply first; `..._sizes_cancel.rs` and
`..._sizes_cancel2.rs` build their over-limit envelope with
`sizes_cancel_probe_oversize_envelope`; `response_packet_tests.rs`
imports `hash` from `pending_requests_tests.rs` instead of keeping a
copy; `..._sizes_probe8.rs` spells `Hash` bare; `..._sizes_probe9.rs`
and `..._sizes_cancel.rs` still qualify it.

Fork commit `9ebd348b`: `handle_link_resource_packet`
(`transport/resource_wire.rs`) collects the owed cancel's own events
right after the drain and routes only the admitted packet's: the
cancel's `InboundFailed` carries the hash of the transfer it took down,
and a retry of that very advertisement admitted by the same packet is
received under the fresh record with the same hash, so routing the old
failure through the hash-keyed `note_request_resource_outcome` cleared
the fresh record and left the admitted receiver recordless.
`note_request_resource_outcome` (`link_sections/pending_requests.rs`)
gains the `debug_assert!` that a request Resource is owned by a receipt
or a record, never both, mirroring the one in `fail_pending_request`.
New fixture `two_transport_loopback_requests_resource_form_sizes_probe10.rs`
(one `include!` line in `transport/tests.rs`) pins the retry-admitted
case: the retry is asked for parts again under the fresh record, which
keeps its limit and refuses a later over-limit advertisement with a
receiver cancel; an advertisement for another id is admitted and
assembled. `..._sizes_probe9.rs` renames its helper to
`sizes_probe9_assert_displaced_transfer_cancelled` and says that
`send_request_resource*` cancels the displaced transfer in the call,
before the request Resource is advertised, and uses it for its own
advertisements; `..._sizes_cancel.rs` adds `SIZES_CANCEL_ADMITTED_D` and
reuses `sizes_cancel_probe_receiving_receipt`.
The owed-cancel bullet in the `CHANGELOG.md` says the cancel's failure
is published and not routed and names the new fixture. The pre-admission
`drain_events` and the `admitted_from` skip this commit added are gone
since `10f67e30`: the cancel's event never enters the queue, so the
single post-admission drain is routed in full again.

Fork commit `9842695a`: `..._sizes_cancel_probe.rs`, `..._sizes_cancel2.rs`
and `..._sizes_probe8.rs` build their admitted advertisement with
`SIZES_CANCEL_ADMITTED_D`; the `..._sizes_cancel2.rs` hash assert says a
single-segment advertisement's original hash is its own;
`sizes_assert_link_still_answers` (`..._sizes.rs`) documents the ordering
barrier its round trip provides; the `expect_response` rustdoc
(`link_sections/response_packet.rs`) covers the record waiting on a
request Resource.

Fork commit `10f67e30`: `ResourceManager::cancel_incoming_response`
(`resource/manager_cleanup.rs`) returns `CancelledResponse`, whether a
receiver was in flight and the transfer's `InboundFailed("cancelled")`,
instead of pushing that event onto the manager's queue; `cancel_incoming`
is folded into the private `take_cancelled_incoming`, which builds the
event, and `fail_inbound_segments` (`resource/manager_segments.rs`)
splits the assembly removal into `take_inbound_segments`, which both
share. The cancel's event had to be published and not routed, and every
site that kept it out of the routing loop drained the whole queue
publish-only, swallowing any failure the manager had queued across a lock
release before the packet, so the receipt parked `Receiving` with no
clock; the receipt-timeouts fixture `..._failed_response_resource_fails_receive`
races exactly that. `cancel_inbound_response` and
`drain_owed_response_cancels` (`resource_wire_parts/cancel.rs`) take
an `events` sink, `owed_response_cancels` returns only the returned
cancel events and `note_resource_events_on_links` returns the ones it
raised; `handle_link_resource_packet` (`transport/resource_wire.rs`)
collects every cancel event in `cancel_events` and appends it after the
`suppressed` removal, with one post-admission drain routed in full;
`handle_resource_proof` (`resource_wire_parts/proof.rs`), `handle_data`
(`transport/wire.rs`) and `cancel_inbound_responses`
(`links_parts/transport_sections/request.rs`) publish the returned
events instead of draining the queue; the retry worker
(`transport/jobs.rs`) and `handle_check_links`
(`jobs_parts/link_maintenance.rs`) drop their second drain; the stop
sweep (`transport/lifecycle.rs`) publishes the returned events together
with the whole-queue drain it already had, since no routed drain follows
a stop. The manager unit tests
(`resource/tests_timeouts_lifecycle.rs`) read the returned struct and
assert the queue is untouched. The owed-cancel bullet in the
`CHANGELOG.md` says the publish-not-route property now holds by
construction.

Fork commit `c18098c9`: new fixtures
`two_transport_loopback_requests_resource_form_sizes_probe11.rs`,
`..._probe12.rs` and `..._probe13.rs` (three `include!` lines in
`transport/tests.rs`): probe11 runs the displace-and-retry cycle twice
on one id and widens the limit while displacing, probe12 answers a
receipt-less `Receiving` record with an in-limit packet response and
lets a real many-part response over the legacy MTU complete, probe13
makes the race of `..._failed_response_resource_fails_receive`
deterministic by dropping the connector's Resource state and sending an
unsolicited advertisement before the retry worker's drain, which failed
at `10f67e30`'s parent and passes after it. `..._sizes_cancel_probe.rs`
reads the admitted `d` from `SIZES_CANCEL_ADMITTED_D`;
`resolve_pending_request` (`link_sections/pending_requests.rs`) drops
its over-limit `debug!`, leaving the wire-level `warn!` as the one log
per over-limit assembly. The owed-cancel bullet in the `CHANGELOG.md`
names the three fixtures.

Fork commit `3568f1ab`: `ResourceManager::drain_events_for_link`
(`resource/manager.rs`) partitions the manager's queue by link and hands
back only the events queued for the given link, leaving the rest in
order. `handle_link_resource_packet` (`transport/resource_wire.rs`) and
`handle_resource_proof` (`resource_wire_parts/proof.rs`) drain with it
after the manager has admitted the packet (a refused or unsolicited
advertisement, like an undecryptable Resource packet, skips the drain and
leaves the link's queue for the periodic drain), so their routing loops
no longer skip events of another link, which a `debug_assert_eq!` on the
link id now records as impossible. Before, both drained the whole queue
and published the other links' events unrouted, so a failure queued for a
sibling link of the same connector, such as the `InboundFailed` a dropped
Resource state produces, never reached its receipt once a Resource packet
landed on the first link, and that receipt parked `Receiving`; the
sibling's events now wait for the retry worker's routed drain. The
periodic, stop and other whole-queue drains are unchanged.
`cancel_incoming_response` (`resource/manager_cleanup.rs`) writes its
receiver arm in the `.then().flatten()` shape of its assembly arm, with
no change in behaviour; `handle_check_links`
(`jobs_parts/link_maintenance.rs`) loses a stale `#[allow(dead_code)]`;
`cancel_inbound_responses` (`links_parts/transport_sections/request.rs`)
collects the owed segments with `filter_map` instead of a `filter` whose
predicate also pushed events. New manager unit tests
(`resource/tests_timeouts_lifecycle.rs`) pin the per-link drain against
two links' interleaved events and the cancel arm that finds a receiver
and an assembly together. The owed-cancel bullet in the `CHANGELOG.md`
now says only this link's queued events ride the packet's drain.

Fork commit `f1985d01`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe14.rs` (one
`include!` line in `transport/tests.rs`): a queued failure leaves on the
advertisement another receipt admits, and an owed cancel and a sibling
link's queued failure leave on one admitting advertisement, the second of
which failed at `3568f1ab`'s parent and passes after it.
`..._sizes_cancel.rs` adds `SIZES_OVER_D`, the over-limit `d` the
`..._probe8.rs`, `..._probe9.rs`, `..._probe10.rs` and `..._probe11.rs`
advertisements spelt out; those probes' tests with a listener tap close by
counting no further `ResourceReceiverCancel` (the last two such closes,
probe11's first test and probe10's second, land in `348cf74d`);
`..._probe13.rs`'s header says it biases the race rather than deciding it.
`two_transport_loopback_requests_receipt_stop.rs` pins the stop sweep
cancelling a `Receiving` receipt's inbound response once. The
`CHANGELOG.md` receipt and owed-cancel bullets name the new pins.

Fork commit `348cf74d`: `ResourceManager::drain_events_for_link`
(`resource/manager.rs`) becomes `pub(crate)`; every caller is in-crate
and the crate's public surface is as it was before `3568f1ab`. The stop
sweep (`transport/lifecycle.rs`) drains the manager queue first and
appends the cancel events it raises, the order of the retry worker and
`handle_check_links`. The comment above the owed-cancel drain in
`handle_link_resource_packet` (`transport/resource_wire.rs`) and the
owed-cancel bullet in the `CHANGELOG.md` say what the per-link drain
covers: events queued for the link before a Resource packet it admits
(or a proof it handles); a refused or unsolicited packet leaves the queue
for the periodic drain, as other links' events always do. Test changes:
`..._sizes_probe14.rs` gains a third test, a refused over-limit
advertisement on a link with a queued failure, where the receipt still
fails `Receive` on the periodic drain (it documents the contract and
passes with either drain shape, as its doc says), and its header and
second test's doc describe the two drains at work; `..._probe11.rs`'s
first test and `..._probe10.rs`'s second close by counting no further
`ResourceReceiverCancel` after the `/echo` round trip;
`..._sizes_cancel_probe.rs` sizes its over-limit envelope from
`SIZES_OVER_D`; `..._probe12.rs`'s `sizes_probe12_assert_still_inbound`
treats a lagged broadcast receiver as more events to read rather than
the end of them. The `CHANGELOG.md` receipt bullet is reflowed in two
places with no wording change.

Fork commit `a93e3127`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe15.rs` (one
`include!` line in `transport/tests.rs`): the responder's part requests
and proof for a resource-form request on one link leave a sibling link's
queued failure for the periodic drain, which fails that receipt `Receive`
while the request is proved and answered; it fails with the proof-side
drain of `3568f1ab` reverted alone, which no earlier fixture told apart.
The `CHANGELOG.md` owed-cancel bullet names it.

Fork commit `c7d5f533`: the third `..._sizes_probe14.rs` test's doc says
in plain words that a drain on the refused packet would pass the same
assertions sooner.

Fork commit `d9585ef0`: new fixture
`two_transport_loopback_requests_resource_form_sizes_probe16.rs` (one
`include!` line in `transport/tests.rs`): a receipt `Receiving` on a
sibling link of the same connector has its inbound Resource dropped, which
queues a `link_closed` failure for that link, while a receipt on the
pair's link is still `Receiving` when `Transport::stop` runs; the sweep
fails both receipts `LinkClosed` (the queued failure is published, not
routed) and on `resource_events()` the queued failure precedes the
`cancelled` failure the sweep raises, each reported once, with no cancel
for the receiver already gone. It passes at `348cf74d` and fails with the
sweep order before it, which no earlier fixture told apart. The
`CHANGELOG.md` receipt bullet says the sweep publishes the manager queue
first, in the order of the periodic drains and routed to no receipt, and
names the fixture.

Fork commit `6499621f`: F2, link proof event and receipt link id. Upstream
`Link::handle_proof_packet`
(`src/destination/link_parts/link_sections/handle_proof_packet.rs`)
validates a per-packet proof on an active link, resolves the pending
Channel frame it may answer and returns `LinkHandleResult::None` without
posting anything; the fork posts `LinkEvent::PacketProven { packet_hash }`
there when the proved hash answered no pending Channel frame (the gate
`875edf92` replaces that test with the sent-hash record). Of a link's Data
packets the peer proves the plain `PacketContext::None` ones
(`RNS/Link.py:950-962`, the crate's gate in `new.rs`) and Channel frames
(`:1147-1151`); a request, a response or a Resource packet is never proved
and so never produces the event. `LinkEvent` (`linkhandleresult.rs`) becomes
`#[non_exhaustive]`, a breaking change that makes the next release
`0.15.0`; the exhaustive name map in `Link::post_event`
(`next_watchdog_deadline.rs`) gains the `packet_proven` arm and the one in
`crates/apps/rns-tools/src/bin/independent_interop_node/events.rs` gains it
and, being in another crate, a wildcard arm. `DeliveryReceipt`
(`src/transport/mod.rs`) gains a private `link_id: Option<AddressHash>`
with a `link_id()` getter and a crate-private `for_proof(hash, &packet)`
constructor that records `packet.destination` when the proof is addressed
to a Link; `transport/wire.rs::handle_proof` and
`Transport::handle_inbound_for_test` (`transport/core.rs`) build the
receipt through it, `DeliveryReceipt::new` keeps `link_id` as `None`. New
fixture `two_transport_loopback_link_packet_proven.rs` (one `include!`
line in `transport/tests.rs`): a plain Data packet sent on the pair's link
yields exactly one `PacketProven` with its hash on the sender's link stream
and one `DeliveryReceipt` naming the link at the receipt handler, a packet
request and a request answered by a Resource on the same link yield none,
the responder's in-link posts the event for a plain Data packet it sends,
and `DeliveryReceipt::new` has no link id. The crate `CHANGELOG.md` adds
the event and the getter, notes the breaking change, and the crate
`README.md` gains a `Delivery proofs on a link` section.

Fork commit `d4127c6d`: the four `RequestReceipt` status orders pinned
exactly. New `destination/request/receipt_order_tests.rs` (declared in
`destination/request/mod.rs`; `receipt_tests.rs` lends it `hash`, `id` and
`response_segment` as `pub(super)`) drives `PendingRequest` and reads the
status watch after every transition; `response_record_tests.rs` pins that
`note_request_resource_outcome` never marks a packet-form entry
`Delivered`; new fixture
`two_transport_loopback_requests_receipt_orders.rs` (one `include!` line
in `transport/tests.rs`) pins the same four orders end to end with a
responder that waits before answering, so no change is coalesced on the
watch, while `..._resource_form_sizes.rs` keeps its subsequence tests. The
`CHANGELOG.md` receipt bullet names the three files.

Fork commit `04de5d71`: the packet-proven fixtures. In
`two_transport_loopback_link_packet_proven.rs` the `/big` handler answers
with an `over_mdu_body`, so the response the test calls a Resource travels
as one (a 64 KiB body fits a single packet at the default loopback MTU);
its header names the sent-hash record of `875edf92`. New fixture
`two_transport_loopback_link_packet_proven_probe.rs` (one `include!` line
in `transport/tests.rs`): three plain Data packets in a burst earn exactly
their three `PacketProven` hashes and three receipts naming the link; a
plain Resource and a resource-form request on the link earn none on either
side; a single-destination proof reaches the `ReceiptHandler` with
`link_id()` of `None`. New `tests/link_event_packet_proven_api.rs`: the
downstream match shape with the wildcard arm, under
`#[deny(unreachable_patterns)]` so the arm pins `#[non_exhaustive]`, and
the public `DeliveryReceipt::new` naming no link.
`two_transport_loopback_requests_receipt_orders.rs` reuses `HANDLER_DELAY`
from `two_transport_loopback_requests_receipt.rs` in place of a twin
constant and names both subsequence siblings; `response_segment` in
`destination/request/receipt_tests.rs` says its `q` is fixed to `id(1)`.

Fork commit `875edf92`: `PacketProven` only for a plain Data packet this
side sent. `Link` (`linkhandleresult.rs`) gains `unproven_data_hashes`, a
`VecDeque<Hash>` capped at `UNPROVEN_DATA_HASHES_CAP = 1024`
(`link_parts/module_prelude.rs`), initialised in both constructors
(`new.rs`, `new_from_request.rs`); `TransportHandler::note_link_packet_sent`
(`transport/handler.rs`) records every `PacketType::Data` packet with
`PacketContext::None` through the new `Link::note_data_sent`
(`handle_proof_packet.rs`), and `handle_proof_packet` posts the event only
when `take_unproven_data_hash` consumes the proved hash, independently of
the pending Channel frame it may resolve, as Python's proof removes the
one `SENT` receipt it validates (`RNS/Transport.py:2748-2761`); the FIFO
cap stands in for Python's receipt timeout (`RNS/Packet.py:428`). New
`link_sections/data_proof_tests.rs` (one `include!` line in `link.rs`):
proven once and not again on a replayed proof, nothing for an unrecorded
hash, nothing for a Channel frame whose state still goes `Delivered`, the
oldest record dropped past the cap. The variant rustdoc, the crate
`CHANGELOG.md` bullets and the crate `README.md` section describe the
contract, the Python peer's `PROVE_NONE` default (`RNS/Link.py:961-968`,
`RNS/Destination.py:161`), the `ReceiptHandler` twin and the `PartialEq`
change; the `CHANGELOG.md` names the four pinning files.

Fork commit `8c262c9f`: new fixture
`two_transport_loopback_link_packet_proven_probe2.rs` (one `include!` line
in `transport/tests.rs`): the sent-hash record driven through the
transport send path, a burst of `UNPROVEN_DATA_HASHES_CAP` plus three plain
Data packets while the peer is stalled earning exactly the cap in
`PacketProven` events, for the newest hashes, while every proof still
reaches the `ReceiptHandler` naming the link, and a Channel frame sent
through `Transport::channel` proved, marked `Delivered` and reaching the
`ReceiptHandler` without a `PacketProven`. The `PacketProven` variant and
`unproven_data_hashes` rustdoc, the `DeliveryReceipt::link_id` rustdoc, the
crate `CHANGELOG.md` bullet and the crate `README.md` section between them
(no one site carries all three) name the 1024 bound as Python's
`Transport.MAX_RECEIPTS` applied per link (`RNS/Transport.py:159`,
`:745-748`), cite the record side (`:1359-1377`) with this side's narrowing
to plain Data, and say the `DeliveryReceipt` is handed out for every
validly signed link proof, not filtered by the record; the `CHANGELOG.md`
names the fixture.

Fork commit `631203b5`: new fixture
`two_transport_loopback_link_packet_proven_probe3.rs` (one `include!` line
in `transport/tests.rs`): the peer's proof of a plain Data packet captured
off the connector's interface tap and fed back in; byte-identical, it is
refused by the ingress packet filter and adds neither a `DeliveryReceipt`
nor a `PacketProven`; delivered past the filter into inbound processing, it
is validated again and handed out as a second `DeliveryReceipt` naming the
link, the consumed record posts no event, and a fresh plain Data packet
afterwards earns exactly one. The crate `CHANGELOG.md` bullet and the crate
`README.md` section qualify the replayed-proof clause to a replay the
ingress filter lets through (one the bounded duplicate cache has
forgotten), split Python's recorded receipts into request and response
packets, which expire unproved, and Channel frames, which the peer proves,
and the `README.md` names the Channel frame's proof in place of "those";
the `PacketProven` rustdoc (`linkhandleresult.rs`) states the 1024 bound as
a number, `UNPROVEN_DATA_HASHES_CAP` being `pub(crate)`; the record-site
comment in `transport/handler.rs` cites `RNS/Transport.py:1359-1377`
beside `:2748-2761`. In `two_transport_loopback_link_packet_proven_probe.rs`
the Resource test asserts an empty receipt list (its `all()` over an empty
`Vec` held vacuously) and its docstring says why none arrives;
`..._probe2.rs` notes the link event channel capacity equals the cap;
`response_record_tests.rs` says it hosts the receipt-entry rows its sibling
has no room for; the rns-tools interop node `events.rs` logs an unnamed
link event at debug before reporting it as `unknown`. The `CHANGELOG.md`
names the fixture.

Fork commit `50793515`: F3, outbound outcomes with link fast fail and
accept hook. The ResourceManager hands out a verdict for an outbound Resource.
New `src/resource/outcome.rs` (an `include!` line in `resource.rs`)
carries `RejectReason` (`PeerCancelled`; `Oversize { limit }` and
`Unknown` reserved, since a refusal arrives as a `RESOURCE_RCL` carrying
only the resource hash, `RNS/Resource.py:155-165`), `OutboundFailure`
(`NotSent`, `RetriesExhausted`, `Segmenting`, `LinkClosed`),
`OutboundResult` (`Complete`, `Failed`, `Rejected`, `Cancelled`), all three
`#[non_exhaustive]`, the oneshot-backed `OutboundOutcome` future, which
resolves `Failed(LinkClosed)` when the manager is dropped before a verdict,
`ResourceManager::track_prepared_with_outcome`, keyed by the original hash
so a split resource resolves once, and the crate-private
`conclude_outbound`, the one exit that queues the terminal `ResourceEvent`
and resolves the outcome registered for it.
Upstream sites: `resource.rs` makes `ResourceEventKind::OutboundRejected` a
struct variant carrying `reason: RejectReason`; `resource/manager.rs` adds
the `outbound_outcomes` table and routes the local cancel and the receiver
cancel through `conclude_outbound`, `manager_start.rs` initialises the
table, `manager_cleanup.rs` concludes `Failed(LinkClosed)` once per
original hash when a link's state is removed, `manager_proof.rs` concludes
`Complete` on the final proof and `Failed(Segmenting)` when a later segment
cannot be built, `manager_segments.rs` concludes `Failed(NotSent)` when
`confirm_outbound_dispatch` learns the advertisement was not sent, and
`manager_polling.rs` maps the new `OutboundResourcePoll::RetriesExhausted`,
which `resource/sender.rs` returns in place of `Failed` on an exhausted
retry budget, to `Failed(RetriesExhausted)` and the failed state to
`Failed(Segmenting)`. Every `OutboundRejected` match in the workspace takes
the `{ .. }` or `{ reason }` form: the `rncp` client and server, the
independent interop node's `events.rs`, reticulumd's
`bridge_remote_control_link.rs`, inbound worker `module_core.rs` and the
`python_channel_events.rs` test support, lxmf-runtime's `link_delivery.rs`
and `tests.rs`, the link's `pending_requests.rs` with its two test files,
and the resource and transport test fixtures. New `resource/tests_outcome.rs`
(an `include!` line in `resource/tests.rs`) pins the not-sent, link-closed,
receiver-cancel, local-cancel, manager-dropped and retries-exhausted
verdicts. The release notes for this commit are in fork commit `9eaafcc1`,
below.

Fork commit `4a4a91ae`: `Transport::{send_resource_with_outcome,
send_request_resource_with_outcome, send_response_resource_with_outcome}`,
the existing `send_*` entry points returning `(Hash, OutboundOutcome)`.
Upstream sites: `transport_sections/send_outcome.rs` (new, an `include!`
line in `links_parts/transport.rs`) carries the three public methods and
their rustdoc: the verdict mapping, a request Resource refused under
`max_request_size` (`RNS/Link.py:1036-1042`) and a response Resource
refused under `max_response_size` (`RNS/Link.py:1044-1051`) both reading
`Rejected(PeerCancelled)`, a response advertisement nobody expects dropped
without an answer (`RNS/Link.py:1046-1047`) ending in
`Failed(RetriesExhausted)`, and dropping the outcome cancelling nothing.
`transport_sections/reset_out_link.rs` moves the bodies of
`send_resource_observed_with_compression` and
`send_request_resource_with_max_response_size` into the crate-private
`send_resource_outcome_inner` and `send_request_resource_outcome_inner`,
which call `track_prepared_with_outcome` under the handler lock and return
the outcome beside the hash; the public forms map it away.
`transport/request_dispatch.rs` has the free `send_response_resource`
return the pair and `send_response_as_resource` discard the outcome. New
fixture `two_transport_loopback_resources_outcome.rs` (one `include!` line
in `transport/tests.rs`) pins a three-segment send resolving `Complete`
only once the final segment is proven, a torn-down link resolving
`Failed(LinkClosed)`, a receiver cap drawing `Rejected(PeerCancelled)`, and
`cancel_resource` resolving `Cancelled`. The release notes for this commit
are in fork commit `9eaafcc1`, below.

Fork commit `3a5cd726`: `Transport::link` returns
`Result<Arc<Mutex<Link>>, RnsError>` and fails fast with the new
`RnsError::NoPath` when the path table has no next hop for the destination
and the transport does not broadcast; the request used to be dropped as
`DroppedNoRoute` on the way out and the caller learned of it only when the
pending link outlived its establishment timeout, 6 s + `PATHFINDER_M` (128)
hops x 6 s = 774 s for a destination without a path entry (this commit's
message and notes said `DEFAULT_ESTABLISHMENT_TIMEOUT`, 12 s; fork commit
`873ef34f` corrects them). With `broadcast` on the request still goes out
on every outgoing interface, as `RNS/Transport.py:1443` floods a packet
without a path entry.
Upstream sites: `link()` moves out of `transport_sections/close_channel.rs`
into the new `transport_sections/link_open.rs` (an `include!` line in
`links_parts/transport.rs`), which reads the next hop, the hop count and
the `broadcast` flag under one handler guard and returns `Err(NoPath)`
before any link is built or inserted; `error.rs` adds the variant, citing
`RNS/Transport.py:1383` for the path-table route and `:1443` for the
flood, and makes `RnsError` `#[non_exhaustive]`. `delivery::send_via_link`
(`delivery.rs`) and lxmf-runtime's `activate_link`
(`lxmf-runtime/src/link_delivery.rs`) surface the failure at once instead
of waiting out their activation timeout; reticulumd's
`propagation_link_for_node` (`bridge_propagation.rs`) returns an
`io::Result` so the delivery task
(`resolve_or_create_propagation_link.rs`) can report it, and
`bridge_link_send.rs` records the failed outbound activity before
returning. The remaining call sites in reticulumd, rns-tools (`rncp`,
`rngit`, `rnsh`, the independent interop node) and the crate's own tests
and fixtures unwrap or map the `Result`. Tests: new fixture
`link_no_path_fast_fail.rs` (one `include!` line in `transport/tests.rs`)
pins the refusal without broadcast and the request still leaving with it;
`delivery.rs` gains
`send_via_link_without_path_fails_before_the_activation_wait` and
lxmf-runtime `tests.rs`
`link_delivery_without_path_fails_before_the_first_activation_wait`, each
bounding the failure under a second;
`two_transport_loopback_requests_errors.rs` seeds a path for its unserved
destination over the served one's interface, since its connector does not
broadcast. The crate `CHANGELOG.md` carries the `### Changed` bullet.

Fork commit `a0a88883`: `AnnounceEvent::is_path_response`. Upstream sites:
`AnnounceEvent` (`transport/mod.rs`) gains the public `bool` field, true
for an announce the destination sent in answer to a path request, which it
files under `PacketContext::PathResponse` (`RNS/Destination.py:308`), the
flag Python hands its announce handlers (`RNS/Transport.py:2524-2528`);
`transport/announce.rs` sets it from the packet context where the event is
published. New fixture `two_transport_loopback_announce_path_response.rs`
(one `include!` line in `transport/tests.rs`) pins a fresh announce
reading false and the announce drawn out by `request_path` for a
destination registered without announcing reading true. The crate
`CHANGELOG.md` carries the `### Added` bullet.

Fork commit `9eaafcc1`: `Transport::set_resource_accept_hook`, the
`ACCEPT_APP` callback of `RNS/Link.py:1066-1074`. Upstream sites: new
`transport/resource_accept_hook.rs` (declared in `transport/mod.rs`, which
re-exports the alias) carries `ResourceAcceptHook`, an
`Arc<dyn Fn(&ResourceAdvertisement, &LinkId, Option<&Identity>) -> bool +
Send + Sync>`, and `set_resource_accept_hook`, and takes over
`set_receipt_handler` and `emit_receipt_for_test` from `transport/core.rs`
unchanged; `TransportHandler` (`transport/mod.rs`) gains the
`resource_accept_hook` seat, initialised to `None` in `core.rs`.
`handle_link_resource_packet` in `transport/resource_wire.rs` consults the
hook, under the link guard, for an advertisement that is neither a request
nor a response and that the size caps did not already refuse, with the
link id and `Link::identified_peer_identity`; `false` logs at debug and
queues the same receiver cancel the caps send (`RNS/Resource.py:155-165`),
so the sender reads `Rejected(PeerCancelled)`. New fixture
`two_transport_loopback_resources_accept_hook.rs` (one `include!` line in
`transport/tests.rs`) pins a refusing hook drawing `Rejected(PeerCancelled)`
on the sender's outcome and event stream with the link it saw, nothing
assembled and the link surviving, a replacement hook returning `true`
admitting the next transfer, and a request advertisement completing under
`max_request_size` (`RNS/Link.py:1036-1042`) without the hook being
consulted. The crate `CHANGELOG.md` gains the `### Added` bullets for the
`send_*_with_outcome` family and the hook, and the `### Changed` bullet
for `OutboundRejected { reason }` as a breaking change whose out-of-tree
patterns need `{ .. }` or `{ reason }`.

Fork commit `98718b4d`: the crate `README.md` gains an `Outbound resource
outcomes` section, with a `send_resource_with_outcome` snippet whose match
keeps the wildcard arm the `#[non_exhaustive]` enums call for and the
verdict mapping as the rustdoc of `resource/outcome.rs` and
`transport_sections/send_outcome.rs` states it, and an `Opening links and
admitting resources` section on `Transport::link` failing fast with
`RnsError::NoPath` (`RNS/Transport.py:1439-1443`), `RnsError` being
`#[non_exhaustive]`, `AnnounceEvent::is_path_response` and the scope of
`Transport::set_resource_accept_hook` (`RNS/Link.py:1036-1064` against
`:1065-1074`), both between `Delivery proofs on a link` and `Versioning
and releases`. The `Request handlers` and `Sending requests` snippets,
which `tests/request_receipt_readme.rs` drives verbatim, are untouched.
Fork commit `97bd6a91` spells out the alias's `Send + Sync` bounds there.

Fork commit `85c20ef5`: `Transport::stop()` concludes every outbound
transfer and a panicking accept hook is isolated. Upstream sites:
`transport/lifecycle.rs`, whose stop sweep failed the pending requests and
cancelled the responses they were receiving but left every
`OutboundOutcome` pending, now also calls `remove_link_state` for every
link it could lock, after the receipt cancels so a cancelled response keeps
its reason, and publishes the events that queues, so every outbound
transfer on a stopped transport concludes `Failed(LinkClosed)`. The hook
call moves out of `transport/resource_wire.rs` into `consult_accept_hook`
in the new `transport/resource_wire_parts/accept_hook.rs` (an `include!`
line in `resource_wire.rs`, keeping that file under the size limit),
wrapped in `catch_unwind` as `channel.rs` wraps channel handlers: a panic
is logged at error and the advertisement dropped unanswered, as
`RNS/Link.py:1073-1074` logs the callback's exception and neither accepts
nor rejects; the `ResourceAcceptHook` rustdoc in
`transport/resource_accept_hook.rs` covers the panic path, once-per-segment
consultation and the `ACCEPT_ALL` / `ACCEPT_NONE` parity.
`resource/manager_segments.rs` has `confirm_outbound_dispatch(.., false)`
conclude under the sender's original hash, the key of the outcome table;
`resource/manager.rs` extends the test-only `has_no_outbound_state` to
empty segment chains and an empty outcome table. Tests: new fixture
`two_transport_loopback_resources_outcome_stop.rs` (one `include!` line in
`transport/tests.rs`) stalls the listener, sends a two-segment resource,
stops the connector and awaits `Failed(LinkClosed)`, which times out
without the lifecycle change;
`two_transport_loopback_resources_accept_hook.rs` gains
`accept_hook_panic_drops_the_advertisement_and_the_transport_survives`;
`resource/tests_outcome.rs` asserts `has_no_outbound_state` after each
verdict and pins `Failed(Segmenting)` at the variant level.
`#[deny(clippy::await_holding_invalid_type)]` lands on `Transport::link`
(`link_open.rs`), the `delivery.rs` async tests and every async fn in
`tests_outcome.rs`.

Fork commit `1bd387b4`: lxmf-runtime's `activate_link`
(`lxmf-runtime/src/link_delivery.rs`) propagated `RnsError::NoPath` with
`?` on every attempt, so a retry that found no path, after the pending
link's expiry removed it (`jobs_parts/link_maintenance.rs`), ended the
whole retry budget and discarded the activation error before it. The
first attempt still fails fast without a path; a later attempt that finds
none folds the previous activation error into `last_error`, spends the
attempt in `Transport::await_path` and continues, and other `RnsError`
variants keep failing fast. Test: lxmf-runtime `tests.rs`
`link_delivery_waits_for_a_path_that_vanished_between_attempts` seeds a
path by announce, expires it by hand once the first `LinkRequest` has
left and bounds its wait for the retry's path request; it fails on the
previous code with `unexpected message: link request not sent: no path to
destination`. The crate `CHANGELOG.md` extends the `Transport::link`
bullet.

Fork commit `5df575ec`: usage fixtures for the outcome and hook surface.
New `two_transport_loopback_resources_outcome_probe.rs` (one `include!`
line in `transport/tests.rs`, eight tests) pins a dropped outcome leaving
the transfer running to `OutboundComplete`, a response Resource resolving
`Complete` under the requester's `max_response_size`,
`Rejected(PeerCancelled)` over it and `Failed(RetriesExhausted)` when no
request solicited it, a stopped and dropped sender resolving
`Failed(LinkClosed)`, and the hook seeing `None` before the peer
identifies and `Some(identity)` after, consulted once for a split resource
it refuses (one receiver cancel, one `Rejected`) and never for a response
advertisement. New `tests/outbound_outcome_api.rs` (six tests) uses the
surface from another crate: the `#[non_exhaustive]` enums and `RnsError`
need a wildcard arm, the README snippet compiles as written, an unknown
link id is `InvalidArgument` on all three `_with_outcome` entry points,
the plain `send_*` signatures are unchanged, `link()` fails fast and
repeatably without a path and is pending with `broadcast` on, and the
`ResourceAcceptHook` alias installs. The crate `CHANGELOG.md` pin clauses
name both files, the stop fixture and the hook panic-isolation test, and
state `stop()`'s `Failed(LinkClosed)` verdict and the hook's
once-per-segment and panic behaviour.

Fork commit `873ef34f`: doc corrections in the `link()` rustdoc
(`transport_sections/link_open.rs`), the crate `README.md` and
`CHANGELOG.md`: the no-path wait was the path-sized establishment timeout
(6 s + 128 x 6 s = 774 s), not 12 s; `NoPath` sends neither a link request
nor a path request, discovery first being `request_path` plus
`await_path`; `Failed(NotSent)` never reaches a caller of
`send_*_with_outcome`, which return `Err(ConnectionError)` instead;
`is_path_response` repeats the peer-set packet context and is not matched
against a sent path request; an unknown link id is `Err(InvalidArgument)`;
and the `OutboundRejected { reason }` enumeration of adapted matches lists
every crate fork commit `50793515` touched.

Fork commit `211d84b8`: lxmf-runtime `src/tests.rs` had reached 541 lines,
over the 500-line budget `check-module-size.sh` applies to it. The two
link delivery tests move verbatim into the new `src/tests_link_delivery.rs`,
`include!`d at the end of `tests.rs`.

Fork commit `9a4e8735`: `ResourceEventKind` (`resource.rs`) and
`AnnounceEvent` (`transport/mod.rs`) are `#[non_exhaustive]`; the enum's
rustdoc states the attribute in place of the earlier catch-all advice, and
the `is_path_response` rustdoc adds that Python drops a path response
before the handler unless it sets `receive_path_responses`
(`RNS/Transport.py:2500-2504`) while every announce reaches
`Transport::recv_announces()` here, the flag being peer-asserted. The three
out-of-crate exhaustive matches on the enum gain a wildcard arm:
`reticulumd` `bridge_remote_control_link.rs` and
`inbound_worker_parts/module_core.rs` log the unknown kind at debug under
their `[daemon-control]` and `[daemon-rx]` prefixes, `rns-tools`
`independent_interop_node/events.rs` records `{"state": "unknown"}` as it
does for `LinkEvent`. `reticulumd` `bridge_remote_control_link.rs`
`open_refreshed_remote_link` returned a first `Transport::link`
`Err(NoPath)` straight away, past its own refresh branch; it now takes the
branch a timed-out activation takes (`request_path`, the one second grace,
`await_path`, one more `link`), through two helpers, `refresh_remote_path`
and `open_remote_link_once`, and the retry's error names the first error
either way; a second `NoPath` is final. The `ACCEPT_APP` cite is
`RNS/Link.py:1066-1074` in `resource_wire.rs`, `resource_accept_hook.rs`
and the two `tests_parts` fixtures that quoted it (`:1065` is the
`ACCEPT_NONE` line); the `Segmenting` rustdoc (`resource/outcome.rs`) says
the sender-failed path is open to single-segment sends; the
`link_no_path_fast_fail.rs` wall-clock bound is 500 ms (fork commit
`01e93fc3` below mirrors it in `tests/outbound_outcome_api.rs`, which had
kept 10 ms).

Fork commit `a4cf4f4b`: new fixture
`two_transport_loopback_resources_outcome_probe2.rs` (four tests, one
`include!` line in `transport/tests.rs`) covers a hook applying a size
policy read off the advertisement sorting two sends in flight on one link
into `Complete` and `Rejected(PeerCancelled)`, two split Resources in
flight each resolving `Complete` under their own hash, `stop()` concluding
every transfer on the links it locks, and a sender dropped without `stop()`
resolving `Failed(LinkClosed)`. `tests/outbound_outcome_api.rs` gains the
`ResourceEventKind` wildcard-arm pin and describes its send snippet as the
README's shape; `bridge_remote_control_link_tests.rs` pins
`open_refreshed_remote_link` without a path (one path request leaves the
interface, the error names the missing path and the refresh, the call
returns inside the timeout plus two seconds); `resource/tests_outcome.rs`
pins `Failed(Segmenting)` from a reader failing while the next segment is
built on the first segment's proof; lxmf-runtime `tests_link_delivery.rs`
also checks that nothing left the interface. Every async fn carries
`#[deny(clippy::await_holding_invalid_type)]`.

Fork commit `65fb8646`: `transport/lifecycle.rs` rustdoc on `stop()` and
`fail_pending_requests_on_stop` and the two `[tp]` warn lines say outbound
outcomes conclude on the links the sweep locks within the budget and
resolve on drop for a skipped link; the crate `CHANGELOG.md` and
`README.md` say the same, the `CHANGELOG.md` `Changed` section gains one
bullet per `#[non_exhaustive]` type, the `is_path_response` entries carry
the `receive_path_responses` parity sentence, the README accept-hook
section mirrors the panic path and once-per-segment consultation, the
outcome pin list names the new fixture, and both documents cite
`RNS/Link.py:1066-1074`.

Fork commit `01e93fc3`: new fixture
`two_transport_loopback_resources_outcome_probe3.rs` (three tests, one
`include!` line in `transport/tests.rs`) covers an accepting hook
consulted once per segment advertisement of a three-segment Resource,
seeing the sender's hash as `original_hash` on each; a panicking hook
that is never replaced resolving `Failed(RetriesExhausted)` on the sender
with nothing assembled, the retries never re-running the hook because the
sender re-sends the first advertisement packet and the receiver's
duplicate filter drops it before admission, where Python builds a fresh
packet per retry (`RNS/Resource.py:597-598`) and so re-runs its callback,
a divergence the fixture's doc comment records; and `stop()` skipping a
link whose lock it cannot take within the budget, that transfer's outcome
resolving `Failed(LinkClosed)` only when the transport is dropped. Every
async fn carries `#[deny(clippy::await_holding_invalid_type)]`.
`tests/outbound_outcome_api.rs` bounds its no-path fast-fail at 500 ms,
mirroring `link_no_path_fast_fail.rs`; `resource/tests_outcome.rs`'s
header says one test per failure path plus the `Complete`, `Rejected`
and `Cancelled` verdicts.

Fork commit `17348ca6`: the `AnnounceEvent::is_path_response` rustdoc
(`transport/mod.rs`), the crate `CHANGELOG.md` and `README.md` name the
accessor every announce reaches as `Transport::recv_announces()` (the
rustdoc as an intra-doc link); the name the three had used belonged to
nothing in the crate. The `CHANGELOG.md` `Transport::link` pin clause
adds `tests/outbound_outcome_api.rs`
(`link_without_a_path_fails_fast_and_repeatably_when_broadcast_is_off`)
and the reticulumd
`open_refreshed_remote_link_without_a_path_refreshes_once_and_fails`, and
states the 500 ms in-crate bound against `delivery.rs`'s 1 s; the outcome
bullet says `PeerCancelled` follows a receiver cancel of the advertisement
or a later segment, calls the dropped-sender pin the only loopback pin
through the drop path alone, and gains the `..._outcome_probe3.rs` pin
clause. `transport/lifecycle.rs`'s `stop()` rustdoc says the per-link
sweep runs provided the handler itself can be re-locked within the budget,
and the handler-locked warn line names the outbound outcome sweep beside
the receipt sweep.

Fork commit `60e74ffb`: Python-in-the-loop request and proof interop. The
test support gains the `request-forms` payload kind and the knobs the
request and proof fixtures need. `tests/support/python_channel_endpoint.py`
adds a module-level `request_forms_body(size)` (`bytes((i % 251) for i in
range(size))`), a `prove_all` flag on `ChannelEndpoint` (the `--prove-all`
argument) that sets the destination's proof strategy to
`RNS.Destination.PROVE_ALL`, and the `request-forms` kind on both sides.
The server registers it on `/test/request` under `ALLOW_ALL`; its handler
writes one stdout JSON line (`request_received`, the `request_id` as hex,
`path`, `response_kind`, `response_size`, `response_sha256`) and returns
`None` for `{"response": "none"}`, `request_forms_body(n)` for
`{"response_size": n}` and `reply:<data>` otherwise. The client takes
`--request-size` (a run of `x` of that length in place of the message
data) and `--identify` (identify on the link, print `identified`, then
hold the request until a plain Data packet `go` arrives), prints
`request_sent` with the `request_id`, and exits 0 after every request
outcome with one terminal line: `response_size` plus `response_sha256`,
`request_failed`, or `request_no_response`; the last exists because a
packet-form request the peer never answers never fires `failed_callback`:
`RNS/Link.py:1398` needs `DELIVERED`, which only the Resource form sets
(`:1372`).
`tests/support/python_channel_process.rs` adds `extra_args` to
`spawn_python_endpoint` and `PythonChannelClientConfig`, and the
`spawn_endpoint_with_args` and `spawn_channel_client_with_args` helpers,
the latter taking the client timeout as well; every existing caller passes
an empty slice.

Fork commit `6e583b50`: new fixture
`python_channel_interop_parts/python_to_rust_request_handler.rs` (five
ignored tests, one `include!` line in `python_channel_interop.rs`) has the
Python RNS 1.5.2 client call `Link.request` against a handler registered
through `SingleInputDestination::register_request_handler` on a Rust
`Transport` built with broadcast off. Under `RequestAllow::All`:
`python_to_rust_request_handler_allow_all_answers_a_packet_request`
(`hello-rust` answered `reply:hello-rust`),
`..._answers_a_resource_request_with_a_resource_response` (a 4096-byte
request answered by a 4102-byte `reply:`) and
`..._answers_a_packet_request_with_a_resource_response` (an 8192-byte
`RequestResponse::Bytes` body); the names of the last two claimed the
Resource form, but both payloads sit below the 16 KiB link MDU the TCP
link to Python negotiates, so each ran packet for packet, and `3f615a3b`
removed them. Under `RequestAllow::List`:
`..._allow_list_answers_the_identified_peer` builds the list from the
identity `LinkEvent::PeerIdentified` delivers and releases the client with
a plain `go` Data packet;
`..._allow_list_denies_an_unlisted_peer_silently` lists a different
identity, asserts the handler never ran and reads `request_no_response`
from the client. Every answered test compares `InboundRequest::request_id()`
as hex with the Python `RequestReceipt.request_id`, the truncated hash of
the request packet for the packet form (`RNS/Link.py:1332`) and of the
packed request for the Resource form (`:504`), and checks the response
size and SHA-256 the client reports. Every async fn but the lock-taking
test fns carries `#[deny(clippy::await_holding_invalid_type)]`.

Fork commit `ea6edfaa`: new fixture
`python_channel_interop_parts/rust_to_python_request_receipt.rs` (six
ignored tests, one `include!` line in `python_channel_interop.rs`) drives
`Transport::request` from a Rust `Transport` built with broadcast off,
connected by `TcpClient` to a Python `request-forms` server whose stdout is
drained line by line after the ready line so RNS logging cannot stall it.
`rust_to_python_request_receipt_packet_roundtrip_matches_request_id`
(`hello-python` answered `reply:hello-python`, 18 bytes),
`..._resource_request_gets_a_resource_response` (a 4096-byte request
answered by a 4102-byte `reply:`) and
`..._packet_request_gets_a_resource_response` (an 8192-byte binary body,
its SHA-256 compared with the server's report) conclude `Ready`, the last
two in packet form despite their names, their payloads sitting below the
16 KiB link MDU, which is why `3f615a3b` removed them;
`..._none_response_fails_with_timeout` has the Python handler return
`None`, so RNS sends nothing (`RNS/Link.py:844`), and the receipt, under a
3 s `RequestOptions::with_timeout`, concludes `Err(RequestError::Timeout)`
with status `Failed`. Each compares `RequestReceipt::request_id()` as hex
with the `request_id` the Python handler saw. Two proof tests send a plain
Data packet through `send_link_packet_on_bound_iface` to a `link-data`
server:
`rust_to_python_plain_data_packet_is_proven_by_a_prove_all_destination`
(started with `--prove-all`) waits for `LinkEvent::PacketProven` carrying
the packet's hash on the link, and
`..._is_not_proven_by_a_default_destination` reads link events until 3 s
pass without one and asserts none was such a proof, the stock `PROVE_NONE`
destination proving nothing (`RNS/Destination.py:161`,
`RNS/Link.py:961-968`). Every async fn but the lock-taking test fns
carries `#[deny(clippy::await_holding_invalid_type)]`.

Fork commit `9223ef43`: `tests/support/python_channel_events.rs`'s
`wait_for_outbound_resource_rejected` returns the `RejectReason` of the
`OutboundRejected { reason }` event it waits for, and
`python_channel_interop_parts/resource_faults.rs`'s
`rust_sender_maps_pinned_python_receiver_cancel_to_rejection` asserts it is
`RejectReason::PeerCancelled`, so a Python receiver cancel is pinned to the
typed reason rather than to the variant alone; `resource_faults.rs` gains
the top-of-file `use rns_transport::resource::RejectReason;` for it.

Fork commit `6e9eedf2`: the `request-forms` endpoint logic moves out of
`tests/support/python_channel_endpoint.py` (1201 to 1096 lines) into the
new sibling module `tests/support/python_channel_request_forms.py` (143
lines): `request_forms_body`, an `emit` helper that writes each JSON
report in one stdout write so RNS log lines from the transport thread
cannot interleave with it, `serve_request` and `run_client`; the
endpoint's `_on_request` and `ChannelClient.run` each dispatch to the
module in one line. The client gains `--request-timeout` (a float,
threaded to `Link.request(timeout=...)`), re-anchors its request wait
deadline right before `Link.request` so link setup and the `--identify`
go-wait no longer eat into the window a silently dropped request gets
(the go-wait keeps the overall deadline), and reports the wire form it
used, `"request_form": "resource"` or `"packet"` from
`receipt.resource is not None` (`RNS/Link.py:1327-1337`), on the
`request_sent` line and on every terminal line.

Fork commit `3f615a3b`: the request wire-form matrix. The TCP link to
Python negotiates a 16384-byte link MTU:
`RNS/Interfaces/TCPInterface.py:76-78` sets `BITRATE_GUESS` to 10 Mbps
with `AUTOCONFIGURE_MTU = True`, `RNS/Interfaces/Interface.py:257` turns
that into an HW_MTU of 16384, the Rust side signals `min(interface MTU,
262144)` and adopts the confirmed value, and the resulting
`Link::link_mdu()` measures 16303. RNS picks the wire form by
`len(packed) <= self.mdu` (`RNS/Link.py:493` for a request,
`:849` for a response), so the 4096-, 4102- and 8192-byte payloads of the
four tests `6e583b50` and `ea6edfaa` named for the Resource form travelled
as single packets. This commit deletes those four
(`python_to_rust_request_handler_answers_a_resource_request_with_a_resource_response`
and `..._answers_a_packet_request_with_a_resource_response` with their
`request_handler_bytes_body` and `request_handler_bytes` helpers from
`python_to_rust_request_handler.rs`, 323 to 283 lines;
`rust_to_python_request_receipt_resource_request_gets_a_resource_response`
and `..._packet_request_gets_a_resource_response` from
`rust_to_python_request_receipt.rs`, 319 to 254 lines) and adds the
fixture `python_channel_interop_parts/python_request_forms_matrix.rs`
(485 lines, nine ignored tests, one `include!` line in
`python_channel_interop.rs`), which reuses the two sibling fixtures with
a `REQUEST_FORMS_MATRIX_LARGE` payload of 48 KiB. Every Resource-form
test pins the form through `Transport::resource_events()`, as `Complete {
is_request }`, `Complete { is_response }` or `OutboundComplete`, and the
first Rust-to-Python one also asserts the payload exceeds the measured
`link_mdu()`. Python to Rust:
`python_to_rust_request_handler_resource_request_over_mdu_gets_a_resource_response`,
`..._resource_request_over_mdu_gets_a_packet_response`,
`..._packet_request_gets_a_resource_response_over_mdu`,
`..._none_response_leaves_the_packet_request_unanswered` (the Rust
handler returns `None`, the Python receipt stays `SENT`, the Rust twin of
`RNS/Link.py:844`) and
`..._allow_list_denied_resource_request_fails_on_python` (Rust accepts
the request Resource on size alone as Python does at
`RNS/Link.py:1036-1040`, the handler never runs, Python's Resource-form
receipt reaches `DELIVERED` (`:1372`) and `failed_callback` fires
(`:1398`), so the client reports `request_failed` with status 0). Rust
to Python:
`rust_to_python_request_receipt_resource_request_over_mdu_gets_a_resource_response`,
`..._resource_request_over_mdu_gets_a_packet_response`,
`..._packet_request_gets_a_resource_response_over_mdu` and
`..._two_concurrent_requests_resolve_separately` (two packet-form
requests in flight on one link, each receipt resolving to its own reply
and each Python report naming the matching Rust id). The surviving tests
gain pins: `request_handler_assert_response` takes the expected form and
checks `request_form` on the `request_sent` and terminal lines; the
silent-denial test asserts status 1 (`SENT`, `RNS/Link.py:1319`) and
`request_form == "packet"` under a 12 s setup budget;
`RequestHandlerRecord` records the identity the handler saw
(`InboundRequest::remote_identity`), `Some(peer)` in the allow-list test
and `None` under `RequestAllow::All`. Every async fn but the lock-taking
test fns carries `#[deny(clippy::await_holding_invalid_type)]`.

Fork commit `28bacbbe`: new fixture
`python_channel_interop_parts/python_request_unknown_path.rs` (237 lines,
three ignored tests, one `include!` line in `python_channel_interop.rs`)
requests a path the responder never registered, in both directions.
Python's `Link.handle_request` does nothing when the path hash is not in
`destination.request_handlers` (`RNS/Link.py:810`), not even a log line,
and the Rust `request-dispatch` worker drops it with a debug log and no
reply, so the requester observes only the absence of a response.
`python_to_rust_request_handler_unregistered_path_is_dropped_and_destination_keeps_serving`
has the Python client request `/test/missing` in packet form against a
Rust destination serving `/test/request` under `RequestAllow::All`: the
handler never runs, the client reports `request_no_response` with status
`SENT`, no client line carries a `response_size`, and a second client on
`/test/request` is still answered.
`rust_to_python_request_receipt_unregistered_path_packet_request_times_out_undelivered`
sends a packet-form request for `/test/missing` under a 3 s
`RequestOptions::with_timeout`: the receipt's status trail is exactly
`[Sent, Failed]`, `response()` is `Err(RequestError::Timeout)`, the
Python endpoint prints no `request_received` and `resource_events()`
reports nothing.
`rust_to_python_request_receipt_unregistered_path_resource_request_is_delivered_then_times_out`
sends a 48 KiB request Resource: Python accepts it on size alone because
the destination has a handler registered (`RNS/Link.py:1036-1040`), so
the receipt reaches `Delivered` first; the path-hash miss at `:810` then
leaves it unanswered and the timeout fails it. The trail is exactly
`[Sent, Delivered, Failed]`, the elapsed time is at least the timeout
because the request clock starts at delivery, and exactly one
`OutboundComplete` is observed. The fixture reuses
`RequestHandlerFixture`, `RustRequestReceiptFixture` and the matrix
helpers of its sibling fixtures. The Python endpoint gains
`--request-path` (default `/test/request`), threaded from the
`python_channel_endpoint.py` argparse through
`ChannelClient.run(request_path=...)` into
`python_channel_request_forms.run_client(..., request_path)` and used as
the `Link.request` path. Every async fn but the lock-taking test fns
carries `#[deny(clippy::await_holding_invalid_type)]`.

Fork commit `dbd4ff7e`: the wire-form pins tightened. In
`python_request_forms_matrix.rs` the two Resource-request with
Resource-response cells assert the exact terminal-form order,
`[InboundRequest, Outbound]` Python to Rust and `[Outbound,
InboundResponse]` Rust to Python, where they checked `contains` before;
the MDU guard moves into `request_forms_matrix_assert_large_exceeds_mdu`,
called by all three Rust-to-Python Resource cells and by the Resource
test of `python_request_unknown_path.rs`, each logging `rust link mdu=`;
`..._none_response_leaves_the_packet_request_unanswered` logs its id
pair before comparing, and the concurrent test logs the Python id
unquoted. `python_to_rust_request_handler.rs` defines
`REQUEST_HANDLER_PY_SENT = 0x01` and `REQUEST_HANDLER_PY_FAILED = 0x00`
(`RNS/Link.py:1318-1319`), used by all three fixture files: the matrix
file's own twins are removed and the silent-denial test's literal `1`
replaced. Both `python_channel_endpoint.py` and
`python_channel_request_forms.py` start with `from __future__ import
annotations`, without which their `float | None` annotations need
Python 3.10 or later; `run_client` computes `request_deadline =
time.time() + max(timeout, request_timeout or 0.0)` so a
`--request-timeout` longer than `--timeout` cannot cut the wait short of
RNS's `failed_callback`.

Fork commit `a0ba6f4a`: new fixture
`python_channel_interop_parts/python_request_size_limits.rs` (240 lines,
three ignored tests, one `include!` line in `python_channel_interop.rs`)
pins what a consumer sees when one side's size policy refuses the other
side's Resource, and the Resource-form `None` answer.
`python_to_rust_request_handler_resource_request_over_max_request_size_is_rejected_promptly`
sets `SingleInputDestination::set_max_request_size(1024)` on the Rust
destination, below a 48 KiB Python request Resource: Rust refuses the
advertisement with a receiver cancel, so the Python sender's Resource
ends `REJECTED` and `request_resource_concluded` fails the receipt at
once through `failed_callback` (`RNS/Link.py:1367-1385`), the client
reporting `request_failed` with status 0 in well under its 25 s request
timeout; the handler never runs, no `InboundRequest` or `Outbound`
terminal form is observed, and a second in-limit packet-form client is
still answered.
`rust_to_python_request_receipt_resource_response_over_max_response_size_fails_oversize`
sends `RequestOptions::with_max_response_size(1024)`, below the Python
handler's 48 KiB Resource reply: the receipt fails `Oversize` from the
advertisement size gate well before its 15 s timeout, Python's
`Resource.reject` path is benign, no `InboundResponse` terminal form is
observed, and a following in-limit request on the same link concludes
`Ready`.
`rust_to_python_request_receipt_resource_request_none_response_is_delivered_then_times_out`
sends a 48 KiB request Resource the Python handler answers with `None`
(`RNS/Link.py:844` sends nothing): the status trail is exactly `[Sent,
Delivered, Failed]`, `response()` is `Err(RequestError::Timeout)`,
exactly one `OutboundComplete` is observed, and the Python report shows
the handler ran once. The fixture reuses `RequestHandlerFixture`,
`RequestHandlerRecord`, `RustRequestReceiptFixture`,
`request_unknown_path_status_trail` and the matrix helpers of its
sibling fixtures. Every async fn but the lock-taking test fns carries
`#[deny(clippy::await_holding_invalid_type)]`.

Fork commit `b5dd3255`: the Resource-form timeout anchored at delivery,
and the Resource-form unknown path pinned on the Rust responder. In
`python_request_unknown_path.rs` (236 to 311 lines)
`request_unknown_path_status_trail` records a `tokio::time::Instant`
beside every status it observes, projected by
`request_unknown_path_statuses` and `request_unknown_path_instant_of`;
the two Resource-form timeout cells,
`rust_to_python_request_receipt_unregistered_path_resource_request_is_delivered_then_times_out`
and the size-limit fixture's
`..._resource_request_none_response_is_delivered_then_times_out`
(`python_request_size_limits.rs`, 240 to 242 lines), assert
`failed_at.duration_since(delivered_at) >= timeout` for their 3 s
timeout in place of an elapsed-since-send check, which a clock anchored
at the send would also have passed; the Delivered-to-Failed interval
only covers the timeout when the clock starts at delivery. New test
`python_to_rust_request_handler_unregistered_path_resource_request_fails_on_python`
has the Python client request `/test/missing` as a 48 KiB Resource
against a Rust destination serving `/test/request` under
`RequestAllow::All`: Rust accepts the request Resource on size alone as
Python does at `RNS/Link.py:1036-1040` and assembles it, the
`request-dispatch` worker drops it on the path-hash miss, the handler
never runs, the terminal forms from `resource_events()` are exactly
`[InboundRequest]`, and Python's Resource-form receipt reaches
`DELIVERED` (`:1372`) so `failed_callback` fires (`:1398`): the client
reports `request_failed` with status 0 and `request_form` `resource`.
In `python_channel_endpoint.py` the two `request-forms` call sites
(`ChannelClient.run` into `python_channel_request_forms.run_client`, and
`main` into `ChannelClient.run`) pass `request_size`, `identify`,
`request_timeout` and `request_path` (the first also `timeout` and
`deadline`) as keyword arguments. Every async fn but the lock-taking
test fns carries `#[deny(clippy::await_holding_invalid_type)]`.

Fork commit `e4eb444f`: new fixture
`python_channel_interop_parts/python_request_late_reply.rs` (325 lines,
four ignored tests, one `include!` line in `python_channel_interop.rs`)
pins a reply that arrives after the requester gave up, the Resource-form
`None` answer on the Rust responder, and `PROVE_ALL` beside a request on
one link.
`python_to_rust_request_handler_none_response_leaves_the_resource_request_delivered_then_failed`
has the Python client send a 48 KiB request Resource to a Rust
destination whose `RequestAllow::All` handler returns `None`: Rust
accepts the Resource on size alone (`RNS/Link.py:1036-1040`), runs the
handler exactly once with the full body and sends nothing (the `:844`
twin), so Python's receipt reaches `DELIVERED` (`:1372`) and
`request_timed_out` fails it (`:1398`); the client reports
`request_failed` with status 0 and no `response_size`, the terminal
forms are exactly `[InboundRequest]`, and the id the handler saw equals
the id Python logged.
`rust_to_python_request_receipt_late_packet_response_after_timeout_is_ignored_and_link_serves_next`
sends a packet-form request under a 2 s `RequestOptions::with_timeout`
that the Python handler answers after 5 s: the status trail is exactly
`[Sent, Failed]` and `response()` is `Err(RequestError::Timeout)` before
the reply arrives, the late packet reply revives nothing, a following
request on the same link concludes `Ready` with its own body under a
fresh id, and no Resource terminal form is observed.
`rust_to_python_request_receipt_late_resource_response_after_timeout_is_dropped_unsolicited`
is the same with a 48 KiB late reply: the response advertisements,
counted on the interface tap, do reach Rust and are dropped as
unsolicited, so the reply is not received (no `InboundResponse`
terminal form), and a following request still concludes `Ready`.
`rust_to_python_request_receipt_under_prove_all_only_the_plain_data_packet_is_proven`
runs a request round trip on a `--prove-all` link and observes no
`PacketProven`, Python proving only context-`None` Data
(`RNS/Link.py:950`, `:961`), while a plain Data packet sent on the same
link is proven. The `serve_request` handler in
`python_channel_request_forms.py` takes a `delay` key: a dict request
carrying it sleeps that many seconds before answering, on the handler's
own daemon thread (`RNS/Link.py:892-893`, `:1004-1005`), so the link
keeps receiving while the Rust timeout runs out. The fixture reuses
`RequestHandlerFixture`, `RequestHandlerRecord`,
`RustRequestReceiptFixture` and the matrix, unknown-path and receipt
helpers of its sibling fixtures. Every async fn but the lock-taking test
fns carries `#[deny(clippy::await_holding_invalid_type)]`.

Fork commit `fdb20280`: new fixture
`python_channel_interop_parts/python_request_edges.rs` (373 lines, five
ignored tests, one `include!` line in `python_channel_interop.rs`) pins
the close path, the envelope types and the file response against Python,
plus the packet-form request over `max_request_size`.
`rust_to_python_request_receipt_python_teardown_fails_the_pending_request_link_closed`
has the Python handler hold its answer and tear the link down a second
later (`Link.teardown` on the inbound link from
`Transport.active_links_map`, `RNS/Transport.py:2934-2937`): the status
trail is exactly `[Sent, Failed]`, `response()` is
`Err(RequestError::LinkClosed)` well inside a 30 s timeout,
`LinkEvent::Closed` follows on the Rust link and Python reports the
teardown.
`rust_to_python_request_receipt_dict_reply_packet_is_read_as_a_map` and
`..._dict_reply_resource_is_read_as_a_map` have Python answer a dict of
one member per umsgpack type family (str, int, bool, list, bytes), bare
and padded to 48 KiB: `value()` is a `Value::Map` in insertion order,
`data()` and `metadata()` are `None`, the map re-packed through
`rmpv::encode::write_value` hashes to the bytes Python packed, and the
terminal forms are `[]` for the packet and `[InboundResponse]` for the
Resource.
`rust_to_python_request_receipt_file_reply_is_read_through_data_and_metadata`
has Python answer a 64 byte `(BufferedReader, metadata)` tuple
(`RNS/Link.py:835-845`): the reply is a response Resource even below the
link MDU, `data()` is the file body, `metadata()` the string Python sent,
`value()` and `into_value()` are `None`.
`python_to_rust_request_handler_packet_request_over_max_request_size_is_dropped_silently`
sends an 8000 byte packet-form request at a destination whose
`max_request_size` is 1024: the handler never runs, nothing is answered,
the Python receipt stays `SENT` with `request_no_response`, no Resource
terminal form is observed and a fresh client is still served. The
`serve_request` handler in `python_channel_request_forms.py` (200 lines)
gains `response: map`, `response: file` (`file_size`) and
`teardown_after` keys and now takes the link id from the endpoint's
`_on_request`; it reports `request_received` before the `delay` sleep
and a separate `request_answered` line after it, and the `delay` comment
cites both daemon-thread sites (`RNS/Link.py:892-893`, `:1004-1005`).
`DEFAULT_REQUEST_PATH` in the same module replaces the five
`/test/request` literals in `python_channel_endpoint.py`. In
`python_request_late_reply.rs` the two Rust-to-Python late tests wait on
`request_answered` through a new `late_reply_wait_answered` helper
before asserting that the late reply changed nothing, the Resource cell
asserts `failed_after >= LATE_REPLY_RUST_TIMEOUT` as its packet twin
does, and the `PROVE_ALL` comment names the in-crate loopback tests as
the pin of the Rust record gate. Every async fn but the lock-taking test
fns carries `#[deny(clippy::await_holding_invalid_type)]`.

Fork commits `d4a3b2d2`, `5075d765`, `eb0e19f2`, `06068516`, `ac9c49af`,
`8b3ce9e1`, `23bdc1a8`, `ba92e2ba`, `8d70f3e1`, `ccfba204`, `af1b7e62`,
`061141f9`, `0bbccb83`, `eb854ab6`, `c5048353`, `93f417c6`, `2d2d88e1`,
`2432cff5`, `e2a1a28a`, `77024043`, `f326b062` and `44c98d93`:
release 0.15.0. The first gates the inherited Codex review workflow
(`.github/workflows/codex-review.yml`) on the repository variable
`CODEX_REVIEW_ENABLED`, so the check is skipped until the variable and the
`OPENAI_API_KEY` secret exist, adds the `fork_publish_contract` test to the
contracts job of the PR-path CI (`.github/workflows/ci.yml`), and makes the
old-name walk in `crates/apps/reticulumd/tests/fork_publish_contract.rs`
skip dot-directories other than `.github`. The second adds or extends the
doc comments on the public request-layer and outcome items so each cites
its Python counterpart or states that it is fork-only: `frame.rs`,
`handler.rs`, `id.rs`, `inbound.rs` and `receipt.rs` under
`crates/libs/rns-transport/src/destination/request/`,
`crates/libs/rns-transport/src/resource/outcome.rs`,
`crates/libs/rns-transport/src/transport/mod.rs` and
`crates/libs/rns-transport/src/transport/resource_accept_hook.rs`. The
third consolidates the request-layer sections of the crate README into one
guide and adds its "Known divergences from Python RNS" section. The fourth
bumps the crate version at every manifest, consumer-snippet and
contract-test site, regenerates `Cargo.lock`, promotes `## Unreleased` to
`## 0.15.0 - 2026-10-20` in the crate `CHANGELOG.md` with a `### Breaking`
subsection, rewrites the README patch list for 0.15.0, and in
`fork_publish_contract.rs` derives the legend patch ids from the legend
instead of hard-coding `B1` to `B5`, accepts any interop fixture row
attributed to a Python-in-the-loop patch, and resolves release-notes cites
under `crates/apps/rns-tools/src` as well. The fifth refits the two doc
comments the second added to `crates/libs/rns-transport/src/transport/mod.rs`
so the file stays within the 500-line module budget. The sixth settles the
README version policy after the first minor bump (the fork takes the first
version above both the upstream number and its own last published one),
qualifies the opener's upstream-compatibility promise with the `### Breaking`
list, and aligns the `started_at()`, timeout and register wording. The
seventh adopts the release-review probe tests: five in
`crates/apps/reticulumd/tests/fork_publish_contract.rs` (the divergence
register cites Python lines, a minor bump opens with `### Breaking`, PR CI
runs the publish contract with the Codex review opt-in, README snippets are
pinned verbatim, documented `#[non_exhaustive]` enums carry the attribute)
and one in `crates/libs/rns-transport/tests/request_receipt_api.rs` (the
request-layer enums and `AnnounceEvent` hold the wildcard-arm contract
outside the crate). The eighth extends the doc-comment cites of the second
to every public method and enum variant of the request layer (`allow.rs`,
`frame.rs`, `handler.rs`, `id.rs`, `inbound.rs` and `receipt.rs`); the
ninth reaches the remaining variants and fields (`RequestError`,
`FrameDecodeError`, `RejectReason`, `OutboundFailure`, `OutboundResult` in
`receipt.rs`, `frame.rs` and `crates/libs/rns-transport/src/resource/outcome.rs`,
the `OutboundRejected` reason field in `crates/libs/rns-transport/src/resource.rs`).
The tenth regenerates `crates/libs/rns-transport/fuzz/Cargo.lock` to 0.15.0,
which the release had left at 0.14.1, pins both locks in
`release_sites_and_ledgers_track_the_crate_version`, names the second lock in
the README rebase recipe, adopts the probe's
`request_layer_public_items_cite_python_or_say_fork_only` contract test,
lets the breaking-changes test skip a leading `## Unreleased` stub, widens
the out-of-crate wildcard-arm test to `FrameDecodeError`, and names the
request-layer enums as `#[non_exhaustive]` in the `CHANGELOG.md`. The
eleventh moves the release-documentation contracts (rustdoc cites, the
divergence register, the release-notes shape, the README snippet pins and the
`#[non_exhaustive]` sites) out of the full `fork_publish_contract.rs` into
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs`, run by the same
CI step (`.github/workflows/ci.yml`) and README recipe line; the cite
contract now walks public fields, holds every variant to its own cite, and
checks by name the new items that share a file with upstream code. It also
adopts the probe's two lock tests (the recipe regenerates both locks; the
fuzz lock resolves the crate from its path dependency), adds
`FrameDecodeError` to the `#[non_exhaustive]` sites, cites the RCL on the
`OutboundRejected` variant doc in `crates/libs/rns-transport/src/resource.rs`,
and names both contract files in the `CHANGELOG.md` version bullet. The
twelfth adds `fork_new_public_structs_keep_their_fields_private` to
`crates/apps/reticulumd/tests/fork_release_docs_contract.rs`: the nine
public structs the fork introduced in the request and outcome files are
pinned by name and keep their fields private, `DeliveryReceipt::link_id` is
private, and `AnnounceEvent::is_path_response` is the one public fork field,
on a struct that carries `#[non_exhaustive]`; in the same file the
breaking-changes test reads each `- ` bullet with its indented continuation
lines, and the divergence-register test reuses the rustdoc contract's
`cites_python_line` predicate. The thirteenth scopes the README divergence
register (`crates/libs/rns-transport/README.md`) to the divergences the fork
introduced and registers the first inherited one a fork change surfaced: the
sender spends its retry budget in `Transferring`, where Python waits a single
RTT-scaled `max_wait` (`RNS/Resource.py:643-650`). The doc comments of
`OutboundFailure::RetriesExhausted` and `OutboundOutcome` in
`crates/libs/rns-transport/src/resource/outcome.rs`, of `MAX_DEPTH` in
`request/frame.rs` and of `RequestError` and its `Timeout` variant in
`request/receipt.rs` gain the matching cites; the 0.15.0 notes in the crate
`CHANGELOG.md` drop their pre-release phrasing and name `FrameDecodeError` as
`#[non_exhaustive]`, and the README Release hygiene bullet names
`fork_release_docs_contract`. The fourteenth hoists the two release locks of
`crates/apps/reticulumd/tests/fork_publish_contract.rs` into a
`RELEASE_LOCKS` constant that the version pin, the recipe check and the
file-table check all iterate, so the fuzz lock is a required row of the
table above. The fifteenth renames the contracts step of
`.github/workflows/ci.yml` to "Fork publish and release-docs contracts" and
makes the `.github/workflows/codex-review.yml` job also require a pull
request head from this repository, since a fork head cannot read the
`OPENAI_API_KEY` secret. The sixteenth iterates the required rows of the
file-table check in `fork_publish_contract.rs` by reference, so the
workspace clippy run stays clean. The seventeenth adds
`patch_set_ledger_release_legend_hashes_each_have_a_patch_header` to
`fork_publish_contract.rs`: every commit the legend attributes to the
release patch must appear in a patch header of the same section, which is
the rule the twelfth to fifteenth commits above had slipped. The eighteenth
holds the CI hygiene test to the same-repository head clause of
`.github/workflows/codex-review.yml` (whose comment, and the README release
hygiene bullet, now say fork-originated pull requests are skipped), requires
every manifest, consumer snippet and README the version bump touches as a
row of the table above, teaches the rustdoc cite walker in
`fork_release_docs_contract.rs` to enter `pub trait` bodies and check their
methods, and cites the whole file-response branch (`RNS/Link.py:837-846`)
on the `RequestResponse` enum doc in `request/handler.rs`. The nineteenth
adds `crates/libs/rns-transport/tests/breaking_changes_compile_fail.rs`,
which drives `rustc` against the `librns_transport` rlib the test binary
linked (no `trybuild`, no nested cargo): the migrated consumer the crate
`CHANGELOG.md` `### Breaking` block describes compiles, and each shape it
replaces (an `AnnounceEvent` struct literal, a `DeliveryReceipt`,
`RequestOptions`, `RequestReceipt` or `RequestFrame` struct literal, an
`OutboundRejected` unit pattern, a `PathHash` tuple literal) fails with
rustc's diagnostic for that reason; the contracts job of
`.github/workflows/ci.yml` runs it as its own step. The twentieth makes
the README divergence register name the Python Reticulum repository and
commit (`ea98db4f`, the ref `.github/workflows/verify.yml` checks out)
its cites resolve against, ends the `### Breaking` block of the crate
`CHANGELOG.md` with a clause naming the compile-fail harness, starts the
`RequestResponse` response-form cite there at `RNS/Link.py:837`, and points
two doc comments in `tests/request_receipt_api.rs` at the harness. The
twenty-first makes the cap fixture of
`crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_link_packet_proven_probe2.rs`
collect its 1024 `PacketProven` events and 1027 receipts on progress: each
wait resets its deadline when a new proof or receipt arrives and fails only
when none lands within `LOOPBACK_TIMEOUT` of the previous one, after the
ubuntu nextest lane of the release pull request delivered 854 proofs inside
the fixed budget; the pinned counts are unchanged, and the crate
`CHANGELOG.md` says so under the `PacketProven` pin clause. The
twenty-second holds the responder of the three fixtures that assert a
resource-form receipt passes `Delivered`
(`two_transport_loopback_requests_receipt.rs`,
`two_transport_loopback_requests_resource_form_sizes.rs` and
`two_transport_loopback_requests_resource_form_sizes_probe15.rs`) on a
`Notify` the status subscriber releases once it has read `Delivered`, in
place of a 300 ms handler sleep, after the same lane read the response
advertisement's `Receiving` in its place on the receipt's `watch`; no
assertion is loosened, and the exact-order fixtures are unchanged. The
ledger-only commits that complete this section are omitted by convention.
The patches of the `## 0.14.1` section below are still carried; the patches
above build on their files rather than replacing them, and the publish
contract test they added is extended by the first and fourth commits above.

## 0.14.1 (upstream 0.14.0)

Every file changed between the `0.14.0` tag (`b56452e6`) and this release,
and the patch each change belongs to. Patch ids: B1 is bound-interface
segment dispatch, B2 is reject outside link lock, B3 is sender before
advertisement, B4 is hex parsers, B5 is non-fatal announce; the advert cap,
additive API, fixtures and lint tables, Python-in-the-loop proof, publish
contract, link-close smoke leg and release 0.14.1 patches carry no other id.
The `release 0.14.1` patch is fork commits `fd83a9f1`, `256936ca`,
`e79b6026`, `a2e37568` and `5243a01d`.

| File | Patch |
| --- | --- |
| `.github/workflows/publish-coyote-rns-transport.yml` | publish contract |
| `Cargo.lock` | release 0.14.1 |
| `Cargo.toml` | fixtures and lint tables, release 0.14.1 |
| `clippy.toml` | fixtures and lint tables |
| `crates/apps/reticulumd/Cargo.toml` | fixtures and lint tables, release 0.14.1 |
| `crates/apps/reticulumd/tests/fork_publish_contract.rs` | publish contract, link-close smoke leg, release 0.14.1 |
| `crates/apps/reticulumd/tests/python_channel_interop.rs` | Python-in-the-loop proof |
| `crates/apps/reticulumd/tests/python_channel_interop_parts/multi_segment_python_interop.rs` | Python-in-the-loop proof, release 0.14.1 |
| `crates/apps/reticulumd/tests/support/python_channel_endpoint.py` | Python-in-the-loop proof, release 0.14.1 |
| `crates/apps/reticulumd/tests/support/python_channel_process.rs` | Python-in-the-loop proof |
| `crates/apps/rns-tools/Cargo.toml` | release 0.14.1 |
| `crates/libs/rns-transport/CHANGELOG.md` | bound-interface segment dispatch, reject outside link lock, sender before advertisement, hex parsers, non-fatal announce, advert cap, additive API, fixtures and lint tables, Python-in-the-loop proof, release 0.14.1 |
| `crates/libs/rns-transport/Cargo.toml` | release 0.14.1 |
| `crates/libs/rns-transport/README.md` | link-close smoke leg, publish contract, release 0.14.1 |
| `crates/libs/rns-transport/src/destination/link_parts/link_sections/remove_channel_handler.rs` | additive API |
| `crates/libs/rns-transport/src/destination_hash.rs` | additive API |
| `crates/libs/rns-transport/src/hash.rs` | hex parsers, additive API |
| `crates/libs/rns-transport/src/identity.rs` | hex parsers |
| `crates/libs/rns-transport/src/identity/tests.rs` | hex parsers |
| `crates/libs/rns-transport/src/lib.rs` | additive API |
| `crates/libs/rns-transport/src/resource/advertisement_limits.rs` | advert cap |
| `crates/libs/rns-transport/src/resource/manager.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/resource/manager_cleanup.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/resource/manager_segments.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/resource/manager_start.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/resource/sender.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/resource/tests.rs` | sender before advertisement, advert cap |
| `crates/libs/rns-transport/src/resource/tests_advert_limits.rs` | advert cap |
| `crates/libs/rns-transport/src/resource/tests_split_lazy.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/resource/tests_split_unconfirmed.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/resource/tests_split_unconfirmed_served.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/resource/tests_timeouts.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/resource/tests_timeouts_cleanup.rs` | sender before advertisement |
| `crates/libs/rns-transport/src/transport/core.rs` | non-fatal announce, additive API |
| `crates/libs/rns-transport/src/transport/jobs.rs` | bound-interface segment dispatch |
| `crates/libs/rns-transport/src/transport/lifecycle.rs` | additive API |
| `crates/libs/rns-transport/src/transport/mod.rs` | additive API |
| `crates/libs/rns-transport/src/transport/resource_wire.rs` | bound-interface segment dispatch, reject outside link lock |
| `crates/libs/rns-transport/src/transport/tests.rs` | bound-interface segment dispatch, reject outside link lock, additive API, fixtures and lint tables |
| `crates/libs/rns-transport/src/transport/tests_parts/resource_retry_link_lookup.rs` | bound-interface segment dispatch |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback.rs` | fixtures and lint tables |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_lifecycle.rs` | non-fatal announce, advert cap, additive API |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_lifecycle_probe.rs` | non-fatal announce, additive API |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources.rs` | bound-interface segment dispatch |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_directions.rs` | bound-interface segment dispatch |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_gone_link.rs` | bound-interface segment dispatch, release 0.14.1 |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_reject.rs` | reject outside link lock |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_reject_response.rs` | reject outside link lock |
| `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_retries.rs` | bound-interface segment dispatch |
| `crates/libs/rns-transport/tests/crate_root_reexports.rs` | additive API |
| `crates/libs/rns-transport/tests/destination_address_kat.rs` | additive API |
| `docs/fork/PATCHSET.md` | bound-interface segment dispatch, reject outside link lock, sender before advertisement, hex parsers, non-fatal announce, advert cap, additive API, fixtures and lint tables, Python-in-the-loop proof, release 0.14.1 |
| `docs/getting-started.md` | release 0.14.1 |
| `docs/lxmf-rs-api.md` | publish contract |
| `docs/performance/tcp-connection-memory.md` | publish contract |
| `docs/runbooks/crates-io-publish-plan.md` | publish contract |
| `docs/runbooks/release-readiness.md` | publish contract |
| `docs/status/python-surface-mapping.json` | publish contract |
| `docs/status/python-surface-parity.json` | publish contract |
| `docs/status/reticulum-parity-matrix.md` | release 0.14.1 |
| `docs/status/rns-1.5-delta.md` | publish contract |
| `docs/status/software-parity-ledger.md` | publish contract |
| `docs/status/v0.9.6-hardening-audit.md` | publish contract |
| `tests/hil/cases/core.toml` | publish contract |
| `tools/scripts/check-publish-tag-version.sh` | publish contract |
| `tools/scripts/python-lxmd-rust-lxmd-smoke.sh` | link-close smoke leg |

Fork commits `7c98216e`, `42825a54` and `2079a74e`: fixtures and lint
tables. The first rolls out the guard-across-await lint and seeds the release
docs; the second adds the loopback fixture; the third brings the fixture
under the lint.

- `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback.rs`
  (new): in-crate `two_transport_loopback` fixture, two `Transport`s joined
  over a real `TcpServer` / `TcpClient` pair on 127.0.0.1 with broadcast
  disabled on both sides, plus a smoke test that opens a link and exchanges
  one `Data` packet in each direction. Every loopback test under this
  section builds on it. Its async fns carry
  `#[deny(clippy::await_holding_invalid_type)]`, the per-fn opt-in that
  overrides the `allow` tables below. One `include!` line in
  `crates/libs/rns-transport/src/transport/tests.rs`.
- `clippy.toml`: the `await-holding-invalid-types` list names the tokio
  `MutexGuard`, `RwLockReadGuard` and `RwLockWriteGuard` types.
- `Cargo.toml` (`[workspace.lints.clippy]`) and
  `crates/apps/reticulumd/Cargo.toml` (`[lints.clippy]`):
  `await_holding_invalid_type = "allow"` until the existing hits are cleared.
- `crates/libs/rns-transport/CHANGELOG.md`: the `### Changed` lint bullet
  under `## 0.14.1`; the fixture is named in the trailing clause of the B1
  `### Fixed` bullet.

Fork commits `7f8b4c96`, `b64cb536` and `73e04b76` (B1): send later
Resource segments and Resource retries on the link's bound interface. The second
commit reshapes the link lookup and its unit test; the third adopts the
gone-link retry test. The file sites below describe the combined result.

- `crates/libs/rns-transport/src/transport/resource_wire.rs`
  (`handle_resource_proof`): the advertisement for the next segment, built
  by the ResourceManager when the previous segment's proof arrives, was
  dispatched with `handler.send_packet(response)`, which routes by the path
  table and never resolves a link id. It is now sent as
  `TxMessage { tx_type: TxMessageType::Direct(response_iface), .. }` where
  `response_iface` is `link.ingress_iface().unwrap_or(iface)`, captured
  before the link guard is dropped, matching the lower half of the same
  file and `RNS/Transport.py:1452-1454`.
- `crates/libs/rns-transport/src/transport/jobs.rs` (`resource-retry`
  worker, both loops): request and advertisement retries resolve the link
  by the id `retry_requests` / `poll_outgoing` returned, using
  `resource_wire::link_by_id` (shared with `link_for_resource_packet`),
  then read the link's `ingress_iface()` under the link guard. `link_by_id`
  takes the `in_links` and `out_links` maps, tries the keyed lookups and
  then scans `out_links` by `link.id()` because that map is keyed by
  destination hash; a plain `get` on `out_links` never found an
  initiator-side link. A retry whose link is gone is skipped in both loops.
  Both dispatch through the new private
  `send_resource_retry`, which sends `Direct(iface)` and logs at debug when
  the dispatch trace reports no interface written. Path routing is only a
  fallback for a link without a bound interface.
- `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources.rs`
  (new): three broadcast-off loopback tests send a 300 KiB, a
  `MAX_EFFICIENT_SIZE + 64 KiB` and a `4 MiB + 1` response Resource and
  check the segment count, the payload and both terminal events. The two
  multi-segment cases time out on `2079a74e`; the single-segment case
  passes on both.
- `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_directions.rs`
  (new): the initiator (out-link) side sending a split Resource, a split
  request Resource, and two split Resources back to back on one link.
- `crates/libs/rns-transport/src/transport/tests_parts/resource_retry_link_lookup.rs`
  (new): unit test for `link_by_id` resolving an `out_links` entry by link
  id, an `in_links` entry, and an unknown id, against link maps the test
  owns.
- `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_retries.rs`
  (new): the listener's handler lock is held for five seconds so the
  connector's retry worker re-advertises (and, in the second test,
  re-requests); the retried packet must reach the listener's interface and
  the duplicate must not produce a second `Complete`. Both fail on
  `2079a74e`, each seeing a single advertisement or request.
- `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_gone_link.rs`
  (new): the connector forgets its `out_links` as soon as `send_resource`
  returns, before the retry worker can be due (the retry clock starts under
  the handler lock the dispatch releases last, and the worker needs that
  lock); exactly one advertisement may reach the listener, the sender must
  still report `OutboundFailed` once its retries are spent, and a fresh link
  over the same transports must still carry a Resource.
- `crates/libs/rns-transport/src/transport/tests.rs`: one `include!` line
  for each of the five test files above.
- `crates/libs/rns-transport/CHANGELOG.md`: `### Fixed` bullet under
  `## 0.14.1`.

Fork commits `e239a239`, `7cfe7e73`, `40b392b7`, `8eaf1ee7`, `915c214f`
and `21b6dcb3` (B2, B3): send Resource advertisement rejects outside the
link lock, and register an
outbound Resource sender before its advertisement is written. The second
commit guards the dispatch confirm and moves the unconfirmed-sender tests;
the third only touches the `track_prepared` doc comment in
`manager_start.rs` (it cites `RNS/Resource.py:545` and `:552` for the
reference ordering); the fourth carries parts served before the confirm
into the sender status; the fifth adds the response-size reject loopback
test; the sixth adopts the served-parts confirm tests. The file sites below
describe the combined result.

- `crates/libs/rns-transport/src/transport/resource_wire.rs`
  (`handle_link_resource_packet`): the response-size and request-size
  rejects (`ResourceReceiverCancel`) were sent with `handler.send` while the
  link's mutex guard was still held; `TransportHandler::send` re-locks the
  same link in `note_link_packet_sent`, so the first reject deadlocked the
  transport. Both branches now record the reject in a local
  `Option<TxMessage>` (built by the new private `advertisement_reject`
  helper, with the interface captured under the guard), skip the
  ResourceManager dispatch, and send the reject after the existing
  `drop(link)`. A rejected advertisement still never reaches the manager,
  including when the reject packet cannot be built.
- `crates/libs/rns-transport/src/resource/manager_start.rs`
  (`track_prepared`), `manager_segments.rs` (`confirm_outbound_dispatch`),
  `manager.rs` (struct, `cancel_outgoing`, `has_no_outbound_state`, the
  `ResourceReceiverCancel` arm), `manager_cleanup.rs` (`remove_link_state`),
  `sender.rs` (`confirm_advertised`, `settle_transfer_status`):
  the `pending_outgoing` staging map is removed. `track_prepared` inserts the
  sender straight into `outgoing` with `ResourceStatus::None`, which
  `ResourceSender::poll` treats as nothing to retry while
  `handle_request_into` serves parts, so a part request that arrives between
  the advertisement write and the confirm is answered.
  `confirm_outbound_dispatch(_, true)` acts on the sender in place only
  while it is still in `ResourceStatus::None`: it calls the new private
  `ResourceSender::confirm_advertised`, which runs `mark_advertised` and
  then, when an early request already served parts, applies the transition
  a post-confirm request makes (all parts sent gives `AwaitingProof` with
  the bounded proof budget `max_retries.clamp(1, MAX_AWAITING_PROOF_RETRIES)`,
  otherwise `Transferring`) through the shared private
  `settle_transfer_status` helper, keeping the serve-time `last_activity`
  and `last_part_sent`; `handle_request_into` records those two timestamps
  while the status is `None` so the confirm can carry them over. Without
  this a fully served sender sat in `Advertised` and the retry poll re-sent
  the advertisement. A sender an early request already drove to `Failed`
  keeps that status for the retry poll to report as `OutboundFailed`.
  `(_, false)` removes it and emits `OutboundFailed`; a hash no longer
  present is a no-op. Both methods are `pub` and keep their signatures.
  `cancel_outgoing` before the confirm now finds the sender and returns a
  `ResourceInitiatorCancel` packet with `OutboundCancelled`.
- `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_reject.rs`
  (new): the listener arms `set_max_request_size(1024)`, the connector sends
  a 4 KiB random request Resource and must see `OutboundRejected`, then a
  256-byte request on the same link must complete, and
  `Transport::stop_interface` on the listener must return within 5 s. On
  `73e04b76` the reject bytes leave the wire before the re-lock, so the
  connector still sees `OutboundRejected`; the listener's handler then wedges
  and the test times out waiting for the second request's `Complete`.
- `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_resources_reject_response.rs`
  (new): the other reject branch. The connector bounds its request's
  response at 1024 bytes with `send_request_resource_with_max_response_size`,
  the listener's 4 KiB response must see `OutboundRejected`, a 256-byte
  response on the same link must complete, and `Transport::stop_interface`
  on the connector must return within 5 s. On `73e04b76` the connector's
  handler wedges after the reject, as the listener's does in the request-size
  test.
- `crates/libs/rns-transport/src/resource/tests_split_unconfirmed.rs` (new):
  nine ResourceManager tests for the unconfirmed sender (an early part
  request is served, nothing is retried, and the confirm leaves the sender
  `Transferring` with later requests still served; a failed confirm drops
  the sender and its tail chain; a local cancel before the confirm returns
  an initiator cancel; a sequencing-error request before the confirm leaves
  the sender `Failed` and the next poll reports it once; link teardown
  before the confirm fails the sender once and the late confirm is a no-op;
  a repeated confirm leaves an advertised sender alone and the advertisement
  budget then runs as usual; a failed confirm settles only the hash it
  names; a single-part sender whose only part was served before the confirm
  is `AwaitingProof` afterwards, is not re-advertised by the retry poll, and
  completes on the proof; the same sender without a proof is dropped once
  the bounded proof budget is spent). The first, third and fourth
  (`a_sender_failed_before_the_dispatch_confirm_stays_failed`) fail on
  `73e04b76`; the fourth also fails on `1365b6a2`, where the confirm still
  read `Advertised`; the first and the last two fail on `40b392b7`, where the
  confirm left a served sender in `Advertised` and the retry poll re-sent
  the advertisement. The split fixture uses random bytes so its first
  segment keeps more than one part.
- `crates/libs/rns-transport/src/resource/tests_split_unconfirmed_served.rs`
  (new): six ResourceManager tests for a sender that served parts before the
  confirm, on the `tests_split_unconfirmed.rs` fixtures (a repeated confirm
  leaves a `Transferring` sender alone and later requests are still served;
  a repeated confirm leaves an `AwaitingProof` sender alone and the proof
  still completes it; a failed confirm after served parts drops the sender
  and its tail chain and a later request is not served; a proof that lands
  before the confirm completes the sender and the late confirm is a no-op;
  a split send whose first segment served a part before the confirm hands
  off to the second segment on the proof, and that segment's advertisement
  is live in the retry poll; a remote cancel after served parts and before
  the confirm drops the sender as `OutboundRejected` and the late confirm is
  a no-op). The first, second and fifth fail on `40b392b7`, where the
  confirm left a served sender in `Advertised` and the retry poll re-sent
  the advertisement.
- `crates/libs/rns-transport/src/resource/tests_split_lazy.rs`: the
  `split_send_builds_only_the_first_segment_up_front` assertion is rewritten
  to the new placement; `tests_timeouts.rs` and `tests_timeouts_cleanup.rs`
  lose their `pending_outgoing` asserts and `tests_timeouts.rs` gains an
  `outgoing_segment_chains.is_empty()` assert.
- `crates/libs/rns-transport/src/transport/tests.rs` and
  `crates/libs/rns-transport/src/resource/tests.rs`: two `include!` lines
  in the former, two in the latter.
- `crates/libs/rns-transport/CHANGELOG.md`: two `### Fixed` bullets under
  `## 0.14.1`, including the `track_prepared` /
  `confirm_outbound_dispatch` semantics note.

Fork commits `e69eff43` and `49923b1a` (B4, B5, advert cap, additive API):
harden the hex parsers, make announce building non-fatal, drop over-cap Resource advertisements, and add
the additive lifecycle and helper API. The second commit adopts the
destination-address known-answer test and the advert-cap boundary tests.
Every public change is additive; no existing signature, enum or public field
changes.

- `crates/libs/rns-transport/src/hash.rs`
  (`AddressHash::new_from_hex_string`) and
  `crates/libs/rns-transport/src/identity.rs`
  (`Identity::new_from_hex_string`, `PrivateIdentity::new_from_hex_string`,
  new private `decode_key_pair_hex`): the parsers byte-sliced the `&str`
  two chars at a time, which panics on a multibyte UTF-8 char at a slice
  boundary. All three now run `hex::decode` first and map any length or
  digit error to `RnsError::IncorrectHash`. `hash.rs` also gains
  `AddressHash::short()` (first eight hex chars) for warn-level log lines.
  Tests in `hash.rs` and `identity/tests.rs`: a correct-byte-length input
  with `U+00E9` straddling the first two-char slice and a non-hex ASCII
  input of the right length return `IncorrectHash` for each parser; the
  leading-char case panics with `end byte index 2 is not a char boundary`
  on `21b6dcb3`. Further tests for each parser: `U+00E9` straddling the
  last two-char slice and `U+1F600` in the middle return `IncorrectHash`,
  empty and odd-length input is rejected, uppercase hex is accepted; and
  `short_is_first_eight_hex_chars` in `hash.rs`.
- `crates/libs/rns-transport/src/transport/core.rs` (`send_announce`): the
  `.expect("valid announce packet")` is replaced by a warn (short
  destination hash and the error) and an early return. New
  `try_send_announce` beside it takes the destination guard in a scoped
  block, logs the same trace line as `send_announce`, builds the packet,
  drops the guard and returns the build error through
  `Result<(), RnsError>` (`Ok(())` means the packet was built and handed
  to the transport, not that an interface accepted it).
- `crates/libs/rns-transport/src/transport/mod.rs`: new private
  `manage_task: std::sync::Mutex<Option<JoinHandle<()>>>` field on
  `Transport` and the `mod lifecycle;` line; `Transport::new` in `core.rs`
  stores the `manage_transport` `JoinHandle` in that field.
- `crates/libs/rns-transport/src/transport/lifecycle.rs` (new):
  `Transport::stop` takes every interface worker tree with
  `take_worker_tree` and detaches the interfaces under one scoped
  `iface_manager` guard, waits for the workers, then cancels the token,
  takes the stored management task handle (std guard dropped before any
  await) and waits for it. The interface workers go first because one may
  be blocked handing a packet to the management task. The whole call shares
  a 5 s budget (`tokio::time::timeout_at`); a handle still running at the
  deadline is aborted and logged at warn with the interface's short hash.
  `Drop` stays cancel-only.
- `crates/libs/rns-transport/src/resource/advertisement_limits.rs`
  (`advertisement_exceeds_inbound_limits`): a new first branch, keyed on
  the new `pub(crate) MAX_REFERENCE_ADVERTISED_TRANSFER_SIZE`
  (`3 * MAX_EFFICIENT_SIZE`), logs at debug and rejects, mirroring the
  `ValueError("Invalid transfer size")` raised by `RNS/Resource.py:1374`.
  The 64 MiB `MAX_INBOUND_RESOURCE_TRANSFER_SIZE` branch below it is
  unreachable while the reference cap is the smaller one; it is kept so the
  upstream diff stays small and because the receiver re-checks that cap.
  `MAX_EFFICIENT_SIZE` is unchanged.
- `crates/libs/rns-transport/src/destination/link_parts/link_sections/remove_channel_handler.rs`:
  `Link::rtt()` exposes the `rtt` field: set on activation on the initiator
  (`RNS/Link.py:419`); on the responder set to the larger of its own
  measurement and the value in the initiator's RTT packet
  (`RNS/Link.py:518-522`), zero until then.
- `crates/libs/rns-transport/src/destination_hash.rs`:
  `destination_address(name_hash, identity_hash)` computes the address the
  way `create_address_hash` in `destination_parts/destination.rs` does
  (`RNS/Destination.py:116-130`), with a unit test against
  `SingleInputDestination::new` for three names.
- `crates/libs/rns-transport/src/lib.rs`: documented `pub use rand_core;`
  and `pub use rmpv;`.
- `crates/libs/rns-transport/src/resource/tests.rs`:
  `resource_manager_rejects_advertisement_over_transfer_size_limit` is
  renamed `..._over_reference_transfer_size_limit` and its bounds move to
  `3 * MAX_EFFICIENT_SIZE` (plus one rejected, exactly at the cap
  accepted); the old second half, which accepted a 64 MiB single-segment
  advertisement, fails on the new guard by design. One `include!` line for
  the file below.
- `crates/libs/rns-transport/src/resource/tests_advert_limits.rs` (new):
  the first segment of a 64-segment split Resource at `MAX_EFFICIENT_SIZE`
  per segment (`d` at 64 times that) is admitted; a well-formed
  advertisement after a dropped over-cap one is still admitted on the same
  link; and the cap sits exactly at `3 * MAX_EFFICIENT_SIZE` (a single
  segment with `t` at the cap is admitted and requests parts, `t` one byte
  above it gets no reply and no receiver).
- `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_lifecycle.rs`
  (new, two `include!` lines in `transport/tests.rs` for this file and the
  probe file below): `Link::rtt` is
  non-zero and below the loopback timeout on both ends; `Transport::stop`
  on the listener returns within 5 s, leaves `interface_hashes()` empty,
  the server status `closed` and the port bindable, and a second `stop`
  plus the connector's `stop` return within 5 s; `send_announce` with
  `PACKET_DATA_MAX + 1` bytes of app data returns (panics with
  `valid announce packet` on `21b6dcb3`) and `try_send_announce` returns
  `Err(RnsError::OutOfMemory)` for it and `Ok` for a short payload; an
  advertisement with `t = MAX_REFERENCE_ADVERTISED_TRANSFER_SIZE + 1` sent
  on a live link produces no part
  request back and no resource event, and the link then carries a `Data`
  packet each way.
- `crates/libs/rns-transport/src/transport/tests_parts/two_transport_loopback_lifecycle_probe.rs`
  (new): a successful `try_send_announce` is observed by the peer with the
  same app data; `stop` on a transport that never attached an interface
  returns promptly, twice; `stop` releases a `TcpClient` stuck reconnecting
  to a dead port (the client is detached and its stream state is `closed`)
  and a second `stop` is a no-op; after `stop` on the listener the public
  API keeps answering within the budget without panicking
  (`try_send_announce`, `send_announce`, `send_to_in_links_with_report`
  reporting zero sent links, `add_destination`, the peer's
  `send_to_out_links_with_report` and the peer's own `stop`); `stop` on the
  listener returns within the budget while the peer floods announces and
  leaves the server `closed`; two concurrent `stop` calls on one transport
  both return and release the listening socket.
- `crates/libs/rns-transport/tests/crate_root_reexports.rs` (new
  integration test target): `rns_transport::rand_core::OsRng` drives the
  public constructors, `rns_transport::rmpv` round-trips a `Value`, and
  `destination_address` matches `SingleInputDestination::new` from outside
  the crate.
- `crates/libs/rns-transport/tests/destination_address_kat.rs` (new
  integration test target): three known-answer vectors computed
  independently with Python `hashlib` per `RNS/Destination.py:116-130`
  (`sha256(sha256(expanded_name)[:10] ++ identity_hash)[:16]`) pin the
  name hash, the 32-hex address and its `short()` prefix for
  `lxmf.delivery`, `rnstransport.probe` and `example_utilities.linkexample`;
  the first vector's address also round-trips through
  `AddressHash::new_from_hex_string`. This is the only check of
  `destination_address` against the reference algorithm rather than against
  `SingleInputDestination`, which shares its implementation.
- `crates/libs/rns-transport/CHANGELOG.md`: six `### Added` and three
  `### Fixed` bullets under `## 0.14.1`.

Fork commit `0fc93dd4`: Python-in-the-loop proof of multi-segment transfer
under broadcast off. Test-only; it pins the bound-interface dispatch patch
above against the reference implementation on either end.

- `crates/apps/reticulumd/tests/python_channel_interop_parts/multi_segment_python_interop.rs`
  (new): two ignored tests (they need a local Python Reticulum checkout).
  Both build the Rust `Transport` with broadcast off and move a `4 MiB + 1`
  byte response Resource, which spans five segments; the body is a run of
  SHA-256 blocks so it does not compress, and both ends compare SHA-256
  digests. In `rust_to_python_multi_segment_response_roundtrip` Rust is the
  requester: `Link::request_payload` plus `send_request_resource`; the
  receiver asserts five `SegmentComplete` events for the response, and the
  Python server reports what it served through a stdout pipe the test drains
  for the whole transfer. In
  `python_to_rust_multi_segment_response_roundtrip` Rust is the responder:
  the request arrives through `in_link_events` as a `Data` event with the
  `Request` context and is answered with `send_response_resource`. On
  `2079a74e` the Rust-serves case fails with `OutboundFailed` (`outbound
  resource failed before completion`) while the Rust-requests case passes;
  both pass on `0fc93dd4` in about 6 s.
- `crates/apps/reticulumd/tests/python_channel_interop.rs`: one `include!`
  line for the file above.
- `crates/apps/reticulumd/tests/support/python_channel_process.rs`: new
  `spawn_multi_segment_client`, which starts the Python client with the
  `multi-segment-response` payload kind and a 180 s client timeout.
- `crates/apps/reticulumd/tests/support/python_channel_endpoint.py`: new
  `multi-segment-response` payload kind. As a server, `_on_request` returns
  the hash-block body and prints `served_response_size` and
  `served_response_sha256`; as a client it sends `Link.request(data=None)`
  and prints `response_size`, `response_sha256` and `negotiated_mdu`.
- `crates/libs/rns-transport/CHANGELOG.md`: trailing clause of the
  B1 `### Fixed` bullet under `## 0.14.1`, added by the first release commit.

Fork commit `0197768d`: revise the smoke-script leg of the link-close patch.
This is a mixed commit; only the files below are the patch leg, so re-apply
those hunks rather than cherry-picking the whole commit.

- `tools/scripts/python-lxmd-rust-lxmd-smoke.sh`: no longer sets
  `NO_COLOR=1` for the Rust `lxmd` process. Both link-close waits now match
  the warn's own message text with the needle `close /[0-9a-f]{32}/`, so
  they no longer depend on how the log subscriber renders the target.
- `crates/libs/rns-transport/README.md`: the patch-list paragraph is
  reworded to describe the message-text needle.
- `crates/apps/reticulumd/tests/fork_publish_contract.rs`: the test
  `link_close_needle_is_derivable_from_the_surviving_warn` pins the needle
  to the surviving `warn!` and to both smoke-script wait sites.

Fork commits `0197768d` and `a3e0262c`: publish contract. Not a patch to the
crate, and the rename edits in these commits are not listed; the files are
named here because they appear in the table above. `0197768d` moves the
tag-matches-version guard into `tools/scripts/check-publish-tag-version.sh`,
called from `.github/workflows/publish-coyote-rns-transport.yml`, pins the
manifest and workflow tokens in
`crates/apps/reticulumd/tests/fork_publish_contract.rs`, and points
`tests/hil/cases/core.toml` at the real link-close test name; `a3e0262c` pins
the crate version and the `rns-core` dependency in the same test and extends
its old-name walk to `docs/status/`. The remaining files in that table under
`publish contract` (`docs/lxmf-rs-api.md`,
`docs/performance/tcp-connection-memory.md`, the two `docs/runbooks/` files,
the `docs/status/` JSON and Markdown files) only have the crate name
updated.

Fork commits `fd83a9f1`, `256936ca`, `e79b6026`, `a2e37568` and `5243a01d`:
release 0.14.1. The first bumps the crate version at every manifest,
consumer-snippet and contract-test site, regenerates `Cargo.lock`, promotes
`## Unreleased` in the crate `CHANGELOG.md`, adds two contract tests to
`crates/apps/reticulumd/tests/fork_publish_contract.rs` (every version site,
the dated `CHANGELOG.md` heading and the README policy tokens track the
crate version; the file table above names only existing files and the files
every release touches), and amends the `#610` row in
`docs/status/reticulum-parity-matrix.md`. The second adds two more contract
tests (root `VERSION` stays on the upstream baseline; every table row names
a patch the legend defines), sharpens the fixture comments and the lag report
in `multi_segment_python_interop.rs` and `python_channel_endpoint.py`, and
aligns the README's description of this ledger. The third adds a contract
test that the README rebase recipe runs the publish workflow's own dry-run
command with no `--registry` override, makes the row check match every
phrase of a patch cell against the legend, and names the lint-table patch in
the README patch list; it also hardens `multi_segment_python_interop.rs`,
whose child-stdout drain now skips an `InvalidData` line instead of stopping
and whose `wait_for_link_request` counts lagged events into its timeout
report. The fourth adopts the `release_notes_cite_files_that_exist_in_the_tree`
contract test. The fifth makes `two_transport_loopback_resources_gone_link.rs`
independent of the retry pump timing. The ledger-only commits that complete
this section are omitted here by convention. The link-close patch from the
`## 0.14.0` section below (`3f20c991`) is still carried; its crate sources
are unchanged since the tag and its smoke-script leg is superseded by
`0197768d` above.

## 0.14.0 (upstream 0.14.0)

The published tag `coyote-rns-transport-v0.14.0` is `b56452e6`.

Fork commit `3f20c991`: drop the stdout print on link close.

- `crates/libs/rns-transport/src/destination/link_parts/link_sections/next_watchdog_deadline.rs:143`
  (upstream site, inside `Link::finalize_local_close`): the line
  `println!("{}", link_close_line(&self.id));` is removed. The
  `log::warn!("close {}", self.id);` immediately after it survives and
  carries the same information through the logging facade.
- `crates/libs/rns-transport/src/destination/link_parts/clamp_link_signalling.rs`:
  `link_close_line` gains `#[cfg(test)]`; its only remaining caller is the
  compatibility-marker unit test.
- `crates/libs/rns-transport/src/no_stdout_prints_tests.rs` (new): source
  sweep test that walks `src/`, skips test files and inline test modules,
  and fails if any remaining line invokes `print!`, `println!`, `eprint!`,
  `eprintln!` or `dbg!`.
- `crates/libs/rns-transport/src/lib.rs`: registers `no_stdout_prints_tests`
  under `#[cfg(test)]`.
- `tools/scripts/python-lxmd-rust-lxmd-smoke.sh`: sets `NO_COLOR=1` for the
  Rust `lxmd` process so the smoke script's "link close" wait can match the
  plain `warn!` rendering now that the stdout line is gone (superseded on
  `main` by `0197768d`; see `## 0.14.1`).
