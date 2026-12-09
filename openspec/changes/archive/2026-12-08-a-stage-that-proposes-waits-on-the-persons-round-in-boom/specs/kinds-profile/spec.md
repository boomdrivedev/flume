# Spec Delta

## ADDED Requirements

### Requirement: A stage's proposes read through weir's crate

The kinds profile SHALL read the kinds of claims a stage proposes from weir-kinds' `Stage`'s `proposes` alone, at the revision the tree pins, in the order written. A stage that leaves it out or declares it empty SHALL propose nothing, a held state written before SHALL read none, and flume's own kinds SHALL propose nothing (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: A stage that proposes read

- **WHEN** a scratch repository's declaration gives its conversation stage `conclude` `proposes = ["narrative", "decision"]`, its stage `review` `proposes = []`, and its stage `gather` no `proposes`
- **THEN** the kind is read with conclude proposing `narrative` then `decision`, and review and gather proposing nothing

#### Scenario: A proposes weir refuses

- **WHEN** a scratch repository's declaration gives a stage `proposes = "decision"`
- **THEN** a launch of its kind is refused naming the stage's field `proposes`, and nothing is made

#### Scenario: flume's own kinds propose nothing

- **WHEN** each of flume's own kinds is read
- **THEN** none of its stages proposes

#### Scenario: A stage held before

- **WHEN** a held state written before this change, its stages with no `proposes`, is read
- **THEN** each of its stages proposes nothing, and written again it reads the same

### Requirement: The binding names a claims profile

The binding SHALL take `claims` from the `[profiles]` table as it takes `merge_queue`, a profile's name. A table that names none SHALL leave the claims seam unbound, and a value that is not a profile's name SHALL be refused naming `profiles.claims` (`each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`).

#### Scenario: A repository that binds boom

- **WHEN** a scratch repository's `.config/flume.toml` gives `[profiles] claims = "boom"`
- **THEN** its binding names the claims profile `boom`

#### Scenario: A repository that binds no claims profile

- **WHEN** a scratch repository's `[profiles]` table names `place` and `merge_queue` alone
- **THEN** its binding names no claims profile

#### Scenario: A claims profile that is no name

- **WHEN** a scratch repository's `[profiles]` table gives `claims = 3`
- **THEN** reading its binding is refused naming `profiles.claims`
