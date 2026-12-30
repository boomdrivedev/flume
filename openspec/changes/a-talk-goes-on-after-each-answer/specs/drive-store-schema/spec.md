# Spec Delta

## ADDED Requirements

### Requirement: PlaceLaunched names the elaboration of its place

`PlaceLaunched` of version 10 SHALL hold `elaboration`, the id of the elaboration that the place runs, or null.

#### Scenario: Written and folded

- **WHEN** the test `a_places_elaboration_folds` folds the launch of a place of `elb-1` and of a place of none
- **THEN** the first place's facts hold `elb-1`, and the second's none

### Requirement: QuestionAskedBack ends a question with no answer

`QuestionAskedBack` of version 10 SHALL hold the place, its lease, the question's id, the person's words, what they had picked, who asked, the cause and the time. A fold SHALL end the question by it, with no answer.

#### Scenario: Folded

- **WHEN** the test `a_question_asked_back_ends_with_no_answer` folds a question and its `QuestionAskedBack`
- **THEN** the question is no longer open, holds no answer, and gives the words and what was picked
