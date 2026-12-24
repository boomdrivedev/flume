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

- **WHEN** a code agent answered in its session by its terminal works five minutes and then stays quiet with nothing delivered, under the watch's settles
- **THEN** it is read quiet from the first settle that reads it so, and the settle at its 30-minute limit ends code short in flume's words, its agent kept open and not ended (42, 44, 118)

### Requirement: A stop-short records its prompt's receipt

Where no settle recorded a start's prompt received, the core SHALL read the receipt from the agent when it takes the agent's stop-short. It SHALL record the receipt with the end. The terminal then hands the answer that the agent waits for, once it waits, as a prompt is sent (38, 42, 53).

#### Scenario: A stop-short before any settle read the prompt received

- **WHEN** a code agent takes its prompt and stops short before any settle reads the receipt, and a retry answers `notes.md`
- **THEN** the stop-short records the receipt, the fake terminal hands the answer to the agent kept open, and code reads begun under its first start (S4, 38, 42)

### Requirement: A stuck stage's end is its one notice

The end short of a stuck stage SHALL be the one end of that quiet spell, delivered once to each of the place's recipients. Its message, as the inbox gives it, SHALL add `clear:` and the command that clears it. No stuck end SHALL be recorded beside it (43, 44).

#### Scenario: An idle agent's stage ends short with one notice

- **WHEN** a fix's code agent, with no way to send back, stays quiet past the 30-minute limit with nothing delivered, and the place is settled again and again, `ops`'s inbox reading what its notice names
- **THEN** code ends short with flume's words naming the agent and `flume retry fix--one`, `ops` gets one notice that code ended short, its inbox gives the end with `clear: flume retry fix--one`, the agent is not ended, and the place waits on that stop-short (41, 43, 44)

### Requirement: An agent unread past its working limit is reported

A settle that reads a live start's agent neither quiet nor working, asking or waiting on its own work, a part of it unread, at or past its stage's working limit SHALL record an end of the place for that start, keyed `unread/<stage>/<start>`, naming since when the agent was read unread and what flume could not read of it, and delivered to each of the place's recipients as every end is. Such an agent SHALL NOT be read stuck or ended (31, 43, 44, 118).

#### Scenario: An agent unread past its limit

- **WHEN** a fix's code agent, launched for `ops`, has a state the terminal cannot read from its beginning, with nothing delivered, and the place is settled again and again for an hour, `ops`'s inbox reading what its notice names
- **THEN** `ops` gets no notice short of the 30-minute limit and one past it naming `code agent unread past its limit`, and its inbox gives the end with `the agent's state` and `unread/code/1`; code stays begun and no agent is ended (31, 43, 44, 118)

### Requirement: An unread report goes once per start

A start SHALL record one unread report at most, however many settles read its agent unread past its limit. A start whose agent a reading cleared before its limit SHALL record none (43, 44).

#### Scenario: Settled again and again

- **WHEN** the agent unread past its limit is settled every five minutes for the rest of the hour, `ops`'s inbox having read the report
- **THEN** `ops` gets no second notice and the place holds one unread report (43)

#### Scenario: An agent read before its limit

- **WHEN** the same agent is unread for 20 minutes and then read waiting, and the place is settled again and again until 45 minutes from its beginning
- **THEN** `ops` gets no notice and the place records no end (31, 43, 44)

### Requirement: An own-work report goes once per start

A start SHALL record one own-work report at most, however many settles read its agent waiting on its own work past its limit (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: Settled again and again on its own work

- **WHEN** the agent waiting on its own work past its limit is settled every five minutes for the rest of the hour, `ops`'s inbox having read the report
- **THEN** `ops` gets no second notice and the place holds one own-work report

### Requirement: An agent waiting on its own work past its limit is reported

A settle that reads an agent waiting on its own work at or past its stage's working limit, counted from the latest of its first reading so, the stage's beginning, its last answer and the head's last move, SHALL record an end of the place for that start, keyed `own-work/<stage>/<start>`, naming each task its profile names. A conversation's agent SHALL NOT be reported so (`a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`).

#### Scenario: An agent waiting on its own work past its limit

- **WHEN** a fix's code agent, launched for `ops`, delivers its commits and is read waiting with its own work running, the task `b1` described `run the suite`, and the place is settled again and again for an hour, `ops`'s inbox reading what its notice names
- **THEN** `ops` gets no notice short of the 30-minute limit and one past it naming `code agent waiting on its own work past its limit`, and its inbox gives the end with `the task b1 (run the suite)` and `own-work/code/1`; code stays begun and no agent is ended

### Requirement: An agent that outlives its start past its limit is said once

Where the agent of a start closed never begun has stayed not quiet, or unread, for its stage's working limit since a settle first read it so, that settle SHALL record one end of the place for the start, keyed `outlives/<stage>/<start>`, owed to each of the place's recipients, and none after it. The agent SHALL NOT be ended (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A late agent that never goes quiet

- **WHEN** the engine scenario `late opens: a late agent that never goes quiet is said once and not ended` launches a fix for `ops` whose open goes unanswered and whose agent comes up late and works, and settles the place every five minutes for an hour, `ops`'s inbox reading what its notice names
- **THEN** `ops` gets no notice of it short of the 30-minute limit and one past it, and its inbox gives the end, naming the agent, that it holds room and `outlives/code/1`; the place holds one such end, and the terminal's log holds no close

#### Scenario: A terminal that never answers

- **WHEN** the engine scenario `late opens: a terminal that never answers is said once` runs the same fix while the fake terminal never answers for the start
- **THEN** `ops` gets one notice past the limit and no second once its inbox read it, and the end the inbox gives says that the terminal has not answered whether the agent runs and that there is nothing to run, and names no command that ends it; a forced stop is refused, and the start still holds its room

#### Scenario: An agent that goes quiet before its limit

- **WHEN** the engine scenario `late opens: an agent that starts late is counted and stopped once quiet` runs
- **THEN** `ops` gets no `outlives` end

### Requirement: A notice names a forced end only where flume takes it

The message of the end of an agent that outlives its start, as the inbox gives it, SHALL name the command that ends the agent by force only where flume would take it. While the terminal has not answered for an unanswered start of the place, whichever start the end is of, it SHALL name none and say that there is nothing to run (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: An answered start whose watch is lost

- **WHEN** the engine scenario `late opens: an answered start whose watch is lost is said with the forced end, which flume takes` closes a fix's code never begun while its agent works, its open answered, and then loses the watch on the agent past the limit
- **THEN** `ops` gets one notice, its inbox gives the end naming `flume stop fix--one --force`, and flume takes that command and closes the agent

#### Scenario: A busy agent beside an unanswered start

- **WHEN** the engine scenario `late opens: a busy agent beside an unanswered start is said with no command` runs a statechart stage of two sessions past the limit, the agent of one working after its start closed never begun and the open of the other unanswered
- **THEN** the message of the working agent's end says that there is nothing to run, naming the unanswered start and no command that ends the agent, and a forced stop and a forced retry are each refused naming the unanswered start
