## MODIFIED Requirements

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

## ADDED Requirements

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
