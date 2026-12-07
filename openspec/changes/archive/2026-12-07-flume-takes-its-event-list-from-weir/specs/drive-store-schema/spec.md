## MODIFIED Requirements

### Requirement: The events are one enum with their names

`flume-events` SHALL give the `Event` that weir's generator writes, one value for each event of each version, which gives the event's name, `v<N>.<Name>`, its version and its arguments, and which reads back from a name and its arguments only once they pass their version's check. A name that is no event's SHALL be refused, naming it, and so SHALL arguments that the version refuses. flume-events SHALL write no list of its events (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: An event round trips by its name

- **WHEN** the test `each_event_reads_back_from_its_name_and_its_json` writes each example as a name and its arguments and reads it back
- **THEN** each reads back as the same event, `v2.StageEnded` among them, with the version its name gives and a LiveStore input of its name and its arguments, and the names `v1.PlaceMoved` and `v2.PlaceLaunched` are refused, named

#### Scenario: Arguments past a limit are refused at the read

- **WHEN** the test `an_event_past_its_schema_is_refused_at_its_read` reads a `v1.QuestionAsked` whose words are 8001 characters and a `v1.MoveMade` whose `made_at` is `soon`
- **THEN** the first is refused naming `v1.QuestionAsked`, `/words` and `maxLength`, the second naming `v1.MoveMade`, `/made_at` and `format`, and neither refusal holds the words or `soon`

## ADDED Requirements

### Requirement: The schema's versions, names and check are weir's generated Rust

`flume-events` SHALL give the versions of its schema, each event's name and the check of an event's arguments against its version, as weir's generated Rust gives them from `schema/`, each version's files held in the build. It SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the event's file, fetch nothing, and refuse naming each place and keyword and no value (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: The versions and the names

- **WHEN** the test `the_schemas_versions_and_names_are_weirs` reads the versions and the names that flume-events gives, and the files of `schema/`
- **THEN** the versions are 1 and 2, and the names are `v<N>.<Name>` of each file `<Name>.schema.json` of `schema/v<N>/` but `shared.schema.json`, by version and then by name

#### Scenario: Each example passes the check, and a value past its file is refused

- **WHEN** the test `the_check_holds_each_limit_and_format` checks each example of each event, a `PlaceLaunched` whose repository is `/Users/a/atlas`, and a name of no event
- **THEN** each example passes, the launch is refused naming `/repository` and `pattern` and not `/Users/a/atlas`, and the name is refused, named

### Requirement: flume-events gives its store as the cloud speaks it

`flume-events` SHALL list the versions of its store that the cloud speaks, each a version that its schema holds, and each event that names its maker with the field that names it, as the cloud names them (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`, `an-event-that-names-its-maker-is-pushed-by-its-maker`).

#### Scenario: The spoken versions and the maker of a move

- **WHEN** the test `the_store_as_the_cloud_speaks_it` reads the spoken versions and the makers that flume-events gives
- **THEN** the spoken versions are 1 and 2, each one of the schema's versions, and the one maker is `v1.MoveMade`'s field `by`, which its schema requires

### Requirement: An event made from a place's facts is made whole and checked at its commit

The events that flume-events makes from a place's facts SHALL be made as their versions' types give them, with no check, so that an event past a limit of its schema is made and refused at its commit and never fails where it is made.

#### Scenario: A question's words past their limit

- **WHEN** the test `a_places_facts_past_a_limit_make_their_event` makes a `v1.QuestionAsked` from a place's facts whose question's words are 8001 characters
- **THEN** the event is made with those words, and its check refuses it naming `/words`
