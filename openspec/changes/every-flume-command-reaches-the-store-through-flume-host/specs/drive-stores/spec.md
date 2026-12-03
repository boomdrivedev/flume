## MODIFIED Requirements

### Requirement: A host that is not attached serves one drive, local

On a host that is not attached, every place SHALL go to one drive, the host's own, with the id `local`, whose store is `flume_local`, as sluice's is `sluice_local` (`a-host-that-is-not-attached-serves-one-drive-named-local`). The store SHALL have no backend, and nothing of it SHALL leave the host.

#### Scenario: Every place in one store

- **WHEN** places of two repositories are launched over the fakes, each launch committing its events to the fake drive store
- **THEN** both places are in the store `flume_local`

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens the store, through weir-resident's opening of a tool's store. Every other process SHALL reach the store only through flume host's socket, with one ask to read and one ask to commit (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`). The held state SHALL stay the record that flume reads a place from.

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, naming the socket, and no store's folder is made

#### Scenario: A command's commit goes through flume host

- **WHEN** a place is launched on a scratch host whose flume host the kit serves
- **THEN** the launch's process opens no store's folder, and `flume store --json` holds the place

### Requirement: The store holds what the held state holds of each place

After each write of a place's held state, the store SHALL hold, for that place, exactly the facts that the place's held state gives of it, and SHALL hold no place whose document is gone. A place's id SHALL be its trace's id alone, and the store SHALL hold nothing of a document that names no trace (`a-place-is-named-in-flumes-store-by-its-trace`).

#### Scenario: A launch reaches the store

- **WHEN** a place is launched over the fakes
- **THEN** the store holds the place under its trace's id, with its kind, branch, base, phase and each stage as the held state gives them

#### Scenario: A removed place

- **WHEN** a place's document is removed
- **THEN** the removal commits `PlaceRemoved` for it, and the store no longer gives the place

#### Scenario: A document from before traces

- **WHEN** the core's unit test `a_place_is_named_by_its_trace_alone` reads a place's facts for the store from a document that names no trace, as only a document from before traces does
- **THEN** it gives none, so the store holds nothing of the document, and the same document with a trace gives the place under its trace's id, wherever the document is kept

### Requirement: Each change is the events of what differs

Each write of a place's held state SHALL commit, for that place, the events that take what the store holds of it to what its held state holds: `PlaceLaunched` for a place the store lacks, and for a place it holds, one event for each fact that differs. Where nothing differs, the write SHALL commit nothing. flume host SHALL compare no held state with the store on its own.

#### Scenario: One stage's change

- **WHEN** a place's code stage moves from `starting` to `begun` in one write
- **THEN** the write commits one `StageChanged` for the code stage, and nothing else

#### Scenario: Nothing differs

- **WHEN** a write changes only facts of the place's held state that the store does not keep
- **THEN** it commits nothing

#### Scenario: A restart

- **WHEN** a core is built afresh over a held state and a fake drive store that differ for a place, and is asked the place's status
- **THEN** it commits nothing

### Requirement: A place's questions and their answers are kept

A stop-short that needs an answer, and a decision of a statechart place, SHALL each be a question in the store, by the end's key or the decision's id, with its words. The answer that flume took SHALL be kept with it, with who gave it (`a-persons-decision-is-kept-by-the-tool-that-asks`).

#### Scenario: A stop-short asked and answered

- **WHEN** a stage stops short needing an answer, and the caller answers it, over the fakes, each act committing its events
- **THEN** the store first holds the question with its words and no answer, and then holds it with the answer's words and who gave it

#### Scenario: A statechart decision

- **WHEN** a statechart place's decision waits on a person, and `flume answer` answers it
- **THEN** the store holds the decision as a question by its id, and then with its answer

### Requirement: Each end of a place is kept

Each end that a place's held state records SHALL be in the store by its key, with its word, once, committed by the write that records it.

#### Scenario: A delivered stage and a landing

- **WHEN** a fix's code stage delivers and its submission lands over the fakes
- **THEN** the store holds the code stage's end and the submission's end, each once, by the key status gives it

### Requirement: A tidied place keeps its id as its document moves

A place whose document moves to `<location>@<at>` when it is tidied SHALL stay one place of the store, under its id, its phase `tidied`. While two documents name one id, the store SHALL follow the one whose phase is furthest on.

#### Scenario: Tidied with ends pending

- **WHEN** a place whose end waits on a recipient is tidied over the fakes, the tidy's writes committing their events
- **THEN** the store holds the place once, under the same id, its phase `tidied`, and no `PlaceRemoved` is committed for it

#### Scenario: A location launched again

- **WHEN** a place is tidied and removed, and a second place is launched at its location
- **THEN** the store gives the second place under a new id, and the first is removed

### Requirement: Status and the store agree for every place

For every place on the host, status and the store SHALL give the same place by its id, with the same name, kind, version and identity, repository, branch, base, whether it lands, stream, mark, phase, why its work is over and its commit; the same stages in order, each with its state and starts; the same questions with their answers; and the same ends by key. Neither SHALL give a place that the other lacks.

#### Scenario: Through a place's life over the fakes

- **WHEN** a fix is launched, its code stage starts, stops short, is answered, delivers, and its submission lands and the place is tidied, over the fakes, each step committing its events
- **THEN** after each step, status's places read for the store equal the fake store's places

#### Scenario: Through a fix's life on a real host

- **WHEN** the walkthrough `a_fixs_store_agrees_with_status_as_it_lands`, whose flume host the kit serves, asks `flume store --json` and `flume status --json` after each step of a fix until it lands
- **THEN** after each step the two give the same places with the same facts

## ADDED Requirements

### Requirement: A commit is taken only at the base its asker read

A commit of a place's events SHALL name the place as the store held it when the asker read it, or that the store held none. flume host SHALL commit the events only where the store still holds that base of the place, and otherwise SHALL answer moved and commit nothing. An asker that is answered moved SHALL read the store and the place's held state again, and commit what then differs. So two processes never commit one fact twice.

#### Scenario: A commit at a base the store no longer holds

- **WHEN** a place's events are committed at a base, and another commit of the place has moved the store since that base was read
- **THEN** the commit is answered moved, and the store holds nothing of it

#### Scenario: Read again once moved

- **WHEN** the fake drive store answers an engine's commit moved once, and by then the store holds what the place's held state holds
- **THEN** the engine reads the store and the held state again, and commits nothing

#### Scenario: Read again, and what still differs committed

- **WHEN** the fake drive store answers an engine's commit moved once, and the place's held state still differs from the store in its code stage
- **THEN** the engine reads again, and commits one `StageChanged` for the code stage

### Requirement: A refused commit is said, and the next write commits what differs

Where the store refuses a write's commit, the process that wrote SHALL say so, naming the place and the store's words: a command on its error stream, flume host in a line of its own. The write SHALL stand. The place's next write SHALL commit what the store still lacks.

#### Scenario: A refused commit

- **WHEN** the fake drive store refuses one commit of a launch's place, and a later act writes the place again once it takes commits
- **THEN** the launch says the refusal naming the place, and the later write commits each event that the refused commit held, with its own

## REMOVED Requirements

### Requirement: flume host brings the store into line at each change it learns of

**Reason**: Each write commits its own place's events, through flume host's socket or in flume host's own process. flume host compares no held state with the store on its own.

**Migration**: None. Each act's write commits its events. A live place whose store lags is moved once, by hand, by an agent.

### Requirement: One refused place holds back no other

**Reason**: A write commits the events of one place alone, so no run spans several places.

**Migration**: None. A refused commit is said, naming its place, and that place's next write commits what differs.
