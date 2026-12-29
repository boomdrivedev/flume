# Spec Delta

## ADDED Requirements

### Requirement: The pinned socket holds the amendment and its answer

Version 10 of the pinned copy's `sockets/flume-host/` SHALL hold `Amendment`, which the cloud sends and which names `boomdrive.account.write`, and `Amendments` and `AmendmentAnswered`, which flume host sends and which name `boomdrive.host.report`. Flume SHALL name them by their generated types (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: The three messages

- **WHEN** the test `the_pinned_socket_holds_the_amendment_and_its_answer` reads version 10 through `weir_schema`
- **THEN** `Amendment` requires `drive`, `place` and `amendment`, `AmendmentAnswered` requires `drive`, `place`, `amendment_id`, `answer` and `at`, `Amendments` requires `takes`, each names its permission, each example passes the check, each of `Amendment` and `Amendments` comes back from its Rust type as the same JSON, and the check takes each answer and reason of `AmendmentAnswered` and no reason of another answer

#### Scenario: One form of an amendment in both

- **WHEN** the test `the_store_and_the_socket_hold_one_form_of_an_amendment` compares `unit_amendment` of version 10 of the store and of the socket in the pinned copy
- **THEN** the two are the same but for their descriptions

## MODIFIED Requirements

### Requirement: The socket's check is weir's generated check

`flume-host-socket` SHALL give the check of a message's arguments against its version that weir's generated Rust gives from the socket's schema, each version's files held in the build, and SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the message's file, fetch nothing, and refuse naming each place and keyword and no value, or naming a name that is no message's (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Each example passes, and a message past its file is refused

- **WHEN** the test `check_holds_a_message_to_its_schema` checks each example of each message, a `v2.Drives` whose drive's id is empty, a `v3.DriveRepositories` naming `flume`, a `v4.Capacity` whose stream's first waiting stage has a line of 0, and a `v3.Drives`
- **THEN** each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength`, the name `flume` is refused naming `v3.DriveRepositories`, `/repositories/0` and `pattern`, the line of 0 is refused naming `v4.Capacity`, `/streams/0/waiting/0/line` and `minimum`, and `v3.Drives` is refused, named

#### Scenario: The socket's versions and names

- **WHEN** the test `the_sockets_versions_and_names_are_weirs` reads the versions and the names that flume-host-socket gives
- **THEN** the versions are 1 to 10, and the names are `v1.Capacity`, `v2.Drives`, `v2.Repositories`, `v3.DriveRepositories`, `v4.Capacity`, `v4.Spoken`, `v5.Versions`, `v6.DriveFollows`, `v7.DriveFollows`, `v8.DrivePhases`, `v8.Drives`, `v9.Kinds`, `v10.Amendment`, `v10.AmendmentAnswered`, `v10.Amendments`, `v10.RelayAsked`, `v10.RelayEnded`, `v10.RelayKeys`, `v10.RelayLeft`, `v10.RelayOffered`, `v10.RelayRefused`, `v10.RelayScreen` and `v10.Terminals`

### Requirement: Version 10 holds the messages of a terminal's relay

Version 10 SHALL hold eight messages of a relay, beside those of amendments: `RelayAsked`, `RelayKeys` and `RelayLeft`, which name `boomdrive.account.write`, and `RelayOffered`, `RelayRefused`, `RelayScreen`, `RelayEnded` and `Terminals`, which name `boomdrive.host.report`.

#### Scenario: The messages and their examples

- **WHEN** the test `version_ten_holds_the_messages_of_a_relay` reads version 10
- **THEN** it holds the eight and the three of amendments alone, each naming its permission, each example passes the check, and each but one of `AmendmentAnswered` comes back from its Rust type as the same JSON

#### Scenario: Parts out of their form

- **WHEN** the test `version_tens_messages_take_their_forms` checks messages each with one part out of its form, a short key, nonce or signature, a place that is no id of the store, a key of another spelling, a reason that is no lowercase words joined by `_` or is over 64 characters, a number below 0 and a sealed line past its limit among them
- **THEN** the check refuses each, naming the message and the part

#### Scenario: A reason that no list names yet

- **WHEN** the test `a_relays_reasons_can_grow` checks a `RelayRefused` and a `RelayEnded` whose reason is a word that the form does not name
- **THEN** the check takes each
