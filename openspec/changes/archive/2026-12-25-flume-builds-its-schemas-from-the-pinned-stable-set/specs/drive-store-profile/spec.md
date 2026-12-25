# Spec Delta

## REMOVED Requirements

### Requirement: The profile opens a store speaking the versions it is given

**Reason**: flume writes every version of the set it pins, so a test has no store of more versions to open.

**Migration**: `The profile opens each store speaking every version of the pinned set` states it.

## MODIFIED Requirements

### Requirement: The store opens as the cloud speaks it

The profile SHALL open flume's store of each drive with the store as the cloud speaks it: each version of the pinned set and the makers, as flume-events gives them, and its generated check. weir-resident's commit SHALL then refuse the whole commit, before LiveStore takes any event, where an event is past one sync message's size, of a version the pinned set lacks, or names as its maker another than the host that `host.toml` attaches (`a-refused-push-waits-on-its-copy-and-is-shown`).

#### Scenario: A move made by another on an attached drive

- **WHEN** the test `a_move_made_by_another_is_refused_at_the_commit` opens flume's store of a drive through `profiles::drive_store` with a scratch `host.toml` that attaches the drive as the host `hst-21fe31dfa154a261626bf854046fd227`, commits a place's launch and a question of it, and then a `v1.MoveMade` on that question whose `by` names a member
- **THEN** the store's backend is the cloud at the file's origin as that host, the last commit is refused naming `v1.MoveMade` and `by`, and the store holds no move

#### Scenario: A store with no backend checks no maker

- **WHEN** the test `a_move_committed_wakes_the_wait_on_the_moves` commits a place's launch and a `v1.MoveMade` whose `by` names a member to flume's store of `local`, which has no backend
- **THEN** the store takes the move, and the wait on the moves wakes

### Requirement: The tables give what version 3's events mean

The places that the profile's tables give SHALL equal the fold's for the events of version 3: a place's row SHALL hold its stream, its launch's priority and its priority now, each wait for room SHALL be a row of its own with its place, stage, begin and end, and a place's end SHALL end its waits that stand open (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: Each event of version 3

- **WHEN** the test `the_tables_give_what_the_events_mean` commits, through the profile and through the fold, the examples of each event of a place, versions 3's and 8's among them, then a change of priority, the begin of two waits, the end of one, and the place's end
- **THEN** the profile's `places` equals the fold's, giving the place's stream, its priority now, the first wait ended at its own end's time and the second at the place's end's time

### Requirement: The profile reads its launch and end events in its settled order

The profile SHALL give the `PlaceLaunched` and `PlaceEnded` events of every writer of its store after a number, each with its number in the store's settled order, from LiveStore's stream of the store's events: those the cloud confirmed where the store has a backend, and every event of its log where it has none (`a-reader-keeps-its-own-position`).

#### Scenario: Launch and end events of a store of local

- **WHEN** the test `the_profile_reads_its_launch_and_end_events_after_a_number` opens a store of `local`, commits a place's `v1.PlaceLaunched`, a `v4.Delivery`, the place's end and a second place's `v3.PlaceLaunched`, then reads the launch and end events after 0 and after the end's number
- **THEN** the first read gives the two launches and the end, each with a number, the numbers rising, and no delivery; the second gives the second place's launch alone

#### Scenario: Read again after an opening

- **WHEN** the same store is shut, opened again and read after 0
- **THEN** it gives the same three events with the same numbers

### Requirement: The profile reads each event it selects by its generated name

The profile SHALL take the name of each event that it selects from the store's log, a live control's ask and its answer, a delivery's four events, and a launch's offer, a take and a decline, from the event's generated type, never from a string it spells. A test SHALL hold each of its selections, with the versions it passes over, to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The profile's selections held to the definition

- **WHEN** the unit test `the_profiles_selections_are_held_to_the_definition` reads the profile's selections and checks each as read, with version 9's four events of a delivery and `v7.LaunchOffered` passed over
- **THEN** they are `v1.LiveControlAsked`; `v1.LiveControlAnswered`; `v4.Delivery`, `v4.Handover`, `v4.Confirmation` and `v4.Known`; and `v1.LaunchOffered`, `v1.LeaseTaken` and `v5.LaunchDeclined`; and the check names nothing of any

### Requirement: The profile's tests search the store's log by generated names

Each test of the profile that searches the store's event log for an event's name SHALL take the name from the event's generated type, and one test SHALL hold the names searched to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The names searched held to the definition

- **WHEN** the test `the_logs_searches_are_held_to_the_definition` checks the names that the profile's tests search the event log for as read, with `v1.PlaceLaunched` passed over, since those tests commit version 3's launch
- **THEN** the names searched are `v3.PlaceLaunched`, `v1.StageEnded`, `v2.StageEnded`, `v1.MoveAnswered` and `v1.LiveControlAnswered`, and the check names nothing

## ADDED Requirements

### Requirement: The profile opens each store speaking every version of the pinned set

The profile SHALL open each drive's store, flume host's and a test's alike, speaking every version that flume-events gives, with one check and one list of makers. Its `speaks` SHALL answer those versions (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as it opens

- **WHEN** the test `the_drive_store_profile_passes_the_drive_store_scenarios` opens a store of `local` through `profiles::drive_store`
- **THEN** it speaks versions 1 to 9 and not 10, and takes a `v3.PlaceLaunched`, a `v4.Delivery`, a `v5.LaunchDeclined` and a `v8.StageStarted`

### Requirement: The store takes each event of the pinned set

The profile SHALL register every event that flume-events names with its store, so a store meets no event of its own pinned set as unknown. An event that changes no table of flume's SHALL be taken and SHALL write no table: `v6.ReadingTaken`, `v7.LaunchOffered`, `v9.MoveSigned` and version 9's four events of a delivery among them.

#### Scenario: Each event registered

- **WHEN** the unit test `the_store_registers_each_event_of_the_definition` compares the events that the store's schema holds with the names that flume-events gives
- **THEN** they are the same

#### Scenario: Events that change no table

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of those seven events to a store of `local`
- **THEN** the store takes each, and gives the places, offers and moves it gave before them

### Requirement: The tables take a place of the older forms through its next acts

The profile's tables SHALL give the fold's place after each later event of a place whose launch is `v1.PlaceLaunched` and whose first run is `v1.StageStarted`: that run's end, a change of priority, a wait for room, the next run as `v8.StageStarted`, and the place's end.

#### Scenario: A place of the older forms through its next acts

- **WHEN** the test `a_place_of_the_older_forms_takes_its_next_acts` commits those events one by one to a store of `local`
- **THEN** after each the tables give the fold's place, and at the end the place holds no launch stream, the priority changed, one wait ended, runs 1 and 2 of its stage, and its end
