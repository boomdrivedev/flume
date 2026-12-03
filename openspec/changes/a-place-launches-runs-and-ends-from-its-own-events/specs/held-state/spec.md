## MODIFIED Requirements

### Requirement: A launch names the place's trace

A launch SHALL name, in the place's first document, its trace and its place's span, the ids from the host's source of secrets, and the place's span SHALL be marked sent once it went. The launch's time SHALL be its `PlaceLaunched`'s `at`, which each read of the place joins with its document. A document that names no trace SHALL read as no place (217; core.16, core.17).

#### Scenario: A launch names the trace

- **WHEN** a place is launched over the fakes
- **THEN** its document names a trace of 32 hex digits and a place's span of 16, its read gives the launch's time as its `PlaceLaunched` holds it, and every later write keeps them (217)

#### Scenario: A document written before

- **WHEN** a held state written before traces, with a stage running, is put in the fake store and the host is settled
- **THEN** status gives no place for it, and the settle writes nothing of it

## ADDED Requirements

### Requirement: The held document keeps no launch's or end's fact

A place's held document SHALL hold none of the place's name, branch, base, repository, the spelling of its kind's identity, its launch's time, why its work is over, and its landed commit. flume's store SHALL hold them, as the acts that make them commit them, and no fact SHALL live in both.

#### Scenario: A written document

- **WHEN** the test `a_written_document_holds_no_launch_or_end` writes a landed place's held state through the state directory's store profile
- **THEN** the file holds none of those facts, and holds the place's phase, stages, ends, submission and settings

#### Scenario: The store seam's scenarios

- **WHEN** the store seam's scenario of a write then a read runs over the fake store and over the state directory's profile
- **THEN** each reads back the document's form of the state it wrote

### Requirement: Each read joins the document with the store

Each read of a place SHALL join its document with the place's launch and end in flume's store, by its trace's id, and SHALL give the place whole. A document whose place the store holds no launch of, or whose phase is over while the store holds no end of the place, SHALL read as no place.

#### Scenario: A read joined

- **WHEN** the core's unit test `a_read_joins_the_document_with_the_store` reads, through the join, a landed place's document whose launch and end the fake drive store holds
- **THEN** the place reads with its name, branch, base, repository, kind identity, launch time, and its phase over and landed with its commit, as the store holds them

#### Scenario: A document the store does not hold

- **WHEN** the core's unit test `a_document_the_store_lacks_reads_as_no_place` reads, through the join, a document whose place the fake drive store holds no launch of, and an over document whose place it holds no end of
- **THEN** neither reads, alone or among every place
