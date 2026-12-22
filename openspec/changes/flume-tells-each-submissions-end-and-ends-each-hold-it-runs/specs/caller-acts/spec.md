# Spec Delta

## ADDED Requirements

### Requirement: A retry of the submission answers as the submit went

A retry naming the submission SHALL answer done only where the merge queue took the place's head, gave its entry back, or holds it landed. Where the merge queue refused it, or flume could not make it, the retry SHALL be refused with the words. Where no answer came, it SHALL be refused saying that it is not known yet whether the submit was made (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: The merge queue refuses

- **WHEN** the engine scenario "caller: a retry of a submission the merge queue refuses is refused with its words" has the fake merge queue refuse a retried submit with `the queue is closed`
- **THEN** the retry's answer is refused with those words, and the place waits on its caller with them

#### Scenario: A refused retry's exit

- **WHEN** the test `a_refused_retry_of_a_submission_exits_as_a_refusal` runs `flume retry <place> --submission` over a merge queue that refuses the submit
- **THEN** the command exits with a refusal's code and prints the merge queue's words

#### Scenario: No answer from flume host

- **WHEN** the engine scenario "caller: a retry with no answer says it is not known yet" has the fake submitter give no answer to a retry
- **THEN** the retry is refused with words that say it is not known yet whether the submit was made and name `flume status`, and none that say it was not made

#### Scenario: Taken

- **WHEN** the engine scenario "caller: a retry the merge queue takes answers done" retries a refused submission that the fake merge queue now takes, then one it decides at once
- **THEN** each retry answers done
