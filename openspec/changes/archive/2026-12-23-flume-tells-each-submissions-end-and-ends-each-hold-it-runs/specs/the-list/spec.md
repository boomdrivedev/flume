# Spec Delta

## ADDED Requirements

### Requirement: The list says held for each place that waits on a hold

The list SHALL give the state `held` and `waits on its caller` for each place that waits on a hold, on a stage, a stage's path, a run or the submission, of a simple kind or a statechart kind (`a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it`).

#### Scenario: The next entry of a stage put on hold again

- **WHEN** the engine scenario "statechart: a stage's next entry on hold reads held in status and in the list" runs a stage's first entry by a retry of its run, puts the stage's path on hold again and lets the kind enter the stage a second time
- **THEN** status gives the place waiting on a retry with the hold's words, and its line in the list says `held · waits on its caller`

#### Scenario: A statechart place's submission on hold

- **WHEN** the unit test `a_statechart_places_submission_on_hold_reads_held` reads a statechart place whose run ended, its submission due and on hold
- **THEN** its wait is the hold's, with the hold's words, and its line says `held`
