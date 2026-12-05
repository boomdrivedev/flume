## ADDED Requirements

### Requirement: The terminal seam runs a command

The terminal seam SHALL offer `run`, which runs a command start's program in the place under its identity, as a program of a pane or a block and never as an agent of the terminal. `state`, `screen`, `close` and `tidy` SHALL reach a run as they reach an agent. A terminal that runs no command SHALL refuse a run with its words, as the seam's default does (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`, `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: A terminal that keeps the seam's default

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_runs_no_command` asks a terminal that implements no `run` to run a command
- **THEN** the run is refused with words saying the terminal runs no command, and nothing is opened

#### Scenario: A run read and closed

- **WHEN** the terminal scenario "a run is read and closed as an agent is" runs a command under an identity over a terminal profile or the fake, runs it again under that identity, reads its state, and closes it
- **THEN** the second run is refused while the first is live, the state reads stopped only once the program no longer runs, and a close that the terminal refuses reports no end that did not happen

### Requirement: The store reads a file of a place's own folder

The store seam SHALL offer `read_file`, which gives the text of a file under a place's own folder by its absolute path, and none where the file is absent or the path lies outside the folder (`a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`).

#### Scenario: A file of the folder read back

- **WHEN** the store scenario "a file of a place's folder is read back as written" writes a file under a place's folder, reads it, reads a path the folder does not hold, and reads a path outside the folder
- **THEN** the first read gives the text as written, and the other two give none

### Requirement: The host names flume's launcher

The host SHALL give `launcher`, flume's own executable by its absolute path, which a command start's run script runs as flume's launcher and to tell flume its exit (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: The launcher by its path

- **WHEN** the unit test `the_real_host_names_its_own_executable` asks the real host for its launcher
- **THEN** it answers an absolute path to the running executable

### Requirement: The types of a command stage

The seams SHALL pass a command stage's command and its program, a launch's and a place's parameters, a start marked a command's, a run's exit and output, the stage state `failed` and the wait for a failed command stage as types that round-trip through JSON, each new field left out while empty, so that a kind and a held state written before read unchanged (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).

#### Scenario: Round trips

- **WHEN** the unit test `a_held_state_with_a_command_stage` writes a statechart kind with a command stage, a place with parameters, a command's start, a failed run's end and a place waiting on a failed command stage, reads each back, and reads a held state written before this change
- **THEN** each reads back equal, and the earlier held state reads with no command, no parameters and no run
