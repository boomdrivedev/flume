# Spec Delta

## ADDED Requirements

### Requirement: Status gives the rules that a start was given

For each start of a stage that asks for its repository's rules, status SHALL give among the start's settings `repository_rules`, from the repository: the command, the number of characters of the text and its SHA-256. Where the repository names no command it SHALL say that there are none and why. For a start that goes on with a conversation that already holds the rules, it SHALL say so. Status SHALL run no command, and SHALL give nothing of the text.

#### Scenario: What arrived

- **WHEN** the engine scenario "repository rules: status gives what a start was given" starts a stage that asks where the command prints a known text, one in a repository that names no command, and one that does not ask
- **THEN** the first gives `rules print-all, <n> characters, sha256:<digest>` for that text, the second `none: the default branch names no command, rules.command`, and the third has no such setting

#### Scenario: The person's form

- **WHEN** the unit test `a_starts_repository_rules_line` forms an agent's settings with that entry
- **THEN** a line gives `repository_rules = ` with those words and `(from repository)`
