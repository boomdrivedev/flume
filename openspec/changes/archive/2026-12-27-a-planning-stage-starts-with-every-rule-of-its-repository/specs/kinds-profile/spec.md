# Spec Delta

## ADDED Requirements

### Requirement: The repository's command for all its rules

The weir profile SHALL read `command` of the `[rules]` table of `.config/flume.toml` at the default branch as the host's copy holds it, with no call to a remote: the words of a command, one at least and none empty. A repository with no such file, table or key SHALL give no command. A value of another form, and a key of the table other than `command` and `one`, SHALL be a read that could not be made, naming the key.

#### Scenario: A command named

- **WHEN** the test `a_repositorys_command_for_all_its_rules_is_read` reads a scratch repository whose default branch gives `command = ["boom", "rules"]`, while another branch gives another command
- **THEN** the command is `boom` and `rules`, and the repository's kinds and binding read as they do with no such table

#### Scenario: None, and one of another form

- **WHEN** the same test reads a repository with no file, one with no `[rules]`, one whose table holds `one` alone, and then `command` as a string, as an empty list and with an empty word, `[rules]` as a string, and a key `comand`
- **THEN** the first three give no command, and each of the others could not be read, naming `rules.command`, `rules` or `rules.comand`

### Requirement: A stage's word for its repository's rules

The weir profile SHALL take whether a stage asks for its repository's rules as weir's crate reads `repository_rules`, on a simple kind's stage and in the `params` of a statechart's stage. A stage that says nothing SHALL ask for none (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: Both formats

- **WHEN** the test `a_stage_asks_for_its_repositorys_rules` reads a simple kind and a statechart kind, each with the key on one of two stages, and then each with the value `"yes"`
- **THEN** those two stages ask and no other does, a session of the statechart's stage asks as its stage does, and each of the last two declarations fails, naming the field

### Requirement: Which of flume's own stages ask for their repository's rules

Propose and verify of flume's own change@14 SHALL ask for their repository's rules, since the one plans and the other judges. No other stage of flume's own kinds SHALL ask: apply of change@14, fix@3 and chore@3 build, and a released version keeps its content (`a-kinds-content-matches-its-locks-hash-at-each-launch`).

#### Scenario: Flume's own stages

- **WHEN** the test `flumes_own_stages_that_ask_for_their_repositorys_rules` reads every kind that flume holds
- **THEN** the stages that ask are change@14's propose and verify, and no other
