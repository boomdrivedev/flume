# base-places Specification

## Purpose
A base place: a place whose kind lands and has no stages, with no
worktree, a branch the merge queue opens and closes and the state flume
holds of it. Other places name its branch as their base and land on it
through the merge queue, and it lands on its own base once its caller
says so: submitted by name from the repository on its caller's ask, a
retry or a request to merge, once no place on its branch is live, its
outcome read from the merge queue's record of its branch; the same at
every depth, and knowing no use of one by name (9, 10, 18, 202 to 206).

## Requirements

### Requirement: A base place's launch opens its branch and makes nothing else

The core SHALL take a place whose kind lands and has no stages as a
base place, by that shape alone. Its launch SHALL write the place's
held state, named by the location the place profile gives it, then ask
the merge queue seam's open for its branch at its base, and SHALL make
no worktree, ask nothing of the place seam but the location, run no
readiness, start no agent and count no room or points (9, 10, 11, 70,
165, 202, 205; core.17, core.40).

#### Scenario: A base place launched on main

- **WHEN** a repository whose fake merge queue lands `main` launches `train--spring`, a kind of the repository's with `lands = true` and `stages = []`
- **THEN** the fake merge queue logs `open train/spring from main` after the place's held state is written, the fake place logs no make and nothing stands at the place's location, the held state's base revision is the one open answered, no readiness runs, the fake terminal opens nothing, and status gives the place live with no stage, `worktree` false, waiting on its caller (202, S110)

### Requirement: A base place's launch is refused whole

A base place's launch whose open is refused SHALL be refused with the merge queue's words and leave nothing it made. A launch of a base place that gives points SHALL be refused, naming them. A launch whose command died while making SHALL be undone by the next settle, closing the branch open made (2, 8, 17, 165, 205, 206; core.8). A launch whose branch stands already SHALL be refused before it is recorded (2, 8, 17, 165, 205, 206; core.8).

#### Scenario: The merge queue refuses the branch

- **WHEN** the fake merge queue refuses `open train/spring from main` with `the policy names no table for train/spring`
- **THEN** the launch is refused with those words, and no place of it stands on the host (2, 8, 205)

#### Scenario: Points given to a base place

- **WHEN** a launch of `train--spring` gives points 3 on a stream that bounds points
- **THEN** it is refused naming the points, and nothing is made (165)

#### Scenario: A launch that died while making

- **WHEN** a launch's command dies after open made `train/spring` and before the place went live, and a settle runs
- **THEN** the fake merge queue logs `close train/spring into main`, and no held state of the place stays (17, 206)

### Requirement: A place on a base place's branch is cut and lands there

A launch whose base is a live base place's branch SHALL cut its place
at that branch where the merge queue's profile says it lives and SHALL
submit it there, as on any base; and a base place SHALL be launched on
another base place's branch the same way, at any depth (9, 15, 126,
202).

#### Scenario: Two changes on a base place's branch

- **WHEN** `train--spring` is live and two changes are launched with `--base train/spring`, each runs through, and the fake merge queue lands each
- **THEN** each was cut at the revision the merge queue gives `train/spring`, submitted with `train/spring` as its target, and tidied once it landed, and the base place still waits on its caller (15, 202, S110)

#### Scenario: A base place two deep

- **WHEN** `train--spring` is live on `main`, `train--week` is launched with `--base train/spring`, and a fix is launched with `--base train/week`
- **THEN** the fake merge queue logs `open train/week from train/spring`, the fix is cut at `train/week` and lands there, and no part of the core read a kind's name or a depth to do it (202)

### Requirement: A launch on a place's branch is refused where it would land under a checkout or after a submission

A launch whose base is the branch of a live place of the same
repository SHALL be refused, naming that place, where the place is no
base place, or where the base place's submission is open or its work is
over; a base that is no place's branch SHALL be launched on as before
(10, 63, 111, 204).

#### Scenario: On a change's branch

- **WHEN** a launch names as its base the branch of a live change place
- **THEN** it is refused naming the change, and nothing is made (10, 204, S111)

#### Scenario: On a submitted base place's branch

- **WHEN** `train--spring` has been submitted and its submission is under test, and a fix is launched with `--base train/spring`
- **THEN** it is refused naming `train--spring`, and nothing is made (204, S111)

#### Scenario: On a branch no place holds

- **WHEN** a change is launched with `--base bolt/old`, a branch the fake merge queue lands on that no place of flume's holds
- **THEN** it is launched as before, cut where the merge queue says `bolt/old` lives (9, 126)

### Requirement: A base place is submitted by name on its caller's retry once no place on its branch is live

A base place SHALL never be submitted by a settle on its own. Its caller's
ask, a retry naming its submission or a request to merge it, SHALL submit
its branch through the merge queue seam by name, from the repository, at
the revision the merge queue's base reads for it, holding no wait. The ask
SHALL be refused, naming them, while a place whose base is its branch is
live, and a retry, naming the take, while a take of its base is open (47,
49, 111, 117, 203, 212; core.6).

#### Scenario: A retry while a change still works

- **WHEN** a change on `train/spring` still works and the caller retries `train--spring`'s submission
- **THEN** the retry is refused naming the change, and the fake merge queue logs no submit (203, S111)

#### Scenario: A retry once every place on the branch landed

- **WHEN** both changes on `train/spring` have landed and the caller retries `train--spring`'s submission
- **THEN** the fake merge queue logs `submit train/spring named` with `main` as its target, the place's status gives it submitted, and the next settles step `main` (117, 124, 203, S110)

#### Scenario: No settle submits it

- **WHEN** `train--spring` has no place on its branch and twenty settles run with no retry
- **THEN** the fake merge queue logs no submit, and the place waits on its caller (111, 203)

#### Scenario: A retry while a take is open

- **WHEN** the caller asked `train--spring` to take its base in, the fake merge queue holds the take under test, and the caller retries `train--spring`'s submission
- **THEN** the retry is refused naming take 1, and the fake merge queue logs no submit (203, 212)

### Requirement: A base place's outcome is read from the merge queue's record

A base place's submission's outcome SHALL be read from the merge queue's
record of its branch alone, never from an inbox, acted on once and
delivered to the place's recipients as any end is (43, 99, 133, 203).

#### Scenario: Landed with no inbox

- **WHEN** the fake merge queue lands `train--spring`'s submission and gives nothing for it in any inbox
- **THEN** the next settle reads the landing from the record of `train/spring`, delivers it once to the place's recipient, and makes the place's work over; no inbox was asked for the place (63, 133, 203)

### Requirement: A base place's failed submission waits on its caller

A failed or conflicting submission of a base place SHALL start no stage
and no agent in it. Where its kind names no fix, the place SHALL wait on
its caller with the merge queue's words, delivered to its recipients,
and a fix launched on its branch SHALL be taken while it so waits;
where its kind names one, the fix SHALL be launched as a conflict with
the base launches it (43, 112, 203, 204).

#### Scenario: A failed submission, a fix, a retry

- **WHEN** `train` names no fix kind, the fake merge queue's record fails `train--spring`'s submission naming the check `test`, the caller launches a fix with `--base train/spring` and those words as its brief, the fix lands on `train/spring`, and the caller retries `train--spring`'s submission, which lands
- **THEN** no agent started in `train--spring`, its status gave the words while it waited, its recipient was delivered the failure once, and its work is over once it lands (112, 203, S112)

#### Scenario: A conflicting submission

- **WHEN** `train` names no fix kind, and the fake merge queue's record finds `train--spring`'s submission in conflict on `README.md` against `main` at `c0ffee`
- **THEN** the place waits on its caller, its words naming `README.md` and `c0ffee`, and no stage starts (112, 203, S112)

### Requirement: A base place's drop waits on the places on its branch

A drop of a base place SHALL be refused, naming them, while a place
whose base is its branch is live (52, 204). A drop for a newer lease of
its launch SHALL wait on none of them
(`a-launch-granted-again-starts-from-its-base`).

#### Scenario: A drop while a change works

- **WHEN** a change on `train/spring` works and the caller drops `train--spring`
- **THEN** the drop is refused naming the change, and the base place stays live (52, 204)

### Requirement: A base place's drop withdraws its own take

A drop of a base place SHALL withdraw its open take from the queue of its own branch, and its open submission from that of its base, as any place's drop withdraws its submission (52, 204, 212).

#### Scenario: A drop while a take is queued

- **WHEN** a caller drops `train--spring` while the merge queue holds its take of `main`, and in another run its submission
- **THEN** the merge queue is asked to withdraw the take from the queue of `train/spring`, and the submission from that of `main`, and the base place is removed

### Requirement: A base place's tidy closes its branch through the merge queue

A base place whose work is over SHALL be tidied with no worktree
removed and no teardown run: its branch SHALL go by the merge queue
seam's close into its base, never by the place seam, and its held state
as any place's. A branch the merge queue keeps SHALL be named once in
the answer to the act that removed the place, and a launch that would
make it again refused while it stands (3, 62, 64 to 67, 204, 206).

#### Scenario: The landed base place tidied

- **WHEN** `train--spring`'s submission lands on `main`
- **THEN** the next settle logs `close train/spring into main` on the fake merge queue, the fake place logs no removal and no branch removal, and no held state of the place stays once its ends are delivered (62, 66, 67, 204, S110)

#### Scenario: The merge queue keeps the branch

- **WHEN** a dropped `train--spring`, with nothing on its branch live, is tidied and the fake merge queue keeps `train/spring` saying `work main lacks`
- **THEN** the answer to the drop names `train/spring` kept with those words, once, and a launch of `train--spring` is refused while the branch stands (3, 67, 206)

### Requirement: A base place granted again takes its standing branch up

A base place dropped for a newer lease of its launch SHALL have its branch kept, with no close asked. The newer lease's launch SHALL take the standing branch up with no open asked. One whose command died while making SHALL be finished by the next settle, and its branch never closed (`a-launch-granted-again-starts-from-its-base`).

#### Scenario: A base place's launch offered again

- **WHEN** the engine scenario `a_newer_lease_goes_on_from_a_kept_branch` offers the launch of `train--spring`, whose branch holds work that `main` lacks, at lease 2
- **THEN** the fake merge queue logs one open and no close, and the new place stands on `train/spring` at the head it had

### Requirement: Status says what a base place waits on

Status SHALL give a base place `worktree` false, its head as the merge queue's held base reads its branch in the host's copy, reading nothing at its location, asking the host's fetcher for no head and making no call to a remote, and the live places whose base is its branch as `on_branch`, both fields left out for every other place. It SHALL give its wait as each wait on places, the merge queue or its caller is given (56, 58, 61, 80, 126, 130, 203, 212).

#### Scenario: Waiting on its places

- **WHEN** two changes on `train/spring` are live and status is asked of `train--spring` an hour after its launch
- **THEN** it gives `worktree` false, `waits_on` `places`, `on_branch` naming both changes, the head the fake merge queue holds for `train/spring` with no `head` asked of the fake fetcher, and no stall; its line ends `2 on its branch · open`; and a change's status gives neither `worktree` nor `on_branch` (56, 61, 130, 203)

#### Scenario: Waiting on its caller

- **WHEN** both changes have landed and six minutes pass with no retry
- **THEN** status gives `train--spring` waiting on its caller for its submission since the settle that read none live, stalled, and each recipient is delivered the stall once (43, 130, 203)

#### Scenario: Waiting on its take

- **WHEN** no place on `train/spring` is live, the caller asked `train--spring` to take its base in, the fake merge queue holds the take under test, and six minutes pass
- **THEN** status gives `train--spring` `waits_on` `merge_queue`, not stalled, and no stall is delivered; once the take lands it waits on its caller again (130, 212)

### Requirement: A base place's line counts the places on its branch

The place's line and the list SHALL give a base place's `<n> on its
branch · open` while places on its branch are live, and its wait in the
words status gives it otherwise (56, 139, 200, 203).

#### Scenario: The line of a base place with one place on its branch

- **WHEN** one change on `train/spring` is live and the list is asked
- **THEN** `train--spring`'s line ends `1 on its branch · open` (139, 200)

### Requirement: A base place keeps the kind of its fixes as its launch resolved it

Where a base place's kind names the kind its fixes run as, its launch
SHALL resolve that name as a launch's kind name resolves, at the base's
revision the launch read, and keep the identity it resolves to, with
where it came from, on the place, never resolving it again. A base
place whose kind names none SHALL be launched as before (19, 20, 21,
23, 154, 203; core.34).

#### Scenario: A base place whose kind names mend

- **WHEN** the repository declares `train`, landing with no stages and naming `mend` the kind of its fixes, and `mend`, landing with one code stage delivering commits, and `train--spring` is launched on `main`
- **THEN** the launch is taken, and the place holds `repo/mend@1` as the kind its fixes run as, from the repository's declaration (21, 23, 154)

#### Scenario: A declaration changed after the launch

- **WHEN** `train--spring` is launched with `mend` at version 1, the repository then declares `mend` at version 2, and a forecast conflict of `train/spring` is read
- **THEN** the fix's launch names `repo/mend@1` and is refused naming it, since the repository no longer holds it, and the base place waits on its caller with the refusal's words (21, 203)

### Requirement: A base place's launch is refused for a fix kind flume could not launch

A base place's launch SHALL be refused whole, naming its kind's fix field and why, before the merge queue opens anything, where the name resolves to no kind, to a kind that does not land, to a kind with no stages, to a kind flume does not run, or to a kind that reads a change while the repository binds no change profile (4, 23, 203; core.8).

#### Scenario: A fix kind that resolves to nothing

- **WHEN** `train` names `mend` the kind of its fixes, no declaration holds a kind `mend`, and `train--spring` is launched
- **THEN** the launch is refused naming `train`'s fix kind and that no kind `mend` resolves, the fake merge queue logs no open, and no place of it stands on the host (4, 154; core.8)

#### Scenario: A fix kind with no stages

- **WHEN** `train` names `train` itself the kind of its fixes, and `train--spring` is launched
- **THEN** the launch is refused naming `train`'s fix kind and that a kind with no stages runs no fix, and nothing is made (4, 23)

### Requirement: A settle forecasts a base place waiting on its caller

A settle of a live base place whose kind names a fix SHALL ask the
merge queue seam's forecast of its branch against its base, once, while
no place whose base is its branch is being made or live, its submission
is not open, no take of its branch is open, whoever made it, and it
waits on no entry its conflict named. It SHALL ask none otherwise, none
for a base place whose kind names no fix, and none at a settle of
another place (46, 202, 203, 208, 210, 212; core.13).

#### Scenario: No forecast while a change works on its branch

- **WHEN** a change on `train/spring` is live and a settle of every place runs
- **THEN** the fake merge queue logs no forecast, and the base place waits on its places (203)

#### Scenario: No forecast while its submission is open

- **WHEN** the caller retried `train--spring`'s submission and the fake merge queue holds it under test, and a settle runs
- **THEN** the fake merge queue logs no forecast (111, 203)

#### Scenario: No forecast for a kind that names no fix

- **WHEN** `train` names no fix kind, `train--spring` waits on its caller, and a settle runs
- **THEN** the fake merge queue logs no forecast (203)

#### Scenario: No forecast while a take is open

- **WHEN** `train` names `mend`, the caller asked `train--spring` to take its base in, the fake merge queue holds the take under test, and a settle runs
- **THEN** the fake merge queue logs no forecast; once the take lands, the next settle logs `forecast train/spring onto main` (203, 212)

#### Scenario: No forecast while the merge queue's own take is open

- **WHEN** `train` names `mend`, no caller asked a take, the fake merge queue holds a take of `main` into `train/spring` under test that it made itself after a landing on `main`, and a settle runs
- **THEN** the fake merge queue logs no forecast, and status gives the take open and `train--spring` waiting on the merge queue (203, 212)

### Requirement: A base place holds the newest forecast a settle read

A settle SHALL hold the forecast it read on the base place, with when it
read it, only where its outcome, its head or the base's revision differs
from the one held. A forecast that could not be read SHALL launch
nothing and fail no settle, and the next settle SHALL ask again (17,
203, 210; core.17).

#### Scenario: Forecast while it waits on its caller

- **WHEN** `train--spring`, whose kind names `mend`, has no place on its branch and no submission, and three settles of every place run
- **THEN** the fake merge queue logs `forecast train/spring onto main` once at each settle, and the forecast `train--spring` holds is clear at `main`'s revision, read at the first settle, the two after it writing no forecast (203, 210)

#### Scenario: A forecast that could not be read

- **WHEN** the fake merge queue answers `train/spring`'s forecast could not be read, `the reader's document is torn`, and two settles run
- **THEN** each settle asks the forecast, nothing is launched, the settles fail nothing, and status gives the forecast unread with those words (203, 210)

### Requirement: A conflict with the base, or a failed submission, launches the fix

A take, a forecast or a submission of a base place whose kind names a
fix that conflicts with its base, its conflict naming no entry or only
entries the base already holds, and a take or a submission that fails,
SHALL launch its fix inside the settle that reads it, with no caller's
word, and start no agent in the base place. A conflict that names an
entry still in the queue SHALL launch nothing while it waits (1, 46,
112, 203, I6; core.28; sluice 65).

#### Scenario: A failed submission launches mend

- **WHEN** the caller retried `train--spring`'s submission and the fake merge queue's record fails it naming the check `test`
- **THEN** the settle that reads the failure delivers it once to `ops` and launches `mend--spring-1` with a brief whose first line asks it to make `train/spring` pass `main`'s checks that failed, followed by the record's words naming `test`; no agent starts in `train--spring` (43, 112, 203)

#### Scenario: A conflicting submission launches mend

- **WHEN** the fake merge queue's record finds `train--spring`'s submission in conflict on `README.md` against `main` at `c0ffee`, naming no entry
- **THEN** the settle that reads it launches `mend--spring-1`, its brief's first line asking it to merge `c0ffee` in resolving `README.md`, and its words naming both; the fake merge queue logs no `read_entry` (112, 203)

#### Scenario: A conflict with an entry queued ahead

- **WHEN** the fake merge queue forecasts `train/spring` in conflict on `README.md` with the waiting entry of `bolt/ahead`, and a settle runs, then that entry lands on `main` and another settle runs
- **THEN** the first settle launches nothing and status gives the wait on that entry; the second launches `mend--spring-1`, taking `main` at the revision that holds the entry (203; sluice 65)

#### Scenario: A conflict whose named entry the base already holds

- **WHEN** a submission of `bolt/ahead` to `main` has landed as `e5e5`, `main` standing at a revision that holds it, and the fake merge queue's record finds `train--spring`'s submission in conflict on `README.md` with that entry
- **THEN** the settle that reads the conflict reads the entry by its id, launches `mend--spring-1` at once, and its brief names the entry and the revision of `main` it takes (203; sluice 65)

### Requirement: A base place's fix is launched as its base place's

A fix SHALL be a place of the identity its base place resolved, on its
branch and in its drive, named by the base place's name and the fix's
number from 1 joined by `-`, at its priority, serving its launch's
intent, with its recipients and stall bound and no settings, holds,
mark or points of its own. It SHALL take its stream by the host's order
for its own repository and kind, never its base place's, and hold the
base place, its number and its cause (9, 15, 43, 70, 143, 147, 165,
202, 203).

#### Scenario: A forecast conflict launches mend

- **WHEN** `train--spring`, launched with `--stream east`, waits on its caller with its recipient `ops` at priority 4, the host's selector of `match = { kind = "mend" }` gives `stream = "build"` and `label = "operation"`, the fake merge queue forecasts `train/spring` in conflict with `main` at `c0ffee` on `README.md`, naming no entry ahead, and a settle of every place runs
- **THEN** that settle launches `mend--spring-1` on the base `train/spring`, its branch `mend/spring-1`, in `build` from `host-kind` and not in `east`, its label `operation` from `host-kind`, at priority 4, its recipients `ops` from its base place; the fix holds `train--spring`, fix 1 and the forecast as its cause; and no caller's command ran (143, 180, 203, S120)

#### Scenario: A fix of an attached drive's base place

- **WHEN** the engine scenario `a_fix_of_an_attached_drives_base_place` attaches the host to `drv-a`, named `vpp`, launches `train--spring` of `drv-a` with `--stream east`, no selector giving `mend` or its repository a stream, and a forecast conflict launches its fix
- **THEN** `mend--spring-1` is a place of `drv-a` and runs in `vpp`, from `drive` (143, 203)

#### Scenario: A fix where nothing names a stream

- **WHEN** the engine scenario `s120_a_base_place_forecast_in_conflict_launches_its_fix` launches the fix of a base place of no attached drive, and no selector gives `mend` or its repository a stream
- **THEN** the fix runs in `default`, from `default` (143, 203, S120)

### Requirement: A fix's brief carries the merge queue's words

A fix's brief SHALL be one line saying what the fix is for, a blank
line, and the merge queue's words whole. For a conflict, forecast or
found, the line SHALL ask the fix to merge the base's revision it takes
into the branch and commit it, resolving the files contested, before
anything else, naming each entry the conflict named; for a failure, to
make the branch pass the checks that failed (43, 112, 203; core.5,
core.36; sluice 65).

#### Scenario: The brief of a forecast conflict's fix

- **WHEN** a forecast conflict of `train/spring` with `main` at `c0ffee` on `README.md` launches `mend--spring-1`
- **THEN** its brief's first line asks it to merge `main` at `c0ffee` into `train/spring` and commit it, resolving `README.md`, before anything else, and the merge queue's words follow, naming `README.md` and `c0ffee` (112, 203)

#### Scenario: The brief of a fix after a named entry landed

- **WHEN** the unit test `a_fix_after_a_named_entry_landed_names_it_and_its_revision` words the fix of `train--spring`'s submission that conflicted on `README.md` with the entry of `bolt/ahead`, which then landed on `main`, `main` standing at `d00d`, which holds it
- **THEN** the brief's first line asks `mend--spring-1` to take `main` at `d00d` into `train/spring`, naming the entry by its id with `bolt/ahead` and that `main` holds it at `d00d`, resolving `README.md`, before anything else, and the merge queue's words follow, naming the entry (203; sluice 65)

### Requirement: A base place's fixes run one at a time

While a fix of a base place is live, a settle SHALL launch no second fix
for it and ask no forecast. Once the fix lands, the base place SHALL be
forecast at its next settle, and SHALL wait on its caller where that
forecast is clear, its submission still its caller's retry (111, 203;
core.6).

#### Scenario: The fix lands and the forecast is clear

- **WHEN** `mend--spring-1` runs, lands on `train/spring`, and is tidied, the fake merge queue then forecasts `train/spring` clear, and the caller retries `train--spring`'s submission, which lands
- **THEN** no forecast was asked while `mend--spring-1` was live, the settle after its landing asked one, `train--spring` waited on its caller once it was clear, and the retry submitted `train/spring` named, which landed (111, 203, S120)

### Requirement: Each forecast and each failure launches one fix at most

A forecast whose head and base's revision are a fix's cause, or a
failure whose submission is one, SHALL launch nothing more. A fix SHALL
be written onto its base place by compare-and-set before it is launched;
a settle that finds a fix written with no place standing SHALL launch
it, and a launch refused because the fix's place now stands SHALL take
that place as the fix (3, 17, 74, 75, 203).

#### Scenario: Two settles at once

- **WHEN** two settles of every place run side by side and each reads the same forecast conflict of `train/spring`
- **THEN** one fix, `mend--spring-1`, is launched, and `train--spring` holds one fix (17, 75)

#### Scenario: A launch that died between its writing and its making

- **WHEN** a settle wrote fix 1 onto `train--spring` and its command died before it launched, and a settle runs
- **THEN** that settle launches `mend--spring-1`, and `train--spring` holds one fix (17, 74)

### Requirement: A dropped fix leaves its base place waiting on its caller

Once a fix is dropped, its base place SHALL wait on its caller with
words naming the fix and that it was dropped, and SHALL launch no fix
again until its branch's head or its base's revision moves (130, 203).

#### Scenario: A fix dropped

- **WHEN** the caller drops `mend--spring-1`, and three settles run while the fake merge queue forecasts the same head of `train/spring` in conflict with `main` at `c0ffee`
- **THEN** no second fix is launched, and `train--spring` waits on its caller with words naming `mend--spring-1` and that it was dropped; when `main` moves to `d00d` and the forecast conflicts there, the next settle launches `mend--spring-2` (130, 203)

### Requirement: A base place's fixes count toward its kind's bound

Each fix SHALL hold the base's revision it was launched against, and
count toward its kind's bound, flume's default for a stage's where the
kind gives none, among the fixes against that revision. A conflict or
failure read at a revision whose fixes spent the bound SHALL launch
nothing: the base place SHALL wait on its caller with the merge queue's
words and the bound spent, stalling as any wait on its caller does. A
newer revision SHALL start a new count (23, 43, 58, 130, 131, 203).

#### Scenario: The bound spent

- **WHEN** `train` names `mend` with a bound of 1, `mend--spring-1`, launched against `main` at `c0ffee`, was dropped, a change then lands on `train/spring`, the fake merge queue forecasts its new head in conflict with `main` still at `c0ffee`, a settle runs, and six minutes pass
- **THEN** no fix is launched, `train--spring` waits on its caller with the merge queue's words and that its kind's 1 fix was launched, as many as it allows, it is stalled, and `ops` is delivered the stall once (43, 130, 203)

#### Scenario: A newer revision starts a new count

- **WHEN** the bound of 1 is spent against `c0ffee` as above, then `main` moves to `d00d` and the fake merge queue forecasts `train/spring` in conflict there
- **THEN** the next settle launches `mend--spring-2`, which holds `d00d` as the revision it was launched against (203)

### Requirement: A fix whose launch is refused counts and leaves its base place waiting

A fix whose launch is refused SHALL count toward its kind's bound and be
held refused with the refusal's words, and its base place SHALL wait on
its caller with them (3, 4, 203).

#### Scenario: A refused launch

- **WHEN** the branch `mend/spring-1` already stands, and a forecast conflict of `train/spring` is read
- **THEN** the launch of `mend--spring-1` is refused naming the branch, `train--spring` holds fix 1 refused with those words and waits on its caller with them, and the next settle, reading the same forecast, launches nothing more (3, 203)

### Requirement: A caller asks a base place to take its base in

The core SHALL take a caller's ask that a base place take its base in
by submitting the base, named by its branch at the revision the merge
queue's base reads for it, to the base place's own branch through the
merge queue seam's take, from the repository, the place recorded as the
submitter, holding no wait on the verdict. It SHALL start no agent and
no stage, and take nothing in on its own (1, 111, 117, 212).

#### Scenario: A take asked of a base place waiting on its caller

- **WHEN** `train--spring` waits on its caller on `main`, `main` has moved to `d00d` since its launch, and the caller asks `train--spring` to take its base in
- **THEN** the fake merge queue logs `take main into train/spring`, the answer names take 1 of `main` at `d00d`, open, no agent starts, and status gives the take open (212)

#### Scenario: A take asked while a change works on its branch

- **WHEN** a change on `train/spring` still works and the caller asks `train--spring` to take its base in
- **THEN** the fake merge queue logs `take main into train/spring`, and the change goes on working (212)

### Requirement: A take is refused where its place cannot take it

An ask to take a base in SHALL be refused, naming why and submitting
nothing, for a place that is no base place, for a base place whose own
submission is open, for one whose work is over, and for one with a fix
live (63, 111, 203, 212).

#### Scenario: A take asked of a change

- **WHEN** the caller asks a live change place to take its base in
- **THEN** the ask is refused naming the change and that only a base place takes its base in, and the fake merge queue logs no take (212)

#### Scenario: A take asked while its submission is open

- **WHEN** the caller retried `train--spring`'s submission, the fake merge queue holds it under test, and the caller asks `train--spring` to take its base in
- **THEN** the ask is refused naming the open submission, and the fake merge queue logs no take (111, 212)

#### Scenario: A take asked while its fix is live

- **WHEN** `mend--spring-1` works for `train--spring` and the caller asks `train--spring` to take its base in
- **THEN** the ask is refused naming `mend--spring-1`, and the fake merge queue logs no take (203, 212)

### Requirement: An ask while a take is open answers that take

An ask to take a base in while a take of the same base place is open
SHALL answer that take, by its number, its submission and its state,
and SHALL submit nothing (212).

#### Scenario: Asked twice

- **WHEN** the caller asks `train--spring` to take its base in, the fake merge queue holds the take under test, and the caller asks again
- **THEN** the second answer names take 1 under test, and the fake merge queue logged one take (212)

### Requirement: The command that asks a take alone records its answer

While a command of flume host asks a take, no settle SHALL write that
take: the command alone SHALL record its answer
(`a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`).

#### Scenario: A settle while a take is asked

- **WHEN** the caller's take waits for the fake merge queue's answer, the merge queue's record holds a withdrawn take of its own, and a settle runs before the answer
- **THEN** the settle writes nothing of the take, and the answer is recorded as take 1 with its own entry's id (212)

### Requirement: A take that lands leaves the base place as before

A take read landed SHALL be held landed with its commit, and SHALL
deliver nothing, launch nothing and start no agent. The base place's
wait, its fixes, its forecast and its submission SHALL stay as they
were (203, 212).

#### Scenario: A clean take

- **WHEN** `train--spring` waits on its caller, the caller asks it to take its base in, and the fake merge queue lands the take as `e1e1`
- **THEN** status gives take 1 landed as `e1e1`, nothing is delivered for it, no place is launched, and `train--spring` waits on its caller as it did (212)

### Requirement: A take that conflicts or fails launches the fix

A take read in conflict or failed SHALL launch the fix the base place's
kind names, inside the settle that reads it, as a conflicting or failed
submission launches it: by compare-and-set, once for the take, counting
toward the kind's bound, its cause the take's submission. While a place
on its branch is being made or live, the fix SHALL wait for the first
settle after none is. Where the kind names no fix, the base place
SHALL wait on its caller with the merge queue's words (112, 203, 212).

#### Scenario: A conflicting take launches mend

- **WHEN** `train` names `mend`, the caller asks `train--spring` to take its base in, and the fake merge queue's record finds the take in conflict on `README.md` against `main` at `c0ffee`
- **THEN** the settle that reads it launches `mend--spring-1` on `train/spring`, its cause the take's conflict, and no agent starts in `train--spring` (112, 203, 212)

#### Scenario: A failed take launches mend

- **WHEN** `train` names `mend`, and the fake merge queue's record fails `train--spring`'s take naming the check `test`
- **THEN** the settle that reads it launches `mend--spring-1`, its cause the take's failure, and a second settle launches nothing more (203, 212)

#### Scenario: A failed take with no fix kind

- **WHEN** `train` names no fix kind, and the fake merge queue's record fails `train--spring`'s take naming the check `test`
- **THEN** no place is launched, and `train--spring` waits on its caller with words naming the take and `test` (203, 212)

#### Scenario: A conflicting take while a change works

- **WHEN** `train` names `mend`, a change on `train/spring` is live, and the fake merge queue's record finds a take of `main` into `train/spring` in conflict on `README.md`
- **THEN** no fix is launched while the change works; the settle after the change lands launches `mend--spring-1`, its cause the take's conflict (203, 212)

### Requirement: No fix is launched for a take's conflict that is over

A take's conflict SHALL launch its fix, at once or after its wait, only
where the branch lacks the base's revision the conflict was found at,
read at the branch's head where the merge queue says it lives. Where the
branch holds it, nothing SHALL be launched and the wait SHALL end. Where
the head cannot be read, the fix SHALL wait for the next settle
(`a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time`).

#### Scenario: A fix lands while a second one waits

- **WHEN** `mend--spring-1` works, a second take of `main` conflicts at `d00d` so its fix waits, and `mend--spring-1` lands holding `d00d`
- **THEN** the next settle launches nothing, and the wait has ended (203, 212)

#### Scenario: An old conflict read after a newer take landed

- **WHEN** the entry of `train--spring`'s open take is found in conflict, a newer take of the same revision of `main` lands, and two settles run
- **THEN** the first settle holds take 1 in conflict, the second counts the newer take as landed, and no fix is launched (203, 212)

#### Scenario: The merge queue's old take read in conflict

- **WHEN** a take of `main` that the merge queue made is open, a newer take lands holding `d00d`, the older is then found in conflict at `d00d`, and two settles run
- **THEN** the first settle holds the older in conflict at `d00d`, the second counts the newer take, and no fix is launched (203, 212)

#### Scenario: A conflicting take whose branch cannot be read

- **WHEN** a take of `main` conflicts while the head of `train/spring` cannot be read, two settles run, and the head can then be read
- **THEN** the two settles launch nothing and the fix waits, and the next settle launches `mend--spring-1` (203, 212)

### Requirement: A failed take's fix is launched unless the branch has moved since

A failed take gives no revision of the base, so its fix SHALL be
launched unless the branch has moved since: a newer take landed, or its
head is no longer the one held as the fix began to wait. A wait that
ends so SHALL leave the base place waiting on its caller, saying that
the branch has moved
(`a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time`).

#### Scenario: A failed take while a change works

- **WHEN** a take of `main` fails naming the check `test` while a change on `train/spring` works, and the change is then dropped, or lands
- **THEN** the settle after the drop launches `mend--spring-1`; the settle after the landing launches nothing, and `train--spring` waits on its caller with words naming `test` and that the branch has moved since (203, 212)

### Requirement: A take's fix's brief carries the merge queue's words

A take's fix's brief SHALL be one line saying what the fix is for, a
blank line, and the merge queue's words whole. For a take in conflict,
the line SHALL ask the fix to merge the base's revision the words name
into the branch and commit it, resolving the files contested, before
anything else; for a failed take, to merge that revision in and make
the branch pass the checks that failed (112, 203, 212; core.36).

#### Scenario: The brief of a conflicting take's fix

- **WHEN** a take of `main` into `train/spring` found in conflict on `README.md` at `c0ffee` launches `mend--spring-1`
- **THEN** its brief's first line asks it to merge `main` at `c0ffee` into `train/spring` and commit it, resolving `README.md`, before anything else, and the merge queue's words follow, naming `README.md` and `c0ffee` (112, 212)

#### Scenario: The brief of a failed take's fix

- **WHEN** a take of `main` into `train/spring` failed naming the check `test` launches `mend--spring-1`
- **THEN** its brief's first line asks it to merge `main` into `train/spring` and make it pass the checks that failed when the merge queue took it in, and the merge queue's words follow, naming `test` (112, 212)

### Requirement: A take refused or withdrawn leaves the base place as it was

A take the merge queue refuses at its submit, or withdraws, SHALL be
held refused or withdrawn with the merge queue's words, SHALL launch
nothing, and SHALL leave the base place's wait, its fixes and its
submission as they were (43, 212).

#### Scenario: A take refused

- **WHEN** the fake merge queue refuses `train--spring`'s take with `main is not a branch train/spring takes`
- **THEN** the answer is the take refused with those words, status gives take 1 refused with them, nothing is launched, and `train--spring` waits as it did (212)

#### Scenario: A take withdrawn

- **WHEN** the fake merge queue's record gives `train--spring`'s take withdrawn, and a settle runs
- **THEN** status gives take 1 withdrawn, nothing is launched, and `train--spring` waits as it did (212)

### Requirement: A take that does not land is delivered once

A take read in conflict, failed, refused or withdrawn SHALL be
delivered once to the base place's recipients as an end of the take, by
its number, with the merge queue's words. A take that lands SHALL be
delivered to no one (43, 212).

#### Scenario: A failed take delivered

- **WHEN** `train--spring`'s recipient is `ops`, and the fake merge queue's record fails its take naming the check `test`, and three settles run
- **THEN** `ops` is delivered the end of take 1 once, its words naming `test`, and a landed take later is delivered to no one (43, 212)

### Requirement: No settle takes a base in

A settle SHALL never ask a take of a base place, whatever its base's
revision, and a take SHALL be asked only by its caller (1, 212).

#### Scenario: Twenty settles behind main

- **WHEN** `train--spring` waits on its caller, `main` moves ahead of it, and twenty settles run with no ask
- **THEN** the fake merge queue logs no take (212)

### Requirement: A conflict that names a queued entry waits on it

Where a take's, a forecast's or a submission's conflict names an entry
still in the merge queue, the base place SHALL hold a wait on the
entries named: each by its id and what submitted it, the branch whose
queue holds them, the base's revision tested against, and since when.
While it waits it SHALL launch no fix and ask no forecast, and each
settle SHALL read each named entry by its id and nothing else of the
queue (203, 210, 212; sluice 65).

#### Scenario: A submission in conflict with an entry ahead

- **WHEN** a submission of `bolt/ahead` to `main` waits in the fake merge queue, the caller retries `train--spring`'s submission, the fake merge queue's record finds it in conflict on `README.md` with that entry, and two settles run
- **THEN** no fix is launched and no forecast is asked; the fake merge queue logs `read_entry #<id> of main` for that entry at each settle; and status gives `train--spring` waiting on the merge queue on that entry, `bolt/ahead`, queued on `main`, since the settle that read the conflict (203; sluice 65)

#### Scenario: A forecast in conflict with an entry ahead

- **WHEN** a submission of `bolt/ahead` to `main` waits in the fake merge queue, and the fake merge queue forecasts `train/spring` in conflict on `README.md` with that entry, and two settles run
- **THEN** the first settle holds the forecast and the wait on the entry, launches nothing, and the second asks no forecast and reads the entry by its id (203, 210)

#### Scenario: A retry while it waits on an entry

- **WHEN** `train--spring` waits on the entry of `bolt/ahead` that its submission's conflict named, and the caller retries its submission
- **THEN** the retry submits `train/spring` by name, and status gives no wait on the entry after it (111, 203)

### Requirement: Once a named entry lands, the fix takes the revision that holds it

Once each entry a conflict named is decided and one landed, the fix
SHALL take the base at its revision in the host's copy once it holds
each landing on the base, read with no call to a remote, its cause what found the
conflict, launched as any fix is (203, 212; sluice 65).

#### Scenario: A conflict with an entry that then lands

- **WHEN** `train--spring`'s submission conflicted on `README.md` with the waiting entry of `bolt/ahead`, the fake merge queue then lands that entry on `main` as `d00d`, and a settle runs
- **THEN** that settle launches `mend--spring-1`, its cause the conflicting submission, holding `d00d` as the revision it was launched against, its brief asking it to take `main` at `d00d` into `train/spring`, naming the entry; and the fake fetcher was asked no head (203, 212)

### Requirement: No fix is launched where the branch holds each named landing

For a submission's or a forecast's conflict, where the branch's head
already holds the landing of each named entry that landed, no fix SHALL
run, wherever the base stands. The base place SHALL wait on its caller's
retry, with words naming each landing by its commit. The head SHALL be
read once for every landing (203, 212; sluice 65;
`a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time`).

#### Scenario: The branch holds it already

- **WHEN** `train--spring`'s submission conflicted with the waiting entry of `bolt/ahead`, which then lands on `main` as `d00d`, and a take of `main` at `d00d` lands on `train/spring` before the next settle
- **THEN** no fix is launched, and `train--spring` waits on its caller's retry of its submission (203, 212)

#### Scenario: The branch holds the landing and the base moved on

- **WHEN** `train--spring`'s submission, or its forecast, conflicted with the waiting entry of `bolt/ahead`, which then lands on `main` as `d00d`, `train/spring` takes `d00d` in, `main` moves on, and a settle runs
- **THEN** no fix is launched, and `train--spring` waits on its caller's retry with words naming the entry and `d00d`, and not `main`'s newest revision (203, 212)

#### Scenario: The branch lacks one of two landings

- **WHEN** `train--spring`'s submission conflicted with two waiting entries that both land on `main`, `train/spring` holds the landing of the first or of neither, `main` moves on, and a settle runs
- **THEN** that settle launches `mend--spring-1` at `main`'s newest revision, its brief naming both entries (203, 212)

#### Scenario: The branch's head is read once for every landing

- **WHEN** `train--spring`'s submission conflicted with two waiting entries that both land on `main`, `train/spring` holds both landings where the merge queue says it lives and the host's copy of it lacks them, and that head is refused at one settle and read at the next
- **THEN** the first settle writes nothing and the wait stands; the second asks the fake fetcher one head, launches no fix, and `train--spring` waits on its caller's retry with words naming both landings (203, 212)

### Requirement: A contested take that is over launches no fix

Once a named entry of a take's conflict landed, no fix SHALL run where
the branch holds the base's revision the conflict was found at, and the
base place SHALL wait on its caller's retry. The branch's head SHALL be
read where the merge queue says it lives, for any conflict that named an
entry, and where it cannot be read the next settle SHALL ask again
(203, 212; sluice 65).

#### Scenario: A contested take that is over

- **WHEN** a take of `main` at `d00d` conflicted with a waiting entry of `train/spring`'s own queue, that entry then lands, `main` moves on, and `train/spring` holds `d00d`
- **THEN** no fix is launched; where `train/spring` lacks `d00d`, `mend--spring-1` is launched (203, 212)

### Requirement: Once each named entry left the queue unlanded, the base place waits on its caller

Once each entry a submission's or a take's conflict named has left the
queue and none landed, the base place SHALL wait on its caller, for a
submission on the retry of it, with words naming each entry and that
none landed, and SHALL submit nothing on its own. A forecast's wait
whose entries left unlanded SHALL end, and the next settle SHALL
forecast again (111, 203, 212; sluice 65).

#### Scenario: A conflict with an entry that leaves the queue unlanded

- **WHEN** `train--spring`'s submission conflicted on `README.md` with the waiting entry of `bolt/ahead`, the fake merge queue then withdraws that entry, and ten settles run
- **THEN** no fix is launched, the fake merge queue logs no submit of `train/spring`, and status gives `train--spring` waiting on its caller's retry with words naming the entry and that it left the queue unlanded; the caller's retry then submits `train/spring` by name (111, 203)

### Requirement: A take cut off is followed or refused with words

The next settle of a base place whose take was cut off by flume host's end SHALL read the merge queue's takes of its base. The take's own entry there SHALL be followed as any take's. Where they hold none, the take SHALL be refused, saying that flume host ended before the merge queue answered, so its caller can ask again. Where they cannot be read, the take SHALL stay as it is (`a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`).

#### Scenario: The merge queue made the take

- **WHEN** the engine scenario `take: a take a stop cut off is followed from the merge queue's records, or refused where they hold none` stops a base place's take at the fake merge queue, which makes its entry all the same, starts the host again and settles
- **THEN** the entry is the base place's take, counted once, and the fake merge queue was given one take

#### Scenario: The merge queue never got the take

- **WHEN** the same scenario stops a take before the fake merge queue makes anything of it, starts the host again, settles, and has the caller ask the take again
- **THEN** the settle holds the take refused with those words and launches no fix, and the caller's second ask is taken

### Requirement: A base place the merge queue holds nothing of takes launches on its branch

A launch on a base place's branch SHALL be refused for its open submission only while the merge queue has that submission, and SHALL be taken while the base place waits on its caller because the merge queue holds nothing of it (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: A fix launched on a bolt that waits

- **WHEN** the engine scenario "base place: a launch on the branch of one the merge queue holds nothing of is taken" launches a fix on `train/spring` while `train--spring`'s submission is open, and again once a settle read that the merge queue holds nothing of it
- **THEN** the first launch is refused naming the submission, and the second is taken

### Requirement: A base place the merge queue holds nothing of can take its base in

An ask to take a base in SHALL be refused for the base place's own submission only while that submit is being asked or was cut off, or while the merge queue has that submission (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: A take of a bolt that waits

- **WHEN** the engine scenario "base place: a take of one the merge queue holds nothing of is taken" asks `train--spring` to take `main` in while its submission is open, and again once a settle read that the merge queue holds nothing of it
- **THEN** the first ask is refused naming the open submission, and the fake merge queue logs one take, the second's

### Requirement: A base place whose submission waits on a held branch is told of

Where a hold on its base keeps a base place's submission waiting, the settle SHALL tell the base place's recipients once for the hold, read from the merge queue's record, since no inbox gives an outcome of a submission by name. It SHALL launch no fix for it (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: A submission by name

- **WHEN** the engine scenario "branch held: a base place's submission is told of from the record" holds `main` with the submission of `train--spring` open, and settles twice
- **THEN** its recipient is delivered one end naming `main`, the check and the file, no fix is launched, and nothing is confirmed

### Requirement: A base place whose take waits on its own held branch is told of

Where a hold on a base place's own branch keeps its open take waiting, the settle SHALL tell the base place's recipients once for the hold. The take SHALL stay open, and no fix SHALL be launched for it (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`).

#### Scenario: A take behind a hold

- **WHEN** the engine scenario "branch held: a base place's take is told of from the record" holds `train/spring` with a take of `main` open, settles twice, ends the hold and lets the take land
- **THEN** the recipient is delivered one end naming `train/spring`, the check and the file, the take has no verdict until it lands, and no fix is launched

### Requirement: A fix waits while the merge queue cannot be read

A fix whose launch is refused since the merge queue could not be read, or since the host's fetcher refused the head of its base or the record of the repository's default branch, SHALL stay its base place's live fix, with no other launched beside it. Each later settle SHALL launch it again, and flume's log SHALL say once why it waits.

#### Scenario: The merge queue away as a fix is launched

- **WHEN** a forecast conflict of `train/spring` is read while the merge queue cannot read that branch's records, three settles run, the branch then reads while the fetcher refuses its head for three settles more, and the fetcher then answers
- **THEN** `train--spring` holds fix 1 live and no `mend--spring-1` stands, the log says once that it waits, and the next settle launches `mend--spring-1`

### Requirement: Each take of a base place's branch is read from the merge queue's record

Each settle of a live base place SHALL read the newest take of its base into its branch from the merge queue seam's read-taken, never from an inbox, whoever made it: a take its caller asked, or one the merge queue made after a landing on its base. It SHALL act on each take once, and SHALL follow every take of its branch from its launch on (99, 133, 203, 212).

#### Scenario: Read under test, then landed

- **WHEN** the caller asks `train--spring` to take its base in, a settle runs while the fake merge queue holds the take under test, the fake merge queue then lands it, and two settles run
- **THEN** the first settle reads the take open, the second reads it landed, the third acts on nothing, and no inbox was asked for `train--spring` (99, 133, 212)

#### Scenario: A take the merge queue made after a landing

- **WHEN** no caller asked `train--spring` a take, and the fake merge queue's record holds a take of `main` into `train/spring` that it made, found in conflict on `README.md` against `main` at `d00d`, and two settles run
- **THEN** the first settle holds it as take 1, its revision `d00d`, and launches `mend--spring-1`, its cause the take's conflict; the second launches nothing more (203, 212)

### Requirement: An open take is followed by the entry that it holds

Where the newest entry is another than the one an open take holds, the settle SHALL read the held entry by its id and act on its outcome, and the newer entry SHALL be a new take from the next settle on. Where the merge queue no longer holds that entry, the take SHALL be held refused, saying so, and its caller can ask again. Where it could not be read, the settle SHALL act on nothing (`a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`).

#### Scenario: A newer take landed over a withdrawn one

- **WHEN** the entry of `train--spring`'s open take is withdrawn, a newer take of `main` lands, and two settles run
- **THEN** the first settle holds take 1 withdrawn, and the second counts the newer entry as take 2, landed (99, 212)

#### Scenario: A take whose entry is gone

- **WHEN** the fake merge queue no longer holds the entry of `train--spring`'s open take, a settle runs while the merge queue cannot be read, and another once it can
- **THEN** the first settle leaves the take open, the second holds it refused saying that the merge queue no longer holds its entry and launches nothing, and the caller's second ask is taken as take 2 (212)

### Requirement: A fix carries its base place's rules

The fix that flume launches for a base place SHALL name the rules that the base place's launch named, in the same order.

#### Scenario: A fix of a bolt with rules

- **WHEN** the engine scenario "piece rules: a bolt's fix gets them" launches a base place with a rule, and its submission fails so that flume launches its fix
- **THEN** the fix's place names that rule, and the sources of its agent's context are given that name

### Requirement: A base place's fix gets its goals and its intent's words

A fix that Flume launches for a base place SHALL be launched with the goals that the base place's launch gave, and with the words that the base place keeps of its intent, their source and version with them. Where the base place's goals are its repository's or none, the fix SHALL take its own by a launch's order.

#### Scenario: A fix of a base place with goals

- **WHEN** the engine scenario "standing prompt: a fix carries its base place's goals and intent" has a forecast conflict launch the fix of a base place launched with goals and an intent's words, and of one whose goals are the repository's
- **THEN** the first fix's agent starts with the base place's goals and words, and the second's with the repository's goals as its own launch reads them

### Requirement: A failed check of a base launches nothing

flume SHALL read no verdict of a check that ran on a base after a landing, and SHALL launch no place for one that failed. The fix of such a base SHALL be a caller's launch on that base, with the failure's words as its brief.

#### Scenario: A base whose check failed after a landing

- **WHEN** a check of `main` fails after a landing, `flume host` settles its places, and a caller then launches a fix with `--base main` and the failure's words as its brief
- **THEN** no settle launches a place for the failure, and the caller's launch makes the one fix, its brief the words as given
