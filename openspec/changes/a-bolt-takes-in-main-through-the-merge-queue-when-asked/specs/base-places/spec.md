## ADDED Requirements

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

### Requirement: A take's outcome is read from the merge queue's record

Each settle of a base place whose take is open SHALL read the take from
the merge queue seam's read-taken of its branch, never from an inbox:
the newest submission of its base into its branch, a submission read
there before the take was asked never read as the take. It SHALL act on
each take's outcome once (99, 133, 203, 212).

#### Scenario: Read under test, then landed

- **WHEN** the caller asks `train--spring` to take its base in, a settle runs while the fake merge queue holds the take under test, the fake merge queue then lands it, and two settles run
- **THEN** the first settle reads the take open, the second reads it landed, the third acts on nothing, and no inbox was asked for `train--spring` (99, 133, 212)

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
toward the kind's bound, its cause the take's submission. Where the
kind names no fix, the base place SHALL wait on its caller with the
merge queue's words (112, 203, 212).

#### Scenario: A conflicting take launches mend

- **WHEN** `train` names `mend`, the caller asks `train--spring` to take its base in, and the fake merge queue's record finds the take in conflict on `README.md` against `main` at `c0ffee`
- **THEN** the settle that reads it launches `mend--spring-1` on `train/spring`, its cause the take's conflict, and no agent starts in `train--spring` (112, 203, 212)

#### Scenario: A failed take launches mend

- **WHEN** `train` names `mend`, and the fake merge queue's record fails `train--spring`'s take naming the check `test`
- **THEN** the settle that reads it launches `mend--spring-1`, its cause the take's failure, and a second settle launches nothing more (203, 212)

#### Scenario: A failed take with no fix kind

- **WHEN** `train` names no fix kind, and the fake merge queue's record fails `train--spring`'s take naming the check `test`
- **THEN** no place is launched, and `train--spring` waits on its caller with words naming the take and `test` (203, 212)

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

## MODIFIED Requirements

### Requirement: A base place is submitted by name on its caller's retry once no place on its branch is live

A base place SHALL never be submitted by a settle on its own. A retry
naming its submission SHALL be refused, naming them, while a place
whose base is its branch is live, or naming the take while a take of
its base is open, and otherwise SHALL submit its branch through the
merge queue seam by name, from the repository, at the revision the
merge queue's base reads for it, holding no wait (47, 49, 111, 117,
203, 212; core.6).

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

### Requirement: A settle forecasts a base place waiting on its caller

A settle of a live base place whose kind names a fix SHALL ask the
merge queue seam's forecast of its branch against its base, once, while
no place whose base is its branch is being made or live, its submission
is not open and no take of it is open. It SHALL ask none otherwise,
none for a base place whose kind names no fix, and none at a settle of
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

### Requirement: Status says what a base place waits on

Status SHALL give a base place `worktree` false, its head as the merge
queue's base reads its branch, reading nothing at its location, and the
live places whose base is its branch as `on_branch`, both fields left
out for every other place. It SHALL give its wait: on those places
while any is live, never stalled; on the merge queue while none is and
it is submitted or its take is open; and on its caller otherwise,
stalling as any wait on a caller does (56, 58, 61, 80, 126, 130, 203,
212).

#### Scenario: Waiting on its places

- **WHEN** two changes on `train/spring` are live and status is asked of `train--spring` an hour after its launch
- **THEN** it gives `worktree` false, `waits_on` `places`, `on_branch` naming both changes, the head the fake merge queue reads for `train/spring`, and no stall; its line ends `2 on its branch · open`; and a change's status gives neither `worktree` nor `on_branch` (56, 61, 130, 203)

#### Scenario: Waiting on its caller

- **WHEN** both changes have landed and six minutes pass with no retry and no hold
- **THEN** status gives `train--spring` waiting on its caller for its submission since the settle that read none live, stalled, and each recipient is delivered the stall once (43, 130, 203)

#### Scenario: Waiting on its take

- **WHEN** no place on `train/spring` is live, the caller asked `train--spring` to take its base in, the fake merge queue holds the take under test, and six minutes pass
- **THEN** status gives `train--spring` `waits_on` `merge_queue`, not stalled, and no stall is delivered; once the take lands it waits on its caller again (130, 212)
