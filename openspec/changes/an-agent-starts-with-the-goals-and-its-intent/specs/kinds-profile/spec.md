# Spec Delta

## ADDED Requirements

### Requirement: A stage's standing instructions are read beside its declaration

The kinds profile SHALL read a stage's `standing`, the path of a file, as it reads the stage's `prompt`, for a simple kind's stage and for a statechart state's `params`, and SHALL give its text unfilled. A stage that names none SHALL have none. A file that cannot be read SHALL fail the read, naming the field.

#### Scenario: Both formats

- **WHEN** the test `a_stages_standing_instructions_are_read` reads a simple kind and a statechart kind, each with one stage that names `standing` and one that does not
- **THEN** the first stage of each gives the file's text as written, and the second gives none

#### Scenario: A file that the revision lacks

- **WHEN** the same test reads each format with `standing` naming a file that the revision lacks
- **THEN** each read fails, naming the stage's `standing`

