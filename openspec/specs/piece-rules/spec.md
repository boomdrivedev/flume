# piece-rules Specification

## Purpose
What Flume does with the names of the rules that a launch gives for its work: it hands them to the sources that a stage's context asks.

## Requirements

### Requirement: The names of the work's rules go to each source

Flume SHALL hand the names of the rules that the launch gave, in the launch's order, to the command of each source that a stage's context asks, and SHALL read no rule itself. A stage whose context asks no command SHALL start with no word of them (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`).

#### Scenario: What a command reads

- **WHEN** the engine scenario "stage context: a source gets its entry and the work's rules" launches a place with the rules `b-rule@2` and `a-rule@1`, of a kind whose stage asks a command
- **THEN** the command reads both names, in that order

#### Scenario: A stage that asks none

- **WHEN** the engine scenario "stage context: each stage of a statechart gets its own list" starts a stage whose list is empty
- **THEN** no command is run for it
