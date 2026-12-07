## ADDED Requirements

### Requirement: The socket's check is weir's generated check

`flume-host-socket` SHALL give the check of a message's arguments against its version that weir's generated Rust gives from the socket's schema, each version's files held in the build, and SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the message's file, fetch nothing, and refuse naming each place and keyword and no value, or naming a name that is no message's (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Each example passes, and a message past its file is refused

- **WHEN** the test `check_holds_a_message_to_its_schema` checks each example of each message, a `v2.Drives` whose drive's id is empty, and a `v3.Drives`
- **THEN** each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength`, and `v3.Drives` is refused, named

#### Scenario: The socket's versions and names

- **WHEN** the test `the_sockets_versions_and_names_are_weirs` reads the versions and the names that flume-host-socket gives
- **THEN** the versions are 1 and 2, and the names are `v1.Capacity`, `v2.Drives` and `v2.Repositories`
