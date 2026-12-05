## ADDED Requirements

### Requirement: launch takes a parameters file

`flume launch --params-file <file>` SHALL read the file whole as the launch's parameters. A file that cannot be read, or that is not UTF-8 text, SHALL refuse the launch naming the file, before anything is made (`a-launch-carries-parameters-that-flume-never-reads`).

#### Scenario: A parameters file kept whole

- **WHEN** the end-to-end test `a_launch_keeps_its_params_file_whole` launches a statechart kind with a command stage on a scratch host, giving `--params-file` a file of JSON with a trailing line, and then a file that does not exist
- **THEN** the first place's own folder holds `params` with the file's bytes, and the second launch is refused naming the file, with no place, worktree or branch made

### Requirement: ack launched checks a command's start and becomes its command

`flume ack launched -- <program> [<argument>...]` SHALL take the start's identity and secret from its environment, compare the start's record with its environment, and write its word in `ran/<identity>/launched.json`. Where they agree it SHALL become the program with `FLUME_AGENT` and `FLUME_SECRET` unset; else it SHALL run nothing and exit non-zero, its word naming each variable that differed by name alone (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: The launcher becomes the command

- **WHEN** the end-to-end test `the_launcher_becomes_the_command_once_its_start_matches` launches a kind whose command stage's program writes its own environment and its process id and exits 3, on a scratch host whose flume host the kit serves and whose terminal is the printed command, and runs the printed line as a person would
- **THEN** the program runs as the launcher's own process, sees no `FLUME_AGENT` and no `FLUME_SECRET`, and exits 3, and the word says the start matched

#### Scenario: A start that differs

- **WHEN** the same test runs the printed line again for a second place, with a variable of the start's record changed in its environment
- **THEN** no program runs, the launcher exits non-zero, and its word names the variable and holds none of its value

### Requirement: ack exited records a command's exit

`flume ack exited <code>` SHALL take the start's identity and secret from its environment, write `ran/<identity>/exit.json` of the place's own folder holding the code, and ask flume host to settle the place, as an agent's quiet does. One whose secret is not its start's SHALL be refused, writing nothing (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `no-terminal-settles-a-place`).

#### Scenario: An exit recorded

- **WHEN** the end-to-end test `an_exit_is_recorded_and_the_place_settled` runs the printed line of a command start whose program commits on the place's branch and exits 0, then runs `flume ack exited 2` in that start's environment with another secret
- **THEN** the place's own folder holds the command's output whole in `output.log` and `exit.json` holding 0, flume host settled the place, whose status reads the run delivered, and the second ack is refused and writes nothing

## MODIFIED Requirements

### Requirement: flume host answers a commit ask

flume host's socket SHALL take `{"ask":"commit","drive":<id>,"events":[...]}`, whose `drive` its form requires, each event as `{"name": "v<N>.<Name>", "args": {...}}` of a version flume's store's schema holds, commit them through that drive's store in one batch, answer one `{"committed": <n>}` line with the number of events the store took, and close the connection. Where the store refuses them, or is not open, it SHALL answer one `error` line naming why, and SHALL commit nothing (`each-command-of-flume-asks-flume-host`).

#### Scenario: A commit

- **WHEN** the unit test `a_commit_ask_commits_through_the_open_store` asks `commit` naming `local` of flume host's socket with one place's `PlaceLaunched`, served in the kit over an open store, and asks the same again
- **THEN** the first answer is `{"committed": 1}`, the second `{"committed": 0}`, and the store holds the place once

#### Scenario: A commit the store refuses

- **WHEN** the unit test `a_refused_commit_ask_commits_nothing` asks `commit` naming `local` with a `PlaceEnded` of a place the store does not hold
- **THEN** the answer is one `error` line naming the place, and the store holds nothing of it

#### Scenario: A failed run's end of version 2

- **WHEN** the unit test `a_commit_ask_takes_a_failed_end_of_version_two` asks `commit` naming `local` with a run's `v1.StageStarted`, then with its `v2.StageEnded` whose outcome is `failed`
- **THEN** each answer is `{"committed": 1}`, and the store holds the run with one end, `failed`
