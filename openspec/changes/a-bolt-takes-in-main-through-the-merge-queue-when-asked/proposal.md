# A bolt takes in main through the merge queue when asked

## Why

A bolt, a base place, falls behind main as work lands there. Today the
only way to bring main's newer work onto the bolt is a fix: an agent's
run spent on a merge that has nothing to decide when it is clean. The
accepted claim
`a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`
says the merge queue does this merge, with the bolt's checks and no
agent, at the caller's ask, and that only a conflict or a failure
reaches an agent. flume does not do this yet.

## What Changes

- **A caller asks a base place to take its base in.** `flume take
  <place>` submits the base's current revision, by the base's name, to
  the base place's own branch through the merge queue, from the
  repository, with the place as its submitter and no wait on the
  verdict.
- **The ask is refused** for a place that is no base place, while the
  base place's own submission is open, once its work is over, or while
  a fix of it is live, naming why. An ask while a take is open answers
  that take and submits nothing.
- **Each settle reads the take's outcome** from the merge queue's record
  of the base place's branch, and acts on it once. A take that lands
  brings the base's work onto the branch, and the base place goes on as
  before. A take that conflicts, or that the merge queue blames,
  launches the base place's fix with the merge queue's words, counting
  toward its kind's bound, or, where its kind names no fix, leaves it
  waiting on its caller with those words. A take that the merge queue
  refuses or withdraws leaves the base place as it was.
- **A take that does not land is delivered** once to the base place's
  recipients, as an end of its own.
- **While a take is open**, no settle forecasts the base place's branch,
  a retry of its submission is refused naming the take, and the base
  place waits on the merge queue while no place on its branch is live.
- **flume takes nothing in on its own.** No settle asks a take.
- **The merge-queue seam gains take and read-taken.** The sluice profile
  answers take with `sluice submit <branch> --head <base> --no-wait
  --json` run in the repository, and read-taken from sluice's records of
  the base place's branch.
- **Status gives a base place's take**: its number, its submission, the
  base's revision it took, when it was asked, and its state with the
  merge queue's words.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `base-places`: a base place takes its base in at its caller's ask,
  reads the take's outcome from the merge queue's record, launches its
  fix for a take that conflicts or fails, delivers a take that does not
  land, and holds its forecast and its submission while a take is open.
- `seam-contracts`: the merge-queue seam's take and read-taken, and the
  types a take holds.
- `seam-fakes`: the fake merge queue scripts a take and logs it.
- `merge-queue-profile`: sluice takes a base into a base place's branch
  by name from the repository.
- `command-line`: `flume take <place>`.
- `place-status`: status gives a base place's take.

## Impact

- `crates/flume-seams`: `MergeQueue::take` and `MergeQueue::read_taken`;
  `TakeHeld` on `HeldState`; `FixCause::TakeFailed` and
  `FixCause::TakeConflicted`; `EndOf::Take`; their round trips.
- `crates/flume-core`: a new `take.rs` with `Engine::take` and the
  settle's collection of a take; `base.rs`, `fixes.rs`, `acts.rs`,
  `ends.rs` and status for the take's holds, fix, refusal, end and
  fields.
- `crates/flume-fakes`: the fake merge queue's take, its plans and its
  log.
- `crates/flume`: the sluice profile's take and read-taken; the
  `flume take` command.
- `crates/flume-conformance`: the merge-queue seam's take scenarios over
  the fake and the pinned sluice, and the engine's take scenarios.
- `site/`: the merge-queue guide, the commands reference and the state
  reference.
- Boom: a new version of
  `a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`,
  proposed, for what a take holds while open and the delivery of one
  that does not land.
