## ADDED Requirements

### Requirement: A move is answered in the store that holds it

flume host SHALL do the moves of each drive's store, and SHALL commit each move's `MoveAnswered` in the store that holds the move, naming the host's own id for that store's drive, as the attachment of the account that holds the drive names it, or none for `local` (`a-members-move-on-a-places-question-is-an-event-in-flumes-store`).

#### Scenario: A move in an attached drive's store

- **WHEN** a member's `drop` of a lost code stage is committed in the fake store of a drive whose attachment names the host `hst-a`, and flume host does the moves of each store over the fakes
- **THEN** the fake store of that drive holds the move's `MoveAnswered` done, naming `hst-a`, and the fake store of `local` holds no event of it

## MODIFIED Requirements

### Requirement: flume host learns each move through its store's wait

flume host's lead SHALL do the moves with no answer of each store, one at a time in order of its id, at its start, at each wake of weir-resident's wait on those moves in any of its stores, and at each change it hears. A move that a store brings SHALL wake the wait with no settle and no event in flume's state folder. Where a store's wait cannot be taken, the lead SHALL say so once, take it again at each run, and do the moves meanwhile.

#### Scenario: A move the store brings

- **WHEN** the unit test `a_move_the_store_holds_wakes_the_lead` starts flume host's lead in weir-resident's kit over an open store holding a place whose code stage was read lost, and commits a `MoveMade` `drop` of its question to the open store as its sync would bring it, with no settle asked
- **THEN** the unit waits on the move's answer with weir-resident's `Watch::until` on the kit's paused clock, before the wait's minute, and the store holds the move answered done, and the place ended `dropped`

#### Scenario: A move another drive's store brings

- **WHEN** the unit test `a_move_in_an_attached_drives_store_wakes_the_lead` starts flume host's lead in the kit over the stores of `local` and of one attached drive, the second holding a place whose code stage was read lost, and commits a `MoveMade` `drop` of its question to that store, with no settle asked
- **THEN** the lead wakes before the wait's minute, and the attached drive's store holds the move answered done
