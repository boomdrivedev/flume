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

- **WHEN** both changes have landed and six minutes pass with no retry and no hold
- **THEN** status gives `train--spring` waiting on its caller for its submission since the settle that read none live, stalled, and each recipient is delivered the stall once (43, 130, 203)

#### Scenario: Waiting on its take

- **WHEN** no place on `train/spring` is live, the caller asked `train--spring` to take its base in, the fake merge queue holds the take under test, and six minutes pass
- **THEN** status gives `train--spring` `waits_on` `merge_queue`, not stalled, and no stall is delivered; once the take lands it waits on its caller again (130, 212)
