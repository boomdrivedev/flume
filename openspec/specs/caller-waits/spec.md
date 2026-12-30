# caller-waits Specification

## Purpose
What a place waits on its caller for, recorded in flume and never in a
caller's memory: the move a waiting place waits on and since when, and a
stalled place said once to each recipient (8, 47, 56, 130; record 0008; core.24).

## Requirements

### Requirement: A waiting place says which move and since when

For a place whose next move is its caller's, a base place's submission, a stage that its kind has wait for its caller, a stage ended short needing an answer, a stage whose context could not be read, a stage lost, a prompt never begun, a readiness that failed, a non-landing kind's last stage delivered, or a place past its kind's bound of goings-back, flume SHALL record the move and when it first read the place so, and status SHALL give both (38, 45, 56, 112, 130, 131).

#### Scenario: A lost stage waits on its caller

- **WHEN** a code stage is read lost
- **THEN** status gives the place waiting on a retry of code since that reading, and five minutes on it is stalled

#### Scenario: Ended short needing an answer

- **WHEN** a construct stops short needing an answer at a fake clock's 10:00
- **THEN** status gives the place waiting on a retry of construct since 10:00, with the agent's words

#### Scenario: A stage that its kind has wait

- **WHEN** the unit test `a_stage_that_its_kind_has_wait_is_a_question_to_the_caller` delivers the stage before one that its kind has wait
- **THEN** the later stage starts nothing, status gives the place waiting on a retry of it for `kind_waits` since that delivery, the place stalls after five minutes, and the retry starts the stage

### Requirement: A place whose answer is being taken waits on no caller

While a take on the answer to the stop-short a place waits on holds,
the place SHALL wait on no move of its caller's and SHALL never be
stalled: status SHALL give the take, who gives the answer, since when,
the command and host that took it and when it lapses, in place of the
move, and name it on a stall of that stop-short; the inbox SHALL give
the place to no one as waiting. The wait SHALL keep its since, so a
take let go leaves the place stalled at once past its bound (42, 56,
75, 130).

#### Scenario: A take past the stall's bound

- **WHEN** construct ended short needing an answer, and a take of `east/ops`'s whose command lives holds for six minutes of the fake clock
- **THEN** the settle records no stall, status gives the take with no wait on the caller and not stalled, and the line reads `answer being taken`

#### Scenario: A take on another host lapses

- **WHEN** a take on another host holds past the stall's bound, then lapses
- **THEN** no stall is recorded while it holds, and the settle that lets it go reads the place stalled at once

### Requirement: A place waiting for room is never stalled

A stage waiting for room SHALL wait on the host and not on its caller:
status SHALL give it with its priority and its place in the queue, and
such a place SHALL never be stalled (70, 130).

#### Scenario: A long queue

- **WHEN** a place's next stage waits for room for an hour
- **THEN** status gives it waiting for room, never waiting on its caller, and no stall is delivered

### Requirement: A place the merge queue holds nothing of is stalled as any that waits

The wait of a place whose submission the merge queue does not hold SHALL name the retry of the submission as the move and when flume first read it so. It SHALL be stalled after five minutes, or the launch's bound (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: The move in status and in the stall

- **WHEN** the unit test `a_submission_the_merge_queue_does_not_hold_is_the_callers_move` reads the wait of such a place written at a fake clock's 10:00, at 10:04 and at 10:05
- **THEN** each gives a retry of the submission since 10:00 with the words of what the records hold, and only the last is stalled

### Requirement: A place waiting on its caller is stalled

A place waiting on its caller for five minutes, or for the launch's bound where it sets one, SHALL be stalled, but for one whose agent its caller stopped: status SHALL say so, and the settle that reads it SHALL deliver to each recipient, to the role the stop-short it waits on named, of whichever stream, and to the answerer behind the place's own stream where it is none of them, once each, that it is stalled, which move is theirs, and that stop-short's words, key and addressee (43, 130, 193).

#### Scenario: Stalled after five minutes

- **WHEN** a construct ends short needing an answer and no retry comes for five minutes of the fake clock under a watch, in a stream no role stands behind, each recipient's inbox having read the stop-short
- **THEN** the watch's settle reads the place stalled, status says so, and each recipient gets one notice of the stall, whose inbox names the retry of construct as the move, and no second notice once its inbox read it

#### Scenario: The stall reaches the answerer

- **WHEN** the same place, launched from the pane `ops`, stalls in the stream `east`, behind which the scratch source `acme` declares `east/operator` with a run, and no run of it stands
- **THEN** the stall is delivered once to `ops` by notice and once to `east/operator` by the first prompt of its run, which the settle wakes, it stands pending for each until that one confirms it, and the run's `flume inbox` gives the stall with the stop-short's words and its key (193, S94)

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
