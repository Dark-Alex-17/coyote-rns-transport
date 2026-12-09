# Fuzzing Campaign Runbook

This runbook defines parser/envelope fuzz coverage for SDK v2.5 and the
Reticulum transport wire decoders.

## Covered targets

- `crates/libs/rns-rpc/fuzz/fuzz_targets/rpc_frame_envelope.rs`
  - msgpack frame decode for `RpcRequest` and `RpcResponse`
  - HTTP response body extraction and JSON RPC response parsing
- `crates/libs/lxmf-sdk/fuzz/fuzz_targets/sdk_json_envelope.rs`
  - JSON envelope decode for `EventBatch`, `SdkEvent`, `SdkError`, `RuntimeSnapshot`, `DeliverySnapshot`, and `ConfigPatch`
- `crates/libs/rns-transport/fuzz/fuzz_targets/request_frame_decode.rs`
  - `RequestFrame::decode` on arbitrary bytes; an accepted frame must re-encode and decode to the same bytes
- `crates/libs/rns-transport/fuzz/fuzz_targets/response_frame_decode.rs`
  - `ResponseFrame::decode` on arbitrary bytes, with the same re-encode check
- `crates/libs/rns-transport/fuzz/fuzz_targets/resource_advertisement_decode.rs`
  - `ResourceAdvertisement::unpack` on arbitrary bytes; an accepted advertisement must survive a pack and unpack unchanged
- `crates/libs/rns-transport/fuzz/fuzz_targets/announce_stamp_ext_decode.rs`
  - `AnnounceStampExt::split_app_data` on arbitrary bytes; a decoded stamp block must carry the marker, a clear extended bit and the trailing stamp bytes, follow the app data it splits off, and hold a link cost that re-encodes to the block's cost bytes, and an 18-byte or longer input it reports unstamped must lack the marker, set the extended bit or announce a link cost above the stamp cost cap
- `crates/libs/rns-transport/fuzz/fuzz_targets/path_request_stamp_ext_decode.rs`
  - `PathRequestStampExt::split_request` on arbitrary bytes; only 32, 48 and 64-byte inputs may split, a 64-byte input must split into the 48-byte request and its trailing 16-byte block, and the block must report its 14 stamp bytes exactly when it starts with the `0xC1` marker, whatever its flags byte
- `crates/libs/rns-transport/fuzz/fuzz_targets/resource_request_decode.rs`
  - `ResourceRequest::decode` on arbitrary bytes; an accepted request, whatever its first byte, must re-encode and decode to the same request

## CI gate (fast)

```bash
cargo run -p xtask -- sdk-fuzz-check
```

The CI gate performs:
- fuzz target compile checks for all three fuzz crates
- deterministic fuzz-smoke parser runs in `reticulum-rs-rpc`, `lxmf-sdk` and `coyote-rns-transport`

## Long campaign (recommended pre-release)

Install a nightly toolchain (libFuzzer needs one) and `cargo-fuzz` once:

```bash
rustup toolchain install nightly
cargo install cargo-fuzz
```

Run a campaign with minimum runtime of 300 seconds per target. The script
runs every target with `cargo +nightly fuzz run`; set `FUZZ_TOOLCHAIN` to use
another toolchain name. It exits non-zero when any target leaves a file in
its `fuzz/artifacts/` directory.

```bash
FUZZ_MAX_TOTAL_TIME=300 ./tools/scripts/fuzz-campaign.sh
```

Policy:
- no crashes, panics, or sanitizer failures are acceptable
- any reproducer must be committed as regression test before release
