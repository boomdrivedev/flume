## MODIFIED Requirements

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

### Requirement: A take's outcome is read from the merge queue's record

Each settle of a live base place SHALL read the newest take of its base
into its branch from the merge queue seam's read-taken, never from an
inbox, whoever made it: a take its caller asked, or one the merge queue
made after a landing on its base. It SHALL act on each take once, and
SHALL never act on a take that was decided before the base place first
read its branch's takes (99, 133, 203, 212).

#### Scenario: Read under test, then landed

- **WHEN** the caller asks `train--spring` to take its base in, a settle runs while the fake merge queue holds the take under test, the fake merge queue then lands it, and two settles run
- **THEN** the first settle reads the take open, the second reads it landed, the third acts on nothing, and no inbox was asked for `train--spring` (99, 133, 212)

#### Scenario: A take the merge queue made after a landing

- **WHEN** no caller asked `train--spring` a take, and the fake merge queue's record holds a take of `main` into `train/spring` that it made, found in conflict on `README.md` against `main` at `d00d`, and two settles run
- **THEN** the first settle holds it as take 1, its revision `d00d`, and launches `mend--spring-1`, its cause the take's conflict; the second launches nothing more (203, 212)

#### Scenario: A held state written before

- **WHEN** a base place's held state written before this change holds no take, the fake merge queue's record holds a take of `main` into its branch decided in conflict before it, and a settle runs
- **THEN** the settle launches nothing for that take, and a take made after it is read and acted on once (61, 212)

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

## ADDED Requirements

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
conflict, launched as any fix is. Where the branch's head already holds
that revision, no fix SHALL run, and the base place SHALL wait on its
caller's retry (203, 212; sluice 65).

#### Scenario: A conflict with an entry that then lands

- **WHEN** `train--spring`'s submission conflicted on `README.md` with the waiting entry of `bolt/ahead`, the fake merge queue then lands that entry on `main` as `d00d`, and a settle runs
- **THEN** that settle launches `mend--spring-1`, its cause the conflicting submission, holding `d00d` as the revision it was launched against, its brief asking it to take `main` at `d00d` into `train/spring`, naming the entry; and the fake fetcher was asked no head (203, 212)

#### Scenario: The branch holds it already

- **WHEN** `train--spring`'s submission conflicted with the waiting entry of `bolt/ahead`, which then lands on `main` as `d00d`, and a take of `main` at `d00d` lands on `train/spring` before the next settle
- **THEN** no fix is launched, and `train--spring` waits on its caller's retry of its submission (203, 212)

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
