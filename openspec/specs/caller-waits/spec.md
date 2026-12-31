# caller-waits Specification

## Purpose
What a place waits on its caller for, recorded in flume and never in a
caller's memory: the move a waiting place waits on and since when, and a
stalled place said once to each recipient (8, 47, 56, 130; record 0008; core.24).

## Requirements

### Requirement: A waiting place says which move and since when

For a place whose next move is its caller's, a base place's submission, a stage that its kind has wait for its caller, a stage ended short needing an answer, a stage lost, a prompt never begun, a readiness that failed, a non-landing kind's last stage delivered, or a place past its kind's bound of goings-back, flume SHALL record the move and when it first read the place so, and status SHALL give both (38, 45, 56, 112, 130, 131).

#### Scenario: A lost stage waits on its caller

- **WHEN** a code stage is read lost
- **THEN** status gives the place waiting on a retry of code since that reading, and five minutes on it is stalled

#### Scenario: Ended short needing an answer

- **WHEN** a construct stops short needing an answer at a fake clock's 10:00
- **THEN** status gives the place waiting on a retry of construct since 10:00, with the agent's words

#### Scenario: A stage that its kind has wait

- **WHEN** the unit test `a_stage_that_its_kind_has_wait_is_a_question_to_the_caller` delivers the stage before one that its kind has wait
- **THEN** the later stage starts nothing, status gives the place waiting on a retry of it for `kind_waits` since that delivery, the place stalls after five minutes, and the retry starts the stage

### Requirement: A wait says what cut its agent off

Where a stage was lost, or never began, because the computer stopped or its user signed out, status SHALL give what the place waits on `cut_off_by`, `computer_stopped` or `user_signed_out`, and its question SHALL say so in words. Both SHALL stay as the stage closed, whatever stops later. For every other reason, a restart of flume host alone among them, and for any other move, flume SHALL say nothing of it, and flume SHALL start no agent (`a-lost-stage-waits-for-its-caller`).

#### Scenario: A restart in the middle of an agent's work

- **WHEN** the engine scenario `cut off: a restart of the computer in the middle of an agent's work is said in status and in the question, and flume starts nothing` reboots the fake host while code's agent works, no agent living after it
- **THEN** status gives the place waiting on a retry of code, cut off by `computer_stopped`, its question says "The computer restarted while the agent was at work.", and no agent is opened

#### Scenario: A restart before the agent began

- **WHEN** the engine scenario `cut off: a restart of the computer before an agent began is said of its never-begun stage` reboots the fake host while code's start is starting
- **THEN** the place waits on a retry of code, never begun, cut off by `computer_stopped`

#### Scenario: A restart after the deliverable, or between two stages

- **WHEN** the engine scenarios `cut off: a stage whose agent had made its deliverable before the computer's restart closes delivered, and nothing is said of the restart` and `cut off: a restart of the computer between two stages starts the next one, and asks nothing` reboot the fake host once a stage's deliverable exists
- **THEN** the stage closes delivered, a next stage starts by itself, and the store holds no question of a wait

#### Scenario: A restart while a stage asks a person

- **WHEN** the engine scenario `cut off: a stage that asks a person keeps its question over a restart of the computer, which it says nothing of` reboots the fake host while the place waits on an answer
- **THEN** the place waits on the same answer since the same time in the same words, with no `cut_off_by`

#### Scenario: A restart of flume host alone

- **WHEN** the engine scenario `cut off: a restart of flume host alone cuts nothing off` starts flume host again while code's agent lives, and later finds the agent gone with no stop of the computer since its start
- **THEN** the place waits on nobody while the agent lives, and then on a retry with no `cut_off_by`

#### Scenario: An agent that died before the stop

- **WHEN** the engine scenario `cut off: an agent that died an hour before the computer's restart was not cut off by it` reboots the fake host an hour after code was lost
- **THEN** the place keeps its question, which says only that code was lost

### Requirement: A sign-out cuts off only what it is seen to end

flume SHALL say that a sign-out cut a start off only where the host gives when its user signed in, the start began before that time, its agent does not live, its exit was not recorded before that time, and this process never heard the agent live. A stop of the computer that also fits SHALL be said in its place.

#### Scenario: A sign-out

- **WHEN** the engine scenario `cut off: a sign-out is said as one, and still is after the computer's next restart` signs the fake host's user out and in while code's agent works, and later reboots it
- **THEN** the place waits on a retry of code, cut off by `user_signed_out`, its question says "You signed out while the agent was at work.", and it is the same question after the reboot

#### Scenario: An agent that outlived the sign-out

- **WHEN** the engine scenario `cut off: an agent that outlived its user's sign-out and died later is lost for no reason that flume says` kills code's agent ten minutes after flume heard it live past the sign-in
- **THEN** the place waits on a retry of code with no `cut_off_by`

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
