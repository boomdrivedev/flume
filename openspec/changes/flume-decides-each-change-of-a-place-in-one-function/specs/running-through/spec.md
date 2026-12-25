# Spec Delta

## MODIFIED Requirements

### Requirement: Delivery starts the next stage and the last submits

A stage's delivery SHALL start the place's next stage as the host's room
allows, and the last stage's delivery SHALL submit a place whose kind
lands, with no caller's word unless the kind has the stage wait for one (40, 47, 111, 131).

#### Scenario: A change runs through

- **WHEN** a change is launched over the fakes, and construct, code and verify each deliver and go quiet
- **THEN** each next stage starts in the settle its agent's going quiet runs, the place is submitted after verify, and no caller acts between (S35, S2)

### Requirement: change@6's conflicting submission goes back to apply

A change@6 place whose submission conflicts SHALL go back to apply with
the merge queue's words, the files contested and the base's revision it
tested against, and status SHALL give the submission sent back once more
at each going-back. Past three the place SHALL wait in one decision. A
run over again SHALL wait on no word of the earlier conflict
(`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: A conflicting submission goes back to apply

- **WHEN** the merge queue conflicts each of a change@6 place's first four submissions on one file
- **THEN** after each of the first three the region `main` enters apply again, its session prompted with the merge queue's words, the file and the base's revision, and status gives the submission sent back once more; after the fourth the region stands at the decision `waiting`, the submission sent back three times, and the caller's `retry` naming `main` enters apply again

#### Scenario: A run over again holds no earlier conflict

- **WHEN** a change@6 place gone back to apply on a conflict reaches `landing` again
- **THEN** the place's submission waits on no word of the conflict, and is submitted again with no caller's word
