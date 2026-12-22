# Verify

The whole checks pass and the work meets each requirement and scenario
of the change's specs, so the change is archived.

## The whole checks

`sluice exec bolt/a-machine-reports-its-versions`, run once on
`change/flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection`
at `7d06dca`, against the base at `0bcbe76`. It ran the checks that the
branch's changes affect, leaving out `site:release`, which runs only in
`forge`: 32 tasks completed (17 cached), and sluice said "passed: 31
tasks (17 replayed)", recorded 14 results for `7d06dca` and exited 0.

- Passed, among them: `conformance:test`, with
  `no_tool_is_named_outside_a_profile`
  (`code-outside-a-profile-names-no-tool`); `flume:test`, with each new
  test of `tests/socket.rs`, the unit tests of `host::config` and
  `built_in::the_modules_files_read_whole`; `host-socket:test`, with
  `version_fives_versions_and_tools_take_their_forms`; `nix:test`,
  `nix:typecheck`, `core:test`, `seams:test`, `fakes:test`,
  `plugin-claude:test`; each project's format and lint;
  `host-socket:schema-generated`, `root:fence`, `root:changes`,
  `root:targets`, `conformance:coverage`, `conformance:calls`,
  `flume:calls`, `site:install` and `site:build`.
- Failed: none.
- moon said "No internet connection, skipping dependency install" once,
  and went on. No task rests on it.

## OpenSpec

- `openspec instructions apply --change flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection --json`:
  `state` `all_done`, 17 of 17 tasks done.
- `openspec validate flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection --strict`:
  "Change 'flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection' is valid".

## The specs against the work

Read against the branch's diff from its base. Each requirement and
scenario has the code and the test that the tasks name, and each test
passed in the whole checks:

- `host-socket-schema`: "Version 5's versions and tools take their
  forms" by `version_fives_versions_and_tools_take_their_forms`, with
  `timber-action` among the names that read and `Weir`, `-flume` and
  `flume host` among those that do not, `host` beside the message's
  fields and `path` beside a tool's refused. "Versions 5 and 6 are the
  pinned copy's", modified to say that flume host sends `v5.Versions`
  where host-socket says, by the crate's doc in `src/lib.rs` and the
  unchanged `versions_five_and_six_are_the_pinned_copys` and the tests
  of versions 1 to 4. No file under `src/generated/` and no schema file
  changes.
- `host-socket`: "The host's versions are the set's and each tool's,
  flume's its own" by `the_hosts_versions_are_the_sets_and_each_tools`
  and `each_account_carries_the_same_versions`; "No versions go where
  flume host has no tool to name" by
  `no_versions_go_where_flume_host_has_no_tool_to_name`; "The host's
  versions go only where the cloud spoke version 5" by
  `the_hosts_versions_go_only_where_the_cloud_spoke_version_five`; "The
  host's versions go again once on each change of them" by
  `the_hosts_versions_go_again_once_on_each_change` and
  `the_resident_reads_the_hosts_versions_at_each_change`; "After a
  reconnect the host's versions go again whole" by
  `after_a_reconnect_the_hosts_versions_go_again_whole`; "Each frame is
  one message of a version flume host speaks", with `v5.Versions`, by
  each of those tests holding every `v5.Versions` frame to version 5's
  `Versions.schema.json`. In `host/socket.rs`, `versions` forms the
  message, passing over a `flume` the set names and giving none where no
  tool is left; `HostVersions::read` moves the channel under a new UUID
  only where the args change, and keeps it across connections;
  `connection` sends `versions_due` after the account's `v4.Capacity` at
  the `v4.Spoken` naming 5, and at each move of the channel to an id it
  has not sent. `carry` reads the set in the same core call as the
  capacity (`the_core_gives_the_hosts_set`).
- `host-configuration`: "The managed layer's set table" by
  `the_sets_versions_are_the_managed_layers`; "A set table that does not
  read is refused" by `a_set_that_does_not_read_is_refused`, with `Weir`
  and `weir` at `latest` among the refusals and 63 and 64 tools other
  than `flume`; "The local layer sets no set table" by
  `the_local_layer_sets_no_set`.
- `host-module`: "settings declares the set table" by
  `nix/modules/options.nix`, `nix/tests/fails.nix` and
  `nix/tests/scripts.sh` for "A version that flume does not read", and by
  `nix/tests/every-key.nix`, `every-key.toml` and
  `the_modules_files_read_whole` for "A set rendered and read".
- The pages `reference/configuration.md` and `reference/commands.md` give
  `[set]`, its refusals and `v5.Versions` as tasks 2.4 and 4.6 say, and
  name no cloud's product and no hosting.
- Task 4.7: no test of the change under `crates/` outside a profile
  names a tool; the names the scenarios give, `weir`, `boom`, `Weir` and
  `timber-action`, are the tests'. The module's tests under `nix/` and
  `profiles/`, outside the search, keep `sluice` as host-module's
  scenarios give it.
