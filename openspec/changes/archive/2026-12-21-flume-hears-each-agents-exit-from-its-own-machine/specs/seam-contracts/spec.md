# Spec Delta

## ADDED Requirements

### Requirement: The terminal seam arms one watch on an agent's exit

The terminal seam SHALL arm, for an agent or a run by its identity, one watch that answers what it heard: nothing, no sender yet, the exit with why, or its sender out of reach with why. Arming SHALL be one read within the terminal's bound, so an agent already gone is heard exited at once, and the watch SHALL call the wake it is given once when it hears the exit or loses its sender. It SHALL settle nothing (`an-agent-lives-until-its-machine-sends-its-exit`, `no-terminal-settles-a-place`).

#### Scenario: A watch hears its agent's exit

- **WHEN** the terminal seam's scenario `a watch hears its agent's exit` opens an agent, arms its watch, and its harness ends the agent's program
- **THEN** the watch answered nothing before the end, calls its wake once, and then answers the exit

#### Scenario: A watch armed on an agent already gone

- **WHEN** the terminal seam's scenario `a watch armed on an agent already gone hears its exit at once` opens an agent, its harness ends its program, and a watch is armed only then
- **THEN** the watch answers the exit at its first answer, gone or with its code

#### Scenario: A watch armed on an identity never opened

- **WHEN** the terminal seam's scenario `a watch on an identity never opened hears it gone` arms a watch on an identity the terminal never opened
- **THEN** the watch answers it exited, gone

### Requirement: A terminal that builds no watch keeps none

A terminal that builds no watch SHALL answer each watch's sender out of reach, saying the terminal keeps no watch: the seam's default, which no terminal profile of flume's keeps, so a start under it is observed unknown and holds room (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: The seam's default

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_keeps_no_watch` arms a watch on a terminal that answers only the seam's required operations
- **THEN** the watch answers its sender out of reach, saying the terminal keeps no watch, and never calls its wake

### Requirement: The types of an exit and an observation

The seams SHALL pass one type for an agent's exit, its code, ended with no code read, gone when its watch was armed, lapsed, never opened, never renewed, or read from a record written before; one for what a watch heard; and one for an observation, coming up, living with its doing and what it said, unknown with why, or exited with its exit. Each SHALL serialize to JSON and back unchanged.

#### Scenario: Round trips

- **WHEN** the unit test `an_observation_round_trips` writes and reads each exit, each answer of a watch, and each observation, a living one working with its start's word, its receipt and its asking read
- **THEN** each reads back unchanged

## MODIFIED Requirements

### Requirement: What the agent and terminal seams read

The agent seam SHALL say whether the agent has said it started under its
start's identity (135); the terminal seam SHALL name the session a
command runs in, for a launch's default recipient (7), give what it
shows of an agent (136), and arm a watch on its exit. No seam SHALL say
from the agent's own record whether its session ended.

#### Scenario: Started and screen

- **WHEN** the fake agent holds no started word for a start, and the fake terminal shows lines for its agent
- **THEN** `started` reads no and `screen` gives those lines (135, 136)

### Requirement: The agent seam says which parts its profile builds

The agent seam SHALL give, for its program, which of the parts a profile may degrade its profile builds from the program's own record; every other part is degraded, read as its part says. None SHALL be built by default. Whether a profile offers send-back, on-quiet and deliver, reports windows and reads its mode back SHALL be read from its parts, and a part not built SHALL be answered the lesser way where it is asked (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A profile that builds no part

- **WHEN** the unit test `a_profile_that_keeps_the_seams_defaults_builds_no_part` asks an agent profile that keeps the seam's defaults for its parts
- **THEN** each of the fifteen is degraded, in their order, each with how flume reads it; and it offers neither send-back, on-quiet nor deliver, reports no windows and reads no mode back

#### Scenario: A profile's answers agree with its parts

- **WHEN** the agent seam's scenarios run against a profile: the fake agent building every part, starting through the launcher, reading the four from its terminal, carrying none, taking no own settings, passing no instructions, reporting no windows and offering no hooks
- **THEN** its parts name each of the fifteen once; send-back, on-quiet, deliver, windows and the mode's read-back are offered exactly where its parts build them; and each part it does not build answers the lesser way: started, received, asking, own work, spent and windows unknown, last words none, guard and carry not offered, own settings given refused and no key reserved

### Requirement: The type of a part

The seams SHALL pass one type for a part a profile may degrade, which SHALL serialize to its word and back unchanged: `started`, `received`, `asking`, `own_work`, `last_words`, `spent`, `windows`, `send_back`, `guard`, `on_quiet`, `deliver`, `mode`, `instructions`, `carry` or `own_settings`. A word that is no part SHALL be refused naming it. Each part SHALL give its name and how flume reads it where its profile does not build it, naming no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: Each part written and read

- **WHEN** the unit test `each_part_reads_back_from_its_word` writes each of the fifteen parts to JSON and reads it back, and reads the words `colour` and `ended` as parts
- **THEN** each reads back unchanged from its word, and `colour` and `ended` are each refused naming it

#### Scenario: A part's name and its lesser reading

- **WHEN** the same test reads the names of `send_back`, `own_work` and `own_settings`, and how flume reads `carry`, `own_work` and `started` where a profile does not build them
- **THEN** the names are `send-back`, `own work` and `own settings`; carry reads as not offered, a stage whose agent stopped at its account's usage limit starting afresh; own work as read from the terminal, none once two settles a minute or more apart read the agent waiting; and started as read from flume's launcher, once the terminal reads the program running in the process its word names
