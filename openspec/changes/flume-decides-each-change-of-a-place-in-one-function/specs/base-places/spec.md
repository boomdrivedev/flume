# Spec Delta

## ADDED Requirements

### Requirement: A base place waits on its units by name

A base place SHALL have one wait for each live place on its branch, which names that place, and SHALL never be stalled while one is open. A wait SHALL end once its place's work is over, and SHALL ask nothing (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: Two units, one after the other

- **WHEN** the unit test `a_base_place_waits_on_its_units_by_name` gives the function a base place with two live places on its branch, of which one lands and one is dropped, and lets an hour pass after each
- **THEN** each wait names its place and ends by itself, no question is asked, and nothing is stalled while one is open

### Requirement: A base place that the drive launched waits for the ask of its merge

With no live place on its branch, a base place whose launch has a lease SHALL wait for the ask of its merge and SHALL NOT be stalled, SHALL end that wait by a merge asked for in the drive's store or by a retry of its submission, and one that a caller launched by hand SHALL wait on that caller (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: After the last unit

- **WHEN** the same test lets an hour pass after the last of those places is over
- **THEN** the base place with a lease is not stalled, each of the two asks ends its wait, and one that was launched by hand waits on its caller and is stalled

## MODIFIED Requirements

### Requirement: Status says what a base place waits on

Status SHALL give a base place `worktree` false, its head as the merge
queue's held base reads its branch in the host's copy, reading nothing
at its location, asking the host's fetcher for no head and making no
call to a remote, and the live places whose base is its branch as
`on_branch`, both fields left out for every other place. It SHALL give
its wait as each wait on places, the merge queue or its caller is given
(56, 58, 61, 80, 126, 130, 203, 212).

#### Scenario: Waiting on its places

- **WHEN** two changes on `train/spring` are live and status is asked of `train--spring` an hour after its launch
- **THEN** it gives `worktree` false, `waits_on` `places`, `on_branch` naming both changes, the head the fake merge queue holds for `train/spring` with no `head` asked of the fake fetcher, and no stall; its line ends `2 on its branch · open`; and a change's status gives neither `worktree` nor `on_branch` (56, 61, 130, 203)

#### Scenario: Waiting on its caller

- **WHEN** both changes have landed and six minutes pass with no retry
- **THEN** status gives `train--spring` waiting on its caller for its submission since the settle that read none live, stalled, and each recipient is delivered the stall once (43, 130, 203)

#### Scenario: Waiting on its take

- **WHEN** no place on `train/spring` is live, the caller asked `train--spring` to take its base in, the fake merge queue holds the take under test, and six minutes pass
- **THEN** status gives `train--spring` `waits_on` `merge_queue`, not stalled, and no stall is delivered; once the take lands it waits on its caller again (130, 212)
