# agent-processes Specification

## Purpose
Every process that a stage's agent starts, at any depth, is held with the agent and ends with it: by a systemd user scope where the host has one, and by the start's mark in its environment everywhere, so no process of an agent outlives its stage.

## Requirements

### Requirement: Each start asks the host for its hold

At each start of an agent, and of a command stage's run, the core SHALL ask the host for the start's hold by the start's secret, SHALL record the hold with the place before the terminal opens the start, with why the host made no scope where the hold says why, and SHALL give the hold's words in the start's command. The start's mark is its secret in `FLUME_SECRET`, which its command carries already (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A host with a scope

- **WHEN** the fake host is scripted with a scope, and a fix is launched and its code stage starts
- **THEN** the fake host logged one hold asked for the start's secret, the fake terminal's opened command carries the fake's hold words for that secret, and the place records the start's hold with the fake's scope for it, not ended

#### Scenario: A host with none

- **WHEN** the fake host has no scope, and a fix is launched and its code stage starts
- **THEN** the opened command carries no hold words, and the place records the start's hold with no scope

#### Scenario: A run's hold

- **WHEN** the fake host is scripted with a scope, and update@1's move runs
- **THEN** the fake terminal's run command carries the fake's hold words for the run's secret, and the place records the run's hold with the fake's scope

### Requirement: A closed agent's hold ends at once

Once the terminal answers a close of a start's agent closed, the core SHALL ask the host at once to end that start's hold by the start's secret. A close the terminal refuses SHALL end no hold, since the agent did not end (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A delivered stage's agent closed

- **WHEN** a fix's code stage delivers and its agent is quiet, and the place is settled
- **THEN** the fake terminal closed the agent, and the fake host was asked to end the hold of the start's secret after the close

#### Scenario: A close refused

- **WHEN** the fake terminal refuses the close of a delivered code stage's quiet agent, and the place is settled
- **THEN** the fake host is asked to end no hold, and the failure names the agent that did not end

#### Scenario: A drop

- **WHEN** a caller drops a fix whose code stage's agent is quiet
- **THEN** the fake terminal closed the agent, and the fake host was asked to end the start's hold

### Requirement: A start no longer live has its hold ended once

Each settle of a place SHALL ask the host to end the hold of each start that is not live and whose hold the place does not record ended, an agent that stopped by itself and a start its stage's next start replaced among them, and SHALL record each that the host answers ended. A start written before, with no hold recorded, SHALL be ended by its secret and recorded with no scope.

#### Scenario: An agent that stopped by itself

- **WHEN** the fake terminal reads a fix's code agent stopped with nothing delivered, and the place is settled
- **THEN** the stage is lost, the fake host was asked once to end the start's hold, and the place records it ended at the fake clock's time

#### Scenario: The next settle

- **WHEN** the place is settled again
- **THEN** the fake host is asked to end no hold

#### Scenario: A start written before

- **WHEN** a place's held state holds a start that is not live, written before any hold was recorded, and the place is settled
- **THEN** the fake host was asked to end the hold of that start's secret, and the place records it ended with no scope

### Requirement: A hold that leaves a process is named and ended again

Where the host answers that an end left a process, the core SHALL name the host's words once among the place's failures, SHALL record no end, and SHALL ask again at each settle until the host answers ended (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A process left, then ended

- **WHEN** the fake host is scripted to leave `41 sleep` at its next end, a fix's code agent stops by itself, and the place is settled three times
- **THEN** the place's failures name `41 sleep` once, the fake host was asked to end the start's hold at the first settle and the second, and at none after, and the place records it ended at the second

### Requirement: A tidy ends every hold before the place goes

A tidy SHALL end each hold the place does not record ended before it removes the place, and SHALL keep the place, named with the host's words, where an end leaves a process, so no process of an agent runs on in a place flume removed (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A dropped place

- **WHEN** a caller drops a fix whose code stage's agent is quiet, and the fake host is given what runs during its next end
- **THEN** the place's location still stands while the fake host ends the start's hold, and the tidy removes the place

#### Scenario: A process left at the tidy

- **WHEN** the fake host is scripted to leave `41 sleep` at its next end, and a fix whose code agent stopped by itself is dropped
- **THEN** the place is kept, named with `41 sleep`, and the next tidy ends the hold and removes the place

### Requirement: The real host holds a start in a scope where it has one

On Linux with cgroup v2, where `systemd-run --user --scope` started under the host user's login environment makes a scope, the real host's hold SHALL be a transient user scope named for a digest of the start's secret, never the secret, its words running the program in that scope in the same process. Elsewhere it SHALL give no words and no scope.

#### Scenario: A shell held in its scope

- **WHEN** the host test `the_real_host_holds_a_start_in_its_scope_where_it_has_one` asks the real host for a hold, runs under its words a shell that starts one `sleep` in a session of its own and one in its background, then ends the hold
- **THEN** on a host with a scope both sleeps ran in that scope and neither runs after the end, and on a host with none the hold gave no words and no scope, and why on Linux alone

### Requirement: The real host says why it makes no scope on Linux

On Linux, where the real host makes no scope, its hold SHALL give no words and no scope, and SHALL say why: cgroups that are not version 2, no `PATH` in the login environment, `systemd-run` or `systemctl` not on it, or the test scope's failure in `systemd-run`'s words or past its bound of ten seconds. Elsewhere it SHALL say none (`a-memory-kill-ends-only-the-work-it-kills-in`).

#### Scenario: Why a host makes no scope

- **WHEN** the unit test `a_host_that_makes_no_scope_says_why` finds the scoping of a host whose cgroup v2 file does not exist, of a login environment with no `PATH`, and of one whose `PATH` holds no `systemd-run`
- **THEN** each says why in its own words: the cgroups are not version 2 naming the file, the login environment holds no `PATH`, and `systemd-run` is not on its `PATH`

### Requirement: The real host ends every process that carries a start's mark

The real host's end SHALL stop the scope it makes for the start's secret where it has scopes, then SHALL send SIGTERM to each process of the host's user whose environment holds `FLUME_SECRET` with the start's secret, and, after a grace of five seconds, SIGKILL to each that still holds it, until none is found. It SHALL never signal its own process, nor choose a process by its name or by a list of process IDs kept before.

#### Scenario: Every process of the mark, and no other

- **WHEN** the host test `a_hold_ends_every_process_that_carries_its_mark` starts, under one secret, a process in a session of its own, an orphan whose parent exited, and one that ignores SIGTERM, and under another secret one more, then ends the first secret's hold
- **THEN** the end answers ended, none of the first three runs, and the fourth still runs

### Requirement: The real host reads a process's environment

The real host SHALL read the environment a process of the host's user started with, as the host's process table gives it, and SHALL read none for a process it may not read or that has ended.

#### Scenario: A child's environment read

- **WHEN** the host test `a_processs_environment_is_read` starts `sleep` with `FLUME_TEST_MARK=here`, waits until the child runs a program other than the test's, and reads its environment, then reads the environment of a process ID that names no process
- **THEN** the first holds `FLUME_TEST_MARK=here`, and the second is none

### Requirement: The login environment carries the user's runtime folder

The host user's login environment SHALL be read from their login shell started with `XDG_RUNTIME_DIR` among their own variables where flume's environment holds it, so an agent's environment reaches the user's service manager as a login session's does (`an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment`).

#### Scenario: The runtime folder kept

- **WHEN** the unit test `the_login_shell_starts_with_the_runtime_folder` reads the login environment from own variables that hold `XDG_RUNTIME_DIR=/run/user/1000`, through a login shell that sets nothing of its own
- **THEN** it holds `XDG_RUNTIME_DIR=/run/user/1000`

### Requirement: The real host reads a process caught in its exec once the exec lays out its environment

On Linux, where the host's process table shows a process caught in its exec, with memory but no code yet and an empty environment, the real host SHALL read the process again until the exec has laid out its environment, for up to one second, and SHALL read none for it after that (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A process caught in its exec

- **WHEN** the unit test `a_process_caught_in_its_exec_is_read_once_its_exec_lays_out_its_environment` reads a process from a scratch table whose `stat` shows memory and no code and whose `environ` is empty until the read's first pause, and its code and environment after the pause
- **THEN** the read pauses once and holds the environment, and a process whose environment is empty, one with no memory, one not in the table, and one still caught in its exec when the bound passes are read as none
