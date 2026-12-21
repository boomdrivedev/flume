# Proposal

## Why

A drive keeps working only while each machine's tools speak the data formats that the cloud reads, so a member needs to see which set each machine runs. The person accepted `each-machine-tells-the-cloud-its-sets-version-and-each-tools@66347c153638`: on each connection, each machine tells the cloud the Boomdrive set's version that it runs and each tool's version. A machine with no set, whose flume was installed alone, tells flume's version.

flume's main already pins version 5 of flume host's socket, `v5.Versions`, in the published schemas, and flume host sends no message of it. The cloud speaks it. This change is flume's part: flume host reads the set's version and each tool's version from its own settings, and sends them on each connection where the cloud names version 5.

## What Changes

- flume host sends `v5.Versions` of the pinned copy, under `boomdrive.host.report`. flume keeps no schema file of its own, and the Rust that weir writes for version 5 is the crate's already.
- The managed layer of the host's configuration gets `[set]`: `version`, the version of the set of tools that the host runs together with flume, and `[set.tools]`, each tool of the set by its name with its version. The set writes it through flume's own settings. A `[set]` that does not read is refused naming its key, and the local layer sets none of it.
- `services.flume.settings` declares `set`, so the set's module writes the table through flume's module, typed at evaluation.
- On a connection where the cloud named version 5 in a `v4.Spoken`, flume host sends `v5.Versions` at that `v4.Spoken`: the set's version from `[set] version`, or null with no `[set]`, and each tool that `[set.tools]` names, with `flume` at the version that the running flume reads beside its executable. So a flume installed alone tells flume's version alone. A flume with no version and no tool to name sends no `v5.Versions`.
- flume host reads the versions with the capacity at each reading. At each change of them it sends `v5.Versions` again under a new id on each connection that speaks version 5, so the cloud holds the versions that the machine runs now, even where the set's switch does not start flume host again. After a reconnect they go again whole, under the id they were last sent with where they did not change.
- On a connection where the cloud did not name version 5, flume host sends no frame of version 5, as today.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-socket-schema`: flume host sends `v5.Versions`, and version 5's versions and tools take their forms, held by a test of the pinned copy.
- `host-socket`: `v5.Versions` among the frames flume host sends; what it holds; that it goes only where the cloud spoke version 5, again once at each change of the versions, and whole after a reconnect.
- `host-configuration`: the managed layer's `[set]` table, its refusal where it does not read, and the local layer that sets none of it.
- `host-module`: `services.flume.settings` declares the `set` table.

## Impact

- Changed: `crates/flume-host-socket/src/lib.rs`'s doc and the crate's tests; `crates/flume/src/host/config.rs`, which reads `[set]`; `crates/flume-seams/src/host.rs`, whose `Host` gives the set, `crates/flume/src/host/mod.rs` and `crates/flume-fakes/src/host.rs`, which give it, and `crates/flume-core`, whose engine gives it to the socket; `crates/flume/src/host/socket.rs`, which forms and sends `v5.Versions`, and `crates/flume/src/resident.rs`, which gives it flume's own version; `crates/flume/tests/socket.rs` and `crates/flume/tests/profiles/built_in.rs`; `nix/modules/options.nix` and the flake's tests under `nix/tests/`; the pages `site/src/content/docs/reference/configuration.md` and `site/src/content/docs/reference/commands.md`.
- No schema file and no generated Rust changes: version 5 is the pinned copy's (`a-tool-builds-each-schema-only-from-its-pinned-set`).
- Other tools: the cloud speaks version 5, names 5 in `v4.Spoken` and keeps each host's last versions on its Host object (`the-host-object-keeps-each-hosts-last-versions`). The set writes `services.flume.settings.set` with its version and each tool's (`the-set-gives-flume-its-versions-in-host-set`). flume's side works alone against either: against a cloud that does not name version 5, flume host sends nothing new, and with no `[set]`, it tells flume's version alone.
- `flume status` gives each key of `[set]` with its layer, as it gives every value. flume's store is unchanged.
- Nothing changes for a host with no `host.toml`.
