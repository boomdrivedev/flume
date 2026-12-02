## REMOVED Requirements

### Requirement: One document per place, written by compare-and-set

**Reason**: A place's state is built from its events in flume's store, and flume host decides each event of a place in turn. No act writes a document of a place.

**Migration**: The `place-machine` requirements "A place's state is built from its events" and "Two acts on one place are decided in turn" hold what this one held.

### Requirement: A statechart place's engine state is in its one document

**Reason**: No document of a place is kept. The engine's state of a statechart is in the place's events.

**Migration**: "A statechart place's engine state is in its events" holds what this one held.

## MODIFIED Requirements

### Requirement: No worktree or branch the held state does not name

The core SHALL commit a place's launch request before the place seam makes its worktree, and SHALL commit the place's removal only after the place and its branch are gone or named kept. So no act leaves a worktree or branch of flume's that flume's store does not name (17, 76; `no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name`).

#### Scenario: A make that is refused

- **WHEN** the fake place refuses make because the location already exists
- **THEN** the launch is refused naming the location, and the fake drive store holds the place's request, its make begun and the make's failure, and gives the place as gone (2, 76)

### Requirement: A restart loses nothing

A core built anew over the same drive store and seams SHALL read every place again from its events, its repository, its terminal and the merge queue, SHALL report each agent that did not survive as lost, and SHALL take an agent that the terminal resumed as the stage's only when its identity and its own record both match its start's (77).

#### Scenario: The host restarts while code works

- **WHEN** the core is rebuilt over the same fake drive store while a code stage works, and the fake terminal no longer holds its agent
- **THEN** the place reads whole from its events, the stage reads lost, and no agent starts until a caller retries (S12, 45, 48)

#### Scenario: A resumed agent with another record

- **WHEN** after a rebuild the fake terminal holds an agent under the stage's identity whose own record differs from its start's
- **THEN** the stage reads lost

### Requirement: A launch names the place's trace

A launch's request SHALL name the place's trace, its place's span and the launch's time, the ids from the host's source of secrets, and the place's span SHALL be marked sent once it went. The trace's id SHALL be the place's id in flume's store (217; `a-place-is-named-in-flumes-store-by-its-trace`).

#### Scenario: A launch names the trace

- **WHEN** a place is launched over the fakes
- **THEN** its launch's request names a trace of 32 hex digits, a place's span of 16 and the launch's time, and the place's id in the fake drive store is the trace's (217)

#### Scenario: A document written before

- **WHEN** the host's state folder holds a place's document written before this change, and flume host reads its places over the state folder profile
- **THEN** it reads no place from the document, and gives only the places of flume's store (217)

### Requirement: Each start and each wait is held with its span

Each start SHALL name its span in the event that begins it, before its agent's command is built, and SHALL hold since when a settle read its agent asking a person. Each wait of the place SHALL be named with its span, whom it waits on, its move, its stage and since when, in the event that opens it, and SHALL end at the event that ends it (217; core.16).

#### Scenario: A start's span before its command

- **WHEN** a stage starts over the fakes
- **THEN** the event that begins the start names its span before the agent seam is asked for its command (217, 219)

#### Scenario: The trace round trips

- **WHEN** a place's events with a trace, a start's span, a start asking since a time and two open waits are committed to the fake drive store and the place is read back
- **THEN** it reads the same, and a place whose events name no start's span, no asking and no wait reads with none of them and with the trace its own launch's request names (core.16)

#### Scenario: A wait opened and ended

- **WHEN** a place waits on its caller over the fakes and the caller then retries
- **THEN** one event opens the wait with its span, whom it waits on, its move, its stage and since when, no event ends that span before the retry, and a later event ends it (217)

## ADDED Requirements

### Requirement: A statechart place's engine state is in its events

A place of a statechart kind SHALL keep, in its events, the engine's state of its statechart after each tick, with each region's state and when it entered it, its counters, the answers it applied and what its states set aside; each answer given with who gave it and when; and each stage's entry recorded and how many times it was sent back (74, 176).

#### Scenario: A restart between two settles

- **WHEN** a statechart place's stage has recorded its sessions and the core is rebuilt over the same fake drive store before the next settle
- **THEN** the next settle reads the same engine state, starts no session twice and performs no effect already proven (74, 76)
