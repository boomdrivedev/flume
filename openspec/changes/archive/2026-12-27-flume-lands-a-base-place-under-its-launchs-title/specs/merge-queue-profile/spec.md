# Spec Delta

## MODIFIED Requirements

### Requirement: sluice's submit ask carries the subject

The sluice profile SHALL name the subject that a submission is given as the one line of `subject` in its `submit` ask, as given, for a place's worktree and for a base place's branch by name alike. It SHALL leave `subject` out where it is given none, as for a base place launched with no title and for a take (`a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict`).

#### Scenario: A subject, and none

- **WHEN** the unit test `a_submit_names_its_subject_and_a_take_none` submits a place under `feat: a place keeps its launch`, submits a base place by name under `chore(bolt): people sign in with a passkey`, submits a base place by name with no subject and takes its base, through a stand-in sluice host that logs every ask
- **THEN** the first two asks hold `"subject": ["feat: a place keeps its launch"]` and `"subject": ["chore(bolt): people sign in with a passkey"]`, and the others hold no `subject`

#### Scenario: The landing's line in the pinned sluice

- **WHEN** the tools test `a_landing_names_its_places_subject` lands a place submitted under `feat: a place keeps its launch` through the pinned sluice
- **THEN** the first line of the landing commit holds that subject

#### Scenario: A base place's line in the pinned sluice

- **WHEN** the tools test `a_base_places_branch_over_a_scratch_repository` lands `train/a` on main, submitted by name under `chore(bolt): people sign in with a passkey`, through the pinned sluice
- **THEN** the first line of the landing commit on main holds that subject
