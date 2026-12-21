# Design

## Context

See proposal.md for why. flume's base place hears of a conflict three ways today:

- `forecast_base` (`crates/flume-core/src/base.rs`) asks the merge queue's forecast at each settle. A forecast whose `with` names an entry ahead launches nothing, and the next settle forecasts again. `with` is words, `#<id> (<from>)`.
- `verdict_at` (`submit.rs`) acts on a submission's outcome. A conflict always launches the fix to take the base at the revision tested against. `SubmissionState::Conflict` and `SubmissionOutcome::Conflict` carry no entries, though sluice's record names them in `conflict.with[]`.
- `collect_take` (`take.rs`) reads read-taken only while a take that a caller asked for is open (`held.take.open()`). A take that sluice makes after a landing on the base is never read.

`decide` (`fixes.rs`) counts every fix the base place ever launched against its kind's bound.

The person's held brief and its drafted patch (`flume-6091-contested-wait-draft.patch`, against flume main before this branch) hold most of the seam's and the profile's half: `Contester`, `read_entry` on the seam, the fake and the sluice profile, the sluice profile's `records_of`, `Plan::ConflictWith`, and a wait held on `SubmissionHeld`. The claims accepted on 2026-12-20 decide two points against the patch, which the decisions below take up.

The claims this design rests on:

- `a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5`
- `a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry@b24f3efd9685`
- `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live@28b1fbc82542`
- `a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with@ee33113e91a6`
- `a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask@9904332e84d8`
- `flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now@3809b08f2a36`: flume reads sluice's outcome whole, with each entry a conflict names
- `each-wait-on-an-agent-or-the-merge-queue-is-a-record@7563be44878d`
- `a-conflict-is-found-at-forming-and-removes-only-its-entry@957d1098942d`
- `sluice-takes-each-landing-into-each-branch-that-follows-its-base@19c074ecf19a`
- `a-branchs-submission-to-its-base-and-a-take-into-it-never-run-at-once@1b6be39ada65`
- `a-host-fetches-only-for-an-act-even-under-load`
- `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`
- `every-act-of-flume-is-safe-to-repeat`
- `flume-confirms-an-outcome-only-once-it-acted-on-it`
- `code-outside-a-profile-names-no-tool`
- `a-code-comment-says-its-point-or-names-a-claim`

Every read goes through the merge-queue seam (`flume_seams::MergeQueue`), which the repository's `[profiles]` table binds: the sluice profile (`crates/flume/src/profiles/merge_queue/sluice/`) in a repository that names sluice, the fake merge queue in the conformance suite. The core names no tool. Its words say "the merge queue", never sluice.

## Goals / Non-Goals

**Goals:**

- One wait, on the place, for a conflict from any of the three ways, read and ended by one step of the settle.
- flume acts on what the merge queue's record names, read whole, and keeps no reading of the queue's order of its own.

**Non-Goals:**

- The report of a wait that outlasts its stage's limit, and the wait record's one form across agents and the merge queue (`each-wait-on-an-agent-or-the-merge-queue-is-a-record`). The unit that folds `each-wait-on-an-agent-or-on-sluice-is-a-record` builds that on this change. This change holds the wait with since when, and status gives it.
- Any change to sluice. sluice's records already name each entry a conflict is contested with.

## Decisions

### 1. A conflict's entries are typed, beside the words

`flume-seams` holds `Contester { id, from }`, where `from` is what submitted the entry in the merge queue's words: the branch, else the worktree. `Contester::named` gives `#<id> (<from>)`. `SubmissionState::Conflict` and `SubmissionOutcome::Conflict` gain `with: Vec<Contester>`, left out of the JSON where empty. `Forecast::Conflict` keeps its `with` words and gains `entries: Vec<Contester>`. So status's JSON and a held forecast written before only gain a field (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`). The engine decides on `entries` alone.

The sluice profile reads both from `conflict.with[]` with one function, `contesters`, which the forecast, `state` and a submit's decided answer share. Its words stay as they are.

- Not taken: the patch's `Forecast::Conflict { with: Vec<Contester> }`. It changes a field's form in status and in each held forecast.

### 2. One wait, held on the place

`HeldState` gains `contested: Option<ContestedHeld>`:

- `cause`: what found the conflict, as a fix's cause names it: `Conflicted { submission }`, `TakeConflicted { submission }` or `Forecast { head, onto }`;
- `queue`: the branch whose queue holds the entries: the base, for a submission or a forecast; the base place's own branch, for a take;
- `with`: the entries, as the conflict named them;
- `onto`: the base's revision tested against, where the merge queue gave one;
- `files` and `words`: the merge queue's, for the fix's brief;
- `since`: when the settle that read the conflict held it.

A conflict that names entries holds this wait in the write that holds what found it: `verdict_at` for a submission, `hold_outcome` for a take, `forecast_base` for a forecast. That write launches nothing. It then reads the wait at once, by decision 3, so a conflict whose entries the base already holds takes it in the same settle.

- Not taken: the patch's wait on `SubmissionHeld`. A take and a forecast wait too (`a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5`: "a take, a forecast or a submission").
- Not taken: holding the revision the fix takes and the entries that landed, as the patch does. The step reads them when it decides, and the fix holds its revision (decision 5).

### 3. One step reads the wait and ends it

`Engine::contested`, in `fixes.rs`, runs at each settle of a base place after `collect_take` and before `forecast_base` (`settle_place`). It reads nothing while a fix of the base place is live, a take of its branch is open, or a place on its branch is being made or live, since each may move the branch. Otherwise it reads each named entry by its id through the seam's `read_entry(repository, queue, id)`, and nothing else of the queue:

- **An entry still waiting, under test or held, or one that could not be read.** The wait stands, nothing is written, and the next settle reads again.
- **Each decided, one landed.** The revision `R` the fix takes is the base's as the host's copy holds it: the seam's `base_held` of the base, else git's head of the base where the merge queue lands it not. For a wait on the base's queue, `R` must hold each landed entry's commit (`History::holds_since`). Until it does, nothing is written, and no fetch is made for it (`a-host-fetches-only-for-an-act-even-under-load`). For a take's wait, on the branch's own queue, the landed entries are on the branch, and `R` is read as it stands. Where the branch's head already holds `R`, the wait ends and the base place waits on its caller's retry, with words naming the entries and `R`. Otherwise the fix is decided by `decide`, its cause the wait's, at `R`, and the wait ends in the same write. A kind that names no fix leaves the base place waiting on its caller with the same words.
- **Each decided, none landed.** A landed entry is the only one counted: failed, in conflict, withdrawn, or held by no record, each has left the queue. The wait ends. For a submission the base place waits on its caller's retry, with words naming each entry and that none landed. For a take it waits on its caller with words naming the take and the entries. For a forecast it waits on nothing more, and the next settle forecasts again. flume submits nothing on its own.

Each write is a compare-and-set that writes only where the held wait is still the one read (`every-act-of-flume-is-safe-to-repeat`). A caller's retry of the submission while the wait stands is taken, and its claim ends the wait. No claim refuses it, and the new submission's outcome decides anew.

- Not taken: the patch's resubmit, unchanged, once the entries are decided. `a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry@b24f3efd9685` decides that the caller resubmits, and `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live@28b1fbc82542` refuses a submission with no caller's word.
- Not taken: reading the queue around the entries, or the place's own guess of the order. flume acts on the entries the record names (`flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now@3809b08f2a36`).

### 4. The fix's words name the entries and the revision

`Found` gains `onto: Option<Revision>`, the revision its fix takes. A fix from the wait's end gets its first line from `fixes::landed_line`, as the patch words it: `Take <base> at <R> into <branch>: its submission conflicted on <files> with <entries>, which <base> holds at <R>. Merge that revision in and commit it, resolving the files contested, before anything else.` A take's and a forecast's say "its take" or "its forecast" in place of "its submission". `verdict_of` adds `The entries it was contested with: <entries>.` to a conflict's words where it names any. A conflict with no entry keeps its words.

### 5. The bound counts against one revision

`BaseFix` gains `onto: Option<Revision>`, written by `decide` from `Found::onto`. A found's revision is the forecast's `onto`, a conflict's tested base, a take's revision (its conflict's base, else the revision the take took), the wait's `R`, and for a failed submission the base's revision as the host's copy holds it when the failure is read. `decide` counts the fixes holding the found's revision. A found with no revision counts every fix, so a revision unread never resets the count. A dropped fix still blocks its own cause (`decide`'s first check), so a dropped fix launches again only once the head or the revision moves.

- Not taken: resetting the count once a fix lands. `9125ba3bc5c5` counts per revision, and a fix that lands on a base that has not moved leaves the revision as it was.

### 6. flume reads every take of the branch

`collect_take` runs at each settle of a live base place whose repository binds a merge queue, not only while a take it asked for is open. It reads read-taken, the newest take of the base into the branch, whoever made it. A take whose id is not the take flume holds is a new take: `takes` is counted, its id and the base's revision it took are held, and its outcome is acted on once by `hold_outcome`, as a caller's take is. A take flume asked for and holds no id for yet is still matched by `ours`.

`TakeHeld` gains `follows: bool`. A base place's launch sets it. A held state written before reads `false`: its first read holds the newest take as followed and acts on it only where it is still open. It never launches a fix for a take decided before this change, and then sets `follows`.

While any take of the branch is open, sluice's own among them, the place waits on the merge queue and nothing is forecast, as for a caller's take. A take that sluice made is delivered to the recipients as any take that does not land.

- Not taken: an inbox of takes. sluice hands no take to an inbox (`a-take-is-a-submission-by-name-of-the-base`, proposed), and read-taken already reads it.

### 7. A take's fix waits for the places on its branch

A take can conflict while a change on the branch works, since sluice takes after each landing on the base. `9125ba3bc5c5` launches no fix while a place on the branch is being made or is live. `hold_outcome` holds the verdict and, where a place on the branch stands, marks it with `TakeHeld::fix_waits` in place of deciding. `collect_take` decides it, by `Found::again` from the held verdict, at the first settle that finds no place on the branch, and clears the mark in the same write.

### 8. "Forecasts nothing of it"

The unit folded in, `flume-reads-every-take-and-counts-fixes-per-base-revision`, says flume "forecasts nothing of it". Its words came from `9125ba3bc5c5`'s superseded version `55b1a104392f`: "flume forecasts nothing of a base place's branch". The accepted version, of 2026-12-20, makes a forecast one of the three ways a base place hears of a conflict, and this change's own brief says so too. Boom wins. So this change keeps the forecast, and reads the unit's words as its accepted claim holds them: nothing is forecast of the branch while a take of it is open, whoever made it, while it waits on named entries, while a fix is live, while a place on its branch stands, or while its submission is open.

### 9. Status gives the wait

`PlaceStatus` gains `contested`, a base place's alone: the cause's words, each entry, the queue, the revision tested against and since when. While it stands, `list::waits_on` gives `merge_queue`, and `base_waiting_on` gives no wait on the caller, so the place is never stalled for it. The person's form prints `waits on #1205 (bolt/x), queued on main, since <time>`, the entries joined as a list. Each fix in status gains `onto`, and the person's form counts the fixes at the newest fix's revision: `1 of 2 fixes at c0ffee`.

### 10. read-entry through the seam

`MergeQueue::read_entry(repository, branch, id) -> SubmissionRead` reads one entry of a branch's queue by its id. The seam's default answers could not read, naming the entry and that the profile cannot read an entry by its id. The fake reads its record of the branch by id, whoever made the entry, and logs `read_entry #<id> of <branch>`. The sluice profile reads sluice host's status of the branch through `records_of`, which it shares with `read_taken`, kept by its version, and finds the record by `id`. It starts no `sluice` command and makes no call to a remote.

## Risks / Trade-offs

- [sluice's take of a landing is not yet in the branch's records when the named entry reads landed] → The wait's step may launch the fix at `R` first. Then the take, read at a later settle, finds a live fix and launches none, since fixes run one at a time. Once the fix lands, the branch holds `R`.
- [A record that sluice no longer keeps reads as none, which counts as left unlanded] → The base place waits on its caller's retry. No fix is launched on a guess.
- [flume refuses a retry of the base place's submission while any take is open, now sluice's own take too] → That is `9904332e84d8`'s rule, unchanged. `a-branchs-submission-to-its-base-and-a-take-into-it-never-run-at-once@1b6be39ada65` counts a check of flume's beside sluice's refusal as breaking it. The two accepted claims disagree, and this change leaves the refusal as it stands. A new version of one of them reconciles them.
- [A base place whose bound was spent before this change] → Its fixes hold no revision, so they count only against a found with no revision. Its next conflict at a known revision starts a new count. This is **BREAKING** for that place alone, and it is bounded by the kind's bound.

## Migration Plan

A held state written before reads waiting on no entry, its fixes holding no revision, and following no take (decisions 5 and 6). Nothing is migrated by hand. Rollback is the release before this one. Its held state reads the new fields as unknown and drops them, so a base place waiting on an entry reads as waiting on its caller.
