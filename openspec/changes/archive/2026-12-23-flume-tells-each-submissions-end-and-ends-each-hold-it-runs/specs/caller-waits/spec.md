# Spec Delta

## ADDED Requirements

### Requirement: A place the merge queue holds nothing of is stalled as any that waits

The wait of a place whose submission the merge queue does not hold SHALL name the retry of the submission as the move and when flume first read it so. Under no hold's words it SHALL be stalled after five minutes, or the launch's bound (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: The move in status and in the stall

- **WHEN** the unit test `a_submission_the_merge_queue_does_not_hold_is_the_callers_move` reads the wait of such a place written at a fake clock's 10:00, at 10:04 and at 10:05
- **THEN** each gives a retry of the submission since 10:00 with the words of what the records hold, and only the last is stalled
