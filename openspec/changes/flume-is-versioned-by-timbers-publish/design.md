# Design

## Context

See proposal.md for why. Today `flume::VERSION` is `CARGO_PKG_VERSION`,
the workspace's `0.0.0` on `main`. These parts read it:

- clap's `--version` (`commands/mod.rs`).
- `flume mcp`: its `serverInfo` and its check against the host's
  release (`commands/mcp.rs`, `an-older-flume-mcp-server-refuses-each-call`).
- Each hello that flume says: to flume host (`served.rs`) and to sluice
  host (`profiles/merge_queue/sluice/ask.rs`, `subscription.rs`).
- flume host's answer to a hello (`served.rs`) and its watch line
  (`resident.rs`).
- Telemetry's `service.version` and its scope's version (`telemetry.rs`).
- The plugin that the agent profile writes for its agents: its folder
  `<version>-<digest>` and its manifest, which the started ack reports
  back, so status notes a plugin of another version
  (`profiles/agent/claude/mod.rs`).

Five files carry the version (`Cargo.toml`, `Cargo.lock`, both Claude
Code manifests, the herdr manifest). `root:versions` holds them equal,
and runs `set-version.sh` on a scratch copy. CI's `version`, `binaries`
and `release` jobs reckon the next version (`next-version.sh`), write it
(`set-version.sh`), tag a commit off `main`, move the `release` branch
and publish a GitHub release. The flake's package reads its version from
`Cargo.toml`.

flume's boom profile also reads a version: boom's, from `boom
--version`, and it needs 0.38.0 or later. boom's own change of this wave
makes that line name boom's revision.

The claims this design rests on:

- The brief's five: `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`,
  `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`,
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`,
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`,
  `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`.
- `a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`:
  the design agent's ruling of 2026-12-12, which binds boom, flume,
  sluice and weir. It is proposed and waits for the person's accept.
- `an-older-flume-mcp-server-refuses-each-call@d453de6ef428`,
  `an-older-client-never-ends-a-newer-resident@354bd512a4c9`,
  `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`,
  `flume-host-serves-status-and-its-subscription-on-its-socket`.
- `timbers-binary-names-its-revision-and-its-build@0961172594e9`, the
  form of the version line.
- `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up@067bdd99921b`,
  `plugins-come-from-the-tools-flake@78305fd0bae0`.
- `code-outside-a-profile-names-no-tool@b5d4362bd9a3`,
  `flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself@17d689a3fc35`.
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`,
  `each-part-is-a-moon-project@561ca40fb85c`,
  `one-task-per-check@1c550fb50c1d`,
  `tools-at-their-pinned-versions@274efe1244ff`,
  `no-task-reads-markdown@a25dda6425d7`.
- weir's proposed
  `weir-names-no-version-in-its-tree-and-takes-no-release-commit@09658014d532`,
  whose reading of `Cargo.lock` and `cliff.toml` this design takes.

This design's decisions are proposed to Boom as
`flume-reads-its-version-beside-its-executable-and-names-none-in-its-tree@18e8c3ce0a6a`,
which waits for the person's accept.

## Goals / Non-Goals

**Goals:**

- No file of flume's tree carries a version. The binary names its
  revision and its build.
- A running flume gets its version from the package that installed it,
  in the form that sluice's change gives the family, so the set writes
  one kind of file for every tool.
- Every check of a version that flume makes keeps working once flume,
  boom and sluice name no version in their binaries.
- Nothing of flume's makes a version, a tag, a release or a release
  branch.

**Non-Goals:**

- Declaring flume to timber in `.config/timber.toml`, and main's job
  that runs `timber publish` and `timber follow`. The proposal says why.
- The Boomdrive set's use of `withVersion`, and its write of the version
  into the herdr manifest that it copies. Both are the set's change.
- The resident's hand-over by version. flume host has none yet, and
  weir-resident gives it.

## Decisions

### 1. The version line is timber's

`flume --version` prints `flume revision <revision>, built by <rustc -V>
for <target>`, the line of timber's binary
(`timbers-binary-names-its-revision-and-its-build`). flume copies
timber's `crates/timber/build.rs` and `build/revision.rs`, as sluice and
weir do:

- `crates/flume/build.rs` gives the crate `FLUME_REVISION`: the variable
  of that name where the build is given one that is not empty, else `git
  rev-parse HEAD` in the checkout, else `unknown`. It reruns when the
  variable changes, and when HEAD or the branch that HEAD names moves.
- It gives `FLUME_BUILD`, `<rustc -V> for <TARGET>`.
- A new module, `crates/flume/src/version.rs`, holds `REVISION`, `BUILD`
  and `LINE`, which replace `flume::VERSION`. Its unit tests include
  `build/revision.rs` by `#[path]`.

- Not taken: the shorter `flume 8d41b7c (rustc 1.91.0,
  aarch64-apple-darwin)` of the example in
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`.
  timber built the longer form first, and sluice and weir take it.
- Not taken: the package's version in `--version`. The rule lists "a
  binary that prints a version" as a break.

### 2. A running flume reads `flume.version` beside its executable

`version::own()` reads, once per process, the file `flume.version` in
the folder of `std::env::current_exe()`, resolved through every link
with `std::fs::canonicalize`. The file is one line of three release
numbers, and a trailing newline is allowed. Anything else, or no file,
is no version. `version::beside(executable, tool)` does the read for a
given executable and tool, so the boom profile reads boom's with it
(decision 7). `version::word()` gives the version, or the empty string
where there is none, for each place that writes a version as text.

This is sluice's form (`sluice.version` beside its executable, in
sluice's change `sluice-is-versioned-by-timbers-publish`, design
decision 2). It says that boom, flume and weir take the same form, so
the set writes one kind of file for every tool.

- Not taken: `../share/flume/version`. An archive unpacked flat into
  `~/.local/bin` has no `share/`.
- Not taken: a variable of the environment. Every agent that flume
  starts inherits it, and a flume of another build run by that agent
  would take it.
- Not taken: the store path's name. Only a nix install has one.

### 3. No version counts older than every version

Only `flume mcp` compares flume's own version with another's
(`an-older-flume-mcp-server-refuses-each-call`). Its `older` check
becomes:

- The host's names no release (empty, `0.0.0`, `dev`): no refusal,
  whatever its own names.
- The host's names a release, and its own names none: refused. The words
  call the server a flume of no version and name its revision.
- Both name releases: refused where its own is the older, as today.

This is the ruling's order: a binary whose package carries no version
counts older than every version
(`a-tool-reads-its-version-from-the-package-that-installed-it`). So a
server of a build in a place never writes a released host's state. Two
of no version are as old as each other, so a host and a server of one
place's build answer each other.

`release::of` stays the reader of a version that another tool names. Its
doc no longer calls `0.0.0` the version of a build of main: it is the
version that an older build of main names.

### 4. Each hello and flume host's answer name the version, the revision and the build

Each hello that flume says is `{"hello": "flume/<version>", "revision":
<REVISION>, "build": <BUILD>}`, the version empty where flume has none:
to flume host (`served.rs`) and to sluice host (`ask.rs`,
`subscription.rs`). One function gives it. flume host's answer adds
`revision` and `build` to `version`, `protocol`, `pid` and `since`. Its
`version` stays a string, empty where there is none.

- flume host reads a hello's `hello` field alone, so an older client's
  hello reads as before.
- A client of a release before this change checks that `version` is a
  string, and an empty one is. It reads it as no release.
- sluice host reads `hello` and passes over fields it does not know, as
  sluice's change makes its own hello.

flume host's watch line names its version where it has one, and always
its revision.

### 5. Telemetry

- `service.version` is flume's version, left out where there is none.
- `flume.revision` and `flume.build` are always given.
- The instrumentation scope takes the version only where there is one.
- The resource is made from the version given to it, so its unit test
  gives a version and none.

- Not taken: the revision in `service.version`. That field would hold
  two kinds of value. sluice takes the same choice.

### 6. The plugin for the agents names the binary's revision

The agent profile writes `plugins/claude` for each agent it starts, its
hooks naming the binary by its absolute path
(`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).
`plugins/claude/.claude-plugin/plugin.json` names no version now, so
the profile writes the binary's revision as the manifest's `version`.
The plugin's folder is `<revision>-<digest>`. The started ack reports
the manifest's version, and status notes an agent whose plugin names
another revision than the binary that reads it: "the agent runs flume's
plugin of revision <a>, and this flume is revision <b>".

The started record keeps its field `plugin_version`, so a record that
an older binary wrote still reads. The ack's `--plugin-version` keeps
its name.

- Not taken: the package's version in the written manifest. A build in
  a place has none, and two builds of no version would read as one.

### 7. The boom profile reads boom's version from boom's package

The boom profile, behind the claims seam, needs boom 0.38.0 or later.
boom's change of this wave makes `boom --version` name a revision. So
the profile reads `boom.version` beside the `boom` it runs, resolved on
the call's `PATH` and through every link, with `version::beside`. Where
that names a release, it asks boom no `--version`. Where it does not, it
runs `boom --version` and takes a line `boom <x.y.z>`, as today, so a
boom of a release before boom's change still reads. A line that names a
revision, with no `boom.version`, is a boom of no version: the profile
refuses the origin, saying boom names no version and naming 0.38.0.

The read goes through the profile's runner (`BoomRuns`), so the unit
tests give it with their fakes, and the stand-in's tests write
`boom.version` beside the stand-in. No module outside the profile names
boom (`code-outside-a-profile-names-no-tool`).

- Not taken: a revision line counts newer than every release. The ruling
  orders no version before every version, and a boom that the set
  installs names its version beside it.
- Not taken: asking boom host's hello. The profile runs boom's command
  line and asks no resident of boom's.

The sluice profile is unchanged: it reads sluice host's hello `version`,
and a sluice of no version names none, which it refuses already
(`flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself`).

### 8. The flake's package names no version, and withVersion writes it

`nix/packages/flume.nix`:

- takes `name = "flume"` in place of `pname` and `version`, and reads
  nothing of `Cargo.toml`;
- gives its build `env.FLUME_REVISION`, the source's `rev`, else its
  `dirtyRev`, else `unknown`;
- gives `passthru.withVersion = v: ...`.

`withVersion` makes a derivation with `pname = "flume"`, `version = v`,
the package's `src` and `meta`. It checks `v` against
`^[0-9]+\.[0-9]+\.[0-9]+$` and throws, naming `v`, where it does not
match. Its build copies the package whole with `cp -R`, so `bin/flume`
is a file and not a link, and writes `v` to `bin/flume.version`. It
compiles nothing. A link would resolve into the package of no version
and miss the file.

`nix/tests/packages.nix`'s "The package's version and toolchain are the
tree's" reads that the package gives no version, and "withVersion writes
the version beside the binary" holds a `tryEval` refusal of `0.88`. The modules take
`services.flume.package` as given, and the set gives `withVersion` with
its pin's version.

- Not taken: building again through `override` with the version. It
  compiles each version again, and it hands the build a version.
- Not taken: a wrapper script that exports the version. That is a
  version taken from the environment.

### 9. The herdr manifest gives `unversioned`

herdr 0.9.5 refuses a manifest with no `version` ("missing field
`version`") and takes any word there. So
`plugins/herdr/herdr-plugin.toml` gives `version = "unversioned"`, as
sluice's does. `plugins/herdr/tests/manifest.sh` keeps `version` among
the keys herdr requires and no longer compares it with the workspace's,
and `tests/run.sh` drops that case. `tests/install.sh` reads whatever
the manifest gives, as today.

- Not taken: no `version`. herdr would refuse `herdr plugin install
  boomdrivedev/flume/plugins/herdr --ref v<version>`.
- Not taken: `0.0.0`. The rule lists it as a break.

### 10. Cargo.lock and the git crates

With no version in `Cargo.toml`, cargo writes `version = "0.0.0"` in
`Cargo.lock` for each of flume's crates. That is cargo's record, which no
one sets and which names no release, as weir's proposed decision reads
it. `root:versions` does not read `Cargo.lock`. `nix/packages/git-crates.nix`
keys weir's crates as `weir-<crate>-0.0.0`, which are weir's, as
before.

- Not taken: untracking `Cargo.lock`. `--locked` builds and the flake's
  `cargoLock` need it.

### 11. root:versions checks the tree, and its cases check it

`check-versions.sh [<root>]` reads the tree at `<root>`, the repository
by default, and fails with one line for each finding, naming the file:

- a `version` in `Cargo.toml`'s `[workspace.package]` or a crate's
  `[package]`;
- a `version` in `plugins/claude/.claude-plugin/plugin.json` or an entry
  of `.claude-plugin/marketplace.json`;
- a herdr manifest whose `version` is not `unversioned`;
- a `[bump]` table in `cliff.toml`, or an `output` in its `[changelog]`;
- a workflow line under `.github/workflows/` that runs `git tag`, pushes
  a `refs/tags/` ref or the `release` branch, runs `gh release`, or
  names `set-version`.

`check-versions-cases.sh` plants each break in a scratch copy and checks
the exit and the words, as `check-changes-cases.sh` does. The tasks are
`root:versions` and `root:versions-cases`, both `check-fast`, never in
the gate. It replaces the old `root:versions`, which read the same
files, so it adds no gate task
(`a-pattern-lives-in-code-that-agents-call`). `set-version.sh`,
`next-version.sh`, `check-next-version.sh` and `root:next-version` go.

- Not taken: no check, as weir chose. flume had this task already, and
  sluice keeps one.

### 12. The plugins' strict validation reads a packed copy

The pinned Claude Code's `plugin validate --strict` fails a manifest
with no version ("No version specified"), both for a plugin and for a
marketplace entry. A new `plugins/validate.sh <folder>` copies the
plugin folder, or the marketplace with each plugin folder it lists, into
a scratch folder, writes `"version": "0.1.0"` into each manifest and
entry that names none, as a package does, and runs `plugins/claude.sh
plugin validate --strict` there. `plugin-claude:validate` and
`root:marketplace` run it.

- Not taken: `validate` without `--strict`. A new warning would pass
  unseen.
- Not taken: reading the warnings' words. They are no interface of
  Claude Code's.

sluice's plugins meet the same warning once their manifests name no
version.

### 13. CI and git-cliff

- `.github/workflows/ci.yml` loses the jobs `version`, `binaries` and
  `release`, and its `release` concurrency group, which only took the
  reckonings of versions in turn. `fast`, `flake` and `conventional`
  stay. `nix/tests/workflow.nix` drops the cases of the jobs that go.
- `conventional` still checks the commits since the newest `v*` tag by
  version. Each new tag names a commit of `main`'s history.
- `cliff.toml` keeps its `[changelog]` and `[git]` tables, for timber's
  publish, which renders flume's notes under them. It drops `[bump]` and
  `tag_pattern`, since timber's version rule gives the bump, the initial
  version and the prefix. It names no output, so flume takes no release
  commit.
- git-cliff stays pinned in `devenv.nix` for a person's preview of the
  notes, `git cliff --unreleased`. `root:toolchain` checks its pin, a
  scenario that moves to "The tree's tools are the versions it pins".

### 14. The pages

The site's install page, its Claude Code guide, its command and state
references, the herdr guide and the walkthrough, and the README, say
what holds now: `flume --version` names a revision, an archive's
installer writes `flume.version` beside the binary, the flake's
`withVersion` gives a version, the marketplace is added at a release's
tag rather than the `release` branch, and the agents' plugin folder is
`<revision>-<digest>`. No task reads them (`no-task-reads-markdown`).

## Risks / Trade-offs

- [Every build in a place has no version] → Its `flume mcp` refuses
  calls while a released flume host runs. Tests that need a version copy
  the binary beside a `flume.version`.
- [The set pins a flume, a boom or a sluice of this wave before it calls
  `withVersion`] → flume of no version answers as before. flume refuses
  a place's origin through a boom of no version, and a submit through a
  sluice host of no version. The set's own change gives every tool
  `withVersion` before it takes them. The bolts land only once each tool
  releases through timber's publish.
- [The branch `change/flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection`
  sends flume's own version where no `[host.set]` is given] → Whichever
  lands second names it with `version::word()`.
- [The `release` branch no longer moves] → A marketplace added at
  `#release` stays at the last release before this change. The pages say
  to add the marketplace at a release's tag.
- [`build.rs` reruns at each commit] → Each commit relinks the `flume`
  crate in a checkout. timber accepted the same cost.
- [No release until timber's publish runs for flume] → The releases made
  before this change stay, and the set pins them.
- [An archive from a GitHub release holds no `flume.version`] → timber's
  file projection packs the archive's bytes unchanged. Its installer
  writes the file, as the install page says.

## Migration Plan

- flume host's answer and the hellos gain fields. Older clients and
  sluice host read them as before. No state moves.
- The started record keeps its fields, so a record of an older binary
  reads.
- A host moves to a flume of this change through the set's
  `withVersion`.
- The rollback is a revert of the change.
