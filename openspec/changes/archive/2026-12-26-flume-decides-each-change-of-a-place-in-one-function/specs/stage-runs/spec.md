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

### Requirement: A fix round and the retry of a delivered stage start the stage afresh

A fix round, by failed submission or by finding, and a retry of a stage that has delivered, SHALL start the stage afresh, counting only what is made after it (25, 112, 131, S52).

#### Scenario: A fix round counts only what is made after it

- **WHEN** a fix place whose code delivered on an earlier start's commit is submitted, the submission fails, and the fix round's code agent makes no commit and goes quiet
- **THEN** code is not delivered and the stop check names the commit it lacks, and once the agent stops short and the caller retries the submission, the same head is submitted again with no agent started (25, 49, 112, S52, S131)

#### Scenario: A retry of a stage that has delivered starts afresh

- **WHEN** a construct stage has delivered, and the caller retries construct and its fresh agent makes no commit and goes quiet
- **THEN** construct is not delivered, and the stop check names the change it lacks (25, 49)

### Requirement: A report is read under the place's own folder

A `report:{{state}}/<path>` deliverable SHALL be read at `<path>` under the place's own folder, outside the place's tree, and the prompt's `{{report}}` SHALL name that path (24, 128; `a-steps-report-is-written-where-no-gate-reads`, `a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).

#### Scenario: A report in the place's own folder

- **WHEN** a stage that delivers `report:{{state}}/notes.md` is launched, and its agent writes the file at the path its prompt's `{{report}}` names and goes quiet
- **THEN** that path lies under the place's own folder and outside the place, and the stage delivers with that report (24, 25, 128)

### Requirement: The words that a stage keeps

A held stage SHALL carry the words it was sent back with, and the question and the words of a retry whose start has not begun, each left out of the JSON where none (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: Round trips

- **WHEN** the unit test `a_stages_kept_words_round_trip` writes to JSON and reads back a stage with each, and one with neither
- **THEN** each equals the value written, and the second's JSON holds no key for them

## MODIFIED Requirements

### Requirement: A send-back's words stand until others replace them

The words a stage was sent back with SHALL stand through a start that never began, a wait for room, a stop-short, each repetition of the stage and its delivery. Only a later send-back SHALL replace them, one past the kind's bound too, and only a retry of an earlier stage SHALL clear them (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: Each repetition

- **WHEN** the engine scenario "repeating stages: each repetition of a stage sent back gets the words" has verify untick a task of each of two groups and find work
- **THEN** the prompt of each of code's two repetitions holds the findings

#### Scenario: Past the kind's bound

- **WHEN** the engine scenario "fix round: a retry past the bound gets the last failure's words" fails a place's submission once more than its kind allows, with other words, and its caller retries the fix stage
- **THEN** the fresh agent's prompt holds the last failure's words and none of the one before

### Requirement: A stage counts from the first of its starts since it last delivered

A stage SHALL have started, for its deliverable, at the first of its starts since it last delivered: any start of a stage that has not delivered since SHALL count what an earlier start of the stage made, so an agent that finds its work already committed ends it delivered with no commit of its own (25, 49, 146). Each delivery, an agent's and a command's alike, SHALL let go of the stage's count. A fix round or a retry that goes back to a stage before it SHALL leave its count as it stands (25, 49).

#### Scenario: An answered stop-short delivers what its start committed

- **WHEN** a fix place's code agent commits its fix, then stops short needing an answer, and the caller retries code with the answer
- **THEN** the fresh agent, making no commit, goes quiet and code delivers at the head the first start's commit reached, and the place is submitted (25, 49, S131)

#### Scenario: The start after a spent account counts the spent agent's commit

- **WHEN** a fix place's code agent commits, then stops at its account's usage limit, and the stage's next start, on another account, makes no commit and goes quiet
- **THEN** code delivers at the head the spent agent's commit reached (25, 146)

#### Scenario: A report written by an earlier start

- **WHEN** a stage that delivers a report has its agent write the report and then stop short needing an answer, and the retry's agent leaves the report as it stands and goes quiet
- **THEN** the stage delivers with that report (24, 25, 49)

#### Scenario: A going-back past a stage leaves its count

- **WHEN** a change place's code agent ticks every task and commits, then stops short needing an answer, and the caller retries construct, whose agent commits a change to the design, every task left ticked, and delivers
- **THEN** code's next agent, making no commit, goes quiet and code delivers, since code has not delivered since its first start (25, 49)

#### Scenario: A command's delivery lets go of its stage's count

- **WHEN** a command stage delivers, and a later start of the stage runs its command again
- **THEN** the later start counts only what is made after it, as after an agent's delivery

## REMOVED Requirements

### Requirement: Work sent back keeps the words it was sent back with

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "Work sent back keeps the words that sent it back".

### Requirement: A fix round and a delivered stage's retry start the stage afresh

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "A fix round and the retry of a delivered stage start the stage afresh".

### Requirement: A report is read in the place's own folder

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "A report is read under the place's own folder".

### Requirement: The held stage's words

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "The words that a stage keeps".
