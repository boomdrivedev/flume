# Spec Delta

## ADDED Requirements

### Requirement: The document is written after the stores

The queue SHALL write a place's document once the stores took the turn's events, before the turn's asker is answered and before its acts start. A turn that a store refused SHALL write no document.

#### Scenario: The order of a drop's writes
- **WHEN** the unit test `the_document_is_written_after_both_stores` drops a place over fakes that log each write
- **THEN** the log holds the drive's commit, the document's write and the agent's close in that order

### Requirement: One table says where each fact of a place lives

Flume SHALL hold one table that names, for each fact of a place's state, its home: the document, an event of the drive's store, an event of the store of the host, a material, or a value worked out at the read. What the document leaves out and what a read fills in SHALL both come from this table.

#### Scenario: Every fact has a home
- **WHEN** the unit test `each_fact_of_a_place_has_one_home` compares the table with every field of a place's state
- **THEN** each field has one row, each row names a field, and there are 317 rows for the facts of before and one for each fact of a wait on work and of who stopped a stage

#### Scenario: A fact that moved
- **WHEN** the unit test `the_document_holds_no_fact_that_moved` writes a place whose every field is set
- **THEN** the document holds each fact whose home is the document, and of the others only the names by which a read finds the store's rows: the place's id, a run's number, and the stage and the number of an end of a run

### Requirement: The document keeps nothing of a place's life

A place's document SHALL NOT hold whether the place is being made, live, over, removed or tidied, which act of the one function is open, or the place's closing words. A read SHALL give each from flume's store.

#### Scenario: A place's life read back
- **WHEN** the unit test `a_places_life_reads_back_from_its_events` makes, ends, removes and tidies a place, and reads it after each step through a core built anew
- **THEN** each read gives the phase, its time and the closing words as the events hold them

## MODIFIED Requirements

### Requirement: One document per place, written by compare-and-set

Only the queue of a place SHALL write its document, and each turn SHALL raise the document's version. An act that the one function does not decide SHALL read the held state with its version and send its next state at that version. A write refused because the version moved SHALL be read again and decided again, so two acts on one place leave it as one or the other would have (75, 103).

#### Scenario: Two acts on one place at once

- **WHEN** a stop and a retry act on one place at once over one fake store
- **THEN** the held state ends as one of them alone would leave it, and the place has at most one agent (75, 30)

#### Scenario: A write outside the queue

- **WHEN** `root:fence` runs on a tree where a file other than the queue's writes a place's document
- **THEN** it fails and names the file and the line
