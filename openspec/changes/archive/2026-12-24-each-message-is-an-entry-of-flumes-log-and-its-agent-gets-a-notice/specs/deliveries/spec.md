## MODIFIED Requirements

### Requirement: A message's delivery key

A message to an address, a role's or a place's agent's, SHALL be recorded as one delivery in flume's store of the host, `flume_host`, keyed `message/<address>/<token>`, the token eight hex characters drawn as a launch's is, its one reader the address, its message a first line naming who sent it, where the sending command reads one, and the words as given, and its expiry `[host] ends_expire` on, a week where that is unset (53, 214, C.7; weir 101, 104).

#### Scenario: A message recorded

- **WHEN** the pane `ops` messages `east/planner` "the nightly job failed" on a host whose `ends_expire` is `48h`
- **THEN** the store of the host holds one `v4.Delivery` of `weir-delivery/3` keyed `message/east/planner/` and eight hex characters, its readers `east/planner` alone, its message `ops messages east/planner:` and the words on the next line, expiring 48 hours after it was recorded, and the store of `local` holds none of it (C.7; weir 101)

#### Scenario: A message from no one the command names

- **WHEN** a command that reads no recipient of its own messages `east/planner`
- **THEN** the delivery's message begins `A message to east/planner:`

#### Scenario: A message to a place's agent

- **WHEN** the pane `ops` messages `fix--one`, whose launch drew the token `0a1b2c3d`
- **THEN** the store of the host holds one delivery keyed `message/place/fix--one/0a1b2c3d/` and eight hex characters, its one reader `place/fix--one/0a1b2c3d`
