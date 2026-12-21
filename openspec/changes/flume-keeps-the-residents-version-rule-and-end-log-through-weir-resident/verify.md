# Verify

The change at `fb443a60d`, on
`change/flume-keeps-the-residents-version-rule-and-end-log-through-weir-resident`,
against its base `bolt/flume-keeps-the-residents-version-rule` at
`563df65`.

**Outcome: not archived.** The gate's checks fail on one check of the
change's own work. The change goes back to its apply stage.

## The gate's checks

`sluice exec bolt/flume-keeps-the-residents-version-rule`, run once with
no command after it: 58 tasks completed (19 cached), 1 failed, then 6
completed. sluice's exit was 1.

### What fails

`conformance:test`, the test `no_tool_is_named_outside_a_profile` in
`crates/flume-conformance/tests/no_tool.rs`
(`code-outside-a-profile-names-no-tool`):

```
a tool is named outside a profile (code-outside-a-profile-names-no-tool):
crates/flume/src/commands/mcp.rs:556: claude
crates/flume/src/commands/mcp.rs:618: claude
```

Both lines are comments that commit `120bb9781`
(`feat(mcp): gate each call on flume host's version by SemVer precedence`)
added in `commands::mcp`'s tests. Each names the spec
`claude-code-plugin`, and `commands/` is outside every profile:

- line 556: `// prerelease than a later one, by SemVer precedence: the claude-code-plugin`
- line 618: `// (the claude-code-plugin spec's "A newer server, a release of`

The base's `mcp.rs` names `claude-code-plugin` nowhere. The fix is the
apply stage's: name the scenarios without the tool's word, as the
module's other comments cite their claim alone.

sluice also printed that its sandbox refused outbound network to moon
(a name lookup and a connection) and to git (a name lookup). The
failure above is the test's own assertion, not a refusal.

### What passes

Every other task of the run, among them:

- `flume:format`, `flume:lint`, `flume:calls` and `flume:test`. The new
  and changed tests pass: `a_flume_reads_its_version_beside_its_executable`,
  `an_older_flume_starts_no_flume_host`, `flume_host_writes_why_it_ends`,
  and the unit tests of `version`, `commands::mcp`, the sluice
  merge-queue profile, the sluice fetcher and the boom profile.
- `events:schema-generated` and `host-socket:schema-generated` at weir
  `d9d6029e`.
- `nix:format`, `nix:lint`, `nix:typecheck` and `nix:test` ("every case
  holds").
- `site:build`, `conformance:coverage`, `conformance:calls`,
  `conformance:format` and `conformance:lint`.
- `root:changes`, `root:commits`, `root:fence`, `root:format`,
  `root:layers`, `root:lint`, `root:release`, `root:specs`,
  `root:targets`, `root:toolchain` and `root:versions`.
- every other crate's and plugin's format, lint, typecheck and tests.

`nix:build` is in no gate layer, so this run did not build
`.#flume.tests.prerelease` (the `flake` delta's "The build of the host's
system").

## OpenSpec

- `openspec instructions apply --change flume-keeps-the-residents-version-rule-and-end-log-through-weir-resident --json`:
  `state` is `all_done`, and each of the 18 tasks is done.
- `openspec validate flume-keeps-the-residents-version-rule-and-end-log-through-weir-resident --strict`:
  the change is valid.
- Each MODIFIED requirement of the deltas is in its main spec under the
  same name. No main spec has an ADDED requirement yet.

## The specs against the work

The work holds every requirement and scenario of the deltas, apart from
the failing check above:

| Spec | Requirement | Held by |
|---|---|---|
| versioning | A running flume reads its version from its package | `version::beside` through `Version::parse`. `a_version_is_read_beside_an_executable` and `a_flume_reads_its_version_beside_its_executable` (0.45.3-pre.2) |
| versioning | An older flume starts no flume host | `resident::host`'s `Run::start` after `lock`. `StartError::Refused` becomes `Refused::StartsNoResident`, which binds no socket and exits 1 with no text. `an_older_flume_starts_no_flume_host`, which includes the record that does not read |
| versioning | flume host raises the record of the newest version | weir's `Run::start`. The same test: no record from no version, then 2.0.0-pre.1, then 2.0.0 |
| command-line | flume host writes why it ends | `Run::end` with `Why::Signal(15 or 2)` or `Why::Error`, after its tasks stop and its socket goes. No `stopped` line. `flume_host_writes_why_it_ends` (SIGTERM, a data folder that is a file) |
| command-line | flume host says how the last run ended where it wrote no line | weir's start line. The same test (a SIGKILL, then a serve) |
| claude-code-plugin | An older MCP server refuses each call | `older` compares `Version::parse` in `Option`'s order. `an_older_server_refuses_each_call` and `a_server_of_no_version_refuses_each_call_while_the_host_names_a_release` (0.48.0 and 0.0.0) |
| claude-code-plugin | An MCP server not older answers as before | `a_server_not_older_goes_on_to_the_tool`, with 0.48.0-pre.2, `dev` and `0.47.0+build.1` |
| merge-queue-profile | No work is handed to a sluice too old to merge it by itself | `merges_by_itself` against `least_version()` 0.114.0, and its four scenarios' unit tests |
| fetcher-profile | The sluice fetcher refuses a sluice host it cannot ask | `answers_refresh` against 0.129.0. `a_sluice_host_before_0_129_0_is_asked_no_head` and `a_sluice_host_of_a_prerelease_past_0_129_0_is_asked_the_head` |
| claims-profile | The boom the profile needs | `too_old` and `version_of` against 0.38.0. `booms_package_names_its_version_before_boom_version` and `a_version_is_read_from_booms_line` |
| flake | withVersion writes the version beside the binary | `withVersion`'s SemVer match. `nix/tests/packages.nix`: 98.76.54, 0.45.3-pre.2 and the five refusals |
| flake | The package builds at a prerelease | `passthru.tests.prerelease` and `nix:build`'s command. `nix:test`'s "The package builds at a prerelease". The build itself was not run, because no gate layer has `nix:build` |

`crates/flume/src/release.rs` and its `mod` line are gone, and no source
cites `crate::release`. `install.mdx`, `commands.md`, `merge-queue.md`
and `configuration.md` say what the deltas say.

## What goes back to apply

`conformance:test` fails `no_tool_is_named_outside_a_profile` on
`crates/flume/src/commands/mcp.rs:556` and `:618`. These are two
comments from `120bb9781` that name the `claude-code-plugin` spec in
`commands/`, which is outside every profile
(`code-outside-a-profile-names-no-tool`).
