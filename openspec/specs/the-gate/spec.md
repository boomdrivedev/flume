# the-gate Specification

## Purpose
The checks a change to flume is held to and how they run: the commit
hooks, treefmt, the root project and each crate's and part's moon
project, the tools the tree pins, the layers `check-fast`, `check-tools`
and `check-live` and the branches that require each, and the checks that
main's gate adds on the pool and on deneb.

## Requirements

### Requirement: The commit hooks run in every worktree

The commit hooks SHALL read the hook config of the worktree the commit
is in, or the main checkout's where the worktree's shell has not written
one, and SHALL skip only where neither exists, so no commit needs
`PREK_ALLOW_NO_CONFIG`. They SHALL run convco on the message, treefmt on
the staged files, and `cargo clippy --workspace --all-targets -- -D
warnings` when a Rust file or the cargo manifests change (core.21).

#### Scenario: A commit in a fresh worktree

- **WHEN** a worktree whose devenv shell never ran commits a Rust file, and `root:hooks` drives that commit in a scratch clone
- **THEN** prek runs with the main checkout's config, convco, treefmt and clippy each run, and no `PREK_ALLOW_NO_CONFIG` is set

### Requirement: Every tracked file has a formatter or a named reason

treefmt SHALL fail on a tracked file no formatter claims and no exclude
names, every exclude SHALL carry a comment saying why, and the root
project's `format` task SHALL run `treefmt --ci` over the tree in the
check-fast layer (core.21).

#### Scenario: A file of a new type

- **WHEN** `root:format` runs over a tree holding a tracked file of a type no formatter claims
- **THEN** it fails naming the file

### Requirement: The tree's tools are the versions it pins

Every tool a gate task runs SHALL be the version `devenv.nix` or
`.prototools` pins, Claude Code, OpenSpec, herdr, sluice and git-cliff
among them, and `root:toolchain` SHALL fail when rustc, cargo, clippy or
rustfmt is not the build `.prototools` pins, and when git-cliff is not
the version `devenv.nix` pins (core.22).

#### Scenario: A toolchain from outside the pin

- **WHEN** `root:toolchain` runs with a rustc on PATH other than the pinned one first
- **THEN** it fails naming the tool and both versions

#### Scenario: git-cliff at its pin

- **WHEN** `root:toolchain` runs in the devenv shell
- **THEN** it names git-cliff at the version that `devenv.nix` pins
- **AND** where git-cliff has another version, it fails and names git-cliff and the two versions

#### Scenario: proto is devenv.nix's

- **WHEN** `nix:test` reads the version of proto that `.moon/toolchains.yml` names, which moon reads, and the `version` of the proto that `devenv.nix` builds
- **THEN** the two are one version
- **AND** where `.moon/toolchains.yml` names another version, the case fails and names proto and the two versions

### Requirement: Three layers and the gate

Each check SHALL carry one layer, `check-fast`, `check-tools` or
`check-live`, and each that reads only what a change declares, with no
key and no network, and each calls task, `check-static` beside it.
`.config/sluice.toml` SHALL require `#check-static` and `#check-fast` of
every branch, and no other tag
(`a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer`;
core.21, core.22).

#### Scenario: The layers each task is in

- **WHEN** `root:layers` reads every project's tasks
- **THEN** every task carries exactly one of the three layer tags, or none with a comment saying why the gate cannot run it
- **AND** each task named `format`, `lint`, `typecheck`, `schema-generated`, `fence` or `calls` carries `check-static` beside a layer tag, and another task carries it only where the comment above it names `a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer`

#### Scenario: The root's reads of the declarations

- **WHEN** `root:layers` reads the tasks `root:layers`, `root:targets`, `root:versions`, `root:release`, `root:marketplace`, `root:specs`, `root:changes`, `root:commits`, `plugin-claude:validate`, `plugin-herdr:manifest` and `conformance:coverage`
- **THEN** each carries `check-static` beside `check-fast`, its comment naming the claim, so every gate runs it

#### Scenario: A task in the static layer with no reason

- **WHEN** `root:layers` reads a task that carries `check-static`, is no format, lint, typecheck, schema-generated, calls or fence task, and whose comment does not name the claim
- **THEN** it fails, naming the file, the task and the claim

#### Scenario: flume's policy

- **WHEN** `root:layers` reads `.config/sluice.toml`
- **THEN** `[branches."bolt/*"]` and `[branches.main]` each require `#check-static` and `#check-fast`, and neither requires another tag

#### Scenario: A branch that requires a slow layer or leaves out the fast one

- **WHEN** `root:layers` reads a `.config/sluice.toml` whose `main` requires `#check-tools`, and one whose branches require `#check-static` alone
- **THEN** it fails, naming the branch and `#check-tools`, and each branch that does not require `#check-fast`

### Requirement: The live walkthroughs pass under the pinned Claude Code

The `check-live` layer's walkthroughs SHALL carry a fix and a change
from their launch to their landing with the pinned Claude Code under
herdr, signed in by a test account's token, SHALL leave a stage whose
pane goes quiet with no deliverable not ended (39, S3), and SHALL have
a role's session take a batch through flume's plugin's deliver part,
its input left as typed (215); the operator runs them by hand, outside
`sluice exec`.

#### Scenario: The operator's run

- **WHEN** the operator runs `moon run flume:live` from the devenv shell with a test account's token
- **THEN** both walkthroughs land, and the quiet stage with no deliverable is not ended

#### Scenario: A role's session takes a batch with words half typed

- **WHEN** the live walkthrough wakes the standing role `w/ops`, whose talk reads its inbox and waits, types words into the talk's pane without submitting them, and gives `w/ops` two messages each asking for one word
- **THEN** the talk's transcript holds each message in a user turn and the word each asks for in its answers, holds the words typed in no user turn, the pane's input holds them once the talk waits again, and status gives each message handed to `w/ops` by `message` alone (54, 214, 215, C.4)

### Requirement: The commit hooks take a commit git revert wrote as the gate does

The commit-msg hook SHALL take a message `git revert` wrote, its first
line starting `Revert "`, as `root:commits` skips the commit by
`convco check --ignore-reverts`, and SHALL hand every other message to
convco, so a session and the gate hold a commit to one rule (core.22).

#### Scenario: A revert committed after `--no-commit`

- **WHEN** `root:hooks` commits in its fresh worktree a revert `git revert --no-commit` prepared, with the message git wrote, and then a message with no type
- **THEN** convco passes the revert, which is committed, and refuses the message with no type

### Requirement: The flake is a project of its own

The flake SHALL be the moon project `nix`, at `nix/`, listed in
`.moon/workspace.yml` with `language: 'nix'`. Its `format`, `lint`,
`typecheck` and `test` tasks SHALL be in the check-fast layer. Its
`build` task SHALL be in no layer, with a comment above it saying that
main's gate requires it by name on deneb alone (core.21).

#### Scenario: The build task's layer

- **WHEN** `root:layers` reads the `nix` project's tasks
- **THEN** `format`, `lint`, `typecheck` and `test` each carry `check-fast`, and `build` carries none with a comment above it saying why it is in no layer

### Requirement: The flake's checks need neither the network nor the daemon

`nix:typecheck` and `nix:test` SHALL evaluate `nix/tests` offline,
read-only and against a dummy store, from the inputs `devenv.nix`
fetches outside the sandbox and gives as `FLUME_FLAKE_INPUTS`, and
SHALL refuse to run where those are not given.

#### Scenario: The checks in the gate's sandbox

- **WHEN** `nix:typecheck` and `nix:test` run under `sluice exec`, in the gate's sandbox
- **THEN** each evaluates and reports `nix: <check>: every case holds`, having written nothing to any store

#### Scenario: No inputs given

- **WHEN** `nix:test`'s script cases run `nix/check.sh test` with `FLUME_FLAKE_INPUTS` unset
- **THEN** it exits non-zero saying the devenv shell sets it

### Requirement: main's gate builds the flake's package on deneb

`.config/sluice.toml` SHALL require `nix:build` of `main`, on main's
system `macos-arm64`, which deneb alone runs, its host giving the run the
nix daemon's socket and Nix's cache, so a package that no longer builds
fails before a version carries it. No pool SHALL run it, and no workflow
SHALL install Nix to build it
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`).

#### Scenario: A candidate of main

- **WHEN** main's gate tests a candidate
- **THEN** it runs `nix:build` on deneb, beside `#check-static` and `#check-fast`, and the candidate lands only once the package builds

### Requirement: The flake's tools are the versions the tree pins

nix, nixfmt, statix and deadnix SHALL be the versions `devenv.nix`
pins, and `root:toolchain` SHALL hold each on `PATH` to its pin
(core.22).

#### Scenario: The nix tools at their pins

- **WHEN** `root:toolchain` runs in the devenv shell
- **THEN** it names nix, nixfmt, statix and deadnix each at the version `devenv.nix` pins, and fails naming the tool and both versions where one is not

### Requirement: The site installs its packages with no network

`site:install` SHALL install `site/bun.lock`'s packages offline, from
bun's cache as `site/packages.nix` builds it from the integrity the lock
gives each package, which `devenv.nix` builds outside the sandbox and
gives as `FLUME_SITE_PACKAGES`, and SHALL refuse to run where that is
not given (record 0059).

#### Scenario: The install in the gate's sandbox

- **WHEN** `site:install` runs under `sluice exec`, in the gate's sandbox, whose network reaches localhost alone
- **THEN** bun installs every package the lock names for the host from the cache, asking no registry

#### Scenario: No packages given

- **WHEN** `sh scripts/install.sh` runs in `site/` with `FLUME_SITE_PACKAGES` unset
- **THEN** it exits non-zero saying the devenv shell sets it

### Requirement: The site's install reads nothing of the host user's home

`site:install` SHALL run bun with a home of its own in the install's
scratch folder and with no registry set, so bun reads no configuration
of the host user's
(`a-site-installs-its-packages-with-no-network-from-its-lockfile`).

#### Scenario: The host user's configuration names another registry

- **WHEN** `site:install` runs where the host user's `~/.npmrc` names a registry other than npm's
- **THEN** bun reads none of it and installs every package from the cache, whose folders are named as npm's registry's

### Requirement: Every gate builds the site's archive on the pool

`.config/sluice.toml` SHALL require `site:release` of `main` and of
`bolt/*` on `linux-x64` alone, which the pool `forge` runs by
`.github/workflows/sluice.yml`
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`).
`site:release` SHALL install the packages `site/bun.lock` locks for the
build, frozen, with the pool's network, build the site, and pack
`dist/` as `site/site.tar.gz`, the output of timber's component `site`
(`a-site-is-a-component-that-timber-publishes-and-applies`).

#### Scenario: A candidate of main or of a bolt that changes the site

- **WHEN** main's gate or a bolt's tests a candidate whose change touches `site/`
- **THEN** sluice dispatches `site:release` to the pool's `linux-x64`, the build checks every internal link, the run job's timber push step sends the archive's cache entry to timber's store, and the pool's signed verdict of it counts for the landing

### Requirement: Cheap checks run on the hosts and the pool's on proto

`.config/sluice.toml`'s `[place]` SHALL run `#check-static`,
`#check-fast` and `nix:*` on the hosts, and `site:release` in the pool
`forge` alone, as the person ruled on 2026-12-20: "Cheap on the host;
Linux and heavy tests on GitHub's pool"
(`a-policy-lists-where-a-check-may-run`). `forge` SHALL name the setup
`proto` alone (`a-pool-names-the-setup-of-its-machines`).

#### Scenario: Where a candidate's checks run

- **WHEN** main's gate or a bolt's tests a candidate
- **THEN** the hosts run `#check-static`, `#check-fast` and main's `nix:build`, and the pool `forge`, set up by proto, runs `site:release`

### Requirement: The gate checks the commits' messages with the hook's convco

`root:commits`, in the check-fast layer, SHALL run `convco check
--ignore-reverts` under `.versionrc` over each commit since the newest
`v*` tag that `HEAD` reaches, by the convco the commit-msg hook runs,
which `devenv.nix` names as `convcoVersion` and asserts against the
hook's package, so a session and the gate hold a commit to one convco
and a commit that skipped the hook does not land (core.22).

#### Scenario: The commits as they land

- **WHEN** `root:commits` runs over the tree
- **THEN** convco checks each commit since the newest `v*` tag that `HEAD` reaches, but merges and reverts, and it passes

#### Scenario: A commit that is not conventional

- **WHEN** a commit since that tag says `fixed it` with no type
- **THEN** `root:commits` fails, and convco names the commit

### Requirement: The root project checks what spans the tree and reads no Markdown

The root project SHALL hold one check-fast task per check that spans
the tree: `format`, `toolchain`, `specs` and `changes` (`openspec
validate --strict` of the specs and the open changes) and `marketplace`
(the marketplace manifest and each plugin it lists); no task SHALL read
a Markdown file for its words or its form, a record's number among them
(core.21; record 0074).

#### Scenario: An open change that does not validate

- **WHEN** `root:changes` runs over an open change whose requirement has no scenario
- **THEN** it fails naming the change and the requirement

### Requirement: Each open change is validated as it would archive

`root:changes` SHALL run `openspec validate --changes --strict`, then
archive each open change alone, by `openspec archive`, into a scratch
copy of the tree's specs and configuration, every spec that archive
writes passing `openspec validate --strict`. It SHALL fail naming each
change that fails, with OpenSpec's words, fail none for a task left
unchecked, and write nothing in the tree (core.59).

#### Scenario: A change archive refuses

- **WHEN** `root:changes` runs over an open change that adds a requirement its spec already holds
- **THEN** it fails naming the change and saying `openspec archive` refuses it, with OpenSpec's words naming the requirement

#### Scenario: A new capability with no Purpose

- **WHEN** `root:changes` runs over an open change that adds a capability whose delta gives no `## Purpose`
- **THEN** it fails naming the change and the spec its archive writes, with OpenSpec's warning that the Purpose is a placeholder

#### Scenario: A modified requirement past OpenSpec's length

- **WHEN** `root:changes` runs over an open change that modifies a requirement to more than 500 characters of text
- **THEN** it fails naming the change and the spec its archive writes, with OpenSpec's warning that the requirement's text is very long

#### Scenario: Each change alone, its tasks open

- **WHEN** `root:changes` runs over two open changes that each add a requirement of one name to one spec, each with a task left unchecked
- **THEN** it passes, and the tree's specs and changes are as they were before it ran

### Requirement: The tools layer runs its tests all at once

The `flume:tools` task SHALL run its tests as many at once as libtest
takes on the host, never the share of the host's cores a sluice run is
handed, since its tests wait on the pinned tools' sessions and the
stand-in rather than on a processor; every other task SHALL keep that
share for its builds and tests (core.21).

#### Scenario: A gate run on a host that hands each run two cores

- **WHEN** sluice runs `flume:tools` with `SLUICE_JOBS` set to 2
- **THEN** cargo builds with two jobs and libtest runs the tests with no `RUST_TEST_THREADS`, as many at once as the host has processors

### Requirement: Each task that builds a binary builds it in its own folder

Each task that builds a binary of the workspace SHALL build it in a
target folder that no other such task uses. Thus no build of one task
writes the binary that the tests of another task run. `root:targets`
SHALL fail where two tasks build one binary in one
folder, and SHALL name the tasks and the folder (core.21).

#### Scenario: Two tasks build the flume binary in one folder

- **WHEN** `root:targets` reads a tree where `flume:test` and `flume:tools` set no `CARGO_TARGET_DIR`
- **THEN** it fails and names `flume:test`, `flume:tools` and the folder `target`

#### Scenario: A script that a task runs builds the binary

- **WHEN** `root:targets` reads a tree where a task runs a script that runs `cargo build -p flume`, and that task and `flume:test` set no `CARGO_TARGET_DIR`
- **THEN** it fails and names the two tasks

#### Scenario: The tree as it is

- **WHEN** `root:targets` reads the tree
- **THEN** it passes, and `flume:tools`, `flume:live`, `flume:cloud`, `plugin-claude:test` and `conformance:coverage` each build in a folder of their own under `target/`

### Requirement: The gate counts the calls to a remote

The tasks `conformance:calls` and `flume:calls` SHALL run the count of
the calls to a remote under load, over the fakes on the fake host's
clock and over real git with an `origin` that counts each
`upload-pack`, each in `target/calls`, each tagged `check-static`
beside `check-fast`. The count SHALL hold the reads, which ask the
host's fetcher nothing, and the acts, each of which asks it once
(`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The counts in the gate

- **WHEN** `moon run :#check-static` runs
- **THEN** it runs `conformance:calls` and `flume:calls`, and each passes: the reads with a count of 0, each act with one ask of the fetcher, the sluice fetcher with no call to `origin`, and the git fetcher with one call for the launches within one floor

### Requirement: The gate fences the files that run git's calls to a remote

The task `root:fence`, tagged `check-static` beside `check-fast`, SHALL
prove each rule of `.config/ast-grep/rules/git-remote-calls.yml` by its
cases, then fail, naming the file and the line, where a file the rules
do not list runs git's `fetch`, `ls-remote`, `pull` or `remote update`.
The rules SHALL list `crates/flume/src/git.rs`,
`crates/flume/tests/common/mod.rs` and `.github/workflows/sluice.yml`
alone (`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The pool's sign-head job

- **WHEN** `root:fence` reads `.github/workflows/sluice.yml`, whose job `sign-head` fetches the pull request's head it signs, on a runner and never on a host
- **THEN** the YAML rule's list holds the file, and the scan passes

#### Scenario: The tree as it is

- **WHEN** `root:fence` runs over the tree
- **THEN** each rule's cases pass, and the scan finds no call outside the files the rules list

#### Scenario: A call outside the fence

- **WHEN** a Rust file outside the list builds git's arguments as `["fetch", "origin"]`, or a shell script runs `git -C x pull`
- **THEN** `root:fence` fails, naming each file and line

#### Scenario: A rule with no case

- **WHEN** a rule has no cases, or a case names no rule
- **THEN** `root:fence` fails, naming the rules and the rules whose cases passed

### Requirement: Each test's git reaches only the remotes the tests make

Every git a test runs, flume's own among them, SHALL read the fence of
`tests/git-fence.gitconfig` as its global configuration: it SHALL reach
a repository under the tests' folder, by its path or by `file://`, and a
server on the loopback, and SHALL fail before it reaches any other
remote. The Rust tests' folder SHALL be the system's temporary folder,
and a shell test's its own scratch folder
(`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: A remote the test made

- **WHEN** a test's git lists a bare repository the test made, by its path and by `file://`
- **THEN** it reaches it

#### Scenario: A remote no test made

- **WHEN** a test's git lists GitHub by https and by ssh, an http address off the loopback, this checkout by its path and by `file://`, or a path that climbs with `..`
- **THEN** git refuses each, naming a transport not allowed
- **AND** flume's own fetch of GitHub, run in the test's process, is refused alike

### Requirement: A task that needs the devenv shell carries devenv

Each check-fast task that runs a tool, or reads a variable, that only
the devenv shell gives SHALL carry the tag `devenv` beside `check-fast`,
so it is known to run in a host's devenv shell and on no pool set up by
proto alone. `root:layers` SHALL
fail, naming the task, where a task carries `devenv` without
`check-fast`.

#### Scenario: The devenv tag

- **WHEN** `root:layers` reads every project's tasks
- **THEN** each task that carries `devenv` carries `check-fast` too
