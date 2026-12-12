# versioning Specification

## Purpose
What flume's tree, its binary and its packages say of flume's version:
the tree carries none, the binary names its revision and its build, a
running flume reads its version from the package that installed it, and
flume makes no version, tag or release of its own.

## Requirements

### Requirement: No file of the tree carries flume's version

`Cargo.toml` SHALL give no version, in `[workspace.package]` or in any
crate's `[package]`. `plugins/claude/.claude-plugin/plugin.json` and
each entry of `.claude-plugin/marketplace.json` SHALL give no `version`.
`plugins/herdr/herdr-plugin.toml`, whose `version` herdr requires, SHALL
give `unversioned`. `root:versions` SHALL fail naming each file that
gives a version (`no-file-of-a-tree-carries-a-version`).

#### Scenario: The tree as it lands

- **WHEN** `root:versions` reads the tree, whose `Cargo.lock` gives the `0.0.0` that cargo writes for each of flume's crates
- **THEN** it passes

#### Scenario: A manifest that gives a version

- **WHEN** `root:versions-cases` gives, each in a copy of the tree, `"version": "0.1.0"` to the plugin's manifest and to the marketplace's entry, `version = "0.0.0"` to a crate's `[package]`, and `version = "0.1.0"` to the herdr manifest
- **THEN** `root:versions` fails over each copy, naming the file and the version it gives

### Requirement: flume makes no version, tag or release

No script or workflow of the tree SHALL write a version, make a tag,
make a GitHub release or move a branch for a release. `cliff.toml` SHALL
name no output, so flume takes no release commit, and SHALL hold no bump
settings. `root:versions` SHALL fail naming a workflow line that tags or
releases and a `cliff.toml` that names an output
(`a-versions-tag-names-the-commit-that-main-landed`,
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`).

#### Scenario: The workflow and git-cliff's file as they land

- **WHEN** `root:versions` reads `.github/workflows/` and `cliff.toml`
- **THEN** no line runs `git tag`, pushes a `refs/tags/` ref or the `release` branch, runs `gh release` or names `set-version`, and `cliff.toml` names no `output` and holds no `[bump]`

#### Scenario: A workflow that tags, and a changelog for git-cliff to write

- **WHEN** `root:versions-cases` gives, each in a copy of the tree, a job of `ci.yml` the line `git tag "$TAG"`, and `cliff.toml`'s `[changelog]` the line `output = "CHANGELOG.md"`
- **THEN** `root:versions` fails over each copy, naming the file and the line

### Requirement: flume --version names its revision and its build

`flume --version` and `flume -V` SHALL print `flume revision <revision>,
built by <compiler> for <target>` and no version. `<revision>` SHALL be
the commit that `FLUME_REVISION` names where the build is given one that
is not empty, else the commit the build's checkout is at, else
`unknown`. `<compiler>` SHALL be the build's `rustc -V`, and `<target>`
its target
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: The version line

- **WHEN** `flume --version` and `flume -V` are each parsed by flume's command line
- **THEN** each prints `flume revision `, the build's revision, `, built by `, its compiler's line, ` for ` and its target, and no `0.0.0` (`the_version_line_names_the_revision_and_the_build` in `crates/flume/src/version.rs`)

#### Scenario: The revision of a build

- **WHEN** the revision is chosen for a git checkout at commit `C`, given no `FLUME_REVISION`, given one naming `D`, and given an empty one, and for a folder that no checkout holds
- **THEN** it is `C`, `D`, `C` and `unknown` (`a_revision_is_given_or_the_checkouts_or_unknown` in `crates/flume/src/version.rs`)

#### Scenario: A commit on the branch builds the line again

- **WHEN** the files a build watches are read for a checkout whose HEAD names a branch, and for one whose HEAD names a commit alone
- **THEN** the first gives HEAD's file and the branch's file, and the second HEAD's file alone (`a_commit_or_a_checkout_builds_the_line_again` in `crates/flume/src/version.rs`)

### Requirement: A running flume reads its version from its package

A running flume SHALL take its version from `flume.version` in the
folder of its executable, the path resolved through every link: one line
of three release numbers. Where no such file is there, or it holds
anything else, flume SHALL have no version. flume SHALL take no version
from its environment, its arguments or the tree it was built from
(`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: A package that names a version

- **WHEN** a copy of flume in a folder whose `flume.version` holds `9.8.7` runs `flume mcp` and is sent `initialize`
- **THEN** the answer's `serverInfo.version` is `9.8.7` (`a_flume_reads_its_version_beside_its_executable` in `crates/flume/tests/commands.rs`)

#### Scenario: Run through a link

- **WHEN** a link in another folder points at that copy, and `flume mcp` runs through the link and is sent `initialize`
- **THEN** the answer's `serverInfo.version` is `9.8.7`

#### Scenario: No version beside it

- **WHEN** a copy of flume runs `flume mcp` from a folder that holds no `flume.version`, and then from one whose `flume.version` holds `9.8`, and is sent `initialize`
- **THEN** each answer's `serverInfo.version` is empty

### Requirement: flume names its version, revision and build where it says what runs

Each hello that flume says SHALL give its version, empty where it has
none, its revision and its build. Its telemetry SHALL give
`service.version` only where flume has a version, and `flume.revision`
and `flume.build` always. `flume mcp`'s `serverInfo` SHALL give the
version, empty where flume has none
(`a-tool-reads-its-version-from-the-package-that-installed-it`,
`residents-speak-json-lines-over-a-unix-socket`).

#### Scenario: A client's hello

- **WHEN** flume says its hello to flume host's socket and to sluice host's
- **THEN** the hello is `{"hello": "flume/<version>", "revision": <revision>, "build": <build>}`, the version empty where flume has none (`a_hello_names_the_version_the_revision_and_the_build` in `crates/flume/src/served.rs`)

#### Scenario: The resource of a versioned flume and of one of none

- **WHEN** the telemetry's resource is made for a flume of version `9.8.7`, and for a flume of no version
- **THEN** the first gives `service.version` `9.8.7` and the second gives no `service.version`, and each gives `flume.revision` and `flume.build` (`the_resource_names_a_version_only_where_one_is` in `crates/flume/src/telemetry.rs`)
