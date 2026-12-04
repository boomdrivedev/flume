# Design

## Context

A base place is its branch and the state flume holds of it. The merge
queue opens its branch, lands the places cut on it, takes its own
submission by name on its caller's retry, forecasts its branch against
its base, and closes it. A forecast in conflict, or a failed submission,
launches the fix its kind names (`crates/flume-core/src/base.rs`,
`fixes.rs`, `submit.rs`). See proposal.md for why a take is wanted.

The merge-queue seam's `submit` always targets the place's base:
`SubmitHead::Branch` names the branch sent, and the target is
`place.base`. Its `read_submissions` matches a branch by the head it was
submitted from, across every base sluice keeps. Neither can send the
base into the base place's branch, or read that one entry back.

The claims this design rests on:

- `a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`,
  accepted at `b7b7ba451f41`, and its proposed version `e3835ce1f771`
  (decisions 7 and 8).
- `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live`
  (decision 7).
- `a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time`
  (decision 5).
- `a-base-place-is-a-branch-the-merge-queue-lands-on-and-nothing-more`
  and `a-base-places-branch-is-the-merge-queues-to-make-and-close`: flume
  makes and moves no branch itself; the take is the merge queue's merge.
- `flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict`
  and `flume-confirms-an-outcome-only-once-it-acted-on-it`: the take
  holds no wait, and its outcome is acted on once.
- `a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands`: a
  held take stays open.
- `code-outside-a-profile-names-no-tool`: the core reaches sluice only
  through the merge-queue seam.
- `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`
  and `status-gives-each-fact-of-each-place-with-where-it-came-from`:
  status and every answer gain `take`, and lose nothing.
- `each-command-of-flume-asks-flume-host`: `flume take` reaches flume
  host before it acts, as every command that builds the core does.
- sluice's `a-submission-by-name-is-the-branchs-own-work`: a submission
  that names a branch sluice lands on as its head records no worktree
  and no session, and is owed to no reader. The base is such a branch,
  and is never the target itself.
- `a-fake-is-proved-by-its-seams-suite-alone` and
  `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`:
  the fake's take is proved by the merge-queue seam's scenarios, and no
  task runs the whole checks.

**The family.** sluice owns the merge: it forms the candidate of the
base on the branch, runs the branch's checks, and lands it or says why
not. flume owns the ask, the record of the take on the place, and what
follows a take that does not land. No merge is formed in flume.

## Goals / Non-Goals

**Goals:**

- A take goes through the merge-queue seam alone, with one new pair of
  calls, and the sluice profile alone names `sluice`.
- A take's outcome follows the paths a base place's submission already
  takes: read from the merge queue's record, acted on once, its fix
  decided by the same compare-and-set and the same bound.

**Non-Goals:**

- No take is asked by a settle, a hook, a plugin or the merge queue.
- `flume wait` gains no `--take`; a take's end reaches its recipients
  as every end does, through the inbox and its notice.
- The Claude Code plugin's and the herdr plugin's tools gain no take.
  Neither carries a retry today.
- A place that is no base place takes nothing in this way. Its own base
  is taken in by its stage's agent, as a conflicting submission sends it
  back.

## Decisions

### 1. Take and read-taken are two new calls of the merge-queue seam

`MergeQueue::take(place, revision) -> Submitted` submits `place.base`,
by name at `revision`, to `place.branch`, from the repository, with no
wait. `MergeQueue::read_taken(repository, branch, base) -> ReadAcross`
gives the newest submission of `base` into `branch`. The core reads the
base's revision with `base_revision`, as the base place's own submission
reads its head. Each call has a default, as `lands_on` has: take refused
and read-taken could not read, each saying its profile cannot take a
base in. So the stand-in queues of `crates/flume/tests/commands.rs`
build unchanged, and the fake and the sluice profile answer each.

Not taken: a `SubmitHead` variant for the base. `submit`'s target is the
place's base in every profile and every reader, and a variant that turns
the target around makes one call do two things. Not taken: read the take
by `read_submission` of the base. `main` takes many submissions by name,
from every bolt that takes it in, and that read matches no target.

### 2. The sluice profile submits the base with `--head`

`take` runs `sluice submit <branch> --head <base> --drive <drive>
--no-wait --json` in the repository, the drive the place's, and reads
the answer as `submit` reads one, `merges_by_itself` checked first.
`read_taken` reads sluice's records of `<branch>` through the cached
`ask::status` of that one base, and takes the newest record whose
`from.head` is `<base>`, read by `newest_read`. A branch sluice cannot
read answers could not read with its words. `read_submissions` is
unchanged: it matches by the head submitted from, and a take's head is
the base, so no take is ever read as the base place's own submission.

### 3. The take is held in the place's document

`HeldState` gains `take: TakeHeld`, all its fields defaulted so a held
state written before reads as holding no take: `takes`, how many takes
flume asked; `asking`, set before the merge queue is called and cleared
in the write that records its answer, as `submitting` is; `revision`,
the base's revision taken; `asked`, when; `id`, the merge queue's id of
the entry; `request`, where sluice answers one; `before`, the newest
take of the base into the branch read before the submit, never read as
this take; `verdict`, its outcome; and `held`, the merge queue's words
for a landing the forge refused. A take is open while `asking`, or while
`takes` is above 0 and no verdict is held. It is a fact of the document
alone, as the submission's verdict is, so flume's store gains no event.

### 4. `take.rs` holds the act and the settle's read

`Engine::take(place)` runs the refusals of `base-places`, then claims
the take in one write: `asking` set, `id`, `request`, `verdict` and
`held` cleared. It reads `before`, the base's revision, and calls the
seam. The answer is recorded in one write with `takes` counted: an
entry's id, a request, a decided outcome, or a refusal held as the
verdict. An ask while a take is open answers it and writes nothing. The
answer is `Answer::Acted` with `Act::Take` and the place's status.

`Engine::collect_take(id)` runs in `settle_place` before
`forecast_base`, for a live base place whose take is open. It reads
`read_taken`, takes the entry as the take's where its id is the take's,
or, with no id held, where it is not `before`, and acts once on a
decided state: landed, failed, in conflict or withdrawn is held as the
verdict, and held keeps the take open with its words. A read that could
not be read acts on nothing, and the next settle reads again.

### 5. A take's conflict or failure launches the fix as a submission's does

`FixCause` gains `TakeConflicted { submission }` and `TakeFailed {
submission }`, so `decide` acts on each take once by its own cause, and
`cause_words` names `a conflicting take` and `a failed take`. `Found`
gains `take`, whose brief's first line is `take_conflicted_line` or
`take_failed_line`, followed by the merge queue's words whole.
`Found::again` reads a take's cause from `held.take.verdict`. The fix is
written and launched by `decide` and `launch_fix` as now, in the write
that holds the verdict. Where the kind names no fix, the write sets
`held.submission.waiting` to words naming the take and the merge queue's
words, as a failed submission with no fix kind waits.

Not taken: reuse `Failed` and `Conflicted` with the take's id. Their
words and their brief name the base place's own submission, and status
and the person would read a take as a submission.

### 6. A take that does not land is an end of its own

`EndOf::Take { take, verdict }`, keyed `take/<n>`, is recorded by
`record_ends` for a take held failed, in conflict, refused or withdrawn,
in the write that holds its verdict, so each is recorded once and
delivered to the place's recipients as every end is. `ends.rs` gives its
words and its notice. A landed take records no end.

### 7. An open take holds the forecast and the submission

`forecast_base` asks nothing while a take is open, so no fix is launched
for a forecast of a branch the merge queue is moving. A retry of the
base place's submission is refused, naming the take, while it is open,
so the base place never lands on its base with a take still queued on
its branch, which the merge queue's close would keep. The base place's
wait is `MergeQueue` while its take is open and no place on its branch
is live, so it never stalls on its caller for a move the merge queue is
making. These are the proposed version `e3835ce1f771`. Not taken: let
the submission and the take race in the merge queue's order. The base
place's landing would make its work over with its take's outcome never
read.

### 8. The rest of the base place is as it was

A landed take moves nothing on the place: `base_revision` stays the
revision its branch was opened at, since status reads the branch's head
from the merge queue, and the take holds the revision it took. Not
taken: move `base_revision` to the take's. It names where the place was
cut, for every place alike.

### 9. `flume take <place>`

The command line gains `take`, the place named as every command names
one, its help saying that the place takes its base in through the merge
queue with its checks and no agent, and that only a conflict or a
failure launches its fix. Status's person's form gives `take <n> of
<base> <state>`. The site's merge-queue guide, commands reference and
state reference say the same.

### 10. The tests

The merge-queue seam's base place scenarios gain the take, run over the
fake by `the_fake_merge_queue_passes_the_base_place_scenarios` and over
the pinned sluice by `the_sluice_profile_passes_the_base_place_scenarios`.
The sluice profile's own tests over a scratch repository take `main`
into `train/a`, clean and in conflict. The engine's scenarios in
`base_places.rs` and `place_status.rs` hold each scenario of the
`base-places` and `place-status` deltas over the fakes.

## Risks / Trade-offs

- [The pinned sluice refuses `--head <base>` into a branch opened from
  that base] → the sluice profile's scratch-repository test shows it
  before anything else is built on it; the build then stops short naming
  what sluice lacks, for sluice's own change.
- [A base place dropped while its take is open] → its tidy's close
  finds the take queued on its branch, and the merge queue keeps the
  branch; the answer names it kept once, as any kept branch is.
- [Each settle of a base place with an open take reads sluice's records
  of its branch] → only while the take is open, through the cache that
  every read of a base's records shares.

## Migration Plan

None. A held state written before reads as holding no take, a fix
cause and an end it holds read as before, and flume's store gains no
event. Rollback is the revert. The old flume ignores a held `take`
field, but cannot read a fix caused by a take or an end of a take, so a
base place that holds one is let go or tidied before the rollback.
