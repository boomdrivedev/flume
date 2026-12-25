# Spec Delta

## ADDED Requirements

### Requirement: Work sent back keeps the words it was sent back with

A stage that a failed or conflicting submission or found work sent back SHALL keep those words, held by the place from the write that sends it back. Each fresh agent of the stage, whoever starts it, SHALL get them first in its words, once (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`, `a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A conflict, and a start that never began

- **WHEN** the engine scenario "fix round: a conflict's words outlive a start that never began" puts a fix's submission in conflict, has the start of its fix round never begin, and its caller retries the stage with no words
- **THEN** the fresh agent's prompt holds the merge queue's words whole, the files contested and the base's revision tested against, once

#### Scenario: Found work, and a start that never began

- **WHEN** the engine scenario "fix round: a finding's words outlive a start that never began" has a change's verify find work, the start of code never begin, and its caller retry code with no words
- **THEN** the fresh agent's prompt holds the findings, once

#### Scenario: A hold, and the send-back made under it

- **WHEN** the engine scenario "fix round: a hold keeps the words of a send-back" holds a change's code while its submission is open, fails the submission, and retries code by its name
- **THEN** code stays on hold with no agent opened until the retry, and the fresh agent's prompt holds the merge queue's words

#### Scenario: flume's own fresh start

- **WHEN** the engine scenario "fix round: flume's own fresh start keeps the words of a send-back" has the fix round's agent stop at its account's usage limit, its conversation not carried
- **THEN** the next agent's prompt holds the merge queue's words once, then flume's words

### Requirement: A send-back's words stand until others replace them

The words a stage was sent back with SHALL stand through a start that never began, a wait for room, a hold, a stop-short, each repetition of the stage and its delivery. Only a later send-back SHALL replace them, one past the kind's bound too, and only a retry of an earlier stage SHALL clear them (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: Each repetition

- **WHEN** the engine scenario "repeating stages: each repetition of a stage sent back gets the words" has verify untick a task of each of two groups and find work
- **THEN** the prompt of each of code's two repetitions holds the findings

#### Scenario: Past the kind's bound

- **WHEN** the engine scenario "fix round: a retry past the bound gets the last failure's words" fails a place's submission once more than its kind allows, with other words, and its caller retries the fix stage
- **THEN** the fresh agent's prompt holds the last failure's words and none of the one before

### Requirement: A fresh agent reads the send-back, the question and the answer in order

A fresh agent's words SHALL be, in order, the words its stage was sent back with, flume's own where flume makes the start, the question that the stage's last agent stopped with, and the retry's words. An agent still open, and one resumed in its session, SHALL get the question with the answer alone (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A fresh agent takes the answer

- **WHEN** the engine scenario "fix round: a fresh agent after a stop-short gets the send-back, the question and the answer" has a fix round's agent stop short needing an answer, let go at its time, and its caller retry with an answer
- **THEN** the fresh agent's prompt holds the merge queue's words, then the question, then the answer, each once

#### Scenario: The agent kept open takes it

- **WHEN** the engine scenario "fix round: an agent kept open gets the answer alone" has the caller answer while that agent is kept open
- **THEN** the words typed into its session hold the question and the answer, and none of the merge queue's

### Requirement: The held stage's words

A held stage SHALL carry the words it was sent back with, and the question and the words of a retry whose start has not begun, each left out of the JSON where none. A document written before either SHALL read with none (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: Round trips, and an older document

- **WHEN** the unit test `a_stages_kept_words_round_trip` writes to JSON and reads back a stage with each, then reads one written before the fields
- **THEN** the first equals the value written, and the second reads with none

## MODIFIED Requirements

### Requirement: A fresh start carries what its stage was told

A fresh start the core makes on its own of a stage, after a spent
account its program carries no conversation from or after a start
begun without its settings, SHALL carry the words the stage was sent
back with, then flume's own words, then the other words its earlier
start was given and each answer that start took in its session, in
order (42, 146, 161).

#### Scenario: Spent after an answer

- **WHEN** a code agent answered "notes.md" in its session then stops at its account's usage limit, its program carrying no conversation
- **THEN** code's fresh start on the pool's next account carries flume's words, then the question and the answer (42, 146)

#### Scenario: Unsettled after a retry

- **WHEN** code's second start, its words a question and its answer, begins without the settings it recorded
- **THEN** the fresh start after it carries flume's words, then the question and the answer (42, 161)
