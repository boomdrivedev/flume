# Spec Delta

## ADDED Requirements

### Requirement: A retry of the submission answers as the submit went

A retry naming the submission SHALL answer done only where the merge queue took the place's head, gave its entry back, or holds it landed. Where the merge queue refused it, or flume could not make it, the retry SHALL be refused with the words. Where no answer came, it SHALL be refused saying that it is not known yet whether the submit was made (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: The merge queue refuses

- **WHEN** the engine scenario "caller: a retry of a submission the merge queue refuses is refused with its words" has the fake merge queue refuse a retried submit with `the queue is closed`
- **THEN** the retry's answer is refused with those words, and the place waits on its caller with them

#### Scenario: A refused retry's exit

- **WHEN** the test `a_refused_retry_of_a_submission_exits_as_a_refusal` runs `flume retry <place> --submission` over a merge queue that refuses the submit
- **THEN** the command exits with a refusal's code and prints the merge queue's words

#### Scenario: No answer from flume host

- **WHEN** the engine scenario "caller: a retry with no answer says it is not known yet" has the fake submitter give no answer to a retry
- **THEN** the retry is refused with words that say it is not known yet whether the submit was made and name `flume status`, and none that say it was not made

#### Scenario: Taken

- **WHEN** the engine scenario "caller: a retry the merge queue takes answers done" retries a refused submission that the fake merge queue now takes, then one it decides at once
- **THEN** each retry answers done

### Requirement: A retry's words are kept until an agent has read them

Where a retry's start never began, or waited for room, on a hold or on readiness, the stage SHALL keep the retry's words and the question before them. A later retry with words SHALL replace the words and keep the question. One with none SHALL give both (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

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

- **WHEN** the engine scenario "retry: words for the submission are refused" retries a fix's submission on hold with words, then a base place's
- **THEN** each is refused saying that a submission runs no agent, the hold stands, and the fake merge queue logs no submit

#### Scenario: A prompt that asks for no words

- **WHEN** the engine scenario "retry: words for a stage whose prompt asks for none are refused" retries a lost stage of such a kind with words, then with none
- **THEN** the first is refused naming the stage and that its prompt takes no words, no agent opened, and the second starts it

#### Scenario: Readiness fails again

- **WHEN** the engine scenario "retry: words beside a readiness that fails again are refused and kept" retries a change's construct with words while readiness fails, then with none once it passes
- **THEN** the first is refused with the failed step and says that the words are kept, and the second's agent gets them

## MODIFIED Requirements

### Requirement: Retry

A retry SHALL end each agent that runs in the place, then start the
stage it names, the current one where it names none, with a fresh
agent, its words the ones the stage was sent back with, then the
question of the stop-short the stage ended with, then the retry's, the
stages after it then running again in order, the host's room allowing,
but where it answers an agent kept open. A retry naming the submission
SHALL submit the place's head again and start no agent (42, 49, 50, 70,
198).

#### Scenario: A retry with words

- **WHEN** a construct ended short needing an answer, its agent let go and ended, and its caller retries it with the answer as its words
- **THEN** construct's second start is a fresh agent whose prompt carries the question, then the answer (S4, 42, 49)

#### Scenario: A retry with no words while the agent is kept open

- **WHEN** a construct ended short needing an answer, its agent kept open and quiet, and its caller retries it with no words
- **THEN** the asking agent is ended, and a fresh agent starts whose prompt carries the question alone (49, 50)

#### Scenario: A retry of the first stage after readiness failed

- **WHEN** a change's readiness failed and its caller retries construct
- **THEN** readiness runs again as its launch read it, and construct starts once it passes (12)

### Requirement: A retry replaces the place's run

A retry of a stage that waits for room SHALL end that wait in a write of its own, before its fresh run starts or waits again. Of the words that retries gave the stage, that fresh run SHALL carry the last alone. In a place of a simple kind it SHALL end the place's one wait, whatever stage waits. A retry SHALL never open its fresh agent beside a live agent of the place (30, 49, 50, 70).

#### Scenario: A retry of a stage that waits for room

- **WHEN** a code stage waits for room on a full host, and its caller retries it with words, then again with other words
- **THEN** each retry ends the wait and the stage waits anew since the retry, with that retry's words alone, and once room frees one agent opens, given the last retry's words and not the first's (30, 49, 70)

#### Scenario: A retry of a stage whose agent is live

- **WHEN** a stage's agent stopped short needing an answer and is kept open and quiet, and its caller retries the stage with no words
- **THEN** the fake terminal's log holds the close of that agent before the open of the fresh one, and two agents are opened in all (30, 49, 50)
