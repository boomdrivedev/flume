# Spec Delta

## ADDED Requirements

### Requirement: The type of the exit that says nothing was left to do

The seams SHALL pass a state's `nothing_exit` with its other parameters as a type that round-trips through JSON, left out where the state gives none, so that a kind and a held state written before read unchanged (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).

#### Scenario: Kept, and absent

- **WHEN** the unit test `a_stages_nothing_exit_is_held` writes a held state whose kind's command stage names the exit 3, reads it back, and reads one written with no such field
- **THEN** the first gives 3, and the second gives none and writes no `nothing_exit`
