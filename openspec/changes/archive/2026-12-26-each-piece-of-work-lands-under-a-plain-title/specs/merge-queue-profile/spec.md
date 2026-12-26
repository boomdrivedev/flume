# Spec Delta

## ADDED Requirements

### Requirement: sluice's submit ask carries the subject

The sluice profile SHALL name the subject that a submission is given as the one line of `subject` in its `submit` ask, as given, and SHALL leave `subject` out where it is given none, as for a base place and a take (`a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict`).

#### Scenario: A subject, and none

- **WHEN** the unit test `a_submit_names_its_subject_and_a_take_none` submits a place under `feat: a place keeps its launch`, submits a base place by name and takes its base, through a stand-in sluice host that logs every ask
- **THEN** the first ask holds `"subject": ["feat: a place keeps its launch"]`, and the others hold no `subject`

#### Scenario: The landing's line in the pinned sluice

- **WHEN** the tools test `a_landing_names_its_places_subject` lands a place submitted under `feat: a place keeps its launch` through the pinned sluice
- **THEN** the first line of the landing commit holds that subject
