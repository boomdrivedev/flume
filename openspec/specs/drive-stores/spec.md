# drive-stores Specification

## Purpose
flume's store for each drive that its host serves: flume host leads it, brings it into line with the held state after each change it learns of, and keeps in it what status gives of each place, so status and the store agree for every place on the host.

## Requirements

### Requirement: A host that is not attached serves one drive, local

On a host that is not attached, every place SHALL go to one drive, the host's own, with the id `local`, whose store is `flume_local`, as sluice's is `sluice_local` (`a-host-that-is-not-attached-serves-one-drive-named-local`). The store SHALL have no backend, and nothing of it SHALL leave the host.

#### Scenario: Every place in one store

- **WHEN** places of two repositories are launched over the fakes and the core brings the fake drive store into line
- **THEN** both places are in the store `flume_local`

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens the store, through weir-resident's opening of a tool's store, and every other process SHALL reach it only through flume host's socket, by its `read` ask (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`, `a-tool-opens-its-store-for-a-drive-through-weir-resident`). The held state SHALL stay the one record that flume reads.

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, naming the socket, and no store's folder is made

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

### Requirement: Each change is the events of what differs

flume host SHALL commit, for each place, the events that take what the store holds to what the held state holds: `PlaceLaunched` for a place the store lacks, and for a place it holds, one event for each fact that differs. Where nothing differs, it SHALL commit nothing.

#### Scenario: One stage's change

- **WHEN** a place's code stage moves from `starting` to `begun` and the core brings the store into line
- **THEN** it commits one `StageChanged` for the code stage, and nothing else

#### Scenario: Nothing differs

- **WHEN** the core brings the store into line twice with no write between
- **THEN** the second commits nothing

#### Scenario: A restart

- **WHEN** a core built afresh over the same held state and the same store brings it into line
- **THEN** it commits nothing

### Requirement: A place's questions and their answers are kept

A stop-short that needs an answer, and a decision of a statechart place, SHALL each be a question in the store, by the end's key or the decision's id, with its words. The answer that flume took SHALL be kept with it, with who gave it (`a-persons-decision-is-kept-by-the-tool-that-asks`).

#### Scenario: A stop-short asked and answered

- **WHEN** a stage stops short needing an answer, and the caller answers it, over the fakes, the store brought into line after each
- **THEN** the store first holds the question with its words and no answer, and then holds it with the answer's words and who gave it

#### Scenario: A statechart decision

- **WHEN** a statechart place's decision waits on a person, and `flume answer` answers it
- **THEN** the store holds the decision as a question by its id, and then with its answer

### Requirement: Each end of a place is kept

Each end that a place's held state records SHALL be in the store by its key, with its word, once (`flume-host-brings-flumes-store-into-line-with-the-held-state`).

#### Scenario: A delivered stage and a landing

- **WHEN** a fix's code stage delivers and its submission lands over the fakes
- **THEN** the store holds the code stage's end and the submission's end, each once, by the key status gives it

### Requirement: A tidied place keeps its id as its document moves

A place whose document moves to `<location>@<at>` when it is tidied SHALL stay one place of the store, under its id, its phase `tidied`. While two documents name one id, the store SHALL follow the one whose phase is furthest on.

#### Scenario: Tidied with ends pending

- **WHEN** a place whose end waits on a recipient is tidied, and the core brings the store into line
- **THEN** the store holds the place once, under the same id, its phase `tidied`, and commits no `PlaceRemoved` for it

#### Scenario: A location launched again

- **WHEN** a place is tidied and removed, a second place is launched at its location, and the core brings the store into line
- **THEN** the store gives the second place under a new id, and the first is removed

### Requirement: flume host brings the store into line at each change it learns of

flume host SHALL bring the store into line once its store is open at its start, after each watch's settle, at each event in flume's state folder and at each `read` ask, one at a time. Each commit refused SHALL be said in a line of its own of flume host's, naming its place, and tried again at the next run.

#### Scenario: A launch heard by flume host

- **WHEN** a place is launched on a scratch host whose flume host the kit serves, and `flume store` is asked
- **THEN** the store holds the place

#### Scenario: A refused commit

- **WHEN** the fake drive store refuses a commit, and the core brings it into line again once it takes commits
- **THEN** the first answer names the refusal, and the second commits what the first did not

### Requirement: Status and the store agree for every place

For every place on the host, status and the store SHALL give the same place by its id, with the same name, kind, version and identity, repository, branch, base, whether it lands, stream, mark, phase, why its work is over and its commit; the same stages in order, each with its state and starts; the same questions with their answers; and the same ends by key. Neither SHALL give a place that the other lacks.

#### Scenario: Through a place's life over the fakes

- **WHEN** a fix is launched, its code stage starts, stops short, is answered, delivers, and its submission lands and the place is tidied, over the fakes, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places

#### Scenario: Through a fix's life on a real host

- **WHEN** the walkthrough `a_fixs_store_agrees_with_status_as_it_lands` asks `flume store --json` and `flume status --json` after each step of a fix until it lands
- **THEN** after each step the two give the same places with the same facts

### Requirement: One refused place holds back no other

A run SHALL commit the events of each place on their own. Where the store refuses a place's commit, the run SHALL go on to the next place, and SHALL answer each refusal, naming its place (`flume-host-brings-flumes-store-into-line-with-the-held-state`).

#### Scenario: A refused place before a good one

- **WHEN** two places are launched over the fakes, and the fake drive store refuses the commit of the first in order of their ids
- **THEN** the run answers the refusal, naming the first place, and commits the second, which the store then holds
