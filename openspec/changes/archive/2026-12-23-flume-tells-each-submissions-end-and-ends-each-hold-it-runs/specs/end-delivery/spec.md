# Spec Delta

## ADDED Requirements

### Requirement: An earlier submission's end is an end of its own

An end of an earlier submission SHALL be recorded and delivered to the place's recipients as any submission's, keyed by its own number, marked as an earlier one's, its notice saying that a later submission was made. An end already recorded SHALL not be recorded again (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: The notice of an earlier submission's failure

- **WHEN** the unit test `an_earlier_submissions_end_says_a_later_one_was_made` gives the notice of submission 2's failure while submission 3 is open
- **THEN** its words say that the earlier submission 2 failed and that submission 3 was made since, with the key `submission/2/failed`

#### Scenario: Recorded once

- **WHEN** the unit test `an_earlier_submissions_end_is_recorded_once` records a place's update that holds submission 1's withdrawal, then another that holds it still
- **THEN** the place's ends hold it once

#### Scenario: A wait on the submission waits on the last one

- **WHEN** the unit test `a_wait_on_the_submission_passes_an_earlier_ones_end` asks what answers a wait on the submission of a place with submission 1 failed and submission 2 open
- **THEN** nothing answers it yet
