# Spec Delta

## MODIFIED Requirements

### Requirement: A start comes up until its terminal names its agent

Before the terminal's open names a start's agent, the observation SHALL be coming up while flume's opening command runs, and exited, never opened, once it runs no more with no agent named and no unanswered open recorded. A start whose watch has no sender yet, as a printed start before its first renewal, SHALL be coming up until its stage's limit passes from its start, and then exited, never renewed (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: An opening that ends with no agent named

- **WHEN** the engine scenario `observations: an opening that ends with no agent named is never opened` launches a fix whose opening command the fake host ends before the fake terminal's open answers
- **THEN** status gives the start coming up while the command runs, then exited, never opened, and the next settle closes the stage never begun and frees its room

#### Scenario: A watch with no sender past its stage's limit

- **WHEN** the engine scenario `observations: a start whose watch has no sender is never renewed past its limit` launches a fix whose fake terminal arms a watch with no sender yet, and the fake clock passes the stage's limit
- **THEN** status gives the start coming up until the limit, then exited, never renewed, and the next settle closes the stage never begun

### Requirement: flume host stops the agent of a start closed never begun once it is quiet

A start closed never begun whose agent lives SHALL hold room and its account. Each settle of its place SHALL first read whether its agent began after all, save one whose open went unanswered, and else end it once quiet, as a stop with no force does, its stage left never begun. An agent read not quiet, or whose state flume cannot read, SHALL NOT be ended (`a-start-holds-room-only-while-its-agent-lives`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A never-begun agent that waits

- **WHEN** the engine scenario `observations: a never-begun start's agent is stopped once it is quiet` runs a host of one agent, a fix whose fake agent says it started and does not receive its prompt after two sendings while its terminal reads it waiting, the fake terminal holding its exit back, and a second fix waiting for room, and then the fake terminal sends that exit
- **THEN** the first stage closes never begun, a settle ends its agent through the fake terminal with no force, the second fix waits for room while the exit is held back, and it starts at the settle after the exit is heard, the first stage still never begun

#### Scenario: A never-begun agent that works

- **WHEN** the engine scenario `observations: a never-begun start's agent that is not quiet is reported once` closes a fix's stage never begun as the scenario above does, while its fake terminal reads its agent working, settles three times, and then the fake terminal reads it waiting
- **THEN** no settle ends the agent while it works, and the settle after it reads waiting ends it with no force

## ADDED Requirements

### Requirement: A start whose open went unanswered is unknown and holds its room

A start whose open the terminal left unanswered SHALL close its stage never begun at once, in words that say the terminal did not answer and never that it refused. Its observation SHALL be unknown, with the terminal's words, and it SHALL hold its room and its account, in every count and in status, until what the open left is found or the terminal answers that nothing of it runs (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: An open with no answer

- **WHEN** the engine scenario `late opens: an open with no answer reads unknown and holds its room` runs a host of one agent, a fix whose open the fake terminal leaves unanswered, and a second fix, and settles three times
- **THEN** the first fix's code reads never begun with an end that says the terminal did not answer and holds no `refused`; status gives its agent unknown with the terminal's words, among the starts behind the host's count; and the second fix waits for room

#### Scenario: flume host comes back before the terminal answers

- **WHEN** the engine scenario `late opens: an unanswered open is still unknown after flume host comes back` rebuilds the engine over the same store after such an open, and the fake terminal then brings the agent up
- **THEN** the start reads unknown and holds its room at the host's start, and the next settle reads the agent under the same start

### Requirement: What an unanswered open left is stopped once it is quiet

flume SHALL end what an unanswered open left, once it is found, as it ends the agent of a start closed never begun. A pane that the terminal reads running nothing but its shell SHALL count as quiet there. An agent that comes up late SHALL NOT be taken as its stage's, and SHALL be sent no prompt (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A workspace that comes up late

- **WHEN** the engine scenario `late opens: a workspace that comes up late is found and closed` leaves a fix's open unanswered on a host of one agent, a second fix waiting for room, and the fake terminal then brings up what the open made with no program in it
- **THEN** the next settle closes it under the start's identity, the start is exited at its exit, and the second fix's code starts

#### Scenario: An agent that starts late

- **WHEN** the engine scenario `late opens: an agent that starts late is counted and stopped once quiet` brings up the agent of an unanswered open working, the fake agent saying it started, settles twice, and then has the terminal read it waiting
- **THEN** status gives it living and working in the host's count at both settles with no close logged; the settle after it waits closes it with no force; no prompt is sent to it, and the stage stays never begun

### Requirement: An unanswered start ends only on the terminal's own answer

A start whose open went unanswered SHALL be exited only where its watch hears an exit, the terminal's answer that nothing of it runs among them, or its host rebooted. A call with no answer SHALL NOT end it. While it is not exited, flume SHALL open no other start of its stage, on a place of any kind (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: Nothing was left

- **WHEN** the engine scenario `late opens: an unanswered start ends once the terminal answers that nothing runs` leaves a fix's open unanswered, settles while the terminal does not answer, and then has it answer that nothing of the start runs
- **THEN** no settle before that answer frees the room, and the next one after it reads the start exited, gone, and frees its room, its stage never begun and waiting on its caller's retry

#### Scenario: A statechart that goes back to the stage

- **WHEN** the engine scenario `late opens: a statechart opens no other try of a stage beside an unanswered start` runs a kind whose stage's failure goes back to the same stage, its first open unanswered
- **THEN** no second session of the stage opens while the first start is unknown or its late agent lives, and one opens at the settle after its exit
