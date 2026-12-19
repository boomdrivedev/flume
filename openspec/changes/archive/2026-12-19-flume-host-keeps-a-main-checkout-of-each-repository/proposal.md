# Proposal

## Why

A host has no runner (`a-host-has-no-runner`), and the runner keeps each repository's main checkout and each drive's VS Code workspace. The person decided that flume host keeps them (`flume-host-keeps-a-main-checkout-of-each-repository@05a6ee26be2f`; `one-live-place-for-each-repository-kind-and-name@96bd66e9aee7`: a main checkout is no place; `flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked@851472c51ad8`). The switch that stops a host's runner needs this first.

The person's words for this unit, 2026-12-18: move the runner's working code, and do not write it again. boomdrive's `crates/boomdrive` does the job, and its tests pin its cases.

## What Changes

- **The runner's code comes to flume as it is, tests with it.** `view.rs`, `lacks.rs` and `code_workspace.rs` move under `crates/flume/src/host/checkouts/`, with their unit tests, and the four test files move to `crates/flume/tests/`. A name changes only where it says the runner.
- **flume's own reads, paths and tick.** flume host reads the drives and their registered repositories from each account's `host.toml` through flume's own reading. It reads each clone at `<clones>/<owner>/<name>/<name>.git` under `[host] clones` in its own process, and starts git only to write (`flumes-reads-start-no-git-process`). It keeps each checkout at `<main_checkouts>/<owner>/<name>` under a new key, `[host] main_checkouts`. A task of flume host keeps them at its start and each minute, in place of the runner's pass. flume host fetches nothing: it reads each clone as sluice host fetched it (`sluice-host-alone-fetches-and-only-when-an-act-asks`).
- **Where the decision differs from the runner, flume follows the decision.** Each change is named in its commit with its test:
  - A checkout that flume host leaves is named with what it holds: the branch it is on, its changes, its commits that GitHub lacks, or that someone moved it.
  - flume host removes the checkout of a repository that leaves the drives once the checkout itself holds nothing that GitHub lacks. A branch or a place of the clone does not hold the checkout. flume host removes no clone.
  - The host's own `host.toml` asks for the workspaces, with `[workspaces] vscode = true`, in place of the runner's own `code_workspaces`.
- **What stays with the runner.** The clone's own keeping stays with the runner: its clone, fetch, HEAD, pack and removal, and the drain of a clone that a launch holds. Those cases of the four test files do not come over. boomdrive's copies go when the runner goes, in crew-drops-the-runner's switch, not in this change.
- **Off until named.** A host whose configuration names no `[host] main_checkouts`, or no `[host] clones`, keeps no checkout and no workspace. So no host changes until its configuration names the root.

## Capabilities

### New Capabilities

- `main-checkouts`: flume host's main checkout of each repository of each drive that host.toml names: where it stands, when flume host makes, moves, leaves and removes it, what it records in the clone, and what it says.
- `drive-workspaces`: each drive's VS Code workspace beside the main checkouts, where the host's own host.toml asks: its file, its folders, what is kept of the file, and when a drive's workspace goes.

### Modified Capabilities

- `host-configuration`: the managed layer names the root of the host's main checkouts, `[host] main_checkouts`.
- `git-reads`: a keep of the main checkouts reads in flume's own process, and git starts only for a checkout's make, move, record and removal.
- `host-module`: `settings` declares `host.main_checkouts`.

## Impact

- `crates/flume/src/host/checkouts/`: new, `mod.rs` (the keep, from the runner's `pass.rs`), `view.rs`, `lacks.rs`, `code_workspace.rs` and `drives.rs`.
- `crates/flume/src/host/clones.rs`: each clone under the root, found by its folders.
- `crates/flume/src/host/attach.rs` and `host/socket.rs`: each drive of the accounts' files with its registered repositories, from the reading that the socket already uses.
- `crates/flume/src/host/config.rs`: `[host] main_checkouts`.
- `crates/flume/src/git.rs`: the reads and writes that a checkout needs.
- `crates/flume/src/resident.rs` and `host/mod.rs`: the keeper of the checkouts, as a task of flume host.
- `crates/flume/tests/`: `views.rs`, `dropped.rs`, `code_workspaces.rs` and `drive_workspaces.rs`, and the checkouts' scratch host in `tests/common/checkouts.rs`; the `reads` test and `profiles`' `the_modules_files_read_whole`.
- `crates/flume/Cargo.toml`: `proptest` and `tempfile` for the tests, which the runner's tests take.
- `nix/modules/options.nix` and `nix/tests/`: `host.main_checkouts`.
- `site/src/content/docs/reference/`: `configuration.md`, `commands.md` and `state.md`.
- No change to flume's store, its events, a seam or a place. boomdrive is not changed.
