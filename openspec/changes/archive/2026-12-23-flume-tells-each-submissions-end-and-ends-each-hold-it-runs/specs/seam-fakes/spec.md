# Spec Delta

## ADDED Requirements

### Requirement: The fake merge queue keeps each submission's priority and head

The fake merge queue SHALL log each submit and each take with the priority it was given, and its records SHALL give each entry's priority and head. A submit of a live entry's head at another priority SHALL make a new entry and withdraw that one, as sluice does (`a-submission-carries-its-places-priority`).

#### Scenario: Another priority at the same head

- **WHEN** the test `the_fake_merge_queue_keeps_each_priority` submits a branch at 5, again at 5, and again at 9
- **THEN** the second gives the entry back, the third makes a new one and withdraws the first, and the log holds each priority

### Requirement: The fake merge queue scripts how an entry ends

The fake merge queue SHALL let a test decide an entry by its id, take an entry off its records, decide the open entry between the read before a submit and the submit's answer, lose a submit's answer after it made the entry, and make its read by an id fail (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Each scripted

- **WHEN** the test `the_fake_merge_queue_scripts_how_an_entry_ends` scripts each in turn and reads the records
- **THEN** each read gives what was scripted, and the lost answer is a refusal whose entry the records hold

### Requirement: The fake merge queue scripts a request's state

The fake merge queue SHALL answer the read of a request as a test sets it, open, closed, gone, a draft or unreadable, and log each read (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: Each state

- **WHEN** the test `the_fake_merge_queue_scripts_a_requests_state` sets each state and reads the request
- **THEN** the open one is held, the closed, the gone and the draft are not held with words naming which, the last could not be read, and the log holds five reads
