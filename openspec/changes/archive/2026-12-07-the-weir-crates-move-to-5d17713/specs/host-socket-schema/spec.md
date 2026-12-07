## MODIFIED Requirements

### Requirement: A count, a bound, a room and a priority are integers in their ranges

Agents running SHALL be an integer of 0 or more. A bound SHALL be an integer of 1 or more, or null for unbounded. A room, the agents that may still start, SHALL be an integer of 0 or more, or null for unbounded. A priority SHALL be an integer. Each SHALL be at most 9007199254740991, 2^53 − 1 (`a-stores-schema-gives-only-limits-both-ends-check`), and each SHALL hold so for the host and for each stream.

#### Scenario: A full host

- **WHEN** an instance of `Capacity` with a bound of 4, 4 running and a room of 0, whose one stream has the same, is checked against its JSON Schema
- **THEN** the schema takes it

#### Scenario: An unbounded host

- **WHEN** an instance of `Capacity` whose bound and room are null, with a stream of priority -5 whose bound and room are null, is checked against its JSON Schema
- **THEN** the schema takes it

#### Scenario: The greatest of each

- **WHEN** an instance of `Capacity` whose running, bound and room, and its one stream's priority, running, bound and room, are each 9007199254740991, is checked against its JSON Schema
- **THEN** the schema takes it

#### Scenario: A number out of its range

- **WHEN** instances of `Capacity` that differ from a taken one in one value each, a bound of 0, a room of -1, a stream's running of -1, a stream's bound of 0, a priority of 1.5, a running of 9007199254740992, and a stream's priority of 9007199254740992, are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: Version 2 holds the account's drives and a drive's repositories

Version 2 SHALL hold two messages. `Drives`, which the cloud sends, SHALL name the permission `boomdrive.account.write` and require `drives`, each drive requiring its `id` and holding at most its `name`. `Repositories`, which flume host sends, SHALL name the permission `boomdrive.host.report` and require `drive` and `repositories`. Version 1 SHALL keep its files as they are but for each integer's `maximum`.

#### Scenario: The two messages and their permissions

- **WHEN** the test `version_two_holds_the_drives_and_the_repositories` reads version 2 through `weir_schema` in a store's form
- **THEN** weir refuses nothing, version 2 holds `v2.Drives` and `v2.Repositories` and no other message, `v2.Drives` names `boomdrive.account.write` and requires `drives`, each drive requires `id`, and `v2.Repositories` names `boomdrive.host.report` and requires `drive` and `repositories`

#### Scenario: Version 1 as it was

- **WHEN** the test `version_one_holds_the_capacity_alone` reads version 1
- **THEN** version 1 holds `v1.Capacity` alone, as before
