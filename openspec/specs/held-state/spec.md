# held-state Specification

## Purpose
flume's live state of each place, one document per place in the store
seam, written by compare-and-set on its version, gone when the place is
tidied, and enough on its own that a restart loses nothing (62, 73 to
77, 102 to 104).

## Requirements

### Requirement: One document per place, written by compare-and-set

Every act SHALL read a place's held state with its version and write
its next state at that version through the store seam; a write refused
because the version moved SHALL be read again and decided again, so two
acts on one place leave it as one or the other would have (75, 103).

#### Scenario: Two acts on one place at once

- **WHEN** a stop and a retry act on one place at once over one fake store
- **THEN** the held state ends as one of them alone would leave it, and the place has at most one agent (75, 30)

### Requirement: No worktree or branch the held state does not name

The core SHALL write a place's held state before the place seam makes
its worktree, and remove it only after the place and its branch are
gone or named kept, so no act leaves a worktree or branch of flume's
that its held state does not name (17, 76).

#### Scenario: A make that is refused

- **WHEN** the fake place refuses make because the location already exists
- **THEN** the launch is refused naming the location, and the fake store holds no document for the place (2, 76)

### Requirement: Every act is safe to repeat

A repeat of an act already done SHALL change nothing (74).

#### Scenario: A drop repeated

- **WHEN** a place is dropped and the drop is repeated
- **THEN** the second answers as the first did, and the fakes record no second end or remove

### Requirement: A restart loses nothing

A core built anew over the same store and seams SHALL read every place
again from its held state, its repository, its terminal and the merge
queue, arm the watch of each start whose record holds no exit, report
each agent whose watch hears it gone as its start's state names it, and
take an agent the terminal resumed as the stage's only when its
identity and its own record both match its start's (77).

#### Scenario: The host restarts while code works

- **WHEN** the core is rebuilt over the same fake store while a code stage works, and the fake terminal no longer holds its agent
- **THEN** the held state is whole, the start's watch answers gone at its arming, the stage reads lost with its room free, and no agent starts until a caller retries (S12, 45, 48)

#### Scenario: A resumed agent with another record

- **WHEN** after a rebuild the fake terminal holds an agent under the stage's identity whose own record differs from its start's
- **THEN** the stage reads lost

### Requirement: An agent brought back in a conversation's pane is left for a person

After a restart, an agent the terminal brought back that is not the
stage's SHALL be ended once quiet, but one in a conversation's pane,
which SHALL be left in its pane, sent nothing, and ended only by its
caller's stop, drop or done. Its start SHALL be exited from the
restart on, since its watch hears the process the start recorded gone,
and the agent brought back SHALL hold no room (31, 49, 51, 52, 77, 114).

#### Scenario: A bare agent in a conversation's pane

- **WHEN** after a rebuild the fake terminal brings a talk's agent back bare and quiet, and the place is settled three times
- **THEN** talk reads lost after the first, the fake terminal's log shows no close and no send to that agent, and the start is observed exited from the first settle on, its room free (31, 77, S113)

#### Scenario: A bare agent in a code stage's pane

- **WHEN** after a rebuild the fake terminal brings a code stage's agent back bare and quiet
- **THEN** code reads lost and the settle closes that agent (31, 77, S41, S116)

#### Scenario: A stop ends it

- **WHEN** the caller stops a place whose lost talk's pane holds an agent the fake terminal brought back bare, quiet
- **THEN** the stop closes it (51, 77)

### Requirement: A launch names the place's trace

A launch SHALL name, in the place's first document, its trace and its place's span, the ids from the host's source of secrets, and the place's span SHALL be marked sent once it went. The launch's time SHALL be its `PlaceLaunched`'s `launched_at`, which each read of the place joins with its document. A document that names no trace SHALL read as no place (217; core.16, core.17).

#### Scenario: A launch names the trace

- **WHEN** a place is launched over the fakes
- **THEN** its document names a trace of 32 hex digits and a place's span of 16, its read gives the launch's time as its `PlaceLaunched` holds it, and every later write keeps them (217)

#### Scenario: A document written before

- **WHEN** a held state written before traces, with a stage running, is put in the fake store and the host is settled
- **THEN** status gives no place for it, and the settle writes nothing of it

### Requirement: Each start and each wait is held with its span

Each start SHALL name its span in its `StartHeld` as the write that
claims it is made, before its agent's command is built, and SHALL hold
since when a settle read its agent asking a person. Each wait of the
place SHALL be held with its span, whom it waits on, its move, its
stage and since when, from the write that first reads it to the one
that reads it ended (217; core.16).

#### Scenario: A start's span before its command

- **WHEN** a stage starts over the fakes
- **THEN** the start's span is in the held state before the agent seam is asked for its command (217, 219)

#### Scenario: The trace round trips

- **WHEN** a held state with a trace, a start's span, a start asking since a time and two open waits is written and read back
- **THEN** it reads the same, and one with none of them is written with no key for them (core.16)

### Requirement: A statechart place's engine state is in its one document

A place of a statechart kind SHALL keep, in its one document written by
compare-and-set, the engine's state of its statechart, each region's
state and when it entered it, its counters, the answers it applied and
what its states set aside; each answer given with who gave it and when;
and each stage's entry recorded and how many times it was sent back (74,
75, 103, 176, core.16).

#### Scenario: A restart between two settles

- **WHEN** a statechart place's stage has recorded its sessions and the host restarts before the next settle
- **THEN** the next settle reads the same engine state, starts no session twice and performs no effect already proven (74, 76, core.17)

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
