# Proposal

## Why

flume host will hold its host's one socket to a cloud, and its messages are a public schema in flume's repository that the cloud pins by revision (`each-stores-events-have-one-schema-and-one-generator`, `flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema`). The cloud leads each version, so it pins and speaks version 1 before flume host sends a message of it (`the-cloud-leads-each-stores-schema`). The cloud cannot pin a version that flume's main does not hold, so version 1 comes first, alone.

## What Changes

- A new crate, `flume-host-socket`, holds the schema of flume host's socket at `crates/flume-host-socket/schema/`, in the form of a store's schema: closed JSON Schema, one folder for each version, one file for each message with its permission at its root.
- Version 1 holds one message, `v1.Capacity`: the host's agents running, its bound and its room, and each stream's name, priority, agents running, bound and room. Its file names `fw.host.report` and gives examples.
- The crate holds the Rust that weir's generator writes from the schema, and a test holds the committed Rust to what weir writes, as `flume-events` does.
- Tests hold version 1 to what it must take and refuse, and each example to its schema and its Rust type.
- The crate is a moon project of its own, `host-socket`, with its format, lint and test.
- Nothing sends a message. flume host does not open the socket in this change.

## Capabilities

### New Capabilities

- `host-socket-schema`: the schema of flume host's socket, one folder for each version in weir's form, each message with its one permission, the Rust that weir's generator writes from it, and version 1's capacity message.

### Modified Capabilities

None.

## Impact

- New: `crates/flume-host-socket/` with its schema, its generated Rust, its tests and its `moon.yml`.
- Changed: the workspace's `members` in `Cargo.toml`, `Cargo.lock`, `.moon/workspace.yml`, `treefmt.nix`'s excludes, and the lists of crates and projects in `README.md`, `CLAUDE.md` and the site's architecture overview.
- No file of `crates/flume-events` changes.
- A cloud pins the folder `crates/flume-host-socket/schema` by a revision of flume's main.
