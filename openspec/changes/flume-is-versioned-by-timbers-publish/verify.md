# Verify: flume-is-versioned-by-timbers-publish

Verified on `change/flume-is-versioned-by-timbers-publish` at `2bbd1ae`,
against `bolt/flume-is-released-by-timbers-publish`.

**Outcome: archived.** The checks pass, every task is done, the change
validates, and the work meets each requirement and scenario of its
specs.

## The checks

`sluice exec bolt/flume-is-released-by-timbers-publish`, run once with no
command: **passed, 25 tasks** (24 replayed from the cache, `root:format`
run afresh), exit 0, its result recorded under `2bbd1ae`. The tasks were
the gate's for what the branch touched since `0e0e1f0`:

- format: `conformance`, `core`, `events`, `fakes`, `flume`,
  `host-socket`, `seams`, `nix`, `plugin-claude`, `root`
- lint: `conformance`, `core`, `events`, `fakes`, `flume`, `host-socket`,
  `seams`, `nix`, `plugin-herdr`
- typecheck: `nix`, `models`, `plugin-claude`
- `events:schema-generated`
- calls: `conformance:calls` (1 passed) and `flume:calls` (2 passed)

## OpenSpec

- `openspec instructions apply --change flume-is-versioned-by-timbers-publish --json`:
  state `all_done`, 22 of 22 tasks complete.
- `openspec validate flume-is-versioned-by-timbers-publish --strict`:
  "Change 'flume-is-versioned-by-timbers-publish' is valid".

## The specs against the work

| Spec | Requirement | Where the work meets it |
|---|---|---|
| versioning | No file of the tree carries flume's version | `Cargo.toml` and each crate name no version; both Claude Code manifests name none; `herdr-plugin.toml` gives `unversioned`; `check-versions.sh` (`root:versions`) reads each; `check-versions-cases.sh` (`root:versions-cases`) plants the spec's cases, each named by file |
| versioning | flume makes no version, tag or release | `ci.yml` holds `fast`, `flake` and `conventional` alone; `set-version.sh`, `next-version.sh`, `check-next-version.sh` and `root:next-version` are gone; `cliff.toml` names no `output` and holds no `[bump]`; `check-versions.sh` fails on a workflow line that tags, pushes a tag or `release`, runs `gh release` or names `set-version`, and on a `cliff.toml` output or bump |
| versioning | flume --version names its revision and its build | `build.rs` and `build/revision.rs` give `FLUME_REVISION` and `FLUME_BUILD` (`<compiler> for <target>`); clap takes `version::LINE`; `a_revision_is_given_or_the_checkouts_or_unknown`, `a_commit_or_a_checkout_builds_the_line_again`, `the_version_line_names_the_revision_and_the_build` in `version.rs` |
| versioning | A running flume reads its version from its package | `version::own` and `version::beside`, resolved through `canonicalize`, three release numbers or none; `a_flume_reads_its_version_beside_its_executable` in `tests/commands.rs`, directly, through a link, with none and with `9.8` |
| versioning | flume names its version, revision and build where it says what runs | `version::hello` for flume host's and sluice host's sockets; `a_hello_names_the_version_the_revision_and_the_build`; telemetry's resource gives `service.version` only where one is, `flume.revision` and `flume.build` always, `the_resource_names_a_version_only_where_one_is`; `serverInfo.version` from `version::word` |
| settling | flume host's answer to a hello names its version, revision and build | `served.rs`'s answer gives `version`, `revision`, `build`, `protocol`, `pid`, `since`; `flume_hosts_answer_names_its_version_revision_and_build` |
| claude-code-plugin | Installed from the repository's marketplace | the agent profile writes `REVISION` as the manifest's `version` into a folder `<revision>-<digest>`; `the_plugin_an_agent_loads` |
| claude-code-plugin | An older MCP server refuses each call | `mcp.rs`'s `older` takes `Option<&str>`, counts none older than a host's release and calls itself "a flume of no version" with its revision; `an_older_server_refuses_each_call`, `a_server_of_no_version_refuses_each_call_while_the_host_names_a_release` |
| claude-code-plugin | An MCP server not older answers as before | `older` returns none where the host's hello names no release (`release::of` gives none for empty, `0.0.0` and what is not three parts of digits), where its own is the same or newer, and where no host answers; `a_server_not_older_goes_on_to_the_tool` |
| agent-profile | Started and received from the plugin's acks | `notes` compares the started ack's `plugin_version` with `REVISION` and names both; `a_plugin_of_another_version` in `tests/profiles/hooks.rs` |
| claims-profile | The boom the profile needs | the profile reads `boom.version` beside the `boom` on the call's `PATH`, else a `boom <x.y.z>` line, else refuses saying boom names no version; `the_boom_profile_reads_booms_version_from_its_package`, `booms_package_names_its_version_before_boom_version` |
| flake | The flake gives flume's package for each system it releases | `nix/packages/flume.nix` takes `name = "flume"` and gives no `version`; `nix/tests/packages.nix` reads `!(flume ? version)` |
| flake | The package hands its build the flake's revision | `env.FLUME_REVISION = src.rev or src.dirtyRev or "unknown"`; `nix/tests/packages.nix` reads it and no `FLUME_VERSION` |
| flake | withVersion writes the version beside the binary | `passthru.withVersion`, refusing what is not three numbers; "withVersion writes the version beside the binary", `98.76.54` written and `0.88` refused by `tryEval` |
| the-gate | The tree's tools are the versions it pins | `check-toolchain.sh` checks git-cliff at `gitCliffVersion` |
| the-gate | CI tries a download GitHub turns away again | `nix/tests/workflow.nix` holds the jobs to `fast`, `flake` and `conventional`, through `try-again.sh`, and no concurrency group |
| the-gate | Releases take turns and read their version as they start (removed) | the jobs, the group, the scripts and `root:next-version` are gone |

The pages say what holds (tasks 7.1 and 7.2):
`site/src/content/docs/reference/commands.md`'s paragraph on `flume mcp`'s
release gate says that a server of no version counts older than every
release and refuses each call while the host's hello names one, calling
itself a flume of no version and naming its revision, and that every
server answers where the host's hello names no release or no host
answers. It matches `older` and `release::of`. No page says a build of
main says `0.0.0` or is never refused.

No suite ran in this stage beyond the gate's. The tests the table names
are those each task's own check ran in the apply stage; `site:build`,
which tasks 7.1 and 7.2 name, is not among the gate's tasks.
