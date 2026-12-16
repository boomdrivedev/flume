# Proposal

## Why

Two of the three jobs of `.github/workflows/ci.yml` install Nix on a GitHub-hosted runner and build nothing with it. The job `fast` installs Nix, takes devenv's cache, adds devenv and runs `:#check-fast` in the devenv shell. The job `conventional` installs Nix to run convco from the nixpkgs that `devenv.lock` pins. A checks job that installs Nix, or enters a shell that Nix builds, breaks `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`. So these two jobs get their tools without Nix, and only the job `flake`, which builds flume's package, keeps Nix.

## What Changes

- The job `fast` installs no Nix and enters no devenv shell. It takes Rust's toolchain from `rust-toolchain.toml` by the runner's rustup, then moon and Rust from `.prototools` by proto, through moon's own action `moonrepo/setup-toolchain`, which reads proto's version from `.moon/toolchains.yml`. It takes Node.js by `actions/setup-node` and OpenSpec from npm, each at the version that `devenv.nix` pins.
- The job `fast` runs every check-fast task but those tagged `devenv`: `moon run ':#check-fast' --query 'taskTag!=devenv'`, through `try-again.sh`.
- A new task tag, `devenv`, marks each check-fast task that runs a tool or reads a variable that only the devenv shell gives: treefmt, cargo-deny, ast-grep, Allium, Claude Code, TypeScript, shellcheck, nix and its tools, devenv's commit hooks, and the flake's inputs and the site's packages that the shell fetches. Those tasks run on a host in the devenv shell, as the layer always runs, and the gate runs each of them tagged `check-static`. `root:layers` fails a task that carries `devenv` without `check-fast`.
- The job `conventional` installs no Nix. It downloads convco's own release for Linux at the version of the hook's convco, checks the archive's SHA-256, and runs `convco check --ignore-reverts` as before. `devenv.nix` names that version, `convcoVersion`, and asserts it against the hook's package.
- `devenv.nix` names `nodeVersion`, the Node.js that its OpenSpec runs under, and asserts it.
- The job `flake` keeps Nix, because it builds flume's package. It runs `nix:test` beside `nix:build` in the devenv shell, since the fast job no longer runs the nix project's tasks.
- `nix:test` holds the new workflow: no job but `flake` installs Nix or names devenv, the fast job's steps and command, and the workflow's versions of Node.js, OpenSpec and convco equal to `devenv.nix`'s.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: CI's fast job runs the check-fast layer, less the tasks tagged `devenv`, with no Nix. Its conventional check runs convco's own release at the hook's version. Its flake job builds the package and runs `nix:test`, and it alone installs Nix. Its downloads from GitHub run through `try-again.sh`. `root:layers` holds the tag `devenv` beside `check-fast`.

## Impact

- `.github/workflows/ci.yml`: its head comment, and the steps of the jobs `fast`, `flake` and `conventional`.
- `devenv.nix`: `nodeVersion` and `convcoVersion`, each asserted.
- `moon.yml`, `models/moon.yml`, `nix/moon.yml`, `plugins/claude/moon.yml`, `plugins/herdr/moon.yml` and `site/moon.yml`: the tag `devenv` on the tasks that need the shell.
- `check-layers.sh`: the tag `devenv` stands only beside `check-fast`.
- `nix/tests/workflow.nix`: the workflow's new shape.
- `.moon/workspace.yml` and `CLAUDE.md`: what CI runs of the fast layer.
- Boom: the decision `flumes-fast-job-takes-protos-pins-and-openspec-and-installs-no-nix`, and a new version of `flumes-crates-take-bindgens-libclang-from-nixpkgs-through-one-list` in which CI's fast job takes the runner's libclang, each proposed with this change.
- Unchanged: `.config/sluice.toml` and the gate, `.github/workflows/pages.yml`, `.github/workflows/release.yml`, `.prototools`, `.moon/toolchains.yml`, `rust-toolchain.toml`, and each task's command.
