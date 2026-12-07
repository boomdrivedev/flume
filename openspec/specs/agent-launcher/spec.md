# agent-launcher Specification

## Purpose
flume's launcher for an agent whose profile does not build started: the core runs the program through it, the launcher writes its word once with the process it becomes, and the start counts once the terminal reads the program running in that process, while a program in another process began otherwise.

## Requirements

### Requirement: A program whose profile does not build started runs through the launcher

Where an agent's profile does not build started, the core SHALL run its program through flume's launcher. The command SHALL carry the launcher's words: the host's launcher by its absolute path, then `ack launched --`. A terminal SHALL put the program and its arguments after them. Where the profile builds started, the command SHALL carry no launcher's words (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: The command of a start through the launcher

- **WHEN** a fix starts on a fake agent scripted to start through the launcher, and another fix starts on the fake agent as a new fake makes it
- **THEN** the first's opened command carries `/host/bin/flume ack launched --`, and the second's carries no launcher's words

### Requirement: The launcher becomes the program of an agent's start

`flume ack launched -- <program> [<argument>...]`, run with an agent's start's `FLUME_AGENT` and `FLUME_SECRET`, SHALL compare the start's record with its environment. Where nothing differs, it SHALL write its word naming its own process, and become the program in that process with its arguments whole. `FLUME_AGENT` and `FLUME_SECRET` SHALL stay set, so the agent can stop short through flume (`an-agent-stops-short-only-through-flume-with-its-starts-secret`).

#### Scenario: amp becomes the start's

- **WHEN** the end-to-end test `amp_runs_in_the_launchers_process` launches a fix with `--agent program=amp` under the printed command, and runs its printed line with a scratch `amp` on `PATH` that writes its process id, its arguments and its environment, `x y` after the program
- **THEN** amp runs with the arguments `x y` in the launcher's own process, sees the start's `FLUME_AGENT` and `FLUME_SECRET`, and the start's word names that process with nothing differing

### Requirement: The launcher finds the program past itself

The launcher SHALL find the program it is given as the command finds it: a path as given, or the first file of that name on its `PATH` that is not the launcher's own binary. It SHALL compare that file with the program the start's record names, found the same way (`a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name`).

#### Scenario: A program found past the launcher itself

- **WHEN** the unit test `the_launcher_finds_the_program_past_itself` finds `amp` by name on a `PATH` whose first `amp` is a link to the launcher's own binary
- **THEN** it finds the next `amp` on `PATH`, never the launcher

### Requirement: The launcher's word is written once

The launcher SHALL write its word for a start once. A launcher that finds a word already written for its start SHALL leave it as it stands, run nothing, and exit non-zero, naming the process the start began in (`every-act-of-flume-is-safe-to-repeat`, `flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`).

#### Scenario: A second launcher under one start

- **WHEN** the same end-to-end test runs the printed line a second time with amp's start's environment, after its first word was written
- **THEN** it runs nothing, exits non-zero naming the process the first became, and the word is still the first's

### Requirement: A start the launcher finds otherwise runs nothing

Where a variable the start's record names is missing or differs, or the program is another than the record's, the launcher SHALL write its word naming each variable by name alone and whether the program differed. It SHALL run nothing, ask flume host to settle the place, and exit non-zero. With no live start under its identity and secret it SHALL write nothing and run nothing (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: A variable with another value

- **WHEN** the end-to-end test `a_launcher_that_finds_its_start_otherwise_runs_nothing` runs amp's printed line with `AMP_HOME` given another value than its account's
- **THEN** amp does not run, the word names `AMP_HOME` and no value, the launcher exits non-zero saying the start began with another `AMP_HOME`, and status reads the start begun otherwise

#### Scenario: Another program

- **WHEN** the same test gives the launcher `/scratch/other/amp`, while the start's record names `amp`, found first on `PATH` past the launcher at `/scratch/bin/amp`
- **THEN** neither runs, and the word says the program differed

#### Scenario: No start under its identity and secret

- **WHEN** the same test runs the launcher with amp's start's `FLUME_AGENT` and another secret
- **THEN** it writes no word, runs nothing, and exits non-zero saying the secret is not the start's

### Requirement: A start through the launcher counts once its process is read

Where an agent starts through the launcher, the core SHALL take its start only once the launcher's word says nothing differed, the terminal reads the program running in the process that word names, and reads the agent waiting. Until then the start SHALL stay starting and be sent no prompt. A terminal that cannot read the process SHALL leave it unknown, never failed (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`).

#### Scenario: The word and its process read

- **WHEN** a fix starts on a fake agent that starts through the launcher, its word names the process 41 with nothing differing, and the fake terminal reads the program running in 41 and the agent waiting
- **THEN** the stage starts and its prompt is sent

#### Scenario: The word alone

- **WHEN** the word names the process 41, and the fake terminal reads nothing running the program, then reads it running in 41
- **THEN** the stage stays starting with nothing sent at the first settle, and starts with its prompt sent at the next

#### Scenario: A terminal that reads no process

- **WHEN** the word names the process 41, and the fake terminal reads no process, answering unknown
- **THEN** the stage stays starting with nothing sent, and no end is read failed at any settle before the stage's limit

### Requirement: A program in another process is not the start's agent

Where the launcher's word names a process and the terminal reads the agent's program running in another, the core SHALL read the start begun otherwise. It SHALL send it no prompt, end it once quiet, and start its stage afresh, as for any start begun otherwise. The end SHALL say it began in another process than its launcher became (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: amp started again by hand

- **WHEN** a fix's agent started through the launcher in the process 41 and took its prompt, and the fake terminal then reads its program running in the process 42, the agent quiet
- **THEN** flume ends it and starts the stage afresh, and the start's end says it began in another process than the one its start's launcher became

#### Scenario: Before its prompt

- **WHEN** the word names the process 41, and the fake terminal first reads the program running in 42
- **THEN** no prompt is sent, and the start is read begun otherwise, naming the process
