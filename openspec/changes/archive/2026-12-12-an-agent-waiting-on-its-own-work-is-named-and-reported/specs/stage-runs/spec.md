## ADDED Requirements

### Requirement: A settle keeps since when an agent waits on its own work

A settle that reads a live start's agent waiting, asking no one, with its own work running SHALL keep on its start since when it first read it so, and SHALL clear it at any other reading. Such an agent SHALL NOT be read quiet, stuck or ended (`the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: Own work that ends before the limit

- **WHEN** a fix's code agent works 40 minutes, then waits on its own work for 20 minutes, and then its own work ends with nothing delivered
- **THEN** `ops` gets no notice of its own work and the place records no own-work end

### Requirement: An agent waiting on its own work past its limit is reported

A settle that reads an agent waiting on its own work at or past its stage's working limit, counted from the latest of its first reading so, the stage's beginning, its last answer and the head's last move, SHALL record an end of the place for that start, keyed `own-work/<stage>/<start>`, naming each task its profile names. A conversation's agent SHALL NOT be reported so (`a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`).

#### Scenario: An agent waiting on its own work past its limit

- **WHEN** a fix's code agent, launched for `ops`, delivers its commits and is read waiting with its own work running, the task `b1` described `run the suite`, and the place is settled again and again for an hour
- **THEN** `ops` gets no notice short of the 30-minute limit and one past it naming `code agent waiting on its own work past its limit`, `the task b1 (run the suite)` and `own-work/code/1`; code stays begun and no agent is ended

### Requirement: An own-work report goes once per start

A start SHALL record one own-work report at most, however many settles read its agent waiting on its own work past its limit (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: Settled again and again on its own work

- **WHEN** the agent waiting on its own work past its limit is settled every five minutes for the rest of the hour
- **THEN** `ops` gets no second notice and the place holds one own-work report
