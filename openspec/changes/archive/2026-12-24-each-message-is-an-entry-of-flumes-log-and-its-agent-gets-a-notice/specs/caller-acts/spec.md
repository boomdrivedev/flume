## MODIFIED Requirements

### Requirement: An answer reaches the agent kept open

A retry with words naming a stage ended short needing an answer, or a message to its place, while its agent is kept open, SHALL be its answer: the core SHALL type the question and the answer at that agent's prompt by its terminal, as a prompt is sent, record the answer on that stop-short with its act and when it was sent and received, end each hold on the stage, and carry it on as begun under the same start, starting and ending no agent and counting no start (42, 47 to 50, 53 to 55, 198).

#### Scenario: A retry's answer

- **WHEN** a code agent ended short needing an answer, "Which file?", its agent kept open, and its caller retries code with the words "notes.md"
- **THEN** the same agent receives "The question: Which file?" then "The answer: notes.md" as one prompt, code reads begun under its first start and started once, and the stop-short's end holds the answer "notes.md" with `retry` and when it was sent and received (S4, 42, 49, 50)

#### Scenario: A tell's answer

- **WHEN** a caller runs `flume tell`, message's alias, with "notes.md" to a place whose code ended short needing an answer, its agent kept open
- **THEN** the same agent receives the question then the answer, code reads begun under its first start, and the stop-short's end holds the answer with `message` (42, 53, 55)

#### Scenario: A message's answer

- **WHEN** a caller messages "notes.md" to a place whose code ended short needing an answer, its agent kept open
- **THEN** the same agent receives the question then the answer, code reads begun under its first start, and the stop-short's end holds the answer with `message` (42, 53, 55)

#### Scenario: An answer taken before its session ends

- **WHEN** a code agent kept open takes a message's answer, commits and ends its session, and a settle reads it let go, `agent_ended`, before the message reads the answer received
- **THEN** the stop-short's end holds the answer with `message`, and code, carried on under its first start, reads delivered from its commit (42, 96, 121)

#### Scenario: A repeating stage's answer

- **WHEN** the third repetition of change@2's code stops short needing an answer, its agent kept open, and its caller retries code with words
- **THEN** the same agent receives the question and the answer, and code carries on its third group under the same start, never its first group with a task unticked (142, 198)

#### Scenario: An answer the agent does not take

- **WHEN** an answer is given while the asking agent is asking a person in its pane, until ten minutes pass
- **THEN** it is refused with nothing typed, nothing is recorded, and the stage still waits on its answer (53, 54)

#### Scenario: An answer after the time passed

- **WHEN** a retry with words comes once the agent's time kept open has passed, before any settle read it let go
- **THEN** the agent reads let go, it is ended once quiet, and a fresh agent starts whose prompt carries the question and the answer (42, 49, 198)

### Requirement: How a take's words are read reaching the agent kept open

A take's words SHALL read reached where the agent's own record reads them received, or, for a profile that builds no such record, where the agent reads working or asking after a sending; and not reached where nothing was sent, the agent ended, or it waits for input 60 seconds after the last sending. An agent read neither way SHALL keep its take until it lapses. No answer SHALL wait on a start for its agent to take it (42, 53, 75).

#### Scenario: A take whose words the agent's program took

- **WHEN** a take's words were sent to the agent kept open, its own record reads them received, and the command ended
- **THEN** the next settle records the answer, sent when the take's sending was marked

### Requirement: A message to a place's agent

A message naming a place, but one that is its stage's answer, SHALL wait at the address of the place's agent, or at the role's address where the place is a role's. It SHALL start, end, hold and move no stage, but as the answer to an agent kept open or as the resume of a hibernating stage, and nothing of it SHALL be typed into an agent that works or asks (53 to 55, 198, 213; `a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: A message into a question, then into work

- **WHEN** a caller messages an agent that is asking, then messages it again while it works
- **THEN** each is recorded at once and nothing is typed, the question still stands, and the stage is unchanged (S6)

#### Scenario: A message once the agent is let go

- **WHEN** a caller messages a place whose code ended short needing an answer and whose agent was let go
- **THEN** the message is recorded and waits, the stage still waits on its answer, and the status answered names the retry that answers it, whose fresh agent's prompt carries the message (42, 53, S104)

#### Scenario: A message naming a role's place

- **WHEN** a caller messages the place of `east/planner`'s run, which works
- **THEN** the message is a delivery at `east/planner`, and the place has no address of its own

### Requirement: A message no address can take is refused

A message naming a role's address no source declares, two declare, or whose stream the host does not declare SHALL be refused naming why, recording nothing; and one naming an address with `--answers` SHALL be refused naming that an answer is a place's (42, 53, 132, 193).

#### Scenario: A message to an address no source declares

- **WHEN** a caller messages `east/nobody`, which no source declares
- **THEN** it is refused naming that no source declares it, and the host's deliveries are unchanged (132)

#### Scenario: A bound with an address

- **WHEN** a caller messages `east/planner` with `--within 1m`
- **THEN** it is refused as an option `flume message` does not know, and nothing is recorded

#### Scenario: An answer with an address

- **WHEN** a caller messages `east/planner` with `--answers stage/code/1/ended-short`
- **THEN** it is refused naming that an answer goes to the place that asked it, and nothing is recorded

### Requirement: A message's target

A message's target SHALL be a role's address where it is `<stream>/<role>`, each part a word and neither `.` nor `..`; the agent of the place that holds it where it is `place/<kind>--<name>/<token>`, refused where no place that stands holds that address; and otherwise SHALL name a place as every command names one (53, 132).

#### Scenario: An address and a place

- **WHEN** `flume message east/planner "words"` and `flume message fix--one "words"` run against the fakes, and `./east/planner` names a place's location
- **THEN** the first is a delivery at `east/planner`, the second a message to `fix--one`'s agent, and `flume message ./east/planner "words"` messages that place

#### Scenario: A reply to a place's agent

- **WHEN** the agent of `fix--two` messages `fix--one`, and `fix--one`'s agent runs `flume message` with the sender its inbox names, then with that address and another token
- **THEN** the first is a message to `fix--two`'s agent, and the second is refused naming that no place holds the address

### Requirement: A message to a hibernating stage resumes it

A message naming a place whose stage hibernates SHALL resume the stage at once: recorded at its agent's address, what waits there the resumed agent's prompt, each with its confirm; or, where the stage waits on its answer, recorded as that answer on its stop-short alone, the prompt the question, its words and then what waits (53, 198, 213).

#### Scenario: A message to a hibernating stage

- **WHEN** a caller messages a place whose talk hibernates "go on"
- **THEN** the message is recorded, and talk resumes by `message` with a prompt holding who sent it, "go on" and the command that confirms it (53, 213)

## REMOVED Requirements

### Requirement: A message reaches a place's agent by its deliver part

**Reason**: A message waits at its agent's address, with no bound and no take back, and a notice says that it waits (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

**Migration**: The `message-delivery` requirements hold how a message reaches a place's agent.
