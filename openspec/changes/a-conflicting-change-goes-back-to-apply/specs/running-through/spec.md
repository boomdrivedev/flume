## ADDED Requirements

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

- **WHEN** a change@6 place gone back to apply on a conflict reaches `landing` again while its submission is on hold
- **THEN** the place's submission waits on no word of the conflict, and the caller's retry naming the submission submits it again
