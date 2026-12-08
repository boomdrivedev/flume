## MODIFIED Requirements

### Requirement: Stuck, lost and working past its limit

A stage SHALL read stuck once its agent has been quiet past its limit,
30 minutes where none is declared, with nothing delivered or said; lost
once its agent stopped with nothing delivered or said; and its agent
working past its limit when it works that long with nothing delivered,
from the latest of the stage's beginning, its last answer's receipt in
its session and the place's last head move. A stuck stage SHALL end
short. The core SHALL end no agent for any of these (44, 45, 118,
198).

#### Scenario: Stuck under a program with no send-back

- **WHEN** the fake agent gives no way to send back and stays quiet past the limit with nothing delivered
- **THEN** the stage ends short naming the agent, the agent is not ended, and after a retry's words wake it in its session and it ticks the last task the stage ends at its deliverable (S17)

#### Scenario: Limits after an answer

- **WHEN** a code stage began two hours before its agent received an answer in its session, and the agent then works 20 minutes with nothing delivered under a 30-minute limit
- **THEN** it is not read working past its limit, and it is read so once it has worked 30 minutes since the answer (44, 118)

#### Scenario: Quiet after an answer

- **WHEN** a code agent answered in its session through its deliver part works five minutes and then stays quiet with nothing delivered, under the watch's settles
- **THEN** it is read quiet from the first settle that reads it so, and the settle at its 30-minute limit ends code short in flume's words, its agent kept open and not ended (42, 44, 118)

## ADDED Requirements

### Requirement: An agent flume cannot read is said so

Each settle that reads a begun stage's agent neither quiet nor working, asking or waiting on its own work, a part of it unread, SHALL keep on its start since when it first read it so, and flume's log SHALL say so once. It SHALL go at any other reading and at an answer handed to its session. Such an agent SHALL NOT be read quiet, stuck or working past its limit (31, 44).

#### Scenario: An agent flume cannot read

- **WHEN** a code agent's state cannot be read for an hour with nothing delivered, and then it is read waiting
- **THEN** its stage is neither stuck nor past its limit and status names its state unread; once read waiting, its quiet counts from then and it ends short at its limit (31, 44, 118)
