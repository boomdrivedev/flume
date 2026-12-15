# Proposal

## Why

When a place goes and its branch holds a change that its base lacks, flume keeps the branch and names it once (`a-branch-goes-only-when-its-base-holds-each-change-of-it@dc9a0888813d`). A later launch of the same repository, kind and name is then refused, because its branch exists. So the kept work blocks its name until someone removes the branch by hand. boomdrive-ops met this on 2026-12-14: crew relaunched a unit after flume dropped its place, and flume refused it on the branch that flume itself kept at `5598233e9`. The ruling is that flume takes up the branch it kept, at the head its caller names (`one-live-place-for-each-repository-kind-and-name@7a16cb6d46e2`, and the narrative `flumes-launches@f3864d1c9ab1`).

## What Changes

- When flume's tidy keeps a place's branch because the branch holds a change that its base lacks, flume records the kept branch in the host's own documents. The record holds the place's repository, kind and name, the place, the branch's head and the time. A tidy that removes the branch removes its record.
- A launch can name the head of the branch that it takes up: `take_up` in the launch, `flume launch --take-up <head>` on the command line, and `take_up` in the MCP tool `launch`.
- A launch whose branch stands, and whose record names that launch's kind and name, takes the branch up only where the named head is the branch's head. The new place is a worktree on that branch at that head, with the change that the branch holds. The record goes with the take-up.
- A launch over a kept branch that names no head, or names a head other than the branch's head, is refused. The refusal names the kept branch and its head, and leaves the branch and its record as they were.
- Every other existing branch, worktree or change still refuses the launch, as before. A launch that names a head where flume kept no branch is refused.
- The place seam gets one more operation, take-up. It makes a worktree on a branch that stands at a given head, or refuses and touches nothing. The git worktree profile does it with `git worktree add <location> <branch>` and never removes the branch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `launching`: a launch takes up the branch that flume kept for its repository, kind and name at the head its caller names. Every other branch that stands still refuses the launch.
- `tidying`: a branch that the tidy keeps is recorded with its place's repository, kind and name and its head, and a branch that the tidy removes takes its record with it.
- `seam-contracts`: the place seam's take-up, and the record of a kept branch among the host's own documents.
- `place-profile`: the git worktree profile takes up a kept branch with a plain `git worktree add`, and never removes the branch.
- `command-line`: `flume launch --take-up <head>`, and `take_up` in the launch's JSON form and in the MCP tool `launch`.

## Impact

- `crates/flume-seams`: `Launch::take_up`. The place seam's `take_up` and its outcome. `HostKey::Kept` and `HostDocument::Kept`, with the type of a kept branch's record. Their round trips.
- `crates/flume-core`: the launch (`launch.rs`) reads the branch's head and the kept record, refuses or takes up, and removes the record once it takes the branch up. The tidy (`tidy.rs`) writes the record when it keeps a branch and removes it when it removes one.
- `crates/flume-fakes`: the fake place's take-up.
- `crates/flume-conformance`: a place seam scenario of take-up, a store seam scenario of a kept branch's record, and the engine's scenarios of taking up a kept branch, run alone as `a_launch_takes_up_the_branch_flume_kept`.
- `crates/flume`: the git worktree profile's take-up, the state directory profile's file for a kept branch's record, `--take-up` on `flume launch`, `take_up` in `flume mcp`, and an end-to-end test over real git.
- `site/`: the reference of `flume launch` and `flume tidy`.
- Other tools: crew, Rollway and the cloud's broker are the callers that relaunch. Each one takes up a kept branch by naming its head. The cloud's offer carries no head, since `LaunchOffered` is the cloud's schema. So an offered launch over a kept branch is refused and names the branch and its head, as any launch that names no head is refused. A branch that flume kept before this release has no record, so a launch over it is refused as before (`an-upgrade-of-flume-or-sluice-starts-with-no-state@7b54881d4001`).
