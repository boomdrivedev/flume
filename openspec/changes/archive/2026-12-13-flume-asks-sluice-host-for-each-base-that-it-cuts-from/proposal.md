# Proposal

## Why

flume still calls the remote for itself at each act. A launch, a move of a standing role's checkout, a submit of a base place and a take each read their base through the sluice profile's `base_revision`, which runs `git fetch` of the base, or through the history's `origin_branch`, which runs `git fetch` and, where it fails, `git ls-remote --exit-code`. A launch in a copy that names no default branch runs a fetch of every branch of `origin` to record it. So on a host with sluice, flume host is a second fetcher of the host's clones, outside sluice host's floor, its backoff and its count.

`sluice-host-alone-fetches-and-only-when-an-act-asks@8b34f363a28c` makes sluice host each host's one fetcher, and has flume ask it by the head ask, its point 10. `a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin@5ee1ddbf7b03` and `a-place-is-a-worktree-on-its-own-branch-cut-from-its-bases-current-revision@3abca5e52f0b` read the base through that ask, and fetch for flume itself only on a host whose configuration turns sluice off, at a launch alone, one time in each floor. `a-host-fetches-only-for-an-act-even-under-load@19964faff924` asks flume's suite to count it: a launch makes 1 head ask and 0 calls of its own. sluice host answers the head ask from sluice 0.129.0, as `the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch` has it. This is unit 7 of that design, which unit 6, `flume-reads-the-copy-and-gives-its-age-in-every-read`, left for later.

## What Changes

- **The host's fetcher is a seam.** A new seam, the fetcher, reads the head of a branch on a remote now for an act, records a default branch that the copy lacks, and gives the age of each copy it keeps. The host's configuration names its profile, `[host] fetcher`, from the managed layer alone: `sluice` or `git`, `git` where unset.
- **The sluice fetcher asks sluice host.** It asks sluice host's socket the `refresh` of the branch on the remote, and reads the revision, that the remote lacks the branch, or the remote's refusal with the age of the copy. It records a default branch by a `refresh` of `origin`, at which sluice host sets `origin/HEAD`. It starts no git process.
- **The git fetcher fetches at a launch alone, one time in each floor.** At a launch, it makes one fetch of `origin` for every branch, pruned, that sets `origin/HEAD` where it is unset, unless a fetch began within the floor of 10 seconds, and keeps when the fetch began and ended in flume's state folder. A move, a submit and a take read the copy. It runs no `git ls-remote`.
- **The merge queue says where the base lives, and fetches nothing.** **BREAKING** for the merge queue seam: `base_revision`, which fetched, goes. `base_lives` takes its place and answers the remote the base lives on, the host's own branch, that the merge queue lands no such base, or why it cannot say, read from the copy with no call. The sluice profile runs no fetch.
- **Each act reads its base through the host's fetcher.** A launch, a move of a checkout, a submit of a base place and a take read the base where the merge queue says it lives, else at `origin`, through the fetcher. The history's `origin_branch` and `record_default_branch` go, with the git process that each started.
- **A launch never fails only because the copy names no default branch.** A launch asks the fetcher to record it, then reads it from the copy, and else takes the branch that the copy names, as an offer's decision does.
- **Status gives the age of the git fetcher's fetch.** A repository whose binding names no merge queue gives the copies that the host's fetcher keeps.
- **The gate counts the acts.** The counts over the fakes and over real git hold the acts as well as the reads: each act makes one head ask, and the reads make none. Over real git, the sluice fetcher makes no call to `origin`, and launches within one floor make one call through the git fetcher.
- **flume pins sluice 0.129.0**, the first release whose sluice host answers the `refresh` ask, and the module declares `host.fetcher`.

## Capabilities

### New Capabilities

- `fetcher-profile`: the host's fetcher and its two profiles, `sluice`, which asks sluice host's head ask, and `git`, which fetches at a launch alone, one time in each floor.

### Modified Capabilities

- `seam-contracts`: the fetcher among the seams, and the merge queue's `base_lives` in place of `base_revision`.
- `seam-fakes`: the fake fetcher.
- `merge-queue-profile`: the sluice profile says where a base lives and fetches nothing.
- `launching`: a place cut where its base lives through the host's fetcher, and the default branch recorded through it.
- `history-and-host`: the history makes no call to a remote. Its fetch of a branch at origin, its record of the default branch and the record's limit go to the git fetcher.
- `git-reads`: flume runs no `git ls-remote`, and fetches only through the git fetcher at a launch.
- `place-status`: the copies of a repository that binds no merge queue, from the host's fetcher.
- `host-configuration`: `[host] fetcher`, from the managed layer alone.
- `host-module`: the module declares `host.fetcher`.
- `the-gate`: the counts hold the acts and the git fetcher's floor.

## Impact

- `crates/flume-seams/src/fetcher.rs` (new), `merge_queue.rs`, `history.rs`, `resolver.rs`, `lib.rs`: the `Fetcher` seam, `HeadFor`, `RemoteHead`, `BaseLives`; `base_revision`, `origin_branch` and `record_default_branch` go.
- `crates/flume/src/profiles/fetcher/sluice/` and `crates/flume/src/profiles/fetcher/git/` (new); `crates/flume/src/profiles/merge_queue/sluice/mod.rs` and `ask.rs`: the `refresh` ask, `base_lives`; `crates/flume/src/profiles.rs`: the fetcher that the host names, given to the core.
- `crates/flume/src/git.rs`: one fetch of `origin` for every branch, pruned, which the git fetcher runs; `fetch_branch`, `remote_holds` and `record_default_branch` go. `crates/flume/src/host/history.rs`: no call to a remote. `crates/flume/src/host/config.rs`: `[host] fetcher`. `crates/flume/src/commands/place.rs`: a launch's default base through the host's fetcher.
- `crates/flume-core/src/launch.rs`, `base.rs`, `standing_role.rs`, `take.rs`, `submit.rs`, `repository.rs`, `status.rs`, `lib.rs`: each act's base through the fetcher, the default branch, status's copies, `Engine::with_fetcher`.
- `crates/flume-fakes/src/fetcher.rs` (new), `merge_queue.rs`, `git.rs`, `resolver.rs`; `crates/flume-conformance/src/engine/`: the fake fetcher, the scenarios and the counts.
- `crates/flume/tests/profiles/calls/main.rs`, `crates/flume/tests/common/`, `crates/flume/tests/profiles/tools/merge_queue_sluice.rs`: the counts over real git and the sluice profile against the pinned sluice.
- `devenv.nix`: sluice 0.129.0. `nix/modules/options.nix`, `nix/tests/`: `host.fetcher`.
- A host turns the sluice fetcher on with `[host] fetcher = "sluice"` in its managed layer, once its sluice host is 0.129.0 or newer. Until it does, flume fetches for itself at a launch alone. No store schema changes, and status's JSON gains no field.
