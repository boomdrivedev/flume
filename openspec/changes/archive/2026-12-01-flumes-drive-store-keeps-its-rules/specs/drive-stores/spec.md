## MODIFIED Requirements

### Requirement: A host that is not attached serves one drive, local

On a host that is not attached, every place SHALL go to one drive, the host's own, with the id `local`, whose store is `flume_local`, as sluice's is `sluice_local` (`a-host-that-is-not-attached-serves-one-drive-named-local`). The store SHALL have no backend, and nothing of it SHALL leave the host.

#### Scenario: Every place in one store

- **WHEN** places of two repositories are launched over the fakes and the core brings the fake drive store into line
- **THEN** both places are in the store `flume_local`

### Requirement: The store holds what the held state holds of each place

After flume host brings it into line, the store SHALL hold, for each place of its drive, exactly the facts that the place's held state gives of it, and SHALL hold no place whose document is gone. A place's id SHALL be its trace's id alone, and the store SHALL hold nothing of a document that names no trace (`a-place-is-named-in-flumes-store-by-its-trace`).

#### Scenario: A launch reaches the store

- **WHEN** a place is launched over the fakes and the core brings the store into line
- **THEN** the store holds the place under its trace's id, with its kind, branch, base, phase and each stage as the held state gives them

#### Scenario: A removed place

- **WHEN** a place's document is removed and the core brings the store into line
- **THEN** the store commits `PlaceRemoved` for it, and no longer gives the place

#### Scenario: A document from before traces

- **WHEN** the core's unit test `a_place_is_named_by_its_trace_alone` reads a place's facts for the store from a document that names no trace, as only a document from before traces does
- **THEN** it gives none, so the store holds nothing of the document, and the same document with a trace gives the place under its trace's id, wherever the document is kept

### Requirement: Each end of a place is kept

Each end that a place's held state records SHALL be in the store by its key, with its word, once (`flume-host-brings-flumes-store-into-line-with-the-held-state`).

#### Scenario: A delivered stage and a landing

- **WHEN** a fix's code stage delivers and its submission lands over the fakes
- **THEN** the store holds the code stage's end and the submission's end, each once, by the key status gives it

### Requirement: flume host brings the store into line at each change it learns of

flume host SHALL bring the store into line once its store is open at its start, after each watch's settle, at each event in flume's state folder and at each `store` ask, one at a time. Each commit refused SHALL be said in a line of its own of flume host's, naming its place, and tried again at the next run.

#### Scenario: A launch heard by flume host

- **WHEN** a place is launched on a scratch host whose flume host runs, and `flume store` is asked
- **THEN** the store holds the place

#### Scenario: A refused commit

- **WHEN** the fake drive store refuses a commit, and the core brings it into line again once it takes commits
- **THEN** the first answer names the refusal, and the second commits what the first did not

## ADDED Requirements

### Requirement: One refused place holds back no other

A run SHALL commit the events of each place on their own. Where the store refuses a place's commit, the run SHALL go on to the next place, and SHALL answer each refusal, naming its place (`flume-host-brings-flumes-store-into-line-with-the-held-state`).

#### Scenario: A refused place before a good one

- **WHEN** two places are launched over the fakes, and the fake drive store refuses the commit of the first in order of their ids
- **THEN** the run answers the refusal, naming the first place, and commits the second, which the store then holds
