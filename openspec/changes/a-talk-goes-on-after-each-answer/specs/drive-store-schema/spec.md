# Spec Delta

## ADDED Requirements

### Requirement: PlaceLaunched names the elaboration of its place

`PlaceLaunched` of version 10 SHALL hold `elaboration`, the id of the elaboration that the place runs, or null.

#### Scenario: Written and folded

- **WHEN** the test `a_places_elaboration_folds` folds the launch of a place of `elb-1` and of a place of none
- **THEN** the first place's facts hold `elb-1`, and the second's none

### Requirement: Version 10 holds a request to close

`ElaborationCloseRequested` of version 10 SHALL hold the launch, whether the later stages run, the member who closed the elaboration or null, and the time. `FinishRequested` of version 10 SHALL hold `runs_later_stages` too, true for a finish that no close asked for. flume SHALL write no `ElaborationCloseRequested`.

#### Scenario: Folded

- **WHEN** the test `a_request_to_close_folds` folds two requests for one launch, and a finish of its place with `runs_later_stages` false
- **THEN** the facts hold the first request, and the place's finish says that no later stage runs

### Requirement: QuestionAskedBack ends a question with no answer

`QuestionAskedBack` of version 10 SHALL hold the place, its lease, the question's id, the person's words, what they had picked, who asked, the cause and the time. A fold SHALL end the question by it, with no answer.

#### Scenario: Folded

- **WHEN** the test `a_question_asked_back_ends_with_no_answer` folds a question and its `QuestionAskedBack`
- **THEN** the question is no longer open, holds no answer, and gives the words and what was picked
