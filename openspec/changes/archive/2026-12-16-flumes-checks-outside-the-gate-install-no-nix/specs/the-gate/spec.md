## MODIFIED Requirements

### Requirement: Three layers, the gate and CI

The checks SHALL be tagged `check-fast`, `check-tools` or `check-live`,
and each format, lint, typecheck, schema-generated, fence and calls task
`check-static` beside its layer's tag. `.config/sluice.toml` SHALL
require `#check-static` alone of every branch, under the sandboxed
executor, so the one test a gate runs is the count of the calls to a
remote. CI SHALL run `:#check-fast` on Linux and macOS, less the `devenv`
tasks (`a-host-fetches-only-for-an-act-even-under-load`; core.21,
core.22).

#### Scenario: The layers each task is in

- **WHEN** `root:layers` reads every project's tasks
- **THEN** every task carries exactly one of the three layer tags, or none with a comment saying why the gate cannot run it
- **AND** each task named `format`, `lint`, `typecheck`, `schema-generated`, `fence` or `calls` carries `check-static` beside a layer tag, and no other task carries it

#### Scenario: flume's policy

- **WHEN** `root:layers` reads `.config/sluice.toml`
- **THEN** `[branches."bolt/*"]` and `[branches.main]` each require `#check-static` and nothing else

### Requirement: CI builds the flake's package

CI SHALL run `nix:build` and `nix:test` in the devenv shell on Linux and
macOS for each pull request and each push to main, in the job `flake`,
which installs Nix because it builds flume's package, so a package that
no longer builds fails before a release carries it
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`).

#### Scenario: The workflow's build job

- **WHEN** `nix:test` reads `.github/workflows/ci.yml`
- **THEN** a job `flake` runs on `ubuntu-latest` and `macos-latest` on each pull request and each push to main, and its step runs `devenv shell -- moon run nix:build nix:test`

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
- **THEN** the step of the job `flake` that enters the devenv shell, the step of the job `fast` that runs moon, whose cargo fetches the crates of weir, and the step of the job `conventional` that downloads convco each run through `sh try-again.sh`, and the workflow holds no job `version`, `binaries` or `release`

## ADDED Requirements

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
- **THEN** the job `fast` runs on `ubuntu-latest` and `macos-latest`, runs `rustup toolchain install`, takes `moonrepo/setup-toolchain` with `auto-install: true`, takes `actions/setup-node`, installs `@fission-ai/openspec` with npm, and runs `moon run ':#check-fast' --query 'taskTag!=devenv'`

#### Scenario: The fast job's Node.js and OpenSpec are devenv.nix's

- **WHEN** `nix:test` reads the versions of Node.js and OpenSpec that `.github/workflows/ci.yml` names and the `nodeVersion` and `openspecVersion` of `devenv.nix`
- **THEN** each pair is one version
- **AND** where the workflow names another version of either, the case fails and names the tool and the two versions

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
