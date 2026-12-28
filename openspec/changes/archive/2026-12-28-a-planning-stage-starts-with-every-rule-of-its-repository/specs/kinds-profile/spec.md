# Spec Delta

## MODIFIED Requirements

### Requirement: A repository's sources of context

The weir profile SHALL read each `[context.<name>]` of `.config/flume.toml` at the default branch as the host's copy holds it, with no call to a remote: either `run`, the words of a command, one at least and none empty, or `file`, the path of a file, found as a stage's prompt is, whose text it gives as written; and `plugin`, the plugin that comes with the source, or none. A repository with no such file or table SHALL name no source.

#### Scenario: A source named

- **WHEN** the test `a_repositorys_sources_of_context_are_read` reads a scratch repository whose default branch gives `[context.boom]` with `run = ["boom", "rules"]` and `plugin = "boom"`, while another branch gives another command
- **THEN** the source is that command and plugin, and the repository's kinds and binding read as they do with no such table

### Requirement: A source of another form is no read

A value of another form in `[context]`, a key that is none of `run`, `file` and `plugin`, a source with neither or both of the first two, a command whose program is a path relative to the place, and a file that the branch lacks or that lies outside the repository SHALL each be a read that could not be made, naming the key. The table SHALL change nothing of how the repository's kinds and binding are read.

#### Scenario: A source of another form

- **WHEN** the test `a_repositorys_sources_of_context_are_read` reads `run` as a string and as `["./rules.sh"]`, a key `command`, a source with `plugin` alone, and `context` as a string
- **THEN** each could not be read, naming the key

#### Scenario: A file of the default branch

- **WHEN** the test `a_repositorys_file_of_context_is_read_at_its_default_branch` reads `[context.goals]` with `file = "../GOALS.md"`, while another branch holds other text, and then `file` as `3`, a file that the branch lacks and `"../../GOALS.md"`
- **THEN** the first gives the default branch's text byte for byte, and each other read fails, naming `context.goals.file`

### Requirement: A stage's list of context

The weir profile SHALL read a stage's `context` from a statechart state's `params`, or from an entry of a simple stage's own `agents`, as an ordered list of names, each a text with a letter, and of tables, each with `from`, a name, and any other words as written. A stage that gives none SHALL have none, and an empty list SHALL stay one. A list of another form, or in an agents table that is no stage's own, SHALL fail the declaration, naming the field (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: Both formats

- **WHEN** the test `a_stage_lists_its_context` reads a simple kind and a statechart kind, each with a stage that lists a name and a table, one that gives no list and one that gives an empty one
- **THEN** each gives the list in its order with the table's words as written, none, and the empty list

#### Scenario: A list of another form

- **WHEN** the same test reads in each of the two places a list that is a string, one that holds a number, an empty name, a table with no `from` and a table with a date, and then the key in `[kinds.<kind>.agents]`
- **THEN** each declaration fails, naming the field where it stands

### Requirement: The lists of flume's own kinds

Each stage of the newest of flume's own kinds SHALL list its context, no earlier version any (`a-kinds-content-matches-its-locks-hash-at-each-launch`), no prompt beside a list SHALL ask for the brief. Propose and verify of change@14 SHALL list the goals, the repository's rules, the intent, the brief and the work's rules, the code of fix@3 and chore@3 the same without the repository's, and apply nothing (`a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan`).

#### Scenario: The lists of flume's own kinds

- **WHEN** the test `flumes_own_stages_list_their_context` reads every kind that flume holds
- **THEN** those five stages give those lists, in that order, and no other stage gives one, the repository's rules asked of the source `boom` as its invariants, decisions and assumptions and the work's as its invariants and decisions

#### Scenario: What each starts with

- **WHEN** the test `flumes_own_stages_start_with_the_goals_and_the_intent_but_for_apply` launches a change, a fix and a chore of flume's own, each with goals, an intent's words and a brief, in a repository that names no source
- **THEN** the agents of propose, verify, the fix and the chore each start with the goals, the intent's words and the brief, and apply's with no standing prompt
