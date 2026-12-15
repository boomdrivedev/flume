## MODIFIED Requirements

### Requirement: A message's delivery key

A message to a role's address SHALL be recorded as one delivery in
flume's store of the host, `flume_host`, keyed
`message/<stream>/<role>/<token>`, the token eight hex characters drawn
as a launch's is, its one reader the address, its message a first line
naming who sent it, where the sending command reads one, and the words
as given, and its expiry `[host] ends_expire` after it was recorded, a
week where that is unset (53, 214, C.7; weir 101, 104).

#### Scenario: A message recorded

- **WHEN** the pane `ops` messages `east/planner` "the nightly job failed" on a host whose `ends_expire` is `48h`
- **THEN** the store of the host holds one `v4.Delivery` of `weir-delivery/3` keyed `message/east/planner/` and eight hex characters, its readers `east/planner` alone, its message `ops messages east/planner:` and the words on the next line, expiring 48 hours after it was recorded, and the store of `local` holds none of it (C.7; weir 101)

#### Scenario: A message from no one the command names

- **WHEN** a command that reads no recipient of its own messages `east/planner`
- **THEN** the delivery's message begins `A message to east/planner:`

### Requirement: flume holds a position for each reader with no storage of its own

flume SHALL hold, in each store, one position for each reader with no
storage of its own: none before its first confirm in that store, and
then the number of the newest delivery that its confirms there name. A
position SHALL move forward only. No hand-over, read, settle, expiry or
restart SHALL move it (`a-reader-keeps-its-own-position`).

#### Scenario: A position moves forward only

- **WHEN** `ops` confirms the delivery numbered 5, then the one numbered 3, both naming it and both in one store
- **THEN** its position in that store stands at 5 after each, and the second commits nothing and answers that the position stands at 5

#### Scenario: A hand-over moves nothing

- **WHEN** an end numbered 2 is handed to `ops` by notice, then by its inbox, then by a wait, none confirming it
- **THEN** `ops`'s position stays none, and the end stays owed to `ops`

#### Scenario: One position in each store

- **WHEN** `ops` is owed an end in the store of an attached drive and a message in the store of the host, and confirms the end's key
- **THEN** its position in the attached drive's store stands at the end's number, its position in the store of the host stays none, and the message stays owed to it

## ADDED Requirements

### Requirement: A message recorded in the store of local stays there

A message that an earlier release recorded in the store of `local`
SHALL stay a delivery of that store: flume SHALL read, hand over and
confirm it there until it is confirmed or expires, and SHALL copy
nothing of it to the store of the host
(`a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: A message an earlier release recorded

- **WHEN** over the fakes, the store of `local` holds a message to `east/planner` that an earlier release recorded, and `flume inbox --recipient east/planner --confirm` runs
- **THEN** the answer gives the message with `local` as the drive of its store, the store of `local` holds its hand-over and its confirm, the store of the host holds no event of it, and the next `flume inbox --recipient east/planner` gives nothing
