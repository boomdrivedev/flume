# Spec Delta

## ADDED Requirements

### Requirement: A place's document is written in the place's turn

Only the queue of a place SHALL write the place's document, after the turn's events passed the writer's checks. No act SHALL read, decide and write it again on a moved version. The document SHALL name the turn that wrote it and keep the state of before, and a read SHALL give the state of before where the drive's store does not hold that turn (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: Two acts on one place at once
- **WHEN** a stop and a retry act on one place at once over one fake store
- **THEN** the held state ends as one after the other leaves it, and the place has at most one agent

#### Scenario: A write outside the queue
- **WHEN** `root:fence` runs on a tree where a file other than the queue's writes a place's document
- **THEN** it fails and names the file and the line

### Requirement: One table says where each fact of a place lives

Flume SHALL hold one table that names, for each fact of a place's state, its home: the document, an event of the drive's store, an event of the store of the host, a material, or a value worked out at the read. What the document leaves out and what a read fills in SHALL both come from this table.

#### Scenario: Every fact has a home
- **WHEN** the unit test `each_fact_of_a_place_has_one_home` compares the table with every field of a place's state
- **THEN** each field has one row, each row names a field, and there are 321 rows

#### Scenario: A fact that moved
- **WHEN** the unit test `the_document_holds_no_fact_that_moved` writes a place whose every field is set
- **THEN** the document holds each fact whose home is the document, and no other

### Requirement: The document keeps nothing of a place's life

A place's document SHALL NOT hold whether the place is being made, live, over, removed or tidied, what its setup gave, which act is open, or why a close failed. A read SHALL give each from flume's store.

#### Scenario: A place's life read back
- **WHEN** the unit test `a_places_life_reads_back_from_its_events` makes, ends, removes and tidies a place, and reads it after each step through a core built anew
- **THEN** each read gives the phase, its time and the setup's steps as the events hold them

## REMOVED Requirements

### Requirement: One document per place, written by compare-and-set

**Reason**: The queue of the place decides one message at a time, so no writer meets a moved version.
**Migration**: The requirement "A place's document is written in the place's turn" takes its place.
