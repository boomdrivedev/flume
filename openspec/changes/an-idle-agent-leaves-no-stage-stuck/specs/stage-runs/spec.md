## MODIFIED Requirements

### Requirement: Stuck, lost and working past its limit

A stage SHALL read stuck once its agent has been quiet past its limit,
30 minutes where none is declared, with nothing delivered or said; lost
once its agent stopped with nothing delivered or said; and its agent
working past its limit when it works that long with nothing delivered,
from the latest of the stage's beginning, its last answer's receipt in
its session and the place's last head move. The settle that reads a
stage stuck SHALL end it short, as "A stuck stage ends short in flume's
words" says. The core SHALL end no agent on any of these accounts (44,
45, 118, 198).

#### Scenario: Stuck under a program with no send-back

- **WHEN** the fake agent gives no way to send back and stays quiet past the limit with nothing delivered
- **THEN** the stage ends short naming the agent, the agent is not ended, and after a retry's words wake it in its session and it ticks the last task the stage ends at its deliverable (S17)

#### Scenario: Limits after an answer

- **WHEN** a code stage began two hours before its agent received an answer in its session, and the agent then works 20 minutes with nothing delivered under a 30-minute limit
- **THEN** it is not read working past its limit, and it is read so once it has worked 30 minutes since the answer (44, 118)

### Requirement: An end carries what was read

The core SHALL deliver a stuck, lost or never-begun end, and the end
of a stage it ended short for its quiet agent, with the agent's last
words, the commits on the place's branch since the start and, for
never begun, the terminal's screen (43, 44; record 0016).

#### Scenario: A stuck stage's notice

- **WHEN** a code stage's agent stays quiet past its limit after two commits, its last message asking nothing
- **THEN** the stage's end carries that message and both commits

## ADDED Requirements

### Requirement: A stuck stage ends short in flume's words

The settle that reads a stage stuck SHALL end it short, needing an
answer, in flume's own words: that flume ended it, the agent, the time
it was quiet, and `flume retry <place>`, the one command that clears
it, naming the stage with `--stage` in a statechart place. Its end SHALL
record `idle_since`, flume's first reading of the agent quiet. The core
SHALL end no agent for it, and SHALL keep the agent open for the answer
as for an agent's own stop-short (41, 42, 44, 198).

#### Scenario: The retry clears it

- **WHEN** a code stage ended short for its quiet agent, and the caller runs the retry its words name
- **THEN** the quiet agent is ended, and code starts again with a fresh agent (44, 49)

#### Scenario: A working agent is never ended short

- **WHEN** a code agent works an hour with nothing delivered under a 30-minute limit
- **THEN** it is read working past its limit, its stage stays begun, and no agent is ended (44, 118)

### Requirement: A stuck stage's end is its one notice

The end short of a stuck stage SHALL be the one end of that quiet
spell, sent once to each of the place's recipients. Its notice SHALL
add `clear:` and the command that clears it. No stuck end SHALL be
recorded beside it (43, 44).

#### Scenario: An idle agent's stage ends short with one notice

- **WHEN** a fix's code agent, with no way to send back, stays quiet past the 30-minute limit with nothing delivered, and the place is settled again and again
- **THEN** code ends short with flume's words naming the agent and `flume retry fix--one`, `ops` gets one notice that adds `clear: flume retry fix--one`, the agent is not ended, and the place waits on that stop-short (41, 43, 44)
