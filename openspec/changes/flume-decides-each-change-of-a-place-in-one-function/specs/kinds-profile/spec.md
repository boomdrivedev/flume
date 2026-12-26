# Spec Delta

## ADDED Requirements

### Requirement: What a stage proposes is read through weir's crate

The kinds profile SHALL read that a stage proposes from the deliverable `claims` of weir-kinds' `Stage` alone, and its `policy` from that `Stage` too, at the revision the tree pins. A stage that does not deliver `claims` SHALL propose nothing, and flume's own kinds SHALL propose nothing (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: A stage's policy read

- **WHEN** a scratch repository's declaration gives its stage `gather` `deliverables = ["commits"]` and no `policy`, its stage `review` `deliverables = ["claims"]` and `policy = "manual"`, and its stage `conclude` `policy = "manual"` and no deliverable
- **THEN** the kind is read with gather `auto` and review and conclude `manual`, and review alone proposes

#### Scenario: A policy weir refuses

- **WHEN** a scratch repository's declaration gives a stage `policy = "sometimes"`
- **THEN** a launch of its kind is refused naming the stage's field `policy`, and nothing is made

#### Scenario: flume's own kinds propose nothing

- **WHEN** each of flume's own kinds is read
- **THEN** none of its stages proposes

## MODIFIED Requirements

### Requirement: A base place's launch resolves the landing fix the profile reads

A base place launched under a kind the kinds profile read SHALL resolve the landing fix its kind names as a launch's whole identity resolves, at the version the identity names, and hold it with where it came from; a landing fix that resolves to no kind SHALL refuse the launch, naming it, before the merge queue opens anything (4, 21, 23, 154, 203; core.8, core.34).

#### Scenario: The landing fix held through the profile

- **WHEN** a scratch repository binds the fakes' merge queue and declares `train`, landing with `stages = []`, `landing_fix = "repo/mend@1"` and `max_landing_fixes = 2`, and `mend` at version 1, landing with one code stage delivering commits, and `train--spring` is launched on `main`
- **THEN** the launch is taken, the place holds `repo/mend@1` from the repository's declaration as the kind its fixes run as, and status gives `train--spring` that fix kind and a bound of 2 (21, 56, 203)

#### Scenario: A landing fix at a version the repository does not declare

- **WHEN** the scratch repository's `train` gives `landing_fix = "repo/mend@2"` while it declares `mend` at version 1, and `train--spring` is launched on `main`
- **THEN** the launch is refused naming `repo/mend@2` and that the repository declares `mend` at version 1, the fake merge queue logs no open, and no place of it stands on the host (4, 154; core.8, core.34)

## REMOVED Requirements

### Requirement: A stage's proposes read through weir's crate

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "What a stage proposes is read through weir's crate".
