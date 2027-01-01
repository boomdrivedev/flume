# Spec Delta

## ADDED Requirements

### Requirement: PlaceLaunched names the elaboration of its place

`PlaceLaunched` of version 10 SHALL hold `elaboration`, the id of the elaboration that the place runs, or null.

#### Scenario: Written and folded

- **WHEN** the test `a_places_elaboration_folds` folds the launch of a place of `elb-1` and of a place of none
- **THEN** the first place's facts hold `elb-1`, and the second's none

### Requirement: Version 10 holds a request to close

`ElaborationCloseRequested` of version 10 SHALL hold the launch, whether the later stages run, the newest entry of Boom's log at the close, the member who closed the elaboration or null, and the time. `FinishRequested` of version 10 SHALL hold `close`: whether the later stages run and that entry, or null for a finish that is no close. flume SHALL write no `ElaborationCloseRequested`.

#### Scenario: Folded

- **WHEN** the test `a_request_to_close_folds` folds two requests for one launch, and a finish of its place whose close has `runs_later_stages` false and the entry 10612
- **THEN** the facts hold the first request, and the place reads closed at 10612 with no later stage to run

### Requirement: QuestionAskedBack ends a question with no answer

`QuestionAskedBack` of version 10 SHALL hold the place, its lease, the question's id, the person's words, what they had picked, who asked, the cause and the time. A fold SHALL end the question by it, with no answer.

#### Scenario: Folded

- **WHEN** the test `a_question_asked_back_ends_with_no_answer` folds a question and its `QuestionAskedBack`
- **THEN** the question is no longer open, holds no answer, and gives the words and what was picked

### Requirement: Version 10 holds a member's move and message

The fold SHALL read a `v10.MoveMade` as a move of its place, beside those of version 1, with its answers, what was picked and the new words. It SHALL read each `MemberMessageSent` with the first `MemberMessageAnswered` of its id.

#### Scenario: A move of version 10

- **WHEN** the test `a_move_of_version_10_folds_beside_version_1s` folds a `v1.MoveMade`, a `v10.MoveMade` that asks back and the answer of each
- **THEN** the place holds both moves in the order of their ids, each with its answer, and the second with what was picked

#### Scenario: A message and its answers

- **WHEN** the test `a_members_message_keeps_its_first_answer` folds two messages and two answers of the first
- **THEN** the first holds its first answer, and the second none
