# Spec Delta

## MODIFIED Requirements

### Requirement: flume's store's schema is one folder in weir's form

flume's repository SHALL hold its store's schema at `crates/flume-events/schema/`, one folder for each version, in the form that weir reads (`each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`). weir SHALL read it with no refusal.

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads `crates/flume-events/schema/` through `weir_schema`
- **THEN** weir refuses nothing, and reads versions 1, 2, 3, 4 and 5

### Requirement: The schema's versions, names and check are weir's generated Rust

`flume-events` SHALL give the versions of its schema, each event's name and the check of an event's arguments against its version, as weir's generated Rust gives them from `schema/`, each version's files held in the build. It SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the event's file, fetch nothing, and refuse naming each place and keyword and no value (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: The versions and the names

- **WHEN** the test `the_schemas_versions_and_names_are_weirs` reads the versions and the names that flume-events gives, and the files of `schema/`
- **THEN** the versions are 1, 2, 3, 4 and 5, and the names are `v<N>.<Name>` of each file `<Name>.schema.json` of `schema/v<N>/` but `shared.schema.json`, by version and then by name

#### Scenario: Each example passes the check, and a value past its file is refused

- **WHEN** the test `the_check_holds_each_limit_and_format` checks each example of each event, a `PlaceLaunched` whose repository is `/Users/a/atlas`, and a name of no event
- **THEN** each example passes, the launch is refused naming `/repository` and `pattern` and not `/Users/a/atlas`, and the name is refused, named

### Requirement: flume-events gives its store as the cloud speaks it

`flume-events` SHALL list the versions of its store that the cloud speaks, each a version that its schema holds, and each event that names its maker with the field that names it, as the cloud names them (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`, `an-event-that-names-its-maker-is-pushed-by-its-maker`). It SHALL name the version that holds a host's decline of an offer.

#### Scenario: The spoken versions and the maker of a move

- **WHEN** the test `the_store_as_the_cloud_speaks_it` reads the spoken versions, the makers and the version of a decline that flume-events gives
- **THEN** the spoken versions are 1, 2 and 4, each one of the schema's versions, versions 3 and 5 are not among them, the version of a delivery's events is among them, the version of a decline is 5, and the one maker is `v1.MoveMade`'s field `by`, which its schema requires

## ADDED Requirements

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
