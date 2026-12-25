# Spec Delta

## ADDED Requirements

### Requirement: Only a place's queue commits the place's events

`flume host` SHALL commit an event of a place only in a turn of that place's queue, whoever asked for the commit, and only for a place that it registered (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: A commit asked during a turn
- **WHEN** the unit test `a_commit_asked_over_the_socket_waits_for_the_places_turn` sends a `commit` ask with an event of a place while a turn of that place is held
- **THEN** the ask is answered only after that turn, and the store holds the turn's events before the ask's

### Requirement: A turn counts once the drive's store holds it

`flume host` SHALL commit a turn's events for the store of the host first and those for the drive's store last. Only the drive's commit SHALL make the turn count: before it no asker SHALL be answered, no act SHALL start and the place's document SHALL NOT be written. Where a stop or a refusal comes before it, each fact that the stores hold of the place SHALL read as before the turn.

#### Scenario: A stop before the drive's commit
- **WHEN** the unit test `a_turn_cut_before_its_last_commit_does_not_count` stops flume host after each step of a drop's turn before the drive's commit, starts it again and asks the drop again with the same id
- **THEN** the place reads live after the start, the asker got no yes, and the drop asked again is taken once

#### Scenario: A stop after the drive's commit
- **WHEN** the same test stops flume host after the drive's commit and before the document is written, and starts it again
- **THEN** the place reads dropped, its tidy goes on once, and the drop asked again gets the first turn's events

#### Scenario: A turn the store refuses
- **WHEN** the unit test `a_turn_the_store_refuses_changes_nothing` lets the store refuse a turn's events
- **THEN** the asker gets the store's words, the place reads as before, its document is as it was, and no act starts

### Requirement: A drive is served only where its store speaks version 10

`flume host` SHALL serve a drive only where the drive's store speaks version 10 of flume's schema. For any other it SHALL give the reason in `flume status`, naming the drive and the version, and SHALL serve the other drives.

#### Scenario: A store that is behind
- **WHEN** the unit test `a_store_behind_version_10_is_not_served` opens a drive whose store speaks versions 1 to 9
- **THEN** a launch on that drive is refused with the version named, and another drive's launch is taken

### Requirement: A place's drive is in the store of the host before its launch

A launch SHALL commit `PlaceRegistered`, with the place's drive, to the store of the host before it commits `PlaceLaunched` to the drive's store. A drive so named whose store holds no such place SHALL be opened and hold nothing, and `flume host` SHALL then take the registration back. `flume host` SHALL take back the registration of a tidied place only after the drive's store holds `PlaceTidied` (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`).

#### Scenario: A stop between the two commits
- **WHEN** the unit test `a_places_drive_is_in_the_hosts_store_before_its_launch` stops flume host after a launch's commit to the store of the host and before the one to the drive's store, and starts it again
- **THEN** flume host opens that drive's store, which holds no such place, no worktree is made, and the registration is taken back

#### Scenario: A tidy that is cut
- **WHEN** the same test stops flume host after `PlaceTidied` and before the registration is taken back, and starts it again
- **THEN** the drive's store is open, the place reads tidied, and the registration is taken back once

### Requirement: The key and the words of a wait

A wait's key SHALL be its reason as status writes it, its stage or `submission`, and when flume first read it, in seconds. A question's words SHALL be the stop-short's words, the decision's, or, for any other wait, the word that the place's line gives its reason, then `: ` and the wait's own words where it has any, cut at 8,000 characters.

#### Scenario: The words of a stage that its kind has wait

- **WHEN** a place whose kind has its code stage wait for its caller delivers the stage before it over the fakes, and the core brings the store into line
- **THEN** the store holds the question of code's wait with the words `waiting for a retry: its kind has code wait for its caller`

### Requirement: The write that ends a wait for room commits its end first

Where the store holds a stage's wait open, the write that leaves the stage waiting for room no more SHALL first commit `RoomWaitEnded`, with the stage and the write's time, whether the stage started, its place's work is over, or it left the wait otherwise. A stage that waits again SHALL begin a new wait with its own time.

#### Scenario: A wait that ends in a start

- **WHEN** over the fakes, on a host of one agent, a second fix's code stage waits for room, and the first fix lands
- **THEN** the fake drive store's log holds the commits of the second fix's `StageStarted` and of `RoomWaitEnded` of its code stage before the fake store's write of the start, and the store gives the stage's one wait ended

#### Scenario: A stage that waits again

- **WHEN** over the fakes, on a full host, a code stage waits for room and starts, another place takes the room, and a retry of the code stage waits again
- **THEN** the store gives the stage two waits, the first ended at the start's time, the second open, begun at the retry's time

#### Scenario: A wait that ends with its place

- **WHEN** over the fakes, on a full host, a caller drops a fix whose code stage waits for room
- **THEN** the store gives the place ended `dropped` and the stage's wait ended

## MODIFIED Requirements

### Requirement: A launch commits its place before it makes anything

A launch SHALL commit `PlaceLaunched` before it makes the place's worktree, and no place SHALL read from a document whose `PlaceLaunched` the store does not hold. The event SHALL hold the place's id, its lease, name, kind identity, repository, branch, base and the launch's time. Where the store refuses the commit, flume SHALL refuse the launch with the store's words, and SHALL make nothing (`an-act-is-done-only-after-its-event-is-committed`, `a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: A launch

- **WHEN** a place is launched over the fakes
- **THEN** the fake drive store's log holds the commit of `PlaceLaunched` before the fake place's make

#### Scenario: A launch the store refuses

- **WHEN** a place is launched over the fakes while the fake drive store refuses every commit
- **THEN** the launch is refused with the store's words, no read gives the place, and the fake place made nothing

### Requirement: flume host serves each drive that an attachment or a held place names

flume host SHALL serve the drive `local`, each drive that an attachment of the host names, and each drive that its store of the host names for a held place, with one store for each (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`). It SHALL read no folder's name for a drive. Each store SHALL stay open until flume host stops, but where the attachments give it another sync, when flume host opens it again at once.

#### Scenario: The stores at the start

- **WHEN** the unit test `flume_host_opens_the_store_of_each_drive_it_serves` opens flume host's stores through its lead in weir-resident's kit, with a scratch accounts folder whose `host.toml` names one drive, and a held place of a second drive that no attachment names
- **THEN** the lead serves `local`, the attached drive and the second drive, and the store of each is open, in order of their ids

#### Scenario: A registered place

- **WHEN** the unit test `flume_host_opens_the_drive_of_each_registered_place` starts flume host with a place registered in the store of the host, on a drive that no attachment names, and with no document of the place
- **THEN** the store of that drive is open, and a read of the drive gives the place

### Requirement: A launch that makes no place ends refused

A launch that committed its `PlaceLaunched` and then makes no place SHALL commit `PlaceEnded` `refused` before the place's document is removed: where the place seam cannot make its worktree or a standing role's checkouts, and where the merge queue will not open a base place's branch. `flume host` SHALL go on with a launch whose command is gone, and no settle SHALL undo it.

#### Scenario: A make that is refused

- **WHEN** the fake place refuses the make of a launched place's worktree
- **THEN** the store holds the place ended `refused`, the launch is refused naming why, and the fake store holds no document of the place

#### Scenario: A launch whose command is gone

- **WHEN** the engine's scenarios `a_launch_that_died`, `a_launch_that_died_while_making` and `the_waking_command_gone` end the launching command of a place, a base place and a standing role while each is made
- **THEN** each place is made, and the fake drive store holds none of them ended

### Requirement: Each change is the events of what differs

For each place the store holds, flume host SHALL commit `QuestionAsked` once for each question the store lacks, and, by its id: `QuestionAnswered` of an answer it lacks; and `QuestionWordsChanged` and `QuestionMovesChanged` where its words or its moves differ, with no move once its wait moved on. It SHALL commit no launch, end or run, nothing of a place the store lacks, and nothing where all agree.

#### Scenario: One stage's change

- **WHEN** a place's code stage moves from `starting` to `begun` and the core brings the store into line
- **THEN** it commits nothing

#### Scenario: A question asked

- **WHEN** a place's code stage stops short needing an answer, and the core brings the store into line
- **THEN** it commits one `QuestionAsked` for the stop-short, taking `answer`, `retry` and `drop`, and nothing else

#### Scenario: A wait that moved on

- **WHEN** a place's code stage read lost is retried by `flume retry`, and the core brings the store into line
- **THEN** it commits one `QuestionMovesChanged` of the lost wait's question, by its id, with no move, and asks no question again

#### Scenario: A readiness that fails again

- **WHEN** a change's first stage waits on a readiness that failed at `install`, the core brings the store into line, a `flume retry` runs readiness again, which fails at `build`, and the core brings the store into line again
- **THEN** the second commits one `QuestionWordsChanged` of the readiness's question, by its id, its words naming `build`, and asks no question again; status and the store agree at each step

#### Scenario: Nothing differs

- **WHEN** the core brings the store into line twice with no write between
- **THEN** the second commits nothing

#### Scenario: A restart

- **WHEN** a core built afresh over the same held state and the same store brings it into line
- **THEN** it commits nothing

#### Scenario: A place the store does not hold

- **WHEN** the core's unit test `the_lead_makes_nothing_for_a_place_the_store_lacks` gives the lead a held place whose id the store holds no launch of
- **THEN** the lead makes no event for it

### Requirement: A start the store refuses waits for the next settle

Where the store refuses a start's `StageStarted`, flume SHALL write no start and open nothing, SHALL answer the store's words, and SHALL write the stage waiting to start with its words kept, whichever act started it. The next settle SHALL start the stage (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A start the store refuses

- **WHEN** a retry starts a fix's code stage, which its kind has wait for its caller, over the fakes while the fake drive store refuses each commit of `StageStarted`, and then a settle runs once the store takes commits again
- **THEN** the retry answers the store's words, the fake terminal opens nothing, and the code stage waits to start; after the settle the fake terminal has opened its agent and the store holds the code stage's run 1

#### Scenario: A start the store refuses, whichever act started it

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted`, a fix launches, a fix's failed submission starts its fix round, an end wakes a standing role, and a statechart kind launches its one session, and then a settle of each place runs once the store takes commits again
- **THEN** after each refusal the stage waits to start, current, with nothing opened; after the settle its agent has opened and the store holds its run, and the fix round's agent holds the merge queue's words

### Requirement: A start whose wait the store refuses too starts at the next settle

Where the store refuses a start's `StageStarted` and then the begin of the stage's wait, flume SHALL write no wait and open nothing, and SHALL answer the store's words, whichever act started the stage. The next settle SHALL start the stage (`a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it`).

#### Scenario: A start whose wait the store refuses too

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted` and of `RoomWaitBegan`, a retry starts a fix's code stage that its kind has wait for its caller, a fix's failed submission starts its fix round, and a statechart kind launches its one session, and then a settle of each place runs once the store takes commits again
- **THEN** after each refusal nothing opened, the stage stands not reached and the store holds no wait of it, and the retry answers the store's words; after the settle its agent has opened and the store holds its run, and the fix round's agent holds the merge queue's words

### Requirement: A stage that stands not reached is read as it stands

While a live place's current stage stands not reached, flume SHALL read it as neither a run nor a wait, and SHALL take each act on the place as it takes it on a stage not started.

#### Scenario: Each reader of a stage that stands not reached

- **WHEN** a place's current stage stands not reached since the store refused its start and its wait
- **THEN** status and the line give the stage `not reached` and no wait on the caller, a settle of the places with something pending starts it, a retry starts it, a drop ends the place, a stop, a hibernate and a resume are refused, the place does not stall, and the room's count holds no agent and no wait of it

## REMOVED Requirements

### Requirement: A wait's key and words

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "The key and the words of a wait".

### Requirement: A hold on a wait is its question's hold

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`). The tables still read `v1.QuestionHeld` and `v1.QuestionHoldEnded`.
**Migration**: None: flume writes neither event.

### Requirement: A wait for room ends in the store with the write that ends it

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "The write that ends a wait for room commits its end first".
