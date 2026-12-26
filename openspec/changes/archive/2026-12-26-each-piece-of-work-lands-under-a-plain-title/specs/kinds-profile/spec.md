# Spec Delta

## ADDED Requirements

### Requirement: What a kind lands as is read through weir's crate

The kinds profile SHALL give a kind's `lands_as`, as `weir-kinds` reads it, for a simple kind and for a statechart kind, and none where the kind gives none. flume SHALL judge no value of it itself (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: Both formats, given and left out

- **WHEN** the unit test `a_kind_gives_what_it_lands_as` reads a simple kind and a statechart kind that each land with `lands_as = "feat"`, and one of each that lands with none
- **THEN** the first two give `feat` and the others none

#### Scenario: A kind kept by an older flume

- **WHEN** the unit test `a_kind_kept_with_no_type_reads` reads a kind that a place kept before flume read `lands_as`
- **THEN** it reads whole, and gives none
