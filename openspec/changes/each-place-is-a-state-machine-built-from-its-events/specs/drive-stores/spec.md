## MODIFIED Requirements

### Requirement: A host that is not attached serves one drive, local

On a host that is not attached, every place SHALL go to one drive, the host's own, with the id `local`, whose store is `flume_local`, as sluice's is `sluice_local` (`a-host-that-is-not-attached-serves-one-drive-named-local`). The store SHALL have no backend, and nothing of it SHALL leave the host.

#### Scenario: Every place in one store

- **WHEN** places of two repositories are launched over the fakes
- **THEN** the events of both places are in the store `flume_local`

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens the store and commits to it, and every other process SHALL reach it only through flume host's socket (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`). The store SHALL be flume's one record of its places.

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket, and the host's settings say that the service manager keeps flume host
- **THEN** it is refused, naming the socket, and no store's folder is made

### Requirement: A place's questions and their answers are kept

A stop-short that needs an answer, and a decision of a statechart place, SHALL each be a question in the store, by the end's key or the decision's id, with its words. The answer that flume took SHALL be kept with it, with who gave it, from the answer's request (`a-persons-decision-is-kept-by-the-tool-that-asks`).

#### Scenario: A stop-short asked and answered

- **WHEN** a stage stops short needing an answer, and the caller answers it, over the fakes
- **THEN** the store first gives the question with its words and no answer, and then gives it with the answer's words and who gave it

#### Scenario: A statechart decision

- **WHEN** a statechart place's decision waits on a person, and `flume answer` answers it
- **THEN** the store gives the decision as a question by its id, and then with its answer

### Requirement: Each end of a place is kept

Each end of a place SHALL be in the store by its key, with its word, once, committed when flume reads it (`each-place-is-a-state-machine-built-from-its-events`).

#### Scenario: A delivered stage and a landing

- **WHEN** a fix's code stage delivers and its submission lands over the fakes
- **THEN** the store gives the code stage's end and the submission's end, each once, by the key status gives it

### Requirement: One refused place holds back no other

A commit that the store refuses for one place SHALL hold back no act of another place. The refused act SHALL be answered with the store's words, naming its place.

#### Scenario: A refused place before a good one

- **WHEN** two places are launched over the fakes, and the fake drive store refuses each commit of the first
- **THEN** the act on the first is refused in the store's words, naming the first place, and a retry of the second commits and starts its agent

## REMOVED Requirements

### Requirement: The store holds what the held state holds of each place

**Reason**: No held-state document is kept, so nothing is held in line with one. The store's events are the place.

**Migration**: `place-machine`'s "A place's state is built from its events".

### Requirement: Each change is the events of what differs

**Reason**: flume host commits each event as the machine makes it, and compares no two states.

**Migration**: `place-machine`'s "A request is committed before anything acts on it" and "Each side effect begins with an event and commits its outcome".

### Requirement: A tidied place keeps its id as its document moves

**Reason**: No document of a tidied place moves. A tidied place stays in the store's tables until no end of it is pending.

**Migration**: `place-machine`'s "A tidied place leaves the tables once no end of it is pending".

### Requirement: flume host brings the store into line at each change it learns of

**Reason**: The compare step goes. flume host commits each event when it decides it.

**Migration**: `place-machine`'s "The machine reacts to each change of a place".

### Requirement: Status and the store agree for every place

**Reason**: Status reads each place from the store's tables, so no second record is held to agree with it.

**Migration**: `place-machine`'s "A place's state is built from its events" and "A place's events are in the order flume made them".
