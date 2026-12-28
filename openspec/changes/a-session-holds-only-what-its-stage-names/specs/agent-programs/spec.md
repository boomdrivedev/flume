# Spec Delta

## MODIFIED Requirements

### Requirement: An entry's ways only from the release the tree pins

An entry SHALL give a way to pass a model, an effort, a mode or `memories` only where that way is checked against the program's release the tree pins, and SHALL refuse each model, effort or mode that it gives no way for, in words naming its program. Claude Code's ways are its own profile's. `codex` SHALL give a way for `memories` alone, and every other entry its name and kind alone (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `tools-at-their-pinned-versions`).

#### Scenario: An entry of name and kind

- **WHEN** the profile test `the_common_profile_refuses_what_its_entry_cannot_pass` asks the common profile over each entry but `claude`'s of the model `opus`, the effort `high` and the mode `edits`
- **THEN** each is refused in words naming that entry's program

## ADDED Requirements

### Requirement: Codex's memories follow memories

Each start of Codex SHALL be given its `memories` feature and both of its keys, `memories.use_memories` and `memories.generate_memories`, on or off together as `memories` says, on its command line, over what the account's configuration says.

#### Scenario: Off

- **WHEN** an agent runs `codex`, and `memories` is `"off"`
- **THEN** its command turns the feature off and gives both keys as false

#### Scenario: On

- **WHEN** an agent runs `codex`, and `memories` is `"program"`
- **THEN** its command turns the feature on and gives both keys as true

#### Scenario: The pinned release takes them

- **WHEN** the `check-tools` test runs the Codex that devenv.nix pins over a scratch home whose configuration says the opposite
- **THEN** the release reads the feature as the command gives it, and refuses each key given a value of another kind, so both are its keys
