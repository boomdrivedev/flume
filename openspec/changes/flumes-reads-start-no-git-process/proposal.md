# Proposal

## Why

On 2026-12-12 on deneb, flume host started about 3,200 git processes in 15 minutes, nearly all for reads, and took between half a core and more than one core of the host. Every read of a repository goes through `Git` in `crates/flume/src/git.rs`, which starts one `git` process for each question: a head, a file at a revision, a tree's paths, an ancestry, a worktree's status, the list of worktrees, a configuration value. Status, each settle, each wake and each offer ask many of these questions of each place, and flume host reads status again after each settle, at each event in its state folder and at each commit that a store takes.

The person accepted `flumes-reads-start-no-git-process@7eeb52773ee3`: flume reads the copy's refs and objects in its own process, and a read of status, a settle, a wake or an offer starts no git process. flume starts git only for an act that writes or for a call to a remote, and a read that reads git's state through a program that flume starts breaks the rule too (`sluice-host-alone-fetches-and-only-when-an-act-asks`, its point 9; `status-reads-each-fact-where-it-lives-and-changes-nothing`; `each-process-a-tool-starts-goes-through-weir-residents-child-call`).

## What Changes

- **flume reads a repository in its own process.** A reader opens the repository with gix, the library sluice host reads its repositories with (`sluice-host-reads-git-in-process-and-starts-git-only-to-reach-a-remote-or-change-the-repository`), at sluice's version. It reads refs and symbolic refs, a commit that a revision names, a file and the paths of a tree at a revision, ancestry and the commits between two revisions, the newest commit that touches a path, the repository's configuration and common folder, its worktrees with their locks, and a worktree's branch, head and the paths it holds beyond its commits.
- **Every read moves to the reader.** Git's history (`GitHistory`), the default branch, the origin's URL, a branch name's validity, the place profile's read of a place and its location, the change profile's read of a change and the checkout it writes for OpenSpec, the kinds profile's reads of kinds, the lock and the binding, the merge queue profile's reads of its policy and of a base as the copy holds it, and the command's own reads of its folder's repository. The change profile writes its checkout from the reader's blobs, so its `git archive` and its `tar` go.
- **An offer's decision reads its base from the copy.** flume host resolves an open offer's launch, with no write, at each run of its lead, and that resolution fetched the base. It reads the base as the host's copy holds it: where the merge queue lands it, else `origin/<base>` as the copy holds it, else the clone's own branch. The history gains that read of `origin/<base>`. A launch from a won take reads its base as a launch does. The conformance count `calls` adds a decision of the offers to each round.
- **A settle's forecast asks sluice host's socket.** A settle of a base place forecasts its branch onto its base, a read of git's state, by starting `sluice submit <base> --check --head <branch> --json`. The sluice profile asks sluice host's socket `forecast` in its place, as it asks `status` and `overview`, and starts no program. Where no sluice host answers, the forecast could not read, and the next settle asks again.
- **git runs only for an act or a call to a remote.** `Git` keeps only the calls that write or reach a remote: a worktree's add, remove and prune, a checkout's move, a branch's removal with the check of its changes against its base that the removal makes, a fetch and an `ls-remote`.
- **A test counts the git processes of the reads.** A new test over real git puts a counting `git` first on the path of its own process. 100 rounds of every read that status, a settle, a wake and an offer make of the real profiles and git's history, over a repository with bolts, a live place that holds uncommitted, untracked and locked work, a change and kinds, start no git process. An act in the same test starts git, so the count is shown to count.

## Capabilities

### New Capabilities

- `git-reads`: what flume reads of a repository in its own process, the reads that start no git process and read no git state through a program, and the acts and calls to a remote that start git.

### Modified Capabilities

- `history-and-host`: git's history, the default branch and the origin's URL read in flume's own process, never through a `git` process.
- `place-profile`: a place read in flume's own process, its branch, head, uncommitted and untracked paths and its lock, with no `git status` and no `git worktree list`.
- `launch-offers`: an offer's decision reads its base from the copy, with no call to a remote.
- `merge-queue-profile`: the forecast asked of sluice host's socket, starting no program.
- `seam-contracts`: `base_revision` is never an offer's decision, and the count of the calls under load decides the offers in each round.

## Impact

- `Cargo.toml`, `crates/flume/Cargo.toml` and `Cargo.lock`: gix, at the version and with the features sluice takes, and those status needs.
- `crates/flume/src/git.rs`: `Git` keeps the acts; the reader is new beside it.
- `crates/flume/src/host/history.rs`, `crates/flume/src/profiles/place/git_worktree/mod.rs`, `crates/flume/src/profiles/change/openspec/mod.rs`, `crates/flume/src/profiles/kinds/weir/mod.rs`, `crates/flume/src/profiles/merge_queue/sluice/mod.rs` and `crates/flume/src/commands/place.rs`: their reads through the reader.
- `crates/flume-seams/src/history.rs`, `crates/flume/src/host/history.rs` and `crates/flume-fakes/src/git.rs`: the history's `origin_held`.
- `crates/flume-core/src/launch.rs` and `offers.rs`: an offer's decision reads its base held.
- `crates/flume/src/profiles/merge_queue/sluice/mod.rs` and `ask.rs`: the forecast asked on sluice host's socket.
- `crates/flume-conformance/src/engine/calls.rs` and `launch_offers.rs`: the offers in the count, and the scenario of a decision that reads the copy.
- `crates/flume/tests/profiles/reads/main.rs` and its `[[test]]` in `crates/flume/Cargo.toml`: the count of the git processes, run by `flume:test` in the fast layer. The gate's tasks do not change.
- No JSON form, no store schema and no command changes. A read gives the answers it gave before.
