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
