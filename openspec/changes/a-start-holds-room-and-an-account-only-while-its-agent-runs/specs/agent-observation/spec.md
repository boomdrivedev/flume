## ADDED Requirements

### Requirement: A start still open closes at its agent's exit as its state names

At the settle that writes a start's exit, a start still open SHALL close as its state names: one starting or started never begun, one begun delivered where its deliverable is met and lost otherwise, and one kept open let go. A carried start that said it started SHALL be read as a carried start that did not receive its prompt (`a-start-holds-room-only-while-its-agent-lives`, `never-begun`).

#### Scenario: A started start whose agent exits

- **WHEN** the engine scenario `observations: a start that said it started and exits closes never begun` launches a fix whose fake agent says it started and does not receive its prompt, and the fake terminal sends its program's exit before a second sending
- **THEN** the next settle closes the stage never begun, never lost, with its end `stage/code/1/never-begun`, frees its room, and the stage waits on its caller's retry

#### Scenario: A begun start whose agent exits with its deliverable

- **WHEN** the engine scenario `observations: a begun start whose agent exits with its deliverable closes delivered` has a begun fix's fake agent commit its deliverable while its terminal reads it working, and then the fake terminal sends its program's exit
- **THEN** the next settle closes the stage delivered, never lost, frees its room, and the next stage follows

### Requirement: A copy that the terminal brought back is ended before the place's next start

Before a start opens in a place, flume SHALL end, once quiet and as a stop with no force ends it, each copy that the terminal brought back: an agent standing under the identity of an earlier start of the place whose exit was heard, as herdr's restore brings back a plain `claude --resume`. Such a copy SHALL count in no room (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A copy that waits, after a delivery

- **WHEN** the engine scenario `observations: a copy the terminal brought back is ended before the next start` has a begun stage's fake agent commit its deliverable, then the fake terminal's agents end, as at its restart, and the fake terminal brings that start's agent back bare, waiting
- **THEN** the next settle closes the stage delivered, ends the brought-back agent through the fake terminal with no force before the next stage's start opens, and the next stage's start opens (77, 70)

### Requirement: A copy that is not quiet holds the place's next start

While a copy that the terminal brought back stands not quiet, unread or in a conversation's pane, flume SHALL NOT end it, and the place's next start SHALL wait for room, its wait naming the copy. A terminal that brings no agent back SHALL hold no start, whatever state it reads under an exited start's identity (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A copy that works holds the retry

- **WHEN** the engine scenario `observations: a copy the terminal brought back that works holds the retry` closes a fix's stage never begun at its agent's exit, as a start that said it started and exits does, the fake terminal brings that start's agent back bare and reads it working, the caller retries, and then the fake terminal reads it waiting
- **THEN** the retry waits for room, its wait naming the brought-back agent, no settle ends that agent while it works, and the settle after it reads waiting ends it with no force and the retry's start opens (77, 70, 31)

#### Scenario: A copy that flume cannot read

- **WHEN** the engine scenario `observations: a copy flume cannot read holds the retry` closes a fix's stage never begun at its agent's exit, the fake terminal brings that start's agent back bare and reads its state unknown, and the caller retries
- **THEN** the retry waits for room and no settle ends that agent (77, 70, 31)

#### Scenario: A terminal that brings no agent back

- **WHEN** the engine scenario `observations: a terminal that brings no agent back holds no start` closes a fix's stage never begun at its agent's exit, the fake terminal brings no agent back and reads every agent's state unknown, and the caller retries
- **THEN** the retry's start opens and no agent is ended (77, 70, 32)

### Requirement: flume host stops the agent of a start closed never begun once it is quiet

A start closed never begun whose agent lives SHALL hold room and its account. Each settle of its place SHALL first read whether its agent began after all, and else end the agent once it reads it quiet, as a stop with no force ends it, its stage left never begun. An agent read not quiet, or whose state flume cannot read, SHALL NOT be ended (`a-start-holds-room-only-while-its-agent-lives`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A never-begun agent that waits

- **WHEN** the engine scenario `observations: a never-begun start's agent is stopped once it is quiet` runs a host of one agent, a fix whose fake agent says it started and does not receive its prompt after two sendings while its terminal reads it waiting, the fake terminal holding its exit back, and a second fix waiting for room, and then the fake terminal sends that exit
- **THEN** the first stage closes never begun, a settle ends its agent through the fake terminal with no force, the second fix waits for room while the exit is held back, and it starts at the settle after the exit is heard, the first stage still never begun

#### Scenario: A never-begun agent that works

- **WHEN** the engine scenario `observations: a never-begun start's agent that is not quiet is reported once` closes a fix's stage never begun as the scenario above does, while its fake terminal reads its agent working, settles three times, and then the fake terminal reads it waiting
- **THEN** no settle ends the agent while it works, and the settle after it reads waiting ends it with no force

### Requirement: An agent that outlives its start's close is reported once

Where a settle reads the agent of a start closed never begun not quiet, flume SHALL report it once, naming the start and the room it holds: its stream, its label and its account. The report SHALL be one record in the place's trace and one line of flume host's log, and status SHALL give that settle's time with the place's agent until its exit; a later settle SHALL report nothing more (`a-start-holds-room-only-while-its-agent-lives`, `never-begun`).

#### Scenario: Reported once while it works

- **WHEN** the engine scenario `observations: a never-begun start's agent that is not quiet is reported once` runs
- **THEN** status gives the agent's `outlives_since` at the first of the three settles, the fake telemetry holds one `agent holds room` record under the start's span naming its account, and flume's log holds one line naming the start, its stream, its label and its account

### Requirement: One status reads each start's observation once

A status SHALL read each start's observation once, and SHALL give that one observation wherever it names the start: among the starts behind the host's, a stream's, a label's or an account's count of room, and as its place's agent, which adds what a living agent does and said. So the counts of room and the place's agent never disagree on whether an agent lives (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: One read of each watch

- **WHEN** the engine scenario `observations: a status reads each start's observation once` asks status of a host where two fixes' agents live, one of them working, and a third fix's exit the fake terminal sent and no settle wrote
- **THEN** the fake terminal's log holds one read of each start's watch for that status, the two living starts are among their stream's starts with the observation their place's agent gives, and the third is among no count and its place's agent gives it exited

## MODIFIED Requirements

### Requirement: A start whose watch is out of reach holds room and is said once

A start whose watch's sender is out of reach SHALL be observed unknown, with why, and SHALL hold room. Status SHALL give it with why and since when. The first settle that reads it unknown SHALL write one record of it in the place's trace and one line of flume host's log, each naming the room it holds: its stream, its label and its account. A later settle that reads it unknown again SHALL write none (`one-observation-says-whether-a-starts-agent-lives`, `live`).

#### Scenario: A sender out of reach, then its exit

- **WHEN** the engine scenario `observations: a watch out of reach holds room and is said once` runs a host of one agent, puts a begun fix's watch out of reach on the fake terminal, launches a second fix, settles three times, and then brings the sender back and sends the exit
- **THEN** status gives the first start unknown with why and since the first of those settles, the second fix waits for room, the fake telemetry holds one record of the unknown naming the first start's account, and after the exit the first start is exited and the second fix starts
