# drive-store-profile Specification

## Purpose
The drive store seam through LiveStore's Rust client: a drive's store in a folder of the host's data directory or state directory, its events kept by LiveStore's leader with no sync backend, its tables built from the events, and one leader at a time.

## Requirements

### Requirement: A drive's store is a folder of the host's data directory or state directory

The profile SHALL take flume's store of a drive as weir-resident opens it, in `stores/flume_<drive>/` of flume's data folder where only the host holds it, else of its state folder (`a-history-that-only-its-host-holds-lives-in-the-data-folder`). It SHALL give the opening the attachment it is given and choose no backend itself (`a-tool-opens-its-store-for-a-drive-through-weir-resident`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: The store's folder

- **WHEN** the test `a_drives_store_is_a_folder_with_no_backend` opens flume's store of `local` through `profiles::drive_store` in the kit's folders with no attachment, commits one event through the profile, and ends the store
- **THEN** `stores/flume_local/` of the data folder holds LiveStore's event log and state, and the store has no backend

#### Scenario: An attached drive's store

- **WHEN** the test `an_attached_drives_store_syncs_at_its_files_origin` opens flume's store of a drive through `profiles::drive_store` in the kit's folders, with a scratch `host.toml` that names the drive, with flume's store among its stores, at an origin where nothing answers and a key store in memory that holds no key, and commits one event
- **THEN** `stores/flume_<drive>/` of the state folder holds the event, the store's backend is the cloud at the file's origin, and the commit returns with no network

### Requirement: The drive store scenarios pass over the profile

The profile SHALL pass every scenario of the drive store seam in the conformance suite, over a scratch state directory (`one-conformance-suite-holds-every-profile-to-flumes-contracts`).

#### Scenario: The seam's scenarios

- **WHEN** the drive store scenarios run against the profile
- **THEN** each passes

### Requirement: The store keeps its events across an opening

A store opened again over the same folder SHALL give the places that its events made before.

#### Scenario: Opened again

- **WHEN** the test `a_store_opened_again_keeps_its_places` commits a place's events through the profile, ends the store, and opens the same folder again in the kit
- **THEN** `places` gives the same place

### Requirement: One leader at a time

The store SHALL be held by one leader while it is open: an opening of a folder whose lock another holds SHALL be refused, naming the folder, as weir-resident refuses it.

#### Scenario: A second leader

- **WHEN** the test `a_second_leader_is_refused` asks a second opening of the folder while the first holds it
- **THEN** the second is refused, naming the folder, and the profile over the first still commits

### Requirement: The tables are what the events mean

The places that the profile gives SHALL equal the places that flume's fold of the same events gives, for every event of version 1. What the profile gives of a place SHALL hold its launch's facts and its end, each run and each end of a run, each question once by its key, with its id, its time, its words now, its moves now, its last hold and when it ended, and its answer, and each move with its answer. The store SHALL keep a place after its end.

#### Scenario: Each event of a place

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event of a place, in an order the fold reads, through the profile and through the fold, a hold's end and a change of words among them
- **THEN** the profile's `places` equals the fold's, and an answer of a question the store never asked is refused, naming the question

### Requirement: The store's task is flume host's

The store's end SHALL run on flume host's tracker, under a child of its stop token. Once that token is cancelled, the store SHALL shut, and SHALL let its lock go only once LiveStore lets its databases go (`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`). The profile's tests SHALL run through weir-resident's kit (`weir-residents-kit-makes-a-unit-test-the-easy-test`).

#### Scenario: The token ends the task

- **WHEN** the test `the_store_ends_with_its_token_and_lets_its_lock_go` commits a place through the profile, then stops the tasks the store was opened on as flume host's stop does, cancelling their token and waiting on each of their tasks
- **THEN** a call on the profile answers that the store is shut, and the store opens again over the same folder with the place

### Requirement: The profile reads one place

The profile SHALL give one place's facts by its id, as `places` gives that place, or none where the store does not hold it.

#### Scenario: One place

- **WHEN** the test `a_place_reads_as_places_gives_it` commits two places' launches through the profile and reads each by its id, and an id it does not hold
- **THEN** each read equals that place in `places`, and the id it does not hold reads as none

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

### Requirement: The profile gives the moves with no answer, and a wait on them

The profile SHALL give each move that its store holds with no answer, in order of its id, and a wait through weir-resident on those moves, which a commit that changes them wakes, whether flume committed it or the store's sync brought it, and which wakes again once the store's log holds a move that its tables showed before (`a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`).

#### Scenario: A move committed and answered

- **WHEN** the test `a_move_committed_wakes_the_wait_on_the_moves` opens flume's store through the profile in weir-resident's kit, takes the wait on the moves, and commits a place's launch and a `MoveMade` to the open store, and then the move's `MoveAnswered`
- **THEN** the wait wakes after the move and the profile gives it as a move with no answer, and the wait wakes after its answer and the profile gives no move

### Requirement: The store opens as the cloud speaks it

The profile SHALL open flume's store of each drive with the store as the cloud speaks it: each version of the pinned set and the makers, as flume-events gives them, and its generated check. weir-resident's commit SHALL then refuse the whole commit, before LiveStore takes any event, where an event is past one sync message's size, of a version the pinned set lacks, or names as its maker another than the host that `host.toml` attaches (`a-refused-push-waits-on-its-copy-and-is-shown`).

#### Scenario: A move made by another on an attached drive

- **WHEN** the test `a_move_made_by_another_is_refused_at_the_commit` opens flume's store of a drive through `profiles::drive_store` with a scratch `host.toml` that attaches the drive as the host `hst-21fe31dfa154a261626bf854046fd227`, commits a place's launch and a question of it, and then a `v1.MoveMade` on that question whose `by` names a member
- **THEN** the store's backend is the cloud at the file's origin as that host, the last commit is refused naming `v1.MoveMade` and `by`, and the store holds no move

#### Scenario: A store with no backend checks no maker

- **WHEN** the test `a_move_committed_wakes_the_wait_on_the_moves` commits a place's launch and a `v1.MoveMade` whose `by` names a member to flume's store of `local`, which has no backend
- **THEN** the store takes the move, and the wait on the moves wakes

### Requirement: The profile gives its store's sync as weir-resident answers it

The profile SHALL give its store's sync from weir-resident's health of the open store, read at the ask with no call to the network: none for a store with no backend, and otherwise each part of the health as weir-resident gives it, the last error's time as RFC 3339 text in UTC (`a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`, proposed).

#### Scenario: Each part of weir's health

- **WHEN** the unit test `the_sync_is_weirs_health_part_by_part` reads, as the profile reads it, weir-resident's health of a store with no backend, and its health of a store whose backend is the cloud, connected, with 2 events that wait, a last error at 2026-12-07T10:00:00Z and a token refusal
- **THEN** the first sync is none, and the second is the cloud's with each part, its last error at `2026-12-07T10:00:00Z`

#### Scenario: An attached drive's store that reaches no cloud

- **WHEN** the test `an_attached_drives_store_gives_its_sync` opens flume's store of a drive through `profiles::drive_store` in the kit's state folder, with a scratch `host.toml` that names the drive at an origin where nothing answers and a key store in memory that holds no key, commits one event, and reads the store's sync until it holds a last error
- **THEN** the sync is the cloud's, not connected, with 1 event that waits, a last error with words, and no token refusal

### Requirement: The tables give what version 3's events mean

The places that the profile's tables give SHALL equal the fold's for the events of version 3: a place SHALL have its stream, its launch's priority and its priority now, each wait for room SHALL have its stage, begin and end, and a place's end SHALL end its waits that stand open (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: Each event of version 3

- **WHEN** the test `the_tables_give_what_the_events_mean` commits, through the profile and through the fold, the examples of each event of a place, versions 3's and 8's among them, then a change of priority, the begin of two waits, the end of one, and the place's end
- **THEN** the profile's `places` equals the fold's, giving the place's stream, its priority now, the first wait ended at its own end's time and the second at the place's end's time

### Requirement: The profile takes version 4's events into no table

The profile SHALL take each event of version 4 into its event log and into no table, so the places that its tables give are the fold's whatever delivery events the store holds (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A place beside its deliveries

- **WHEN** the test `the_tables_give_what_the_events_mean` commits a place's events and the examples of each event of version 4 through the profile opened speaking every version and through the fold
- **THEN** the profile's `places` equals the fold's

### Requirement: The profile gives the live controls in the store's settled order

The profile SHALL give each live control that its store holds, each with every host's answer of it. It SHALL read the controls from the store's log of every writer in the store's settled order: those the cloud confirmed, up to the upstream head, where the store has a backend, and the whole log where it has none. It SHALL read the answers from the whole log, the host's own unconfirmed answers among them.

#### Scenario: Controls and their answers

- **WHEN** the test `the_profile_gives_the_live_controls_in_settled_order` opens a store of `local` speaking every version, commits a `pause` `ctl-1`, a `reprioritise` `ctl-2`, an answer of `ctl-1` naming `hst-a` and one naming no host
- **THEN** the profile gives `ctl-1` and then `ctl-2`, `ctl-1` with its two answers and `ctl-2` with none

### Requirement: The profile gives a wait on the live controls

The profile SHALL give a wait through weir-resident on the controls of its store that a host has not answered, which a commit that changes them wakes, whether flume committed it or the store's sync brought it, and which wakes again once the order that the profile reads them in holds an ask that the store's tables showed before: at the log's write, or at the cloud's word where the store has a backend (`a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`).

#### Scenario: A control committed and answered

- **WHEN** the test `a_control_committed_wakes_the_wait_on_the_controls` opens flume's store through the profile in weir-resident's kit, takes the wait on the controls that no host named `hst-a` answered, and commits a `pause` to the open store, then its answer naming `hst-b`, then its answer naming `hst-a`
- **THEN** the wait wakes after the control and gives it, gives it still after the answer of `hst-b`, and gives none after the answer of `hst-a`

#### Scenario: An ask that the tables show before the log

- **WHEN** the unit test `an_ask_the_log_takes_after_the_tables_wakes_its_wait` writes the launch of a place, a control, a move of that place and a request to merge to the store's session, marks each wait seen and reads the controls before the store's leader writes the log, and then polls each wait once after the leader wrote it
- **THEN** the read gives no control, each wait is awake at that one poll, and the next read gives the control

#### Scenario: A control that the cloud confirms later

- **WHEN** the unit test `a_control_the_cloud_confirms_later_wakes_the_wait` asks a control in an attached drive's store while the fake cloud holds its push, marks the wait seen, and lets the push go
- **THEN** the profile gives no control before the cloud confirms it, and the wait is awake at one poll after it does

### Requirement: The profile's commit holds a control's answer against the store

The profile SHALL hold each `LiveControlAnswered` of a commit against the controls of its whole log, as the guard of a repeated commit says, under the profile's lock, so two commits at once never take one answer twice.

#### Scenario: An answer committed twice

- **WHEN** the test `a_repeated_answer_of_a_control_commits_nothing` commits a `pause` through the profile, then its answer done naming `hst-a`, then its answer not done naming `hst-a`, then a `reprioritise` with its answer done and an answer of it naming `hst-b`
- **THEN** the store's event log holds one answer of the pause and one of the reprioritise, and the profile gives the pause answered done by `hst-a`

### Requirement: The tables hold each live control and its answers

The profile's tables SHALL hold each live control by its id, with its act and its time, and each answer of it by the control and the host, with whether it was done, its words and its time. A live control SHALL change no place but by a move: its first answer, where done, SHALL set the place's stream now, the launch's stream kept beside it, as the fold does (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A place with a move answered not done

- **WHEN** the test `the_tables_give_what_the_events_mean` commits, through the profile and through the fold, a place's `v3.PlaceLaunched` in `work`, and a `move` of it to `personal` answered not done
- **THEN** the profile's `places` equals the fold's, giving the place its launch's stream `work`

#### Scenario: A place with a move answered done

- **WHEN** the same test then commits, through the profile and through the fold, a second `move` of the place to `personal` answered done
- **THEN** the profile's `places` equals the fold's, giving the place the stream `personal` and its launch's stream `work`

### Requirement: The profile reads each launch's offers, takes and declines in its settled order

The profile SHALL give each launch's offers, takes and declines from LiveStore's stream of the store's events, of every writer: those the cloud confirmed where the store has a backend, in their order there, and every event of its log where it has none. It SHALL give no event of the host's that waits for the cloud to confirm it (`one-host-at-a-time-holds-a-launchs-numbered-lease`).

#### Scenario: Offers, takes and declines of a store of local

- **WHEN** the test `the_profile_reads_offers_takes_and_declines_in_settled_order` opens a store of `local` speaking every version, brings planning's offer at lease 1, another host's take of it and an offer at lease 2 as its sync would, commits the host's own decline of lease 2, and reads the offers
- **THEN** the launch's newest lease is 2 with its expiry, lease 1 holds the other host's take, and lease 2 holds the host's decline with its reason and words

#### Scenario: Read again after an opening

- **WHEN** the same store is shut, opened again and its offers read
- **THEN** they are the same

### Requirement: The profile takes a decline into no table

The profile SHALL take `v5.LaunchDeclined` and `v10.LaunchDeclined` into its event log and into no table, so the places that its tables give are the fold's whatever declines the store holds (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A place beside a decline

- **WHEN** the test `the_tables_give_what_the_events_mean` commits a place's events and the examples of `v5.LaunchDeclined` through the profile opened speaking every version and through the fold
- **THEN** the profile's `places` equals the fold's

### Requirement: The leases table keeps the first take of each lease

The profile's `leases` table SHALL hold, for each launch's numbered lease, the first take of it in the order the store materializes its log, and a later take of the same lease SHALL change no row, so the table names the holder that the fold's first take and the cloud's broker name (`a-lease-goes-to-the-first-take-in-the-stores-order`, `one-host-at-a-time-holds-a-launchs-numbered-lease`).

#### Scenario: Two takes of one lease in a store of local

- **WHEN** the test `the_leases_table_keeps_the_first_take_of_each_lease` opens a store of `local` speaking every version, brings planning's offer at lease 1 and another host's take of it as its sync would, commits the host's own take of lease 1, and reads the rows that the wait on the store's offers follows
- **THEN** the lease's one row names the other host's place and host

#### Scenario: Two takes read again after an opening

- **WHEN** the same store is shut, opened again and the wait's rows read
- **THEN** they are the same

### Requirement: The profile reads its launch and end events in its settled order

The profile SHALL give the `PlaceLaunched` and `PlaceEnded` events of every writer of its store after a number, each with its number in the store's settled order, from LiveStore's stream of the store's events: those the cloud confirmed where the store has a backend, and every event of its log where it has none (`a-reader-keeps-its-own-position`).

#### Scenario: Launch and end events of a store of local

- **WHEN** the test `the_profile_reads_its_launch_and_end_events_after_a_number` opens a store of `local`, commits a place's `v1.PlaceLaunched`, a `v4.Delivery`, the place's end and a second place's `v3.PlaceLaunched`, then reads the launch and end events after 0 and after the end's number
- **THEN** the first read gives the two launches and the end, each with a number, the numbers rising, and no delivery; the second gives the second place's launch alone

#### Scenario: Read again after an opening

- **WHEN** the same store is shut, opened again and read after 0
- **THEN** it gives the same three events with the same numbers

### Requirement: The profile reads each event it selects by its generated name

The profile SHALL take the name of each event that it selects from the store's log, a live control's ask and its answer, a request to merge, its cancel and its status, a delivery's four events, a launch's offer, a take and a decline, and a place's launch, from the event's generated type, never from a string it spells. A test SHALL hold each selection, with the versions it passes over, to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The profile's selections held to the definition

- **WHEN** the unit test `the_profiles_selections_are_held_to_the_definition` reads the profile's selections and checks each as read, with version 9's four events of a delivery and `v9.PlaceLaunched` passed over
- **THEN** they are `v1.LiveControlAsked`; `v1.LiveControlAnswered`; `v9.MergeRequested` and `v9.MergeCancelRequested`; `v9.MergeStatusChanged`; `v4.Delivery`, `v4.Handover`, `v4.Confirmation` and `v4.Known`; `v1.LaunchOffered`, `v7.LaunchOffered`, `v9.LaunchOffered`, `v10.LaunchOffered`, `v1.LeaseTaken`, `v5.LaunchDeclined` and `v10.LaunchDeclined`; and `v1.PlaceLaunched`, `v3.PlaceLaunched` and `v10.PlaceLaunched`; and the check names nothing of any

### Requirement: The profile's tests search the store's log by generated names

Each test of the profile that searches the store's event log for an event's name SHALL take the name from the event's generated type, and one test SHALL hold the names searched to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The names searched held to the definition

- **WHEN** the test `the_logs_searches_are_held_to_the_definition` checks the names that the profile's tests search the event log for as read, with `v1.PlaceLaunched`, `v9.PlaceLaunched`, `v10.PlaceLaunched` and `v10.StageEnded` passed over, since those tests commit version 3's launch and the ends of versions 1 and 2
- **THEN** the names searched are `v3.PlaceLaunched`, `v1.StageEnded`, `v2.StageEnded`, `v1.MoveAnswered` and `v1.LiveControlAnswered`, and the check names nothing

### Requirement: The profile opens each store speaking every version of the pinned set

The profile SHALL open each drive's store, flume host's and a test's alike, speaking every version that flume-events gives, with one check and one list of makers. Its `speaks` SHALL answer those versions (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as it opens

- **WHEN** the test `the_drive_store_profile_passes_the_drive_store_scenarios` opens a store of `local` through `profiles::drive_store`
- **THEN** it speaks versions 1 to 10, and takes a `v3.PlaceLaunched`, a `v4.Delivery`, a `v10.LaunchDeclined` and a `v8.StageStarted`

### Requirement: The store takes each event of the pinned set

The profile SHALL register every event that flume-events names with its store, so a store meets no event of its own pinned set as unknown. An event that changes no place, offer or move SHALL be taken and SHALL change none: `v6.ReadingTaken`, `v9.MoveSigned` and version 9's four events of a delivery among them.

#### Scenario: Each event registered

- **WHEN** the unit test `the_store_registers_each_event_of_the_definition` compares the events that the store's schema holds with the names that flume-events gives
- **THEN** they are the same

#### Scenario: Events that change no table

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of `v6.ReadingTaken` and version 9's four events of a delivery to a store of `local`, and the test `a_signed_move_that_the_sync_brings` has weir's fake cloud write the examples of `v9.MoveSigned`, which the cloud alone writes, to a store of a drive that syncs with it
- **THEN** the store takes each, and gives the places, offers and moves it gave before them

### Requirement: An offer that does not read is given apart

The profile SHALL give each settled offer, take and decline that does not read apart, with why, so that it holds back neither the other offers nor a commit of a take or a decline.

#### Scenario: A refused offer in the log

- **WHEN** the unit test `an_offer_that_its_schema_refuses_holds_up_no_other` brings an offer that its version's schema refuses into a store beside two good ones, and flume host takes the good ones
- **THEN** the store gives the two good offers, takes their takes, and gives the refused one apart until a good offer of its launch follows it

### Requirement: An offer of version 7 is an offer as one of version 1 is

The profile SHALL give a `v7.LaunchOffered` as it gives a `v1.LaunchOffered`, in its launch's one row and one fold, and with its parameters byte for byte (`a-launch-carries-parameters-that-flume-never-reads`). It SHALL give one that was written before the store opened as it gives one after.

#### Scenario: An offer of version 7

- **WHEN** the test `an_offer_of_version_7_is_given_with_its_parameters` commits `v1.LaunchOffered` at lease 1 and `v7.LaunchOffered` of the same launch at lease 2 to a store of `local`, shuts it and opens it again
- **THEN** the wait on the offers follows one row, of lease 2, and the store gives one launch, at lease 2, with the parameters the offer holds

### Requirement: An offer of version 9 is an offer as the older forms are

The profile SHALL give a `v9.LaunchOffered` as it gives the two older forms, in its launch's one row and one fold, with its parameters, its planned work and its saved commit.

#### Scenario: An offer of version 9

- **WHEN** the test `an_offer_of_version_9_is_given_with_its_planned_work` commits `v1.LaunchOffered` at lease 1 and `v9.LaunchOffered` of the same launch at lease 2 to a store of `local`, shuts it and opens it again
- **THEN** the wait on the offers follows one row, of lease 2, and the store gives one launch, at lease 2, with the planned work that the offer names

### Requirement: A store of the older versions reads by their names

An event of versions 1 to 9 SHALL keep the name that it has there, such as `v3.RoomWaitBegan`, and a store that holds such events SHALL give what they mean.

#### Scenario: A store of version 9's names

- **WHEN** the test `a_store_of_version_9_with_the_older_names_still_reads` commits a `v3.PlaceLaunched`, two `v3.RoomWaitBegan`, a `v3.RoomWaitEnded`, a `v9.LaunchOffered` and a `v5.LaunchDeclined` to a store of `local`, shuts it and opens it again
- **THEN** the store gives the place with one wait ended and one open, and the launch's offer with the decline

### Requirement: The tables take a place of the older forms through its next acts

The profile SHALL give the fold's place after each later event of a place whose launch is `v1.PlaceLaunched` and whose first run is `v1.StageStarted`: that run's end, a change of priority, a wait for room, the next run as `v8.StageStarted`, and the place's end.

#### Scenario: A place of the older forms through its next acts

- **WHEN** the test `a_place_of_the_older_forms_takes_its_next_acts` commits those events one by one to a store of `local`
- **THEN** after each the profile gives the fold's place, and at the end the place holds no launch stream, the priority changed, one wait ended, runs 1 and 2 of its stage, and its end

### Requirement: The profile reads its delivery events from their commit

The profile SHALL give the delivery events that its copy of the store holds after a number, each with its number, and with them the number up to which the store's order is settled. An event of this host's that the cloud has not confirmed SHALL be among them, after the settled ones, in the order written, and the read SHALL ask the cloud nothing (`a-reader-keeps-its-own-position`).

#### Scenario: Delivery events of a store of local

- **WHEN** the test `the_profile_reads_its_delivery_events_after_a_number` opens a store of `local`, commits a place's launch, a `v4.Delivery`, the place's end and a `v4.Confirmation`, then reads the delivery events after 0 and after the delivery's number
- **THEN** the first read gives the delivery and the confirmation, each with a number, the confirmation's greater, and no event of a place; the second gives the confirmation alone

#### Scenario: Read again after an opening

- **WHEN** the same store is shut, opened again and read after 0
- **THEN** it gives the same two events with the same numbers

### Requirement: The profile gives the requests to merge in the store's settled order

The profile SHALL read each `v9.MergeRequested` and `v9.MergeCancelRequested` from its store's log up to the upstream head that the cloud confirmed, where the store has a backend, and from the whole log where it has none. It SHALL read each `v9.MergeStatusChanged` from the whole log, and give all three to the fold in the store's order.

#### Scenario: A request, a status and a request again

- **WHEN** the test `the_profile_gives_the_merge_requests_in_the_stores_order` commits to a store of `local` request 1, its status `blocked`, and request 1 again at another head
- **THEN** the profile gives one request, open, at the second head, with its one status

### Requirement: The profile gives a wait on the open requests to merge

The profile SHALL give a wait through weir-resident on the requests of its store that are open, which a commit that changes them wakes, whether flume committed it or the store's sync brought it, and which wakes again once the order that the profile reads them in holds an ask that the store's tables showed before: at the log's write, or at the cloud's word where the store has a backend (`a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`).

#### Scenario: A request asked, answered and canceled

- **WHEN** the test `a_merge_request_committed_wakes_the_wait_on_them` takes the wait on a store in weir-resident's kit, and commits request 1, its status `queued`, its cancel and its status `canceled`
- **THEN** the wait wakes after each before its minute, and gives the request, none, the request and none

### Requirement: The profile's commit holds a request's status against the store

The profile SHALL hold each `v9.MergeStatusChanged` of a commit against the requests of its whole log, as the drive store's guard says, under the profile's lock, so two commits at once never take one status twice.

#### Scenario: A status committed twice

- **WHEN** the test `a_repeated_status_of_a_merge_request_commits_nothing` commits request 1 and its status `queued`, and then that status again with a later time
- **THEN** the second commit takes nothing, and the profile gives the request one status

### Requirement: The profile keeps the checked events that have their place for good

While a store is open, the profile SHALL keep each event that it read and checked and that has its place in the store's order for good. Every read of the store SHALL share them, and SHALL read and check only the events after them. A store that shuts and opens again SHALL be read from its start (`a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: Reads of a store with no backend

- **WHEN** the test `a_store_is_read_once_while_it_is_open` commits the events of 20 places to a store of `local`, reads every place, its events, the offers, the live controls and the deliveries twice, commits one event and reads them again
- **THEN** the first pass reads and checks each event of the log once, the second reads no row, the third reads the one new row, and each pass gives what a value that kept nothing gives

#### Scenario: The store opened again

- **WHEN** the same store is shut, opened again and read
- **THEN** each event is read and checked once more, and the reads give the same

### Requirement: The border is read before the events

The profile SHALL keep an event only up to the border, the head that the store's object confirmed, and in a store with no backend every event that it read. It SHALL read the border before the events. It SHALL give the events after the border too, and read them anew once the log moved. The border SHALL be a number of the store's log, never of a table's row (`a-reader-keeps-its-own-position`).

#### Scenario: Another computer's event comes first

- **WHEN** the test `a_read_with_a_cloud_gives_what_a_read_from_nothing_gives` commits a place's event to a store that syncs with weir's fake cloud, which holds the push, reads the place, has the cloud write another computer's event of that place, and reads again before and after the push is taken
- **THEN** each read equals the read of a value that kept nothing, the other computer's event stands before ours, and no event that waited for the cloud was kept at its earlier number

#### Scenario: A border that moves during a read

- **WHEN** the unit test `the_border_is_read_before_the_rows` has the cloud confirm an event between the profile's read of the border and its read of the log
- **THEN** that read gives the event and keeps it not, and the next read keeps it at its number

### Requirement: The kept events give each place the events of its tables

The profile SHALL give each place the events that the store's materializers keep for it, in the same order, an event that names its run alone among them.

#### Scenario: Each event of the definition

- **WHEN** the test `the_kept_events_are_those_of_the_tables` commits the examples of each event of a place and of the store of the host
- **THEN** the events that the profile gives of each place are those that the table of the places' events holds, in its order
