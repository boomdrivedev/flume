# Spec Delta

## ADDED Requirements

### Requirement: A launch of a stage that cannot propose is refused whole

A launch SHALL be refused, naming the kind and the stage, and SHALL leave nothing made, where a stage proposes and the repository binds no claims profile or one flume does not hold, where the claims profile refuses the place's origin, where a stage proposes a kind of claim the profile does not keep, or where a stage that proposes repeats (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: No claims profile

- **WHEN** a repository whose `[profiles]` table names no claims profile launches a kind whose stage `conclude` proposes `decision`
- **THEN** the launch is refused naming the kind, conclude and that the repository binds no claims profile for it to propose through, and the fakes record no make and no held state

#### Scenario: An origin the claims profile refuses

- **WHEN** the fake claims refuse the place's origin with "boom finds no repository for this folder"
- **THEN** the launch is refused naming the kind, conclude and those words, and nothing is made

#### Scenario: A kind of claim the store does not keep

- **WHEN** conclude proposes `ruling`, and the fake claims keep `decision` and `narrative` alone
- **THEN** the launch is refused naming the kind, conclude and `ruling`, and nothing is made

#### Scenario: A repeating stage that proposes

- **WHEN** a kind's stage `build` repeats per task group and proposes `term`
- **THEN** the launch is refused naming the kind, build, and that flume runs no repeating stage that proposes, and nothing is made

### Requirement: A place keeps its origin

A launch of a kind with a stage that proposes SHALL keep its place's origin as the claims profile named it at the launch. Each later prompt and read of the place SHALL use that origin, and status SHALL give it (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).

#### Scenario: The origin kept

- **WHEN** a place is launched while the fake claims name its origin `elaboration:acme/study--cache`, and the fake claims then name another origin for it
- **THEN** status gives the place's origin `elaboration:acme/study--cache`, and its stage's prompt and each read of its round name it
