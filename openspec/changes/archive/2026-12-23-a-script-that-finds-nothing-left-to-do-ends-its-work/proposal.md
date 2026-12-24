# Proposal

## Why

A script can find that there is nothing left to do: the pin it moves already holds the newest version. flume reads each exit but 0 as one failure, so an agent starts or the place waits on its caller. And a branch that took its base in and changed nothing is submitted, so a merge with nothing in it lands and can go out as a version. `a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict` and `no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version` say that such work ends with nothing to submit and no agent.

## What Changes

- **A kind's guard can read a command's exit**, as `{ ev = "stage.exit", is = 4 }`. The kind chooses the code and where it leads. A kind that does not read the exit takes each exit as it does today.
- **A landing place with no change is not submitted.** Where a landing kind reaches its end and the files at the place's head are the files of the base's revision that it last took in, the place's work is done. flume submits nothing and tidies the place. This holds for each landing kind, whether or not it reads an exit.
- **A change is read by content, never by commits.** A branch whose commits add up to the base's own files holds no change. A branch where an agent's repair is still in the files holds one, and is submitted as today.
- **Whoever launched the place reads why**: an end of its own, `over/nothing`, says that nothing was left to do. It goes to every recipient by a notice, a wait or the inbox.

## Capabilities

### New Capabilities

### Modified Capabilities

- `statechart-kinds`: `stage.exit` among the evidence that a kind may read, and a run's end that submits only a change.
- `command-stages`: a failure that the kind takes on by its exit, within the same bound.
- `settling`: a landing place with no change against its base ends in place of its submission.
- `end-delivery`: the end `over/nothing`, and whom it reaches.
- `seam-contracts`: the end's type, and git's history comparing two revisions' files.

## Impact

- `crates/flume-core`: `atoms.rs`, `launch.rs`, `chart.rs`, `submit.rs`, `held.rs`, `ends.rs`, `batch.rs` and `answer.rs`.
- `crates/flume-seams`: `history.rs` and `held.rs`; git's history in `crates/flume` and in `crates/flume-fakes`.
- `crates/flume-conformance`: the scenarios.
- The site's guides on kinds and on callers, and its state reference.
- It builds on the change `flume-gives-a-script-the-revision-that-its-change-conflicts-with`, on the same bolt. weir's format of a kind, flume's event schemas and the merge queue do not change.
