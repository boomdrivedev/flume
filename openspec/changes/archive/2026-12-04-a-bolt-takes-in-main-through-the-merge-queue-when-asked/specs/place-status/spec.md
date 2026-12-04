## ADDED Requirements

### Requirement: Status gives a base place's take

Status SHALL give a base place that was asked a take its `take`: the
take's number, its submission by the merge queue's id, the base's
revision it took, when it was asked, and its state, open, held, landed
with its commit, failed, in conflict with its files, refused or
withdrawn, with the merge queue's words. `take` SHALL be left out of
every place asked none, the JSON form only gaining fields (56, 61,
212).

#### Scenario: A take open, then landed

- **WHEN** the caller asked `train--spring` to take `main` in at `d00d`, the fake merge queue holds the take under test as `#4`, and status is asked, then the take lands as `e1e1` and status is asked again
- **THEN** the first gives `take` 1, submission `4`, revision `d00d`, when it was asked, and open; the second gives it landed with commit `e1e1`; the person's form says `take 1 of main landed as e1e1` (56, 212)

#### Scenario: Left out of other places

- **WHEN** status is asked of a change and of a base place asked no take
- **THEN** neither gives `take` (61)
