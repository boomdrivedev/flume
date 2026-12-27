# Spec Delta

## ADDED Requirements

### Requirement: A repository names its goals' file

The kinds profile SHALL read `goals` of a repository's `[prompt]`, flume's own table of `.config/flume.toml`, as the path of a file, found as a stage's prompt is, and SHALL give its text as written with the kinds, at their revision. A value that is no string, or a file that the revision lacks or that lies outside the repository, SHALL fail the read, naming `prompt.goals`. A launch's declaration and a package SHALL give no goals.

#### Scenario: Goals read with the kinds

- **WHEN** the test `a_repositorys_goals_are_read_at_the_revision` reads a repository whose `[prompt] goals = "../GOALS.md"` is committed, and whose `GOALS.md` was changed after that revision
- **THEN** the read gives the text as the revision holds it

#### Scenario: Goals that cannot be read

- **WHEN** the same test reads `goals = 3`, a file that the revision lacks and `goals = "../../GOALS.md"`
- **THEN** each read fails, naming `prompt.goals`

### Requirement: A stage's standing instructions are read beside its declaration

The kinds profile SHALL read a stage's `standing`, the path of a file, as it reads the stage's `prompt`, for a simple kind's stage and for a statechart state's `params`, and SHALL give its text unfilled. A stage that names none SHALL have none. A file that cannot be read SHALL fail the read, naming the field.

#### Scenario: Both formats

- **WHEN** the test `a_stages_standing_instructions_are_read` reads a simple kind and a statechart kind, each with one stage that names `standing` and one that does not
- **THEN** the first stage of each gives the file's text as written, and the second gives none

#### Scenario: A file that the revision lacks

- **WHEN** the same test reads each format with `standing` naming a file that the revision lacks
- **THEN** each read fails, naming the stage's `standing`
