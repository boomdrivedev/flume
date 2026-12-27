# Spec Delta

## ADDED Requirements

### Requirement: The repository's command for one rule

The weir profile SHALL read `one` of the `[rules]` table of `.config/flume.toml` at the default branch as the host's copy holds it, with no call to a remote: the words of a command, of which there is at least one and none is empty. A repository with no such table or key SHALL give no command. A value of another form SHALL be a read that could not be made, naming `rules.one`. The table SHALL change nothing of how the repository's kinds and binding are read.

#### Scenario: A command named

- **WHEN** the test `a_repositorys_command_for_one_rule_is_read` reads a scratch repository whose default branch gives `one = ["boom", "show"]`, while a branch of it gives another command
- **THEN** the command is `boom` and `show`, and the repository's kinds and binding read as they do with no such table

#### Scenario: No command, and one of another form

- **WHEN** the same test reads a repository with no `[rules]`, and then with `one` a string, an empty list and a list that holds an empty word
- **THEN** the first gives no command, and each of the others could not be read, naming `rules.one`

### Requirement: A stage's word for the rules of the work

The weir profile SHALL read whether a stage asks for the rules of its work from `work_rules` in a statechart stage's `params`, or in an entry of a stage's own `agents`, both of which weir gives as written. A stage that says nothing SHALL ask for none. A value that is no boolean, and the key in an agents table that is no stage's own, SHALL fail the declaration, naming the field (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: The two places

- **WHEN** the test `a_stage_asks_for_the_works_rules` reads a repository's simple kind with `agents = [{ work_rules = true }]` on one of its two stages, and a statechart kind with `work_rules = true` in the `params` of one of its two
- **THEN** each of those two stages asks, and no other does

#### Scenario: A word that is none

- **WHEN** the same test reads `work_rules = "yes"` in each of the two places, and `work_rules = true` in `[kinds.<kind>.agents]` and in the repository's `[agents]`
- **THEN** each declaration fails, naming the field where it stands

### Requirement: The newest of flume's own kinds ask for the rules of the work

Propose and verify of flume's own change@14, and the code stage of fix@3 and of chore@3, SHALL ask for the rules of the work. Apply of change@14 SHALL NOT, since it does what the change's tasks say. No earlier version SHALL ask, since a released version keeps its content (`a-kinds-content-matches-its-locks-hash-at-each-launch`).

#### Scenario: Which of flume's own stages ask

- **WHEN** the test `flumes_own_stages_that_ask_for_the_works_rules` reads every kind that flume holds
- **THEN** the stages that ask are change@14's propose and verify, chore@3's code and fix@3's code, and no other
