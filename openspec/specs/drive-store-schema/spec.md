# drive-store-schema Specification

## Purpose
flume's store's schema: the public JSON Schema of the events of flume's store for a drive, one folder for each version in weir's form, each event with its one permission, and the Rust that weir's generator writes from it, held alike by a test.

## Requirements

### Requirement: flume's store's schema is one folder in weir's form

The schema of flume's store SHALL be `stores/flume/` of the copy of `boomdrivedev/schemas` that flume's devenv shell pins, the folder `FLUME_PUBLISHED_SCHEMAS` names: one folder for each version, in the form that weir reads. weir SHALL read it with no refusal. flume SHALL hold no schema folder of the store's own, and SHALL read no version's mark (`a-tool-builds-each-schema-only-from-its-pinned-set`, `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`).

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads the pinned copy's `stores/flume/` through `weir_schema`
- **THEN** weir refuses nothing, and reads versions 1 to 10

#### Scenario: No schema folder of flume's own

- **WHEN** the test `the_crate_holds_no_schema_of_its_own` reads `crates/flume-events/`
- **THEN** it holds no `schema/` folder and no file whose name ends `.schema.json`

### Requirement: The Rust is what weir's generator writes from the schema

`crates/flume-events/src/generated/` SHALL hold the Rust that `weir schema gen` writes from the pinned copy's `stores/flume/`, byte for byte, at the revision of weir that flume's other weir crates take. `events:schema-generated`, tagged `check-static`, SHALL fail naming each file that differs, is missing or names no version, and naming `FLUME_PUBLISHED_SCHEMAS` where it is unset. It SHALL reach no network, run no test and write nothing (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Alike

- **WHEN** `events:schema-generated` runs `weir_schema::check` with the pinned copy's `stores/flume/` and the Rust folder, and the test `the_generated_rust_is_what_weir_writes` runs the same check
- **THEN** each finds no difference, and the task passes

#### Scenario: A file changed by hand

- **WHEN** one byte of `src/generated/v1.rs` differs from what weir writes
- **THEN** the check names `v1.rs` alone, so `events:schema-generated` fails naming it, and the test fails

#### Scenario: The check in the gate's sandbox

- **WHEN** `events:schema-generated` runs under `sluice exec`, in the gate's sandbox, whose network reaches localhost alone
- **THEN** it reports that `src/generated/` is what weir writes from the schema, runs no test, and leaves the tree as it was

#### Scenario: No pinned copy named

- **WHEN** the test `the_check_names_the_variable_where_it_is_unset` runs the check of `examples/schema-generated` with `FLUME_PUBLISHED_SCHEMAS` given as unset, and then as empty
- **THEN** each fails naming `FLUME_PUBLISHED_SCHEMAS` and the devenv shell, and checks nothing

### Requirement: Version 1 holds a place's events

Version 1 SHALL hold `PlaceLaunched`, `PlaceEnded`, `StageStarted`, `StageEnded`, `QuestionAsked`, `QuestionAnswered`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged` and `QuestionMovesChanged`, each naming the permission `boomdrive.host.report` and carrying `lease`, a launch's id with a lease's number of at least 1, or null. Each but `StageEnded` SHALL carry `place`, a place's id of 32 hexadecimal digits. `StageEnded` SHALL name its run by `run_id`.

#### Scenario: A place's events and their permission

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** each of the ten events is there, each names `boomdrive.host.report` and requires `lease`, each but `StageEnded` requires `place`, `StageEnded` requires `run_id`, and none of `PlacePhaseChanged`, `PlaceRemoved`, `StageChanged` and `EndRecorded` is there

### Requirement: Version 1 holds a launch's offer and lease and a live control

Version 1 SHALL hold `LaunchOffered`, naming `boomdrive.launch.offer`, with the launch's id, the lease's number and its expiry; `LeaseTaken`, naming `boomdrive.host.report`, with the launch, the lease's number and the place; `LiveControlAsked`, naming `boomdrive.hosts.manage`; and `LiveControlAnswered`, naming `boomdrive.host.report`.

#### Scenario: The other events and their permissions

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** `LaunchOffered` names `boomdrive.launch.offer` and requires `launch`, `lease` and `expires_at`; `LeaseTaken` names `boomdrive.host.report`; `LiveControlAsked` names `boomdrive.hosts.manage`; and `LiveControlAnswered` names `boomdrive.host.report`

### Requirement: A live control is one act of five

`LiveControlAsked` SHALL carry the control's id and one act, tagged by `act`: `pause`, `resume` or `drain` a stream by its name, `reprioritise` a place to a priority, or `move` a place's agent to a stream.

#### Scenario: An act that is none of the five

- **WHEN** an instance of `LiveControlAsked` names the act `restart` and is checked against its JSON Schema
- **THEN** the schema refuses it

### Requirement: No event carries a path or a repository's content

No event of the schema SHALL carry a path on the host, a file of a repository, a prompt or a terminal's bytes. A repository SHALL be named by its `owner/name` alone (`a-tools-store-holds-no-repository-content`).

#### Scenario: A repository by its name

- **WHEN** an instance of `PlaceLaunched` names its repository `/Users/a/atlas`
- **THEN** the schema refuses it, and `madswan/atlas` is taken

### Requirement: Each example reads through its type and its schema

Each event's file SHALL give at least one example. Each example SHALL pass its JSON Schema, and SHALL read through the event's generated Rust type and write back as the same JSON.

#### Scenario: Each example

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs
- **THEN** each event gives an example, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

### Requirement: The events are one enum with their names

`flume-events` SHALL give the `Event` that weir's generator writes, one value for each event of each version, which gives the event's name, `v<N>.<Name>`, its version and its arguments, and which reads back from a name and its arguments only once they pass their version's check. A name that is no event's SHALL be refused, naming it, and so SHALL arguments that the version refuses. flume-events SHALL write no list of its events (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: An event round trips by its name

- **WHEN** the test `each_event_reads_back_from_its_name_and_its_json` writes each example as a name and its arguments and reads it back
- **THEN** each reads back as the same event, `v2.StageEnded`, `v3.PlaceLaunched` and `v3.RoomWaitBegan` among them, with the version its name gives and a LiveStore input of its name and its arguments, and the names `v1.PlaceMoved`, `v2.PlaceLaunched` and `v3.StageEnded` are refused, named

#### Scenario: Arguments past a limit are refused at the read

- **WHEN** the test `an_event_past_its_schema_is_refused_at_its_read` reads a `v1.QuestionAsked` whose words are 8001 characters and a `v1.MoveMade` whose `made_at` is `soon`
- **THEN** the first is refused naming `v1.QuestionAsked`, `/words` and `maxLength`, the second naming `v1.MoveMade`, `/made_at` and `format`, and neither refusal holds the words or `soon`

### Requirement: PlaceLaunched holds the launch's facts alone

`PlaceLaunched` SHALL hold `place`, `lease`, `name`, `kind`, `repository`, `branch`, `base` and `launched_at`, and no other field. `kind` SHALL be the kind's identity as its source spells it, `repository` the repository's `owner/name` or null, and `launched_at` the launch's time in RFC 3339 (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A launch's facts

- **WHEN** the test `place_launched_holds_the_launchs_facts_alone` reads `PlaceLaunched`'s schema and holds its examples to it
- **THEN** it requires exactly those eight fields, each example passes, and an instance that adds `stream` is refused, and one that names its time `at` is refused

### Requirement: PlaceEnded holds the work's end

`PlaceEnded` SHALL hold `place`, `lease`, `outcome`, `commit` and `ended_at`, and no other field. `outcome` SHALL be one of `landed`, `dropped`, `done` and `refused`; `commit` the landed commit by its id, or null; and `ended_at` the time flume read or took the end.

#### Scenario: An end's facts

- **WHEN** the test `place_ended_holds_the_works_end` reads `PlaceEnded`'s schema and holds its examples to it
- **THEN** it requires exactly those five fields, each example passes, an instance whose outcome is `gone` is refused, and one that names its outcome `word` is refused

### Requirement: StageStarted holds a run's start

`StageStarted` SHALL hold `run_id`, `place`, `lease`, `stage`, `run` and `started_at`, and no other field. `run_id` SHALL be a UUID version 7 in its hyphenated lower-case form, `stage` the stage's name, `run` the run's number within its stage, at least 1, and `started_at` the time flume took the start (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A run's start

- **WHEN** the test `stage_started_holds_the_runs_start` reads `StageStarted`'s schema and holds its examples to it
- **THEN** it requires exactly those six fields, each example passes, an instance whose `run_id` is a UUID version 4 is refused, and one whose `run` is 0 is refused

### Requirement: StageEnded holds a run's end

`StageEnded` SHALL hold `run_id`, `lease`, `end`, `outcome` and `ended_at`, and no other field. `run_id` SHALL be the id of the run it ends, `end` the end's number within its run, at least 1, `outcome` one of `delivered`, `ended-short`, `finished`, `lost` and `never-begun`, and `ended_at` the time flume read the end (`each-leased-event-names-its-lease-and-each-act-runs-once`).

#### Scenario: A run's end

- **WHEN** the test `stage_ended_holds_the_runs_end` reads `StageEnded`'s schema and holds its examples to it
- **THEN** it requires exactly those five fields, each example passes, an instance whose outcome is `stuck` is refused, and one that names a `place` is refused

### Requirement: QuestionAsked holds a question's id, its time and its moves

`QuestionAsked` SHALL hold `id`, `place`, `lease`, `question`, `stage`, `words`, `addressee`, `asked_at` and `moves`, and no other field. `id` SHALL be a UUID version 7 in its hyphenated lower-case form, `asked_at` a time in RFC 3339, and `moves` the moves the question takes when asked, at most four of `answer`, `retry`, `hold` and `drop`, or none (`a-rail-item-is-ordered-by-its-questions-time-ordered-id`).

#### Scenario: A question's id, time and moves

- **WHEN** the test `question_asked_holds_its_id_its_time_and_its_moves` reads `QuestionAsked`'s schema and holds its examples to it
- **THEN** it requires exactly those nine fields, each example passes, an instance whose `id` is a UUID version 4 is refused, one whose `moves` hold `restart` is refused, and one whose `moves` are empty is taken

### Requirement: Each later act on a question names it by its id

`QuestionAnswered`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged` and `QuestionMovesChanged` SHALL each name their question by its id, and repeat none of its stage or addressee (`each-event-of-a-place-holds-its-own-facts`). `QuestionHeld` SHALL hold `place`, `lease`, `question`, `words` of 1 to 8,000 characters, `by` and `at`; `QuestionHoldEnded` `place`, `lease`, `question` and `at`; and `QuestionWordsChanged` the question's words now, of 1 to 8,000 characters, and `at`.

#### Scenario: A later event of a question

- **WHEN** the test `a_later_event_of_a_question_names_it_by_its_id` reads the five events' schemas and holds their examples to them
- **THEN** each requires exactly its fields, each example passes, an instance that names its question by a key is refused, one that holds a `stage`, an `addressee` or an `asked_at` is refused, a hold or a change of words whose words are empty, null or 8,001 characters is refused, a hold's end that holds `words` or `by` is refused, and a change of moves that holds `restart` is refused

### Requirement: Version 1 holds a member's move, its answer, and a question's later acts

Version 1 SHALL hold `MoveMade`, naming the permission `boomdrive.rail.answer`, and `MoveAnswered`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged` and `QuestionMovesChanged`, each naming `boomdrive.host.report`, each carrying `place` and `lease` (`a-members-move-on-a-places-question-is-an-event-in-flumes-store`).

#### Scenario: The events and their permissions

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** `MoveMade` names `boomdrive.rail.answer` and requires `id`, `place`, `lease` and `question`; `MoveAnswered` names `boomdrive.host.report` and requires `id`, `place` and `lease`; and `QuestionAnswered`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged` and `QuestionMovesChanged` name `boomdrive.host.report` and require `place`, `lease` and `question`

### Requirement: MoveMade holds a member's move

`MoveMade` SHALL hold `id`, `place`, `lease`, `question`, `move`, `words`, `by` and `made_at`, `answers` where the move answers a set by its parts, and no other field. `id` and `question` SHALL be UUIDs version 7, `move` one of `answer`, `retry`, `hold` and `drop`, `words` 1 to 8,000 characters or null, `by` the member's id in 1 to 200 characters, and `made_at` a time in RFC 3339.

#### Scenario: A member's move

- **WHEN** the test `move_made_holds_a_members_move` reads `MoveMade`'s schema and holds its examples to it
- **THEN** it requires exactly those eight fields and not `answers`, each example passes, and an instance whose words are empty, one whose words are 8,001 characters, one whose move is `resume`, and one whose `by` is empty are each refused

### Requirement: MoveAnswered holds flume's answer to a move

`MoveAnswered` SHALL hold `id`, `place`, `lease`, `done`, `words`, `host` and `at`, and no other field. `id` SHALL be the move's, `done` whether flume did the move, `words` what flume says of the move in at most 8,000 characters or null, `host` the host's own id for the store's drive in at most 200 characters or null, and `at` a time in RFC 3339.

#### Scenario: A move's answer

- **WHEN** the test `move_answered_holds_the_moves_answer` reads `MoveAnswered`'s schema and holds its examples to it
- **THEN** it requires exactly those seven fields, each example passes, an instance whose `done` is `"yes"` is refused, and one that names a `question` is refused

### Requirement: Version 2 holds a failed run's end

Version 2 SHALL hold `StageEnded` alone, naming `boomdrive.host.report`, with version 1's fields and an `outcome` of version 1's five or `failed`, and a `shared.schema.json` of its own. Version 1 SHALL keep its tree, which the cloud speaks, but for each integer's `maximum` (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`, `each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: A failed run's end

- **WHEN** the test `version_two_holds_a_failed_runs_end` reads version 2's `StageEnded` and holds its examples to it, and holds an instance whose outcome is `failed` to version 1's
- **THEN** version 2 holds that one event, requires exactly version 1's five fields, takes `failed` and each of version 1's outcomes, refuses `stuck`, and version 1 refuses `failed`

### Requirement: Each integer is at most 2^53 − 1

Each integer of each version SHALL give `maximum` 9007199254740991, the greatest integer JavaScript holds exactly, set in place in versions 1 and 2, which the cloud speaks, with no new version (the user, 2026-12-07: "Allow it: whole numbers in formats the cloud reads get the limit it keeps"; `a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: The greatest integer and the next

- **WHEN** the test `each_integer_is_at_most_the_greatest_javascript_holds` reads each file of versions 1, 2 and 3 and holds instances to their events' schemas
- **THEN** each integer of each file gives that `maximum`, a lease of 9007199254740991 is taken, and a lease, a lease's number, a run, version 2's end and version 3's priority of 9007199254740992 are each refused

### Requirement: The schema's versions, names and check are weir's generated Rust

`flume-events` SHALL give the versions of its schema, each event's name and the check of an event's arguments against its version, as weir's generated Rust gives them from the pinned copy, each version's files held in the build. It SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the event's file, fetch nothing, and refuse naming each place and keyword and no value (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: The versions and the names

- **WHEN** the test `the_schemas_versions_and_names_are_weirs` reads the versions and the names that flume-events gives, and the files of the pinned copy's `stores/flume/`
- **THEN** the versions are 1 to 10, and the names are `v<N>.<Name>` of each file `<Name>.schema.json` of `stores/flume/v<N>/` but `shared.schema.json`, by version and then by name

#### Scenario: Each example passes the check, and a value past its file is refused

- **WHEN** the test `the_check_holds_each_limit_and_format` checks each example of each event, a `PlaceLaunched` whose repository is `/Users/a/atlas`, and a name of no event
- **THEN** each example passes, the launch is refused naming `/repository` and `pattern` and not `/Users/a/atlas`, and the name is refused, named

### Requirement: flume-events gives its store as the cloud speaks it

`flume-events` SHALL give, as the versions that flume writes, each version that the pinned set holds, as weir's generated Rust lists them, and SHALL list none by hand. It SHALL give each event that names its maker with the field that names it, as the cloud names them (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`, `an-event-that-names-its-maker-is-pushed-by-its-maker`). It SHALL name the version of a delivery's events and that of a host's decline.

#### Scenario: The spoken versions and the maker of a move

- **WHEN** the test `the_store_as_the_cloud_speaks_it` reads the versions, the makers, the version of a delivery's events and the version of a decline that flume-events gives
- **THEN** the versions are those of the folders of the pinned copy's `stores/flume/`, the version of a delivery's events is 4 and that of a decline 10, each among them, and the makers are the field `by` of `v1.MoveMade`, `v9.MoveSigned`, `v10.MoveMade` and `v10.MemberMessageSent`, which each one's schema requires

### Requirement: An event made from a place's facts is made whole and checked at its commit

The events that flume-events makes from a place's facts SHALL be made as their versions' types give them, with no check, so that an event past a limit of its schema is made and refused at its commit and never fails where it is made.

#### Scenario: A question's words past their limit

- **WHEN** the test `a_places_facts_past_a_limit_make_their_event` makes a `v1.QuestionAsked` from a place's facts whose question's words are 8001 characters
- **THEN** the event is made with those words, and its check refuses it naming `/words`

### Requirement: Version 3 holds a place's stream, its priority and its waits for room

Version 3 SHALL hold `PlaceLaunched`, `PlacePriorityChanged`, `RoomWaitBegan` and `RoomWaitEnded`, each naming `boomdrive.host.report` and carrying `place` and `lease` as version 1 gives them, and a `shared.schema.json` of its own. Versions 1 and 2 SHALL keep their trees (`flumes-store-records-each-wait-for-room-and-each-priority`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: Version 3's events and their permission

- **WHEN** the test `version_three_holds_each_event_with_its_permission` reads version 3
- **THEN** it holds those four events and no other, each names `boomdrive.host.report` and requires `place` and `lease`, and versions 1 and 2 hold the events they held

### Requirement: Version 3's PlaceLaunched holds the launch's facts, its stream and its priority

`v3.PlaceLaunched` SHALL hold version 1's eight fields, `stream` and `priority`, and no other field. `stream` SHALL be the stream's name, 1 to 64 characters, and `priority` an integer from -9007199254740991 to 9007199254740991.

#### Scenario: A launch with its stream and priority

- **WHEN** the test `version_three_place_launched_holds_its_stream_and_priority` reads version 3's `PlaceLaunched` and holds its examples to it
- **THEN** it requires exactly those ten fields, each example passes, a priority of -3 is taken, an instance with no `stream`, an empty stream, a stream of 65 characters or a priority of -9007199254740992 is refused, and version 1's `PlaceLaunched` still refuses `stream`

### Requirement: PlacePriorityChanged holds a change of a place's priority

`PlacePriorityChanged` SHALL hold `place`, `lease`, `priority` and `changed_at`, and no other field. `priority` SHALL be the place's new priority, an integer from -9007199254740991 to 9007199254740991, and `changed_at` the time flume took the change.

#### Scenario: A change of priority

- **WHEN** the test `place_priority_changed_holds_the_new_priority` reads `PlacePriorityChanged`'s schema and holds its examples to it
- **THEN** it requires exactly those four fields, each example passes, and an instance whose priority is `"high"`, one that holds a `stream`, and one that names its time `at` are each refused

### Requirement: RoomWaitBegan holds a wait's stage and when flume first read it

`RoomWaitBegan` SHALL hold `place`, `lease`, `stage` and `began_at`, and no other field. `stage` SHALL be the stage's name, 1 to 300 characters, as `StageStarted` gives it, and `began_at` the time flume first read the wait. It SHALL hold neither its place's stream nor its priority, nor the stage's place among the stages that wait.

#### Scenario: A wait's begin

- **WHEN** the test `room_wait_began_holds_its_stage_and_its_time` reads `RoomWaitBegan`'s schema and holds its examples to it
- **THEN** it requires exactly those four fields, each example passes, and an instance whose stage is empty, and one that holds a `stream`, a `priority` or a `line`, are each refused

### Requirement: RoomWaitEnded holds a wait's stage and when it ended

`RoomWaitEnded` SHALL hold `place`, `lease`, `stage` and `ended_at`, and no other field. `stage` SHALL name the stage whose wait for room ended, and `ended_at` the time flume read the end.

#### Scenario: A wait's end

- **WHEN** the test `room_wait_ended_holds_its_stage_and_its_time` reads `RoomWaitEnded`'s schema and holds its examples to it
- **THEN** it requires exactly those four fields, each example passes, and an instance that holds a `began_at`, and one whose stage is empty, are each refused

### Requirement: Version 4 holds a delivery's four events

Version 4 SHALL hold `Delivery`, `Handover`, `Confirmation` and `Known`, the four events of weir's delivery form, each naming `boomdrive.host.report`, and a `shared.schema.json` of its own. None SHALL carry `place` or `lease`. Versions 1, 2 and 3 SHALL keep their trees (`a-deliverys-records-name-four-formats`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: Version 4's events and their permission

- **WHEN** the test `version_four_holds_a_deliverys_four_events` reads version 4
- **THEN** it holds those four events and no other, each names `boomdrive.host.report` and requires `format`, none names `place` or `lease`, and versions 1, 2 and 3 hold the events they held

### Requirement: Version 4's Delivery holds a delivery as weir spells it

`v4.Delivery` SHALL hold `format`, the constant `weir-delivery/3`, `key`, `readers`, `message`, `recorded_at` and `expires_at`, and no other field and no number. `key` SHALL be 1 to 512 characters, each reader 1 to 200 and at least one, none twice, `message` 1 to 12000, and each time RFC 3339 (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: A delivery's fields

- **WHEN** the test `version_four_delivery_holds_weirs_fields` reads `v4.Delivery`'s schema and holds its examples to it
- **THEN** it requires exactly those six fields, each example passes, and an instance with a `number`, with no reader, with a reader named twice, with a `format` of `weir-delivery/2` or with an empty message is each refused

### Requirement: Version 4's Handover, Confirmation and Known hold their fields as weir spells them

`v4.Handover` SHALL hold `format` `weir-handover/1`, `key`, `reader`, `by` and `at`; `v4.Confirmation` `format` `weir-confirmation/3`, `key`, `reader` and `at`, and no number; and `v4.Known` `format` `weir-known/1`, `reader` and `known_at`. Each SHALL hold no other field. `by` SHALL be 1 to 32 lowercase letters and hyphens (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: A hand-over, a confirm and a known name

- **WHEN** the test `version_four_handover_confirmation_and_known_hold_weirs_fields` reads the three schemas and holds their examples to them
- **THEN** each requires exactly its fields, each example passes, a `v4.Confirmation` with a `number` and a `v4.Handover` whose `by` is `Notice` are refused, and a `v4.Known` with a `key` is refused

### Requirement: Each example of version 4 reads through weir-delivery

Each example of version 4's events SHALL read through `weir-delivery`'s JSON as the event it names, and write back through it as the same JSON, so a field that the schema adds, renames or leaves out fails the test (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: Each example through weir's reader

- **WHEN** the test `version_four_examples_read_through_weir_delivery` reads each example of version 4 through `weir_delivery::json` and writes it back
- **THEN** each reads as a `Delivery`, `Handover`, `Confirmation` or `Known` as its event's name says, and writes back as the same JSON

### Requirement: Version 5 holds a host's decline of an offer

Version 5 SHALL hold `LaunchDeclined`, naming `boomdrive.host.report`, and a `shared.schema.json` of its own. It SHALL carry no `place`. Versions 1, 2, 3 and 4 SHALL keep their trees (`a-launch-is-offered-only-to-hosts-that-can-take-it`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: Version 5's event and its permission

- **WHEN** the test `version_five_holds_a_hosts_decline` reads version 5
- **THEN** it holds `LaunchDeclined` and no other event, which names `boomdrive.host.report` and names no `place`, and versions 1, 2, 3 and 4 hold the events they held

### Requirement: LaunchDeclined holds a decline's facts

`v5.LaunchDeclined` SHALL hold `launch`, a launch's id as `LaunchOffered` gives it; `lease`, its number from 1; `host`, 1 to 200 characters; `lack`, one of `repository`, `kind`, `stream` and `room`; `words`, 1 to 1000 characters; and `at`, a time in RFC 3339; and no other field (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A decline's facts

- **WHEN** the test `launch_declined_holds_a_declines_facts` reads `v5.LaunchDeclined`'s schema and holds its examples to it
- **THEN** it requires exactly those six fields, each example passes, and an instance whose lack is `money`, whose lease is 0, whose words are empty, whose host is null or that names a `place` is each refused

### Requirement: Version 10's decline names its reason

`v10.LaunchDeclined` SHALL hold the fields of `v5.LaunchDeclined`, with `reason` in the place of `lack`: one of `repository`, `kind`, `stream`, `blocked` and `room`. flume SHALL write a decline in version 10 alone, and SHALL read both (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A host's decline as it is written

- **WHEN** the drive store scenario `a store speaks the versions it was opened with` commits a host's decline of an offer
- **THEN** the store takes it as `v10.LaunchDeclined`

### Requirement: flume-events gives each event's name by its generated type

`flume-events` SHALL give the name `v<N>.<Name>` of each event from the type that weir's generator writes for it, in a constant context, so a reader names an event by its type and a type that the definition no longer holds fails the reader's build. It SHALL spell no name of its own (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The names of three types

- **WHEN** the test `each_type_gives_its_generated_name` reads the names of the types of version 1's `LaunchOffered`, version 3's `PlaceLaunched` and version 5's `LaunchDeclined`
- **THEN** they are `v1.LaunchOffered`, `v3.PlaceLaunched` and `v5.LaunchDeclined`, each among the definition's names

### Requirement: flume-events holds a selection of names to its definition

`flume-events` SHALL give one check of a selection of names, the names a reader reads and the names it passes over. The check SHALL name each name of either list that the definition lacks, and each name of the definition that names, in another version, an event that the reader reads and that neither list holds. A selection that it names nothing of SHALL pass (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: Selections held to the definition

- **WHEN** the test `a_selection_is_held_to_the_definition` checks `v1.StageEnded` read alone, then with `v2.StageEnded` and `v10.StageEnded` passed over, then `v1.PlaceMoved` read, then `v1.PlaceLaunched` and `v1.PlaceEnded` read
- **THEN** the first names `v2.StageEnded` and `v10.StageEnded`, the second names nothing, the third names `v1.PlaceMoved`, and the fourth names `v3.PlaceLaunched`, and `PlaceEnded` and `PlaceLaunched` of versions 9 and 10

### Requirement: flume-events names each maker's event by its generated type

`flume-events` SHALL take the name of each event that names its maker from the event's generated type, and a test SHALL hold the list of makers to the definition with the check (`an-event-that-names-its-maker-is-pushed-by-its-maker`, `a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The makers held to the definition

- **WHEN** the test `the_makers_are_held_to_the_definition` checks the names of the makers' events as read
- **THEN** the makers are the field `by` of `v1.MoveMade`, `v9.MoveSigned`, `v10.MoveMade` and `v10.MemberMessageSent`, and the check names nothing

### Requirement: A place's launch is made in version 3 and a run's start in version 8

flume-events SHALL make a place's launch as `v3.PlaceLaunched`, with its stream and priority, and a run's start as `v8.StageStarted`, whose `runs` is `agent` or `command`. It SHALL make neither `v1.PlaceLaunched` nor `v1.StageStarted` (`version-three-of-flumes-store-holds-each-places-stream-priority-and-waits`).

#### Scenario: A launch and two starts made

- **WHEN** the test `a_launch_and_a_runs_start_are_made_in_their_newest_versions` makes the launch of a place in `work` at priority 5, the start of an agent's run and the start of a command's run
- **THEN** they are `v3.PlaceLaunched` holding `work` and 5, `v8.StageStarted` whose `runs` is `agent`, and `v8.StageStarted` whose `runs` is `command`, and each passes its check

#### Scenario: A launch read from version 1

- **WHEN** the same test asks for the launch event of a place folded from a `v1.PlaceLaunched`, which holds no stream
- **THEN** it is given none

### Requirement: The events of version 1 that a store holds are still read

The fold SHALL read `v1.PlaceLaunched` and `v1.StageStarted` beside `v3.PlaceLaunched` and `v8.StageStarted`, each giving the same facts of its place, so that a store's log, which is only added to, stays readable whole. A launch of version 1 SHALL give no stream and no priority.

#### Scenario: A stage's runs across the two versions

- **WHEN** the test `a_stages_runs_fold_across_versions_one_and_eight` folds a `v1.PlaceLaunched`, a `v1.StageStarted` of run 1 with its end, and a `v8.StageStarted` of run 2, and then offers the guard run 2 again and run 4
- **THEN** the place gives the stage's runs 1 and 2 in order, run 2 again is dropped as a repeat, and run 4 is refused naming the place, the stage and the run

### Requirement: A signed move is known and changes no place

flume SHALL know `v9.MoveSigned`, a member's signed claim of a move, and SHALL do nothing of it: it does the move from its `v1.MoveMade`. The fold SHALL change no place for it, and the guard SHALL pass it.

#### Scenario: A signed move beside its move

- **WHEN** the test `a_signed_move_changes_no_place` folds a place's launch, its question and a `v1.MoveMade`, and then the `v9.MoveSigned` of that move
- **THEN** the event names its place, the guard passes it, and the places before and after it are equal

### Requirement: Version 10 holds every event of a place

Version 10 of flume's store's schema SHALL hold each event that the design lists for a drive's store, a member's `MoveMade`, and the events of a launch or of a member's message, which name no place. Each other SHALL be a closed object that holds `place_id`, `launch_id`, `lease_number`, `cause` and `at` beside its own fields. None SHALL be of a hold.

#### Scenario: The events of version 10
- **WHEN** the test `version_10_holds_the_designs_events` reads the generated names of version 10
- **THEN** they are the 77 names of its list, and each but `LaunchOffered`, `LaunchDeclined`, `ElaborationCloseRequested`, `MemberMessageSent`, `MemberMessageAnswered` and `MoveMade` holds the five shared fields

### Requirement: A lease's number says whether a lease gave the place

`lease_number` of a place's event of version 10 SHALL be null where no lease gave the place. `launch_id` can stand beside a null number, since a caller can give a launch its id, so flume SHALL read a lease only where the number stands.

#### Scenario: A launch with an id and no lease

- **WHEN** the test `a_launch_with_an_id_and_no_lease_has_no_lease` folds a `v10.PlaceLaunched` with a `launch_id` and no `lease_number`, and one with both
- **THEN** the first place has its launch's id and no lease, and the second the lease of that launch at that number

### Requirement: A question of version 10 lists asking back where an agent asked it

The `allowed_moves` of a `QuestionAsked` that flume writes SHALL hold `ask` where an agent asked the question, and on no other question (`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: The moves of a question

- **WHEN** the scenario `drive store: a stop-short needing an answer is asked once` has an agent stop short needing an answer
- **THEN** the `allowed_moves` of its question hold `answer`, `retry`, `drop` and `ask`

### Requirement: Events that name no place change no place's facts

flume SHALL take `ElaborationCloseRequested`, `MemberMessageSent` and `MemberMessageAnswered` of version 10 into its store. None of them names a place, and the fold of the places SHALL NOT change by them.

#### Scenario: A member's events beside a place

- **WHEN** the test `a_members_events_of_version_10_change_no_place` folds a place's launch and its question, and then each example of the three
- **THEN** the places before and after them are equal

### Requirement: Version 10 holds a question's set and its answers

`QuestionAsked` of version 10 SHALL hold `question_set` where the question was asked as a set of parts, beside its text, and `QuestionAnswered` and `AnswerReceived` SHALL hold `answers` where it was answered by its parts, beside the text that flume writes of them. None of the three SHALL require its field (`a-question-has-one-form-in-each-store-and-on-each-page`, `a-released-schema-version-only-grows`).

#### Scenario: A set and its answers

- **WHEN** the test `a_set_and_its_answers_fold` folds a question asked as a set, a member's `MoveMade` with `answers` and the question's answer
- **THEN** the place's question holds the set, and the move and the answer hold the answers as they were given

#### Scenario: An older flume's events

- **WHEN** the test `a_question_of_an_older_flume_has_no_set` folds the same events without the fields
- **THEN** the question has no set and its answer no answers by part, and the facts name neither

#### Scenario: A field that this flume lacks

- **WHEN** the test `a_set_with_a_field_that_this_flume_lacks_is_read_without_it` folds a set and answers with a field more in the set, a part, an option and an answer
- **THEN** the place holds the set and the answers without them (`a-reader-ignores-properties-its-pinned-set-lacks`)

### Requirement: Version 10 holds where an answer was typed

`AnswerReceived` of version 10 SHALL hold `typed` where a person typed the answer in the agent's terminal and the agent recorded it: the computer, and each prompt that it was taken from, with its text and when it was typed. `answered_by` SHALL be null beside it. It SHALL require no such field, so an answer without it is one that came another way (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`, `a-released-schema-version-only-grows`).

#### Scenario: A typed answer's event

- **WHEN** the test `a_typed_answer_is_read_and_one_without_it_too` reads an `AnswerReceived` with `typed` and one without
- **THEN** the first gives the computer and the prompts in order, and the second none

### Requirement: Version 10 says whether an agent's session has an inbox

`AgentStarted` of version 10 SHALL hold `inbox`, true where the session of the agent has a channel by which an answer reaches it with nothing typed in its terminal, and false where it has none, as the profile of the agent's program gives it when the agent began. It SHALL require no such field: a command's run, and the start of an older flume, leave it out (`a-released-schema-version-only-grows`).

#### Scenario: An agent's start

- **WHEN** the conformance scenario of `whether_a_session_has_an_inbox` begins an agent whose program gives a channel, and one whose program gives none
- **THEN** the event of the first says true and of the second false, and the held state reads the same after a restart

#### Scenario: A start that says nothing of it

- **WHEN** the test `an_agents_start_says_whether_its_session_has_an_inbox` reads an `AgentStarted` with true, with false and without the field
- **THEN** each reads back as written

### Requirement: Version 10's events say what a reader may pass over

An event of version 10 SHALL be marked skippable only where a reader that passes over it gets no state wrong that Flume decides on (`each-event-is-critical-unless-its-schema-marks-it-skippable`).

#### Scenario: The skippable events
- **WHEN** the test `version_10_marks_only_the_designs_events_skippable` reads the schema's marks
- **THEN** the marked events are those that the design's list marks, and no other

### Requirement: An act's start and end are two events with one id

`ExternalCallStarted` SHALL hold an act's `call_id`, its `call_type`, its stage and run where it has them, its limit and the file of what it was given, where it has one. `ExternalCallFinished` SHALL hold the same id, and whether the act was done, failed, reached its limit or did not start, with its words.

#### Scenario: An act that ended

- **WHEN** an act of a place begins and ends over the fakes
- **THEN** the store holds one `ExternalCallStarted` and one `ExternalCallFinished` of one id, and the place reads with no act open

### Requirement: The store keeps each event of a place, and the fold gives its meaning

Flume's store SHALL keep each event of a place whole, in the store's order, and one fold SHALL give what they mean, for every version that a place's events are read in: 1, 2, 3, 8 and 10. The events of versions 6, 7 and 9 SHALL be taken and SHALL change no place (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: Each event's meaning

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event through the profile and through the fold
- **THEN** both give the same places

#### Scenario: A place of the older forms

- **WHEN** the test `a_place_of_the_older_forms_takes_its_next_acts` commits later events of a place launched by `v1.PlaceLaunched`
- **THEN** after each the store gives the fold's facts of the place

### Requirement: The pinned store holds an amendment's two events

Version 10 of the pinned copy's `stores/flume/` SHALL hold `AmendmentKept`, with a `unit_amendment` whole, and `AmendmentReceived`, with an amendment's id, a run and how its agent has it, both naming `boomdrive.host.report`. Flume SHALL make them by their generated types and SHALL write no other event for an amendment that it keeps or that an agent gets (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: The two events

- **WHEN** the test `the_pinned_store_holds_the_amendments_events` reads version 10 through `weir_schema`
- **THEN** `AmendmentKept` requires `place_id`, `lease`, `amendment`, `cause` and `at`, `AmendmentReceived` requires `place_id`, `lease`, `run_id`, `amendment_id`, `by`, `cause` and `at`, and each example comes back from its Rust type as the same JSON

#### Scenario: Their meaning

- **WHEN** the test `an_amendment_and_its_receipts_fold` folds a place's launch, two `v10.AmendmentKept`, the second once the place is submitted, and a `v10.AmendmentReceived` of each way
- **THEN** the place holds both amendments whole in the store's order, the second alone as queued, each with the runs that have it, and a second `v10.AmendmentReceived` of one run changes nothing

### Requirement: PlaceLaunched names the elaboration of its place

`PlaceLaunched` of version 10 SHALL hold `elaboration`, the id of the elaboration that the place runs, or null.

#### Scenario: Written and folded

- **WHEN** the test `a_places_elaboration_folds` folds the launch of a place of `elb-1` and of a place of none
- **THEN** the first place's facts hold `elb-1`, and the second's none

### Requirement: Version 10 holds a request to close

`ElaborationCloseRequested` of version 10 SHALL hold the launch, whether the later stages run, the newest entry of Boom's log at the close, the member who closed the elaboration or null, and the time. `FinishRequested` of version 10 SHALL hold `close`: whether the later stages run and that entry, or null for a finish that is no close. flume SHALL write no `ElaborationCloseRequested`.

#### Scenario: Folded

- **WHEN** the test `a_request_to_close_folds` folds two requests for one launch, and a finish of its place whose close has `runs_later_stages` false and the entry 10612
- **THEN** the facts hold the first request, and the place reads closed at 10612 with no later stage to run

### Requirement: QuestionAskedBack ends a question with no answer

`QuestionAskedBack` of version 10 SHALL hold the place, its lease, the question's id, the person's words, what they had picked, who asked, the cause and the time. A fold SHALL end the question by it, with no answer.

#### Scenario: Folded

- **WHEN** the test `a_question_asked_back_ends_with_no_answer` folds a question and its `QuestionAskedBack`
- **THEN** the question is no longer open, holds no answer, and gives the words and what was picked

### Requirement: Version 10 holds a member's move and message

The fold SHALL read a `v10.MoveMade` as a move of its place, beside those of version 1, with its answers, what was picked and the new words. It SHALL read each `MemberMessageSent` with the first `MemberMessageAnswered` of its id.

#### Scenario: A move of version 10

- **WHEN** the test `a_move_of_version_10_folds_beside_version_1s` folds a `v1.MoveMade`, a `v10.MoveMade` that asks back and the answer of each
- **THEN** the place holds both moves in the order of their ids, each with its answer, and the second with what was picked

#### Scenario: A message and its answers

- **WHEN** the test `a_members_message_keeps_its_first_answer` folds two messages and two answers of the first
- **THEN** the first holds its first answer, and the second none

### Requirement: An event of a place holds its own facts alone

Each event of a place SHALL hold only what its act decided: what was asked, what began, what an act gave, or what flume read. No event SHALL hold the place's state whole, and none SHALL set whatever an act changed.

#### Scenario: A stop

- **WHEN** a caller stops a place's agent over the fakes
- **THEN** `StopRequested` holds who asked, the run and whether it was forced, `SessionClosed` holds the run and why its session closed, and neither holds the place's stages, ends or submission
