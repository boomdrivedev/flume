# Spec Delta

## ADDED Requirements

### Requirement: Each command is asked whole of flume host

Each command of flume SHALL send flume host its words, folder, environment and the files that it names, with an id that it makes, and SHALL print the output and take the exit that flume host answers. It SHALL act on nothing itself. Where no flume host answers, it SHALL be refused, naming the socket. `flume host`, the hooks, and `relay` and `open`, which are the person's screen and keys and write no event, alone SHALL run in their own process (`each-command-of-flume-asks-flume-host`).

#### Scenario: A command

- **WHEN** the test `a_commands_output_and_exit_are_those_of_its_code` runs commands through flume host
- **THEN** each prints and exits as its code does

#### Scenario: No flume host

- **WHEN** the test `a_command_with_no_flume_host_is_refused_and_writes_nothing` runs a command with no socket served
- **THEN** it is refused naming the socket, and nothing is written

#### Scenario: Words that do not parse

- **WHEN** the test `words_that_do_not_parse_ask_nothing` gives a command words that it does not take
- **THEN** it is refused in its own process, and flume host is asked nothing

#### Scenario: The caller's variables

- **WHEN** the test `a_commands_variables_are_its_callers` runs a command under variables that flume host lacks
- **THEN** the command reads its caller's variables

### Requirement: One command runs once for its id

flume host SHALL run a command once for its id. A second ask with that id SHALL get the answer of the first, waiting for it where it still runs. flume host SHALL keep its newest 256 answers in memory (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: A command asked twice

- **WHEN** the test `a_command_asked_twice_with_one_id_is_done_once` sends one command two times
- **THEN** it runs once, and both answers are the same

### Requirement: A command that waits says so

While a command runs, flume host SHALL send its client a line every ten seconds, and the command SHALL show it on its error stream, `flume wait` the first alone. A client that goes away SHALL end a `flume wait` alone: every other command SHALL run to its end. A client that gets no answer SHALL say that it is not known yet whether the command was done, never that it was not.

#### Scenario: A long submit

- **WHEN** the test `a_long_submit_sends_its_client_a_line_every_ten_seconds` asks a submit that the merge queue holds up
- **THEN** the client gets a line every ten seconds and then the answer

#### Scenario: The line beside the answer

- **WHEN** the test `a_command_that_waits_says_so_beside_its_answer` runs commands that flume host sends the line for
- **THEN** each shows the line on its error stream, `flume wait` once, and its output is its answer alone

#### Scenario: A client that goes away

- **WHEN** the test `a_retry_whose_client_left_runs_to_its_end` kills a retry's client while the merge queue holds the submit
- **THEN** the submit is made once, and recorded

#### Scenario: No answer

- **WHEN** the test `a_client_with_no_answer_says_it_is_not_known_yet` ends the connection before the answer
- **THEN** the command says that it is not known yet, and exits non-zero

### Requirement: A request is recorded before its act

A caller's retry, stop, drop and done SHALL be events of the place, with who asked and when, committed before the act that they ask for begins (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A drop

- **WHEN** the engine scenario "drive store: a drop commits PlaceEnded dropped before its agent is closed, and a drop repeated holds one PlaceEnded" drops a place two times
- **THEN** the store holds the drop before the close of the agent, and holds it once, its words `its caller dropped it`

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
