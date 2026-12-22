# Spec Delta

## ADDED Requirements

### Requirement: The fake merge queue goes silent

A test SHALL set the fake merge queue silent with words, and answering again. While it is silent, each read of a repository for status SHALL give the last read that the fake gave of that repository whole, with the time it gave it at and the words, or could not read with the words where it gave none. It SHALL log each read with the bound it was given. The fake fetcher SHALL log the bound of each read of copies for status.

#### Scenario: Silent, then answering

- **WHEN** the test `the_fake_merge_queue_goes_silent` reads a repository, sets the fake silent, changes its copies, reads that repository and another, and sets the fake answering again
- **THEN** the silent read gives the first read's copies with its time and the words, the other repository's is could not read with the words, and the last read gives the changed copies with no last read's time

### Requirement: The fake merge queue's held call can be halted

A gate that a test holds the fake merge queue's submit, take, confirm or read of a repository for status at SHALL be able to halt the calls that wait at it and each that reaches it after, which end as the seam's halted call does. A test SHALL choose whether the fake makes the halted submit's or take's entry all the same.

#### Scenario: Halted, its entry made or not

- **WHEN** the test `a_gate_halts_the_calls_held_at_it` halts a submit held at the fake's gate once with its entry to be made and once without, and a take, a confirm and a read for status that reach a halted gate
- **THEN** each call ends halted, and the fake holds one submission, the first submit's

### Requirement: The fake merge queue gives an open entry back

A test SHALL set the fake merge queue to answer a submit of a branch whose newest entry is open and at the same head with that entry, making none.

#### Scenario: Given back

- **WHEN** the test `the_fake_merge_queue_gives_an_open_entry_back` sets it so and submits a branch twice at one head and once at another
- **THEN** the first two submits answer one entry, and the third a new one
