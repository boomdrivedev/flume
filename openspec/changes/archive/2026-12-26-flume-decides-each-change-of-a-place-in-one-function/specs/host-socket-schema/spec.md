# Spec Delta

## MODIFIED Requirements

### Requirement: A capacity holds no field its schema does not name

`Capacity` and each of its streams SHALL be closed: the schema SHALL refuse a field that it does not name, and a capacity that lacks a field it requires. The generated Rust type SHALL read past a field that the schema does not name (`a-reader-ignores-properties-its-pinned-set-lacks`), and SHALL refuse a message that lacks a required field.

#### Scenario: A field beside the capacity's or a stream's

- **WHEN** an instance of `Capacity` with a field `host` beside its own, one whose stream holds a field `labels`, and one that lacks `streams` are checked against its JSON Schema
- **THEN** the schema refuses each, and the generated type reads each that holds a field beside its own and refuses each that lacks one

### Requirement: Version 2's messages hold no field their schema does not name

`Drives`, each of its drives, and `Repositories` SHALL be closed: the schema SHALL refuse a field that it does not name, and a message that lacks a field it requires. The generated Rust type SHALL read past a field that the schema does not name (`a-reader-ignores-properties-its-pinned-set-lacks`), and SHALL refuse a message that lacks a required field.

#### Scenario: A field beside a message's or a drive's

- **WHEN** an instance of `Drives` with a field `account` beside its own, one whose drive holds a field `repositories`, one that lacks `drives`, an instance of `Repositories` with a field `host` beside its own, and one that lacks `repositories` are checked against their JSON Schema
- **THEN** the schema refuses each, and the generated type reads each that holds a field beside its own and refuses each that lacks one

### Requirement: Version 3's message holds no field its schema does not name

`DriveRepositories` SHALL be closed: the schema SHALL refuse a field that it does not name, and a message that lacks a field it requires. The generated Rust type SHALL read past a field that the schema does not name (`a-reader-ignores-properties-its-pinned-set-lacks`), and SHALL refuse a message that lacks a required field.

#### Scenario: A field beside the message's

- **WHEN** an instance of `DriveRepositories` with a field `account` beside its own, one that lacks `drive`, and one that lacks `repositories` are checked against its JSON Schema
- **THEN** the schema refuses each, and the generated type reads each that holds a field beside its own and refuses each that lacks one

### Requirement: Version 4's messages hold no field their schema does not name

`v4.Capacity`, each of its streams, each waiting stage, and `v4.Spoken` SHALL be closed: the schema SHALL refuse a field that it does not name, and a message that lacks a field it requires. The generated Rust type SHALL read past a field that the schema does not name (`a-reader-ignores-properties-its-pinned-set-lacks`), and SHALL refuse a message that lacks a required field.

#### Scenario: A field beside a message's, a stream's or a stage's

- **WHEN** an instance of `v4.Capacity` with a field `host` beside its own, one whose stream holds a field `labels`, one whose waiting stage holds a field `label`, one whose stream lacks `waiting`, one whose waiting stage lacks `line`, an instance of `v4.Spoken` with a field `account` beside its own, and one that lacks `versions` are checked against their JSON Schema
- **THEN** the schema refuses each, and the generated type reads each that holds a field beside its own and refuses each that lacks one
