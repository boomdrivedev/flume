# Spec Delta

## ADDED Requirements

### Requirement: The profile reads its delivery events from their commit

The profile SHALL give the delivery events that its copy of the store holds after a number, each with its number, and with them the number up to which the store's order is settled. An event of this host's that the cloud has not confirmed SHALL be among them, after the settled ones, in the order written, and the read SHALL ask the cloud nothing (`a-reader-keeps-its-own-position`).

#### Scenario: Delivery events of a store of local

- **WHEN** the test `the_profile_reads_its_delivery_events_after_a_number` opens a store of `local`, commits a place's launch, a `v4.Delivery`, the place's end and a `v4.Confirmation`, then reads the delivery events after 0 and after the delivery's number
- **THEN** the first read gives the delivery and the confirmation, each with a number, the confirmation's greater, and no event of a place; the second gives the confirmation alone

#### Scenario: Read again after an opening

- **WHEN** the same store is shut, opened again and read after 0
- **THEN** it gives the same two events with the same numbers

## MODIFIED Requirements

### Requirement: The profile's tests search the store's log by generated names

Each test of the profile that searches the store's event log for an event's name SHALL take the name from the event's generated type, and one test SHALL hold the names searched to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The names searched held to the definition

- **WHEN** the test `the_logs_searches_are_held_to_the_definition` checks the names that the profile's tests search the event log for as read, with `v1.PlaceLaunched`, `v9.PlaceLaunched`, `v10.PlaceLaunched` and `v10.StageEnded` passed over, since those tests commit version 3's launch and the ends of versions 1 and 2
- **THEN** the names searched are `v3.PlaceLaunched`, `v1.StageEnded`, `v2.StageEnded`, `v1.MoveAnswered` and `v1.LiveControlAnswered`, and the check names nothing

### Requirement: The tables are what the events mean

The places that the profile's tables give SHALL equal the places that flume's fold of the same events gives, for every event of version 1. What the profile gives of a place SHALL hold its launch's facts and its end, each run and each end of a run, each question once by its key, with its id, its time, its words now, its moves now, its last hold and when it ended, and its answer, and each move with its answer. The store SHALL keep a place after its end.

#### Scenario: Each event of a place

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event of a place, in an order the fold reads, through the profile and through the fold, a hold's end and a change of words among them
- **THEN** the profile's `places` equals the fold's, and an answer of a question the store never asked is refused, naming the question

### Requirement: The tables give what version 3's events mean

The places that the profile's tables give SHALL equal the fold's for the events of version 3: a place SHALL have its stream, its launch's priority and its priority now, each wait for room SHALL have its stage, begin and end, and a place's end SHALL end its waits that stand open (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: Each event of version 3

- **WHEN** the test `the_tables_give_what_the_events_mean` commits, through the profile and through the fold, the examples of each event of a place, versions 3's and 8's among them, then a change of priority, the begin of two waits, the end of one, and the place's end
- **THEN** the profile's `places` equals the fold's, giving the place's stream, its priority now, the first wait ended at its own end's time and the second at the place's end's time

### Requirement: The profile's commit holds each event against the store

The profile SHALL hold a commit's launches, ends, runs, runs' ends, questions, their later acts and answers of moves, each of versions 1 to 8, against the places that it gives, as the guard of a repeated commit says. It SHALL find a run's place by the run's id, and a question's or a move's by that id. It SHALL commit only what the guard takes, one commit at a time, so no fact is taken twice. It SHALL pass an event of version 10, which the turn of its place decides.

#### Scenario: A launch committed twice

- **WHEN** the test `a_repeated_launch_commits_nothing` commits one place's `PlaceLaunched` twice through the profile, and then a `PlaceLaunched` of that place with another branch
- **THEN** the store's event log holds one `PlaceLaunched` of the place, and the third commit is refused, naming the place

#### Scenario: An end of a run committed twice

- **WHEN** the test `a_repeated_end_of_a_run_commits_nothing` commits a place's launch and a run's `StageStarted` through the profile, then the run's `StageEnded` alone twice, then its end 3
- **THEN** the store's event log holds one `StageEnded` of the run, and the last commit is refused, naming the run

#### Scenario: An answer of a move committed twice

- **WHEN** the test `a_repeated_answer_of_a_move_commits_nothing` commits a place's launch and a `MoveMade` through the profile, then the move's `MoveAnswered` done, then its `MoveAnswered` not done
- **THEN** the store's event log holds one `MoveAnswered` of the move, and the profile gives the move answered done

### Requirement: The tables hold each live control and its answers

The profile's tables SHALL hold each live control by its id, with its act and its time, and each answer of it by the control and the host, with whether it was done, its words and its time. A live control SHALL change no place but by a move: its first answer, where done, SHALL set the place's stream now, the launch's stream kept beside it, as the fold does (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A place with a move answered not done

- **WHEN** the test `the_tables_give_what_the_events_mean` commits, through the profile and through the fold, a place's `v3.PlaceLaunched` in `work`, and a `move` of it to `personal` answered not done
- **THEN** the profile's `places` equals the fold's, giving the place its launch's stream `work`

#### Scenario: A place with a move answered done

- **WHEN** the same test then commits, through the profile and through the fold, a second `move` of the place to `personal` answered done
- **THEN** the profile's `places` equals the fold's, giving the place the stream `personal` and its launch's stream `work`

### Requirement: The profile opens each store speaking every version of the pinned set

The profile SHALL open each drive's store, flume host's and a test's alike, speaking every version that flume-events gives, with one check and one list of makers. Its `speaks` SHALL answer those versions (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as it opens

- **WHEN** the test `the_drive_store_profile_passes_the_drive_store_scenarios` opens a store of `local` through `profiles::drive_store`
- **THEN** it speaks versions 1 to 10, and takes a `v3.PlaceLaunched`, a `v4.Delivery`, a `v5.LaunchDeclined` and a `v8.StageStarted`

### Requirement: The store takes each event of the pinned set

The profile SHALL register every event that flume-events names with its store, so a store meets no event of its own pinned set as unknown. An event that changes no place, offer or move SHALL be taken and SHALL change none: `v6.ReadingTaken`, `v7.LaunchOffered`, `v9.MoveSigned` and version 9's four events of a delivery among them.

#### Scenario: Each event registered

- **WHEN** the unit test `the_store_registers_each_event_of_the_definition` compares the events that the store's schema holds with the names that flume-events gives
- **THEN** they are the same

#### Scenario: Events that change no table

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of the six of those events that a host writes to a store of `local`, and the test `a_signed_move_that_the_sync_brings` has weir's fake cloud write the examples of `v9.MoveSigned`, which the cloud alone writes, to a store of a drive that syncs with it
- **THEN** the store takes each, and gives the places, offers and moves it gave before them

### Requirement: The tables take a place of the older forms through its next acts

The profile SHALL give the fold's place after each later event of a place whose launch is `v1.PlaceLaunched` and whose first run is `v1.StageStarted`: that run's end, a change of priority, a wait for room, the next run as `v8.StageStarted`, and the place's end.

#### Scenario: A place of the older forms through its next acts

- **WHEN** the test `a_place_of_the_older_forms_takes_its_next_acts` commits those events one by one to a store of `local`
- **THEN** after each the profile gives the fold's place, and at the end the place holds no launch stream, the priority changed, one wait ended, runs 1 and 2 of its stage, and its end

### Requirement: The profile reads each event it selects by its generated name

The profile SHALL take the name of each event that it selects from the store's log, a live control's ask and its answer, a delivery's four events, a launch's offer, a take and a decline, and a place's launch, from the event's generated type, never from a string it spells. A test SHALL hold each of its selections, with the versions it passes over, to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The profile's selections held to the definition

- **WHEN** the unit test `the_profiles_selections_are_held_to_the_definition` reads the profile's selections and checks each as read, with version 9's four events of a delivery, `v7.LaunchOffered`, `v9.LaunchOffered` and `v9.PlaceLaunched` passed over
- **THEN** they are `v1.LiveControlAsked`; `v1.LiveControlAnswered`; `v4.Delivery`, `v4.Handover`, `v4.Confirmation` and `v4.Known`; `v1.LaunchOffered`, `v1.LeaseTaken` and `v5.LaunchDeclined`; and `v1.PlaceLaunched`, `v3.PlaceLaunched` and `v10.PlaceLaunched`; and the check names nothing of any

## REMOVED Requirements

### Requirement: Each event is checked against its schema before a commit

**Reason**: weir's commit alone checks an event, and flume holds no second check.

**Migration**: The requirement "The store's commit alone checks an event" of place-decisions.

### Requirement: The profile reads its delivery events in its settled order

**Reason**: An end is read from its commit, before the cloud confirms it.

**Migration**: The requirement "The profile reads its delivery events from their commit".
