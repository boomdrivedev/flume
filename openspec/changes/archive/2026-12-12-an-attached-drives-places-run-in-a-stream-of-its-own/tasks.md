# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The host's drives and their names

- [x] 1.1 `crates/flume-seams/src/host.rs` gains `AttachedDrive { id, name: Option<String> }`, and `Host::attached_drives` gives `Vec<AttachedDrive>` in order of the id, its documentation naming the name. `Engine::drive_named` in `crates/flume-core/src/launch.rs` and `served_drives` in `crates/flume-core/src/notes.rs` read each drive's `id`. The fake host keeps `set_attached_drives(&[..])`, each drive with no name, and gains `name_drive(id, name)`. `the_fake_host_scripts_its_attached_drives` in `crates/flume-fakes/tests/fakes.rs` holds the `seam-contracts` scenario "The fake host's drives": `drv-b` and `drv-a`, `drv-a` named `vpp`, read as `drv-a` named `vpp` and `drv-b` with no name (design 1). Check: `devenv shell -- cargo test -p flume-fakes --test fakes the_fake_host_scripts_its_attached_drives`.
- [x] 1.2 `attach::attached_drives` in `crates/flume/src/host/attach.rs` gives each drive with the name that the first account's `host.toml` to name it gives, in order of the accounts' ids; `Accounts::drives` keeps giving the ids, and the real host's `Host::attached_drives` in `crates/flume/src/host/mod.rs` gives the drives with their names. `the_attached_drives_are_each_drive_an_accounts_host_toml_names` holds the `seam-contracts` scenario "The host's attachments", `drv-a` named `vpp` in its file (design 1). Check: `devenv shell -- cargo test -p flume --lib the_attached_drives_are_each_drive_an_accounts_host_toml_names`.
- [x] 1.3 `StreamFrom::Drive` in `crates/flume-seams/src/host.rs`, documented as the place's drive's own stream, is spelled `drive` in JSON, and `streams_and_pools_as_the_configuration_names_them` in `crates/flume-seams/src/round_trip.rs` round-trips it and checks its spelling (design 3). Check: `devenv shell -- cargo test -p flume-seams --lib streams_and_pools_as_the_configuration_names_them`.

## 2. The scenarios

- [x] 2.1 The engine scenarios `a_place_of_an_attached_drive` and `the_hosts_word_over_the_drives` in `crates/flume-conformance/src/engine/streams.rs` hold the `streams` scenarios "A place of an attached drive", its JSON form, and "The host's word over the drive's". `an_undeclared_stream` attaches the host to `drv-a`, named `vpp`, and still refuses `nightly`, the scenario "An undeclared stream". Each fails before 3.2. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 2.2 The engine scenario `each_attached_drive_has_its_stream` in `crates/flume-conformance/src/engine/streams.rs` holds the `streams` scenarios "Two drives, each its stream", with an open of the session `vpp` over the fake window, and "Two drives of one name". It fails before 3.3. Check: as 2.1.
- [x] 2.3 The engine scenarios `a_drives_stream_takes_the_hosts_settings` and `a_declared_drives_stream_keeps_its_settings` in `crates/flume-conformance/src/engine/streams.rs` hold the `streams` scenarios "A drive's stream that the host does not declare" and "The host declares the drive's stream". Each fails before 3.2. Check: as 2.1.
- [x] 2.4 The engine scenario `an_attached_drives_stream_in_the_list` in `crates/flume-conformance/src/engine/list.rs` holds the `the-list` scenario "An attached drive's stream". It fails before 3.3. Check: as 2.1.
- [x] 2.5 The unit test `a_drives_stream_line` in `crates/flume/src/commands/print.rs` gives the person's form of a place's stream from its drive as `  stream vpp (from drive)`, the rest of the `streams` scenario "A place of an attached drive". Check: `devenv shell -- cargo test -p flume --lib a_drives_stream_line`.

## 3. The drive's stream in the core

- [x] 3.1 `crates/flume-core/src/drive.rs` names each attached drive's stream: its name, else its id where it has no name or another attached drive has the same name; and `Engine::drive_stream(drive)` gives the stream of one attached drive. Its unit test `a_drives_stream_is_its_name_else_its_id` names `drv-a` by `vpp`, two drives of one name each by its id, and a drive with no name by its id (design 2). Check: `devenv shell -- cargo test -p flume-core --lib a_drives_stream_is_its_name_else_its_id`.
- [x] 3.2 `Engine::stream_of` takes the place's drive, read with `drive_named` before it chooses the stream, and after the host's words gives a drive other than `local` its stream, from `StreamFrom::Drive`, else `default`; the refusal names `the place's drive names` for that source; the module documentation of `crates/flume-core/src/launch.rs` and `crates/flume-conformance/src/engine/streams.rs` gives the order with the drive's stream (design 3). Check: as 2.1, its scenarios of 2.1 and 2.3 passing.
- [x] 3.3 `Engine::host_streams()` gives `Host::streams()` and a `Stream` with no settings for each attached drive's stream that the configuration does not declare, and every reader of `self.host.streams()` in `launch.rs`, `room.rs`, `list.rs`, `open.rs`, `standing.rs` and `terminals.rs` reads `self.host_streams()` (design 2, 4). Check: as 2.1, every scenario of group 2 passing.
- [x] 3.4 Each existing scenario and test that attaches a host to a drive and launches a place of it with no stream reads the place in the drive's stream; where one reads the stream's settings, it declares the stream or its launch names `default` (design 6). Check: `devenv shell -- cargo test -p flume-conformance --test engine`, then `devenv shell -- cargo test -p flume --test socket`.

## 4. The site

- [x] 4.1 `site/src/content/docs/guides/agent-settings.md`'s table of a place's stream's sources gives the drive's stream, `drive`, after `host-kind` and before `default`; `site/src/content/docs/reference/state.md` adds `drive` to the stream's `from`; and `site/src/content/docs/reference/commands.md`'s `--stream` gives the drive's stream in the order (design 5). Check: `sluice exec <base> -- moon run site:build`.

## 5. The spec

- [x] 5.1 The `streams`, `the-list` and `seam-contracts` deltas hold what the tasks built, each scenario naming the test that holds it. Check: `sluice exec <base> -- moon run root:changes`.
