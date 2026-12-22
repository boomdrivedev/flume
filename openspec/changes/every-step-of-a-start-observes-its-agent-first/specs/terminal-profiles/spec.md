## MODIFIED Requirements

### Requirement: herdr's watch is its agent's process exit

The herdr profile's open SHALL keep in its record the process it checked running the agent's program, by id and start time, before it answers opened, and the watch SHALL arm the operating system's exit notice, kqueue on macOS and a pidfd on Linux, on that process alone. A process gone, or one of that id started at another time, SHALL be heard gone at once, so neither a reused id nor a program run again, herdr's restore among them, is watched (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: An agent's program exits

- **WHEN** the tools test `herdrs_watch_hears_its_agents_exit` opens an agent of the kind `amp` under the pinned herdr, arms its watch, and ends its program in its pane
- **THEN** the watch answers nothing while the program runs, and within a second of its end calls its wake and answers it ended

#### Scenario: The open keeps the agent's process

- **WHEN** the tools test `herdrs_open_keeps_its_agents_process` opens an agent of the kind `amp` under the pinned herdr and reads its record before any watch is armed
- **THEN** the record holds the id and the start time of the process that runs the agent's program in its pane

#### Scenario: A program run again in the agent's pane

- **WHEN** the tools test `herdrs_watch_never_takes_a_process_its_open_did_not_keep` opens an agent of the kind `amp` under the pinned herdr, ends its program, runs the same program again in its pane, and then arms its watch
- **THEN** the watch answers gone at once, and the record still holds the process its open kept

#### Scenario: A process of another start time

- **WHEN** the unit test `an_exit_notice_on_another_start_time_is_gone` arms an exit notice on the id of a process that runs, naming a start time other than its own
- **THEN** the notice answers gone at once, and arms nothing

#### Scenario: A process that ended before its notice

- **WHEN** the unit test `an_exit_notice_on_an_ended_process_is_gone` arms an exit notice on a child process that has ended and been reaped
- **THEN** the notice answers gone at once

### Requirement: herdr's watch hears its pane where it reads no process

Where the herdr profile's record of an agent keeps no process, as one written before with no program or after an open that read no start time, its watch SHALL be herdr 0.9.5's `pane.exited` and `pane.closed` for the agent's pane, by one subscription to each server's socket, reading and keeping no process; a pane gone when armed SHALL be heard gone, and a subscription that does not answer within its bound or ends, its sender out of reach (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: A pane closed

- **WHEN** the tools test `herdrs_watch_hears_its_pane_where_it_reads_no_process` opens an agent under the pinned herdr, writes its record as one written before with no program, arms its watch, and closes its pane
- **THEN** the watch calls its wake and answers the agent ended

#### Scenario: A pane already gone

- **WHEN** the same test arms a watch on that agent's record again once its pane is gone
- **THEN** the watch answers gone at once
