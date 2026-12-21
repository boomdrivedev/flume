# Spec Delta

## ADDED Requirements

### Requirement: herdr's watch is its agent's process exit

The herdr profile SHALL arm an agent's watch on the process it reads running the agent's program, by its id and the time it started, which it keeps in its record of the agent: the operating system's exit notice, kqueue on macOS and a pidfd on Linux. A process gone, or one of that id that started at another time, SHALL be heard gone at once, so a reused id is never watched (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: An agent's program exits

- **WHEN** the tools test `herdrs_watch_hears_its_agents_exit` opens an agent of the kind `amp` under the pinned herdr, arms its watch, and ends its program in its pane
- **THEN** the watch answers nothing while the program runs, and within a second of its end calls its wake and answers it ended

#### Scenario: A process of another start time

- **WHEN** the unit test `an_exit_notice_on_another_start_time_is_gone` arms an exit notice on the id of a process that runs, naming a start time other than its own
- **THEN** the notice answers gone at once, and arms nothing

#### Scenario: A process that ended before its notice

- **WHEN** the unit test `an_exit_notice_on_an_ended_process_is_gone` arms an exit notice on a child process that has ended and been reaped
- **THEN** the notice answers gone at once

### Requirement: herdr's watch hears its pane where it reads no process

Where the herdr profile reads no process for an agent, as for a record written before that names no program, its watch SHALL be herdr 0.9.5's `pane.exited` and `pane.closed` for the agent's pane, by one subscription to each server's socket; a pane gone when armed SHALL be heard gone, and a subscription that does not answer within its bound or ends, its sender out of reach (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: A pane closed

- **WHEN** the tools test `herdrs_watch_hears_its_pane_where_it_reads_no_process` opens an agent under the pinned herdr, writes its record as one written before with no program, arms its watch, and closes its pane
- **THEN** the watch calls its wake and answers the agent ended

#### Scenario: A pane already gone

- **WHEN** the same test arms a watch on that agent's record again once its pane is gone
- **THEN** the watch answers gone at once

### Requirement: Rex's watch is its block's exit from its server

The Rex profile SHALL arm an agent's watch by reading its block's `process`: not found or no server at its socket gone, and `last_exit` set its code, at once; else by `rex wait` on the block, naming its server with the caller's `REX_*` stripped and its connection bounded, whose payload, the block's `child_exited`, gives the exit code. A wait ending with no payload, or a call past its bound, SHALL leave its sender out of reach (`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`).

#### Scenario: A block's exit code

- **WHEN** the tools test `rexs_watch_hears_its_blocks_exit_code` opens an agent under the pinned Rex, arms its watch, and its program exits with code 7
- **THEN** the watch calls its wake and answers the exit with code 7

#### Scenario: A block that exited before its watch

- **WHEN** the tools test `rexs_watch_on_an_exited_block_hears_its_code_at_once` arms a watch on an agent whose program already exited with code 2
- **THEN** the watch answers the exit with code 2 at its first answer, and no wait runs

#### Scenario: A server that does not answer

- **WHEN** the tools test `rexs_watch_is_out_of_reach_while_its_server_does_not_answer` stops an agent's server so it answers nothing, and arms the agent's watch
- **THEN** within its bound the watch answers its sender out of reach, naming the bound

### Requirement: Rex's watch ends its wait only while the wait runs

Dropping a Rex watch SHALL end a `rex wait` that still runs, with its process group, and SHALL signal nothing once the wait has been reaped, since its group's id may then be another process's (`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`).

#### Scenario: A watch dropped after its wait ended

- **WHEN** the unit test `a_rex_watch_signals_its_waits_group_only_while_its_wait_is_unreaped` arms a watch over a stand-in `rex wait` that prints its payload and exits, then one over a stand-in that runs on, and drops each
- **THEN** the first answers the exit with its code, its wait reaped before the drop, which signals nothing, and the drop of the second ends its wait's group

### Requirement: Each watch reaches only its own machine

Each terminal profile's watch SHALL reach only the terminal's server on flume host's own machine, by its local socket: no herdr call SHALL name `--remote` or `--machine`, and the Rex profile SHALL leave out of reach, naming it, a block whose record names a server by an address that is no local socket, so no exit crosses machines (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: A Rex record naming another machine

- **WHEN** the unit test `a_rex_watch_on_another_machines_server_is_out_of_reach` arms a watch on a record whose socket is `tcp://host:7777`
- **THEN** the watch answers its sender out of reach, naming that address, and runs no Rex command

#### Scenario: herdr's calls

- **WHEN** the unit test `no_herdr_call_names_another_machine` builds each call the herdr profile makes, its watch's subscription among them
- **THEN** none names `--remote` or `--machine`, and each names the recorded server's local socket

### Requirement: The printed command runs its agent under flume's lease

The printed-command profile SHALL lead each line it prints with flume's lease, `<flume> ack leased --`, before the hold's and the launcher's words, and SHALL arm a start's watch on the lease that this keeps in the place's own folder: gone for an identity it never printed, no sender before the first renewal, the exit with its code once the lease ends, lapsed once its time passes unrenewed, and nothing otherwise, calling its wake at the lapse (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: The lease's answers

- **WHEN** the profile test `the_printed_commands_watch_reads_its_lease` arms a watch on a start with no lease, then writes its lease renewed, then lets its time pass on the clock it is given, and arms another on a lease ended with code 0
- **THEN** the first answers no sender, then nothing, then lapsed, its wake called once at the lapse, and the second the exit with code 0

## MODIFIED Requirements

### Requirement: The terminal through herdr

The herdr profile SHALL open, send to, read and close agents through
herdr, and arm a watch on each one's exit (94 to 98, 122, C.5). Every
herdr command, state name, error code and field it reads SHALL be checked against the pinned herdr, and
every herdr call SHALL run under a bound, ten seconds where the call
states none, with the caller's `HERDR_*` stripped and the recorded
server's socket passed; a call past its bound SHALL read unknown or
refused in herdr's words (98, core.29; record 0016).

#### Scenario: Seam scenarios against herdr

- **WHEN** the terminal seam's scenarios run against the profile on a herdr server the test starts
- **THEN** each passes: no second agent under a live identity, no close reported that did not happen, and each watch hears its agent's exit (98)

#### Scenario: A herdr call that never answers

- **WHEN** herdr's server answers no call of a send within its bound
- **THEN** the send is refused in words naming the bound, and nothing waits on herdr (98, core.29)

#### Scenario: A quiet pane with nothing delivered

- **WHEN** a stage's agent under herdr goes idle with no deliverable and no stop-short
- **THEN** no settle ends the stage or its agent (39, I1)

### Requirement: What herdr reads of an agent

The herdr profile SHALL read herdr's working as working, idle and done
as waiting, blocked as asking, which the core SHALL take as asking only
where the agent seam's asking reads yes and as unknown otherwise, and
herdr's unknown as unknown; it SHALL read an agent stopped only when its
pane is gone, herdr lists no agent in it with the shell in its
foreground, or herdr lists it with a `restore_error`, and report a
close only once the pane is gone (90, 96, 97; record 0016).

#### Scenario: Blocked with no mark

- **WHEN** herdr reads a pane blocked and the agent profile holds no asking mark
- **THEN** the core reads the agent's state unknown, neither asking nor waiting, and types nothing into the pane (90, core.2)

#### Scenario: A finished turn nobody looked at

- **WHEN** a code stage's agent commits, ends its turn, and herdr reads it done
- **THEN** the profile reads it waiting, and the stage delivers and the next starts (S42, 96)

#### Scenario: A pane herdr could not bring back

- **WHEN** after herdr's server restarts it lists a place's pane with a `restore_error`
- **THEN** the profile reads the agent stopped, its watch answers the process it watched gone, and the core reads the stage lost (45, 77)

### Requirement: The terminal through Rex

The Rex profile SHALL open, send to, read and close agents through Rex,
keep no watch over the host, arm one watch on each agent's exit, and
settle nothing; every command, field, event and refusal it reads SHALL
be checked against the pinned Rex, 1.0.1 or later at API revision 12
(94 to 98, 119, 122, C.5; core.22).

#### Scenario: Seam scenarios against Rex

- **WHEN** the terminal seam's scenarios run against the profile, its servers under a state folder the test makes
- **THEN** each passes: no second agent under a live identity, no close reported that did not happen, and each watch hears its agent's exit (98)

#### Scenario: A quiet block with nothing delivered

- **WHEN** a stage's agent under Rex reports `done` with no deliverable and no stop-short
- **THEN** its state reads waiting, and no settle ends the stage or its agent (39, I1; core.9)

### Requirement: The printed command

The printed-command profile SHALL answer open with the command, its prompt carried in it, for a person to run in the place, flume's lease leading the launcher's words, the program and its arguments; refuse send and close; tidy nothing and show nothing; read every agent's state unknown, its exit heard from its lease alone; give no screen (136); and settle nothing (32, 38, 122, C.5).

#### Scenario: A tell under the printed command

- **WHEN** a caller tells a place's agent under the printed command
- **THEN** the tell is refused with nothing typed (53)

#### Scenario: Seam scenarios over the printed command

- **WHEN** the terminal seam's scenarios run against the profile
- **THEN** each passes, its refusals among them

#### Scenario: The launcher's line

- **WHEN** the profile test `the_printed_command_prints_the_launchers_line` opens a command of `amp` naming the launcher `/opt/flume/bin/flume` with `ack launched --`, the profile built with flume at `/opt/flume/bin/flume`
- **THEN** its line runs `/opt/flume/bin/flume ack leased -- /opt/flume/bin/flume ack launched -- amp` in the place under the command's environment file
