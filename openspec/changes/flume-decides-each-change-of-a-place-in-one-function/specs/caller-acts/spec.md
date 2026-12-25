# Spec Delta

## ADDED Requirements

### Requirement: A launch, a drop, a done and a tidy are asked of flume host

`flume launch`, `flume drop`, `flume done` and `flume tidy` SHALL send their request, with an id that the command makes, to `flume host` and SHALL act on nothing themselves. `flume launch` SHALL resolve the launch first, in its own process and environment. Where no `flume host` answers, it SHALL refuse before it does anything, naming the socket (`each-command-of-flume-asks-flume-host`).

#### Scenario: A drop from the command line
- **WHEN** the test `a_command_asks_flume_host_and_acts_on_nothing` runs `flume drop` over fakes of the outside with flume host's socket served in the test
- **THEN** the command's own fakes record no call, flume host's record one close, and the command prints the place's status

#### Scenario: No flume host
- **WHEN** the same test runs `flume drop` with no socket served
- **THEN** the command refuses naming the socket, and no fake records a call

### Requirement: A command waits for the end of what it asked

A command that asks `flume host` so SHALL print its answer once each act that its request began has ended, or once its own time limit passes. At the limit it SHALL say that the request is taken and what still runs. A command that is cut off SHALL leave the request as it stands.

#### Scenario: A command that is cut off
- **WHEN** the test `a_request_goes_on_when_its_command_ends` ends a launch's command while the setup runs
- **THEN** the setup ends, the first stage starts, and the act's end is in the store

#### Scenario: A limit that passes
- **WHEN** the test `a_command_says_what_still_runs` asks for a drop whose close does not answer in the command's limit
- **THEN** the command says that the drop is taken and that the close of the agent still runs

## MODIFIED Requirements

### Requirement: An answer reaches the agent kept open

A retry with words naming a stage ended short needing an answer, or a message to its place, while its agent is kept open, SHALL be its answer: the core SHALL type the question and the answer at that agent's prompt by its terminal, as a prompt is sent, record the answer on that stop-short with its act and when it was sent and received, and carry the stage on as begun under the same start, starting and ending no agent and counting no start (42, 47 to 50, 53 to 55, 198).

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

### Requirement: A retry's words are kept until an agent has read them

Where a retry's start never began, or waited for room or on readiness, the stage SHALL keep the retry's words and the question before them. A later retry with words SHALL replace the words and keep the question. One with none SHALL give both (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: Two retries with words

- **WHEN** the engine scenario "retry: words that no agent read are kept until other words replace them" has a retry with words whose start never begins, then a second with other words
- **THEN** the second's agent gets the second's words and none of the first's

#### Scenario: A second retry with none

- **WHEN** the same scenario makes the second retry with no words
- **THEN** its agent gets the first's words

#### Scenario: Words beside a send-back

- **WHEN** the engine scenario "fix round: the words of a send-back stand before the retry's" retries with words a fix round whose start never began, and in another run one that waits for room
- **THEN** each fresh agent's prompt holds the merge queue's words, then the retry's

### Requirement: A retry whose words can reach no agent is refused

A retry with words SHALL be refused, saying why, before it ends or changes anything, where it names the submission, or a stage whose prompt asks for no words and whose start would be a fresh one. Where the stage waits on readiness and readiness fails again, the retry SHALL be refused with the failed step's words, and its own words SHALL be kept for the next retry (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: The submission

- **WHEN** the engine scenario "retry: words for the submission are refused" retries a fix's submission that the merge queue refused with words, then a base place's
- **THEN** each is refused saying that a submission runs no agent, the place waits as before, and the fake merge queue logs no submit

#### Scenario: A prompt that asks for no words

- **WHEN** the engine scenario "retry: words for a stage whose prompt asks for none are refused" retries a lost stage of such a kind with words, then with none
- **THEN** the first is refused naming the stage and that its prompt takes no words, no agent opened, and the second starts it

#### Scenario: Readiness fails again

- **WHEN** the engine scenario "retry: words beside a readiness that fails again are refused and kept" retries a change's construct with words while readiness fails, then with none once it passes
- **THEN** the first is refused with the failed step and says that the words are kept, and the second's agent gets them

## REMOVED Requirements

### Requirement: The caller's hold

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`).
**Migration**: Name the work that comes first in an answer, launch with the promotion policy `manual`, or stop the place.
