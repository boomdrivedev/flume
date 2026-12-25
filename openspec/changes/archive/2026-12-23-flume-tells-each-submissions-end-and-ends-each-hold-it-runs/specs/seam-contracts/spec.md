# Spec Delta

## ADDED Requirements

### Requirement: The merge queue's submit and take are given a priority

The merge queue seam's submit and take SHALL each be given a priority, a whole number, and a submission SHALL carry the head and the priority that the merge queue's record gives, each none where it gives none (`a-submission-carries-its-places-priority`).

#### Scenario: The record gives back what was sent

- **WHEN** the merge queue seam's scenario "submit carries its priority, and the record gives it with the head" submits a branch at priority 7 and reads it by its branch and by its id
- **THEN** each read gives the entry with priority 7 and the head submitted

### Requirement: The merge queue's read of a request

The merge queue seam SHALL give the read of a request the place's submit opened: held, not held with words saying why, or that it could not be read. A profile that opens no requests SHALL keep the seam's default, which says that it could not (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: A profile that keeps the seam's default

- **WHEN** the unit test `a_merge_queue_that_keeps_the_seams_default_reads_no_request` asks the read of a merge queue that implements none
- **THEN** it answers could not read, naming the request and that its profile reads none

### Requirement: The submitter tells a refusal from no answer

The submitter seam SHALL answer an act that was not made as refused, with the words, and an act with no answer as unanswered, with the words, so that no caller takes one for the other (`a-worktree-names-its-one-submitter`).

#### Scenario: Scripted by the fake

- **WHEN** the test `the_fake_submitter_scripts_a_refusal_and_no_answer` scripts each and asks a submit
- **THEN** the first is answered refused and the second unanswered, each with its words

### Requirement: The types of an earlier submission

A place's held submission SHALL carry the earlier submissions whose ends are not known, each with its number, its id and whether flume's own submit replaced it, and a submission's end SHALL carry whether it is an earlier one's. A document written before either SHALL read with none (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Round trips, and an older document

- **WHEN** the unit test `an_earlier_submission_round_trips` writes to JSON and reads back a held state with two earlier submissions and an earlier submission's end, then reads a held state and an end written before the fields
- **THEN** each equals the value written, and the older ones read with no earlier submission
