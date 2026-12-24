## MODIFIED Requirements

### Requirement: A conversation idle past its hibernate time is hibernated

A settle SHALL hibernate the running conversation of a stage whose kind hibernates it once its agent has been quiet for its hibernate time with no question open, no own work running, no answer being handed to it, and nothing unread and no message unconfirmed at its address (90, 91, 120, 212; `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: An hour after the last turn

- **WHEN** a place of a kind whose talk stage is a conversation that hibernates is launched with no layer giving `hibernate_after`, its agent's turn ends, and settles read it quiet over an hour on the fake clock
- **THEN** the settle at the hour ends the agent through the fake terminal, talk reads `hibernating` since then, why `idle`, its start not live, and the host's agents running drop by one (70, 212, S124)

#### Scenario: Asking, own work, a message

- **WHEN** a hibernating conversation's agent is past its hibernate time and is asking a person, or its own work runs, or an answer is being handed to it, or a message at its address is unconfirmed
- **THEN** no settle hibernates it until none holds and it has been quiet its hibernate time again (90, 91, 212)

#### Scenario: Zero never hibernates on idling

- **WHEN** a launch gives `--agent talk.hibernate_after=0` and talk's agent is quiet for a day
- **THEN** talk is never hibernated on its idling (212)

#### Scenario: A stage whose kind does not hibernate it

- **WHEN** a conversation of a kind that does not declare it hibernates is quiet for a day
- **THEN** it is never hibernated, and runs as a conversation does (109, 212)

#### Scenario: Two settles at once

- **WHEN** two settles read a conversation due to hibernate at once
- **THEN** its agent is closed once and its hibernation recorded once (74, 75)

### Requirement: A caller hibernates a stage

`flume hibernate <place>` SHALL hibernate the live agent of a place's current stage whose kind hibernates it, as a settle does, one not quiet only when forced. It SHALL be refused, naming the place, for a stage whose kind does not hibernate it or a place with no live agent, and unforced while an answer is being handed to the agent, or, naming its key, while anything at its address is unread or a message there unconfirmed, but where its place waits on an answer (31, 54, 212).

#### Scenario: A conversation hibernated at its caller's word

- **WHEN** a caller hibernates a place whose talk conversation hibernates, its agent quiet
- **THEN** the agent is ended, talk reads `hibernating` since then, why `caller` (212)

#### Scenario: A working agent

- **WHEN** a caller hibernates a place whose hibernating talk agent works, unforced, then forced
- **THEN** the first is refused naming the agent not quiet, and the forced one ends it and talk reads `hibernating` (31, 212)

#### Scenario: Refused

- **WHEN** a caller hibernates a fix place, whose kind hibernates nothing, and then a place whose hibernating talk is already hibernating
- **THEN** each is refused naming the place, the first that its kind does not hibernate the stage and the second that it has no live agent, and nothing changes (212)

#### Scenario: A message unconfirmed

- **WHEN** a caller hibernates, unforced, a place whose talk agent is quiet with a message at its address noticed and not confirmed
- **THEN** it is refused naming the message's key, and nothing changes (212)

#### Scenario: A message unconfirmed while the agent is kept open

- **WHEN** a caller hibernates, unforced, a place whose code agent is quiet and kept open for its answer, with a message at its address unconfirmed, and then answers "use notes.md"
- **THEN** the agent is ended and code hibernates, why `caller`, still waiting on its answer, the message waiting; and the answer resumes code's session, its prompt the question, the answer and then the message with its confirm (42, 212, 213)

### Requirement: A resume carries the stage's own session

A caller's `flume resume`, a message to the place, and the answer to the stop-short a hibernated agent waits on SHALL each resume a hibernating stage: one fresh agent under its own identity, the stage's start number kept and its starts not counted, carrying the hibernated conversation where its profile can. Its prompt SHALL be the question with its answer, or flume's words at a bare resume, then what is unread at its address, then the way to stop short (28, 30, 42, 53, 179, 213; core.10).

#### Scenario: A message next morning

- **WHEN** talk hibernated idle, and next morning its caller messages the place "where were we?"
- **THEN** a fresh agent `flume:<repository>:<place>:talk:1.1` starts on the account the hibernated agent ran under, its record naming the hibernated agent's session, its prompt the message with its sender and its confirm, then the way to stop short, talk's starts still 1, and the message is answered with the place's status (53, 213, S124)

#### Scenario: The answer three hours later

- **WHEN** code hibernated at the end of its keep-open time, and three hours later a message naming its stop-short's key answers "use notes.md"
- **THEN** the answer is recorded on the stop-short with who gave it, its key and when, code resumes its session with the question then the answer as its prompt, and once its agent commits and goes quiet code reads delivered (42, 198, 213, S125)

#### Scenario: A bare resume

- **WHEN** a caller resumes a place whose talk hibernates
- **THEN** talk's resumed agent's prompt is flume's words that its session resumes and what ran in it then has stopped, then the way to stop short (213)

#### Scenario: A resume of nothing hibernating

- **WHEN** a caller resumes a place whose current stage is running
- **THEN** it is refused naming the place, and nothing changes (213)

### Requirement: A delivery resumes a role whose place hibernates

What is unread at the address of a place whose current stage hibernates, a role's or its agent's own, SHALL resume it by `delivery`: its start SHALL claim it under the resume's identity, its prompt those deliveries, then the way to stop short, or flume's bare resume's words where none is unread then; recorded handed by `session-start` once received and let go where never begun (146, 213, 214). A stage that waits on its answer SHALL be resumed by that answer alone.

#### Scenario: Two messages and an end while asleep

- **WHEN** `east/ops`'s talk hibernates, and two messages and a fix's end come for `east/ops`
- **THEN** one resume starts, by `delivery`, its prompt the three as one batch, each with its confirm, then the way to stop short; each is recorded handed once the prompt is received, and status gives the resume by `delivery` (213, 214)

#### Scenario: A resume that never began

- **WHEN** that resume is read never begun
- **THEN** its claims are let go, nothing is recorded handed, and the start after it carries the same batch

#### Scenario: Handed meanwhile

- **WHEN** a delivery the resume was put waiting for is collected by the address's `flume inbox` before the resume's start fills its prompt, and nothing else is pending
- **THEN** the resume's prompt is flume's words for a bare resume, then the way to stop short

#### Scenario: A hibernated agent waiting on its answer

- **WHEN** `east/ops`'s talk ended short needing an answer and was hibernated at the end of its keep-open time, and a message comes for `east/ops`
- **THEN** nothing is resumed, and the message waits until an answer resumes the talk, whose prompt holds the question, the answer and then the message with its confirm (42, 214)

### Requirement: A role's place holding a batch is not hibernated on its idling

A place whose address, a role's or its agent's own, holds something unread or a message unconfirmed SHALL NOT be hibernated on its idling, since its agent has yet to act on it; a message SHALL never lengthen the time that an agent is kept open for an answer, whose end hibernates the agent where its kind hibernates the stage and otherwise lets it go (198, 212, 214; `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: Kept open for an answer

- **WHEN** a code agent kept open for its answer, whose kind hibernates the stage, has a message come to its address and stay unconfirmed, and its time kept open ends
- **THEN** its end gives the same time kept open until as before the message, the settle at that time hibernates it, and status gives the message waiting on the stage's answer

#### Scenario: A batch the terminal could not hand

- **WHEN** `east/ops`'s talk, whose fake agent gives a channel that is not reached, is quiet past its hibernate time with a message pending there
- **THEN** no settle hibernates it, however old the message, and once its inbox confirms the message and its agent is quiet its hibernate time again, a settle does
