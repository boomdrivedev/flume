# Proposal

## Why

The person decided that one yes sets up a follow of another drive's releases: the cloud keeps the follow, and the host that runs the drive's sources records new settings with a source that names the follow, from which headwater reads the packages to ask about (`a-drive-follows-releases-by-one-choice-and-one-yes@46f567924b04`, its step 3). The cloud now tells each host of the account each drive's follows that stand, with each repository each follow reads and its packages, as `v7.DriveFollows` on flume host's socket. flume host leaves that frame unread, so no drive's settings name a follow, and headwater has no follow to read. This change is flume's part: flume host records each standing follow as a source of the drive's settings, and takes the source away when the follow ends.

## What Changes

- flume host's socket is built from the published schema set that flume pins, `sockets/flume-host/` of `boomdrivedev/schemas` at the commit that production speaks, which marks versions 1 to 7 stable (`a-tool-builds-each-schema-only-from-its-pinned-set`). The crate's own `schema/` folder goes. Versions 1 to 4 are the same bytes as before. weir's generator writes versions 5, 6 and 7 beside them, and the crate gives `flume_host_socket::v5`, `v6` and `v7`. flume host sends no frame of version 5, 6 or 7.
- flume host reads `v7.DriveFollows`: one drive's follows that stand, whole, each with its id, its channel and each repository it reads with its packages.
- The managed layer of the host's configuration gets two keys of `[host]`: the profile of the host's inbox, and the drives whose sources the host runs. Both are the managed layer's alone. The person settles each key's name and value on the draft of the configuration page (`a-settings-names-are-settled-on-its-draft-documentation`).
- A new seam, the host's inbox, keeps a drive's follows as the drive's sources. Its profile `millpond` reads the drive's settings with `millpond settings`, and records new settings with `millpond settings --set` only where they differ: the settings as they were, with one source of their own for the drive's follows that names each follow, each repository that the follow reads and its packages. Settings that already name each follow as it stands record nothing. A follow that ends leaves the source, and the source goes whole when the drive follows none.
- For each drive that the account's `host.toml` names and the host's configuration says it runs the sources of, flume host hands each `v7.DriveFollows` to the inbox, on a task of its own, so the socket never waits on it. It records the newest set of each drive, one recording at a time, tries a failed recording again on a bounded backoff, and says one line for each recording and each failure.
- `services.flume.settings` declares the two keys, and the configuration and command pages say what each does and what flume host does with `v7.DriveFollows`.

## Capabilities

### New Capabilities

- `standing-follows`: how flume host turns the follows that the cloud tells it of into the sources of each drive whose sources the host runs: which drives, which host, when it records, the newest set, the retry and the lines.
- `inbox-profile`: the inbox seam's `millpond` profile: how it reads a drive's settings and this host's name, the source it writes for the drive's follows, when it records nothing, and how it records and refuses.

### Modified Capabilities

- `host-socket-schema`: the socket's schema is the pinned published copy, with no schema folder of flume's own; versions 5, 6 and 7 as the copy holds them, version 7's follows among them; the socket's versions and names.
- `host-socket`: `v7.DriveFollows` among the cloud's frames that flume host takes.
- `host-configuration`: `[host]`'s inbox profile and the drives whose sources the host runs, the managed layer's alone, each refused where it does not read.
- `host-module`: `services.flume.settings` declares the two keys.
- `seam-contracts`: the inbox seam, its one operation and its types, among the seams.
- `seam-fakes`: the fake inbox keeps each drive's follows in memory and logs each ask.

## Impact

- Pinned: `devenv.yaml` gains the input `schemas`, `github:boomdrivedev/schemas` at `ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736`, and `devenv.nix` gives its folder as `FLUME_PUBLISHED_SCHEMAS`.
- `crates/flume-host-socket/`: `schema/` removed; `src/generated/` gains `v5.rs`, `v6.rs` and `v7.rs` and a new `mod.rs`; `src/lib.rs`, `examples/`, the tests and `moon.yml`, which gains `schema-generated` in the gate.
- New: `crates/flume-seams/src/inbox.rs`, `crates/flume-fakes/src/inbox.rs`, `crates/flume-conformance/src/seams/inbox.rs`, `crates/flume/src/profiles/inbox/millpond/`, `crates/flume/src/host/follows.rs`, and `crates/flume/tests/profiles/inbox_millpond.rs` with its stand-in millpond.
- Changed: `crates/flume/src/host/socket.rs`, `host/mod.rs`, `host/config.rs`, `crates/flume/src/profiles.rs`, `crates/flume/Cargo.toml`, which takes `toml_edit`; `crates/flume/tests/socket.rs`; `nix/modules/options.nix` and the flake's tests; `site/src/content/docs/reference/configuration.md` and `commands.md`.
- Other tools: the cloud sends `v7.DriveFollows` today, and a flume host before this change leaves it unread. headwater declares the adapter of the follows' source and reads it, in its own change, which the decision that this change proposes binds. Until headwater declares it, millpond's status names the source as one that no declaration of the host declares, and the drive's other sources run as before. millpond is unchanged: flume records the settings with its own command.
- flume's store and `flume-events` are unchanged. A host whose configuration names no inbox, or no drive whose sources it runs, records nothing.
