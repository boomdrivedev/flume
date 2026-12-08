## ADDED Requirements

### Requirement: An agent unread past its working limit is reported

A settle that reads a live start's agent neither quiet nor working, asking or waiting on its own work, a part of it unread, at or past its stage's working limit SHALL record an end of the place for that start, keyed `unread/<stage>/<start>`, naming since when the agent was read unread and what flume could not read of it, and delivered to each of the place's recipients as every end is. Such an agent SHALL NOT be read stuck or ended (31, 43, 44, 118).

#### Scenario: An agent unread past its limit

- **WHEN** a fix's code agent, launched for `ops`, has a state the terminal cannot read from its beginning, with nothing delivered, and the place is settled again and again for an hour
- **THEN** `ops` gets no notice short of the 30-minute limit and one past it naming `code agent unread past its limit`, `the agent's state` and `unread/code/1`; code stays begun and no agent is ended (31, 43, 44, 118)

### Requirement: An unread report goes once per start

A start SHALL record one unread report at most, however many settles read its agent unread past its limit. A start whose agent a reading cleared before its limit SHALL record none (43, 44).

#### Scenario: Settled again and again

- **WHEN** the agent unread past its limit is settled every five minutes for the rest of the hour
- **THEN** `ops` gets no second notice and the place holds one unread report (43)

#### Scenario: An agent read before its limit

- **WHEN** the same agent is unread for 20 minutes and then read waiting, and the place is settled again and again until 45 minutes from its beginning
- **THEN** `ops` gets no notice and the place records no end (31, 43, 44)
