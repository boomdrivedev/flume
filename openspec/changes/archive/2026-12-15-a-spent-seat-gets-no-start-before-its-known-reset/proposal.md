# Proposal

## Why

On 2026-12-15 flume 0.55.0 on deneb gave the account cswanberg one start about every hour: status gave it `spent until 1797742800, its one start due at 1797366470` with `seven_day 100% (resets 1797742800)`, a reset days away that the host's own usage reader also read. Each start stopped at the usage limit and its place lost it. The one start an hour on was flume's one way to see a reset by hand, since flume read no file the host writes. The decision `a-held-seat-takes-no-start-before-the-reset-its-reading-names@981bd0d8b77f`, proposed in Boom with new versions of the claims it changes, gives that to the host's reading instead.

## What Changes

- **No start before a known reset.** A reading past its threshold holds its account until the reset its window names, however old the reading; a spent mark holds its account until the reset its record names. The one start an hour on goes, with `TRIED_AFTER`, the hold's due time and the one start out.
- **A spent mark with no reset read keeps its hour.** It holds its account for an hour from the mark, as today; then starts take the account, and an agent that stops at the limit again spends it for the next hour.
- **The host's reading.** An account's `usage` in the host's configuration names the file of the host's own reading of it, `{read_at, windows}`. flume reads it through the host seam at each choice and in status, and takes it as the account's reading where its `read_at` is later than the reading its sessions reported. flume writes nothing of it.
- **A newer reading ends a spent pause.** A reading taken after the mark, whose windows that reset within an hour of the pause's end each read under 100%, ends the pause. The record of an agent that started after that reading and reached the limit again marks the account spent again, `again` in its document, and no reading ends that pause.
- **Status** gives where a reading came from, `host`, and why the host's reading was not read, `usage_unread`; `spent_due`, `tried_at` and `past.due` go. The person's form keeps the time each account is held until.

## Capabilities

### New Capabilities

### Modified Capabilities

- `account-pools`: no start before a known reset; the hour of a spent mark with no reset read; the host's reading; a newer reading ending a spent pause; status without the one start.
- `place-status`: the host's pools give no one start, and give a reading's source and why the host's reading was not read.
- `store-profile`: an account's `usage` is read, kept as written.
- `host-module`: the module declares an account's `usage`.
- `seam-fakes`: the fake host scripts the host's reading by its path.

## Impact

- `crates/flume-seams`: `Account::usage`, `HostUsage`, `Host::usage`, `AccountSpent::again`.
- `crates/flume/src/host`: `usage.rs` reads the file; `config.rs` reads `usage` and gives it as `<set>`.
- `crates/flume-fakes/src/host.rs`: `set_usage` and `usage`.
- `crates/flume-core`: `accounts.rs` (the hold, the reading, the end of a pause), `room.rs`, `spent.rs`, `answer.rs`.
- `crates/flume/src/commands/print.rs`: the pool's lines.
- `crates/flume-conformance`: the account pools, status and answer cases.
- `nix/modules/options.nix`, `nix/tests/options.nix`.
- `site/src/content/docs/guides/agent-settings.md`, `reference/configuration.md`, `reference/state.md`.
