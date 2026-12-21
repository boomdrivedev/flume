# agent-observation Specification

## Purpose
The one observation of a start's agent: whether it lives, from the watch its terminal arms on its exit, what it does and said while it lives, what reads the observation, and flume's record of it as a cache that the observation overrides.

## Requirements

### Requirement: One observation says whether a start's agent lives

The core SHALL observe a start's agent by one function, which answers coming up, lives, unknown, or exited with why. Once the terminal names the agent, the core SHALL take whether it lives from the watch its terminal armed for the start alone: exited once the watch heard the exit, unknown while its sender is out of reach, and lives otherwise. It SHALL ask the agent nothing and read no process to learn it (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: An agent lives until its exit is heard

- **WHEN** the engine scenario `observations: an agent lives until its exit is heard` launches a fix whose fake agent begins and works, settles twice, and then the fake terminal sends its program's exit with code 3
- **THEN** status gives the agent living and working at both settles, then exited with code 3, and the fake agent's and fake terminal's logs hold no send to the agent and no read of a process between its begin and its exit

### Requirement: A start comes up until its terminal names its agent

Before the terminal's open names a start's agent, the observation SHALL be coming up while flume's opening command runs, and exited, never opened, once it runs no more with no agent named. A start whose watch has no sender yet, as a printed start before its first renewal, SHALL be coming up until its stage's limit passes from its start, and then exited, never renewed (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: An opening that ends with no agent named

- **WHEN** the engine scenario `observations: an opening that ends with no agent named is never opened` launches a fix whose opening command the fake host ends before the fake terminal's open answers
- **THEN** status gives the start coming up while the command runs, then exited, never opened, and the next settle closes the stage never begun and frees its room

#### Scenario: A watch with no sender past its stage's limit

- **WHEN** the engine scenario `observations: a start whose watch has no sender is never renewed past its limit` launches a fix whose fake terminal arms a watch with no sender yet, and the fake clock passes the stage's limit
- **THEN** status gives the start coming up until the limit, then exited, never renewed, and the next settle closes the stage never begun

### Requirement: A living agent's doing comes from its terminal and its words from its own record

While a start's agent lives, the observation SHALL give whether it works, waits or asks from its terminal, and what it said, started, received or asking, from its own record. A terminal's reading of it stopped while its watch heard no exit SHALL give its doing as unknown, so it is not quiet, and no flag that a plugin keeps SHALL say whether it works or waits (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: A pane read stopped before its exit is heard

- **WHEN** the engine scenario `observations: a pane read stopped before the exit is heard is not quiet` reads a begun fix's agent stopped from the fake terminal while its watch has heard nothing, settles, and then the fake terminal sends the exit
- **THEN** the settle reads it living with its doing unknown and ends nothing; once the exit is heard, the next settle reads it exited and closes the stage lost

### Requirement: Status, the room count, stop, message and every step read the observation

Status, the room count, a stop, a message and each step of a settle SHALL take whether a start's agent lives from the observation alone, never from a flag flume wrote. A start SHALL count against room from when it takes room until its observation is exited, whatever its close (`one-observation-says-whether-a-starts-agent-lives`, `live`).

#### Scenario: A delivered start holds room until its exit is heard

- **WHEN** the engine scenario `observations: a delivered start holds room until its exit is heard` runs a host of one agent, a fix that delivers while the fake terminal holds its agent's exit back, and a second fix waiting for room, and then the fake terminal sends that exit
- **THEN** the second fix waits for room while the first start, closed delivered, is observed living, and it starts at the settle after the exit is heard

#### Scenario: A stop of a place whose agent exited

- **WHEN** the engine scenario `observations: a stop of a place whose agent exited closes nothing` stops a place whose begun agent's exit the fake terminal sent and no settle has read
- **THEN** the stop closes no agent, and the stage reads stopped

#### Scenario: A message to a place whose agent exited

- **WHEN** the engine scenario `observations: a message to an agent that exited is refused` sends a message to a place whose agent's exit the fake terminal sent
- **THEN** the message is refused, naming the agent's exit, and nothing is typed

### Requirement: flume's record of an agent is a cache that the observation overrides

A start's record SHALL keep its last observation and its time. Where the observation differs from it, status SHALL give the observation with the record and its time, and the next settle SHALL write the observation and the close it implies in every state of the start: coming up, begun, kept open, hibernating, or closed while its agent ran (`flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now`).

#### Scenario: Status gives an exit before a settle writes it

- **WHEN** the engine scenario `observations: status gives an exit before a settle writes it` has the fake terminal send a begun fix's agent's exit, asks status, and then settles
- **THEN** status gives the agent exited, with the record's living observation and its time beside it; the settle writes the exit and closes the stage lost, and status then gives no record beside the observation

#### Scenario: A kept-open start whose agent exits

- **WHEN** the engine scenario `observations: a kept-open start whose agent exits is let go` has a fix's agent stop short and be kept open, and then the fake terminal sends its exit
- **THEN** the next settle writes the exit and lets the start go, and its room is free

### Requirement: A start whose watch is out of reach holds room and is said once

A start whose watch's sender is out of reach SHALL be observed unknown, with why, and SHALL hold room. Status SHALL give it with why and since when, and the first settle that reads it unknown SHALL write one record of it in the place's trace; a later settle that reads it unknown again SHALL write none (`one-observation-says-whether-a-starts-agent-lives`, `live`).

#### Scenario: A sender out of reach, then its exit

- **WHEN** the engine scenario `observations: a watch out of reach holds room and is said once` runs a host of one agent, puts a begun fix's watch out of reach on the fake terminal, launches a second fix, settles three times, and then brings the sender back and sends the exit
- **THEN** status gives the first start unknown with why and since the first of those settles, the second fix waits for room, the fake telemetry holds one record of the unknown, and after the exit the first start is exited and the second fix starts

### Requirement: A start's watch is armed once its agent is named and dropped at its exit

The core SHALL arm a start's watch at its first observation once its terminal names its agent, and again at the settle after one that read its sender lost; it SHALL arm none for a start whose record holds its exit, and SHALL drop the watch once the record holds the exit or the place is tidied (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: One watch for each start

- **WHEN** the engine scenario `observations: each start arms one watch` runs a fix through two stages, settling five times in each, the fake terminal putting the first stage's watch out of reach once and bringing it back
- **THEN** the fake terminal's log holds two arms of the first start's watch, one at its open and one at the settle after it was lost, one arm of the second's, and no arm of either after its exit was written

#### Scenario: A round's wait on an agent that exited

- **WHEN** the unit test `a_rounds_wait_that_writes_an_exit_drops_its_watch` arms a begun start's watch, ends its fake terminal agent, and has its stage wait on the person's round
- **THEN** the round's write holds the start's exit, and the engine holds no watch of the start

### Requirement: The start's secret is not the observation

No process that carries a start's secret SHALL keep its start living: a start whose watch heard its agent's exit SHALL be observed exited while its pane's shell or a process its agent left running carries the secret, and the secret SHALL still mark each process that the start's hold ends (`one-observation-says-whether-a-starts-agent-lives`, `every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A process left with the secret

- **WHEN** the engine scenario `observations: a process left with the secret keeps no start living` has the fake terminal send a begun fix's agent's exit while the fake host holds a process carrying its start's secret
- **THEN** the next settle observes the start exited, closes the stage lost and frees its room, and ends the start's hold, naming that process

### Requirement: A start written before reads its live flag once

A start's record written with a `live` flag SHALL read it once: a live start as named by its terminal with no observation, which the next settle observes, and one not live as exited, read from a record written before. Its record SHALL be written back with no `live` flag (`flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now`).

#### Scenario: Records written with the flag

- **WHEN** the unit test `a_start_written_with_a_live_flag_reads_its_observation` reads a start written with `"live": true` and one with `"live": false`, and writes each back
- **THEN** the first reads named with no observation, the second named and exited from a record written before, and neither written back holds `live`
