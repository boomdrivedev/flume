# Spec Delta

## ADDED Requirements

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
