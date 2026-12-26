# Spec Delta

## ADDED Requirements

### Requirement: A terminal profile's records are events of the store of the host

What a terminal profile records of an agent, a tab, a workspace or a window SHALL be events of the store of the host, committed by `flume host` alone, and SHALL read as they were after a start. A record that the store refuses SHALL stand as it was before, and the profile SHALL say why (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: A record after a restart

- **WHEN** the unit test `a_record_reads_back_here_and_after_a_restart` writes a record and reads it through a core built anew
- **THEN** it reads as written

#### Scenario: The same record again

- **WHEN** the unit test `a_text_that_stands_is_written_no_second_time` writes a record as it stands
- **THEN** the store holds no new event

#### Scenario: A write the store refuses

- **WHEN** the unit test `a_write_that_the_store_refuses_leaves_the_record_as_it_was` writes while the store refuses
- **THEN** the record reads as before

### Requirement: herdr tidies a place in each session that it opened in

The herdr profile SHALL close a place's tab in every session it made one in when the place goes, and each of its base's workspaces once it holds no tab of a live place and no pane flume did not open (137, 138, C.5).

#### Scenario: A place whose agents opened in two sessions

- **WHEN** a place's first stage opened in flume's own session, its stream then names `work`, its next stage opens in `work`, and the place lands and is tidied
- **THEN** its tab in each session is closed, and each base's workspace it was the last place of (137, 138)

## MODIFIED Requirements

### Requirement: herdr reads the process its agent's program runs in

The herdr profile SHALL read, by `pane process-info` within its bound, the process in the agent's pane's foreground that runs the program its open checked, by its id. It SHALL read nothing where no foreground process runs it or the pane is gone, and unknown, in herdr's words, where herdr does not answer or where the agent's record names no program (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: The launcher's process, then one started by hand

- **WHEN** the tools test `herdr_reads_the_process_its_program_runs_in` opens an agent of the kind `amp` through a scratch launcher under the pinned herdr, then ends its program and runs it again by its path in the same pane
- **THEN** its process reads as the one the launcher wrote, then as another, the one run by hand

#### Scenario: A pane that is gone

- **WHEN** the same test closes the agent's pane
- **THEN** its process reads as nothing running its program

### Requirement: herdr's watch hears its pane where it reads no process

Where the herdr profile's record of an agent keeps no process, as after an open that read no start time, its watch SHALL be herdr 0.9.5's `pane.exited` and `pane.closed` for the agent's pane, by one subscription to each server's socket, reading and keeping no process; a pane gone when armed SHALL be heard gone, and a subscription that does not answer within its bound or ends, its sender out of reach (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: A pane closed

- **WHEN** the tools test `herdrs_watch_hears_its_pane_where_it_reads_no_process` opens an agent under the pinned herdr, writes its record with no program, arms its watch, and closes its pane
- **THEN** the watch calls its wake and answers the agent ended

#### Scenario: A pane already gone

- **WHEN** the same test arms a watch on that agent's record again once its pane is gone
- **THEN** the watch answers gone at once

### Requirement: Rex claims the identity before it makes a block

The Rex profile SHALL write the agent's record only where none stands before it makes the block, and SHALL refuse an open whose identity's record names an agent that does not read stopped, or whose session name a live agent carries; a failed open SHALL close the block it made and remove the record and the start's folder (98, 132, C.5).

#### Scenario: Two opens of one identity

- **WHEN** an identity's agent is live under Rex and another open is asked under that identity
- **THEN** the second is refused naming the identity, and the server holds one block of that Rex name (98)

## REMOVED Requirements

### Requirement: herdr tidies a place in every session

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "herdr tidies a place in each session that it opened in".
