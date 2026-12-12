# Design

## Context

`flume-reads-the-copy-and-gives-its-age-in-every-read` made `Git::default_branch` read `refs/remotes/origin/HEAD` from the copy alone, with no `git ls-remote` and no fetch. Where the ref is unset it gives none, with git's words, which a wake, a standing role's checkout and an offer give after their own (`offers-read-the-copy-and-status-asks-each-overview-once`). flume reads the default branch at five points, all before the launch's one fetch, `History::origin_branch` in `Engine::base_now`:

| Point | Where | What fails today with no `origin/HEAD` |
|---|---|---|
| `flume launch` naming no base | `commands::place::default_base` | the launch, "names no default branch" |
| every launch's binding | `Engine::resolve_launch` → `Kinds::read_binding` → `binding_held` | the launch, "the binding could not be read" |
| an offer naming no base | `Engine::offered_launch` | the offer's decision and its take |
| a role's wake naming no base | `wake.rs`, the role's base | the wake |
| a standing role's checkouts | `Engine::checkouts_of` | the wake |

A repository made by `git init` and a push has `origin` and `refs/remotes/origin/<branch>`, and no `origin/HEAD`. So does a clone under the host's root made by `git init --bare` and a remote.

git 2.54 and 2.55, on deneb, set `origin/HEAD` where it is unset only at a fetch that takes the remote's own configured refspec (`remote.origin.followRemoteHEAD`, `create` by default since git 2.48). A fetch that names its refspec on the command line, as `Git::fetch_branch` does, never sets it. `git remote set-head origin --auto` sets it with a call of its own, and only where the tracking ref of the remote's default branch already stands. `git remote set-head origin <branch>` sets it with no call.

The claims this design rests on:

- `sluice-host-alone-fetches-and-only-when-an-act-asks`, point 10: where flume fetches for itself at a launch, that fetch also sets the ref where it is unset, and a launch never fails only because the copy names no default branch. Point 9: reads never fetch.
- `a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin`: a launch is the act that reads its base from a fetch.
- `a-host-fetches-only-for-an-act-even-under-load`: the suite counts the calls to a remote, and reads make none.
- `a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch` and `status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing`: the binding is read at the default branch, and status fetches nothing for it.
- `flumes-git-calls-go-through-weir-residents-child-call`: each git process goes through `Git`'s one call path.
- `code-outside-a-profile-names-no-tool`: git is no tool a profile chooses, so `crates/flume/src/git.rs` names it.

## Goals / Non-Goals

**Goals:**

- Every launch, of each of the five points, records origin's default branch where the copy lacks it, with one call, before it reads the binding or a base.
- A read after it finds the branch in the copy with no call.
- A refusal where the record cannot be made names the command that records the default branch with no call.

**Non-Goals:**

- The head ask of sluice host, and a launch that makes no fetch of its own on a host with sluice. Until flume asks sluice host for the head, every launch is one where flume fetches for itself, and so records the default branch itself.
- The floor of flume's own fetch at a launch, and the age of that fetch in status.
- Status, settles, wakes that launch nothing, and the binding's read: they keep reading the copy, and never record.

## Decisions

1. **The record is one fetch of every branch that sets `origin/HEAD`.** `Git::record_default_branch` in `crates/flume/src/git.rs` runs `git -c remote.origin.followRemoteHEAD=create -c remote.origin.fetch=+refs/heads/*:refs/remotes/origin/* fetch --quiet origin`, then reads `default_branch` from the copy. Like every git call, it runs through the command's child call, and as a call to a remote it runs for weir-bounded's `TRY_FOR` at most (`each-process-a-tool-starts-goes-through-weir-residents-child-call`, `weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`). The fetch adds the standard refspec for this one call, so a copy whose own refspec names one branch, or none, as a `git clone --bare` holds, records it too. `create` sets the ref only where it is unset and never moves it, whatever the repository's own setting. One call fetches each branch, as sluice host's fetch of a repository does.
   - Not taken: `git ls-remote --symref origin HEAD` and then a fetch of that branch, which is two calls, and the `ls-remote` that flooded GitHub on 2026-12-12.
   - Not taken: `git remote set-head origin --auto` after the fetch of the base. It is a second call, and it fails where the default branch's tracking ref is not yet in the copy.
   - Not taken: the fetch of the base alone, `+refs/heads/<base>:refs/remotes/origin/<base>`, which never sets `origin/HEAD`, and which a launch naming no base cannot name.
2. **Its refusal names the command that records it with no call.** Where the fetch fails, the record is refused with git's words. Where it answers and sets no `origin/HEAD`, as a remote with no branch, or a git older than 2.48, it is refused saying so. Each refusal ends with the command `git -C <git directory> remote set-head origin <branch>`, the git directory the common one, the one that works for a bare repository and beside worktrees alike. `Git::default_branch`'s own words, where the copy names none, name the same command, so the binding's read and status name it too.
3. **`History::record_default_branch(repository) -> Result<String, String>`.** Git's history gains the record beside `origin_branch`. `GitHistory` runs it in the repository's common git directory, as `default_branch` reads there. It makes its call whenever it is asked, and the core asks only where `default_branch` gives none, so its log line is a call. A repository with no `origin` makes no call and is refused with `default_branch`'s words.
4. **One engine read of a launch's default branch.** `Engine::launch_default_branch(repository)` in `crates/flume-core` gives `History::default_branch` where it gives one, and `History::record_default_branch` otherwise. `resolve_launch` calls it before `read_binding`, and refuses the launch as a lack of the repository, nothing made. `offered_launch`, the role's base in `wake.rs` and `checkouts_of` call it in place of `default_branch`. `refused_take` keeps `default_branch`: it only names a base for a launch already refused.
5. **The binary's default base records it the same way.** `commands::place::default_base(repository, calls)` reads the `default_branch` of a `GitHistory` over the command's child call and, where it gives none, its `record_default_branch`, so `flume launch` and the MCP `launch` naming no base pass the core a base. The core's own read then finds the branch with no call.
6. **An offer's decision records it too.** `offer_resolves` runs `offered_launch` and `resolve_launch` with no write, before the host takes a lease, and reads the offer's base as the host's copy holds it, with no call (`Resolving::Offered`). It reads the binding at the default branch, so where the copy names none it records it through `launch_default_branch`: the one call a decision makes, once for each copy, since the ref it sets stands, and the take's launch then finds it with no call. Without it, a host whose copy lacks `origin/HEAD` declines each offer of the repository that names no base, and the launch fails only because the copy names no default branch, which point 10 rules out.
   - Not taken: a decision that reads the copy alone and declines, naming the command that records the branch. It makes no call, and the offer waits on a person's command.
   - Not taken: a decision that takes the offer unchecked where the copy names no default branch, leaving the record to the take's launch. It makes no call, and lets the host take a kind it cannot run, against `a-launch-is-offered-only-to-hosts-that-can-take-it`.
7. **The fake history models a copy that lacks the ref.** `FakeGit::default_unrecorded(repository)` makes the copy name no default branch of `origin`, giving the repository an `origin` where it has none. `FakeHistory::default_branch` gives none for it. `FakeHistory::record_default_branch` logs `record_default_branch <repository>` and records the made default branch, or is refused with the reason `origin_fails` gave and the command. The history harness gains `default_unrecorded`, which over git deletes `origin/HEAD` where it stands.
8. **The count counts the record.** `calls::remote_calls` adds the log's `record_default_branch` lines. A new `calls` scenario launches a fix over a copy with no default branch, runs 100 rounds of settles and statuses, and launches a second fix: one call. Over real git, a test in `crates/flume/tests/profiles/calls/main.rs` counts the record's one `upload-pack`, then 100 reads of the default branch and the binding with none. Both run in `conformance:calls` and `flume:calls`, the gate's count.

## Risks / Trade-offs

- [The record fetches every branch of `origin`, once for each copy that lacks `origin/HEAD`.] → It runs once: the ref it sets stands, and no launch records again. sluice host's own fetch of a repository takes every branch too.
- [A git older than 2.48 sets no `origin/HEAD` at the fetch.] → The launch is refused naming `git remote set-head origin <branch>`, which records it with no call. Once run, every launch goes on. deneb runs git 2.54, and the devenv shell git 2.55.
- [Where `origin` stays out of reach, each decision of an offer of a repository whose copy lacks `origin/HEAD` makes a call until it answers, which `a-host-fetches-only-for-an-act-even-under-load` counts as a call no act needs.] → This departs from that claim for such a copy alone, since point 10 of `sluice-host-alone-fetches-and-only-when-an-act-asks` rules that a launch never fails only because the copy names no default branch. The refusal names the command that records the branch with no call, after which no decision calls. The floor of flume's own fetch, which is not this change, is what bounds it.
- [On a host with sluice, flume fetches for itself, which point 10 rules out.] → Every launch does so today, through `origin_branch` and the sluice profile's `base_revision`. The move to sluice host's head ask moves the record with them, and sluice host sets the ref at its own fetch.
