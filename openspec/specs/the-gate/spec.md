# the-gate Specification

## Purpose
The checks a change to flume is held to and how they run: the commit
hooks, treefmt, the root project and each crate's and part's moon
project, the tools the tree pins, the layers `check-fast`, `check-tools`
and `check-live` and the branches that require each, and CI.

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

### Requirement: Three layers, the gate and CI

The checks SHALL be tagged `check-fast`, `check-tools` or `check-live`,
and each format, lint, typecheck, schema-generated, fence and calls task
`check-static` beside its layer's tag. `.config/sluice.toml` SHALL
require `#check-static` and `#check-fast` of every branch, under the
sandboxed executor, and SHALL require no other tag: `check-tools` and
`check-live` run in no gate (`each-gate-requires-the-layers-that-the-changes-risk-tier-asks-for`). CI SHALL run `:#check-fast` on Linux and macOS, less the `devenv`
tasks (`a-host-fetches-only-for-an-act-even-under-load`; core.21,
core.22).

#### Scenario: The layers each task is in

- **WHEN** `root:layers` reads every project's tasks
- **THEN** every task carries exactly one of the three layer tags, or none with a comment saying why the gate cannot run it
- **AND** each task named `format`, `lint`, `typecheck`, `schema-generated`, `fence` or `calls` carries `check-static` beside a layer tag, and no other task carries it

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

### Requirement: The commit hooks take a commit git revert wrote as CI does

The commit-msg hook SHALL take a message `git revert` wrote, its first
line starting `Revert "`, as CI's conventional check skips the commit by
`convco check --ignore-reverts`, and SHALL hand every other message to
convco, so a session and CI hold a commit to one rule (core.22).

#### Scenario: A revert committed after `--no-commit`

- **WHEN** `root:hooks` commits in its fresh worktree a revert `git revert --no-commit` prepared, with the message git wrote, and then a message with no type
- **THEN** convco passes the revert, which is committed, and refuses the message with no type

### Requirement: The flake is a project of its own

The flake SHALL be the moon project `nix`, at `nix/`, listed in
`.moon/workspace.yml` with `language: 'nix'`. Its `format`, `lint`,
`typecheck` and `test` tasks SHALL be in the check-fast layer. Its
`build` task SHALL be in no layer, with a comment above it saying the
gate's sandbox denies the daemon and the network it needs (core.21).

#### Scenario: The build task's layer

- **WHEN** `root:layers` reads the `nix` project's tasks
- **THEN** `format`, `lint`, `typecheck` and `test` each carry `check-fast`, and `build` carries none with a comment above it saying why the gate cannot run it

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

### Requirement: CI builds the flake's package

CI SHALL run `nix:build` and `nix:test` in the devenv shell on Linux and
macOS for each pull request and each push to main, in the job `flake`,
which installs Nix because it builds flume's package, so a package that
no longer builds fails before a release carries it
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`).

#### Scenario: The workflow's build job

- **WHEN** `nix:test` reads `.github/workflows/ci.yml`
- **THEN** a job `flake` runs on `ubuntu-latest` and `macos-latest` on each pull request and each push to main, and its step runs `devenv shell -- moon run nix:build nix:test`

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

### Requirement: CI's conventional check runs the hook's convco

CI's conventional check SHALL run `convco check --ignore-reverts` with
convco's own release for Linux at the version of the convco the
commit-msg hook runs, which `devenv.nix` names as `convcoVersion` and
asserts against the hook's package. The job SHALL check the release's
archive by its SHA-256 before it runs it, and SHALL install no Nix, so a
session and CI hold a commit to one convco (core.22).

#### Scenario: The workflow's conventional job

- **WHEN** `nix:test` reads `.github/workflows/ci.yml`
- **THEN** the job `conventional` downloads `convco-ubuntu.zip` of convco's release at the version the workflow names, checks its SHA-256 against the digest the workflow names before it unpacks it, and runs `convco check --ignore-reverts` from it
- **AND** no line of the job runs `nix` or names `cachix`

#### Scenario: The workflow's convco is the hook's

- **WHEN** `nix:test` reads the version of convco that `.github/workflows/ci.yml` names and the `convcoVersion` of `devenv.nix`
- **THEN** the two are one version
- **AND** where the workflow names another version, the case fails and names convco and the two versions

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

### Requirement: CI tries a download GitHub turns away again

CI SHALL run each step that downloads from GitHub, the flake job's
devenv shell, the fast job's moon and convco's release, through
`try-again.sh`. `try-again.sh` SHALL run its
command again where it fails and the last lines of its output say HTTP
429 or a 5xx, or GitHub's rate limit, up to three runs in all, pausing a
minute before the second and two before the third, and SHALL exit with
the command's own status at once on any other failure and on the third
refusal.

#### Scenario: A download GitHub turned away once

- **WHEN** `root:try-again` runs `try-again.sh` over a stand-in whose first run fails saying nix's `HTTP error 429` and GitHub's "rate-limited", and whose second passes
- **THEN** the stand-in runs twice, `try-again.sh` pauses 60 seconds between, says it was turned away at run 1 of 3, and exits 0

#### Scenario: A download GitHub turned away at every run

- **WHEN** `root:try-again` runs `try-again.sh` over a stand-in that fails each run with status 7 saying GitHub's "API rate limit exceeded"
- **THEN** the stand-in runs three times, `try-again.sh` pauses 60 and then 120 seconds, says it was turned away at each of 3 runs, and exits 7

#### Scenario: A failure that is no refusal

- **WHEN** `root:try-again` runs `try-again.sh` over a stand-in that fails a check, one that fails with GitHub's `HTTP error 403` and no rate limit, and one that fails a check forty lines after a refusal nix tried again
- **THEN** each stand-in runs once, `try-again.sh` pauses not at all, and exits with the stand-in's status

#### Scenario: The workflow's downloads from GitHub

- **WHEN** `nix:test` reads `.github/workflows/ci.yml`
- **THEN** the step of the job `flake` that enters the devenv shell, the job `fast`'s step that picks its targets, whose moon fetches its toolchain plugins, and its step that runs moon over them, whose cargo fetches the crates of weir, and the step of the job `conventional` that downloads convco each run through `sh try-again.sh`, and the workflow holds no job `version`, `binaries` or `release`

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
The rules SHALL list `crates/flume/src/git.rs` and
`crates/flume/tests/common/mod.rs` alone
(`a-host-fetches-only-for-an-act-even-under-load`).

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

### Requirement: CI's fast job installs no Nix

CI's job `fast` SHALL run on Linux and macOS for each pull request and
each push to main with no Nix and no devenv shell. It SHALL take Rust's
toolchain by rustup from `rust-toolchain.toml`, moon and Rust by proto
from `.prototools`, and Node.js and OpenSpec at the versions `devenv.nix`
pins, and SHALL run every check-fast task but those tagged `devenv`
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`,
`tools-at-their-pinned-versions`).

#### Scenario: The workflow's fast job

- **WHEN** `nix:test` reads `.github/workflows/ci.yml`
- **THEN** the job `fast` runs on `ubuntu-latest` and `macos-latest`, runs `rustup toolchain install`, takes `moonrepo/setup-toolchain` with `auto-install: true`, takes `actions/setup-node`, installs `@fission-ai/openspec` with npm, runs `sh fast-targets.sh "$RUNNER_TEMP/fast-targets"`, and runs `moon run` over those targets by `xargs`, in that order
- **AND** no line of its shell runs `moon run` with `--query`

#### Scenario: The fast job's Node.js and OpenSpec are devenv.nix's

- **WHEN** `nix:test` reads the versions of Node.js and OpenSpec that `.github/workflows/ci.yml` names and the `nodeVersion` and `openspecVersion` of `devenv.nix`
- **THEN** each pair is one version
- **AND** where the workflow names another version of either, the case fails and names the tool and the two versions

#### Scenario: The fast job's proto is devenv.nix's

- **WHEN** `nix:test` reads the version of proto that `.moon/toolchains.yml` names, which `moonrepo/setup-toolchain` installs in the job `fast`, and the `version` of the proto that `devenv.nix` builds
- **THEN** the two are one version
- **AND** where `.moon/toolchains.yml` names another version, the case fails and names proto and the two versions

### Requirement: Only CI's flake job installs Nix

No job of `.github/workflows/ci.yml` but `flake`, which builds flume's
package, SHALL install Nix, take a Nix binary cache, or run `nix` or
`devenv`
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`).

#### Scenario: The workflow as it is

- **WHEN** `nix:test` reads every job of `.github/workflows/ci.yml` but `flake`, its comments left out
- **THEN** no line names `cachix/` or `install-nix`, and none runs `nix` or `devenv` as a command

#### Scenario: A job that installs Nix

- **WHEN** `nix:test` reads a copy of `.github/workflows/ci.yml` whose job `fast` takes `cachix/install-nix-action` and runs `devenv shell`
- **THEN** the case fails and names the job `fast`

### Requirement: A task that needs the devenv shell carries devenv

Each check-fast task that runs a tool, or reads a variable, that only
the devenv shell gives SHALL carry the tag `devenv` beside `check-fast`,
so CI's fast job leaves it to a host's devenv shell. `root:layers` SHALL
fail, naming the task, where a task carries `devenv` without
`check-fast`.

#### Scenario: The devenv tag

- **WHEN** `root:layers` reads every project's tasks
- **THEN** each task that carries `devenv` carries `check-fast` too

### Requirement: CI's fast job runs the tasks moon query tasks picks

CI's job `fast` SHALL run the targets that `fast-targets.sh` picks by
`moon query tasks 'taskTag=check-fast && taskTag!=devenv'`, never by
`moon run`'s `--query`, which picks projects and runs a project's task
tagged `devenv` beside its others. `root:fast-targets` SHALL fail where
the pick holds a task tagged `devenv` or leaves out another check-fast
task
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).

#### Scenario: Two projects, a task tagged devenv in one

- **WHEN** `root:fast-targets` runs `fast-targets.sh` over a scratch workspace whose project `one` holds `shell`, tagged `check-fast` and `devenv`, and `plain`, tagged `check-fast`, and whose project `two` holds `plain`, tagged `check-fast`, and `tools`, tagged `check-tools`
- **THEN** the pick is `one:plain` and `two:plain` and no other
- **AND** given a file, it writes those targets there and says it wrote 2

#### Scenario: No task to pick

- **WHEN** `root:fast-targets` runs `fast-targets.sh` over a scratch workspace whose one check-fast task carries `devenv`
- **THEN** it fails, saying it picks no task

#### Scenario: The tree's pick

- **WHEN** `root:fast-targets` runs `fast-targets.sh` over the tree
- **THEN** the pick holds each task that `moon query tasks` gives tagged `check-fast` and not `devenv`, and no other
- **AND** where it holds a task tagged `devenv`, or leaves one of those tasks out, the check fails and names each

#### Scenario: A fast job that picks its tasks with moon run's --query

- **WHEN** `nix:test` reads a copy of `.github/workflows/ci.yml` whose job `fast` runs `sh try-again.sh moon run ':#check-fast' --query 'taskTag!=devenv'` in place of its two steps
- **THEN** the case finds that line as running `moon run` with `--query`
