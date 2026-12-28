# Spec Delta

## MODIFIED Requirements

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
