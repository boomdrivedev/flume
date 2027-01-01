# Spec Delta

## ADDED Requirements

### Requirement: A launch whose stage cannot propose makes nothing

A launch SHALL be refused, naming the kind and the stage, and SHALL leave nothing made, where a stage proposes and the repository binds no claims profile or one flume does not hold, where the claims profile does not serve the repository, or where a stage that proposes repeats (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: No claims profile

- **WHEN** a repository whose `[profiles]` table names no claims profile launches a kind whose stage `draft` delivers claims
- **THEN** the launch is refused naming the kind, draft and that the repository binds no claims profile for it to propose through, and the fakes record no make and no held state

#### Scenario: An origin the claims profile refuses

- **WHEN** the fake claim store refuses the repository with "boom finds no repository for this folder"
- **THEN** the launch is refused naming the kind, draft and those words, and nothing is made

#### Scenario: A repeating stage that proposes

- **WHEN** a kind's stage `build` repeats per task group and delivers claims
- **THEN** the launch is refused naming the kind, build, and that flume runs no repeating stage that proposes, and nothing is made

## MODIFIED Requirements

### Requirement: A place keeps its origin

A launch of a kind whose repository binds a claims profile SHALL keep one id for the place's claims, its origin: the elaboration's id, else the origin of the earlier place for whose notes it is launched, else the place's own id in flume's store. Each later prompt and read of the place SHALL use that origin, and status SHALL give it (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`, `a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).

#### Scenario: The origin kept

- **WHEN** a place is launched for the elaboration `elb-1`, and flume host starts again
- **THEN** status gives the place's origin `elb-1`, and its stage's prompt and each read of its round name it

#### Scenario: A place of no elaboration

- **WHEN** a place is launched and names no elaboration
- **THEN** its origin is its own id in flume's store, and a second place of the same kind and name, launched once the first was tidied, has another

## REMOVED Requirements

### Requirement: A launch of a stage that cannot propose is refused whole

**Reason**: It refuses a launch for a kind of claim that the store does not keep, and a kind does not list the kinds of claims that its stages propose (`a-stages-end-takes-the-policy-auto-or-manual`).

**Migration**: "A launch whose stage cannot propose makes nothing" holds each other refusal.
