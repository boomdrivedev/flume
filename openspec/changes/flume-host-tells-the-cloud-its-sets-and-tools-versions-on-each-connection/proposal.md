# Proposal

## Why

A drive keeps working only while each machine's tools speak the data formats that the cloud reads, so a member needs to see which set each machine runs. The person accepted `each-machine-tells-the-cloud-its-sets-version-and-each-tools@66347c153638`: on each connection, each machine tells the cloud the Boomdrive set's version that it runs and each tool's version. A machine with no set, whose flume was installed alone, tells flume's version.

Today no machine tells the cloud a version. flume host's socket carries the host's capacity, its drives' repositories and the account's waiting stages, and no version of anything. This change is flume's part: flume host reads the set's version and each tool's version from its own settings, and sends them on each connection where the cloud speaks the socket's version 5.

## What Changes

- Version 5 of flume host's socket schema, `crates/flume-host-socket/schema/v5/`, holds one message, `v5.Versions`, which flume host sends under `boomdrive.host.report`: `set`, the set's version or null, and `tools`, each tool by its name with its version. Its files are the cloud's definition of version 5, byte for byte, since the cloud defines each schema that it reads first. Versions 1 to 4 keep their trees. weir's generator writes `src/generated/v5.rs`, and the crate gives `flume_host_socket::v5`.
- The managed layer of the host's configuration gets `[set]`: `version`, the version of the set of tools that the host runs together with flume, and `[set.tools]`, each tool of the set by its name with its version. The configurer that installs the set writes it, through flume's own settings. A `[set]` that does not read is refused naming its key, and the local layer sets none of it.
- `services.flume.settings` declares `set`, so the set's module writes the table through flume's module, typed at evaluation.
- On a connection where the cloud named version 5 in a `v4.Spoken`, flume host sends `v5.Versions` at that `v4.Spoken`: the set's version from `[set] version`, or null with no `[set]`, and each tool that `[set.tools]` names, with flume and the version of its own build always among them. So a flume installed alone tells flume's version alone.
- flume host reads the versions with the capacity at each reading. At each change of them it sends `v5.Versions` again under a new id on each connection that speaks version 5, so the cloud holds the versions that the machine runs now even where the set's switch does not start flume host again. After a reconnect they go again whole, under the id they were last sent with where they did not change.
- On a connection where the cloud did not name version 5, flume host sends no frame of version 5, as today.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-socket-schema`: version 5 and its message, `v5.Versions`, with its permission, its forms, its examples and its generated Rust, and the socket's versions and names that hold it.
- `host-socket`: `v5.Versions` among the frames flume host sends; what it holds; that it goes only where the cloud spoke version 5, again once at each change of the versions, and whole after a reconnect.
- `host-configuration`: the managed layer's `[set]` table, its refusal where it does not read, and the local layer that sets none of it.
- `host-module`: `services.flume.settings` declares the `set` table.

## Impact

- New: `crates/flume-host-socket/schema/v5/` (`Versions.schema.json`, `shared.schema.json`), taken from boomdrive-cloud's main, and `crates/flume-host-socket/src/generated/v5.rs`, written by weir's generator at the workspace's revision of weir.
- Changed: `crates/flume-host-socket/src/lib.rs`, `src/generated/mod.rs` and the crate's tests; `crates/flume/src/host/config.rs`, which reads `[set]`; `crates/flume-seams/src/host.rs`, whose `Host` gives the set's versions, `crates/flume/src/host/mod.rs` and `crates/flume-fakes/src/host.rs`, which give them, and `crates/flume-core`, whose engine gives them to the socket; `crates/flume/src/host/socket.rs`, which forms and sends `v5.Versions`; `crates/flume/tests/socket.rs` and `crates/flume/tests/host.rs`; `nix/modules/options.nix` and the flake's tests under `nix/tests/`; the pages `site/src/content/docs/reference/configuration.md` and `site/src/content/docs/reference/commands.md`.
- Other tools: boomdrive-cloud defines version 5 first, speaks it, names 5 in `v4.Spoken`, and keeps each machine's versions on its Host object for Machines and the machine's own page. The set writes `services.flume.settings.set` with its version and each tool's (boomdrive's change `the-set-tells-flume-host-its-version-and-each-tools`). flume's side works alone against either: against a cloud that does not name version 5, flume host sends nothing new, and with no `[set]`, it tells flume's version alone.
- `flume status` gives each key of `[set]` with its layer, as it gives every value. flume's store is unchanged.
- Nothing changes for a host with no `host.toml`.
