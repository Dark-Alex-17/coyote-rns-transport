# coyote-rns-transport

## What this is

[Coyote](https://github.com/Dark-Alex-17/coyote) is an LLM runtime and agent
CLI whose `.mesh` feature connects Coyote instances over Reticulum. This crate
is Coyote's published fork of the upstream `reticulum-rs-transport` crate from
[LXMF-rs](https://github.com/FreeTAKTeam/LXMF-rs): the transport, link,
interface, receipt, and resource layers of the Reticulum network stack.

### Why the fork exists

Coyote's mesh (LXMF messaging between peers, a LAN AutoInterface, and a local
`rnsd` the sessions attach to as shared-instance clients) needs transport
surface upstream `reticulum-rs-transport` does not expose: link request
handlers and what became of the response they sent, the resolved description
of an announced destination, a responder's cap on the size of the response it
sends, the shared-instance client's connection state and tunnel opt-in, an
interface's connect and peer counts, an rnsd RPC client for its interface
statistics and path table, and the emission time of an announce, plus a
handful of behaviour fixes. Publishing the fork lets Coyote pin it from
crates.io instead of a git dependency. The fork started as upstream `0.14.0`
plus one patch, the removed `println!` of the `link: close <id>` line (the
`log::warn!` beside it already records the close); everything since is in
the ledgers named below.

### What differs from upstream

Apart from the [patch list](#patch-list) and the API breaks `CHANGELOG.md`
lists under `### Breaking`, only the package name changes: the library target
stays `rns_transport`, so every `use rns_transport::...` path written against
upstream resolves unchanged against this crate. The fork-only surface the
sections below document, by theme (the smaller additions with no section of
their own are in the [Patch list](#patch-list)):

- [Request handlers](#request-handlers):
  `SingleInputDestination::register_request_handler` and
  `deregister_request_handler`, the `RequestHandler` trait, `InboundRequest`,
  `RequestAllow` and `RequestResponse`; the responder cap
  `set_max_response_size`; response outcome tracking through
  `InboundRequest::track_outcome` and `into_parts`, `ResponseOutcomeReceiver`
  and `ResponseOutcome`.
- [Sending requests](#sending-requests): `Transport::request`,
  `RequestOptions` (with `with_max_response_size`), `RequestReceipt` and
  `RequestError`.
- [Delivery proofs on a link](#delivery-proofs-on-a-link):
  `Link::set_proof_strategy` and `Link::set_proof_requested_callback`,
  per-link settings of upstream's `ProofStrategy` and
  `ProofRequestedHandler`; `SingleInputDestination::set_link_proof_strategy`;
  `LinkEvent::PacketProven` and `Transport::prove_link_packet`.
- [Outbound resource outcomes](#outbound-resource-outcomes):
  `Transport::send_resource_with_outcome`,
  `send_request_resource_with_outcome` and
  `send_response_resource_with_outcome`, `OutboundOutcome`, `OutboundResult`
  and `OutboundFailure`.
- [Opening links and admitting resources](#opening-links-and-admitting-resources):
  `Transport::destination_desc` and `Transport::resolve_destination` (the
  resolved description of an announced destination, held or fetched),
  `Transport::set_resource_accept_hook` and `AnnounceEvent::is_path_response`;
  in the announce paragraph of the same section, the emission time of an
  announce: `AnnounceEvent::emitted` and `Transport::latest_announce_emitted`.
- [Attaching to a shared instance](#attaching-to-a-shared-instance):
  `Transport::attach_shared_instance`, `detach_shared_instance` and
  `shared_instance`, `SharedInstanceEndpoint`, `SharedInstanceOptions`
  (`with_state_events`, `with_first_connect_timeout`,
  `with_disconnect_reasons`, `with_tunnel_synthesis` and
  `allow_remote_endpoint`) and `SharedInstanceEvent`;
  `Transport::announce_destinations_to_shared_instance`;
  `Transport::interface_events` with `InterfaceEvent` and
  `InterfaceEventKind`; `Transport::interface_connect_count` and
  `Transport::interface_peer_count`.
- [Reading rnsd's interface statistics](#reading-rnsds-interface-statistics):
  `interface_stats`, `RpcEndpoint`, `RpcKey`, `InterfaceStats`,
  `InterfaceStat` and `RpcError` in
  `rns_transport::transport::shared_instance_rpc`, the client side of rnsd's
  `get_interface_stats` RPC.
- [Driving rnsd's path table](#driving-rnsds-path-table): `path_table`,
  `next_hop_interface_name`, `drop_path`, `drop_all_via`,
  `first_hop_timeout`, `drop_path_settled`, `PathRow` and `PathState` in
  `rns_transport::transport::shared_instance_rpc`, the client side of the
  path requests rnsd serves rnpath; in-process, `Transport::path_interface`
  and `PathIface` in `rns_transport::transport`, the interface one path
  rests on with its display name and learn time.
- [Reading rnsd's announce rate table](#reading-rnsds-announce-rate-table):
  `rate_table`, `blocked_until`, `RateEntry` and `RpcError::NotServed` in
  `rns_transport::transport::shared_instance_rpc`, the client side of the
  `rate_table` request rnpath reads.

The [Patch list](#patch-list) is the per-release summary of what each release
changed and why, with `docs/fork/PATCHSET.md` as the per-file, per-commit
ledger behind it;
[Known divergences from Python RNS](#known-divergences-from-python-rns) is the
parity ledger; the API breaks are under `### Breaking` in `CHANGELOG.md`.

### How it tracks upstream

The version follows cargo semver relative to the upstream baseline. `0.14.0`
is upstream `0.14.0` renamed, with the link-close patch applied. A fork
release that only fixes bugs, or adds API a consumer need not opt into, bumps
the patch digit; a fork change that breaks the public API bumps the minor
digit, and `0.15.0` is the first such minor bump; its breaking changes are
listed under `### Breaking` in `CHANGELOG.md`. A fork release that adds public
API without breaking any may bump the minor digit too, so the digit tells a
consumer there is new surface to opt into; `0.17.0` is the first such additive
minor, and its `### Breaking` says so in place of a list. When upstream ships a
release the fork is rebased onto it and takes the first version above both the
upstream number and the fork's last published number: the next minor digit
when the rebase breaks the fork's public API, the next patch digit otherwise.

Upstream is [LXMF-rs](https://github.com/FreeTAKTeam/LXMF-rs); the
[Rebase recipe](#rebase-recipe) is how a new upstream release is taken onto
the fork. The licence is upstream's, see [Licence](#licence).

## Consumer

```toml
[dependencies]
coyote-rns-transport = "0.19.3"
```

```rust
use rns_transport::destination::link::Link;
```

Replace upstream `reticulum-rs-transport` with this crate rather than adding
it alongside: both crates have the library name `rns_transport` and cannot
coexist in one dependency graph.

## Request handlers

A `SingleInputDestination` answers link requests through handlers registered
by path, as `RNS.Destination.register_request_handler` does. A handler is a
closure (or a `RequestHandler` impl) that receives the `InboundRequest` and
returns a future of `Option<RequestResponse>`:

```rust
use std::sync::Arc;
use rns_transport::destination::request::{InboundRequest, RequestAllow, RequestResponse};

destination.lock().await.register_request_handler(
    "/echo",
    Arc::new(|request: InboundRequest| async move {
        Some(RequestResponse::Value(request.into_data()))
    }),
    RequestAllow::All,
    true,
)?;
```

Registering a path again replaces the earlier handler;
`deregister_request_handler(path)` removes it and returns whether one was
registered (`RNS/Destination.py:400-412`). `RequestAllow` carries the three
policies of `RNS/Destination.py:74-77`: `None` answers nobody, `All` answers
every peer, and `List(HashSet<AddressHash>)` answers only a peer that
identified itself over the link with one of the listed identity hashes
(`RNS/Link.py:821`); a request the policy denies, one from an unidentified
peer included, is dropped with a debug log (`RNS/Link.py:855`). A handler
that returns `None` sends no response at all. Each handler runs on a task of
its own with no concurrency cap, so a slow handler holds up only its own
request; a handler that needs a bound holds its own `Semaphore`. A handler
that panics is caught and logged at warn, and its request goes unanswered.

`set_max_request_size`, `clear_max_request_size` and `max_request_size` on
the destination bound the packed size of a request it answers
(`RNS/Destination.py:369-379`); with no limit set every size is accepted. A
request that fits the link MDU arrives as one packet and is measured against
the limit before any handler runs (`RNS/Link.py:999-1001`). A larger request
arrives as a request Resource, measured against the limit at its
advertisement, before any part is accepted (`RNS/Link.py:1036-1042`): an
oversize one is rejected there, which the requester sees as
`ResourceEventKind::OutboundRejected` and as `RequestError::Rejected` on its
receipt. Once an accepted request Resource is assembled the same handler
runs, with the request id recomputed from the assembled bytes.

`InboundRequest::requested_at` is the requester's timestamp, read from any
msgpack integer or float, so a request Reticulum-Go stamps with an integer
is answered like one Python stamps with `time.time()`. A request whose
timestamp is not a number is dropped with a debug log (see Known
divergences). No request-age window applies, as in Python, which has none:
Reticulum-Go drops a request stamped more than 300 s in the past or more
than 60 s in the future (its `pkg/link/constants.go:63`, `:67`), and this
crate answers it.

`set_max_response_size`, `clear_max_response_size` and `max_response_size`
on the destination bound the size of a response it sends; with no limit set
every size goes out. The cap covers the responses the dispatcher sends for
the destination's registered handlers; `Transport::send_response` and
`Transport::send_response_resource` are addressed to a link, not a
destination, and are not measured. The dispatcher measures a `Value` or
`Bytes` response as its packed `[request_id, body]` frame, before the MDU
check that would turn an oversize frame into a Resource, and a
`RequestResponse::Resource` as the size its advertisement carries, the
uncompressed `data` together with the packed metadata and its length prefix
(a metadata-less Resource measures as its data alone), like
`max_request_size`, which reads the advertised size rather than the
compressed one. A packet response is measured here as its whole
`[request_id, body]` frame while the requester measures the packed body
alone, so for the packet form the responder refuses first; for the Resource
form both caps read the advertised size and compose at one number. A
response at the cap goes out; one over it is not sent at all: the
dispatcher logs one warn naming the request id, the link, the measured
length and the cap, and a handler that tracked its outcome resolves
`ResponseOutcome::TooLarge { len, max }`. A handler that did not track is
told nothing, and the requester sees an unanswered request. The
requester's cap on what it will accept is
`RequestOptions::with_max_response_size`; `set_max_response_size` is the
responder's cap on what it will send. Python has no responder cap:
`handle_request` sends whatever the handler returns (`RNS/Link.py:846-852`).

Between a link and the transport's request dispatch worker sits a bounded
queue of 1024 requests; a full queue drops the request with a debug log
rather than blocking the link. This is a resource limit, not a protocol
difference: Python starts a thread per request and has no bound
(`RNS/Link.py:1004-1005`). A request arriving on a link that is not
`Active` is ignored at the link with a debug log (`RNS/Link.py:805`). The
worker drops, each with a debug log and never a panic, a malformed request
frame, a request naming a destination the transport does not hold, a request
over the destination's `max_request_size`, a request whose path hash has no
handler, and a request a `RequestAllow` policy denies.

On the response side, a `Value` or `Bytes` that fits the link MDU goes out as
one packet, never compressed; one that outgrows the MDU travels as a Resource
whose data is the whole `[request_id, body]` envelope. A
`RequestResponse::Resource { data, metadata }` always travels as a Resource
whose data is the raw `data`, with the packed metadata ahead of it. A Python
requester reads a response Resource as a file response only when it carries
metadata (`RNS/Link.py:902-912`), so a `Resource { metadata: None }` answer is
unpacked as an envelope there and is only for a peer that expects raw bytes.
Both advertise the request id in `q` with the response flag `p` set, and both
honour the registration's `auto_compress`. A response Resource reaches the
requester through `Transport::resource_events()` and resolves its
`RequestReceipt`.

A handler that wants to know what became of its response calls
`request.track_outcome()` before `into_data` consumes the request and gets
a `ResponseOutcomeReceiver`, a future the dispatcher resolves after the
handler has returned, so it is awaited outside the handler. The
`ResponseOutcome` it resolves to is `#[non_exhaustive]`: `Resource` carries
the `OutboundResult` of every response that leaves as a Resource, the
`Resource` form and an oversize `Value` or `Bytes` alike; `Packet` says the
`RESPONSE` packet reached at least one interface, and no more, since a packet
response is never proved (see Delivery proofs on a link); `TooLarge` says
the destination's `max_response_size` refused the response and nothing left,
its `len` the measured size and `max` the cap; `NotSent` covers a handler
that returned `None`, a link that could no longer exchange data, a send that
failed before dispatch, a handler that panicked after tracking, and a
response task that `Transport::stop` or `cancel` aborted before the outcome
was known: every path that drops the sender. Calling `track_outcome` a
second time resolves the earlier receiver as `NotSent`. Python has no
counterpart: `handle_request` sends and keeps nothing (`RNS/Link.py:846-852`).

A handler that wants the request body owned before it decides whether to
watch the response calls `into_parts` instead, which consumes the request
and returns the data and a `ResponseOutcomeTracker`; the tracker's `outcome`
hands out the `ResponseOutcomeReceiver` under the same rule as
`track_outcome`, armed inside the handler before it returns. A tracker
dropped without being armed leaves the slot as it was: with no earlier
`track_outcome`, the dispatcher logs nothing and resolves nothing, so a
handler that chose not to watch leaves no "outcome receiver dropped" line
behind.

`LinkEvent::Data` with `PacketContext::Request` keeps posting for every
inbound request packet, its `LinkPayload` carrying the request id, and
`ResourceEventKind::Complete` with `is_request` for every assembled request
Resource; the same packet or Resource is handed to the dispatcher. A request
whose path has a registered handler is answered by that handler, and
broadcast consumers must not answer it.

## Sending requests

`Transport::request` sends a request over an active link and returns a
`RequestReceipt`, as `RNS.Link.request` does. The request goes out as one
packet when it fits the link MDU and as a request Resource otherwise; the
response is matched to the receipt as it arrives, as a packet or as a
Resource, so nothing has to be read from the broadcast streams:

```rust
use rns_transport::{destination::request::RequestOptions, rmpv};

let receipt = transport
    .request(&link_id, "/echo", rmpv::Value::from("ping"), RequestOptions::default())
    .await?;
let response = receipt.response().await?;
assert_eq!(response.value(), Some(&rmpv::Value::from("ping")));
```

The receipt is `Clone`, and `response()` resolves on any clone once the
request is `Ready` or `Failed`; a second call returns the same outcome. A
packet-form request goes `Sent -> Ready`, or `Sent -> Receiving -> Ready`
when the response is a Resource; a resource-form request reaches `Delivered`
when its Resource completes, and only a resource-form request ever reports
`Delivered`. `status()` reads the current status and `subscribe()` returns a
tokio `watch` receiver that reports each change from then on. A `watch`
keeps only the latest value, so quick successive changes coalesce and a fast
`Sent -> Ready` can skip `Receiving`; the sender is dropped when the request
concludes, so `changed()` returns an error after the final status and
`borrow()` keeps it. `request_id()` is the id the responder knows the request
by. `progress()` is the share of the response received, `0.0` to `1.0`
(`RNS/Link.py:1429`, `:1439`), counted across every segment of a split
response; a packet response jumps straight to `1.0`. `response_size()` is
`d` of the first response advertisement or the packed body length of a
response packet (`RNS/Link.py:1057-1058`, `:1016`), and
`response_transfer_size()` is `t` summed over the response segments or the
same figure as `response_size()` for a packet (`:1059-1061`); both are
`None` until a response arrives. `started_at()` is the send for a
packet-form request (`RNS/Link.py:1331-1334`) and `None` for a resource-form
one until it reaches `Delivered` or a response Resource is admitted,
whichever comes first (`:1370-1371`, `:1062-1063`); `concluded_at()` is set
once the receipt is `Ready` or `Failed`.

The timeout defaults to `rtt * 6 + 11.25 s` (`RNS/Link.py:491`,
`RNS/Resource.py:118`) and `RequestOptions::with_timeout` overrides it. Two
clocks exist: a packet-form request counts from the send, a resource-form
request from `Delivered`, when the request Resource has been proved
(`RNS/Link.py:1370-1373`). No clock runs while the request Resource is in
flight or while a response Resource is being received (`Receiving`,
`RNS/Link.py:1389`); the Resource's own outcome decides those. A receipt
still waiting when its clock runs out fails with `RequestError::Timeout`,
in any status except `Receiving`, the packet form in `Sent` included; Python
fails only a `Delivered` receipt (see Known divergences). The other failures:
a link that closes, from either side, fails every pending receipt with
`LinkClosed`, as does `Transport::stop()` within its budget; a request Resource the
responder refuses fails `Rejected`; one that cannot be sent, exhausts its
retries or is cancelled through `Transport::cancel_resource` fails `Send`; a
response Resource that fails in transfer fails `Receive`; a response that is
not a `[request_id, body]` envelope, names another request, or carries
metadata that is not msgpack fails `Decode`; and a response over the size
limit fails `Oversize`. `RequestError` is `#[non_exhaustive]`.

`RequestOptions::with_max_response_size` is measured against the uncompressed
size of the response: the packed body of a response packet or the advertised
data size of a response Resource. A response Resource over the limit is
refused at its advertisement, a response packet over it is dropped, and a
response Resource that assembles over it (the advertised size was the peer's
claim) is failed after assembly; each of the three fails the receipt with
`Oversize`; the packet case and the check after assembly are stricter than
Python (see Known divergences). An over-limit packet Response is the one
`LinkEvent::Data` the link withholds, and a response Resource that assembles
over the limit has its `Complete` withheld.

Every request packet the link sends, however it was built, and every
Resource sent through `send_request_resource*` solicits its response; a
response Resource advertised for a request nothing on the link sent is
dropped without a reject. The solicitation lasts the default request timeout,
counted from the send for a request packet and from the request Resource's
delivery for `send_request_resource*`, unless a response Resource is being
received, in which case that Resource's own outcome ends it. An id a
`Transport::request` receipt owns is solicited for the receipt's own timeout
instead, default or not. How this receipt-less record differs from Python's
receipt-only bookkeeping is under Known divergences.

A response Resource with metadata is a file response, read through
`RequestResponseData::data()` and `metadata()`; every other response is the
envelope body, read through `value()`, or `into_value()` to take it. Dropping
every clone of a receipt does not cancel the request: the responder still
serves it and the response still reaches the link's broadcasts, less the two
over-limit cases above. A request on a link that is not `Active` (`Stale`
included) is refused with `RnsError::ConnectionError` before anything is
sent (see Known divergences).

## Delivery proofs on a link

A plain Data packet sent on a link is proved by the peer by default
(`ProofStrategy::All`, below; `RNS/Link.py:950-962`),
and the proof posts `LinkEvent::PacketProven { packet_hash }` on the link's
event stream, on whichever side sent the packet, once per packet: the hash is
recorded when the packet is sent and the first valid proof naming it consumes
the record, the way Python's proof removes the one outstanding receipt it
validates (`RNS/Transport.py:2748-2761`). A link remembers at most 1024
unproved sent packets, oldest dropped first, so a proof for a dropped record
posts nothing. Requests, responses and Resource packets are never recorded or
proved, and a Channel frame, though proved, posts no `PacketProven`. Every
validly signed link proof, a Channel frame's proof included, reaches the
transport's `ReceiptHandler` as a `DeliveryReceipt` whose `link_id()` names
the link, and so does a replayed proof the ingress packet filter lets
through (one the bounded duplicate cache has forgotten); the receipt is not
filtered by the record. The request layer's own `RequestReceipt` is the
delivery signal for a request. A stock Python peer never proves a link
packet, and Python records and culls its receipts differently (see Known
divergences).

Whether a link proves a plain Data packet it receives is its `ProofStrategy`
(`Link::set_proof_strategy`, default `All`, so every link proves unless told
otherwise). `App` consults a `ProofRequestedHandler` per packet
(`Link::set_proof_requested_callback`) and proves nothing when none is
registered; a link accepted by a destination copies
`SingleInputDestination::link_proof_strategy` and the destination's
`proof_requested_callback` at accept (`set_link_proof_strategy`, default
`All`), while an out-link has no destination to copy from and must be set
directly. `None` never auto-proves. Channel frames are proved under every
strategy (`RNS/Link.py:1151`). An application that holds a packet back
proves it later from `LinkPayload::packet_hash` through
`Transport::prove_link_packet`, which works under any strategy; under `All`
it is a second proof the sender ignores, its one record already consumed.
`prove_link_packet` refuses an unknown link as `InvalidArgument` and a link
it holds but that is not `Active`, or whose proof cannot be sent, as
`ConnectionError`; a closed link reads `ConnectionError` only
until the link-maintenance pass (at most 1 s later) evicts it, after which
it is unknown and reads `InvalidArgument`. A Python application does the
same with `packet.prove()` (`RNS/Packet.py:336-341`), and its link proves
by the destination's `proof_strategy`, `PROVE_ALL` or `PROVE_APP`
(`RNS/Link.py:961-968`), one setting that this crate keeps apart from the
opportunistic `proof_strategy` (see Known divergences).

## Outbound resource outcomes

`Transport::send_resource_with_outcome`, `send_request_resource_with_outcome`
and `send_response_resource_with_outcome` are the existing `send_*` entry
points plus an `OutboundOutcome`, returned as `(Hash, OutboundOutcome)`: a
future that resolves once, with the verdict `resource_events()` reports for
the same transfer. `OutboundResult`, `OutboundFailure` and `RejectReason`
are `#[non_exhaustive]`, so a match on any of them keeps a wildcard arm:

```rust
use rns_transport::resource::OutboundResult;

let (hash, outcome) = transport
    .send_resource_with_outcome(&link_id, payload, None, true)
    .await?;
match outcome.await {
    OutboundResult::Complete => log::info!("{hash} proven"),
    OutboundResult::Failed(failure) => log::warn!("{hash} failed: {failure:?}"),
    OutboundResult::Rejected(reason) => log::warn!("{hash} refused: {reason:?}"),
    OutboundResult::Cancelled => log::info!("{hash} cancelled here"),
    _ => log::warn!("{hash} ended with a verdict this match predates"),
}
```

`Complete` when the peer proves the final segment; a split resource resolves
once, when its last segment concludes, not per segment. `Failed(failure)`
when the transfer stops without a proof: `NotSent` when the advertisement
was never dispatched, a verdict the three `send_*_with_outcome` entry points
never hand out, since they return `Err(ConnectionError)` instead of the
outcome when the advertisement does not leave; it reaches only a caller of
`ResourceManager::track_prepared_with_outcome` that follows up with
`confirm_outbound_dispatch(.., false)`. `RetriesExhausted` when the retry
budget ran out while the resource was advertised, transferring or awaiting
its proof, `Segmenting` when a later segment of a split resource could not
be built or the peer's requests put the sender in a failed state, and
`LinkClosed` when the link went away under the transfer. `Rejected(reason)`
when the peer refused the transfer: a refusal arrives as a receiver cancel
carrying only the resource hash (`RNS/Resource.py:155-165`), so the sender
never learns the peer's motive and `RejectReason::PeerCancelled` is the only
variant; the enum is `non_exhaustive`, so a future variant is not a breaking
change; it implements `Display`. `Cancelled` after
`Transport::cancel_resource`. Every terminal path goes through one exit, so
the outcome and the `ResourceEventKind` published for the hash cannot
disagree. Dropping the outcome cancels nothing: the transfer runs on and
`resource_events()` still carries its terminal event. A transport dropped
before a verdict resolves the outcome `Failed(LinkClosed)` rather than
leaving it pending; `Transport::stop()` does the same for every transfer on
a link its sweep locks within the 5 s stop budget, and a transfer on a link
it had to skip keeps its outcome until the transport is dropped. A link id
the transport does not hold is refused with `Err(InvalidArgument)` before
any advertisement exists, the answer the plain `send_*` entry points gave
before, and `Err(ConnectionError)` from the send means the advertisement
never left, so in neither case is there a transfer to follow. For a request
Resource, a destination whose `max_request_size` the advertisement exceeds
refuses it with a receiver cancel (`RNS/Link.py:1036-1042`), read as
`Rejected(PeerCancelled)`; the outcome says nothing about the response,
which arrives through `resource_events()` as before. For a response
Resource, a requester whose `max_response_size` it exceeds refuses it the
same way (`RNS/Link.py:1044-1051`), and one that no longer expects a
response under the request id drops the advertisement without answering
(`RNS/Link.py:1046-1047`), so that outcome ends in
`Failed(RetriesExhausted)`.

## Opening links and admitting resources

`Transport::link` returns `Result<Arc<Mutex<Link>>, RnsError>` and fails
fast with `RnsError::NoPath` when the path table has no next hop for the
destination and the transport's `broadcast` is off: the request would have
been dropped as `DroppedNoRoute` on the way out, and the caller learned of
it only when the pending link outlived its establishment timeout. That
timeout is sized from the path as `RNS.Link.__init__` sizes it, the first
hop's timeout plus `ESTABLISHMENT_TIMEOUT_PER_HOP` for every hop to the
destination, and a destination without a path entry counts as
`PATHFINDER_M` hops, so the wait ran to minutes rather than seconds.
`NoPath` sends nothing: no link request and no path request. A caller that
wants to discover the destination first asks with `Transport::request_path`
and waits with `Transport::await_path`, then calls `link`. With `broadcast`
on the request still goes out on every outgoing interface, as
`RNS/Transport.py:1439-1443` floods a packet without a path entry.
`RnsError` is `#[non_exhaustive]`, so a match on it keeps a wildcard arm.

`delivery::await_link_activation` returns as soon as the link it waits on
is closed, with `io::ErrorKind::ConnectionAborted` and the close reason
(`Timeout`, `InitiatorClosed`, `DestinationClosed`; `unknown` when the link
carries none) in the message: the link's `Closed` event on
`Transport::out_link_events` wakes the wait, which then reads the reason
from the link. Its own deadline still answers `TimedOut`, and a gone event
channel answers `UnexpectedEof`. A caller that passes a long wait on a link
whose establishment times out therefore learns of it at the close, not at
the deadline. With `broadcast` on, a `link` to a destination without a path
entry is given the transport-sized establishment timeout, the first hop's
6 s plus 6 s for each of `PATHFINDER_M` (128) hops, about 774 s (exact when
the path table holds no first-hop metrics for the destination), and since
the request is sent once that timeout is the only bound on such a link; a
caller that wants a shorter one sets `Link::set_establishment_timeout` on
the returned link before it waits.

`Transport::destination_desc` returns `Option<DestinationDesc>` for a
destination learned from an announce (the same map is also filled when a
cached path table is restored), `Some` exactly when
`Transport::destination_identity` is `Some`. The desc's `name` is the
announce's truncated name hash as `DestinationName::new_from_hash_slice`
stores it, not the full hash `DestinationName::new` computes, so compare
names with `as_name_hash_slice()` rather than against a freshly built
`DestinationName`. The entry outlives `Transport::expire_path`, which
touches only the path table, and is removed only by
`Transport::deregister_destination`. The desc is the argument
`Transport::link` takes, though the link still needs a path
as described above.

`Transport::resolve_destination` is `destination_desc` and
`Transport::await_path` in one call, taking the address and a `Duration`
timeout and returning the same `Option<DestinationDesc>`. A destination the
transport already knows answers at once and no path request goes out. A
zero timeout is a cached lookup alone and returns `None` for an unknown
destination without sending anything. Otherwise exactly one path request is
attempted, a `Broadcast` on every outgoing interface as
`Transport::request_path` sends it, and the call waits until a path is
learned, polling every 50 ms or the time left, whichever is shorter, or the
timeout passes, returning `None` after it. A timeout the clock cannot hold,
`Duration::MAX` included, waits indefinitely instead of panicking. The desc
and the path table can part ways: a destination
`Transport::deregister_destination` removed while its path table entry stands
answers `None` at once with no request, since `await_path` takes the standing
path as its answer, and a destination whose desc is still held but whose path
`Transport::expire_path` or aging removed answers `Some` at once with no
request, so a caller that then needs a next hop for `Transport::link` still
calls `await_path` itself. The convenience is fork-only: a Python
application writes the same by hand with `RNS.Transport.request_path`
(`RNS/Transport.py:3279`), a `RNS.Transport.has_path` poll
(`RNS/Transport.py:3126`) and `RNS.Identity.recall`.

Looking up a learned destination and opening a link with it, on the transport
that learned the announce and with `destination_hash` the `AddressHash` the
announce carried:

```rust
use rns_transport::destination::DestinationName;

let desc = transport
    .destination_desc(&destination_hash)
    .await
    .ok_or("the announce has not been learned yet")?;
assert_eq!(
    desc.name.as_name_hash_slice(),
    DestinationName::new("example", "echo").as_name_hash_slice(),
);
let link = transport.link(desc).await?;
```

`crates/libs/rns-transport/tests/destination_desc_api.rs` runs this snippet
verbatim on a transport that learned the announce over a loopback `TcpClient`
and reads the link's `Activated` event back on the announcing side.

`AnnounceEvent::is_path_response` is true for an announce the destination
sent in answer to a path request, which it files under
`PacketContext::PathResponse` (`RNS/Destination.py:308`), and false for an
unsolicited one; Python hands its announce handlers the same flag
(`RNS/Transport.py:2524-2528`). The flag repeats the context the announcing
peer put on the packet and is not matched against any path request this
transport sent, so it is information about the announce, not a check. Every
announce reaches `Transport::recv_announces()`; a consumer that wants
Python's default filters on the flag itself (see Known divergences).

`AnnounceEvent::emitted` is the announce's emission time in whole seconds of
the emitter's clock, and `AnnounceEvent::random_blob` the 10-byte random
blob the announce carried: 5 random bytes, then the emission second
big-endian in bytes 5..10, the slice Python decodes it from
(`RNS/Transport.py:2217`, `:3725-3726`). A transport relay answering a path
request from its stored announce replays those bytes unchanged
(`RNS/Transport.py:3459-3473`), so the event it produces carries the
original blob and second under `is_path_response`; a destination answering
a path request itself builds a fresh announce (`RNS/Destination.py:308`),
so its own response is a fresh emission. `Transport::latest_announce_emitted`
returns `Option<u64>`, the newest emission second among the random blobs
the path table holds for the destination, as Python's
`timebase_from_random_blobs` computes it (`RNS/Transport.py:3729`): `None`
without a path table entry, `Some(0)` for an entry without blobs, as that
function returns 0 for an empty list. The value is path-table state, the
reverse of `destination_desc`: `Transport::expire_path` removes it and
`Transport::deregister_destination` leaves it standing. Pinned by
`tests/announce_emitted_api.rs`,
`transport/tests_parts/two_transport_loopback_announce_emitted.rs` (the
clock bracket, the strictly newer re-announce, the relayed path response
keeping the blob, the destination's own response emitting afresh),
`tests/announce_emitted_probe.rs` (a late joiner hearing the original blob
and second in the relay's path response) and the reticulumd live part
`python_shared_instance_announce_emitted.rs`, where a Python rnsd is the
relay.

`Transport::set_resource_accept_hook` installs a `ResourceAcceptHook`, an
`Arc<dyn Fn(&ResourceAdvertisement, &LinkId, Option<&Identity>) -> bool +
Send + Sync>`, consulted from then on for every inbound plain resource
advertisement, one that is neither a request nor a response, with the link
it arrived on and the peer's identity when it has identified itself on that
link. This is the `ACCEPT_APP` callback of `RNS/Link.py:1066-1074`; request
and response advertisements stay under `max_request_size` and the
requester's `max_response_size` (`RNS/Link.py:1036-1064`) and never reach
the hook. `false` refuses the transfer with a receiver cancel, exactly as the
size caps do, so the sender reads `Rejected(PeerCancelled)` on its outcome and
`ResourceEventKind::OutboundRejected` on its events, nothing is assembled,
and the link survives. A split resource consults the hook once per segment
advertisement, so a refusal is consulted once and later segments are never
offered. A hook that panics is logged at error and the advertisement is
dropped unanswered, neither accepted nor refused, as `RNS/Link.py:1073-1074`
logs the callback's exception; the transport's workers survive it. The
hook runs inside the inbound packet path with the link locked, so it must
return promptly and must not call back into the transport. A later call
replaces it; without one every plain advertisement is accepted, which is
not Python's default (see Known divergences).

A resource's hashmap travels in segments of 74 map hashes, Python's fixed
`HASHMAP_MAX_LEN` (RNS 1.6.2 `RNS/Resource.py:1279-1280`), whenever every
stride-74 hashmap update for the resource fits the link MTU: the largest
carries `min(parts, 74)` hashes, 403 bytes on the wire for a full 74, and on
a 300-byte link a resource of up to 46 parts qualifies. A sender whose first
segment exceeds the link MDU in an advertisement advertises an empty hashmap
and serves it on the receiver's `0xFE` request (`RNS/Resource.py:1373-1379`).
Where the largest stride-74 update does not fit, such as a larger resource on
a LoRa interface, Python cannot send that update (`RNS/Packet.py:245`), so
the resource cannot cross the link to or from Python; Rust peers there cut
the hashmap at the stride the link MDU leaves room for and still complete
(see Known divergences).

## Attaching to a shared instance

`Transport::attach_shared_instance(SharedInstanceEndpoint, SharedInstanceOptions)`
spawns a `TcpClient` for a `SharedInstanceEndpoint::Tcp(SocketAddr)`, or on
unix targets a `LocalUnixClient` for `Unix`, marks that interface as the shared
instance, sets the transport's client posture and returns the interface
address: the posture of a Python program
attaching to the instance that owns `shared_instance_port`
(`RNS/Reticulum.py:420-441`; the default port is `:295`), with the
client-side hop count of `RNS/Transport.py:1940` and the transport header
on one-hop paths of `:1416-1427`. One shared instance is held at a time:
`shared_instance()` reports the attached interface, a second call returns
`RnsError::InvalidArgument` until `detach_shared_instance()` removes the
first (it returns `bool`, `false` when nothing was attached), and
`Transport::stop()` removes it too. Only those two release the held slot:
stopping or removing the interface directly with `stop_interface` or
`remove_interface` leaves it held, and a later attach is refused until
detach; an attach after `stop()` has cancelled the transport is refused with
`RnsError::InvalidArgument` too. `reconnect_wait` (default 8 s,
`RNS/Interfaces/LocalInterface.py:54`) is honoured by both the unix and the
TCP client (`TcpClient::with_reconnect_wait`; the client's own default stays
5 s) and clamped to at least 1 ms by both: the unix client sleeps it before
every redial, a dropped stream's first included, as Python's reconnect loop
does (`RNS/Interfaces/LocalInterface.py:159-160`); the TCP client redials
at once after a drop and sleeps it from the second consecutive short-lived
connection on, one that lasted under `MIN_STABLE_CONNECTION` (2 s); a
connection that outlived the window resets the streak.
The attach synthesizes no tunnel by default, as Python's local client does
not (`RNS/Interfaces/LocalInterface.py` has no tunnel code; `wants_tunnel`
is set by network-facing clients such as `RNS/Interfaces/TCPInterface.py:179`).
`SharedInstanceOptions::with_tunnel_synthesis(true)`, a fork extension, opts
in: a tunnel is synthesized on the interface at attach and again at once on
every reconnect, so the shared instance restores the paths it learned over
the connection when the client comes back. The tunnel id is the hash of the
transport public key and the interface hash, and this crate derives the
interface hash from a counter per `InterfaceManager`, so two transports
attaching with one identity, in one process or two, collide on the id when
the attach sits at the same ordinal in each transport's interface order (the
common case for a client that brings up only the shared-instance connection)
and the shared instance moves every path to the newest connection
(`RNS/Transport.py:2820-2868`, the reappeared branch at `:2829`): opt in
only when a single transport holds the identity and wants its paths restored
on a reconnect. reticulumd leaves it off.
`Transport::synthesize_tunnel_on_interface` remains available to a caller
that wants a tunnel on its own terms.
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_two_clients.rs`
attaches two transports under one identity to a Python `rnsd` (RNS 1.5.2)
shared instance: under the default a third client's link to the first
transport's destination activates on that transport and the second's in-link
events stay empty; opted in on both, rnsd logs `Tunnel endpoint ...
reappeared. Restoring paths...` and `Restored path to ...`
(`RNS/Transport.py:2830`, `:2868`) and the first's in-link events stay empty
for 3 s after the third's `link()`.
`SharedInstanceOptions` also carries `with_mtu`, `with_forced_bitrate` and
`with_interface_mode`, applied to the spawned client as the matching
`TcpClient`/`LocalUnixClient` constructors would, with the `mtu` and
`forced_bitrate_bps` getters reading the first two back; `LocalUnixClient`
exposes `addr`, `mtu_value`, `forced_bitrate_bps`, `reconnect_wait`,
`connect_events_enabled`, `reconnect_events_enabled` and
`disconnect_events_enabled` for inspection.
While
attached, a `SINGLE` destination is announced as a path
response 0.25 s after `register_destination` (`RNS/Transport.py:2911-2916`,
the context of `RNS/Destination.py:308-315`), and
`Transport::announce_destinations_to_shared_instance` sends that announce
for every registered destination on demand. On every reconnect the opted-in
tunnel, if any, is re-synthesized at once and every registered single
destination is
re-announced as a path response `reconnect_wait` plus 2 s later, if the
transport is still attached then (`RNS/Transport.py:3705-3709`,
`RNS/Interfaces/LocalInterface.py:178-181`). A dropped connection, as
opposed to a detach or a stop, tears down every active and pending link,
sending a LINKCLOSE packet to the peer of each link past `Pending` on the
interface it rides, as Python's `Link.teardown` does for every such link
(`RNS/Link.py:657-668`), so a peer reached over another interface learns
the close from the wire, while a link that rode the dropped interface
itself sends none, its peer being gone with the connection (the flush
would inherit the `Handshake` LINKCLOSE too; no `in_links`/`out_links`
entry is observable in `Handshake`, because the responder proves, which
makes it `Active`, before the insertion, `transport/path.rs:372` vs
`:383`), and
clears the path, announce, link and tunnel tables, the held announces and
the packet cache's reverse routes, the received-packet entries that are
Python's `reverse_table`
(`RNS/Transport.py:3690-3702`, `RNS/Interfaces/LocalInterface.py:255-261`),
and with them the fork's own announce cache tier, which has no Python twin,
and its interface-tunnel index, whose twin is `interface.tunnel_id`
(`RNS/Transport.py:2827`, `:2834`, read at `:2467`): Python's
`shared_connection_disappeared` (`:3690-3702`) leaves it set, so Python's
`note_path` on a vanished tunnel logs the `:2469` warning where the fork's
does nothing; the entries of packets this node sent,
the receipt guard that is Python's `receipts` list (`RNS/Transport.py:174`),
stay;
a queued disconnect is served before the reconnect behind it, so the flush
never lands after that cycle's reconnect work (the opted-in tunnel, when
any, and the re-announce), and since the client emits each cycle's
disconnect before its reconnect into two equal-depth queues, a disconnect
can never be lost while its reconnect lands (the realistic storm loss is a
reconnect, healed by the next one that lands).
While attached, the duplicate filter
inserts nothing and consults nothing (`RNS/Transport.py:1618-1627`): the
owner deduplicates. The filter is skipped for packets arriving on the
shared-instance interface, or everywhere when no interface is flagged, since
a Python client brings up no other interface while attached
(`RNS/Reticulum.py:745`) and this transport keeps its own interfaces
filtering. The packet cache's other halves are still written: the
source notes `handle_data` records for received Data packets share the cache
and are seen as duplicates once the transport detaches, and the hash of each
packet sent is the receipt guard. A transport whose connected posture is set
directly with `set_connected_to_shared_instance` rather than through
`attach_shared_instance` gets the registration announce, whose trigger is the
posture alone, but not the reconnect re-announce and the drop flush, which
live in the attach's consumer task; reticulumd's shared-instance client
posture goes through the attach. `Transport::stop` joins the tasks the
client spawns (the delayed announces and the reconnect consumer) within its
budget, so none runs on a stopped transport.

`SharedInstanceOptions::with_state_events` takes a
`tokio::sync::mpsc::Sender<SharedInstanceEvent>` and delivers the client's
connection state on it.
`SharedInstanceEvent` is `#[non_exhaustive]`, so match it with a wildcard
arm; its variants are `Connecting`, `Connected`, `Disconnected`,
`DialFailed { reason }` and `DisconnectedWithReason { reason }` (the last
two are described below). The attach itself sends the first `Connecting`
once the interface is spawned and the slot taken, the connected posture
already set when `Connecting` arrives while the slot still holds the
interface (a refused attach sends nothing; in the documented attach/stop
race the attach returns `Ok` and `Connecting` goes out with the posture
off, the stream ending at once); the consumer task sends `Connected` on
every established stream, the first included, and after every dropped
connection `Disconnected`, once the flush above, which runs only while the
transport is still attached, has run, then `Connecting` at once, so one
cycle reads `Disconnected`, `Connecting`, `Connected`. Under a reconnect
storm the cycles can interleave: queued disconnects are served before
connects, so two `Disconnected` can precede their `Connected`s; the
per-cycle order holds, the cycles may nest. A client attached while nothing
listens stays in `Connecting` until the socket exists. Every event goes out
with `try_send`: a full channel drops the event at debug and never blocks
the consumer, so size the channel for the burst expected. The attach's clone
of the sender is dropped on `detach_shared_instance`, `Transport::stop` or
when the client worker exits; the stream ends once no other clone, a
retained `SharedInstanceOptions` clone included, is alive. A detach or a
stop sends no `Disconnected`, but a drop that was already queued when the
detach landed is still served and read as `Disconnected` (or
`DisconnectedWithReason` under `with_disconnect_reasons`), `Connecting` before
the stream ends (a connect already queued is read as `Connected`).
`connected_to_shared_instance()` is the posture flag and is unchanged by the
events: it stays set across a `Disconnected` until detach or stop. Python's
`LocalClientInterface` exposes no such stream; its reconnect loop is
`RNS/Interfaces/LocalInterface.py:155-181` and its drop path
`RNS/Interfaces/LocalInterface.py:255-266`. Underneath, `TcpClient` and
`LocalUnixClient` gained `with_connect_events`, which fires on every
established stream, the first included, where `with_reconnect_events` fires
from the second on, and a `connect_events_enabled` getter.

A client attached while nothing listens also reports each failed attempt:
`SharedInstanceEvent::DialFailed { reason }` goes out once per attempt,
`reconnect_wait` apart, with `reason` a `DialFailureKind`, `Refused` for a
TCP port nothing listens on, `NotFound` for a unix socket path nothing has
bound, `Timeout` for an attempt that outlived the TCP client's connect
timeout, or an OS `TimedOut`, and `Io(kind)` for any other io error (`Io`
never carries those three kinds). The TCP client's "couldn't connect"
failed-connect line now carries the io error's text as well, or
"connect timed out after <timeout>" for the `Timeout` arm no io error
reaches. Both clients warn on the first failed attempt since the last
established stream, on a change of failure kind and on every 30th attempt,
and log the attempts between at debug, each line ending in ` (attempt N)`;
the connect info line names how many failed attempts it took when there
were any, as `connected to <endpoint>` or
`connected to local unix client <endpoint>` followed by
` after N failed attempt(s)`. By default the attach
returns as soon as the client is spawned and keeps dialing, as Python's
`LocalClientInterface` does (`RNS/Interfaces/LocalInterface.py:159-167`,
which logs each failed attempt at debug and retries).
`SharedInstanceOptions::with_first_connect_timeout`
opts into waiting: the attach waits that long for the first served connect
and otherwise detaches again, as it does when the attach's consumer ends first
(a stop, detach or `stop_interface` during the wait), and returns
`RnsError::SharedInstanceConnectTimeout`, with `shared_instance()` back to
`None`, the posture off, and the stream reading `Connecting`, zero or more
`DialFailed`, then ending; a connect that lands between the timeout and the
detach may still be read as `Connected` before the stream ends. That detach
releases the slot only while it still holds the timed-out attach's own
interface, so a detach and a second attach taken during the wait are left
in place. Underneath, `TcpClient` and `LocalUnixClient` gained
`with_dial_failure_events`, which takes a
`tokio::sync::mpsc::Sender<DialFailure>` and sends one `DialFailure` per
failed attempt, `DialFailure::iface()` naming the interface and
`DialFailure::kind()` the `DialFailureKind`, and a
`dial_failure_events_enabled` getter; `DialFailure`, `DialFailureKind` and
`DisconnectReason` live in `iface::events` and are re-exported from
`transport`.

`SharedInstanceOptions::with_disconnect_reasons(true)` opts into reading why
each established connection ended: the stream then carries
`SharedInstanceEvent::DisconnectedWithReason { reason }`, at the same
position in the cycle, in place of `Disconnected`, the rest of the stream
unchanged; off by default, so a caller that matches on `Disconnected` keeps
reading it. `reason` is a `DisconnectReason`: `PeerClosed` for an orderly close
(the shared instance closed the socket), `Reset` for a connection reset (a
write that fails before the read side sees the reset reads `Io(BrokenPipe)`
instead), `Timeout` for a read or write that failed with `ErrorKind::TimedOut`
(the attach's clients run no read watchdog, so a quiet socket is not
reported; only a `TcpClient` built with `with_backbone_liveness` has one),
and `Io(kind)` for any other io error (`Io` never carries `ConnectionReset`
or `TimedOut`). A stop, detach or `stop_interface` still sends nothing.
Underneath, `TcpClient` and `LocalUnixClient` gained
`with_disconnect_reason_events`, which takes a
`tokio::sync::mpsc::Sender<(AddressHash, DisconnectReason)>` and sends one
pair each time an established stream ends while the client is neither
cancelled nor stopped nor ended by the transport's receive queue closing,
beside the existing `with_disconnect_events` (which keeps its
`Sender<AddressHash>` and keeps firing), and a
`disconnect_reason_events_enabled` getter; the attach now installs the
reason channel on its client. Python's `LocalClientInterface` only notices
the socket closed and reconnects (`RNS/Interfaces/LocalInterface.py:255-266`)
and reports no reason.

`Transport::interface_events()` returns a
`tokio::sync::broadcast::Receiver<InterfaceEvent>` carrying every stream
client's connection state on the transport, each event tagged with its
interface: `InterfaceEvent::iface()` names the interface and
`InterfaceEvent::kind()` the `#[non_exhaustive]` `InterfaceEventKind`,
`Connecting` once per dial attempt (redials included), `Connected` per
established stream, `Disconnected { reason }` when an established stream
ends for a reason the client reports (the same `DisconnectReason` as
`with_disconnect_reason_events`; a cancel, stop or the receive queue closing
publishes nothing) and `DialFailed { reason }` per failed attempt (the same
`DialFailureKind` as `with_dial_failure_events`). Every `TcpClient` and
`LocalUnixClient` that dials through the transport's interface manager
publishes, the client `attach_shared_instance` spawns included, so one
receiver sees the shared instance and every plain client, each under its own
address; a client built from a pre-supplied stream
(`TcpClient::new_from_stream`, `LocalUnixClient::new_from_stream`, how
`TcpServer` and `LocalUnixServer` run each accepted peer) and every other
interface kind publish nothing yet. A client that stops, or gives up after
`max_reconnect_tries`, publishes no further event: its last event is the
`Connected` of the stream it was on, or the `Connecting` or `DialFailed` of
the attempt it abandoned, or the `Disconnected { reason }` of a stream that
ended just before it stopped or gave up. The per-client `with_*_events`
senders and `with_state_events` keep working beside it. The stream has
no replay, so subscribe before spawning the client whose events you want;
its capacity is 1024, a receiver that falls behind reads `RecvError::Lagged`
and never slows a client, and a dropped receiver costs the clients nothing.
`InterfaceEvent` and `InterfaceEventKind` live in `iface::events` and are
re-exported from `transport`; `InterfaceManager::set_interface_events`
installs the sender (the transport does it in `Transport::new`) and
`InterfaceChannel::publish_event` is the path an interface implementation
holding a channel publishes through. Python has no such stream
(`RNS/Interfaces/LocalInterface.py:159-167`, `:255-266`).

`Transport::interface_connect_count(&iface)` returns `Option<u64>`: how many
streams the stream client on `iface` has established since the interface
was spawned, every reconnect included, `Some(0)` for a client that has not
connected yet. The client increments the count immediately before it
publishes the matching `Connected` on `interface_events()`, so a receiver
that read a `Connected` reads at least that count, and a receiver that
compares two reads taken either side of a `RecvError::Lagged` learns whether
a reconnect happened in between even though the events themselves were
dropped. A client built from a pre-supplied stream counts that stream too,
though it publishes no `Connected` for it. Any other interface the manager
spawned (listeners, datagram, serial and KISS carriers, the I2P interface)
reads `Some(0)` for as long as it lives; only `TcpClient` and
`LocalUnixClient` move the count. The shared instance's interface is
`Transport::shared_instance()`. `None` once no record in the transport's
interface manager carries the address: never minted, built with
`InterfaceChannel::new`, as tests do, or already stopped and pruned, so the
read goes `Some(n)` to `None` after `stop_interface`,
`detach_shared_instance` or `stop`; a virtual interface reads its host's
count. A `TcpClient` that gave up after `max_reconnect_tries` keeps its
last `Some(n)` until the manager prunes its record, which needs no call:
giving up cancels the interface's stop token, and the manager's next
cleanup pass (every send, and the announce job's 1 s tick) drops cancelled
records, so the read goes `None` within about a second. Below the
transport, `InterfaceManager::connected_streams(&address)` is the same
read. For a `TcpClient` the same count is also read through
`TcpRuntimeStatusHandle::connected_streams()` and the `"connected_streams"`
key, always present, of `TcpClient::runtime_status_json()` and
`TcpRuntimeStatusHandle::to_json()`; `TcpRuntimeStatus` itself is unchanged.
Python has no equivalent: its reconnect loop keeps only a per-burst local
`attempts` and no count of established streams
(`RNS/Interfaces/TCPInterface.py:270-298`, `:274-277`).
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_connect_count.rs`
attaches this crate to a Python `rnsd` (RNS 1.5.2) shared instance, reads
`Some(1)` after `Connected`, kills rnsd, reads at least three `DialFailed`
while it is down and, over its first three or more redials, exactly one warn
ending `(attempt 1)` with the rest at debug, then
`connected to <endpoint> after N failed attempt(s)` at info once rnsd is
back, and reads `Some(2)` on the same port.

`Transport::interface_peer_count(&iface)` returns `Option<u64>` for an
in-process `auto` interface (the AutoInterface): the length of the
discovery peer table behind it, what Python reports as
`len(interface.peers)` in `RNS/Reticulum.py:1501-1503` over the dict at
`RNS/Interfaces/AutoInterface.py:126` and rnstatus prints at
`RNS/Utilities/rnstatus.py:555-556`. `None` when no record carries the
address (never minted, built with `InterfaceChannel::new` as tests do, or
stopped and pruned) and when the record carries no counter: every kind
other than an AutoInterface host and its children (TCP, UDP, serial, KISS,
RNode, pipe), the shared instance's interface, and a manager-minted channel
that no `InterfaceManager::set_peer_counter` call reached; a virtual child
answers its host's count. Below the transport,
`InterfaceManager::peer_count(&address)` is the same read and
`InterfaceManager::set_peer_counter` installs one on a host and the
children registered on it, and returns `false`, installing nothing, when
no record carries the host. The same count is read through
`AutoRuntimeStatusHandle::peer_count()` and the `"peers"` key, always
present, of `AutoRuntimeStatusHandle::to_json()`, which reticulumd copies
into `_runtime.auto.carrier_runtime` of `daemon_status_ex` and rnstatus-rs
prints as `peers=N` on the auto line; the spawn adopts the handle's counter
or keeps the state's own when no handle is given. Nothing publishes 0 on
stop: the manager read keeps its last `Some(n)` until the host record is
pruned, then `None`, and a handle keeps the last value for as long as it
lives. Python exposes the count only through rnstatus and its RPC. Pinned
by `tests/interface_peer_count_api.rs`,
`tests/interface_peer_count_probe.rs`,
`tests/auto_status_handle_peers_json_probe.rs`,
`iface/auto_runtime_parts/tests_sections/auto_peer_count_pins.rs`,
`iface/auto_runtime_parts/tests_sections/auto_peer_count_probe.rs`, the
rns-tools `rnstatus_peers_cli` test and the reticulumd
`auto_peers_daemon_status_probe` test (a real daemon with one auto
interface answering `daemon_status_ex` with `peers` present and `0`).

A `Tcp` endpoint whose address is not loopback is refused with
`RnsError::SharedInstanceEndpointNotLoopback` before any lock is taken, with
one warning, since Python's `LocalClientInterface` connects to `127.0.0.1`
only (`RNS/Interfaces/LocalInterface.py:109`). Passing
`SharedInstanceOptions::default().allow_remote_endpoint(true)` attaches it,
again with one warning per attach, and grants the remote host the trust a
local shared instance gets: it receives dedup delegation, since the duplicate
filter is off while attached (`RNS/Transport.py:1618-1627`), and its stream
drop flushes every table and tears down every link
(`RNS/Transport.py:3690-3702`). Python has no remote option at all.

A client that attaches, registers a destination with a request handler,
announces it to the owner on demand and detaches, with `endpoint` the owner's
`SocketAddr`:

```rust
use std::sync::Arc;
use rns_transport::destination::request::{InboundRequest, RequestAllow, RequestResponse};
use rns_transport::destination::DestinationName;
use rns_transport::identity::PrivateIdentity;
use rns_transport::rand_core::OsRng;
use rns_transport::transport::{SharedInstanceEndpoint, SharedInstanceOptions};

let iface = transport
    .attach_shared_instance(
        SharedInstanceEndpoint::Tcp(endpoint),
        SharedInstanceOptions::default(),
    )
    .await?;
let identity = PrivateIdentity::new_from_rand(OsRng);
let destination =
    transport.add_destination(identity, DestinationName::new("example", "echo")).await;
destination.lock().await.register_request_handler(
    "/echo",
    Arc::new(|request: InboundRequest| async move {
        Some(RequestResponse::Value(request.into_data()))
    }),
    RequestAllow::All,
    true,
)?;
let announced = transport.announce_destinations_to_shared_instance().await;
assert_eq!(announced, 1);
assert!(transport.detach_shared_instance().await);
```

`crates/libs/rns-transport/tests/shared_instance_api.rs` runs this snippet
verbatim against an in-process shared instance, a transport-enabled node with
a `TcpServer` on 127.0.0.1, and reads the announce back as a path response.
That plain server reads it at one hop; rnsd and reticulumd flag their
listener as the shared instance and read a local client's announce at zero
(`RNS/Transport.py:1938`). `crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_live.rs`
attaches this crate to a Python `rnsd` (RNS 1.5.2) shared instance on a free
port next to a Python local client and proves the zero-hop path, announce and
`Link.request` both ways, over TCP everywhere and over an abstract unix socket on Linux.

A client that attaches with a state stream and logs every transition until
the stream ends, with `transport` the client transport and `endpoint` the
owner's `SocketAddr`:

```rust
use rns_transport::transport::{SharedInstanceEndpoint, SharedInstanceEvent, SharedInstanceOptions};
use tokio::sync::mpsc;

let (events_tx, mut events) = mpsc::channel(8);
transport
    .attach_shared_instance(
        SharedInstanceEndpoint::Tcp(endpoint),
        SharedInstanceOptions::default().with_state_events(events_tx),
    )
    .await?;
while let Some(event) = events.recv().await {
    match event {
        SharedInstanceEvent::Connecting => log::info!("shared instance: dialing"),
        SharedInstanceEvent::Connected => log::info!("shared instance: connected"),
        SharedInstanceEvent::Disconnected => log::warn!("shared instance: dropped, redialing"),
        _ => {}
    }
}
```

`crates/libs/rns-transport/tests/shared_instance_api.rs` runs this snippet
verbatim too: it reads `Connecting` then `Connected` against the in-process
shared instance and sees the stream end on the detach.

## Reading rnsd's interface statistics

A Python shared instance opens a `multiprocessing.connection.Listener`
beside its interface socket (`RNS/Reticulum.py:363-367`) and serves
rnstatus's queries from `rpc_loop` (`RNS/Reticulum.py:1274-1334`): one
connection, one msgpack request, one reply, then the server closes.
`transport::shared_instance_rpc` is a fork-only client of that listener for
the `interface_stats` call, the dict `get_interface_stats` builds
(`RNS/Reticulum.py:1405-1628`) with one map per interface
(`RNS/Reticulum.py:1527-1566`), where `peers` is `len(interface.peers)` for
an interface that has a peer table (`RNS/Reticulum.py:1501-1503`) and
`clients` is the client count or `None` (`:1409-1410`). The listener exists
only on a shared instance; a client-posture program attached to one has
nothing to connect to in its own process.

The key is the listener's `authkey`: by default the SHA-256 of the 64-byte
transport identity private key (`RNS/Reticulum.py:360-361`), which
`RpcKey::from_transport_identity_file(configdir/storage/transport_identity)`
derives from the same file rnsd reads; a configured `rpc_key`
(`RNS/Reticulum.py:499-505`) is `RpcKey::from_hex`, which takes the hex
digits `bytes.fromhex` accepts, without its whitespace tolerance, and
refuses an empty key where Python would run the listener with an empty
`authkey` (`RNS/Reticulum.py:360-364`). The HMAC accepts a key of any
length, so a configured `rpc_key` is only as strong as its length and
randomness: give it at least 16 random bytes (32 hex digits). The
endpoint follows `use_af_unix` (`RNS/Reticulum.py:353-358`, `:725-727`):
on Linux and Android a shared instance of any type but `tcp` listens on
the abstract unix socket `rns/<instance_name>/rpc`, which
`RpcEndpoint::for_instance("default")` names; everywhere else, and for a
`tcp`-type shared instance on Linux, the listener is
`RpcEndpoint::Tcp(127.0.0.1:<instance_control_port>)`, `127.0.0.1:37429`
by default (`RNS/Reticulum.py:296`, `:495-497`), which
`RpcEndpoint::default_tcp()` returns and which `RpcEndpoint::for_instance`
returns on every platform other than Linux and Android, whatever the
name. Dial the endpoint rnsd actually binds: an endpoint rnsd left unbound
could be bound by another local process, which the mutual handshake limits
to a failed call but which is still worth avoiding. `RpcKey`'s `Debug`
prints `RpcKey(redacted)`.

```rust
use std::time::Duration;

use rns_transport::transport::shared_instance_rpc::{interface_stats, RpcEndpoint, RpcKey};

let key = RpcKey::from_transport_identity_file(&configdir.join("storage/transport_identity"))?;
let endpoint = RpcEndpoint::for_instance("default");
let stats = interface_stats(&endpoint, &key, Duration::from_secs(5)).await?;
for iface in stats.interfaces.iter().filter(|iface| iface.kind == "AutoInterface") {
    log::info!("{} peers={:?} online={}", iface.short_name, iface.peers, iface.online);
}
```

`InterfaceStats` carries `interfaces: Vec<InterfaceStat>` and the whole
top-level map as `raw: rmpv::Value`; each `InterfaceStat` reads `name`,
`short_name`, `kind` (Python's `type`), `online` (Python's `status`),
`peers` and `clients` as `Option<u64>` (`None` for an absent or nil key),
`rxb`, `txb`, and its own map as `raw`. The keys RNS 1.6.2 adds for the
tunnel an interface carries (RNS 1.6.2 `RNS/Reticulum.py:1933-1947`) read
the same way, `None` when absent or nil: `tunnel_id` as bytes,
`remote_transport_id` as an `AddressHash`, `rem_impl` as a `String`,
`rem_vers` as `Vec<u64>`, `rem_is_tn` as `bool`, and `rem_dst_cost` and
`rem_pr_cost` as `f64`. A wrong type, or a `remote_transport_id` that is
not a 16-byte bin, is `RpcError::Decode`. `RpcEndpoint`, `RpcError`,
`InterfaceStats` and `InterfaceStat` are `#[non_exhaustive]`: match the
enums with a wildcard arm and destructure the structs with `..`. The call
takes one fresh connection and runs connect, handshake, request and reply
under the one `Duration`; `RpcError::Connect` is the dial failing,
`RpcError::Authentication` a key the server rejects (or a server that fails
our challenge), `Protocol` wrong bytes (a bad length, an oversized frame,
or an unexpected handshake token), `Io` an io error after connect, EOF
included (except the failure notice to a server that has already hung up,
which stays `Authentication`), `Decode` an unexpected reply shape,
`UnsupportedDigest` a challenge digest outside the stdlib's allowed set,
`InvalidKeyMaterial` a key that cannot be parsed or derived, and `Timeout`
the budget running out. `NotServed` comes only from `rate_table` and
`blocked_until`, described with them below.

`RpcError::io_kind()` returns the `std::io::ErrorKind` behind `Io` and
`Connect` (`None` for every other variant), and the kinds worth a retry
are `ConnectionReset`, `ConnectionAborted`, `BrokenPipe` and
`UnexpectedEof`, beside `Timeout`: rnsd serves RPC dials one at a time on
`rpc_loop` (`RNS/Reticulum.py:1274-1334`) behind a `Listener`
(`RNS/Reticulum.py:364`) left at the stdlib default `backlog=1`
(`multiprocessing/connection.py`, `Listener.__init__`), so a dial that lands
while another is being served may be queued, dropped or reset, and a server
departing mid-call renders as one of those kinds. The library never
retries; a caller that does should bound its attempts and back off briefly
between them, since a peer that accepts and hangs up at once answers with
`UnexpectedEof` within microseconds. Where the reset lands
depends on the kernel: once `connect()` has returned it is `Io`, whereas
macOS resets the overflowed dial before `connect()` has completed, so there
it arrives as `Connect` with the `ConnectionReset` kind, which is why a
caller matches the kind through `io_kind()` rather than the variant.
`Connect` with `ConnectionRefused` stays the listener not being there on
unix (rnsd binds it only after `Transport.start`, `RNS/Reticulum.py:363-367`)
and is outside the retry set, so a caller waiting for a listener to bind
keeps its own `Connect` arm; Windows also renders a full listen backlog as
`ConnectionRefused`, so a caller there may fold it into the retry set once
its own poll has seen the listener answer. Everything else is a report,
not a retry. Pinned by
`server_that_closes_at_once_is_io_unexpected_eof`,
`truncated_frame_is_io_unexpected_eof`,
`send_frame_to_a_dropped_peer_is_io_broken_pipe` (the write side) and
`reply_cut_short_after_its_header_is_io_unexpected_eof` (EOF at the reply
stage) in `src/transport/shared_instance_rpc/tests/mod.rs`,
`server_that_hangs_up_at_once_is_io`,
`closed_port_connect_has_the_refused_io_kind`,
`io_kind_is_some_for_exactly_io_and_connect` (the retry rule above as a
consumer writes it) and the garbage, silent, mid-frame and
reset-after-the-challenge loopback servers (the last `Io` or `Connect` of a
retryable kind, since on macOS the reset can land before the dial's
`connect()` returns) in
`tests/shared_instance_rpc_api.rs`, the departed servers of
`tests/shared_instance_rpc_io_kind_probe.rs` (a valid challenge then a FIN
is `Io`, never `Authentication`; an honest handshake then a FIN instead of
a reply; the unix-socket close-at-once twin; a unix path nobody listens on
as `Connect` of kind `NotFound` and a stale socket file as `Connect` of
kind `ConnectionRefused`; a `backlog=1` listener under four dials, off
Windows; an accept-then-RST before any byte as `Io` or `Connect` of a
retryable kind; the oversized, wide, negative and empty frame headers as
`Protocol` with no io kind; and the stage boundaries a retrying caller must
not confuse: a half-written header then silence as `Timeout`, a
non-`#WELCOME#` verdict after a correct answer as `Authentication`, an
oversized reply header after an honest handshake as `Protocol`, a
well-framed reply of the wrong shape as `Decode`, and an honest handshake
then a reset instead of a reply as `Io` of a retryable kind),
the CPython `honest_rst` mode
(`stdlib_server_resetting_after_the_request_is_io_connection_reset_every_time`)
in `tests/shared_instance_rpc_departed_server_python_probe.rs`, off Windows, and the
live three-concurrent-dial part
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_io.rs`
against rnsd (RNS 1.5.2), whose every failure must be `Timeout` or a
retryable kind.

The handshake is the stdlib's mutual HMAC exchange
(`connection.py:917-1006`): the client answers the server's challenge and
then delivers its own, in the modern `{digest}`-prefixed form a Python 3.12
or later server speaks and in the legacy raw HMAC-MD5 form of a 3.11 or
older one, following whichever form the server's challenge used, where the
stdlib client always challenges with `{sha256}` regardless of the server's
form (`connection.py:970`, `:976`). The client holds the server to the
`{sha256}` it challenged with, where the stdlib would accept any allowed
digest (`connection.py:956-959`); unreachable against a CPython server,
whose `_create_response` echoes the challenge digest
(`connection.py:928-942`). Pinned by
`src/transport/shared_instance_rpc/tests/mod.rs` (both handshake forms and
the `{sha3_384}` and `{md5}` digests against a mock server, the wrong-key,
bad-answer, unsupported-digest, oversized, silent and
short-challenge failures, the unix socket round trips, the wide and
negative frame headers, the digest lock and the stdlib known-answer vectors
from `connection.py:917-942`, the key derivations and the decode shape
rules) and `tests/shared_instance_rpc_api.rs` (the public surface, the
`Send` future, the closed-port `Connect` and the recipe's lines, the test
supplying the endpoint) and `tests/shared_instance_rpc_departed_server.rs`
(a stdlib-faithful mock on a loopback socket: an honest server serves the
reply, a one-byte and a 200-byte key pass the handshake, and a server that
answers our challenge wrong and closes with a FIN at once reads as
`Authentication` every time). The write-error arm itself, a `#FAILURE#`
notice the client cannot deliver, is pinned by
`failure_notice_on_a_broken_pipe_is_still_authentication` in
`src/transport/shared_instance_rpc/tests/mod.rs` (the pin of record) and
exercised against CPython's own `multiprocessing.connection` server in
`tests/shared_instance_rpc_departed_server_python_probe.rs`, whose reset
mode (`SO_LINGER 0`) makes the `#FAILURE#` write fail outright and whose
`honest_rst` mode resets after reading the request so the reply read is
`Io` of kind `ConnectionReset` (both off Windows, whose linger layout differs). The
Python-in-the-loop proof is
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc.rs`
of the reticulumd `python_channel_interop` binary: a Python `rnsd` (RNS
1.5.2) runs one `AutoInterface` beside its shared instance, the key derived
from its `storage/transport_identity` passes the listener's handshake, the
first reply after the listener binds (`RNS/Reticulum.py:363-367`, after
`Transport.start`) carries the `AutoInterface` entry online with `peers`
`Some(0)` and the `LocalServerInterface` entry with `peers` `None`, a wrong
key is `RpcError::Authentication` and the server goes on serving, a
configured `rpc_key` is honoured by `RpcKey::from_hex` with the
identity-derived key then refused, and on Linux `RpcEndpoint::for_instance`
over the abstract socket reads the same. Beside it,
`python_shared_instance_rpc_probe.rs` reads the same listener through
Python's own `multiprocessing.connection.Client`, an independent oracle
agreeing with the typed reply, and `python_stdlib_listener_rpc_probe.rs`
runs CPython's own `multiprocessing.connection.Listener`, which takes a
one-byte and a sixteen-byte key and refuses a wrong one.

## Driving rnsd's path table

`path_table`, `next_hop_interface_name`, `drop_path`, `drop_all_via`,
`first_hop_timeout` and `drop_path_settled`, with the row type `PathRow`,
in `rns_transport::transport::shared_instance_rpc` are the client side of
the path requests `rpc_loop` serves rnpath (`RNS/Reticulum.py:1283-1306`):
the `path_table`, `next_hop_if_name` and `first_hop_timeout` gets and the
`path` and `all_via` drops, which `Reticulum.get_path_table`, `drop_path`
and `drop_all_via` send when attached to a shared instance
(`RNS/Reticulum.py:1630-1635`, `:1671-1676`, `:1681-1686`) and rnpath calls
(`RNS/Utilities/rnpath.py:255`, `:406`, `:427`). Each call is one fresh
connection under the caller's timeout, with the same `RpcEndpoint`,
`RpcKey` and `RpcError` as `interface_stats` above.

A `PathRow` reads the six keys every rnsd sends, `hash`, `timestamp`,
`via`, `hops`, `expires` and `interface`, and the five RNS 1.6.2 adds
(RNS 1.6.2 `RNS/Reticulum.py:2051-2057`), each `None` when absent or nil:
`value`, `used` and `lr_cost` as `f64`, `interface_hash` as bytes, and
`state` as the `#[non_exhaustive]` `PathState` (`Unknown`, `Unresponsive`,
`Responsive` for Python's 0, 1 and 2). A state number outside those three
reads `None`, is logged at warn with the destination hash, and stays in
`raw`. A wrong type is `RpcError::Decode`. `interface_hash` equals the
`hash` key in the `raw` map of the `InterfaceStat` for the row's
`interface`.

The problem they solve is roaming. A laptop that moves from the LAN to a
phone's hotspot leaves rnsd holding a 1-hop row for its correspondent over
the interface that is now offline. Python replaces a known row only for an
announce with no more hops than the row's and a newer emission (or the same
emission over an interface of higher gravity), or for one with more hops
when the row has expired or the announce was emitted after every one the
row has heard (`RNS/Transport.py:2236-2286`), or when a link request the
instance relayed went unanswered (`:2292-2296`, set at `:929-931`, a
transport-only path); an interface going offline never invalidates a row,
`.online` being consulted only for the bitrate bounds
(`RNS/Transport.py:568`, `:570`), the outbound broadcast (`:1449`), the
inbound drop (`:1916`) and the path-request fan-out (`:3576`); and a
transport-enabled rnsd restores its rows from `storage/destination_table`
on start, finding each row's interface by hash (`RNS/Transport.py:404-441`,
saved at `:3788-3863`). So the same announce heard again over a live 3-hop
route is one the row already holds and, short of the unanswered-link-request
case above, never displaces the dead 1-hop row, and a shared-instance
client's path request is answered from the stale entry
(`RNS/Transport.py:3459`) rather than forwarded. A client's
in-process `Transport::expire_path` touches only its own table; what
`rnpath -d` does is ask rnsd over the control connection, and that is what
these calls do.

On a failed link, read `path_table(None)` and find the row. Its
`interface` is the `str(interface)` form and equals the `interface_stats`
entry's `name` for the same interface, byte for byte:
`ifstats["name"] = str(interface)` (`RNS/Reticulum.py:1527`) and
`"interface": str(path_table[dst][5])` (`:1645`) are the same `str()` of
the same object, where `short_name` is `str(interface.name)` (`:1528`) and
differs. So the row's interface, its `online` and its counters can be
looked up by that name. If `online == false`, or that entry's `online` has
been seen to go false and back to true since the row's `timestamp` (the
stats carry no per-interface uptime, `RNS/Reticulum.py:1527-1566`, so a
consumer that polls them keeps that history itself), call
`drop_path_settled`, then send one `Transport::request_path`, then retry
the link, sizing your own outer timeout on it from `first_hop_timeout`.
Along the way, the 1-hop row over the interface that went offline stays
(an interface going offline does not meet the replacement rule above,
`RNS/Transport.py:2236-2286`, and `RNS/Interfaces/TCPInterface.py:270-296`
keeps a reconnecting interface registered, so no cull), a link over it
times out, and a request sent then is still answered from the stale entry
and not forwarded (`RNS/Transport.py:3459`); `drop_path_settled` plus one
`request_path` moves the row to the live 3-hop route and a link over it
comes up. The failed link closes inside rnsd's own `first_hop_timeout` plus
6 s per hop and the maintenance job's slack, the link over the live route
comes up inside the same budget, and a repeated `request_path` after the
recovery leaves the row where it is. A restart of rnsd does not clear the
dead row either: on SIGTERM rnsd persists the row to
`storage/destination_table`, and the respawned rnsd restores it by
interface hash from that row and the cached announce while that interface
is still offline; the same recipe recovers it. The rule a path request
obeys after a drop: after `drop_path_settled` the request is forwarded
upstream (the rnsd line `Forwarding path request from local client`,
`RNS/Transport.py:3523-3530`) and answered with a fresh announce, while a
bare `drop_path` followed at once by a request is answered from the dropped
entry (`RNS/Transport.py:3459`). Pinned on loopback by
`python_rnsd_roaming_keeps_the_dead_one_hop_row_until_drop_settled_moves_it_to_the_live_route`
in the part
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_roaming.rs`,
which walks the recipe end to end with the client's rnsd holding two TCP
upstreams (the dead row stays, the link over it times out, the request is
answered stale, the settle plus one request moves the row to the live
route and a link comes up); by
`python_rnsd_roaming_recipe_links_inside_pythons_first_hop_timeout_budget_and_a_repeat_request_stays_on_b`
(`python_shared_instance_rpc_roaming_recipe_budget_probe.rs`), which
follows this recipe step by step on the same topology (the row's
interface looked up in the stats by `name` and read offline, both links
inside the budget, the repeated request leaving the row); by
`python_rnsd_roaming_restart_restores_the_dead_one_hop_row_from_storage_until_drop_settled_moves_it_to_the_live_route`
(`python_shared_instance_rpc_roaming_restart.rs`), which SIGTERMs rnsd on
the same topology and recovers the restored row; by the companion part
`python_shared_instance_rpc_paths_recipe_probe.rs`
(`python_rnsd_recipe_drop_settled_then_request_path_is_forwarded_not_answered_stale`)
for the forwarded-or-stale rule; and, for the first-hop sizing those
budgets rest on, from outside the crate by
`tests/link_establishment_timeout_shared_instance_probe.rs`.

The settling helper exists because a drop is not immediate. `drop path` is
`Transport.expire_path`, which zeroes the entry's timestamp and resets
`tables_last_culled` (`RNS/Transport.py:3219-3226`); the cull that pops the
entry runs on the next `Transport.jobs` tick (`job_interval = 0.250`,
`RNS/Transport.py:248`; the gate at `:855`; the pop at `:1088-1090`), and
until then `path_request` (`:3459`) answers from the dropped entry.
Observed against rnsd 1.5.2: under a millisecond after `drop_path`
answered true, `path_table` still lists the row with timestamp 0 and
`next_hop_interface_name` still names the interface; both read as gone at
about 160 to 220 ms; `drop_path_settled` (`drop_path`, then
`next_hop_interface_name` polled every 50 ms until it reads `None`, every
dial under the one timeout) returns true in about 50 to 180 ms; the cull's
bound is one tick, 250 ms, wherever in the tick the drop lands, and the
helper reads it on its next 50 ms poll. A `Timeout` from the helper can
also mean the destination was re-learned from a fresh announce between the
pop and a poll, so re-read `path_table` before treating it as a failure.

Hashes travel as msgpack bin: `Transport.path_table` is keyed by `bytes`
(`RNS/Transport.py:2459`) and umsgpack packs `bytes` as bin
(`RNS/vendor/umsgpack.py:505-506`), which the client does; a str would miss
and `drop path` would answer `False`. The `max_hops` key is always sent,
nil for `None`, since rnsd reads `call["max_hops"]`
(`RNS/Reticulum.py:1283-1285`) and a missing key hangs the call. `via` is
the announce's `received_from`, the relaying transport's identity when the
announce carried a transport header and the destination hash itself when
it was heard directly (`RNS/Transport.py:2177-2178`, `:2202`), so a direct
one-hop row has `via == hash` and `drop_all_via(row.via)` drops it too
(`RNS/Reticulum.py:1689-1695`). `RpcError::is_transient()` decides whether
to dial again: `Timeout`, or `Io` or `Connect` of kind `ConnectionReset`,
`ConnectionAborted`, `BrokenPipe` or `UnexpectedEof`; `ConnectionRefused`
is not.

Pinned by the Python-in-the-loop part
`crates/apps/reticulumd/tests/python_channel_interop_parts/python_shared_instance_rpc_paths_live.rs`
of the reticulumd `python_channel_interop` binary
(`python_rnsd_path_calls_list_the_client_interface_and_a_drop_settles`): a
Rust client attached to a Python rnsd (RNS 1.5.2) announces one
destination, the row is listed at hops 0 with `interface` equal to the
`interface_stats` `name` of the client's `LocalInterface[<port>]` and
different from its `short_name`, `next_hop_interface_name` is `Some` of
that str, `first_hop_timeout` is a finite float between 6.0 and 60.0
(observed 6.000004), the empty table and unknown-hash replies decode
(`"None"`, int 6, `False`, 0), a random hash drops as false while the row
stays, the window above is recorded, the second drop is false, after a
re-announce `drop_path_settled` is true within two ticks with next hop
`None` and the row gone, and after another re-announce
`drop_all_via(row.via)` is at least 1; its sibling
`python_rnsd_with_transport_and_a_given_interfaces_text_serves_the_path_calls`
runs the same row, next-hop, first-hop and settle checks against an rnsd
spawned with `enable_transport = yes` and a `TCPServerInterface` text in
place of the AutoInterface, and
`python_rnsd_path_calls_filter_by_hops_and_repeat_idempotently` reads the
hops-0 row under `max_hops` 0 and 255 (`RNS/Reticulum.py:1641`), reads the
matched stats entry's `online`, repeats `drop_path_settled` on the settled
row for `Ok(false)` without polling, and reads `drop_all_via(row.via)` as 0
once the row is gone. The harness constructors they use,
`SharedInstanceRpcRnsd::spawn_with_interfaces` and
`LiveSharedInstance::with_transport` in `python_shared_instance_rpc.rs`
and `python_shared_instance_live.rs`, take the `[interfaces]` text and the
`enable_transport` toggle, pinned by a config-text test. Black-box, beside
`tests/shared_instance_rpc_api.rs`, `tests/shared_instance_rpc_paths_probe.rs`
holds one shared budget across a slow drop and the polls, the unix endpoint
twin, a wrong key as `Authentication` after one dial, a 2000-row reply past
64 KiB read by name, only the exact str `"None"` as `None`, `drop_all_via`
int-only, and a zero budget as `Timeout`.

### The same fact in-process

Without rnsd, a transport that holds its own table (a direct LAN or private
setup) reads the same fact in-process with `Transport::path_interface`,
which returns a `PathIface` for one destination or `None` when the table
has no entry: `iface`, the interface the announce arrived on; `name`, the
interface manager's display name for it (the `interface_name` of
`Transport::path_table`'s rows), `None` when the interface has no display
name or is no longer registered with the manager; `learned_at`, when the
path was learned (the accepted announce, the restore moment for a tunnel
restore, and for a disk restore the persisted row's own timestamp carried
across the restart, as Python keeps `serialised_entry[1]`,
`RNS/Transport.py:419`), converted from the entry's monotonic clock and so
carrying the imprecision of sampling the two clocks; the `Instant` does
not advance across a system suspend, so a path learned before a suspend
reads later than it was; and `hops`.
`Transport::path_table` exports the same facts for every destination whose
interface is still registered; a path whose interface has since been
detached is omitted there and still returned by `path_interface`, until the
next cleanup pass, every 10 s, culls an entry whose interface is gone.
Python's `Transport.next_hop_interface` returns the interface object itself
(`RNS/Transport.py:3156-3164`); only its path-table branch is mirrored,
since a destination in `destinations_map` answers the shared-instance
interface there (`:3163`) where a destination of this transport's own has
no path table entry and answers `None`. The in-process up/down stream is
`Transport::interface_events()`: a `Disconnected` followed by `Connecting`
or `Connected` means the interface came back since the path was learned.
On a failed link, read the path's interface, check it against that
stream, and when the interface is down call `Transport::expire_path` and
then `Transport::request_path`. Pinned by
`transport/tests_parts/path_interface_api.rs` on loopback,
`tests/path_interface_api.rs` from outside the crate, and
`tests/path_interface_usage_probe.rs`, which joins the record to the event
stream by `iface`, walks the recipe after the listener goes away, and reads
a detached interface's path with `name` as `None` while `path_table` omits
it, and `tests/path_interface_usage_probe2.rs`, which reads a two-hop path
through a transport-enabled relay on the learner's own interface, matches
the record to the `path_table` row including `learned_at` against
`timestamp_secs`, and drives the `#[non_exhaustive]` compile failures
through rustc.

## Reading rnsd's announce rate table

`rate_table` and `blocked_until` in
`rns_transport::transport::shared_instance_rpc` are the client side of the
`{"get": "rate_table"}` request `Reticulum.get_rate_table` sends (RNS 1.6.2
`RNS/Reticulum.py:2062-2071`), which `rpc_loop` serves (RNS 1.6.2
`RNS/Reticulum.py:1599`, 1.5.2 `:1288`) and rnpath reads
(RNS 1.6.2 `RNS/Utilities/rnpath.py:336`). Each call is one fresh
connection under the caller's timeout, with the same `RpcEndpoint`,
`RpcKey` and `RpcError` as `interface_stats` above.

`rate_table` returns one `#[non_exhaustive]` `RateEntry` per destination
whose announces rnsd rate checked: `hash` as an `AddressHash`, `last`,
`blocked_until` and `timestamps` as Unix seconds in `f64`,
`rate_violations` as `u64`, and the whole map as `raw` (RNS 1.6.2
`RNS/Storage.py:157-165`, `RNS/Reticulum.py:2073-2080`). All five keys are
required and read the same from RNS 1.5.2, where a never-blocked
`blocked_until` is the int `0` rather than `0.0`
(`RNS/Transport.py:2306`); an extra key stays in `raw`, and a missing key,
a wrong type or an entry that is not a map is `RpcError::Decode`. rnsd
checks only announces received on an interface with an
`announce_rate_target`, never a path response (RNS 1.6.2
`RNS/Transport.py:2703-2708`), so a destination heard only from a
shared-instance client has no entry. `blocked_until(destination)` is
`Some(t)` while that destination's `blocked_until` is later than this
host's clock, the test rnpath applies (RNS 1.6.2
`RNS/Utilities/rnpath.py:391`), and `None` with no entry, a `0` or a time
already past.

An rnsd that does not serve the call returns `RpcError::NotServed`; read
it as unknown, which means not blocked. That is a server that closed the
connection before a single reply byte, as `rpc_loop` does for a `get` it
does not know (RNS 1.6.2 `RNS/Reticulum.py:1668`, 1.5.2 `:1331`), or one
that answered with anything but an array, such as nil or `False`. Python
has served `rate_table` since RNS 0.3.6 (upstream commit d66c31b4,
2022-05-14, "Added announce rate information to rnpath utility"), so in
practice this is an older rnsd or a shared-instance server that is not
Python's; an RNS 1.6.2 rnsd whose handler raised and a server that
departed mid-call close the same way. `NotServed` is not transient
(`RpcError::is_transient()` is false): a server without the call answers
the same way every time, so a caller that wants certainty against a
departing server repeats the call once. The
not-blocked reading is advisory and must not gate a security decision: the
server, or anything on the TCP path to it, can force `NotServed`. Only
these two calls return it; every other call keeps reading that close as
`Io` (`UnexpectedEof`) and an unexpected reply as `Decode`. Connect,
authentication, framing, io and timeout failures keep their usual
variants. Pinned by `src/transport/shared_instance_rpc/tests/rate_table.rs`
against replies captured from real rnsd 1.6.2 and 1.5.2 with
`tools/scripts/capture_rnsd_rpc_replies.py`, each holding one blocked and
one unblocked destination.

## Interface discovery

`Transport::start_interface_discovery(options)` stores the interface
discovery announces the transport accepts, the receive side of Python's
`Transport.discover_interfaces` (`RNS/Transport.py:755-757`) and
`InterfaceAnnounceHandler` (`RNS/Discovery.py:259-479`); the cites in this
section resolve against RNS 1.6.2, commit `88bbf939`. By default nothing is
connected to: the records are for the application to read, with
`InterfaceDiscoveryStore::list` and the auto-connect planners in
`discovery::lifecycle`. Auto-connect is opt-in and off by default; see
[Auto-connect](#auto-connect) below. The options and errors live in
`rns_transport::discovery::worker`: start with
`DiscoveryClientOptions::default()`, adjust it with the builder methods
below, and pass it to `start_interface_discovery`.

The worker reads the transport's announce stream and handles one announce
at a time. It keeps an announce of `rnstransport.discovery.interface` that
is not a path response (`RNS/Discovery.py:264`, `RNS/Transport.py:2904-2906`),
came from at most `PATHFINDER_M - 1` hops (`RNS/Discovery.py:297`), came
from an allowed source, and carries a discovery stamp at the required value
over the unexpanded workblock or the 20-round one older announcers use
(`RNS/Discovery.py:328-338`). Each one is written to
`<root>/discovery/interfaces/<discovery hash>` (`RNS/Discovery.py:520`) as
`InterfaceDiscoveryStore::observe` does. A dropped announce is logged at
debug with the short source hash and the reason; a record the store refuses
as invalid (`io::ErrorKind::InvalidData`, such as a type that is not
discoverable) is logged at debug, and any other store failure at warn.

`DiscoveryClientOptions`:

- `with_required_value`: the stamp value an announce must reach, default 16
  (`InterfaceAnnouncer.DEFAULT_STAMP_VALUE`, `RNS/Discovery.py:77`). 0, NaN
  and infinities map to 16, as Python maps 0 (`RNS/Discovery.py:506`).
- `with_sources`: the network identity hashes allowed to publish; empty, the
  default, allows any (`interface_discovery_sources`,
  `RNS/Discovery.py:284-285`).
- `with_storage_path`: the Reticulum storage root, with the meaning of
  `TransportConfig::set_storage_path`; without it the transport's root is
  used, and with neither the start fails with `NoStoragePath`. The start
  creates `<root>/discovery/interfaces` (`RNS/Discovery.py:521`) and fails
  with `Storage` if it cannot.
- `with_autoconnect_discovered_interfaces`: how many discovered backbones to
  auto-connect; 0, the default, leaves auto-connect off
  (`autoconnect_discovered_interfaces`, `RNS/Reticulum.py:292`, `:747-749`).
- `with_caps_disabled`: lifts the cap of 12 and the warning above 6 on that
  maximum (`autoconnect_discovered_interfaces_disable_caps`,
  `RNS/Reticulum.py:743-768`).
- `with_shared_instance_rpc`: the RPC listener of the shared instance this
  transport is attached to. At the start the worker sends it the
  `wants_destination_type("rnstransport.discovery.interface")` registration
  Python sends (`RNS/Discovery.py:524`, `RNS/Reticulum.py:2409-2422`), so a
  shared instance that only passes required destination types
  (`RNS/Transport.py:2124-2130`) passes discovery announces on to this
  client. A failed call is logged at debug and discovery runs on, as in
  Python. `shared_instance_rpc::wants_destination_type` makes the same call
  on its own.

Records are keyed by transport id and name, so with no sources any sender
that pays the stamp can overwrite a stored record, as in Python 1.6.2. An
application on an exposed network, and above all one that auto-connects,
should set `with_sources` to the network identities it trusts.

An encrypted announce (`RNS/Discovery.py:313-317`) is decrypted with the
transport's network identity (`Transport::set_network_identity`), read when
the announce arrives, so one set after the start applies to later
announces. Without a network identity an encrypted announce is dropped.

One worker runs at a time. A second start returns
`DiscoveryStartError::AlreadyRunning` and the running worker keeps its
options; to change them, call `stop_interface_discovery` and start again.
`stop_interface_discovery` cancels the worker, waits up to 5 s for it, an
announce being written included, and returns whether one was started.
`Transport::stop` does the same within its budget, and a start afterwards
returns `TransportStopped`. Dropping the transport cancels the worker,
which ends at its next announce wait. A worker that panics is logged at
warn by the next start or stop; it does not stop the transport.

### Auto-connect

With `with_autoconnect_discovered_interfaces(n)` and `n` above 0, the worker
connects to the `BackboneInterface`s it discovers, as Python's
`InterfaceDiscovery` does (`RNS/Discovery.py:804-904`): once over the stored
records at the start, once for each record it stores, and from a monitor
every 5 s that fills free slots while more than a quarter are free. A record
qualifies when it comes from a transport node running RNS 1.6.1 or later
(`RNS/Discovery.py:793-802`), announces stamp costs no higher than this
transport's stamp policy grinds to (`:815-826`), and names an endpoint not
already connected. Yggdrasil and onion addresses, `127.0.0.1` and `0.0.0.0`
are never dialled (`:838-848`). Only those two IP literals are refused, so a
record can still point the transport at `localhost`, other loopback addresses
or LAN addresses, as in Python 1.6.2 (`RNS/Discovery.py:1006-1009`); with
auto-connect on, set `with_sources` to the network identities you trust.
Each connection is a `TcpClient` with the
backbone socket tuning and the IFAC the record published, registered under
the record's name, or `name (2)`, `name (3)` and so on when that is taken
(`:783-791`).

An auto-connected interface that stays offline for 12 s is stopped with
`Transport::stop_interface` (`DETACH_THRESHOLD`, `RNS/Discovery.py:487`,
`:712-716`); how long ago its record was heard plays no part. One stopped
by the application is no longer monitored. Stopping the worker stops every
interface it auto-connected; if the worker panics or outruns the stop
budget, they stay until the transport stops.

## Stamp policy

`rns_transport::stamp::StampPolicy` holds the stamp settings of Python
`Transport` at RNS 1.6.2: which stamps a transport emits, which it requires,
and the costs it uses. Set it with `TransportConfig::set_stamp_policy` and read
it back with `TransportConfig::stamp_policy`. In this release the policy
governs received announces, the transport's own announces (see Emitted
announces below), path requests (see Path requests below) and link requests
(see Link requests below).

The `RNS/<file>.py:line` cites in this section resolve against the Python
Reticulum repository at RNS 1.6.2, commit `88bbf939`.
`StampPolicy::python_1_6_2()` returns Python's defaults:

- `enforces()` and `enforces_link_requests()` are true
  (`Transport.STAMPS_ENFORCED` and `LR_STAMPS_ENFORCED`, `RNS/Transport.py:192-193`).
- `emits()` is true (`STAMP_DESTINATIONS`, `STAMP_PRS` and `STAMP_LRS`,
  `RNS/Transport.py:194-196`).
- `destination_cost()` 23.5, `destination_value()` 25.0, `pr_cost()` 15.8,
  `pr_value()` 15.8 and `default_link_cost()` 12.5 (`RNS/Transport.py:200-204`).
- `link_stamp_timeout()` and `pr_stamp_timeout()` 15 seconds
  (`RNS/Transport.py:205-206`).
- `max_workers()` is one grind worker per available CPU, clamped to 1 through
  `MAX_WORKERS`, the same as `GrindOptions`.

`StampPolicy::disabled()` emits no stamps and requires none; its costs keep the
values above. `.enforce(false)` is the compatibility toggle: it stops requiring
stamps on received announces, path requests and link requests, and leaves the
emit flags as they were. `emits()` stamps announces, path requests and link
requests.
`with_enforce_link_requests` and `with_emit` change one flag each.

The cost setters validate when the policy is built. `with_destination_cost`,
`with_destination_value`, `with_pr_cost` and `with_pr_value` return
`Err(StampPolicyError::InvalidCost { setting, value })`, where `setting` is
the `StampCostSetting` the value was given to, for NaN, infinite, negative and
above-100 values (`STAMP_COST_CAP`, `RNS/Transport.py:198`) rather than
clamping them the way Python's `[stamps]` config does
(`RNS/Reticulum.py:555`), so a mistyped cost is never advertised as the cap.
`with_default_link_cost` clamps a finite cost to 0 through 40
(`LINK_COST_CAP`, `RNS/Transport.py:199`) as `Destination.set_link_cost`
does (`RNS/Destination.py:423`), and rejects NaN and infinities with
`StampPolicyError::InvalidLinkCost`. The stamp timeout setters raise anything
shorter than 20 ms to 20 ms (`RNS/Reticulum.py:575`, `:579`).

### Received announces

Every announce a transport receives is validated with
`DestinationAnnounce::validate_with_cost` at the policy's `destination_cost()`
(`RNS/Identity.py:840-879`). The signature covers the whole app data,
including any stamp block. When the app data ends in a known-format block
(`0xC1`, a flags byte, the 14-byte stamp, then the announced link cost as a
fraction byte and an integer byte) and the stamp is valid at that cost, the
18 bytes are removed from the app data the announce event carries, and the
announced link cost is kept for the destination; otherwise the app data is
left exactly as signed. This holds with every policy, `disabled()` included.
`AnnounceInfo::stamp_value` carries the stamp's value whether or not it meets
the cost, `AnnounceInfo::link_cost` the link cost of a valid stamp, and
`AnnounceInfo::stamp_status()` sums both up.
`DestinationAnnounce::validate_with_cost(packet, Option<f64>)` takes the
required cost, `None` meaning `stamp::DESTINATION_COST` (23.5), which is what
`DestinationAnnounce::validate` uses. At `0.0` it accepts any known-format
block; a NaN, negative or above-`STAMP_COST_CAP` cost is refused with
`RnsError::InvalidArgument`. A block with the reserved extended bit (the high
bit of its last byte) set, or announcing a link cost above `STAMP_COST_CAP`,
is not a known format: the announce counts as unstamped and is dropped when
the policy enforces. When a valid block is the whole app data, the stripped
app data is an empty slice, where Python hands on `None`.

When the policy `enforces()`, an announce with no known-format block or with a
stamp below `destination_cost()` is dropped before it reaches the path table
(`RNS/Identity.py:891-897`), with a debug log naming the destination and the
reason. Before the queue the stamp check runs ahead of the ingress announce
limiter, in Python's order, so a stamp drop neither counts toward the
interface's ingress burst nor records a protocol violation against it. A
cached path announce restored by
`restore_reticulum_path_table` is never dropped for its stamp, even when it
was cached under a policy that did not enforce stamps, as Python restores its
path table without validating announces again (`RNS/Transport.py:579-600`).
Restore validates the announce at the default stamp cost only to read its
destination.

`Transport::remote_link_cost` returns the link cost a destination's latest
accepted announce carried with a valid stamp, like `Identity.recall_link_cost`
(`RNS/Identity.py:202-211`). An accepted announce without a valid stamp clears
it, as `Identity.remember` does (`RNS/Identity.py:109-124`), and so does
`Transport::deregister_destination`. An announce records or clears its cost
only after its signature, blackhole and identity-drift checks pass, and only
when its path is accepted or the destination already has a path or a
registered output destination: a path response or a refused path refresh for
a known destination records, and a refused announce for an unknown
destination inserts nothing. Python persists the cost with its known
destinations; here it is kept in memory only, so after a restart it is `None`
until the destination announces again. Otherwise one rule decides how long the
cost is kept: while the destination has a path or a registered output
destination. An announce whose path is accepted registers the output
destination. Every site
that removes a path or sweeps the costs applies that rule: `expire_path`,
`expire_paths_via`, `expire_paths_for_identity` (run by
`set_identity_blackholed`), `handle_link_table_cleanup`, `handle_check_links`,
the path table clear on a shared-instance disconnect and the periodic
`handle_cleanup`. Each keeps the cost of an announced destination and forgets
only a cost whose destination has neither left. Only
`deregister_destination` removes the output destination an accepted announce
registered, so the cost of an announced destination lasts until
`deregister_destination` unless a later announce clears it, and the costs held
never outnumber the destinations with a path or an output destination. That
bound is only relative: the path table and the output destinations have no cap
of their own, so the costs grow with them. The cost is the
announced one, anywhere in `0.0..=100.0` (`STAMP_COST_CAP`); a caller grinding
a link request stamp for the destination clamps it to `LINK_COST_CAP` first.

`TransportConfig::set_storage_path` takes the Reticulum storage root, the
directory Python calls `storage`. A destination's announce stamp is loaded
from `<root>/stamps/<hex>.dstamp` before a grind and written there after one,
in the file format of Python 1.6.2 (`RNS/Stamps.py:961-1023`, at RNS 1.6.2,
commit `88bbf939`), so a Python instance sharing the root finds it; with no
root set stamps stay in memory, and an application that wants them kept
persists them itself through `SingleInputDestination::stamp()` and
`set_stamp()`. A file whose `v` is not 1 (integer 1 and float 1.0 are both
version 1), that holds a stamp that is not 14 bytes or one below the
destination's target value, or that is unreadable is logged and a new stamp
is ground. The new stamp is written over such a file; a directory at the
stamp path is not replaced, the write fails with a warning and the stamp is
kept in memory only. Unreadable covers a path that is not a regular file,
a file over the 1024-byte size cap, bytes that are not exactly one msgpack
map, a missing stamp or one that is not msgpack bin, and an I/O error. The root
argument of
`Transport::persist_data`, `restore_packet_hashlist` and
`restore_reticulum_path_table`, and the directory of
`TransportConfig::set_ratchet_store_path`, are independent of the storage
root and never derived from it; pass the same root to `persist_data` for a
layout shared with Python.

`StampPolicy::default()` is `python_1_6_2()`, except in this crate's unit
tests and in builds with the `test-harness-legacy-stamps` feature, where it is
`disabled()`.

> **Warning: the `test-harness-legacy-stamps` cargo feature is for test
> harnesses only.** It makes `StampPolicy::default()` return `disabled()`, so
> any dependent that enables it turns stamp emission and enforcement off for
> every transport in that build that does not set a policy explicitly. Enable
> it only under `[dev-dependencies]`. Even there it is active in any build of
> that package that compiles dev targets (tests, examples, benches; for
> example `cargo build --release --example ...`), and a
> `cargo test --workspace` run unifies it into this library for every package
> of that run. Tests that exercise stamps must therefore construct
> `StampPolicy::python_1_6_2()` or another explicit policy and never rely on
> `StampPolicy::default()`.

### Emitted announces

`SingleInputDestination::set_emit_stamp(true)` makes the destination's
announces and path responses end their app data with the same 18-byte block,
signed with the rest (`RNS/Destination.py:366-375`). The stamp comes from
`set_stamp`, which refuses a stamp below `target_value()` for
`stamp_material()` (`RNS/Destination.py:399-415`); the announced link cost is
`link_cost()`, set with `set_link_cost` (`RNS/Destination.py:417-435`). With
emit on and no stamp, building an announce fails with
`RnsError::StampUnavailable`. Emit is off on a new destination, and the
announce bytes are then the same as before.

A transport whose policy `emits()`, `python_1_6_2()` and so
`StampPolicy::default()` included, turns emit on and raises `target_value()`
to the policy's `destination_value()` when that is higher, on
`register_destination`, `add_destination`, `send_announce` and
`try_send_announce`. It never turns emit off or lowers the value, so a stamp
the application set and enabled under a policy that does not emit is still
announced; under such a policy nothing is ground, and a destination set to
stamp without a stamp fails with `StampUnavailable`. Raising the value drops
a stamp the application set below the policy's value, and a new one is
ground; at the default policy value of 25, the floor, nothing is dropped.
Registering starts grinding a missing stamp in the background, on the
blocking thread pool and never on an async worker, one destination at a time
with `max_workers()` threads. One grind runs at a time across all
destinations, in no guaranteed order, so the first announce of a destination
can wait behind the grinds of other destinations, each about 2^25 hashes at
the default value, and without a storage root holding a usable stamp file
this repeats on every start.
A grind waits at most 300 s for the grinds ahead of it; past that it is not
started, a warning is logged and the waiting announce fails with
`StampUnavailable`.
Registering an address again while its grind runs joins that grind instead
of starting another; the new handle takes the stamp when one of its announces
waits on that grind, and otherwise grinds anew on its first announce. The
grind ends with the stamp set, cancelled by
`Transport::stop` or dropping the transport, or without a stamp when the
grind or its task fails, it returns a stamp of the wrong length, or the stamp
no longer reaches a target value changed meanwhile, or when it waited 300 s
for its turn. A grind that ends without
a stamp is not retried: the destination announces nothing until a later
`send_announce`, `try_send_announce` or shared-instance announce starts a new
one. Deregistering a destination does not cancel its grind. `send_announce`
and `try_send_announce` wait for that grind, starting one for a destination
that is not registered, and so do the shared-instance client's registration
announce and `announce_destinations_to_shared_instance`. A caller that drops
the future does not cancel the announce, with or without a grind: the
announce is still sent, and a pending grind still sets its stamp on the
destination. Of several announces waiting on one
grind only the latest is sent, and the others return `Ok(())`.
`try_send_announce` returns `StampUnavailable` when the grind ended without a
stamp or the transport stopped before its result arrived. The first announce
of a destination
therefore waits for its grind. Two transports of this crate at their defaults,
and enforcing
Python 1.6.2 peers, hear each other's announces. To keep the unstamped 0.18.5
bytes, use `StampPolicy::python_1_6_2().with_emit(false)`, which still
enforces received stamps, or `StampPolicy::disabled()`, which turns off both;
a valid stamp block is still stripped from received app data under every
policy.

`send_announce` and `try_send_announce` apply Python's same-second throttle
(`RNS/Destination.py:299-311`) to announces that are not path responses,
under every policy: an announce they are asked for in the same whole second
as the destination's last announce or path response is deferred by 2.5 s,
and `try_send_announce` returns `Ok(())`; another while one is deferred is
dropped, `try_send_announce` returns `RnsError::AnnounceThrottled` and
`send_announce` logs it at debug. A deferred announce that later fails is
logged, at debug for `StampUnavailable` and `AnnounceThrottled` and at warn
otherwise. Path responses are never throttled but count as the destination's
last announce. An announce built directly with
`SingleInputDestination::announce` is not throttled (see Known divergences).

`link_cost` belongs to the destination and is not seeded from the transport's
`StampPolicy`. Every announce, emit on or off,
is refused with `RnsError::AnnounceTooLarge` when it would exceed 500 bytes
once a relay inserts its 16-byte transport id, Python's own rule
(`RNS/Packet.py:240-243`). A path request the transport answers for a local
destination whose announce cannot be built, as before its stamp is ground, is
left unanswered and logged, at debug for `StampUnavailable` and at warn for any
other error. The shared-instance emitters log a missing stamp at debug too.

### Path requests

A received path request is taken only at 32, 48 or 64 bytes, the lengths
Python 1.6.2 parses (`RNS/Transport.py:2172-2232`), and dropped at any other
length whatever the stamp policy; under a policy that
`enforces()`, one without a stamp valid at `pr_cost()` for its destination
and tag is dropped. Every path request the transport writes carries its
identity hash after the destination. The request is HEADER_1, so it carries
no transport id on the wire; only a HEADER_2 packet serializes one
(`RNS/Transport.py:3919-3945`).

Under a policy that `emits()`, the transport sends the 64-byte stamped
request: `stamp::PathRequestStampExt` over a stamp ground at `pr_value()`
for the destination and a fresh tag, on the blocking thread pool with
`max_workers()` threads and no transport lock held
(`RNS/Transport.py:4234-4265`). `Transport::request_path` does not grind:
like the re-requests the transport makes itself, for an expired path or a
pending link that never activated, it queues the request with its tag for
the `stamped-path-requests` worker, which grinds one request at a time as
Python's single stamper does (`RNS/Transport.py:1550-1561`) and sends it
once ground. The call returns at once with a `TxDispatchTrace` whose only
count is `matched_ifaces`, the interfaces the request would go out on, so a
caller can still tell an unknown `on_iface` from a known one, and a request
that matches no interface is not queued; a
caller sees the request through the path it brings, as
`Transport::await_path` does, whose deadline is taken before the request.
The queue holds at most 64 requests, one per destination and scope: every
unscoped request for a destination shares one entry, and one scoped to an
interface has its own, as Python keys its queue (`RNS/Transport.py:1542`).
A request starts
its cooldown when the queue accepts it, as Python records the request before
it queues it (`RNS/Transport.py:3933-3934`), and the worker's send does not
record it again; a duplicate or a request that finds the queue full leaves
the cooldown alone. A grind that runs past `pr_stamp_timeout()` or fails
sends nothing and logs a warning naming the destination, as Python cancels
the emission
(`RNS/Transport.py:4254-4258`); one cancelled by `Transport::stop` sends
nothing and logs at debug, and a stamp found after the stop is not sent.
At the default `pr_value()` of 15.8 a grind takes
milliseconds. Under a policy that does not emit, the unstamped 48-byte
request is sent; an instance that is not a transport used to send 32 bytes
there, without the identity hash.

### Link requests

The stamp of a link request is its X25519 key: the key is ground until
`sha256(destination hash || Ed25519 key || X25519 key)` meets the cost, and
the request bytes are unchanged (`RNS/Link.py:363-372`). Under a policy that
`emits()`, `Transport::link` grinds the key at the link cost the destination
announced, else `default_link_cost()`, clamped to 40 (`LINK_COST_CAP`); an
announced or default cost of 0 sends a plain key, as
`stamp_cost and STAMP_LRS` does (`RNS/Link.py:319-325`). The grind runs on the
blocking thread pool with `max_workers()` threads and no transport lock held,
and the link's establishment timeout starts once the key is found. Calls to
`link` for one destination made during its grind wait for it and get the
same link. The path is checked again when a call's turn comes and once its
key is found, and `RnsError::NoPath` is returned with nothing sent if it
went. A grind that runs past `link_stamp_timeout()`, fails or is
cancelled by `Transport::stop` returns `RnsError::StampUnavailable`, sends
nothing and keeps no link, where Python closes the link with `STAMP_FAILURE`
(`RNS/Link.py:346-351`, `:388-390`, see Known divergences); the calls waiting
on a grind that fails all get `RnsError::StampUnavailable`. `Link::stamp_cost`
reads the cost a link's key was ground at, and `Link::new_with_identity` builds
an outbound link from given keys.

`Transport::restart_link` starts an outbound link over and sends a new
request with a freshly ground key, so the request has a new packet hash; a
link that becomes active while that key grinds is left active. A restart that
fails leaves the link, its id and its key as they were, and a restart that
finds a newer link to the destination in place of its own keeps the newer link
and leaves its own untouched. A `link` call waiting on a restart that fails
grinds its own key. The sync
`Link::restart` keeps a stamped link's key and logs a warning naming
`Transport::restart_link`.

Under a policy that `enforces_link_requests()`, a link request to a local
destination whose key is not a stamp at the destination's `link_cost()` is
dropped with a debug log naming the destination, gets no proof and opens no
link (`RNS/Link.py:189-198`, `:234-236`). A transport that forwards a link
request for another destination does not check its stamp, as Python does not.

## Known divergences from Python RNS

Where this crate is known to behave differently from RNS 1.5.2, or from
RNS 1.6.2 where an entry says so. Each entry names what the crate does, what
Python does, and where in Python to look: the `RNS/<file>.py:line` cites
resolve against the Python Reticulum repository
(<https://github.com/markqvist/Reticulum>) at commit `ea98db4f`, RNS 1.5.2,
the ref the `verify.yml` interop workflow checks out, unless the entry says
"at RNS 1.6.2, commit `88bbf939`"; those cites resolve at RNS 1.6.2, the
reference for the stamp, discovery and resource hashmap behaviour of this
crate.
The register covers the divergences the fork introduced; behaviour
inherited from upstream `reticulum-rs-transport` is not catalogued here,
except where a fork change made it visible, and such an entry says so.
For fork-only parity rows this register plus `docs/fork/PATCHSET.md` are the
parity ledger; the `docs/status/*` matrices are not updated per fork task.

- A request timeout fails a receipt in any status except `Receiving`, the
  packet form in `Sent` included, with `RequestError::Timeout`. Python only
  fails a receipt that reached `DELIVERED` (`RNS/Link.py:1398`
  `request_timed_out`, `:1408` `response_rejected`), so a never-answered
  packet-form request stays pending forever there.
- A packet-form response over the requester's `max_response_size` fails the
  receipt with `RequestError::Oversize`. Python rejects the response
  (`RNS/Link.py:874-876`) but the `DELIVERED` guard in `:1408` leaves that
  receipt pending.
- A response Resource that fails in transfer (a part failure, receiver retry
  exhaustion, a remote cancel) fails the receipt with
  `RequestError::Receive` in every status. Python routes the failed Resource
  through `request_timed_out` (`RNS/Link.py:914-918`), whose `DELIVERED`
  guard (`:1398`) fails only a receipt no progress callback has yet moved
  to `RECEIVING` (`:1420`); a receipt already `RECEIVING` stays there with
  the failure visible only through the Resource's own callback.
- After an over-limit response packet the receipt's `response_size()` and
  `response_transfer_size()` are left as they were. Python runs
  `update_sizes` before rejecting (`RNS/Link.py:868-871`).
- A packet-form `response_size()` is the exact packed body length. Python
  records `len(packb(body)) - 2` (`RNS/Link.py:1016-1017`).
- An in-limit response packet for a receipt already `Receiving` a response
  Resource resolves the receipt `Ready` from the packet, as Python does
  (`RNS/Link.py:857-866` `handle_response`, `:873`, `:1437-1443`), and
  cancels the response Resource still in flight with a receiver cancel on
  the link. Python lets that Resource run to completion and then discards
  it, since the pending request it would have answered is already gone
  (`:897-912`). The same holds for a response record no receipt owns: the
  packet that answers it cancels the Resource the record was receiving.
- A response record no receipt owns, for a request sent with
  `Link::request_packet*` or `Transport::send_request_resource*`, parks in
  `Receiving` between response segments with no clock; only the inbound
  Resource's own outcome clears it. Python's marker is the `RequestReceipt`,
  and a `RECEIVING` receipt is never timed out either (`RNS/Link.py:1389`),
  but Python has no receipt-less form.
- The next segment of a multi-segment response re-points the receipt, and
  the receipt-less record, at the new segment's hashes without cancelling
  an earlier segment's partial assembly. Python sets `receipt.resource` once
  in the constructor (`RNS/Link.py:1328`) and never re-points it (`:1055`).
- The receipt-less record follows the receipt clock. Python's solicitation
  marker is the `RequestReceipt`: a `DELIVERED` one past its timeout leaves
  `pending_requests` (`RNS/Link.py:1397-1405`), a `RECEIVING` one never does
  (`:1389`), and one that never reached `DELIVERED` stays, so a packet-form
  marker in Python can outlive the record here.
- A resource-form request whose Resource is proved while a response Resource
  is already being received stays `Receiving`. Python sets `DELIVERED`
  unconditionally (`RNS/Link.py:1372`).
- A legacy-length request id, one that is not 16 bytes, is not size-gated
  on the packet Response path. Python keys responses on the 16-byte receipt
  id alone (`RNS/Link.py:857-884`).
- An assembled response Resource is measured against the requester's
  `max_response_size` once more on completion and withheld if over. Python
  trusts the advertised size (`RNS/Link.py:1049`).
- `Transport::request` on a link that is not `Active`, `Stale` included, is
  refused with `RnsError::ConnectionError`. Python drops a packet only on a
  `CLOSED` link (`RNS/Packet.py:294-297`).
- A received request whose `requested_at` is not a msgpack integer or float
  is dropped before any handler runs, logged at debug. Python hands
  `unpacked_request[0]` to the handler whatever its type
  (`RNS/Link.py:919`, `:942`, at RNS 1.6.2, commit `88bbf939`).
- `LinkEvent::PacketProven` is gated on the per-link record of sent plain
  Data packet hashes; `DeliveryReceipt` is not gated and fires for every
  validly signed link proof, replays and Channel frames included. Python
  consumes the one `SENT` receipt the proof validates
  (`RNS/Transport.py:2748-2761`).
- The sent-hash record keeps the latest 1024 hashes per link, oldest
  dropped, with no time-based cull. Python culls transport-wide at
  `MAX_RECEIPTS` (`RNS/Transport.py:159`, `:745-748`) and also times a link
  receipt out at `max(rtt * traffic_timeout_factor, TRAFFIC_TIMEOUT_MIN_MS /
  1000)` seconds (`RNS/Packet.py:428`).
- Only plain Data packets (`PacketContext::None`) are recorded and proved.
  Python records a `PacketReceipt` for every `DATA` packet outside the
  link-control and Resource contexts, request and response packets included
  (`RNS/Transport.py:1359-1377`).
- The link proves plain Data packets by default (`ProofStrategy::All` on
  every link). Python proves only under `PROVE_ALL` or `PROVE_APP`
  (`RNS/Link.py:961-968`) and its default is `PROVE_NONE`
  (`RNS/Destination.py:161`), so a stock Python peer never sends
  `PacketProven` here. Python has one `proof_strategy` per destination for
  its opportunistic packets and its links' packets alike
  (`RNS/Destination.py:360-367`); this crate keeps `proof_strategy` (default
  `None`) and `link_proof_strategy` (default `All`) apart. The link strategy
  and the destination's `proof_requested_callback` are copied onto a link
  when it is accepted; Python's link reads the destination's strategy and
  callback live per packet (`RNS/Link.py:961-968`), so a destination-level
  change here reaches only links accepted afterwards.
- A retried Resource advertisement re-sends the identical prepared packet,
  so the receiver's duplicate filter drops it and the
  `ResourceAcceptHook` runs once per advertisement. Python builds a fresh
  packet per retry (`RNS/Resource.py:597-598`) and re-runs `ACCEPT_APP`.
- Without a `ResourceAcceptHook` every plain advertisement is accepted,
  Python's `ACCEPT_ALL` (`RNS/Link.py:1075-1076`). Python's default is
  `ACCEPT_NONE` (`RNS/Link.py:239`, `:1065`), which has no equivalent here;
  a hook that always returns `false` is the closest.
- Every announce, path responses included, reaches
  `Transport::recv_announces()` flagged with `is_path_response`. Python's
  default announce handler drops path responses unless it sets
  `receive_path_responses` (`RNS/Transport.py:2500-2504`).
- Inherited from upstream, surfaced by `OutboundFailure::RetriesExhausted`:
  the sender counts its retry budget in `Transferring` too, one retry per
  retry interval without a part request, and fails with `RetriesExhausted`
  when it runs out. Python's sender waits one RTT-scaled `max_wait` there
  with no retries, then cancels (`RNS/Resource.py:643-650`); its
  `retries_left` budget applies while advertised (`:588-590`) and while
  awaiting the proof (`:659-661`).
- `attach_shared_instance` does not force transport, remote management or
  probes off as Python does (`RNS/Reticulum.py:438-440`): the caller keeps
  `transport_enabled` as configured.
  `SharedInstanceOptions::with_tunnel_synthesis` is a fork extension, off
  by default, under which the client synthesizes a tunnel at attach and on
  every reconnect; Python's `LocalClientInterface` never does
  (`RNS/Interfaces/LocalInterface.py` has no tunnel code; `wants_tunnel` is
  set by network-facing clients such as `RNS/Interfaces/TCPInterface.py:179`).
- `attach_shared_instance` refuses a `Tcp` endpoint whose address is not
  loopback by default and attaches it only under
  `SharedInstanceOptions::allow_remote_endpoint(true)`, a fork extension:
  Python's `LocalClientInterface` connects to `127.0.0.1` only and has no
  remote option at all (`RNS/Interfaces/LocalInterface.py:109`).
- While attached, the duplicate filter is skipped only for packets arriving
  on the shared-instance interface (or everywhere when no interface is
  flagged); the transport's other interfaces keep filtering, where a Python
  client brings up no other interface at all (`RNS/Reticulum.py:745`), so
  Python filters nothing in that mode (`RNS/Transport.py:1618-1627`).
- The reverse-routing source notes live in the same cache as the duplicate
  filter, so a Data packet received while attached to a shared instance is
  treated as seen after a detach. Python's `add_packet_hash` guard
  (`RNS/Transport.py:1618-1627`) keeps `packet_hashlist` empty of it, since
  `reverse_table` is a separate dict there, and the shared-instance drop
  flush keeps those notes' hashes in the cache too.
- The TCP shared-instance client redials at once after a drop that ended a
  connection of at least `MIN_STABLE_CONNECTION` (2 s), and after the first
  short-lived one; Python's `LocalClientInterface` sleeps `RECONNECT_WAIT`
  before every redial (`RNS/Interfaces/LocalInterface.py:159-160`). The
  unix client follows Python.
- Inherited from upstream, made visible by the `Handshake` LINKCLOSE
  widening: a responder-side link becomes `Active` when it proves
  (`destination/link_parts/link_sections/new.rs:137-138`, called from
  `transport/path.rs:372` before the `in_links` insertion at `:383`), so no
  link of this crate is ever observable in `Handshake` from the tables.
  Python's responder stays `HANDSHAKE` after `validate_request` runs
  `handshake()` and `prove()` (`RNS/Link.py:186-213`, the status set at
  `:350`) and `register_link` files it under `active_links` in that status
  (`RNS/Transport.py:2928-2937`) until the RTT packet makes it `ACTIVE`
  (`RNS/Link.py:516-523`). So Python's drop flush can tear down a
  `HANDSHAKE` responder link and send its LINKCLOSE (`RNS/Link.py:668`),
  where this crate's drop flush finds only `Active` ones; the widened
  `Link::teardown` sends the packet for a `Handshake` link a caller holds
  outside the tables.
- `AutoInterfaceConfig::unicast_discovery_port` steps down to 65534 when
  `discovery_port` is 65535, so the pair stays adjacent and distinct; Python
  computes `discovery_port + 1` (`RNS/Interfaces/AutoInterface.py:173`) and
  its unicast bind fails there.
- A `TcpClient` or `LocalUnixClient` failed connect logs at warn on the
  first attempt since the last established stream, on a change of failure
  kind and on every 30th attempt, and at debug between, each line ending in
  ` (attempt N)`. Python logs every failed attempt at debug
  (`RNS/Interfaces/TCPInterface.py:288`,
  `RNS/Interfaces/LocalInterface.py:159-167`).
- Announce ingress control measures an interface's announce frequency as
  the inverse of the mean gap over its last 6 samples plus the gap to now
  (`transport/announce_limits.rs`), and arms the held-announce release when
  a burst deactivates, releasing a held announce only once the burst has
  ended and reporting hold plus penalty as the hold delay. Python divides
  the sample count by the span back to the oldest of 48 samples, dropping
  the oldest past a 10 s decay (`RNS/Interfaces/Interface.py:60-67`,
  `:346-355`), arms the release at activation (`:206`) and releases on the
  interval plus a frequency-under-threshold check alone (`:277-282`), with
  the burst still active; both sides re-arm the release per release
  (`:293`). The thresholds, hold, penalty and release interval (`:76-84`),
  the more-than-two-sample floor on the measurement (`:84`, `:346-348`),
  the sustained clock and the two-sample release guard (`:188-211`) follow
  Python, and a shared-instance interface, the client's and the child a
  shared instance holds per accepted client, is never limited
  (`RNS/Interfaces/LocalInterface.py:130`). The formula and the release
  arming are inherited from upstream `reticulum-rs-transport`; the constants
  refresh and the sustained clock make the difference observable.
- `RpcKey::from_hex` refuses the empty and whitespace-separated `rpc_key`
  values `bytes.fromhex` accepts and Python runs the listener with
  (`RNS/Reticulum.py:360-364`, `:499-505`), and
  `transport::shared_instance_rpc` challenges a Python 3.11 or older
  server in its legacy raw HMAC-MD5 form, where the stdlib client always
  sends a `{sha256}` challenge (`connection.py:970`, `:976`).
- The outbound link establishment timeout sizes its first hop from the
  local next-hop interface's bitrate at the 500-byte Reticulum MTU
  (`RNS/Transport.py:3194-3197`); a Python shared-instance client asks the
  shared instance for `first_hop_timeout` over the control connection
  instead (`RNS/Reticulum.py:1728-1732`), so the two differ by the gap
  between the client interface's bitrate guess and rnsd's next-hop bitrate,
  milliseconds when the shared instance's next hop is a TCP interface and
  seconds behind a slow radio hop (about 3.3 s at 1200 bps);
  `shared_instance_rpc::first_hop_timeout` reads rnsd's figure for a caller
  that wants to close that gap itself.
- `Transport::remote_link_cost` is kept in memory only: it lasts until
  `deregister_destination`, the one call that removes the output
  destination an accepted announce registers, unless a later announce clears
  it, is dropped earlier only for a destination left with neither a path nor
  an output destination, so the costs held never outnumber the destinations
  with a path or an output destination, and is `None` after a restart until
  the destination announces again. Python
  stores the announced link cost with
  its known destinations and persists it
  (`RNS/Identity.py:109-124`, `:202-211`, at RNS 1.6.2, commit `88bbf939`).
- No policy turns received stamp checking off: every `StampPolicy`,
  `disabled()` included, strips a valid stamp block from the announced app
  data and records its link cost. Python skips the block entirely when
  `Transport.STAMPS_ENABLED` is false and hands on the app data as signed
  (`RNS/Identity.py:848`, `RNS/Transport.py:191`, at RNS 1.6.2, commit
  `88bbf939`).
- The announce stamp cost a received announce is checked at is
  transport-wide, `StampPolicy::destination_cost()`. Python reads it from
  the receiving interface's `destination_cost`, which falls back to
  `Transport.DESTINATION_COST` when the interface sets none
  (`RNS/Identity.py:801-803`, `RNS/Interfaces/Interface.py:396-399`, at
  RNS 1.6.2, commit `88bbf939`).
- An announce dropped for its stamp before the queue never reaches the
  ingress announce limiter, the order Python checks in
  (`RNS/Identity.py:891-897`), so a flood of distinct unstamped or
  under-stamped announces costs one signature and stamp check each without
  counting toward the interface's ingress burst. Like Python, the crate
  remembers up to 384 announces dropped for their stamp, signature or
  destination hash and refuses a repeat unchecked; its key is the packet
  hash together with the context flag, so a copy with the ratchet flag
  flipped is cached apart from the announce it was made from. Python keys
  the cache by packet hash alone, which leaves out that flag
  (`RNS/Identity.py:709-722`, `:757-778`, at RNS 1.6.2, commit `88bbf939`).
  Announces dropped from a blackholed identity are not cached here; Python
  caches them too.
- The stamp receive above lives in this crate only. The workspace crate
  `rns-core` (`crates/libs/rns-core/src/destination_parts/module_core.rs`)
  has its own `AnnounceInfo`
  and `DestinationAnnounce::validate`, which neither decode nor strip the
  stamp block, and `rns-embedded-mininode` validates with it, so a stamped
  announce received there keeps the 18 bytes in its app data and is never
  enforced. Python decodes, strips and enforces the block on every receiver
  (`RNS/Identity.py:848-897`, at RNS 1.6.2, commit `88bbf939`).
- `SingleInputDestination::set_link_cost` and `set_target_value` refuse NaN
  with `RnsError::InvalidArgument` and keep the value held before; Python's
  `min` and `max` turn NaN into whichever bound comes first in the call
  (`RNS/Destination.py:409-423`, at RNS 1.6.2, commit `88bbf939`).
  `link_cost()` reads back the cost on the fixed-point grid the stamp block
  carries, where Python's `get_link_cost` returns the float as set and
  quantizes it only on the wire (`RNS/Destination.py:371`, `:425-435`).
- The announce stamp emit lives in this crate only. The `rns-core`
  `announce` builder
  (`crates/libs/rns-core/src/destination_parts/module_core.rs`), which
  `rns-embedded-mininode` uses, appends no stamp block and has no 500-byte
  size check. Python stamps every announce while `STAMP_DESTINATIONS` is on
  and refuses an oversize one (`RNS/Destination.py:366-375`,
  `RNS/Packet.py:240-243`, at RNS 1.6.2, commit `88bbf939`).
- A transport whose policy emits starts grinding a destination's announce
  stamp when the destination is registered, loading a stored stamp just
  before the grind. Python loads a stored stamp when the destination is
  built and grinds only for its first announce
  (`RNS/Destination.py:211-216`, `:313-317`, at RNS 1.6.2, commit
  `88bbf939`).
- A ground stamp is written to the storage root only when the destination
  accepts it as its stamp. Python stores every ground stamp
  (`RNS/Destination.py:282`, at RNS 1.6.2, commit `88bbf939`).
- A stored stamp file that is discarded is logged at warn. Python drops a
  file with another version silently and one whose stamp has the wrong
  length or a value below the required one at debug
  (`RNS/Stamps.py:1005-1016`, at RNS 1.6.2, commit `88bbf939`).
- A stored stamp file whose `v` is `true` is discarded as another version,
  since only integer 1 and float 1.0 are version 1; Python compares `v` with
  `!= 1`, which `True` passes. A `stamp` that is not msgpack bin is
  unreadable and logged at warn, where Python drops a non-bytes stamp at
  debug (`RNS/Stamps.py:1005-1010`, at RNS 1.6.2, commit `88bbf939`).
- A stamp file over 1024 bytes is unreadable and not read. Python reads the
  whole file (`RNS/Stamps.py:1004`, at RNS 1.6.2, commit `88bbf939`).
- With no storage root set through `TransportConfig::set_storage_path`,
  announce stamps stay in memory without a log line, and every start grinds
  them again. Python finds no stamps directory without
  `Reticulum.storagepath` and logs "No storage path available, destination
  stamp not persisted" at warning for each stamp it cannot store
  (`RNS/Stamps.py:964-966`, `:980-984`, at RNS 1.6.2, commit
  `88bbf939`).
- On Unix the stamp file is written owner-only (0600) in an owner-only
  (0700) `stamps` directory, atomically through a temporary file and a
  rename. Python writes it with a plain `open` and `os.replace`, under the
  process umask (`RNS/Stamps.py:986-993`, at RNS 1.6.2, commit `88bbf939`).
- Ratchets are not derived from the storage root: remote ratchets persist
  only where `TransportConfig::set_ratchet_store_path` points. Python keeps
  them in `known_destinations.db` through `store.remember_ratchet` when that
  store exists (`RNS/Identity.py:548-554`), falls back to files under
  `<storage>/ratchets` only without it (`:556-578`), and keeps them in memory
  only on a shared-instance client (`:563`), at RNS 1.6.2, commit
  `88bbf939`.
- The same-second announce throttle is checked once the stamp is ready,
  when the announce is built. Python checks it before the announce is
  queued for its stamp (`RNS/Destination.py:299`, at RNS 1.6.2, commit
  `88bbf939`), so an announce that waited for a long grind can be deferred
  here where Python would have sent it.
- Only `Transport::send_announce` and `Transport::try_send_announce` apply
  the same-second announce throttle. An announce an application builds
  itself with `SingleInputDestination::announce` is not throttled, though
  it still sets the destination's timebase. Python throttles inside
  `Destination.announce` itself (`RNS/Destination.py:299-311`, at RNS
  1.6.2, commit `88bbf939`).
- A destination's stamp value never drops below 25, `DESTINATION_VALUE`,
  so a `StampPolicy::with_destination_value` below 25 leaves registered
  destinations at 25. Python's floor is the configurable
  `Transport.DESTINATION_VALUE` itself (`RNS/Destination.py:407`,
  `RNS/Reticulum.py:559`, at RNS 1.6.2, commit `88bbf939`).
- A path request for a local destination whose stamp is still grinding is
  left unanswered, and the requester has to ask again. Python queues the
  path response and sends it once the stamp is ready
  (`RNS/Transport.py:1530-1531`, at RNS 1.6.2, commit `88bbf939`).
- A path request the transport relays for another requester
  (`generate_recursive`) is generated anew, unstamped, as 48 bytes, so it
  drops even a valid stamp the received request carried. Python relays the
  received `ext_payload` verbatim (`RNS/Transport.py:4095`, `:4163`,
  `:4177`), and appends a filler block, `0xC1 0xFF` and 14 zero bytes, to
  an unstamped one while it stamps its own requests
  (`RNS/Transport.py:4151-4152`, `:4171-4172`), which a Python receiver logs
  as a lenient relay (`:2214`). A Python 1.6.2 neighbour enforcing path
  request stamps drops the relayed request (at RNS 1.6.2, commit
  `88bbf939`).
- No path request stamp is cached: every stamped path request the
  transport sends is ground anew with a new tag. Python keeps a cache of
  ground stamps keyed by destination and tag and sends a cached one at
  once (`Transport.pr_stamp_cache`, `RNS/Transport.py:3929-3941`,
  `:4239-4262`, at RNS 1.6.2, commit `88bbf939`).
- The stamped path request queue holds 64 requests; a request already
  queued for the same destination and scope keeps the first entry with its
  route and tag, and one that finds the queue full is dropped with a
  warning. Python holds 32 and replaces the queued entry with the newer
  request at the back of the queue (`RNS/Transport.py:115-121`, `:209`,
  `:1541-1548`, at RNS 1.6.2, commit `88bbf939`).
- A shared-instance client's registration announce, and its re-announce of
  every destination, skip a destination that is no longer registered at the
  time the announce is built, after any stamp wait and, for the registration
  announce, its 0.25 s delay. The re-announce sends the destinations that
  need no grind before it waits on any, so a grind no longer holds back
  destinations that are already stamped; the grinds themselves still run one
  at a time. Python's registration thread announces
  after its 0.25 s sleep whatever the registration state, and its single
  stamper sends queued announces in queue order (`RNS/Transport.py:3403-3407`,
  `:1551-1563`, at RNS 1.6.2, commit `88bbf939`).
- A destination's grind waits at most 300 s for the grinds of other
  destinations, then gives up and its announce fails until the next one
  starts a new grind. Python's single stamper works through its queue with
  no such bound (`RNS/Transport.py:1551-1563`, at RNS 1.6.2, commit
  `88bbf939`).
- `Transport::link` and `Transport::restart_link` clamp the link cost a
  destination announced to `LINK_COST_CAP`, 40, before they grind the
  request key, which keeps the cost within the highest one a Python
  destination sets (`RNS/Destination.py:423`). Python grinds the announced
  cost as it is, up to `STAMP_COST_CAP`, 100 (`RNS/Link.py:319`,
  `RNS/Stamps.py:397`, at RNS 1.6.2, commit `88bbf939`). A responder of this
  crate checks its own `link_cost()`, never above 40. A grind at 40 rarely
  ends within `link_stamp_timeout()`, so a link to a destination announcing
  a cost that high still ends in `RnsError::StampUnavailable` once the
  timeout passes.
- A link request whose key grind runs past `link_stamp_timeout()`, fails or
  is cancelled makes `Transport::link` return
  `Err(RnsError::StampUnavailable)` and builds no `Link`, so the caller
  learns of the failure from that error alone. Python has already built the
  `Link` and closes it, setting `teardown_reason` to `STAMP_FAILURE` and
  calling its `link_closed` callback (`RNS/Link.py:346-351`, `:388-390`, at
  RNS 1.6.2, commit `88bbf939`).
- `stamp::cost_to_fp` maps a NaN or positive infinite cost to
  `MAX_COST_FP`, the fixed-point form of `STAMP_COST_CAP`, and negative
  infinity to 0, so `cost_to_bytes` and `quantize_cost` take any float.
  Python's `cost_to_fp` raises on all three in `math.floor`; a finite cost
  below 0 or above the cap clamps the same way on both sides
  (`RNS/Stamps.py:915-917`, at RNS 1.6.2, commit `88bbf939`).
- `stamp::target_from_fp` returns `None` for a fixed-point cost above
  `MAX_COST_FP`, and `target_from_cost` is total because the cost is clamped
  first. Python's `target_from_fp` fails its assertion there
  (`RNS/Stamps.py:937-938`, the target built at `:943-949`, at RNS 1.6.2,
  commit `88bbf939`).
- The sync `Link::restart`, and a request made after a link closed, keep a
  stamped link's ground key, so the request repeats the last one byte for
  byte and a Python transport drops it as a duplicate packet hash
  (`RNS/Transport.py:1960-1970`, which rnsd applies for its local clients,
  `:1919`, at RNS 1.6.2, commit `88bbf939`); the link logs a warning.
  `Transport::restart_link` grinds a fresh key.
- A received link request is taken at any length of 64 bytes or more, the
  bytes past the two keys and the 3-byte signalling read as before. Python
  takes exactly 64 or 67 bytes and drops any other length at debug
  (`RNS/Link.py:191`, `:238-240`, at RNS 1.6.2, commit `88bbf939`). This is
  inherited from upstream; the stamp check reads only the first 64 bytes,
  as Python's does.
- A received Resource's application flag is read from its advertisement
  alone, with `ResourceAdvertisement::app_flag()`, which the resource accept
  hook sees; `ResourceEventKind::Complete` does not carry it. Python keeps
  it on the received `Resource` as `app_flag` (`RNS/Resource.py:186`, at
  RNS 1.6.2, commit `88bbf939`).
- `discovery::announce::encode_announce` announces a `TCPClientInterface`
  under that type, and reticulumd publishes a configured `tcp_client`
  interface that way. Python never sends one: it aborts the announce of a
  TCP client without KISS framing and announces one with KISS framing as a
  `KISSInterface` (`RNS/Discovery.py:181`, `:229-233`). Its receiver
  decodes such an announce and then drops the record, as
  `InterfaceDiscoveryStore` does, since `TCPClientInterface` is not a type
  it stores (`RNS/Discovery.py:494`, `:607`, at RNS 1.6.2, commit
  `88bbf939`).
- No discovery announce stamp is cached: every `encode_announce` call
  grinds the stamp anew, so reticulumd grinds once per announce interval
  even when the interface has not changed. Python keeps the ground stamp
  keyed by the hash of the packed interface fields and sends it again
  (`InterfaceAnnouncer.stamp_cache`, `RNS/Discovery.py:242-245`, at RNS
  1.6.2, commit `88bbf939`).
- `Transport::start_interface_discovery` validates discovery announces one
  after another off the transport's announce stream, so a burst waits its
  turn, and when the worker falls more than 1024 announces behind the
  oldest are skipped with a warning. Python drops a discovery announce that
  arrives while another stamp is being validated (`validation_lock`,
  `RNS/Discovery.py:319-321`)
  and keeps no queue. Python also caches every validated payload by full
  hash and skips a repeat, valid or not (`RNS/Discovery.py:301-312`,
  `:340-345`); the worker keeps no such cache and validates each announce
  the transport accepts (at RNS 1.6.2, commit `88bbf939`).
- Interface discovery has a fork-only lifecycle. Python starts it once with
  `Transport.discover_interfaces`, which does nothing when it is already
  running (`RNS/Transport.py:755-757`), never stops it, and stores under
  `Reticulum.storagepath` (`RNS/Discovery.py:520`). Here
  `stop_interface_discovery` and `Transport::stop` end it, a second
  `start_interface_discovery` returns `DiscoveryStartError::AlreadyRunning`,
  and the storage root can be set per start (at RNS 1.6.2, commit
  `88bbf939`).
- Auto-connect dials a `TcpClient` in the default interface mode, with no
  announce rate target and no configured bitrate. Python adds a
  `BackboneClientInterface` (a `TCPClientInterface` on Windows and macOS)
  in gateway mode on a transport node, with the auto-connect mode, gravity
  and announce rate settings of `[reticulum]` and a configured bitrate of
  5 Mbit/s (`RNS/Discovery.py:850-900`, at RNS 1.6.2, commit `88bbf939`).
  Python never stops the interfaces it auto-connected; here stopping the
  discovery worker stops them.
- The shared-instance registration sent by `with_shared_instance_rpc` uses
  a random requester per worker; Python uses the hash of its per-process
  application identity (`RNS/Reticulum.py:2410`, at RNS 1.6.2, commit
  `88bbf939`). The shared instance keys the registration by requester only.
- Resource hashmap stride inference (receiver): when an advertisement
  carries fewer map hashes than the resource has parts, the receiver takes
  that count as the sender's hashmap segment length, and after an
  advertisement without a hashmap it takes a short segment zero's count the
  same way; with neither, it assumes the stride a sender on the same link
  would use. Python always places hashmap updates by `HASHMAP_MAX_LEN` = 74
  (`RNS/Resource.py:500-507`, at RNS 1.6.2, commit `88bbf939`). Python
  senders always advertise or first update `min(74, n)` hashes, so nothing
  changes against Python; this keeps 0.18.x Rust senders, which used a stride
  derived from the link MDU, working.
- Resource hashmap stride on small links (sender): when the largest stride-74
  hashmap update for a resource, `min(parts, 74)` hashes, does not fit the
  link MTU, a Rust sender cuts the hashmap at the stride the link MDU leaves
  room for in an advertisement, so Rust peers still move such resources.
  Python cuts at 74 on every link (`RNS/Resource.py:1074-1081`, at RNS 1.6.2,
  commit `88bbf939`) and cannot send such an update (`RNS/Packet.py:245`), so
  the resource fails between Rust and Python there just as it does between
  two Python peers: a Python receiver given the MTU-derived stride indexes
  past its hashmap at `RNS/Resource.py:506`.

Not implemented (transport-node features outside the client scope):

- A received tunnel synthesis is taken only at its exact unextended
  length: one with bytes after the signature is dropped at debug, and the
  transport never answers a synthesis with one of its own
  (`transport/tunnels.rs`). Python 1.6.2 always appends a msgpack map of its
  implementation, version, transport flag and stamp costs, signed with the
  rest (`RNS/Transport.py:3175-3179`, `:3187-3189`), takes any trailing
  bytes as that extension (`:3229`, `:3236-3240`), and synthesizes a tunnel
  in reverse on an interface that has not emitted one yet (`:3286`,
  `synthesize_tunnel(interface, reverse=True)`, defined at `:3170`), at
  RNS 1.6.2, commit `88bbf939`. A Python 1.6.2 peer's synthesis therefore
  establishes no tunnel here. The attach-time synthesis entry above covers
  when this crate sends one.
- Announces of every destination type are admitted: the crate has no
  blocked or allowed type lists and no required-types-only mode, and serves
  no type registration; `shared_instance_rpc::wants_destination_type` only
  asks a Python shared instance to let a type through. Python's `[filter]`
  section sets `required_only`, `ignored_types` and `allowed_types`
  (`RNS/Reticulum.py:515-527`), and an announce of a blocked type, or under
  `required_only` of a type neither allowed nor registered by a client, is
  dropped on ingress (`RNS/Transport.py:2123-2130`), at RNS 1.6.2, commit
  `88bbf939`.
- The hop limit is fixed: a received packet whose header already carries
  128 hops, `PATHFINDER_M`, fails to decode on every carrier and is dropped
  (`packet.rs:201`), and no setting lowers that, transport-wide or per
  interface. Python drops a packet whose received hop count is not below
  `Transport.HOP_LIMITER`, or below the receiving interface's `hop_limiter`
  when one is set, before it adds its own hop, and counts it in the
  interface's `hop_limiter_hits` (`RNS/Transport.py:2108-2109`, `:2114`,
  `RNS/Interfaces/Interface.py:392-393`). `[filter] hop_limiter` and an
  interface's `hop_limiter` set the two, clamped to 0 through `PATHFINDER_M`
  (`RNS/Reticulum.py:529-531`, `:1074-1077`). After decoding, the crate adds
  the receive hop, takes it back off for a packet from a local client or
  from the shared instance, and drops a count above 128 as a protocol
  violation (`transport/inbound_processing.rs:184-186`, `:197`). The hop
  taken back off lets a received count of 127 through, as Python does, and
  cannot let 128 through because decoding has already refused it. The one
  difference at the default of 128 is the local hops delta: when this
  process is not attached to a shared instance, a packet that arrives with
  0 hops on an interface other than the shared instance, addressed to a
  destination that is not plain or group, has the delta from
  `set_local_hops_delta` added before that check
  (`transport/inbound_processing.rs:156-159`, `transport/handler.rs:433-446`),
  so a delta of 128 or more drops it, 129 or more for a packet from a local
  client, where Python adds no delta before its check. Python also removes
  a path longer than `HOP_LIMITER` from its table
  (`RNS/Transport.py:1216`), at RNS 1.6.2, commit `88bbf939`.
- A pending announce rebroadcast goes out on every interface but the one
  the announce arrived on, and only hearing it passed on by another node
  ends it early (`transport/announce_table.rs`). Python 1.6.2 also leaves
  out each interface that is not a shared medium on which an identical copy,
  same packet hash, arrived while the rebroadcast waited
  (`RNS/Transport.py:2693-2696`, `:985`, `:1007`, `:1748-1749`), and ends
  the rebroadcast once it has heard `LOCAL_REBROADCASTS_MAX`, 2, neighbours
  rebroadcast it at the same hop count (`:175`, `:2575-2582`), at RNS 1.6.2,
  commit `88bbf939`.
- The path table removes an entry when it expires or a caller drops it, and
  has no size target: a path that is never used lasts as long as a used one.
  Python 1.6.2 also removes a path never used within its unused-path linger
  and, while it holds more never-used paths than its pool target
  (`PATH_POOL_UNUSED_MAX`, 1536, shrinking toward `PATH_POOL_UNUSED_MIN` as
  used paths pass `PATH_POOL_USED_TARGET`), culls the never-used paths that
  expire soonest (`RNS/Transport.py:231-233`, `:1212-1215`, `:1220-1228`),
  at RNS 1.6.2, commit `88bbf939`. Python keeps one path table and does not
  shard it either.
- The crate keeps no store of known destinations: `Transport::persist_data`
  writes the packet hashlist and the path table alone, and the rnsd RPC
  client has no `get: known_destinations` call. Python 1.6.2 writes its
  known destinations behind to a SQLite database,
  `<storage>/known_destinations.db` (`RNS/Storage.py:400-426`,
  `RNS/Identity.py:286`), which also holds remote ratchets (see the ratchet
  entry above), and serves the table over its RPC
  (`RNS/Reticulum.py:1600`, `:2082-2099`), at RNS 1.6.2, commit `88bbf939`.
- `PrivateIdentity` has no constructor that grinds its X25519 key to a stamp
  value. `stamp::generate_stamped_key` grinds such a key, and the transport
  calls it only for link request keys (`transport/link_stamp.rs`). Python's
  `Identity(value=...)` grinds a new identity's encryption key against its
  signing key (`RNS/Identity.py:1050`, `:1079-1087`, at RNS 1.6.2, commit
  `88bbf939`).
- The stamp settings are set in code only, with
  `TransportConfig::set_stamp_policy`, and reticulumd reads no `[stamps]`
  section: it runs `StampPolicy::disabled()`, so it neither stamps nor
  requires stamps. Python reads `enforce_stamps`, `stamp_destinations`,
  `stamp_prs`, `always_stamp_lrs`, the costs and values, both stamp
  timeouts, `max_workers` and `worker_niceness` from `[stamps]`
  (`RNS/Reticulum.py:533-586`), and rnsd enforces stamps by default
  (`RNS/Transport.py:192-193`), at RNS 1.6.2, commit `88bbf939`.
- The workspace `rnpath` (`crates/apps/rns-tools`) prints a path as
  `<hash> is <n> hops away via <hash> on <interface> expires <time>`,
  without the destination's announced stamp value, its link cost or its last
  use, and the workspace `rnstatus` sums packet filter hits over every
  interface into one `Ingress diagnostics` line. Python 1.6.2's rnpath ends
  each path with `(dv:<value>/lc:<cost>)` and its usage
  (`RNS/Utilities/rnpath.py:314`, `:318`), and its rnstatus prints
  `Flt. Hits` per interface (`RNS/Utilities/rnstatus.py:748-749`), at
  RNS 1.6.2, commit `88bbf939`.

Not divergences:

- `RejectReason::PeerCancelled` is the only reason produced: a receiver
  cancel carries only the resource hash (`RNS/Resource.py:155-165`), so the
  sender never learns the motive. API shape, not behaviour.
- `is_path_response` repeats the peer's packet context
  (`RNS/Transport.py:2524-2528`) and is not matched against any path request
  this transport sent: information, not a check.
- `AnnounceEvent::emitted` and `AnnounceEvent::random_blob` are the bytes
  Python already carries in every announce and keeps in its path table
  (`RNS/Transport.py:2217`, `:3725-3729`); the fork exposes them in-process,
  Python's announce handlers take no argument for them. API shape, not
  behaviour.
- A Channel frame is proved (`RNS/Link.py:1147-1151`) but posts no
  `PacketProven`: its hash is never recorded. A fact of this crate's API.
- The 1024-slot request dispatch queue is a resource limit; Python has no
  bound (`RNS/Link.py:1004-1005`).
- The resource-form request clock anchored at `Delivered` and never
  expiring while `Receiving` is parity (`RNS/Link.py:1373`, `:1389`).
- `Transport::interface_events()` is a fork-only stream of client interface
  state tagged by interface; Python's clients log their state changes and
  expose no event stream (`RNS/Interfaces/LocalInterface.py:159-167`,
  `:255-266`). API shape, not behaviour.
- `Transport::path_interface` is a fork-only in-process read of one path's
  interface, display name, local learn time and hops; Python's
  `Transport.next_hop_interface` returns the interface object
  (`RNS/Transport.py:3156-3164`) and the timestamp sits in the table row
  (`:4122`). Only the path-table branch is mirrored: Python answers the
  shared-instance interface for a destination in `destinations_map`
  (`:3163`), where a destination of this transport's own has no path table
  entry and answers `None`. API shape, not behaviour.
- `Transport::interface_connect_count()` is a fork-only per-interface count of
  established streams; Python's reconnect loop keeps only a per-burst local
  `attempts` and no count of established streams
  (`RNS/Interfaces/TCPInterface.py:270-298`, `:274-277`). API shape, not
  behaviour.
- `Transport::interface_peer_count()` is a fork-only in-process read of the
  AutoInterface discovery peer table length; Python exposes the count only
  through rnstatus and its RPC (`RNS/Reticulum.py:1501-1503`,
  `RNS/Interfaces/AutoInterface.py:126`,
  `RNS/Utilities/rnstatus.py:555-556`). The `"peers"` key of
  `AutoRuntimeStatusHandle::to_json()` is always present and never null,
  where Python's `interface_stats` emits `peers` only for an interface
  that carries a `peers` attribute (`RNS/Reticulum.py:1501`) and writes
  `None` only for a `peers` attribute set to `None` (`:1502-1503`), which
  no RNS 1.5.2 interface does (`RNS/Interfaces/AutoInterface.py:126`,
  `RNS/Interfaces/WeaveInterface.py:867`, the two interfaces that carry
  one). API shape, not behaviour.
- `transport::shared_instance_rpc` is a fork-only typed client of the rnsd
  `interface_stats` RPC; Python has no typed client, rnstatus reads the
  reply dict directly (`RNS/Utilities/rnstatus.py:555-556`,
  `RNS/Reticulum.py:1397-1402`), and the RPC server stays Python-only:
  reticulumd hosts no `multiprocessing.connection` listener as of this
  release. API shape, not behaviour.
- The path calls `path_table`, `next_hop_interface_name`, `drop_path`,
  `drop_all_via` and `first_hop_timeout` and the settling helper
  `drop_path_settled` are a fork-only typed client of the `path_table`,
  `next_hop_if_name`, `first_hop_timeout`, `drop path` and `drop all_via`
  requests rnpath drives through `Reticulum.get_path_table`, `drop_path`
  and `drop_all_via` (`RNS/Utilities/rnpath.py:255`, `:406`, `:427`;
  `RNS/Reticulum.py:1630-1635`, `:1671-1676`, `:1681-1686`) and `rpc_loop`
  serves (`RNS/Reticulum.py:1283-1306`); the settling helper is client-side
  polling of what Python's cull does on its own tick
  (`RNS/Transport.py:855`). API shape, not behaviour.
- `rate_table`, `blocked_until` and `RpcError::NotServed` are a fork-only
  typed client of the `rate_table` request rnpath reads through
  `Reticulum.get_rate_table` (RNS 1.6.2 `RNS/Utilities/rnpath.py:336`,
  `RNS/Reticulum.py:2062-2071`). Python's own client logs a failed call
  and returns an empty table, which reads as nothing blocked (RNS 1.6.2
  `RNS/Reticulum.py:2069-2071`), where this client returns the error and
  leaves the not-blocked reading to the caller. API shape, not behaviour.
- `RpcError::is_transient()` is a fork-only predicate; Python's clients
  have no retry rule: rnstatus makes one call and swallows any exception
  into "Could not get RNS status" (`RNS/Reticulum.py:1397-1402`,
  `RNS/Utilities/rnstatus.py:355-356`, `:821`) and rnpath makes one call
  with no handler around it (`RNS/Utilities/rnpath.py:255`, `:406`,
  `:427`; only `KeyboardInterrupt` is caught, `:525`).
  API shape, not behaviour.
- `RpcEndpoint::Tcp` dials the address it is given, loopback or not, as
  Python's own `multiprocessing.connection.Client` does in rnstatus
  (`RNS/Reticulum.py:1397-1402`); the loopback guard that
  `attach_shared_instance` puts on a `SharedInstanceEndpoint::Tcp` unless
  `SharedInstanceOptions::allow_remote_endpoint(true)` is set has no twin
  on the RPC client. API shape, not behaviour.

## Versioning and releases

The root `VERSION` file is the workspace number: the upstream baseline that
`lxmf --version` prints and that HIL evidence records. The fork publishes only
`coyote-rns-transport`, so this crate's version moves independently of it and
root `VERSION` stays at the upstream baseline until the next upstream rebase.

Release notes live in this crate's `CHANGELOG.md`. The per-release ledger of
every file changed since the previous release, with the commit that changed
it, is `docs/fork/PATCHSET.md`. A release is published by pushing the tag
`coyote-rns-transport-v<version>`: `tools/scripts/check-publish-tag-version.sh`
checks that the tag matches the crate version, taking the tag bare or as the
full `refs/tags/coyote-rns-transport-v<version>` ref, and
`.github/workflows/publish-coyote-rns-transport.yml` runs the publish.

## Patch list

`docs/fork/PATCHSET.md` is the single per-release ledger of every file changed
since the previous release, with the commit that changed it and the upstream
site; earlier sections carry the earlier patches. What `0.19.3` carries on top
of `0.19.2`:

- Concurrent `Transport::link` calls to one destination share one out
  link (`transport/links_parts/transport_sections/link_open.rs`). Each call
  used to send its own link request, and the last link stored displaced
  the others, whose proofs then matched no out link, so they timed out at
  their establishment timeout. A call that finds a link that is not closed
  stored while it built its request now returns that link and sends
  nothing.
  `transport/tests_parts/two_transport_loopback_concurrent_link.rs` pins
  it over loopback TCP.
- The Python-in-the-loop proof: `python_rns_1_6_interop_parts/concurrent_links.rs`
  starts four `Transport::link` calls together on worker threads to a
  Python RNS 1.6.2 peer behind a pinned rnsd, which announces a link cost
  of 0 so the requests carry a plain key; all four share one link and the
  peer accepts exactly one link from Rust.
- For a consumer: pin `coyote-rns-transport = "0.19.3"`; there is nothing
  to opt into. No public item changed, and callers that open links to one
  destination at the same time no longer need to serialize those calls.

What `0.19.2` carries on top of `0.19.1`:

- The Resource receiver's retry budget: an inbound transfer resets its
  retry count whenever a new part arrives, as `Resource.receive_part`
  restores the whole budget (`RNS/Resource.py:847-852`), so only
  consecutive timeouts fail it, not every timeout over its life
  (`resource/receiver.rs`). Duplicate and out-of-window parts leave the
  count alone. `resource/tests_timeouts_cleanup.rs` pins both.
- The Python-in-the-loop proof: `python_rns_1_6_interop_parts/resource_retry_budget.rs`
  has a Python RNS 1.6.2 peer send a 64-part Resource over a link held to
  a 500-byte MTU through a pinned rnsd and ignore six of the Rust
  receiver's part requests, never two in a row, and the receiver, held to
  three retries, still completes the transfer.
- For a consumer: pin `coyote-rns-transport = "0.19.2"`; there is nothing
  to opt into. No public item changed, and a long inbound Resource over a
  slow or lossy link that kept receiving parts no longer fails on timeouts
  spread over its life.

What `0.19.1` carries on top of `0.19.0`:

- The request body as received: `InboundRequest::data_bytes()` returns the
  msgpack bytes of `unpacked_request[2]` (`RNS/Link.py:808`) exactly as
  the requester sent them, never re-encoded, for a request packet and a
  request Resource alike, and `InboundRequest::into_parts_with_bytes()` is
  the owned form with the decoded value and the outcome tracker
  (`destination/request/inbound.rs`). A non-minimal encoding, such as a
  `bin32` header on a 3-byte payload, comes back byte for byte.
  `transport/tests_parts/two_transport_loopback_requests_data_bytes.rs`
  pins both forms through the dispatch path.
- The Python-in-the-loop proof: `python_rns_1_6_interop_parts/requests.rs`
  has a Python RNS 1.6.2 peer send a request packet and a request Resource
  to a Rust handler through a pinned rnsd, and the bytes `data_bytes()`
  returns hash to the `umsgpack.packb(data)` the peer reports for each.
- For a consumer: pin `coyote-rns-transport = "0.19.1"`; there is nothing
  to opt into. `data()`, `into_data()` and `into_parts()` are unchanged,
  and a handler that needs the body's wire form reads `data_bytes()`.

What `0.19.0` carries on top of `0.18.5`:

- Python Reticulum 1.6.2 stamps: the `stamp` module (`src/stamp.rs`) ports
  the fractional cost math and a bounded, cancellable grinder, and
  `StampPolicy` (`stamp_parts/policy.rs`), set with
  `TransportConfig::set_stamp_policy`, decides whether announces, path
  requests and link requests are stamped and whether received ones must
  carry a stamp, with the RNS 1.6.2 defaults (`RNS/Transport.py:192-206`).
  A transport grinds its own announce stamps in the background, persists
  them under `TransportConfig::set_storage_path`
  (`transport/announce_emit_parts/stamp_store.rs`), grinds the key of every
  link request it sends, and strips a valid stamp from received app data.
  `Transport::restart_link` re-requests a stamped link.
- Resource transfers follow RNS 1.6.2: hashmap updates use Python's fixed
  74-hash segments whenever they fit the link MTU
  (`RNS/Resource.py:1074-1081`), an advertisement too large for the link
  goes without its hashmap, and `ResourceRequest` carries a
  `HashmapStatus` (`resource/request_wire.rs`) with the empty request form.
- rnsd RPC: the RNS 1.6.2 keys of the `path_table` and `interface_stats`
  replies are decoded, and `rate_table` reads the shared instance's
  announce rate table into `RateEntry` rows
  (`transport/shared_instance_rpc/rate_row.rs`); a request frame's
  `requested_at` is read from any msgpack number
  (`destination/request/frame.rs`).
- Interface discovery follows RNS 1.6.2: fractional stamp values and the
  announced costs on the wire, `Transport::start_interface_discovery` runs
  the receive worker (`discovery/worker.rs`), and auto-connect of
  discovered transport nodes is opt-in through
  `DiscoveryClientOptions::with_autoconnect_discovered_interfaces`.
- The Python-in-the-loop proofs: the live interop binary
  `python_rns_1_6_interop.rs` runs announces, links both ways, resources
  both ways and the rate table against a pinned Python 1.6.2 rnsd, and the
  stamp fixtures are written by
  `tools/scripts/generate_rns_1_6_2_stamp_vectors.py` from the pinned
  checkout; the divergence register names the RNS 1.6.2 reference commit
  its newer cites resolve at.
- For a consumer: pin `coyote-rns-transport = "0.19.0"` and read
  `### Breaking` in `CHANGELOG.md` before upgrading. Stamps are emitted and
  enforced by default: `StampPolicy::default()` is
  `StampPolicy::python_1_6_2()` outside test harnesses, so the first
  announce of a destination waits for its grind and unstamped peers are
  dropped. To keep accepting unstamped traffic while still stamping, set
  `StampPolicy::python_1_6_2().enforce(false)`; to neither stamp nor
  enforce, set `StampPolicy::disabled()`. Upgrade resource receivers before
  senders: a 0.19.0 sender on a link below a 500-byte MTU fails into a
  0.18.5 receiver, which cannot ask for a hashmap left out of the
  advertisement.

What `0.18.5` carries on top of `0.18.4`:

- The rnsd path calls: `path_table`, `next_hop_interface_name`,
  `drop_path`, `drop_all_via` and `first_hop_timeout` on
  `transport::shared_instance_rpc`, each one fresh connection, the mutual
  handshake, one request and one reply under the caller's timeout, with
  the same `RpcEndpoint`, `RpcKey`, `RpcError` and `io_kind()` contract as
  `interface_stats`; the requests are the ones `rpc_loop` reads
  (`RNS/Reticulum.py:1274-1334`: `{"get": "path_table", "max_hops": mh}`,
  `{"get": "next_hop_if_name", "destination_hash": d}`,
  `{"get": "first_hop_timeout", "destination_hash": d}`,
  `{"drop": "path", "destination_hash": d}` and
  `{"drop": "all_via", "destination_hash": t}`). The `#[non_exhaustive]`
  `PathRow` carries the six fields `get_path_table` builds (`hash` and
  `via` as `AddressHash`, `timestamp` and `expires` as `f64`, `hops` as
  `u8`, `interface` as the `str(interface)` form) and `raw`, the whole
  entry as received; hashes travel as msgpack bin, since
  `Transport.path_table` is keyed by `bytes` (`RNS/Transport.py:2459`,
  `RNS/vendor/umsgpack.py:505-506`) and a str would miss the entry; a
  row's `interface` equals the `interface_stats` entry's `name` for the
  same interface, byte for byte (`RNS/Reticulum.py:1527`, `:1645`), so a
  row is matched to its interface's `online` by `name`.
  `drop_path_settled` is `drop_path`, then `next_hop_interface_name`
  polled every 50 ms until it reads `None`, every dial under the one
  timeout: `expire_path` only zeroes the entry's timestamp
  (`RNS/Transport.py:3219-3226`) and the cull that pops it runs on the
  next `Transport.jobs` tick (`:855`, `:1088-1090`), one tick of 250 ms at
  most, observed gone at about 160 to 220 ms against rnsd 1.5.2; a caller
  sends one `request_path` after it returns `Ok(true)`, since a request
  right after a bare `drop_path` is answered from the stale entry.
  `RpcError::is_transient() -> bool` is the retry rule as one predicate:
  `Timeout`, or `Io` or `Connect` of kind `ConnectionReset`,
  `ConnectionAborted`, `BrokenPipe` or `UnexpectedEof`;
  `Connect(ConnectionRefused)` is not. The library still never retries.
- The path interface: `Transport::path_interface(&AddressHash) ->
  Option<PathIface>` is the in-process read of the interface one path
  rests on, beside `path_status`, and the `#[non_exhaustive]` `PathIface`
  it returns is read by field: `iface`, the interface the announce
  arrived on; `name`, the interface manager's display name, `None` when
  the interface has none or is no longer registered; `learned_at`, when
  the path was learned; and `hops`. `None` iff the table has no entry, the
  `path_found == false` case of `path_status`, whose shape is unchanged.
  The in-process up/down stream is the existing
  `Transport::interface_events()`; no new stream is added.
- The link establishment timeout fix: the outbound timeout
  `Transport::link` gives a new link was sized with the next hop
  interface's hardware MTU (262144 on a shared-instance client interface,
  so about 45 s for a 1-hop path at 62500 bps) where Python sizes the
  first hop with the fixed 500-byte Reticulum MTU (`RNS/Link.py:282-283`,
  `RNS/Transport.py:3194-3197`, `RNS/Reticulum.py:93`); it is now about
  12 s for that path. The first hop is still sized from the local
  next-hop interface's bitrate where a Python shared-instance client asks
  the shared instance for the figure (`RNS/Reticulum.py:1728-1732`), a
  difference of milliseconds behind a TCP next hop and of seconds behind
  a slow radio hop, recorded in the divergence register with
  `shared_instance_rpc::first_hop_timeout` as the client that reads
  rnsd's figure. Pinned by
  `transport/tests_parts/establishment_timeout_python_sizing.rs` and
  `tests/link_establishment_timeout_shared_instance_probe.rs`.
- The Python-in-the-loop proofs: the live rnsd (RNS 1.5.2) parts of the
  reticulumd `python_channel_interop` binary.
  `python_shared_instance_rpc_paths_live.rs` reads a row whose
  `interface` is identical to the `interface_stats` `name` and measures
  the cull window; `python_shared_instance_rpc_paths_recipe_probe.rs`
  sees a path request sent after `drop_path_settled` forwarded upstream;
  `python_shared_instance_rpc_roaming.rs` gives rnsd two TCP upstreams,
  keeps the stale 1-hop row over the interface that went offline, sees a
  link over it close with `LinkCloseReason::Timeout`, and
  `drop_path_settled` plus one `request_path` moves the row to the live
  3-hop route; `python_shared_instance_rpc_roaming_recipe_budget_probe.rs`
  follows the README recipe on that topology inside rnsd's own
  `first_hop_timeout` budget;
  `python_shared_instance_rpc_roaming_restart.rs` SIGTERMs rnsd, which
  persists the stale row to `storage/destination_table`
  (`RNS/Transport.py:3788-3863`), and the respawned rnsd restores it by
  interface hash (`:404-441`) while that interface is still offline;
  `graceful_stop_probe.rs` pins the SIGTERM stop without Python. Beside
  them, the CPython stdlib listener `python_stdlib_listener_rpc_probe.rs`
  answers whether `destination_hash` arrived as `bytes`, and the
  black-box `tests/shared_instance_rpc_api.rs`,
  `tests/shared_instance_rpc_paths_probe.rs`, `tests/path_interface_api.rs`,
  `tests/path_interface_usage_probe.rs` and
  `tests/path_interface_usage_probe2.rs` pin the calls, the helper, the
  predicate and the record from outside the crate.
- Test-only hygiene: the stdlib handshake, frame, msgpack and every-error
  helpers the four rpc test binaries carried as copies are shared from
  `tests/support/stdlib_rpc_handshake.rs`, `tests/support/stdlib_rpc_frame.rs`,
  `tests/support/msgpack_value.rs` and `tests/support/every_rpc_error.rs`;
  the mock rnsd peer serves a scripted sequence of connections on one
  listener (`spawn_sequence`, `finish_all`) and aborts its task when
  dropped unfinished; the live harness gains
  `SharedInstanceRpcRnsd::spawn_with_interfaces` and
  `LiveSharedInstance::with_transport(bool)`, the support files gain
  `wait_for_out_link_closed` and `terminate_child_gracefully`, and the
  private module `shared_instance_rpc/path_row.rs` is renamed from its
  `path_table` file name.
- For a consumer: pin `coyote-rns-transport = "0.18.5"`; there is nothing
  to opt into. To recover a path that rests on an interface that went
  down, call `drop_path_settled`, then send one `request_path`; never a
  path request right after a bare `drop_path`, which is answered from the
  stale entry. Classify retries with `is_transient()`. Match a row to its
  interface by `name` against `interface_stats`; in-process, read a
  path's interface with `path_interface`, and `interface_events()` is the
  up/down stream. The only observable behaviour change is the shorter
  link establishment timeout on a shared-instance client (about 12 s
  instead of about 45 s for a 1-hop path), a timing correction toward
  Python.

What `0.18.4` carries on top of `0.18.3`:

- The rpc io error: `RpcError::Io(std::io::Error)` on the
  `#[non_exhaustive]` `transport::shared_instance_rpc::RpcError` carries
  every io failure after the dial succeeded (a failed write or flush, a
  short read, EOF during the handshake or the reply); `Protocol` now means
  only wrong bytes. `RpcError::io_kind() -> Option<std::io::ErrorKind>`
  returns the kind behind `Io` and `Connect`, and the kinds worth a retry
  are `ConnectionReset`, `ConnectionAborted`, `BrokenPipe` and
  `UnexpectedEof`, beside `Timeout`: rnsd serves dials serially on
  `rpc_loop` (`RNS/Reticulum.py:1274-1334`) behind a `Listener`
  (`RNS/Reticulum.py:364`) left at the stdlib default `backlog=1`. The
  library never retries; a caller that does bounds its attempts and backs
  off briefly between them. On macOS the reset of an overflowed or
  same-tick-dropped dial can land before `connect()` returns and then
  arrives as `Connect` of kind `ConnectionReset`, which is why a caller
  matches the kind through `io_kind()` rather than the variant. `Connect`
  with `ConnectionRefused` stays outside the retry set, and the `#FAILURE#`
  write to a departed server stays `Authentication`.
- The README fork framing, docs only, no library change: the crate
  README's `## What this is` says what Coyote is, why the fork exists and
  what differs from upstream, by theme, and moves the versioning policy
  under `### How it tracks upstream`; the repository README leads with the
  fork and keeps upstream's workspace documentation under
  `## Upstream LXMF-rs`.
- The Python-in-the-loop proof: `python_shared_instance_rpc_io.rs` of the
  reticulumd `python_channel_interop` binary runs three concurrent dials
  against a live Python rnsd (RNS 1.5.2); every failure is `Timeout` or a
  retryable kind, never `Protocol`, `Authentication` or
  `ConnectionRefused`, and the hil poll `python_shared_instance_rpc.rs`
  retries through `io_kind()`. Beside them,
  `tests/shared_instance_rpc_departed_server_python_probe.rs` runs the
  `honest_rst` mode (a CPython server resetting after the request is `Io`
  of kind `ConnectionReset`, off Windows), and the black-box
  `tests/shared_instance_rpc_io_kind_probe.rs` and
  `tests/shared_instance_rpc_api.rs` pin the variants and their kinds.
- For a consumer: pin `coyote-rns-transport = "0.18.4"`; there is nothing
  to opt into. Replace any text match on `RpcError::Protocol` for a reset
  with `io_kind()` over both `Io` and `Connect` (`ConnectionReset`,
  `ConnectionAborted`, `BrokenPipe` or `UnexpectedEof`), keep a `Connect`
  arm reading `ConnectionRefused` for a listener not yet bound, and bound
  the attempts with a short backoff between them. The only observable
  change for an existing matcher is an io failure after connect surfacing
  as `Io` instead of `Protocol`.

What `0.18.3` carries on top of `0.18.2`:

- The auto peer count: `Transport::interface_peer_count(&AddressHash) ->
  Option<u64>` reads the AutoInterface discovery peer table behind an
  in-process `auto` interface, what Python reports as `len(interface.peers)`
  (`RNS/Reticulum.py:1501-1503`) and rnstatus prints
  (`RNS/Utilities/rnstatus.py:555-556`); `None` for an interface that tracks
  no peers (TCP, UDP, serial, KISS, RNode, pipe and the shared instance's)
  and for an address no record carries. Below the transport,
  `InterfaceManager::set_peer_counter` installs the counter on a host and
  the virtual children registered on it and `InterfaceManager::peer_count`
  reads it; `AutoRuntimeStatusHandle::peer_count()` and the always-present
  `"peers"` key of its JSON carry the same value, which reticulumd's
  `daemon_status_ex` copies under `_runtime.auto.carrier_runtime` and
  rnstatus-rs prints as `peers=N` on the auto line.
- The rnsd RPC client: `transport::shared_instance_rpc` (`RpcEndpoint`,
  `RpcKey`, `RpcError`, `InterfaceStats`, `InterfaceStat` and
  `interface_stats`) dials the `multiprocessing.connection` listener a
  Python shared instance serves rnstatus from (`RNS/Reticulum.py:363-367`,
  `:1274-1334`) and reads the `interface_stats` reply as typed
  per-interface rows beside the raw msgpack. The handshake is the stdlib's
  mutual HMAC exchange over its length-prefixed frames, in the modern
  `{digest}` form and the legacy raw HMAC-MD5 form of a Python 3.11 or
  older server, following the server's form; the key is `RpcKey::from_hex`
  for a configured `rpc_key` or `RpcKey::from_transport_identity_file` for
  Python's default. New dependencies `md-5` and `sha3` carry the digest
  table.
- Announce emission: `AnnounceEvent::emitted` is the emission second of an
  announce in the emitter's clock and `AnnounceEvent::random_blob` the
  10-byte blob it was decoded from, bytes 5..10 big-endian
  (`RNS/Transport.py:2217`, `:3725-3726`);
  `Transport::latest_announce_emitted(&AddressHash) -> Option<u64>` is the
  newest second among the path table's blobs for a destination, as
  `timebase_from_random_blobs` computes it (`RNS/Transport.py:3729`):
  `None` without an entry, `Some(0)` for an entry without blobs. A
  transport relay answering a path request replays its stored announce
  (`RNS/Transport.py:3459-3473`), so the event carries the original blob
  and second under `is_path_response`.
- The Python-in-the-loop proofs: `python_shared_instance_rpc.rs`,
  `python_shared_instance_rpc_probe.rs`,
  `python_stdlib_listener_rpc_probe.rs` and
  `python_shared_instance_announce_emitted.rs` of the reticulumd
  `python_channel_interop` binary run against a live Python rnsd (RNS
  1.5.2): the identity-derived key passes its listener's handshake and the
  reply carries the `AutoInterface` entry with `peers` `Some(0)`, Python's
  own `multiprocessing.connection.Client` and `Listener` agree with the
  typed client, and rnsd replays a cached announce's blob and second to a
  late-joining local client's path request. Beside them,
  `tests/shared_instance_rpc_departed_server_python_probe.rs` runs the
  client against CPython's own connection module.
- Test-only hygiene: the hil core case `auto-peer-count-timeout` runs the
  ignored slow test that waits out the 22 s peering timeout, the
  `hil_core_case_names_probe.rs` contract pins the case names, the
  departed-server mocks pin the `Authentication` reading of a server that
  hangs up, and further probes were adopted, the last being
  `announce_emitted_probe.rs`.
- For a consumer: pin `coyote-rns-transport = "0.18.3"`; there is nothing to
  opt into. Read `Transport::interface_peer_count` for an in-process auto
  interface; for the rnsd path call
  `transport::shared_instance_rpc::interface_stats` with
  `RpcEndpoint::for_instance("default")` on a Linux or Android shared
  instance of unix type and
  `RpcEndpoint::Tcp(127.0.0.1:<instance_control_port>)` (37429 by default)
  elsewhere, with `RpcKey::from_transport_identity_file` on
  `<configdir>/storage/transport_identity`, and read `peers` off the entries
  whose `kind == "AutoInterface"`. Compare a timestamp an announce
  carries in its app data, such as a farewell's sent time, against
  `AnnounceEvent::emitted`, never against the arrival time: a relayed path
  response arrives now but was emitted then.

What `0.18.2` carries on top of `0.18.1`:

- The tunnel opt-in: `SharedInstanceOptions::with_tunnel_synthesis` is a
  `#[must_use]` builder, off by default; with it set
  `Transport::attach_shared_instance` synthesizes a tunnel on the client
  interface at attach and the reconnect consumer re-synthesizes it on every
  reconnect. The default is Python's: `RNS/Interfaces/LocalInterface.py` has
  no tunnel code, and `wants_tunnel` is set only on the network-facing
  clients. The tunnel id is the hash of the transport public key and the
  interface hash, which this crate derives from a per-process counter per
  `InterfaceManager`, so two transports on one identity attaching at the same
  ordinal produced one tunnel id, and the shared instance's reappeared-tunnel
  branch (`RNS/Transport.py:2829`) re-pointed every path under it at the
  newest connection. Opt in only when a single transport holds the identity
  and wants its paths restored on a reconnect.
  `Transport::synthesize_tunnel_on_interface` stays public.
- One link request: a pending outbound link sends its link request once and
  is closed with `LinkCloseReason::Timeout` at its establishment timeout; the
  maintenance job no longer repeats a byte-identical request every 6 s
  (the private `INTERVAL_OUTPUT_LINK_REPEAT` is gone), matching
  `RNS/Link.py:313-320` and `:722-729`. Every duplicate filter dropped the
  repeat anyway.
- The fail-fast wait: `delivery::await_link_activation` returns
  `io::ErrorKind::ConnectionAborted` with `link closed before activation:
  <reason>` as soon as the link reads `LinkStatus::Closed`, within the poll
  slice; the reason is `Timeout`, `InitiatorClosed`, `DestinationClosed` or
  `unknown`, and the `Closed` event wakes the reread. `TimedOut` at the
  caller's deadline and `UnexpectedEof` on a closed event channel are
  unchanged.
- Announce admission: an interface flagged as the shared instance, the
  client's connection and the children a shared instance holds per accepted
  client alike, is never ingress-limited (`admit_announce_before_queue` in
  `transport/announce.rs`; `RNS/Interfaces/LocalInterface.py:130`), and the
  limiter follows RNS 1.5.2: the measured frequency reads 0 until more than
  `IC_DEQUE_MIN_SAMPLE` = 2 samples exist, a burst ends only after a
  sustained hold under the threshold, and `AnnounceRateLimit::default()`
  reads the 1.5.2 constants (`burst_freq_new` 3.0 Hz, `burst_freq` 10.0 Hz,
  `burst_hold` 15 s, `burst_penalty` 15 s, `held_release_interval` 5 s).
- The Python-in-the-loop proof: `python_shared_instance_two_clients.rs` of
  the reticulumd `python_channel_interop` binary runs two transports under
  one identity as local clients of a live Python rnsd (RNS 1.5.2); under the
  default a third client's link lands on the registering transport, and
  with the opt-in on both, rnsd logs `Tunnel endpoint` reappeared and
  `Restored path to` the first destination onto the second connection, and
  the link never activates there.
- Test-only hygiene: the probes share one harness under `tests/support/`
  (raw-listener readers, shared-instance waiters, the
  closed-before-activation text pin), unit pins that asserted less than
  their names said were tightened, and further probes were adopted, the
  last being `link_activation_closed_repend_then_close_probe.rs`.
- For a consumer: pin `coyote-rns-transport = "0.18.2"`; there is nothing to
  opt into: the defaults are the fix. A wait on a link that closes now fails
  fast with `ConnectionAborted` instead of running to its deadline. A
  consumer that relied on the 0.15.1 to 0.18.1 tunnel for path restore on
  reconnect opts back in with `with_tunnel_synthesis(true)`.

What `0.18.1` carries on top of `0.18.0`:

- The dial-warn cadence: the failed-connect line of `TcpClient` and
  `LocalUnixClient` warns on the first failed attempt since the last
  established stream, whenever the failure kind changes and on every 30th
  attempt (`DIAL_WARN_STRIDE` in `src/iface/dial_log.rs`), with the attempts
  between at debug; every line ends in ` (attempt N)`, and the connect info
  line gains ` after N failed attempt(s)` when N > 0.
- The connect counter: `Transport::interface_connect_count` reads how many
  streams the stream client on an interface has established since it was
  spawned, `Some(0)` before the first connect and `None` once the record is
  pruned; `InterfaceManager::connected_streams` reads the same count by
  address, `TcpRuntimeStatusHandle::connected_streams()` and the
  always-present `connected_streams` key of the TCP status JSON carry it for
  a `TcpClient`, and `rnstatus-rs` shows it as `connects=N`. Two reads taken
  either side of a `RecvError::Lagged` tell a subscriber whether a reconnect
  happened while the events were dropped.
- The give-up line: `max TCP reconnect attempts reached for <endpoint> after
  N failed attempt(s)` uses the same `attempt(s)` form as the connect info
  line; the prefix and the level are unchanged.
- The Python-in-the-loop proof: `python_shared_instance_connect_count.rs` of
  the reticulumd `python_channel_interop` binary attaches to a live Python
  rnsd as the shared instance and reads `Some(1)` after `Connected`, exactly
  one warn over its first three or more redials while rnsd is down, and
  `Some(2)` once rnsd is respawned on the same port.
- Test-only hygiene: the helpers the dial-log and connect-count test binaries
  each carried a copy of live once under `tests/support/`; the rns-tools
  `--help` pins clear `CLICOLOR_FORCE` and set `NO_COLOR`; the lxmd smoke
  script `tools/scripts/python-lxmd-rust-lxmd-smoke.sh` picks free loopback
  ports by binding `127.0.0.1:0` instead of deriving them from the shell
  pid.

What `0.18.0` carries on top of `0.17.0`:

- The owned request split: `InboundRequest::into_parts` hands a handler the
  request data by value together with a `ResponseOutcomeTracker` over the
  same outcome slot `track_outcome` fills; `ResponseOutcomeTracker::outcome`
  arms it under the same rule, inside the handler, and a tracker dropped
  unarmed leaves the slot as it was.
- The responder cap: `SingleInputDestination::set_max_response_size`,
  `clear_max_response_size` and `max_response_size` bound what the dispatcher
  sends for the destination's handlers, a packet response measured as its
  `[request_id, body]` frame and a Resource response at its advertised size,
  the size the requester's `with_max_response_size` reads too. A response
  over the cap is not sent, the dispatcher warns once, and a tracked outcome
  resolves `ResponseOutcome::TooLarge { len, max }`.
- The dial failures: `TcpClient::with_dial_failure_events` and
  `LocalUnixClient::with_dial_failure_events` report one `DialFailure` per
  failed attempt, its `DialFailureKind` one of `Timeout`, `Refused`,
  `NotFound` or `Io(kind)`; the attach's state stream reads them as
  `SharedInstanceEvent::DialFailed { reason }` after each `Connecting`, and
  `SharedInstanceOptions::with_first_connect_timeout` makes
  `attach_shared_instance` wait that long for the first connect, detaching
  again with `RnsError::SharedInstanceConnectTimeout` when none lands.
- The disconnect reasons: `TcpClient::with_disconnect_reason_events` and
  `LocalUnixClient::with_disconnect_reason_events` report a `DisconnectReason`
  (`PeerClosed`, `Reset`, `Timeout` or `Io(kind)`) with the interface address
  each time an established stream ends for a reason the client did not
  cause, and an attach that opts in with
  `SharedInstanceOptions::with_disconnect_reasons` reads
  `DisconnectedWithReason { reason }` in place of `Disconnected`; without the
  opt-in the stream is unchanged.
- The interface event stream: `Transport::interface_events` returns a
  `broadcast::Receiver<InterfaceEvent>` carrying every stream client's
  `Connecting`, `Connected`, `Disconnected { reason }` and
  `DialFailed { reason }` (`InterfaceEventKind`, `#[non_exhaustive]`), each
  tagged with its interface through `iface()`; there is no replay, a receiver
  that falls behind reads `Lagged`, and a client built from a pre-supplied
  stream publishes nothing.
- The destination resolve: `Transport::resolve_destination` is
  `destination_desc` and `await_path` in one call, taking a timeout; a known
  destination answers at once, a zero timeout is a cached lookup alone, and
  otherwise one path request goes out and the call waits until a path is
  learned or the timeout passes, returning `None` after it.
- The link proof strategy: a `Link` proves the plain Data packets it receives
  by its own `ProofStrategy` (`All` as before, `App` through the
  `ProofRequestedHandler`, `None` never), set with `Link::set_proof_strategy`
  or copied at accept from the destination's `set_link_proof_strategy`;
  `LinkPayload::packet_hash` names the packet a payload came from,
  `Link::prove_hash` proves it from the hash alone and
  `Transport::prove_link_packet` does the same by link id and hash, the
  deferred path an application takes after reading the payload. Python's
  `PacketReceipt` stays `SENT` until that proof arrives;
  `python_to_rust_link_proof_strategy.rs` shows it.
- The one break: `SharedInstanceEvent` now carries data on two variants, so
  `as isize` casts of its unit variants no longer compile; the migration is
  under `### Breaking` in `CHANGELOG.md`. The enum stays `Copy` and
  `#[non_exhaustive]`, so a match that already has its wildcard arm needs no
  change.
- The deadline fixes: `Transport::await_path` (and `resolve_destination`
  through it) and `delivery::await_link_activation` treat a timeout the
  clock cannot hold, `Duration::MAX` included, as waiting indefinitely
  instead of panicking on the deadline add;
  `tests/link_activation_deadline_api.rs` and
  `tests/link_activation_max_timeout_probe.rs` pin the pending and the
  activating link.
- The refusal cadence: a request advertisement refused for exceeding
  `max_request_size` is counted per link on
  `LinkStats.rejected_request_advertisements` and warned on the first refusal
  and every 64th after it, at debug otherwise, in place of a warn per
  refusal; the log target of that line moves to `rns_transport::resource`.
- Test-only hygiene: `free_loopback_port`, `client_transport` and the `rustc`
  compile-fail harness each live once under `tests/support/`, included by
  the test binaries that use them, and the hand-driven shared-instance
  consumer's `DriveSpec` moved into a file of its own beside the state-event
  tests; `tests/dial_failure_reason_contract_probe.rs` compiles a downstream
  consumer with `rustc` to pin the break above.

What `0.17.0` carries on top of `0.16.0`:

- The destination lookup: `Transport::destination_desc` returns
  `Option<DestinationDesc>` for an announced destination, `Some` exactly when
  `destination_identity` is. The desc's name is the announce's truncated name
  hash as `DestinationName::new_from_hash_slice` stores it, so callers
  compare names with `as_name_hash_slice()`. The entry survives `expire_path`
  and is pruned only by `deregister_destination`; a restored path table fills
  it too.
- The responder outcome: `InboundRequest::track_outcome` returns a
  `ResponseOutcomeReceiver` that resolves with a `ResponseOutcome`, one of
  `Packet`, `Resource(OutboundResult)` or `NotSent`. `NotSent` covers every
  path that drops the sender: a silent handler, a link no longer able to
  exchange data, a stop or cancel under the response, a handler that panicked
  after tracking. Opt-in; a handler that never calls it sees no change.
- The shared-instance state events:
  `SharedInstanceOptions::with_state_events(Sender<SharedInstanceEvent>)`
  delivers the `#[non_exhaustive]` `Connecting`, `Connected` and
  `Disconnected` events with a non-blocking `try_send`, a full or closed
  channel dropping the event at debug; a drop or connect already queued when
  the attach ended is still drained and served. Underneath,
  `TcpClient::with_connect_events` and `LocalUnixClient::with_connect_events`
  with their `connect_events_enabled` getters fire on every established
  stream, the first included; `tests/connect_events_api.rs` drives both
  clients that way.
- For the consumer parsing hashes: `AddressHash::new_from_hex_string` has
  decoded its input with `hex::decode` and returned `RnsError::IncorrectHash`
  on any malformed string since 0.14.1 (that release's `### Fixed` in
  `CHANGELOG.md`); nothing new was needed here.
- Test-only hygiene: the loopback connector, the interop request-handler
  record and the hand-driven shared-instance consumer each share one helper
  in place of a copy per test file, three outcome probe tests that repeated a
  sibling's pin are gone, and the test-only `get_handler` accessor lives in
  `transport/tests.rs`.

What `0.16.0` carries on top of `0.15.1`:

- The loopback-only shared-instance default: `attach_shared_instance` refuses
  a non-loopback `Tcp` endpoint with
  `RnsError::SharedInstanceEndpointNotLoopback` unless
  `SharedInstanceOptions::allow_remote_endpoint(true)` opts in, which
  replaces the 0.15.1 once-per-attach warning (the opt-in keeps the warning,
  in key=value form).
- The removals: `RejectReason::{Oversize, Unknown}` and the storage-feature
  `transport::test_bridge` module, with the migrations under `### Breaking`
  in `CHANGELOG.md`.
- The per-interface duplicate-filter gate: the filter is skipped for packets
  arriving on the shared-instance interface (everywhere when no interface is
  flagged), replacing the 0.15.1 rule that it consulted nothing while
  attached.
- The LINKCLOSE a `Handshake` teardown now sends.
- The reticulumd migration: the daemon attaches through
  `attach_shared_instance` (a loopback-first host pick in the family
  `prefer_ipv6` selects, the ignored `connect_timeout` and
  `max_reconnect_tries` keys warned about and stripped from the reference TOML).
- `clippy::await_holding_invalid_type` live at its default level across the
  workspace; the remaining production holds carry fn-level allowances whose
  comments name the guard and the await, and the classify scripts gate them.
- Release tooling: the four `tools/scripts/*.sh` release checks with their
  contract probes, the `coyote-rns-transport-v*` tag arm of the xtask
  bundle's version check, and the removal of the Codex review workflow.
- Carried hygiene: in-limit Response packets cancel the overtaken Resource
  for receipt-less records too, the packet hashlist flush writes a unique
  temp file and sweeps orphans on load, `TcpClient` connect is cancel-aware,
  inbound resource lookups are link-scoped, and the request-layer send
  wrappers refuse a non-Active link.

What `0.15.1` carries on top of `0.15.0`:

- The shared-instance client: `Transport::attach_shared_instance` and
  `detach_shared_instance`, `SharedInstanceEndpoint` and
  `SharedInstanceOptions`, `announce_destinations_to_shared_instance`, the
  path-response announce of a destination registered while attached, the
  re-announce after a reconnect, and the LINKCLOSE teardown and table flush
  when the connection drops.
- `TcpClient::with_reconnect_wait` and the matching redial wait in
  `LocalUnixClient`, both honoured by `attach_shared_instance`.
- The duplicate filter inserts nothing and consults nothing while attached,
  as Python's `add_packet_hash` guard keeps `packet_hashlist` empty in that
  mode; the `## Known divergences from Python RNS` entry on the reverse-routing
  source notes describes what the cache still records.
- A warning, once per attach, when a `Tcp` shared-instance endpoint is not
  loopback.
- The live interop test that attaches to a Python `rnsd` shared instance and
  exchanges requests both ways.
- The usage example under `## Attaching to a shared instance`, pinned
  verbatim by `tests/shared_instance_api.rs`.
- Release hygiene: ci-full runs the fork contracts and the compile-fail
  harness as PR CI does, the publish tag guard takes the full `refs/tags/`
  form, and `ResourceManager::conclude_outbound` logs a dropped outcome
  receiver instead of discarding the send.

What `0.15.0` carries on top of `0.14.1`:

- The link request layer: the `RequestFrame` and `ResponseFrame` wire frames,
  request handlers with allow policies and size caps, `Transport::request`
  with its receipts, timeouts and response-size limits, the packet and
  Resource forms of a request and a response, and the dispatch worker that
  runs the handlers.
- The link proof event `LinkEvent::PacketProven` and
  `DeliveryReceipt::link_id`.
- Outbound Resource outcomes: `send_*_with_outcome`, `OutboundOutcome` and
  `RejectReason`.
- `Transport::link` returns `Result` and fails fast with `RnsError::NoPath`
  when no next hop is known and broadcast is off.
- `AnnounceEvent::is_path_response`.
- The resource accept hook, `Transport::set_resource_accept_hook`.
- The fuzz crate for the new decoders.
- The Python-in-the-loop interop tests.
- Release hygiene: the Codex review workflow gated on the repository
  variable `CODEX_REVIEW_ENABLED` and skipped for fork-originated pull
  requests, `fork_publish_contract` and `fork_release_docs_contract` run in
  PR CI, the old-name walk skipping dot-directories, and RNS citations on
  every public request-layer and outcome item. The Codex workflow was
  removed after 0.15.1; the crate CHANGELOG records it under `### Removed`
  in 0.16.0.

The `0.14.1` patches (link-close stdout, bound-interface segment dispatch,
reject outside the link lock, sender before advertisement, hex parsers,
non-fatal announce, advert cap, additive API, lint tables) are carried
unchanged and listed in the `0.14.1` section of `docs/fork/PATCHSET.md`.

## Rebase recipe

1. Add the upstream remote once:
   `git remote add upstream https://github.com/FreeTAKTeam/LXMF-rs.git`
2. `git fetch upstream --tags`
3. Merge or rebase `main` onto the upstream release tag.
4. Re-apply every entry in the patch list and re-run
   `cargo test -p coyote-rns-transport --lib no_stdout_prints_tests`.
5. Re-apply the rename wherever upstream added new sites:
   `grep -rn reticulum-rs-transport . --exclude-dir=target --exclude-dir=.git | grep -v Cargo.lock`
   shows the candidates, and the authoritative check is
   `cargo test -p reticulumd --test fork_publish_contract`, whose
   `old_package_name_survives_only_as_prose` scan fails on every runnable form
   of the old name (`-p`, `--package`, `package =`, `name =`, dependency and
   crates.io URL spellings). Prose that explains the relationship to upstream
   and the needle literals inside the test itself are allowed; the only docs
   that may keep the old commands are the historical subtrees the test skips
   (`docs/goals/`, `docs/migrations/`, `docs/adr/`, `docs/release-notes-*`).
   `tools/scripts/old-name-tracked-scan.sh` is the tracked-files-only form of
   that scan (same needles, extension and doc-prefix filters; the test also
   scans committable untracked files and skips dot-directories other than
   `.github`).
6. Bump the version at every site: `version` in this crate's `Cargo.toml`,
   the workspace `[workspace.dependencies] rns-transport` entry,
   `crates/apps/rns-tools/Cargo.toml` and `crates/apps/reticulumd/Cargo.toml`
   (`package = "coyote-rns-transport", version = ...`), the consumer line in
   this README and in `docs/getting-started.md`, and the version pins in
   `crates/apps/reticulumd/tests/fork_publish_contract.rs`. Regenerate
   `Cargo.lock` (`cargo update -p coyote-rns-transport --offline`) and the
   fuzz crate's own `crates/libs/rns-transport/fuzz/Cargo.lock` (the same
   command with `--manifest-path crates/libs/rns-transport/fuzz/Cargo.toml`),
   and add the release headings to `CHANGELOG.md` and `docs/fork/PATCHSET.md`.
7. `cargo check --workspace && cargo test -p coyote-rns-transport && cargo test -p reticulumd --test fork_publish_contract --test fork_release_docs_contract && tools/scripts/check-boundaries.sh && tools/scripts/workspace-clippy-classify.sh && cargo publish -p coyote-rns-transport --locked --dry-run`
   `workspace-clippy-classify.sh` (needs `python3`) refuses any tracked
   manifest that mentions `await_holding_invalid_type`, replays CI's clippy
   invocation and passes only when every error-level record is, on macOS
   only, the `dead_code` of the interop test target whose linux-only cases
   are cfg'd out there.
   `tools/scripts/semver-major-findings-check.sh` records the
   `cargo-semver-checks` verdict: `... <previous-tag> 0` for a patch bump,
   `... <previous-tag> <expected-major-count> [lint ...]` for a minor bump.
8. Commit; cite the bump commit's hash in a ledger-only follow-up commit and
   run `tools/scripts/patchset-ledger-check.sh <previous-tag> <version> <previous-version>`
   (usage `<base-sha> <label> [<previous-version> [<head>]]`), which checks
   that the section's file table equals `git diff --name-only` from that tag
   (deletions and `plans/` excluded) and that every non-ledger commit in the
   range is cited in the section; PR CI runs the zero-argument form. Then
   either tag `coyote-rns-transport-vX.Y.Z` and push the tag, or
   run the `publish-coyote-rns-transport` workflow by hand from the Actions
   tab, setting the `ref` input to the tag; the dropdown choice alone does not
   select what is published. The repository secret `CARGO_REGISTRY_TOKEN`
   must exist for the publish step. A manual run from a ref that is not a
   release tag skips the tag-matches-version check and publishes whatever
   version that ref carries; publish from the tag when you can. The workflow
   runs without a GitHub deployment environment; if you want required
   reviewers or tag-only deployment branches, create an environment named
   `crates-io` in the repository settings and add `environment: crates-io`
   to the `publish` job.

## Licence

Same as upstream: `EPL-2.0 OR GPL-2.0-or-later`.
