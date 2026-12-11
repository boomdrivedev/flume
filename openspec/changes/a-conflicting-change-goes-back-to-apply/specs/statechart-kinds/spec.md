## MODIFIED Requirements

### Requirement: The submission's outcome is evidence

`place.submission` SHALL read the outcome of the place's newest
submission as flume confirmed it, and `place.submissions` how many times
flume submitted it. A tick that takes the run from a final state into a
stage on a failure SHALL count one going-back of the submission. A
failure no transition takes SHALL leave the place waiting on its caller,
whose retry submits again; a run over again SHALL wait on no earlier
failure (112, 130, 133, 176).

#### Scenario: A failure taken back to a stage

- **WHEN** a kind's final state `passed` has `{ when = { ev = "place.submission", is = "failed" }, to = "build" }` and the merge queue fails the submission
- **THEN** the next settle moves the region to `build`, the stage's sessions are prompted with the merge queue's words, and status gives the submission sent back once (112, 176)

#### Scenario: A failure nothing takes

- **WHEN** a kind's final states read no submission and the merge queue fails it
- **THEN** the place waits on its caller with the merge queue's words, and the caller's retry submits it again (112, 130)
