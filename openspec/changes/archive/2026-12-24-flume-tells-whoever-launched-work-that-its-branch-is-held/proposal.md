# Proposal

## New names

- `BranchHeld` (`branch_held` in JSON): the event that a merge queue held a branch while a place's work waits for it, which flume tells once.
- `BranchHold`: what the merge queue says of such a hold: the check, the file and since when.
- `branch_hold`: the field of a submission's record that gives the hold it waits on, left out where there is none.
- `branch-held/<branch>/<since>`: the key by which a recipient confirms that notice.
- `hold_branch` and `release_branch`: the two calls by which a test has the fake merge queue hold a branch and let it go.

## Why

The merge queue holds a branch where a check read a file that the tested tree does not have as the check read it. It blames nobody, and each piece of work behind the hold waits until the branch changes. sluice says so, but flume does not pass it on. It cannot read sluice's notice of a hold, so it leaves the notice unconfirmed and names it in status among what it could not read. Whoever launched the work sees `submitted` for hours and is told nothing.

The person has accepted the rules that this breaks:

- `a-key-the-tree-does-not-bear-out-holds-the-branch@96f536086318`: flume tells whoever launched the work.
- `flume-confirms-an-outcome-only-once-it-acted-on-it@b5037f47fcd4`: flume confirms only what it acted on.

## What Changes

- **Whoever launched work that waits on a held branch is told, once for each hold.** The notice names the branch, the check and the file, and says that nobody's work is blamed and that this work goes on waiting.
- **The work goes on waiting.** It stays submitted. No stage starts, no fix is launched, no going-back is counted, no wait on its caller begins, and `flume wait --submission` does not end.
- **A base place's own submission and its take of its base are told of too.** sluice sends no notice for these, so flume reads the hold from the branch's status.
- **flume confirms sluice's notice only once its own recipients are told.** A notice that comes after an outcome flume could not act on stays unconfirmed, because a later confirmation in sluice covers every earlier one.
- **`flume status` shows the hold** on the submission that waits for it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `settling`: what a settle does with a hold on the branch that a place's work waits for, and when it confirms the merge queue's notice.
- `base-places`: a hold that keeps a base place's submission or its take.
- `end-delivery`: the notice's words, its key and its recipients, and that no wait on the submission ends by it.
- `place-status`: the hold beside the submission.
- `seam-contracts`: a submission's hold, the inbox's outcome for it, and the held state's type and key.
- `seam-fakes`: the fake merge queue holds a branch.
- `merge-queue-profile`: where the hold is read in sluice's answers, and sluice's notice of it.

## Impact

- `flume-seams`: `Submission` gains `branch_hold`; `SubmissionOutcome`, `EndOf` and `EndKey` each gain `BranchHeld`.
- `flume-core`: `submit.rs`, `take.rs`, `ends.rs`; the status line in `crates/flume/src/commands/print.rs`.
- `flume-fakes`, `flume-conformance` and the sluice profile.
- flume's store: no new event and no new version. The notice is a delivery, as every end is, under a new form of key.
- sluice: no newer version is needed to tell. sluice gives the hold in a branch's status since 0.109.0, and flume hands work to 0.114.0 or later. It sends a notice to confirm since 0.143.0. An older one sends none, and there is then nothing to confirm.
- The JSON of status and of an end gains fields and loses none.
- The site's pages on the merge queue, on callers and holds, and on the held state.
