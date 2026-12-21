# Design

## Context

`offer_resolves` resolves an open offer's launch with no write at each run of flume host's lead. Where the offer names no base, `offered_launch` took the clone's default branch through `launch_default_branch`, and `resolve_launch` called `launch_default_branch` before it read the binding. Where the copy has no `refs/remotes/origin/HEAD`, each recorded it with `History::record_default_branch`, one `git fetch` of `origin`. The decision is a read (`flumes-reads-start-no-git-process`), and the design ruled on 2026-12-13 that it records nothing, whatever the copy names, while the launch from a won take records as every launch does.

## Goals / Non-Goals

**Goals:**

- An offer's decision starts no git process and calls no remote, a copy with no default branch among the cases.
- A copy that names no default branch is never by itself a lack that declines an offer.
- The launch from a won take records the default branch where the copy lacks it, and a lack it finds there ends the place refused under its lease.

**Non-Goals:**

- Which fetch records the default branch at a launch on a host whose configuration turns sluice on or off, and the floor of flume's own fetch. The record keeps flume's one fetch at a launch here.

## Decisions

1. **The decision reads a branch the copy names.** `Engine::decided_branch` gives the default branch the copy names, else `History::named_branch`. `offered_launch` takes the `Resolving` it is made for: a decision takes `decided_branch` for an offer naming no base, and a take's launch `launch_default_branch`. `resolve_launch` records the default branch for `Asked` and `Taken` alone; for `Offered` it reads the binding with `read_binding` where the copy names a default branch, else with `read_binding_on` at the branch `decided_branch` gives.
   - Not taken: a decision that declines an offer whose copy names no default branch. On a host with no act in that repository nothing would ever set the ref, and the offer would wait on a person's command.
   - Not taken: a decision that takes the offer unchecked. It lets the host take a kind it cannot run (`a-launch-is-offered-only-to-hosts-that-can-take-it`).
2. **A branch the copy names.** `named_branch` reads, in the repository's common git directory with no process, the branch its own `HEAD` names where it or origin's copy of it holds a commit, else the first by name of origin's branches the copy holds, else the first of its own. A clone that sluice host makes by `git init --bare` and a fetch can have a `HEAD` naming a branch it never made, so the fallbacks keep the decision from a lack that no act would cure.
3. **A binding at a named branch.** `Kinds::read_binding_on(repository, branch)` reads the binding at `origin/<branch>` as the copy holds it, else at the repository's own branch, as `read_binding_held` reads the default branch. Its default refuses, as `read_binding_held`'s does.
4. **The fake answers as git does.** The fake history's record of a repository with no `origin` makes no call and gives the branch its `HEAD` names, as `Git::record_default_branch` does, and a test's scratch repository that stands for a host's clone names `main` as its default branch.

## Claims this design relies on

- `flumes-reads-start-no-git-process`: an offer's decision is a read and starts no git process.
- `a-host-fetches-only-for-an-act-even-under-load`: the count of the calls to a remote, which decides an offer in each round.
- `a-launch-is-offered-only-to-hosts-that-can-take-it`: the decision is the launch's own resolution, with no write.
- `a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch`: the binding a launch reads; the decision reads it at a branch the copy names only where the copy names no default branch.
- `code-outside-a-profile-names-no-tool`: the core, the seams, the fakes and the conformance suite cite `a-host-fetches-only-for-an-act-even-under-load` and `flumes-reads-start-no-git-process`, and name no tool.

## Risks / Trade-offs

- [A decision at a branch that is not the default] The binding and the kinds read there can differ from the default branch's. → The launch from the take records the default branch and resolves again; a lack it finds ends the place refused under the lease.
