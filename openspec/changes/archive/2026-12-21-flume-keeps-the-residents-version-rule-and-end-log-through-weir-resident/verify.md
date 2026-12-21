# Verify

The change at `6c10987af`, on
`change/flume-keeps-the-residents-version-rule-and-end-log-through-weir-resident`,
against its base `bolt/flume-keeps-the-residents-version-rule` at
`563df65`.

**Outcome: the checks pass and the work holds. The change is archived.**

## The gate's checks

`sluice exec bolt/flume-keeps-the-residents-version-rule`, run once with
no command after it: 59 tasks completed (44 cached), and sluice's exit
was 0 ("passed: 58 tasks (44 replayed)", "recorded 14 results under
their keys for 6c10987"). sluice left out `site:release`, which runs
only in `forge`.

The tasks of the run:

- `flume:format`, `flume:lint`, `flume:calls` and `flume:test`. The
  change's own tests pass: `a_flume_reads_its_version_beside_its_executable`,
  `an_older_flume_starts_no_flume_host` and `flume_host_writes_why_it_ends`
  in `tests/commands.rs`; `version::tests::a_version_is_read_beside_an_executable`;
  `commands::mcp`'s `an_older_server_refuses_each_call`,
  `a_server_of_no_version_refuses_each_call_while_the_host_names_a_release`
  and `a_server_not_older_goes_on_to_the_tool`; the sluice merge-queue
  profile's `a_sluice_before_its_host_process_is_handed_no_work`,
  `a_sluice_that_takes_no_drive_is_handed_no_work`,
  `a_sluice_that_names_no_version_is_handed_no_work` and
  `a_sluice_with_its_host_process_is_handed_the_work`; the sluice
  fetcher's `a_sluice_host_before_0_129_0_is_asked_no_head`,
  `a_sluice_host_of_a_prerelease_past_0_129_0_is_asked_the_head` and
  `no_sluice_host_refuses_the_head`; the boom profile's
  `booms_package_names_its_version_before_boom_version` and
  `a_version_is_read_from_booms_line`.
- `conformance:test`, `no_tool_is_named_outside_a_profile` among it
  (`code-outside-a-profile-names-no-tool`), and `conformance:calls`,
  `conformance:coverage`, `conformance:format` and `conformance:lint`.
- `events:schema-generated` and `host-socket:schema-generated`, and
  each of their crates' format, lint and tests.
- `nix:format`, `nix:lint`, `nix:typecheck` and `nix:test` ("every case
  holds").
- `site:install` and `site:build`.
- `root:changes`, `root:changes-cases`, `root:commits`, `root:fence`,
  `root:format`, `root:hooks`, `root:layers`, `root:lint`,
  `root:lint-cases`, `root:marketplace`, `root:release`,
  `root:release-cases`, `root:specs`, `root:targets`,
  `root:targets-cases`, `root:toolchain`, `root:versions` and
  `root:versions-cases`.
- `core`, `seams` and `fakes`: format, lint and tests. `models:typecheck`.
  `plugin-claude`: format, typecheck, engine types, validate and tests.
  `plugin-herdr`: lint, manifest and tests.

`nix:build` is in no gate layer, so this run did not build
`.#flume.tests.prerelease` (the `flake` delta's "The build of the host's
system"). `nix:test` holds the delta's "The check is the package's".

## OpenSpec

- `openspec instructions apply --change flume-keeps-the-residents-version-rule-and-end-log-through-weir-resident --json`:
  `state` is `all_done`, and each of the 19 tasks is done.
- `openspec validate flume-keeps-the-residents-version-rule-and-end-log-through-weir-resident --strict`:
  "Change 'flume-keeps-the-residents-version-rule-and-end-log-through-weir-resident' is valid".

## The specs against the work

The work holds every requirement and scenario of the deltas:

| Spec | Requirement | Held by |
|---|---|---|
| versioning | A running flume reads its version from its package | `version::beside` through `Version::parse`. `a_version_is_read_beside_an_executable` and `a_flume_reads_its_version_beside_its_executable` (9.8.7, 0.45.3-pre.2, a link, no file and `9.8`) |
| versioning | An older flume starts no flume host | `resident::host` starts weir-resident's `Run::start` after `lock`. `StartError::Refused` becomes `Refused::StartsNoResident`, which binds no socket and exits 1 with no text. `an_older_flume_starts_no_flume_host`, the record that does not read among it |
| versioning | flume host raises the record of the newest version | weir-resident's `Run::start`. The same test: no record from no version, then 2.0.0-pre.1, then 2.0.0 |
| command-line | flume host writes why it ends | `Run::end` with `Why::Signal` or `Why::Error`, after its tasks stop and its socket goes, and no `stopped` line. `flume_host_writes_why_it_ends` (a SIGTERM, and a data folder that is a file) |
| command-line | flume host says how the last run ended where it wrote no line | weir-resident's start line. The same test (a SIGKILL, then a serve) |
| claude-code-plugin | An older MCP server refuses each call | `older` compares `Version::parse` in `Option`'s order. `an_older_server_refuses_each_call` and `a_server_of_no_version_refuses_each_call_while_the_host_names_a_release` (0.48.0 and 0.0.0) |
| claude-code-plugin | An MCP server not older answers as before | `older` answers none where the host's names no version or no flume host answers. `a_server_not_older_goes_on_to_the_tool`, with 0.47.0, 0.48.0-pre.2, an empty version, 0.0.0, `dev`, `0.47.0+build.1` and no flume host |
| merge-queue-profile | No work is handed to a sluice too old to merge it by itself | The least version 0.114.0 by SemVer precedence, and the four scenarios' unit tests |
| fetcher-profile | The sluice fetcher refuses a sluice host it cannot ask | 0.129.0 by SemVer precedence, and the three scenarios' unit tests |
| claims-profile | The boom the profile needs | 0.38.0 by SemVer precedence, from `boom.version` and else `boom --version`. `booms_package_names_its_version_before_boom_version` and `a_version_is_read_from_booms_line` |
| flake | withVersion writes the version beside the binary | `withVersion`'s SemVer match. `nix/tests/packages.nix`: 98.76.54, 0.45.3-pre.2 and the five refusals |
| flake | The package builds at a prerelease | `passthru.tests.prerelease` and `nix:build`'s command. `nix:test`'s case for the check. The build itself was not run, since no gate layer has `nix:build` |

`crates/flume/src/release.rs` and its `mod` line are gone, and no source
cites `crate::release`. The comments of `commands::mcp`'s tests cite the
agent program's plugin spec without a tool's word. `install.mdx`,
`commands.md`, `merge-queue.md` and `configuration.md` say what the
deltas say.
