# Proposal

## Why

A drive's stores reach `host.toml` only at an attach. The cloud's `v2.Drives` names no store, so a drive made or assigned after the attach stands in the file with an empty list, and none of its stores sync on the host until a person attaches again. A tool's new store, and a list that is empty already, wait on an attach the same way. The cloud's main now sends `v8.Drives` on the same socket: each drive with its stores, as the attach's answer gives them.

## What Changes

- At each `v8.Drives`, `flume host` keeps in the account's `host.toml` the drives that it names, each with the stores that it gives. So a drive made or assigned after the join, a drive assigned again, and a new tool's store each sync with no new attach, and an empty list fills at the next connection.
- A `v2.Drives` that a `v8.Drives` follows at once is one write with it, or none. No list is emptied between the two, and no drive stands in the file before its stores.
- A cloud that sends no `v8.Drives` leaves each list as the file has it, as today.
- `flume-host-socket` gives version 8, written by weir from the published schemas, whose pin moves to the commit that marks version 8 stable.
- `v8.DrivePhases`, the other message of version 8, stays unread, as any frame that flume host does not take.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-socket`: each drive's stores are taken from `v8.Drives`; a `v2.Drives` and the `v8.Drives` after it are kept as one; a person's file stays as written at `v8.Drives` too; `v8.Drives` is among the frames that flume host takes.
- `host-socket-schema`: the pinned copy and the crate hold version 8, its two messages and the forms of its drives.
- `drive-repositories`: a drive's repositories go again where `v8.Drives` makes the file name another drive.

## Impact

- Pin: `devenv.yaml` and `devenv.lock` move the input `schemas`, `github:boomdrivedev/schemas`. On 2026-12-23 its newest commit, `ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736`, holds versions 1 to 7. The cloud's deploy publishes version 8, and this change is built once it has (design.md, "Migration Plan").
- `crates/flume-host-socket/`: `src/generated/`, `src/lib.rs` and the tests.
- `crates/flume/src/host/socket.rs` and `crates/flume/tests/socket.rs`.
- `site/src/content/docs/reference/commands.md`, the part on the cloud's frames.
- Each tool of the host reads the stores from `host.toml` through weir, as it does now. None changes.
