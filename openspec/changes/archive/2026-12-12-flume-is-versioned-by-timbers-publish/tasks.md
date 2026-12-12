# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each test is named as the task gives it. A
test that runs git does so in a repository made in a temporary folder,
with no configuration of the host's git. `flume:test-files` runs `cargo
test -p flume` in `target/test-files` with what follows `--`. Each
comment says its point or names the claims it rests on, by the names
design.md gives (`a-code-comment-says-its-point-or-names-a-claim`).
`flume::VERSION` stays until task 2.7 takes it out, so the crate builds
after each task.

## 1. flume names its revision and its build

- [x] 1.1 `crates/flume/build.rs` and `crates/flume/build/revision.rs`
  are timber's, renamed for flume (design decision 1): the build gives
  the crate `FLUME_REVISION`, the variable of that name where it is not
  empty, else the checkout's HEAD, else `unknown`, and `FLUME_BUILD`,
  `<rustc -V> for <TARGET>`, and reruns on the variable and on HEAD's and
  the branch's files. `crates/flume/src/version.rs`, declared in
  `lib.rs`, gives `REVISION`, `BUILD` and `LINE`, `revision <REVISION>,
  built by <BUILD>`, its doc naming
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.
  Its tests include `build/revision.rs` by `#[path]` and hold
  `a_revision_is_given_or_the_checkouts_or_unknown` and
  `a_commit_or_a_checkout_builds_the_line_again`, as the spec
  `versioning` gives them. True when
  `devenv shell -- moon run flume:test-files -- --lib version::tests`
  passes.
- [x] 1.2 flume's command line gives `version::LINE` to clap, so `flume
  --version` and `flume -V` print `flume revision <revision>, built by
  <compiler> for <target>`. `version.rs`'s test
  `the_version_line_names_the_revision_and_the_build` runs
  `commands::run` on each flag and reads the line. True when
  `devenv shell -- moon run flume:test-files -- --lib version::tests::the_version_line_names_the_revision_and_the_build`
  passes.

## 2. A running flume reads its version from its package and names it

- [x] 2.1 `version.rs` gives `own()`, the version in `flume.version`
  beside the executable resolved through every link, read once per
  process; `beside(executable, tool)`, the read for one executable and
  tool, three release numbers or none; and `word()`, the version or the
  empty string (design decision 2), each doc naming
  `a-tool-reads-its-version-from-the-package-that-installed-it`. Its
  test `a_version_is_read_beside_an_executable` gives a file of `9.8.7`,
  of `9.8`, none, and a link in another folder to an executable beside a
  file of `9.8.7`. True when
  `devenv shell -- moon run flume:test-files -- --lib version::tests::a_version_is_read_beside_an_executable`
  passes.
- [x] 2.2 `flume mcp` gives `serverInfo.version` as `version::word()`
  and takes its own version as given, none where it has none. Its check
  against the host refuses a server of no version while the host's hello
  names a release, its words calling the server a flume of no version
  and naming its revision and the host's release, and refuses nothing
  where the host names no release (design decision 3). `mcp.rs`'s tests
  `an_older_server_refuses_each_call` and
  `a_server_not_older_goes_on_to_the_tool` hold the scenarios of
  `claude-code-plugin`'s two requirements, and a new
  `a_server_of_no_version_refuses_each_call_while_the_host_names_a_release`
  holds its own. `crates/flume/tests/command_line.rs` gives the server
  and the host one version. True when
  `devenv shell -- moon run flume:test-files -- --lib commands::mcp::tests`
  passes.
- [x] 2.3 `crates/flume/tests/commands.rs`'s
  `a_flume_reads_its_version_beside_its_executable` copies the built
  binary into a temporary folder beside a `flume.version` of `9.8.7`,
  sends `initialize` to its `flume mcp` directly and through a link in
  another folder, and then from a folder with no `flume.version` and one
  of `9.8`, reading `serverInfo.version` each time, as the spec
  `versioning` gives it. The test that read `serverInfo.version` as
  `CARGO_PKG_VERSION` reads it as empty. True when
  `devenv shell -- moon run flume:test-files -- --test commands a_flume_reads_its_version_beside_its_executable`
  passes.
- [x] 2.4 One function in `version.rs` gives the hello `{"hello":
  "flume/<word>", "revision": REVISION, "build": BUILD}`, and every
  hello flume says uses it: to flume host in `served.rs`, and to sluice
  host in `profiles/merge_queue/sluice/ask.rs` and `subscription.rs`.
  flume host's answer gives `version` as `version::word()`, `revision`,
  `build`, `protocol`, `pid` and `since` (design decision 4), and
  `served.rs`'s module doc says so. `served.rs`'s tests
  `a_hello_names_the_version_the_revision_and_the_build` and
  `flume_hosts_answer_names_its_version_revision_and_build` read them,
  and its tests that read `crate::VERSION` read `version::word()`. True
  when `devenv shell -- moon run flume:test-files -- --lib served::tests`
  passes.
- [x] 2.5 Telemetry's resource is made from the version given to it:
  `service.version` only where there is one, `flume.revision` and
  `flume.build` always, and the scope's version only where there is one
  (design decision 5). `telemetry.rs`'s test
  `the_resource_names_a_version_only_where_one_is` makes it for `9.8.7`
  and for none. flume host's watch line in `resident.rs` names its
  version where it has one, and its revision. True when
  `devenv shell -- moon run flume:test-files -- --lib telemetry::tests`
  passes.
- [x] 2.6 The Claude Code profile writes the binary's revision as the
  manifest's `version` of the plugin it writes, names the plugin's
  folder `<revision>-<digest>`, and notes an agent whose started ack
  names another: "the agent runs flume's plugin of revision <a>, and this
  flume is revision <b>" (design decision 6). The started record keeps
  `plugin_version`, and `flume ack started` keeps `--plugin-version`.
  The module's docs and `print.rs`'s note say revision.
  `crates/flume/tests/profiles/agent_claude.rs`'s
  `the_plugin_an_agent_loads` reads the revision in the manifest, and its
  acks give the revision. True when
  `devenv shell -- moon run flume:test-files -- --test profiles agent_claude`
  passes.
- [x] 2.7 `flume::VERSION` is gone from `lib.rs`, and no code or test of
  the workspace names it or `CARGO_PKG_VERSION` for flume's version.
  `release.rs`'s doc calls `0.0.0` the version an older build of a
  tool's main names. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run flume:lint`
  passes.

## 3. The boom profile reads boom's version from boom's package

- [x] 3.1 The boom profile's runner (`BoomRuns`) gives the version in
  `boom.version` beside the `boom` that a call runs, resolved on the
  call's `PATH` and through every link, through `version::beside`; its
  fakes give the one a test sets. The profile takes it where it names a
  release and asks boom no `--version`; else it reads a `boom --version`
  line `boom <x.y.z>` as before; else it refuses the origin, saying boom
  names no version and naming 0.38.0 (design decision 7). The module's
  doc names
  `a-tool-reads-its-version-from-the-package-that-installed-it`.
  `crates/flume/tests/profiles/claims_boom.rs`'s
  `the_boom_profile_reads_booms_version_from_its_package` gives the
  stand-in a revision line with a `boom.version` of `0.40.0` beside it,
  then with none, as the spec `claims-profile` gives them. True when
  `devenv shell -- moon run flume:test-files -- --test profiles claims_boom`
  passes.

## 4. The flake's package names no version

- [x] 4.1 `nix/packages/flume.nix` takes `name = "flume"`, reads
  nothing of `Cargo.toml`, gives its build `env.FLUME_REVISION`, the
  source's `rev`, else its `dirtyRev`, else `unknown`, and gives
  `passthru.withVersion` as design decision 8 gives it. Its comment and
  `flake.nix`'s say so. `nix/tests/packages.nix` holds "The package's
  version and toolchain are the tree's", reading that the package gives
  no version, "The revision each system's package hands its build", and
  "withVersion
  writes the version beside the binary", the latter with a `tryEval`
  refusal of `0.88`, as the spec `flake` gives them. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run nix:test`
  passes.

## 5. The tree carries no version

- [x] 5.1 `Cargo.toml`'s `[workspace.package]` holds `edition` and
  `license` and no `version`, and no crate under `crates/` holds
  `version.workspace = true`. Its comment says that no file of the tree
  carries flume's version, naming
  `no-file-of-a-tree-carries-a-version`. `Cargo.lock` keeps cargo's
  `0.0.0` for each crate (design decision 10). True when
  `devenv shell -- cargo check --locked --workspace` passes and
  `git diff --exit-code Cargo.lock` shows no change.
- [x] 5.2 `plugins/validate.sh <folder>` validates a copy of the plugin,
  or of the marketplace with each plugin folder it lists, whose
  manifests and entries that name no version name `0.1.0`, by
  `plugins/claude.sh plugin validate --strict` (design decision 12).
  `plugins/claude/.claude-plugin/plugin.json` names no version, and
  `plugin-claude:validate` runs `plugins/validate.sh`, with it among its
  inputs. treefmt claims the new script. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run plugin-claude:validate`
  passes.
- [x] 5.3 `.claude-plugin/marketplace.json`'s entry names no version,
  and `check-marketplace.sh` validates the marketplace through
  `plugins/validate.sh`, which `root:marketplace` takes among its
  inputs. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run root:marketplace`
  passes.
- [x] 5.4 `plugins/herdr/herdr-plugin.toml` gives `version =
  "unversioned"` (design decision 9). `plugins/herdr/tests/manifest.sh`
  keeps `version` among the keys herdr requires and no longer compares
  it with the workspace's, and `plugin-herdr:manifest` takes no
  `/Cargo.toml` among its inputs. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run plugin-herdr:manifest`
  passes.
- [x] 5.5 `plugins/herdr/tests/run.sh` drops its case of a manifest of
  another version than the workspace's. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run plugin-herdr:test`
  passes.

## 6. flume makes no version, tag or release

- [x] 6.1 `.github/workflows/ci.yml` holds the jobs `fast`, `flake` and
  `conventional` and no `version`, `binaries` or `release` job, and no
  concurrency group `release`. Its comments say that timber's publish
  names and tags each version, and that each new tag names a commit of
  `main`'s history. `nix/tests/workflow.nix` drops the cases of the jobs
  that go and holds "The workflow's downloads from GitHub" as the spec
  `the-gate` gives it. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run nix:test`
  passes.
- [x] 6.2 `set-version.sh`, `next-version.sh` and
  `check-next-version.sh` are gone, with the task `root:next-version`.
  `cliff.toml` keeps its `[changelog]` and `[git]` tables with no
  `tag_pattern`, holds no `[bump]`, names no `output`, and its opening
  comment says that timber's publish renders flume's notes under it,
  that flume takes no release commit, and that timber's version rule
  gives the bump, naming `a-versions-notes-are-rendered-by-the-version-rules-tool`
  and `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`.
  `devenv.nix`'s comment on git-cliff names a person's preview of the
  notes. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run root:toolchain`
  passes.
- [x] 6.3 `check-versions.sh [<root>]` fails with one line for each
  finding of design decision 11, naming the file, and passes over the
  tree. `root:versions` runs it with its inputs: `Cargo.toml`, each
  crate's `Cargo.toml`, both Claude Code manifests, the herdr manifest,
  `cliff.toml`, `.github/workflows/**/*` and the script. Its comment in
  `moon.yml` names `no-file-of-a-tree-carries-a-version`, and
  `CLAUDE.md`'s row of `check-fast` says that the root checks that no
  file of the tree carries flume's version. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run root:versions`
  passes.
- [x] 6.4 `check-versions-cases.sh` plants each break of the spec
  `versioning`'s cases in a scratch copy of the files `root:versions`
  reads, runs `check-versions.sh` over it, and fails naming each case
  that passed or whose words do not name the file, as
  `check-changes-cases.sh` does. `root:versions-cases` runs it, tagged
  `check-fast`, with its inputs. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run root:versions-cases`
  passes.

## 7. The pages say what holds

- [x] 7.1 The site's `install.mdx`, `guides/claude-code.mdx`,
  `guides/places-and-herdr.mdx`, `guides/walkthrough.md`,
  `reference/commands.md` and `reference/state.md`, and `README.md`,
  say what design decision 14 gives: `flume --version` names a
  revision, an archive's installer writes `flume.version` beside the
  binary, the flake's `withVersion` gives a version, the marketplace is
  added at a release's tag, and the agents' plugin folder is
  `<revision>-<digest>`. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run site:build`
  passes.
- [x] 7.2 `reference/commands.md`'s paragraph on `flume mcp`'s release
  gate says what design decision 3 gives: a server of no version, a
  build with no `flume.version` beside it such as a build of main,
  counts older than every release and, while flume host's hello names
  one, refuses each call, calling itself a flume of no version and
  naming its revision; and every server, of a version or none, answers
  where the host's hello names no release or no flume host answers. The
  paragraph no longer says a build of main says `0.0.0` or is never
  refused for its release. True when
  `sluice exec bolt/flume-is-released-by-timbers-publish -- moon run site:build`
  passes.
