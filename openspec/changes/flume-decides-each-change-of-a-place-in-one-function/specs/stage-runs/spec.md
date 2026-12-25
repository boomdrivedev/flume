# Spec Delta

## ADDED Requirements

### Requirement: Work sent back keeps the words that sent it back

A stage that a failed or conflicting submission or found work sent back SHALL keep those words, held by the place from the write that sends it back. Each fresh agent of the stage, whoever starts it, SHALL get them first in its words, once (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`, `a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A conflict, and a start that never began

- **WHEN** the engine scenario "fix round: a conflict's words outlive a start that never began" puts a fix's submission in conflict, has the start of its fix round never begin, and its caller retries the stage with no words
- **THEN** the fresh agent's prompt holds the merge queue's words whole, the files contested and the base's revision tested against, once

#### Scenario: Found work, and a start that never began

- **WHEN** the engine scenario "fix round: a finding's words outlive a start that never began" has a change's verify find work, the start of code never begin, and its caller retry code with no words
- **THEN** the fresh agent's prompt holds the findings, once

#### Scenario: flume's own fresh start

- **WHEN** the engine scenario "fix round: flume's own fresh start keeps the words of a send-back" has the fix round's agent stop at its account's usage limit, its conversation not carried
- **THEN** the next agent's prompt holds the merge queue's words once, then flume's words

## MODIFIED Requirements

### Requirement: A send-back's words stand until others replace them

The words a stage was sent back with SHALL stand through a start that never began, a wait for room, a stop-short, each repetition of the stage and its delivery. Only a later send-back SHALL replace them, one past the kind's bound too, and only a retry of an earlier stage SHALL clear them (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: Each repetition

- **WHEN** the engine scenario "repeating stages: each repetition of a stage sent back gets the words" has verify untick a task of each of two groups and find work
- **THEN** the prompt of each of code's two repetitions holds the findings

#### Scenario: Past the kind's bound

- **WHEN** the engine scenario "fix round: a retry past the bound gets the last failure's words" fails a place's submission once more than its kind allows, with other words, and its caller retries the fix stage
- **THEN** the fresh agent's prompt holds the last failure's words and none of the one before

## REMOVED Requirements

### Requirement: Work sent back keeps the words it was sent back with

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "Work sent back keeps the words that sent it back".
