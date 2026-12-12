# Verify: flume-is-versioned-by-timbers-publish

Verified on `change/flume-is-versioned-by-timbers-publish` at `a966e382b`,
against `bolt/flume-is-released-by-timbers-publish`.

**Outcome: not archived.** The checks pass, every task is done, the
change validates, and the code meets each requirement and scenario of
its specs. One page that the change touches still says what the change
made false (below). The change goes back to its apply stage.

## The checks

`sluice exec bolt/flume-is-released-by-timbers-publish`, run once with no
command: **passed, 25 tasks**, exit 0, 3m 8s, its results recorded under
`a966e38`. The tasks were the gate's for what the branch touched since
`0e0e1f0`:

- format: `conformance`, `core`, `events`, `fakes`, `flume`,
  `host-socket`, `seams`, `nix`, `plugin-claude`, `root`
- lint: `conformance`, `core`, `events`, `fakes`, `flume`, `host-socket`,
  `seams`, `nix`, `plugin-herdr`
- typecheck: `nix`, `models`, `plugin-claude`
- `events:schema-generated`
- calls: `conformance:calls` (1 passed) and `flume:calls` (2 passed)

## OpenSpec

- `openspec instructions apply --change flume-is-versioned-by-timbers-publish --json`:
  state `all_done`, 21 of 21 tasks complete.
- `openspec validate flume-is-versioned-by-timbers-publish --strict`:
  "Change 'flume-is-versioned-by-timbers-publish' is valid".

## The specs against the work

| Spec | Requirement | Where the work meets it |
|---|---|---|
| versioning | No file of the tree carries flume's version | `Cargo.toml` and each crate name no version; both Claude Code manifests name none; `herdr-plugin.toml` gives `unversioned`; `check-versions.sh` reads each; `check-versions-cases.sh` plants the spec's cases, each named by file |
| versioning | flume makes no version, tag or release | `ci.yml` holds `fast`, `flake` and `conventional` alone; `set-version.sh`, `next-version.sh`, `check-next-version.sh` and `root:next-version` are gone; `cliff.toml` names no `output` and holds no `[bump]`; `check-versions.sh` fails on a workflow line that tags, pushes a tag or `release`, runs `gh release` or names `set-version`, and on a `cliff.toml` output or bump |
| versioning | flume --version names its revision and its build | `build.rs` and `build/revision.rs` give `FLUME_REVISION` and `FLUME_BUILD`; clap takes `version::LINE`; `a_revision_is_given_or_the_checkouts_or_unknown`, `a_commit_or_a_checkout_builds_the_line_again`, `the_version_line_names_the_revision_and_the_build` in `version.rs` |
| versioning | A running flume reads its version from its package | `version::own` and `version::beside`, resolved through `canonicalize`, three release numbers or none; `a_version_is_read_beside_an_executable`; `a_flume_reads_its_version_beside_its_executable` in `tests/commands.rs`, directly, through a link, with none and with `9.8` |
| versioning | flume names its version, revision and build where it says what runs | `version::hello` used by `served.rs`, sluice's `ask.rs` and `subscription.rs`; `a_hello_names_the_version_the_revision_and_the_build`; telemetry's `Chosen::choose` and scope; `the_resource_names_a_version_only_where_one_is`; `serverInfo.version` from `own` |
| settling | flume host's answer to a hello names its version, revision and build | `served.rs`'s answer gives `version`, `revision`, `build`, `protocol`, `pid`, `since`; `flume_hosts_answer_names_its_version_revision_and_build` |
| claude-code-plugin | Installed from the repository's marketplace | `written` names `REVISION` in the manifest, the folder is `<revision>-<digest>`; `the_plugin_an_agent_loads`, `the_plugin_carries_flumes_revision` |
| claude-code-plugin | An older MCP server refuses each call | `mcp.rs`'s `older` takes `Option<&str>`, counts none older than a host's release and names the revision; `an_older_server_refuses_each_call`, `a_server_of_no_version_refuses_each_call_while_the_host_names_a_release` |
| claude-code-plugin | An MCP server not older answers as before | `a_server_not_older_goes_on_to_the_tool`, its cases a newer server, a host of an empty version, `0.0.0` or `dev`, a server of none with a host of none, the same release, no host |
| agent-profile | Started and received from the plugin's acks | `notes` compares the ack's `plugin_version` with `REVISION` and names both; `a_plugin_of_another_version` in `tests/profiles/hooks.rs` |
| claims-profile | The boom the profile needs | `BoomRuns::version` reads `boom.version` beside the `boom` on the call's `PATH`; `too_old` takes it and asks no `--version`, else reads `boom <x.y.z>`, else refuses saying boom names no version; `the_boom_profile_reads_booms_version_from_its_package`, `booms_package_names_its_version_before_boom_version` |
| flake | The flake gives flume's package for each system it releases | `nix/packages/flume.nix` takes `name = "flume"` and gives no `version`; `nix/tests/packages.nix` reads `!(flume ? version)` |
| flake | The package hands its build the flake's revision | `env.FLUME_REVISION = src.rev or src.dirtyRev or "unknown"`; "The revision each system's package hands its build" |
| flake | withVersion writes the version beside the binary | `passthru.withVersion`, refusing what is not three numbers; "withVersion writes the version beside the binary", with `0.88` refused by `tryEval` |
| the-gate | The tree's tools are the versions it pins | `check-toolchain.sh` checks git-cliff at `gitCliffVersion` |
| the-gate | CI tries a download GitHub turns away again | `nix/tests/workflow.nix`'s "The workflow's downloads from GitHub" holds the jobs to `fast`, `flake` and `conventional` and no concurrency group |
| the-gate | Releases take turns and read their version as they start (removed) | the jobs, the group, the scripts and `root:next-version` are gone |

No test suite beyond the gate's ran in this stage. The tests the table
names are the ones each task's own check ran in the apply stage.

## What falls short

`site/src/content/docs/reference/commands.md`, the paragraph on
`flume mcp`'s release gate, lines 1485 to 1498, still says what held
before this change:

> A server whose release is older than the host's refuses each call
> [...] A build of main says `0.0.0`, which names no release, as a
> version that is not three parts of digits names none, so such a build
> is never refused for its release.

After this change a build of main says no version (an empty
`serverInfo.version`), and a server of no version counts older than
every release: it refuses each call while flume host's hello names a
release, calling itself a flume of no version and naming its revision
(claude-code-plugin's "An older MCP server refuses each call", design
decision 3). The page must say so, as design decision 14 has the pages
say what holds now. The same page's `--version` and flume host
paragraphs were brought up to date; this one was not. No other page
names flume's `0.0.0` or the old gate.
