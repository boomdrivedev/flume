# Spec Delta

## ADDED Requirements

### Requirement: Status gives the rules of a place

Status SHALL give the rules that a place's launch named, each as `<name>@<version>` in the launch's order, and none where it named none. The person's form SHALL give them on one line, `rules:`. Status SHALL run no command of the repository's.

#### Scenario: Rules in status

- **WHEN** the engine scenario "piece rules: status names them" launches a place with two rules and one with none, of a kind whose stage asks a command, and asks status
- **THEN** status gives the first place's two rules in order and the second none, and status runs no command

#### Scenario: Rules in the person's form

- **WHEN** the unit test `a_places_rules_line` forms a place with the rules `b-rule@2` and `a-rule@1`, and one with none
- **THEN** the first's lines give `rules: b-rule@2, a-rule@1`, and the second's give no such line
