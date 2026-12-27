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
