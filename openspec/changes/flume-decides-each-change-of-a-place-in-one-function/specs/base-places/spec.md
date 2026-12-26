# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: A base place's launch is refused for a fix kind flume could not launch

A base place's launch SHALL be refused whole, naming its kind's fix field and why, before the merge queue opens anything, where the name resolves to no kind, to a kind that does not land, to a kind with no stages, to a kind flume does not run, or to a kind that reads a change while the repository binds no change profile (4, 23, 203; core.8).

#### Scenario: A fix kind that resolves to nothing

- **WHEN** `train` names `mend` the kind of its fixes, no declaration holds a kind `mend`, and `train--spring` is launched
- **THEN** the launch is refused naming `train`'s fix kind and that no kind `mend` resolves, the fake merge queue logs no open, and no place of it stands on the host (4, 154; core.8)

#### Scenario: A fix kind with no stages

- **WHEN** `train` names `train` itself the kind of its fixes, and `train--spring` is launched
- **THEN** the launch is refused naming `train`'s fix kind and that a kind with no stages runs no fix, and nothing is made (4, 23)

## REMOVED Requirements

### Requirement: A take's outcome is read from the merge queue's record

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "Each take of a base place's branch is read from the merge queue's record".

### Requirement: An open take is followed by its own entry

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "An open take is followed by the entry that it holds".
