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
make a GitHub release or move a branch for a release by a command of
its own: timber's publish alone does. `cliff.toml` SHALL name no output
and hold no bump settings. `root:versions` SHALL fail naming a workflow
line that tags or releases and a `cliff.toml` that names an output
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

### Requirement: timber's policy declares flume as one component

`.config/timber.toml` SHALL declare one component, `flume`, with no
output, no projection and no build output, and the prefix `v`. Each
input that `nix/moon.yml` declares for `nix:build`, `plugins/**` and
`.claude-plugin/**` SHALL lie under a path of the component.
`root:release` SHALL fail naming the file and each break
(`a-version-belongs-to-a-declared-component@599ce9146994`,
`the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`).

#### Scenario: The policy as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and the inputs that `nix/moon.yml` declares for `nix:build`, as `moon query tasks` gives them
- **THEN** it passes

#### Scenario: A policy that is not one component of no output

- **WHEN** `root:release-cases` gives, each in a copy of the tree, no `.config/timber.toml`, a second `[[component]]`, the component the name `cli`, `outputs = ["flume.tar.gz"]`, and `prefix = "flume-v"`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

#### Scenario: Paths that leave out what a version is made from

- **WHEN** `root:release-cases` gives, each in a copy of the tree, the component's paths with `crates/**` left out, with `plugins/**` left out, and with `.claude-plugin/**` left out
- **THEN** `root:release` fails over each copy, naming the input of `nix:build` or the path that no path of the component holds

### Requirement: timber's policy gives flume's bump

`.config/timber.toml`'s `[version]` SHALL give
`features_always_bump_minor = true` and
`breaking_always_bump_major = false`, the bump that `cliff.toml`'s
`[bump]` gave: a feature bumps the minor version, and a breaking change
bumps the minor version while the major version is 0. `root:release`
SHALL fail naming each key that the table does not give so
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).

#### Scenario: The bump as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** its `[version]` gives both keys as this requirement says, and `root:release` passes

#### Scenario: Another bump

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[version]`, one with `breaking_always_bump_major = true`, and one with `features_always_bump_minor = false`
- **THEN** `root:release` fails over each copy, naming `[version]` and the key

### Requirement: main reaches the last tag of flume's own release job

`HEAD` SHALL reach `v0.55.0`, the last tag that flume's own release job
made, on a release commit off `main`, so timber's first publish of flume
counts from it and claims no name that an older release holds.
`root:release` SHALL fail naming `v0.55.0` where `HEAD` does not reach
it, or where the checkout holds no such tag
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).

#### Scenario: The history as it lands

- **WHEN** `root:release` reads the history of the tree's checkout
- **THEN** `HEAD` reaches `v0.55.0`, and `root:release` passes

#### Scenario: A history that does not reach the tag

- **WHEN** `root:release-cases` runs `root:release`'s script over a scratch repository whose `v0.55.0` names a commit off its `HEAD`, and over one that holds no `v0.55.0`
- **THEN** it fails over each, naming `v0.55.0`

### Requirement: The workflow release publishes each landing through timber's action

`.github/workflows/release.yml` SHALL run on each push to `main` alone,
with one job, `publish`, granted `contents: write`, `id-token: write`
and `packages: write`, one run at a time and none cancelled. Its one
step SHALL be `boomdrivedev/timber-action@v1`, given
`vars.TIMBER_REGISTRY` and `vars.TIMBER_DRIVE`, and no step SHALL run a
command (`mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`).

#### Scenario: The workflow as it lands

- **WHEN** `nix:test` reads `.github/workflows/release.yml`
- **THEN** it runs on a push to `main` and on no other event, its one job `publish` is granted the three permissions in the concurrency group `timber-publish` with `cancel-in-progress: false`, its one step uses `boomdrivedev/timber-action@v1` with `registry: ${{ vars.TIMBER_REGISTRY }}` and `drive: ${{ vars.TIMBER_DRIVE }}`, and no line holds `run:`

### Requirement: timber's policy lists the workflow release as its signer main

`.config/timber.toml` SHALL list the signer `main` as
`https://github.com/boomdrivedev/flume/.github/workflows/release.yml@refs/heads/main`,
of the kinds `provenance` and `promotion`, and its `[acceptance]` SHALL
require a `provenance` claim of `main`. `root:release` SHALL fail naming
the file and each break, and the workflow that the listing names where
the tree holds no such file
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and `.github/workflows/release.yml`
- **THEN** it passes

#### Scenario: Another signer, or no acceptance

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[signers.main]`, one that lists `ci.yml`, one that lists the workflow on `refs/heads/release`, one whose kinds leave out `promotion`, and one with no `[acceptance]`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

#### Scenario: No workflow at the signer's listing

- **WHEN** `root:release-cases` gives a copy of the tree with no `.github/workflows/release.yml`
- **THEN** `root:release` fails, naming `.github/workflows/release.yml`
