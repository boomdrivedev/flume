# Verify

The change is not archived: the whole checks fail on `conformance:test`.

## The whole checks

`sluice exec bolt/a-machine-reports-its-versions`, run once on
`change/flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection`
at `a0ebe0210`, against the base at `0bcbe76`. It ran the checks that the
branch's changes affect: 31 completed (1 cached), 1 failed. `site:build`
ran again after them and passed. sluice recorded 31 results for `a0ebe02`
and exited 1.

- Failed: `conformance:test`, the test `no_tool_is_named_outside_a_profile`
  in `crates/flume-conformance/tests/no_tool.rs`
  (`code-outside-a-profile-names-no-tool`). In its own words, "a tool is
  named outside a profile", at:
  - `crates/flume/src/host/config.rs` lines 3047, 3059, 3066, 3109 and
    3113: `sluice`, in the unit tests `the_sets_versions_are_the_managed_layers`
    and `a_set_that_does_not_read_is_refused`;
  - `crates/flume/tests/socket.rs` lines 4265, 4303, 4305, 4315, 4337,
    4383, 4393, 4398, 4409, 4443, 4445, 4510, 4528, 4599, 4629 and 4707:
    `sluice`, in the tests of `v5.Versions`;
  - `crates/flume-host-socket/tests/examples.rs` lines 1203, 1245, 1251
    and 1252: `sluice`, and lines 1207 and 1208: `claude`, the tool
    `claude-code`, in `version_fives_versions_and_tools_take_their_forms`.
- Passed: every other task, among them `flume:test` (each new test of
  `tests/socket.rs`, and `built_in::the_modules_files_read_whole`, which
  is under `profiles/` and so outside the search), `host-socket:test`,
  `nix:test`, `core:test`, `seams:test`, `fakes:test`, each project's
  format and lint, `host-socket:schema-generated`, `root:fence`,
  `root:changes`, `conformance:coverage`, `conformance:calls`,
  `flume:calls` and `site:build`.
- sluice's sandbox refused the run `network-outbound` (by moon) and
  `network-outbound /private/var/run/mDNSResponder` (a name lookup, by
  git). moon said "No internet connection, skipping dependency install"
  and went on. No failed task rests on either refusal.

## OpenSpec

- `openspec instructions apply --change flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection --json`:
  `state` `all_done`, each of the 16 tasks done.
- `openspec validate flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection --strict`:
  "Change 'flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection' is valid".

## The specs against the work

Read against the branch's diff from its base. Each requirement and
scenario has the code and the test that the tasks name, and each test
passed in `flume:test`, `host-socket:test` or `nix:test`:

- `host-socket-schema`: "Version 5's versions and tools take their forms"
  by `version_fives_versions_and_tools_take_their_forms`; "Versions 5 and
  6 are the pinned copy's", modified to say that flume host sends
  `v5.Versions` where host-socket says, by the crate's doc and the
  unchanged `versions_five_and_six_are_the_pinned_copys` and the tests of
  versions 1 to 4. No file under `src/generated/` and no schema file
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
  one message of a version flume host speaks", with `v5.Versions`, by each
  of those tests holding every `v5.Versions` frame to version 5's
  `Versions.schema.json`. `connection` sends `v5.Versions` after the
  account's `v4.Capacity` at the `v4.Spoken` naming 5, and at each move of
  the channel to an id it has not sent; `HostVersions` keeps the id across
  connections and moves nothing for a reading that changes no version.
- `host-configuration`: "The managed layer's set table" by
  `the_sets_versions_are_the_managed_layers`; "A set table that does not
  read is refused" by `a_set_that_does_not_read_is_refused`; "The local
  layer sets no set table" by `the_local_layer_sets_no_set`.
- `host-module`: "settings declares the set table" by
  `nix/modules/options.nix`, `nix/tests/fails.nix` and
  `nix/tests/scripts.sh` for "A version that flume does not read", and by
  `nix/tests/every-key.nix`, `every-key.toml` and
  `the_modules_files_read_whole` for "A set rendered and read".
- The pages `reference/configuration.md` and `reference/commands.md` give
  `[set]` and `v5.Versions` as tasks 2.4 and 4.6 say.

The work meets each requirement as written, but the names it holds the
tests to break `code-outside-a-profile-names-no-tool`: the scenarios of
this change's `host-configuration`, `host-socket` and
`host-socket-schema` specs name `sluice` and `claude-code` as a set's
tools (`Sluice` and `sluice` at `latest` among the refusals), and the
tests outside a profile write those names.

## What goes back to apply

`conformance:test` fails until no source under `crates/` outside a
profile names a tool. The tests in `crates/flume/src/host/config.rs`,
`crates/flume/tests/socket.rs` and
`crates/flume-host-socket/tests/examples.rs` take tool names that name no
tool that `flume_conformance::no_tool::words` lists, and the scenarios
of this change's specs and its tasks that name `sluice` or `claude-code`
take the same names, so each test still holds its scenario as written.
