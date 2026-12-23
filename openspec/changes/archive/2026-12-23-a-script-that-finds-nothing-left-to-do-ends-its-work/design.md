# Design

## Context

See proposal.md for the motivation. What stands today:

- `snapshot_of` in `crates/flume-core/src/chart.rs` gives the engine its evidence, by region path. A kind's guard on the state `move` of the region `main` is read at the path `main`; the command template's own guards are read at `main.move.run`.
- `stage_ends` gives a command stage's `stage.end`: `passed` for a run delivered, and `failed` for a run failed only where the state reads that end and the failures taken are within the bound.
- The run's `Ran` in the held state keeps its exit.
- `Engine::submit_here` in `submit.rs` makes each submit, a due one and a caller's retry. It reads the base's records first, then claims, then submits the head, with or without a change in it.
- A settle makes a due submission only once no agent of the place is live.
- `Engine::over_when` makes a place's work over in one write, `PlaceEnded` committed before it.
- The change `flume-gives-a-script-the-revision-that-its-change-conflicts-with` holds the base's revision that a conflict was tested against as `SubmissionHeld::onto`, until the next submit's claim. The apply stage takes that change's branch in by a merge as its first task.

The claims that this design relies on:

- `a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict` and `no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version`, which it builds.
- `flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition`, `flume-defines-no-field-of-the-kind-format` and `a-command-stage-runs-one-declared-command-in-place-of-an-agent`.
- `a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`, `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it` and `a-host-fetches-only-for-an-act-even-under-load`.
- `an-act-is-done-only-after-its-event-is-committed`, `every-act-of-flume-is-safe-to-repeat` and `flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them`.

It departs from the accepted words of these claims, and proposes an amendment of each to Boom:

- `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done` names no end of a landing place that holds no change.
- `flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict` submits each landing place.
- `each-atom-is-bound-to-one-operation-of-one-seam` lists the evidence that a kind may name, without the exit.
- `a-command-stages-failure-goes-on-only-where-its-kind-reads-it` lets a failure go on only by `failed`.
- `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it` gives a done no notice, and knows no done of flume's own.

## Goals / Non-Goals

**Goals:** a kind routes on its command's exit; a landing place that changes nothing ends by itself, and its launcher reads that.

**Non-Goals:**

- A key of weir's format, or a parameter of the command template.
- A meaning of flume's own for any exit code.
- A base place, which has no stages and no end of its own to reach, and is submitted at its caller's retry as today.
- A drop of an open entry in the merge queue.

## Decisions

### 1. `stage.exit` is evidence at the region that holds the command stage

`atoms.rs` gains `STAGE_EXIT`, `stage.exit`, in `KIND_EVIDENCE`. `snapshot_of` serves it, an integer, at the path of the region whose live state is the command stage, so only that state's transitions and what lies under it read it. It is served where the run of the stage's current entry ended and recorded an exit: 0 for a run delivered, and the exit as recorded for a run failed, an exit 0 with nothing committed among them. It is served for no stage of agents, no run that stopped with no exit, and no run that began otherwise than recorded, since that exit is the launcher's.

The run's state stays `failed` for each exit but 0, and its end and `v2.StageEnded` stay as they are.

Paths not taken: a parameter that names one exit, which gives flume the meaning that the kind should give; and an end of the template for each exit, since `stage.end` names final states that the template would have to declare.

### 2. An exit that the kind reads is a failure taken, within the one bound

`stage.exit` of a failed run is served while the stage's failures taken are fewer than its bound, or once the template's region reads `failed`, which that bound let through. So a guard that joins the exit and `{ final = "failed" }` still reads both at the tick after.

A tick takes a run's failure where it moves the template's region to `failed`, or where it moves the region out of the stage while the template's region still works. Either counts once and keeps the failure's words for the next stage of agents. Where both happen in one tick, it counts once.

A guard on the exit holds at the tick that reads the run's end, and `{ final = "failed" }` at the tick after. So a guard on the exit is always taken before one on `failed`, whatever their order, and `failed` takes each exit that no guard names. An exit that neither takes leaves the place waiting on its caller, as today.

One bound for both keeps a kind that sends an exit to an agent and back from going round without end.

### 3. A landing place is read for a change where it would be submitted

`submit_here` reads it after the base's records and before the claim, so for a due submission and for a caller's retry alike. The read comes after the hold, the lease and the live agents were read, as a submit does. So an agent side by side is never ended for it.

Where the place holds no change, `over_when` makes its work over as `done` in one write, whose closure holds only while the place is live and its submission is due or retried. It records the end of decision 5. Nothing is claimed or counted. Where the store refuses the event, nothing is written, the submission stays due and the next settle reads it again.

It is not read for a base place, nor where an entry of the place's own is open in the queue: that place is submitted as today, so no open entry is left behind a place whose work is over. An entry that landed makes the work landed first, as today. An entry whose landing the forge refused counts as open, since the queue still holds it, and so does a place whose records cannot be read.

A landing that the forge refused waits on the caller once the run of the place is over. A statechart place's run is over by its statechart, not by its last session, since a kind may take a failed command's exit to its end.

Paths not taken: ending the work at the run's exit, which would need a rule of its own for side-by-side stages, holds and commits; and leaving it to the merge queue to refuse an empty change, since the queue tests and lands a merge commit as any other.

### 4. The files are compared with the base's revision last taken in

git's history gains two reads, which start no git process and call no remote:

- `merge_base(repository, a, b)`: the newest commit that both hold, none where there is none.
- `same_files(repository, a, b)`: whether both revisions hold the same files, by their trees, so a file's mode counts; none where either cannot be read.

The base's revision that the place last took in is the newest of the merge bases of the place's head with each of these: the revision that the place was cut from, the revision that its last conflict was tested against (`onto`, read before the claim clears it), and the base's head as the host holds it. The last is the host's own branch where the merge queue says that the base lives there or where there is no `origin`, and `origin/<base>` as the copy holds it otherwise. No fetch is needed: a place takes in only a revision that the host holds, and `onto` covers the one that the copy's branch may lag behind.

The place holds no change where `same_files` of its head and that revision is true. Where a read gives none, the place is submitted as today, so an unread history never ends work.

A comparison with the base's newest head would be wrong: a base that moved on since differs from a place that changed nothing. A comparison with the first revision alone would be wrong too: after a merge, the base's own changes would read as the place's.

A kept branch's commits are read the same way. A commit that changes no file is no change, so a kind that lands one on purpose ends in its place.

### 5. The end `over/nothing`

`EndOf` gains `Nothing { words }`, keyed `over/nothing`, recorded in the write that makes the work over, in place of `over/done`. Its words:

> nothing was left to do: update--a holds the files of main at 4f2a91c, so nothing is submitted

Every recipient gets it, a role's address among them, by a notice as any stage's end. `of_an_over` in `batch.rs` names the two keys that no notice carries, `over/dropped` and `over/done`. A wait on the submission answers it, in place of a refusal that the work is over, and `flume wait` exits 0 on it. A base place whose fix ends so waits on its caller, as after a dropped fix, with words that say the fix held nothing to submit. `PlaceEnded` keeps its word `done`: the cloud speaks that schema, and the work is complete.

`dropped` would tell a reader that the work was given up. A plain `over/done` would reach a pane with no notice and a role not at all, though nobody else declared it.

### 6. What becomes of the branch

Nothing changes. The tidy removes a branch that holds nothing its base lacks, and keeps and names one whose commits its base lacks. So a script that ran once leaves no branch, and one that merged its base over an older commit leaves its branch kept.

### 7. The fakes hold a commit's files

The fake git reads a commit's files as its own by default, so each scenario that commits holds a change. A test names a commit whose files are another revision's. An engine scenario that submits a place with nothing committed gives it a commit.

`crates/flume-conformance/src/engine/nothing_left.rs` holds the scenarios on update@1's helpers. The case of two quick versions has a test of its own in `tests/engine.rs`. The history scenarios run over real git too.

## Risks / Trade-offs

- [A kind of plain stages that lands and committed nothing was submitted, and now ends] → The ruling asks it for each landing kind. The end says why.
- [The launcher reads the run's `failed` end with its exit, then `over/nothing`] → A failure that the kind takes on is told today as well. The second end says how the work ended.
- [A script exits with the kind's code by mistake after it changed files and committed them] → The files differ, so the place is submitted and its checks judge it.
- [Files changed and not committed] → They are no part of the head, as at each submit. The tidy never removes a worktree that holds them.
- [An older flume refuses a kind that reads `stage.exit`] → The launch names the evidence. A repository moves its flume first.
