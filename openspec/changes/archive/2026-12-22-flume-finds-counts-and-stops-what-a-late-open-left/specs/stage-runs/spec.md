# Spec Delta

## ADDED Requirements

### Requirement: An agent that outlives its start past its limit is said once

Where the agent of a start closed never begun has stayed not quiet, or unread, for its stage's working limit since a settle first read it so, that settle SHALL record one end of the place for the start, keyed `outlives/<stage>/<start>`, owed to each of the place's recipients, and none after it. The agent SHALL NOT be ended (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A late agent that never goes quiet

- **WHEN** the engine scenario `late opens: a late agent that never goes quiet is said once and not ended` launches a fix for `ops` whose open goes unanswered and whose agent comes up late and works, and settles the place every five minutes for an hour
- **THEN** `ops` gets no notice of it short of the 30-minute limit and one past it, naming the agent, that it holds room and `outlives/code/1`; the place holds one such end, and the terminal's log holds no close

#### Scenario: A terminal that never answers

- **WHEN** the engine scenario `late opens: a terminal that never answers is said once` runs the same fix while the fake terminal never answers for the start
- **THEN** `ops` gets one notice past the limit, saying that the terminal has not answered whether the agent runs, and the start still holds its room

#### Scenario: An agent that goes quiet before its limit

- **WHEN** the engine scenario `late opens: an agent that starts late is counted and stopped once quiet` runs
- **THEN** `ops` gets no `outlives` end
