## MODIFIED Requirements

### Requirement: A launch names the place's trace

A launch SHALL name, in the place's first document, its trace and its place's span, the ids from the host's source of secrets, and the place's span SHALL be marked sent once it went. The launch's time SHALL be its `PlaceLaunched`'s `launched_at`, which each read of the place joins with its document. A document that names no trace SHALL read as no place (217; core.16, core.17).

#### Scenario: A launch names the trace

- **WHEN** a place is launched over the fakes
- **THEN** its document names a trace of 32 hex digits and a place's span of 16, its read gives the launch's time as its `PlaceLaunched` holds it, and every later write keeps them (217)

#### Scenario: A document written before

- **WHEN** a held state written before traces, with a stage running, is put in the fake store and the host is settled
- **THEN** status gives no place for it, and the settle writes nothing of it

## ADDED Requirements

### Requirement: The held document keeps no run's count or end

A place's held document SHALL hold no stage's count of starts, and no outcome or time of an end of a run whose outcome is `delivered`, `ended-short`, `finished`, `lost` or `never-begun`. flume's store SHALL hold them, as the acts that make them commit them. A stuck end, and the ends of a submission, a stall, a drop and a done, SHALL stay whole in the document.

#### Scenario: A written document with runs

- **WHEN** the test `a_written_document_holds_no_run_or_its_end` writes, through the state directory's store profile, a place's held state whose code stage delivered at its second run, and whose verify stage is stuck
- **THEN** the file holds no count of the code stage's starts and no outcome or time of its end, and holds the stuck end whole

### Requirement: A read document gives no fact of the store's before its join

A place's document, as the store seam reads it, SHALL be a type of its own and no held state. It SHALL hold no count of a stage's starts, no outcome or time of a run's end, and none of the launch's facts or the place's end: each absent, and none a blank. It SHALL give each end of a run by its stage and start alone. A held state SHALL be read from it only by its join, which fills each fact from flume's store.

#### Scenario: A document read alone

- **WHEN** the test `the_documents_form_holds_no_run_or_its_end` reads the document of a held state whose code stage stopped short and then delivered, and whose verify stage is stuck
- **THEN** the document gives the code stage's two ends of runs by their stage and start alone, and its join with the facts it lacks gives the state whole

### Requirement: Each read joins a stage's runs from the store

Each read of a place SHALL give each stage's count of starts as the number of its runs in flume's store, and SHALL fill each run's end in the document with its outcome and time from the store, pairing the document's ends of a stage and run with the store's ends of that run, in order. A document that holds an end of a run that the store holds no end for SHALL read as no place.

#### Scenario: A read joins a stage's runs

- **WHEN** the core's unit test `a_read_joins_a_stages_runs_from_the_store` reads, through the join, a document whose code stage stopped short twice in its first run and delivered in its second, its runs and their ends in the fake drive store
- **THEN** the code stage reads with two starts, and its three ends read with their outcomes and times as the store holds them, in order

#### Scenario: An end the store lacks

- **WHEN** the core's unit test `a_document_with_an_end_the_store_lacks_reads_as_no_place` reads, through the join, a document whose code stage's end the fake drive store holds no end of
- **THEN** the place does not read, alone or among every place
