# Proposal

## Why

On 2026-12-11 the person agreed to run the VPP drive's places on a client's machine beside their own work, on the seats of the client's pool, on one condition: VPP's work must not flood in and compete with them, and starts nothing once a seat passes 60% of its window. A stream's bound and priority cap how many of VPP's agents run and put the client's waiting work first, but they let VPP's agents use a seat's window up to the pool's threshold, which leaves the person little. The accepted decision `a-stream-may-hold-its-own-threshold-below-its-pools` lets a stream state its own threshold on its pool's accounts; flume reads no such key today.

## What Changes

- **A stream states a threshold.** `[streams.<stream>] threshold` is a whole percent from 1 to 100, none where the stream gives none. Any other value refuses the configuration naming the key. It is the managed layer's alone, as a stream's pool is: a local layer that sets it is not taken (`the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`).
- **The stream's threshold holds its own starts.** An account of the stream's pool whose reading holds it past the stream's threshold, as a reading holds an account past its pool's threshold, takes no new start of that stream's agents, under any strategy, from an intent's affinity or for a lost conversation, until that hold ends. A start of another stream on the same pool reads the account by its own threshold and the pool's.
- **The pool's threshold still holds.** Each stream's starts are held by the pool's threshold too. A stream that states a threshold at or above its pool's changes nothing of its starts. A stream that states none starts as today.
- **Nothing running is ended or moved.** Agents of the stream already running on an account that passes the stream's threshold work on. An intent's affinity moves off the account at its next start, with the window and until when, as off an account past its pool's threshold.
- **A held stage waits on the host and holds back no other stream.** A stage with no usable account for its stream waits for room, status giving as its pool's soonest time the earliest an account is neither spent nor past the pool's threshold or the stream's. A stage of another stream that could start on the same pool starts.
- **Status gives each stream's threshold and the accounts it holds.** Each stream of `status.host.streams` gains `pool`, the pool its agents take their accounts from, `threshold`, and `past`, each account of its pool past the stream's threshold with the window and until when. The person's form gives the same under the stream.
- **The host module declares the key.** `services.flume.settings.streams.<stream>.threshold` is typed from 1 to 100 and its description says its unit, range and default.

## Capabilities

### New Capabilities

### Modified Capabilities

- `account-pools`: an account past its stream's threshold takes no new start of the stream's agents, the pool's threshold still holding, and the soonest time counts the stream's threshold's end without holding back another stream's stage.
- `streams`: a stream states a threshold on its pool's accounts, from 1 to 100, in the managed layer alone, and status gives each stream's threshold and each account it holds past it.
- `host-module`: `settings` types a stream's `threshold` from 1 to 100, and its description says its unit, range and default.

## Impact

- `crates/flume-seams/src/host.rs`: `Stream` gains `threshold`.
- `crates/flume/src/host/config.rs`: the stream table reads `threshold` with the pool's reader of a percentage; `LOCAL_KEYS` is unchanged.
- `crates/flume-core/src/accounts.rs` and `crates/flume-core/src/room.rs`: the queue reads a stream's pool through the stream's threshold, for the choice of an account, a stage's want and the order stages start in.
- `crates/flume-core/src/answer.rs`, `crates/flume/src/commands/print.rs`: a stream's status gains its pool, its threshold and the accounts it holds past it.
- `crates/flume-conformance/src/engine/account_pools.rs`: the engine's scenarios over the fakes.
- `nix/modules/options.nix`, `nix/tests/every-key.nix`, `nix/tests/files/every-key.toml`, `nix/tests/options.nix`: the module's key.
- `site/src/content/docs/guides/agent-settings.md`, `site/src/content/docs/reference/configuration.md`, `site/src/content/docs/reference/state.md`: a stream's threshold.
- No profile, no seam contract and no document of the host's state changes: an account's reading and spent time are kept as today, and a stream's threshold is read from the configuration at each start.
- Setting VPP's stream on the client's machine to the threshold 60, a bound of 2 and a priority below the client's stream is that host's configuration, outside this repository.
