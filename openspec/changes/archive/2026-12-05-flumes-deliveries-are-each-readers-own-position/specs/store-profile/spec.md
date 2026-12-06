## ADDED Requirements

### Requirement: The host's readers with storage of their own

The host's configuration SHALL read `[host] readers_with_storage`, a
list of recipients' names, from the managed layer alone, none where it
is not given, refusing any other form naming the key, and status SHALL
give it with its layer (C.7; core.45;
`a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration`).

#### Scenario: Readers stated

- **WHEN** the managed layer gives `[host] readers_with_storage = ["runner"]`
- **THEN** the host reads `runner` as a reader with storage of its own, and status gives the list from the managed layer

#### Scenario: No readers stated

- **WHEN** neither layer gives `readers_with_storage`
- **THEN** the host names no reader with storage of its own, and flume holds a position for each reader that confirms

#### Scenario: A list refused

- **WHEN** the managed layer gives `[host] readers_with_storage = "runner"`, or `[""]`
- **THEN** the configuration is refused naming `host.readers_with_storage`, as any `[host]` key out of its form is (C.7)

#### Scenario: Readers in the local layer

- **WHEN** only the local layer gives `[host] readers_with_storage = ["runner"]`
- **THEN** the local layer is not taken, status naming the key, and the host names no reader with storage of its own (C.7; core.45)
