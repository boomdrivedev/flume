# Proposal

## Why

A member picked a repository for a drive on the cloud's page, and no host cloned it. The person said so on 2026-12-07: "I had added a Fubar drive with a CodeCorral repo just for testing. It's correctly set up on the cloud but I haven't seen it in my Code boomdrive folder. There's nothing being cloned, from what I can tell", and on the card that followed: "The whole point is that adding configuration like this was supposed to sync to a local configuration that got merged with the Boomdrive config. Boomdrive already clones, sets up a bare repo, and all of that". They accepted `a-connected-host-clones-each-repository-registered-to-its-drives@95c962e424ad` for it, and `flume-hosts-socket-version-3-carries-each-drives-registered-repositories@c7ee8dab8ddf` for the message that carries the repositories (signal 2026-12-07-boomdrive-design-5583ad5d/01).

Today flume host reads only `v2.Drives` from the cloud. A drive's registered repositories reach no file on the host, so the runner, which already clones, has nothing to clone from. This change is flume's part: the schema of version 3, and the repositories kept where every tool of the host reads the drives.

## What Changes

- Version 3 of flume host's socket schema, `crates/flume-host-socket/schema/v3/`, holds one message, `v3.DriveRepositories`, which the cloud sends: one drive's id and its registered repositories whole, each `<owner>/<name>` in version 2's form, at most 512 and possibly none, under the permission `boomdrive.account.write`. Versions 1 and 2 keep their trees. weir's generator writes `src/generated/v3.rs`, and the crate gives `flume_host_socket::v3`.
- At each `v3.DriveRepositories` on an account's socket, flume host keeps the drive's repositories in that account's `host.toml`, beside its drives, under one top-level table of flume's own, `registered_repositories`, keyed by the drive's id: each name once, sorted. It writes the file only where the drive's repositories differ from the file's, keeps every other key as written, and writes no other file.
- flume host keeps registered repositories only for a drive that the file names. A `v2.Drives` that drops a drive drops its repositories in the same write. A `host.toml` that a person wrote stays as the person wrote it.
- flume host's own write of the repositories starts no socket that a refusal stopped, as its own write of the drives does not.
- A frame of the cloud's is read where it is `v2.Drives` or `v3.DriveRepositories`. Any other frame is still left unread, said in one line, and the socket stays open.
- flume host sends nothing of version 3. The frames it sends stay `v1.Capacity` and `v2.Repositories`.

## Capabilities

### New Capabilities

- `registered-repositories`: the repositories registered to each drive that the cloud sends flume host, kept in the account's `host.toml` beside its drives in a form that every tool of the host reads: when flume host writes them, what it leaves alone, and what it says.

### Modified Capabilities

- `host-socket-schema`: version 3 and its one message, `v3.DriveRepositories`, with its permission, its bounds, its examples, its generated Rust, and the socket's check and names that hold it.
- `host-socket`: the cloud's frames that flume host reads are `v2.Drives` and `v3.DriveRepositories`; a `v2.Drives` drops the registered repositories of each drive that it drops; a `host.toml` that a person wrote is left as it is at both messages; flume host's own write of either starts no refused socket again.

## Impact

- New: `crates/flume-host-socket/schema/v3/` (`DriveRepositories.schema.json`, `shared.schema.json`) and `crates/flume-host-socket/src/generated/v3.rs`, written by weir's generator at the workspace's revision of weir.
- Changed: `crates/flume-host-socket/src/lib.rs`, `src/generated/mod.rs` and the crate's tests; `crates/flume/src/host/socket.rs`, which reads `v3.DriveRepositories` and writes `host.toml`'s `registered_repositories`; `crates/flume/tests/socket.rs`; the section of `flume host` in `site/src/content/docs/reference/commands.md`.
- `host.toml` gains a top-level table of flume's, `registered_repositories`, which weir's attachment crate keeps as a tool's own key. An attach again keeps it. A reader at any pin of weir reads the file as before.
- Other tools: boomdrive-cloud's change `the-cloud-tells-each-host-its-drives-repositories` pins version 3 from flume's main once this change lands there, and sends `v3.DriveRepositories`. The runner's unit `the-runner-clones-the-repositories-its-attachments-give-each-drive` reads `registered_repositories` and clones each repository. flume's side works alone against either: against a cloud that sends no version 3, `host.toml` gains no table, and nothing else changes.
- Nothing changes for a host with no `host.toml`.
