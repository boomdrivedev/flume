# agent-programs Specification

## Purpose
The programs flume runs: an entry for each kind its terminal starts, bound by the program's own profile or the common profile; an entry's ways to pass a setting only from the release the tree pins; the common profile's command and the parts it builds; and a launch naming any of them taken wherever the terminal starts its kind.

## Requirements

### Requirement: An entry for every program the terminal starts

flume's agent profiles SHALL hold one entry for each kind that herdr's pinned release starts. Each entry SHALL give its program's name and herdr's kind for it, which is that name. No entry SHALL name any other program (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: herdr's kinds, each with its entry

- **WHEN** the unit test `every_kind_herdr_starts_has_its_entry` reads the table beside herdr's pinned kinds
- **THEN** the table holds one entry per kind, each named as its kind, and none for any other program

### Requirement: The resolver binds every entry and nothing else

The resolver SHALL bind `claude` to Claude Code's profile, and every other entry's program to the common profile over its entry, by its name or by a path whose file name is its name. A program that no entry names SHALL be bound to no profile, and a launch naming it SHALL be refused naming the program, the stage and the layer (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`).

#### Scenario: Every entry bound

- **WHEN** the profile test `the_built_in_resolver_binds_every_entry` asks the built-in resolver for each of the 24 programs by name, and for `/opt/amp/bin/amp`
- **THEN** each gives a profile whose kind is the program's own, Claude Code's for `claude` and the common profile for every other, and the path gives amp's

#### Scenario: A program with no entry

- **WHEN** the end-to-end test `a_launch_naming_a_program_with_no_entry_is_refused` launches a fix with `--agent program=nonesuch`
- **THEN** the launch is refused naming `nonesuch`, the stage and `launch`, and nothing is made

### Requirement: An entry's ways only from the release the tree pins

An entry SHALL give a way to pass a model, an effort, a mode or `memories` only where that way is checked against the program's release the tree pins, and SHALL refuse each model, effort or mode that it gives no way for, in words naming its program. Claude Code's ways are its own profile's. `codex` SHALL give a way for `memories` alone, and every other entry its name and kind alone (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `tools-at-their-pinned-versions`).

#### Scenario: An entry of name and kind

- **WHEN** the profile test `the_common_profile_refuses_what_its_entry_cannot_pass` asks the common profile over each entry but `claude`'s of the model `opus`, the effort `high` and the mode `edits`
- **THEN** each is refused in words naming that entry's program

### Requirement: A launch naming a program with an entry is taken

A launch whose stages name a program with an entry SHALL be taken, wherever the stream's terminal starts its kind, where its settings give that program nothing its profile cannot take. A model, an effort, a mode, instructions or own settings given for it that its profile cannot take SHALL refuse the launch, naming the program, the stage and the layer, and leaving nothing made (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: A program the common profile binds, given nothing

- **WHEN** the end-to-end test `a_launch_naming_amp_is_taken_and_refused_a_model` launches a fix with `--agent program=amp` over a scratch repository
- **THEN** the launch is taken and the place stands, its stage's program `amp` from `launch`

#### Scenario: The same program given a model

- **WHEN** the same test launches a second fix with `--agent program=amp --agent model=opus`
- **THEN** it is refused naming `amp`, the stage, `launch` and that its entry names no way to give a model, and nothing is made

#### Scenario: Over the fakes, a profile with no ways

- **WHEN** the fake resolver binds `other` to a fake agent scripted to take no model, effort or mode and to pass no instructions, and a fix is launched with `--agent program=other`, then once with each of `model=large`, `effort=high`, `mode=edits` and `instructions=be-brief` beside it
- **THEN** the first is taken and its agent's command passes none of them, and each other is refused naming `other`, the stage and `launch`, with nothing made

### Requirement: The common profile's command

The common profile SHALL run the program the settings name, by its name or its path, in the place. Its command SHALL give its entry's flag for each setting given where the entry names one, the account's environment with the four `FLUME_*` words over it, and its entry's kind, and no prompt argument, folder-trust answer or file. Its way to stop short SHALL name the binary that started it by its absolute path (`an-agent-stops-short-only-through-flume-with-its-starts-secret`).

#### Scenario: amp's command

- **WHEN** the profile test `the_common_profile_gives_amps_command` asks the common profile over amp's entry for the command of a start under an account giving `AMP_HOME`, with no model, effort or mode
- **THEN** it runs `amp` with no arguments, the kind `amp`, `AMP_HOME` and the four `FLUME_*` words, and its way to stop short names the binary by its absolute path

### Requirement: The common profile builds no part

The common profile SHALL build none of the agent seam's parts, so the core reads each part a lesser way, and status names every part degraded. Each reading SHALL answer as the seam's default where it is asked: unknown, none, or not offered, and own settings given refused (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `the-agent-seam-answers-from-the-programs-own-record-or-says-unknown`).

#### Scenario: Nothing read of amp

- **WHEN** the profile test `the_common_profile_builds_no_part` asks the common profile over amp's entry for its parts and for each reading of an agent it started
- **THEN** its parts degrade all fifteen in their order; started, received, asking, own work, spent, windows and live answer unknown; last words and conversation none; send-back, on-quiet, guard and carry not offered; a notice not reached, its program giving no channel; no key is reserved; and its own settings `{ "x": 1 }` are refused

### Requirement: The stream's terminal starts each stage's program

A launch SHALL ask the stream's terminal whether it starts each stage's program's kind, before anything is made, and a refusal SHALL refuse the launch in the terminal's words. Each start SHALL ask the terminal it records, under the chosen account's environment, and a refusal SHALL leave the stage refused in the same words, starting no agent, until a retry (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`, `a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: A kind the terminal cannot start

- **WHEN** the fake terminal is scripted to refuse the kind `agent` with words naming an install, and a fix is launched; then the script is lifted and the fix is launched again
- **THEN** the first launch is refused in those words and nothing is made, and the second is taken

#### Scenario: A later start the terminal refuses

- **WHEN** a change is launched, and the fake terminal refuses the kind `agent` before its verify starts
- **THEN** verify is refused in the terminal's words, no agent starts, and a retry after the refusal is lifted starts it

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
