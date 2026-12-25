# Design

## Context

See proposal.md for the motivation. What stands today:

- `Engine::nothing_left` in `crates/flume-core/src/submit.rs` reads the branch's head, compares its files with those of the base's revision last taken in, and gives words alone. The head is then lost.
- `ends_with_nothing` records `EndOf::Nothing { words }` in the write that makes the work over.
- `Engine::tidy_place` in `tidy.rs` asks the place seam's `remove_branch(repository, branch, base)`. It runs in a later step, and in a later settle where something keeps the place.
- `git cherry` skips merges and names every other commit whose change the base lacks. So the branch of two quick versions is kept for the older version's own commit.
- `Engine::undo` in `settle.rs` asks `remove_branch` for a launch that died.

The claims that this design relies on:

- `a-branch-goes-only-when-its-base-holds-each-change-of-it@2840b3d22f90` and `the-place-seam-makes-and-removes-a-worktree-all-or-nothing@a28092eff352`, which it builds.
- `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done`, `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it` and `flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them`.
- `one-live-place-for-each-repository-kind-and-name`, for the record of a kept branch.
- `flumes-reads-start-no-git-process` and `code-outside-a-profile-names-no-tool`.

It departs from no claim, and proposes none.

## Goals / Non-Goals

**Goals:** no work is lost, and no branch of ended work stays that holds nothing.

**Non-Goals:**

- Branches that an older flume kept already. Nothing goes back over them.
- A comparison of files at the tidy. The end alone says that nothing was left to do.
- A field in an event of flume's store.
- Keeping the commit from git's own pruning once no branch names it.

## Decisions

### 1. The end records the commit compared

`nothing_left` returns the head that it compared beside its words, in one small type of `submit.rs`. `EndOf::Nothing` gains `head: Option<Revision>`, the full id, read as none where absent and left out where none. `ends_with_nothing` records it with the words, in the one write that makes the work over.

The head is the one that the comparison read, and is never read again for the end. So a commit made between the comparison and the write leaves the branch at another head, and the branch is judged by its commits.

The end's keys do not change, so an end is still recorded once. The store's events hold an end's key and no words, so no event changes. `EndStatus` flattens the end, so `flume status --json` gives `head` with it.

Path not taken: a field on the place's phase. The end is already the one record that says how the work ended, and `v1.PlaceEnded` and `Over::Done` stay as they are.

### 2. remove-branch takes the commit

`Place::remove_branch(repository, branch, base, ended_at: Option<&Revision>)`. The seam holds the rule, so the fake and the profile are held to it by one scenario of the conformance suite:

| The branch | What remove-branch does |
|---|---|
| stands not | answers gone |
| stands at `ended_at` | removes it, with no judgement of its commits |
| stands at another head, or `ended_at` is none | judges its commits as today |

The profile reads the head once, through its `Reader`, which starts no git process, and compares full ids. `git branch -D` then deletes the branch. A commit reaches a branch through a worktree that has it checked out, and git refuses to delete such a branch. So a commit made in between is safe, and the refusal keeps the branch as today.

`BoundPlace::remove_branch` in `profiles.rs` still answers kept where the merge queue's data for the base cannot be read, though the branch at `ended_at` needs none of it. The place's own removal reads the same data just before, and keeps the place where it fails.

Path not taken: the core compares the head and asks a second operation that deletes with no judgement. The seam would then offer an operation that can remove any branch.

### 3. The tidy gives it for that end alone

`tidy_place` reads the commit from the place's end `EndOf::Nothing`, and gives none where the place has no such end. That end is recorded only in the write that makes the work over, so no dropped, landed or declared place has one. `undo` gives none.

A branch that goes so answers `Removed`, and its record goes with it, as today. So a later launch of the same kind and name is not refused.

Where the place is kept, by a file, a session or a failed teardown, its held state keeps the end and its commit until the tidy that removes it.

### 4. The end's words

> nothing was left to do: update--a holds the files of main at 4f2a91c, so nothing is submitted; the last commit of its branch update/a is 9c1e07b2d4a85f3360e1c7b9a2f4d8e6135b7c90

The base's revision stays short, since the base's branch holds it. The branch's commit is in full, because no branch names it once the branch is gone. The words are the same whether the branch then goes or stays, since the end is recorded before the tidy. They say that the commit was the branch's last, never that the branch was removed. They name the commit also where the branch holds none of its own, so a reader needs no second form.

### 5. The scenarios

`nothing_left.rs` in the conformance suite changes two scenarios to say the opposite: a change taken back, and two quick versions, whose branches now go. Its two exact forms of the words gain the commit.

The scenarios of a branch that stays are a list of their own there, `kept_after_the_end`, with a test of their own. The one with a live session uses a landing kind with a conversation: its agent is killed, the fake agent says that a process still runs the session, and the caller finishes the conversation. The place then ends with nothing left to do and stands. The one with no commit recorded rewrites the held end through the fake store.

## Risks / Trade-offs

- [git prunes the commit in time, since no branch names it] → The claim accepts it. The commit adds up to no change against the base.
- [A person wants one commit of a branch whose commits cancel out] → The end's words, in status and in the inbox, name the commit from which to make the branch again.
- [An older flume reads an end with `head`] → It ignores the field, and judges the branch by its commits.
- [A place that ended before the update] → Its end holds no commit, so its branch is judged by its commits.
