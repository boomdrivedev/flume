# Proposal

## Why

A person configures each drive of a host with its repositories, attaches the host once, and then makes, renames or removes drives on the cloud's page. Today `host.toml` keeps the drives of the attach until the person attaches again, and the drive in the cloud never learns the repositories that the host's configuration gives it, so a member picks them again on the page (signals/2026-12-05-boomdrive-ops-2a0759cc/01). Two accepted claims bind flume to close both gaps while the host is connected: `flume-host-keeps-each-attachments-drives-the-same-as-its-accounts@f4216c2603cd` and `a-connected-host-registers-the-repositories-its-configuration-gives-each-drive@1fb2587b3e4f`.

## What Changes

- Version 2 of flume host's socket schema, `crates/flume-host-socket/schema/v2/`, holds two messages: `v2.Drives`, the account's drives by id and name, which the cloud sends, and `v2.Repositories`, one drive's repositories as `<owner>/<name>`, which flume host sends. Version 1 stays as its tree is, `v1.Capacity` alone.
- While an account's socket is open, each `v2.Drives` that the cloud sends is written into that account's `host.toml`, where its drives differ from the file's: the drives alone change, each other key stays as written, and a `host.toml` that a person wrote stays as the person wrote it. No other file and no other account's `host.toml` is written.
- flume host's own socket takes a new ask, `{"ask":"repositories","drives":{<drive id>:[<owner>/<name>, ...]}}`, by which the runner gives the repositories of each drive it links, whole, in place of what it gave before. flume host keeps what was given in its state folder, so a restart loses none of it, and refuses whole an ask whose drive or repository does not read.
- On each connection where the cloud spoke version 2, flume host sends one `v2.Repositories` for each drive of the account's `host.toml`: the repositories the runner gave it, or none. It sends again, for each drive whose repositories differ from those it last sent on that connection, when the runner gives other repositories or `host.toml` names another drive. A drive that no `host.toml` of the account names gets nothing; a host whose runner never gave repositories sends none.
- flume host sends no message of version 2 on a connection where the cloud sent none, so a cloud that speaks only version 1 reads `v1.Capacity` alone, as today.
- A frame of the cloud's that flume host does not take, a message of a version or a name it does not speak or one its schema refuses, is left unread and said in one line, and the socket stays open.

## Capabilities

### New Capabilities

- `drive-repositories`: the repositories that the runner gives flume host for each drive, the ask that gives them, how flume host keeps them across a restart, and what it sends each attached drive of them, on each connection and at each change.

### Modified Capabilities

- `host-socket`: frames of versions 1 and 2 in place of version 1 alone; the account's drives that the cloud sends kept in its `host.toml`; a message of version 2 sent only on a connection where the cloud spoke version 2; a frame of the cloud's that flume host does not take left unread and said.
- `host-socket-schema`: version 2, which holds `Drives` and `Repositories`, each closed, with its permission, its bounds and its examples.

## Impact

- New: `crates/flume-host-socket/schema/v2/` (`Drives.schema.json`, `Repositories.schema.json`, `shared.schema.json`) and `crates/flume-host-socket/src/generated/v2.rs`, written by weir's generator; `crates/flume/src/host/repositories.rs`, the repositories flume host keeps and what each connection sends of them.
- Changed: `crates/flume-host-socket/src/lib.rs` and its tests; `crates/flume/src/host/socket.rs`, which reads the cloud's frames, writes `host.toml`'s drives and sends `v2.Repositories`; `crates/flume/src/host/mod.rs`; `crates/flume/src/served.rs`, the `repositories` ask; `crates/flume/src/resident.rs`, which hands the kept repositories to the sockets; `crates/flume/tests/socket.rs`; the section of `flume host` in `site/src/content/docs/reference/commands.md`.
- flume host's state folder gains `repositories.json`, flume host's own document.
- The socket's protocol on flume host's own socket stays 4: the ask is one more, and no answer an older client reads changes (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`).
- Other tools: the runner's change `the-runner-links-drives-and-gives-flume-their-repositories` asks the new ask; boomdrive-cloud's change `a-drive-shows-the-repositories-its-connected-hosts-report` pins version 2, marks it spoken, sends `v2.Drives` and registers what `v2.Repositories` names. flume's side works alone against either: with no runner it sends no repositories, and against a cloud that sends no `v2.Drives` it sends nothing of version 2.
- Nothing changes for a host with no `host.toml`.
