# Spec Delta

## ADDED Requirements

### Requirement: A place waiting on its caller is stalled

A place waiting on its caller for five minutes, or
for the launch's bound where it sets one, SHALL be stalled: status SHALL
say so, and the settle that reads it SHALL deliver to each recipient, to
the role the stop-short it waits on named, of whichever stream, and to
the answerer behind the place's own stream where it is none of them,
once each, that it is stalled,
which move is theirs, and the words, key and addressee of the
stop-short it waits on (43, 130, 193).

#### Scenario: Stalled after five minutes

- **WHEN** a construct ends short needing an answer and no retry comes for five minutes of the fake clock under a watch, in a stream no role stands behind, each recipient's inbox having read the stop-short
- **THEN** the watch's settle reads the place stalled, status says so, and each recipient gets one notice of the stall, whose inbox names the retry of construct as the move, and no second notice once its inbox read it

#### Scenario: The stall reaches the answerer

- **WHEN** the same place, launched from the pane `ops`, stalls in the stream `east`, behind which the scratch source `acme` declares `east/operator` with a run, and no run of it stands
- **THEN** the stall is delivered once to `ops` and stands pending for `east/operator`, whose run the settle wakes, and the run's `flume inbox` gives the stall with the stop-short's words and its key (193, S94)

#### Scenario: The role a question named

- **WHEN** a construct of a place in `east` whose recipient is `east/planner` stopped short naming `ops`, and no one answers it for five minutes
- **THEN** the stall is delivered to `east/planner`, to `east/ops` and to `east/operator`, the answerer, once each

#### Scenario: Another stream's role named

- **WHEN** the same construct stopped short naming `west/design` instead, and `west/operator` stands behind `west`
- **THEN** the stall is delivered to `east/planner`, to `west/design` and to `east/operator`, the answerer behind the place's own stream, once each, and not to `west/operator` (S98)

#### Scenario: The answerer is the recipient

- **WHEN** a place whose one recipient is its stream's answerer stalls
- **THEN** the stall is delivered to the answerer once

#### Scenario: The launch's bound

- **WHEN** a launch sets a bound of thirty minutes and its place waits on its caller
- **THEN** it is not stalled at five minutes, and is at thirty

## MODIFIED Requirements

### Requirement: A waiting place says which move and since when

For a place whose next move is its caller's, a base place's
submission, a stage that its kind has wait for its caller, a stage ended short needing an answer, a stage lost, a prompt
never begun, a readiness that failed, a non-landing kind's last stage
delivered, or a place past its kind's
bound of goings-back, flume SHALL record the move and when it first read
the place so, and status SHALL give both (38, 45, 56, 112, 130, 131).

#### Scenario: A lost stage waits on its caller

- **WHEN** a code stage is read lost
- **THEN** status gives the place waiting on a retry of code since that reading, and five minutes on it is stalled

#### Scenario: Ended short needing an answer

- **WHEN** a construct stops short needing an answer at a fake clock's 10:00
- **THEN** status gives the place waiting on a retry of construct since 10:00, with the agent's words

#### Scenario: A stage that its kind has wait

- **WHEN** the unit test `a_stage_that_its_kind_has_wait_is_a_question_to_the_caller` delivers the stage before one that its kind has wait
- **THEN** the later stage starts nothing, status gives the place waiting on a retry of it for `kind_waits` since that delivery, the place stalls after five minutes, and the retry starts the stage

### Requirement: A stall recorded before reaches the answerer

A stall an earlier flume recorded, which names no answerer, SHALL be
read at the first settle after the build as the answerer's too, where
the place still waits on its caller, and
delivered once (130, 193).

#### Scenario: A stall from the earlier release

- **WHEN** a place's held state, written by an earlier flume, holds a stall delivered to nobody, and a source now declares `east/operator` standing behind the place's stream
- **THEN** the next settle delivers the stall to `east/operator` once, and later settles deliver it again to no one

### Requirement: A place the merge queue holds nothing of is stalled as any that waits

The wait of a place whose submission the merge queue does not hold SHALL name the retry of the submission as the move and when flume first read it so. It SHALL be stalled after five minutes, or the launch's bound (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: The move in status and in the stall

- **WHEN** the unit test `a_submission_the_merge_queue_does_not_hold_is_the_callers_move` reads the wait of such a place written at a fake clock's 10:00, at 10:04 and at 10:05
- **THEN** each gives a retry of the submission since 10:00 with the words of what the records hold, and only the last is stalled

## REMOVED Requirements

### Requirement: A hold after the launch carries its caller's words

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`).
**Migration**: Answer the question with the work that comes first, or stop the place.

### Requirement: A launch's hold carries its words

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`).
**Migration**: Name what the work comes after in the plan, or launch it later.

### Requirement: flume watches no event for a hold

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`).
**Migration**: None: a wait on work ends by itself.

### Requirement: A hold on the waiting move

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`). A move that waits stays open until it is made.
**Migration**: Make the move, or take the answer by `flume inbox`, which holds the stall while it lasts.

### Requirement: A hold on the waiting move lapses at its bound

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`). A move that waits stays open until it is made.
**Migration**: Make the move, or take the answer by `flume inbox`, which holds the stall while it lasts.

### Requirement: A place waiting under no hold's words is stalled

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "A place waiting on its caller is stalled".
