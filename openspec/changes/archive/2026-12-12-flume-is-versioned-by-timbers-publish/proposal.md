# Proposal

## Why

flume still writes its own version. `main`'s tree names `0.0.0` in
`Cargo.toml`, `Cargo.lock`, both Claude Code manifests and the herdr
manifest. CI's `release` job cuts a commit off `main` in which
`set-version.sh` writes the release's version, tags that commit, moves
the `release` branch to it and builds the binaries again from it.
`flume --version` prints the version compiled in. The family's accepted
rules forbid each of those steps:

- No file of a tree carries a version
  (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`).
- A version's tag names a commit that `main` landed
  (`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
- A binary names its revision and its build, never a version
  (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
- Each landing that changes a component is a version that git-cliff
  names in timber's publish, and timber tags it
  (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
- A release commit, where a repository takes one, holds only
  git-cliff's outputs
  (`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).

flume reads its own version at run time: `flume mcp` refuses each call
while the host's flume is newer, each hello names a version, and
telemetry gives `service.version`. The design agent's ruling of
2026-12-12 says where a running tool finds its version once its binary
has none: in the package that installed it
(`a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`,
proposed).

## What Changes

- **No file of the tree carries flume's version.** `Cargo.toml`'s
  workspace and each crate name none, and `Cargo.lock` keeps the `0.0.0`
  that cargo writes for a crate with no version. The Claude Code
  plugin's manifest and the marketplace's entry name none. The herdr
  manifest, whose `version` herdr requires, gives `unversioned`.
  `root:versions` holds the tree to this.
- **BREAKING** `flume --version` prints `flume revision <revision>,
  built by <compiler> for <target>`, timber's form, and no version.
- **A running flume reads its version from its package**: the file
  `flume.version` beside its executable. A flume whose package names
  none has no version.
- **The flake's package names no version.** It gives its build the
  revision. `withVersion "<x.y.z>"` gives the same binary with
  `flume.version` beside it, for an installer that takes a version's
  tag.
- **A flume of no version counts older than every version.** `flume
  mcp` of no version refuses each call while the host's flume names one.
- **Each hello names the version, the revision and the build.** flume
  host's answer and flume's own hellos give the version, empty where
  there is none, the revision and the build. Telemetry gives
  `service.version` only where there is a version, and the revision and
  the build always.
- **The plugin that flume writes for its agents names the binary's
  revision.** Status reports an agent whose plugin is of another
  revision.
- **flume reads boom's version from boom's package** where `boom
  --version` names a revision, so the boom profile still finds boom
  0.38.0 or later once boom's binary names no version.
- **BREAKING** flume releases nothing itself. CI's `version`,
  `binaries` and `release` jobs go, with `set-version.sh`,
  `next-version.sh`, `check-next-version.sh` and `root:next-version`.
  The `release` branch no longer moves. `cliff.toml` stays for timber's
  publish, names no output, and holds no bump settings, so flume takes
  no release commit.
- The plugins' strict validation runs over a copy whose manifests name
  the version that a package writes.

## Capabilities

### New Capabilities

- `versioning`: what flume's tree, its binary and its packages say of
  flume's version. The tree carries none, the binary names its revision
  and its build, a running flume reads its version from its package and
  names it beside its revision and build, and flume makes no version,
  tag or release.

### Modified Capabilities

- `flake`: the package names no version and gives its build the
  revision, and `withVersion` writes the version beside the binary.
- `the-gate`: CI's release jobs and `root:next-version` go, and
  git-cliff's pin is checked with the other tools.
- `claude-code-plugin`: the binary writes its plugin once per revision
  and binary, the marketplace is read at a release's tag, and an MCP
  server of no version counts older than every version.
- `agent-profile`: an agent whose plugin names another revision is
  reported.
- `settling`: flume host answers a hello with its version, revision and
  build.
- `claims-profile`: the boom profile reads boom's version from boom's
  package where `boom --version` names a revision.

## Impact

- Code: `crates/flume` (a new `build.rs`, a module that gives the
  version, the revision and the build, `--version`, the MCP server, the
  hellos, flume host's answer, telemetry, the plugin that it writes, the
  boom profile); every crate's `Cargo.toml`; `flake.nix`'s package and
  `nix/tests`; `.github/workflows/ci.yml`; the root's scripts and
  `moon.yml`; the plugin manifests and their checks; `cliff.toml` and
  `devenv.nix` comments; the site's pages that name the version.
- Clients: a flume of a release before this change reads the new hello
  as it reads any hello. It reads an empty version as no release.
- Other repositories: the Boomdrive set takes flume through
  `withVersion`, with the version of its pin's tag. It writes that
  version into the herdr manifest that it copies, as the tree's
  manifest says `unversioned`. That is the set's own change.
- Out of scope: declaring flume to timber, in `.config/timber.toml`,
  and main's job that runs `timber publish` and `timber follow`. Until
  that lands, flume makes no release. The planner decides whether that
  work joins this change or is a later change on
  `bolt/flume-is-released-by-timbers-publish`. The bolt does not land
  until flume releases through timber's publish.
