# Proposal

## Why

flume v0.52.0 refuses a launch where the host's copy of a repository names no default branch of `origin`: no `refs/remotes/origin/HEAD`. A repository made by `git init` and a push has `origin` and its branches, and no `origin/HEAD`, since only a clone or a fetch with the remote's own refspec sets it. So `flume launch` in it is refused before any fetch, at the read of the binding at the default branch, and a launch naming no base is refused before that, at the default base. The clones under a host's root made by `git init --bare` and a remote lack it the same way, so an offer of their repository and a wake of a role in it are refused too.

`sluice-host-alone-fetches-and-only-when-an-act-asks` (point 10) rules that where flume fetches for itself at a launch, that fetch also sets `origin/HEAD` where it is unset, and that a launch never fails only because the copy names no default branch. `a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin` makes the launch the act that reads the base from a fetch. Reads keep the copy and make no call (`a-host-fetches-only-for-an-act-even-under-load`).

## What Changes

- **A launch's fetch records origin's default branch.** Where the repository has `origin` and the copy names no default branch of it, a launch makes one fetch of `origin` with the remote's own refspec, which records `refs/remotes/origin/HEAD` in the copy. It makes it before the binding's read, before its default base where it names none, and before every other read of the default branch. Where the copy names one, a launch makes no such fetch.
- **Every launch reads the default branch this way.** `flume launch` naming no base, a launch naming a base, a host's decision of an offer and its launch, a wake of a role that names no base, and a standing role's checkouts.
- **A later read finds the branch with no call.** Status, the binding's read, a settle and a wake read `origin/HEAD` from the copy, as the launch's fetch left it.
- **A refusal names the command that records it.** Where the fetch fails, as with `origin` out of reach, or records no default branch, the launch is refused, nothing made. Its words give git's words and the command that records the default branch in the copy with no call to the remote, `git -C <git directory> remote set-head origin <branch>`. The words of every read that finds no default branch name the same command.
- **The calls are counted.** The count of the calls to a remote counts the launch's fetch of the default branch. A launch over a copy that names one makes no such call, and 100 reads after the launch that recorded it make none.

## Capabilities

### New Capabilities

### Modified Capabilities

- `history-and-host`: the default branch's words name the command that records it, and the launch's fetch that records it, through git.
- `launching`: every launch records the default branch that the copy lacks before it reads the binding or its default base, and is refused naming the command where it cannot.
- `command-line`: `flume launch` naming no base in a repository made by `git init` and a push is cut from origin's default branch.
- `seam-contracts`: git's history gives the launch's fetch that records the default branch, and the count of the calls counts it.

## Impact

- `crates/flume-seams/src/history.rs`: `History::record_default_branch`.
- `crates/flume/src/git.rs`: the fetch of `origin` that records `origin/HEAD`, and the words of `default_branch` naming `git remote set-head`.
- `crates/flume/src/host/history.rs`: `GitHistory::record_default_branch`.
- `crates/flume/src/commands/place.rs`: `default_base` records the default branch where the copy lacks it.
- `crates/flume-core/src/launch.rs`, `offers.rs`, `wake.rs`, `standing_role.rs`: one engine read of a launch's default branch, recording it where the copy lacks it.
- `crates/flume-fakes/src/git.rs`: a copy that names no default branch of `origin`, and the fake's record.
- `crates/flume-conformance`: the history scenario, the engine's scenarios of a launch over such a copy, and the count of the calls.
- `crates/flume/tests`: the history scenario over git, `flume launch` over a repository made by `git init` and a push, and the count over real git.
- `site/src/content/docs/reference/configuration.md`: the default branch read from the copy and recorded by a launch.
- No JSON field, no store schema and no command changes.
