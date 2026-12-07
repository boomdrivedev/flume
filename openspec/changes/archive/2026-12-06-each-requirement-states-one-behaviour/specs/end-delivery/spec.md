## MODIFIED Requirements

### Requirement: A recipient takes every delivery pending for it as one prompt

At its next wait a recipient with no storage of its own SHALL be
handed, as one prompt, every delivery whose readers name it, past its
position, handed to it by nothing and claimed for it by nothing, but a
drop's or a done's end, in the order of their numbers, each item the
delivery's message followed by the way that recipient confirms it; each
SHALL be recorded handed on the send's answer, an end by `notice` and a
message by `message` (43, 214, 215; weir 103).

#### Scenario: Two messages and an end while a role works

- **WHEN** a role's run's agent works, two messages for its address and a fix's end come, and its agent then goes quiet and its place settles
- **THEN** nothing is typed while it works, and the run's session receives one prompt holding the two messages and the end in the order of their numbers, each with its confirm, the items joined by one blank line, each recorded handed to the address (S126)

#### Scenario: Something handed before

- **WHEN** an end was handed to `ops` by its inbox, and a message comes for `ops` after it
- **THEN** the next batch to `ops` holds the message alone

## ADDED Requirements

### Requirement: The settle records each end and its delivery

The settle that reads a stage's end, a stage lost, never begun or
stuck, a submission's outcome or a stall SHALL record it on the place
as an end, with what flume read, and SHALL record its delivery,
numbered in the host's feed, to its recipients, as "An end's
recipients" gives them (7, 43, 46, 95, 214, 215).

#### Scenario: An agent killed

- **WHEN** a code stage's agent is killed with nothing delivered and the watch's settle reads the stage lost
- **THEN** each recipient gets one notice that the stage is lost, and the end carries what flume read of it (43, 45, S28)

#### Scenario: A landing and a failure

- **WHEN** the merge queue's inbox gives the place's submission failed, and later landed
- **THEN** each outcome is an end handed once to each recipient, the failure with the merge queue's words and the landing with the commit it landed as (43, 133)

### Requirement: The settle hands each end once to each recipient with no storage of its own

The settle SHALL hand each end to each recipient with no storage of its
own once, as a notice into its own session at its next wait, recorded as
a hand-over with to whom and when, the end owed while it lies past that
recipient's position (7, 43, 46, 95, 214, 215).

#### Scenario: A delivery and its record

- **WHEN** a fix's code stage delivers at a head and the settle reads it, with the session `ops` waiting in the fake terminal
- **THEN** the fake terminal records one notice to `ops` naming the place and the end, and status gives the end handed to `ops` by notice with when, still owed to `ops`

#### Scenario: Settled twice

- **WHEN** the same place is settled again after the end was handed over
- **THEN** the fake terminal records no second notice to `ops` (74)

#### Scenario: A recipient that is a reader with storage

- **WHEN** the host names `runner` a reader with storage of its own, a fix whose recipients are `ops` and `runner` delivers its code end, and sessions named `ops` and `runner` wait in the fake terminal
- **THEN** one notice goes to `ops` and none to `runner`, the end's delivery names both, and no hand-over to `runner` is recorded

### Requirement: A wait names its place and answers at once with an end it finds

`flume wait` SHALL name a place and its stage or its submission, and the
recipient it waits as. It SHALL answer at once with an end of that stage
or submission owed to the recipient, recording a hand-over by the wait,
and confirming it where `--confirm` is given as far as "A call that
confirms on receipt never passes a delivery it did not give" lets it;
and answer one the recipient's position passed as a read, handing
nothing over (43).

#### Scenario: A restarted recipient waits again

- **WHEN** a recipient's session restarts while waiting on a place's submission, the submission lands, and the recipient runs the same wait
- **THEN** the wait answers at once with the landing and its commit, and the end reads handed to that recipient by the wait and still owed to it

#### Scenario: A wait that confirms

- **WHEN** the recipient, owed nothing before the landing, runs the wait again with `--confirm`
- **THEN** it answers with the landing, and the recipient's position stands at the landing's number, the wait's hand-over and its confirm recorded together (weir 103)

### Requirement: A wait with no end to answer follows the host until one or its timeout

Where no end of its stage or submission is owed to its recipient or
passed by that recipient's position, `flume wait` SHALL follow the
host's state until such an end, or exit still waiting when its timeout
passes (43).

#### Scenario: The timeout

- **WHEN** a wait with a timeout of one minute finds nothing owed and the place's stage still runs after a minute
- **THEN** the wait exits still waiting, with its own exit, and records no hand-over

### Requirement: The inbox gives and hands over what is owed to its recipient

`flume inbox` SHALL give every end owed to a recipient, of every place
on the host, with what 43 names, its key, its delivery's key and number,
whether expired, and every message owed to it, with its key, number,
sender, time and words; and SHALL record a hand-over of each to that
recipient (43, 214, core.25).

#### Scenario: Collected after a restart

- **WHEN** two ends of two places are owed to `ops` while its session is gone, and its restarted session runs `flume inbox` as `ops`
- **THEN** the answer holds both ends whole, each with its key, its delivery's key and its number, each handed to `ops` by the inbox, and a second `flume inbox` gives both again

#### Scenario: A message collected

- **WHEN** a message is owed to `east/planner` with an end of a fix, and `flume inbox --recipient east/planner` runs
- **THEN** the answer gives the end under `ends` and the message under `messages`, with its key, its number, its sender and its words, each handed to `east/planner` by the inbox and owed to it

### Requirement: The inbox confirms on receipt where --confirm is given

`flume inbox` SHALL confirm on receipt where `--confirm` is given, as
"A call that confirms on receipt never passes a delivery it did not
give" says. Status, a wait's read and an inbox for another recipient
SHALL confirm nothing (43, 214, core.25).

#### Scenario: Collected and confirmed

- **WHEN** two ends of two places are owed to `ops`, its `flume inbox` has given both, and `ops` runs `flume inbox --confirm`
- **THEN** the answer holds both ends, `ops`'s position moved by this call to the later one's number, and a third `flume inbox` gives nothing

## REMOVED Requirements

### Requirement: The settle delivers each end once to each recipient

**Reason**: It ran past 500 characters, which `openspec validate --strict` fails, it stated two behaviours, and OpenSpec's archive keeps every scenario of a MODIFIED requirement, so its halves are requirements of their own.

**Migration**: "The settle hands each end once to each recipient with no storage of its own" and "The settle records each end and its delivery" state it whole, each with the scenarios that prove it, every scenario under its own name.

### Requirement: A wait is by place

**Reason**: It ran past 500 characters, which `openspec validate --strict` fails, it stated two behaviours, and OpenSpec's archive keeps every scenario of a MODIFIED requirement, so its halves are requirements of their own.

**Migration**: "A wait names its place and answers at once with an end it finds" and "A wait with no end to answer follows the host until one or its timeout" state it whole, each with the scenarios that prove it, every scenario under its own name.

### Requirement: The inbox collects what is pending

**Reason**: It ran past 500 characters, which `openspec validate --strict` fails, it stated two behaviours, and OpenSpec's archive keeps every scenario of a MODIFIED requirement, so its halves are requirements of their own.

**Migration**: "The inbox gives and hands over what is owed to its recipient" and "The inbox confirms on receipt where --confirm is given" state it whole, each with the scenarios that prove it, every scenario under its own name.
