# versioning Specification

## Purpose
What flume's tree, its binary and its packages say of flume's version:
the tree carries none, the binary names its revision and its build, a
running flume reads its version from the package that installed it, and
flume makes no version, tag or release of its own: timber's policy
declares flume and its site, and timber's one workflow publishes and
applies them.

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

- **WHEN** `root:versions-cases` gives, each in a copy of the tree, a job of `sluice.yml` the line `git tag "$TAG"`, and `cliff.toml`'s `[changelog]` the line `output = "CHANGELOG.md"`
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
of a SemVer version with no build metadata, a prerelease among them, as
weir-resident reads a version. Where no such file is there, or it holds
anything else, flume SHALL have no version. flume SHALL take no version
from its environment, its arguments or the tree it was built from
(`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: A package that names a version

- **WHEN** a copy of flume in a folder whose `flume.version` holds `9.8.7` runs `flume mcp` and is sent `initialize`
- **THEN** the answer's `serverInfo.version` is `9.8.7` (`a_flume_reads_its_version_beside_its_executable` in `crates/flume/tests/commands.rs`)

#### Scenario: A package that names a prerelease

- **WHEN** a copy of flume in a folder whose `flume.version` holds `0.45.3-pre.2` runs `flume mcp` and is sent `initialize`
- **THEN** the answer's `serverInfo.version` is `0.45.3-pre.2` (`a_flume_reads_its_version_beside_its_executable` in `crates/flume/tests/commands.rs`)

#### Scenario: Run through a link

- **WHEN** a link in another folder points at that copy, and `flume mcp` runs through the link and is sent `initialize`
- **THEN** the answer's `serverInfo.version` is `9.8.7`

#### Scenario: No version beside it

- **WHEN** a copy of flume runs `flume mcp` from a folder that holds no `flume.version`, and then from one whose `flume.version` holds `9.8`, and is sent `initialize`
- **THEN** each answer's `serverInfo.version` is empty

#### Scenario: The line of the file

- **WHEN** the unit test `a_version_is_read_beside_an_executable` reads `flume.version` beside an executable holding, in turn, `9.8.7`, `9.8.7-pre.1`, `0.45.3-pre.2`, `9.8`, `9.8.7.6`, `v9.8.7`, ` 9.8.7`, `01.2.3`, `9.8.7+build.1` and nothing
- **THEN** the first three are versions as written, and each of the others is no version (`crates/flume/src/version.rs`)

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

### Requirement: timber's policy declares flume and its site

`.config/timber.toml` SHALL declare `flume`, of no output, prefix `v`,
its paths holding the inputs of `nix:build`, `plugins/**` and
`.claude-plugin/**`, and `site`, of the one `file` `site.tar.gz` that
`site:release` builds, prefix `site-v`, its paths holding that task's
inputs. `root:release` SHALL fail naming each break
(`a-version-belongs-to-a-declared-component@599ce9146994`,
`a-site-is-a-component-that-timber-publishes-and-applies@745e48ce99fd`).

#### Scenario: The policy as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and the inputs that `nix/moon.yml` declares for `nix:build` and `site/moon.yml` for `site:release`, as `moon query tasks` gives them
- **THEN** it passes

#### Scenario: A policy that is not flume and its site

- **WHEN** `root:release-cases` gives, each in a copy of the tree, no `.config/timber.toml`, a third `[[component]]`, the component `flume` the name `cli`, `flume` the output `flume.tar.gz`, a projection or a build output of it, `flume` the prefix `flume-v`, `site` the output `pages.tar.gz`, its archive the projection `oci`, `site` the prefix `v`, and its archive the task `site:build`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

#### Scenario: Paths that leave out what a version is made from

- **WHEN** `root:release-cases` gives, each in a copy of the tree, `flume`'s paths with `crates/**` left out, with `plugins/**` left out, and with `.claude-plugin/**` left out, and `site`'s paths with `site/**` left out
- **THEN** `root:release` fails over each copy, naming the input of `nix:build` or `site:release`, or the path that no path of the component holds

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

### Requirement: timber.yml publishes each landing and applies each installation through timber's action

`.github/workflows/timber.yml` SHALL be what `timber init actions`
writes from the policy at main's landed head, with the one `registry`
line that timber-action's current major requires written by hand: one
job, `timber`, whose one step is `boomdrivedev/timber-action`, on
each push to `main` and on the cloud's dispatch. `root:release` SHALL
fail where it holds another job, another step or a step that runs a
command (`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).

#### Scenario: The workflow as it lands

- **WHEN** `root:release` reads `.github/workflows/timber.yml`
- **THEN** it holds one job of one step, which uses `boomdrivedev/timber-action`, and no line runs a command

#### Scenario: The action's version

- **WHEN** timber-action's v1 installs a timber that publishes, and when v1 is stuck
- **THEN** the step names `@v1`, and while v1 is stuck it names instead, by its full hash, the commit of timber-action whose release file names timber's fix build, a second line written by hand, until `timber init actions --force` writes `@v1` again (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`)

#### Scenario: A push of main and a dispatch

- **WHEN** a landing is pushed to `main`, and the cloud dispatches the workflow for an installation
- **THEN** the step publishes the landing and follows each version it names, and applies the installation the dispatch names, with its `secrets.TIMBER_CREDENTIALS` and, as `flume-releases`, the credential of flume's GitHub release, the job's own `github.token`

#### Scenario: A job of its own

- **WHEN** `root:release-cases` gives, each in a copy of the tree, `timber.yml` a second job, a second step before timber's action, and a step `run: timber publish` in place of timber's action
- **THEN** `root:release` fails over each copy, naming `.github/workflows/timber.yml` and the break

### Requirement: The workflows are the pool's and timber's alone

`.github/workflows` SHALL hold `sluice.yml`, `sluice-pr.yml` and
`timber.yml` and no other file, and no workflow SHALL install Nix or
take a Nix cache. `root:release` SHALL fail naming each workflow beside
the three, each of the three missing, and each that installs Nix
(`sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`,
`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`).

#### Scenario: The pool's workflows

- **WHEN** sluice dispatches a claimed run of the pool `forge` of `.config/sluice.toml`, or a pull request is opened
- **THEN** `sluice.yml`'s job `run`, or `sluice-pr.yml`'s, runs it by one step of `boomdrivedev/sluice-action` at the commit the pool names, which installs sluice's fix build `sluice-a70d071`, with timber-action's push step between `sluice.yml`'s two `# sluice:` lines
- **AND** its jobs `sign` and `sign-head` sign and record each run, each installing `sluice-a70d071` checked by its SHA-256 and taking the App's id and key from the environment `sluice` (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`)

#### Scenario: The workflows as they land

- **WHEN** `root:release` reads `.github/workflows`
- **THEN** it finds `sluice.yml`, `sluice-pr.yml` and `timber.yml`, no other file, and no line that installs Nix

#### Scenario: A fourth workflow, or one missing

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a `ci.yml` beside the three, no `timber.yml`, no `sluice-pr.yml`, and a step of `sluice-pr.yml` that takes `cachix/install-nix-action`
- **THEN** `root:release` fails over each copy, naming the workflow and the break

### Requirement: flume's GitHub release and the site's Worker follow beta

`.config/timber.toml` SHALL install flume's GitHub release, `github` of
`flume`, by `github_release` with no asset, and the site's Worker, `live`
of `site`, by `cloudflare_workers` from `site/`, each following `beta`
and applied in `timber.yml`'s job. `site/wrangler.jsonc` SHALL name the
Worker `flume-site` and its custom domain `flume.boomdrive.dev`
(`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`).

#### Scenario: beta takes a landing

- **WHEN** beta takes a version of `flume` and a version of `site`
- **THEN** the cloud dispatches `timber.yml` for each installation, which makes the GitHub release of `v<version>` with its notes, and deploys `site.tar.gz` to `flume-site` at https://flume.boomdrive.dev

### Requirement: timber's policy lists timber.yml as its signer main and sluice.yml as its signer forge

`.config/timber.toml` SHALL list the signer `main` as `timber.yml` on
`refs/heads/main`, of the kinds `provenance` and `promotion`, and the
signer `forge` as `sluice.yml` on `refs/heads/main`, of the kind
`verdict` of `site:release`, and its `[acceptance]` SHALL require both.
`root:release` SHALL fail naming the file and each break, and a workflow
that a listing names and the tree lacks
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signers as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and `.github/workflows`
- **THEN** it passes

#### Scenario: Another signer, or no acceptance

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[signers.main]`, one whose `main` lists `release.yml`, one that lists `timber.yml` on `refs/heads/release`, one whose `main`'s kinds leave out `promotion`, one with no `[signers.forge]`, one whose `forge`'s checks leave out `site:release`, and one with no `[acceptance]`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

### Requirement: An older flume starts no flume host

Once it holds its lock, `flume host` SHALL start no resident where the
record of the newest version that has run as flume host, `resident/newest`
in flume's state folder, names a newer version than its own by SemVer
precedence, where it has no version and the record is there, or where
the record does not read. It SHALL write why in one line of its log,
naming the record's version and file, bind no socket, and exit non-zero
(`an-older-client-never-ends-a-newer-resident`).

#### Scenario: An older version, a prerelease and no version

- **WHEN** the end-to-end test `an_older_flume_starts_no_flume_host` has served flume host from a copy of flume beside a `flume.version` of `2.0.0` and ended it, then runs `flume host` from copies beside a `flume.version` of `1.0.0` and of `2.0.0-pre.1`, and from one beside none
- **THEN** each exits non-zero, its log line names `starts no resident`, `2.0.0` and `resident/newest` in flume's state folder, and nothing answers on flume host's socket (`crates/flume/tests/commands.rs`)

#### Scenario: A record that does not read

- **WHEN** the same test writes `resident/newest` holding no format line, and runs `flume host` from the copy beside `2.0.0`
- **THEN** it exits non-zero, its log line names the record's file and says it does not read, and nothing answers on flume host's socket

### Requirement: flume host raises the record of the newest version

A `flume host` that starts SHALL raise the record of the newest version
that has run as flume host to its own version where the record names an
older one or none is there, writing the record whole, and SHALL never
lower it. A flume host of no version SHALL write no record
(`an-older-client-never-ends-a-newer-resident`,
`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: A newer version, then a prerelease of it

- **WHEN** the end-to-end test `an_older_flume_starts_no_flume_host` serves flume host in a state folder with no record from a copy of flume of no version, then from copies beside a `flume.version` of `2.0.0-pre.1` and then of `2.0.0`, each ended before the next
- **THEN** no record is there after the first, the record names `2.0.0-pre.1` after the second and `2.0.0` after the third (`crates/flume/tests/commands.rs`)
