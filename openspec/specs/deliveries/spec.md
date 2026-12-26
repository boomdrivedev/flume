# deliveries Specification

## Purpose
flume's store of weir's deliveries, the form of what a place's end owes
each recipient: events of the store of the place's drive, and a
message's of the store of the host, made and read through
`weir-delivery` and held to weir's pack, and an end's delivery key,
`<kind>--<name>/<token>/<end key>` (43, C.7; weir 100 to 113, C.8).

## Requirements

### Requirement: flume's store of deliveries passes weir's pack

flume's store of deliveries, weir's `Store` over the drive store seam's delivery events, SHALL pass every delivery case of weir's pack, over the fakes' drive store and over the LiveStore profile opened speaking every version of the schema (weir 87, 112, 113).

#### Scenario: The pack over the fakes' store

- **WHEN** `weir_pack::conform_deliveries` runs every delivery case of `Pack::embedded()` through flume's store of deliveries over a fresh fake drive store per case
- **THEN** every case passes

#### Scenario: The pack over the state directory

- **WHEN** the same cases run through flume's store of deliveries over a fresh store of the LiveStore profile per case, opened speaking every version of the schema in a fresh scratch state directory
- **THEN** every case passes

### Requirement: Status names only a recorded delivery key

Status, the inbox and a wait SHALL give an end's `delivery`, the key a
recipient confirms it by, only where the store of its place's drive
holds the end's delivery under it, and none while none is held; an end
with a recipient whose delivery is not held SHALL read pending for each
of its recipients with no key and no expiry (43, 56; weir 101, 102).

#### Scenario: A delivery not yet recorded

- **WHEN** a fix's code delivers for `ops` while the fake store of its drive speaks every version but 4, and status is asked
- **THEN** code's end is pending for `ops` with no `delivery` and no `expires_at`; once the store speaks version 4 and the place's next write commits the end's delivery, status names its key, and `ops` confirming that key is taken

### Requirement: A message's delivery key

A message to an address, a role's or a place's agent's, SHALL be recorded as one delivery in flume's store of the host, `flume_host`, keyed `message/<address>/<token>`, the token eight hex characters drawn as a launch's is, its one reader the address, its message a first line naming who sent it, where the sending command reads one, and the words as given, and its expiry `[host] ends_expire` on, a week where that is unset (53, 214, C.7; weir 101, 104).

#### Scenario: A message recorded

- **WHEN** the pane `ops` messages `east/planner` "the nightly job failed" on a host whose `ends_expire` is `48h`
- **THEN** the store of the host holds one `v4.Delivery` of `weir-delivery/3` keyed `message/east/planner/` and eight hex characters, its readers `east/planner` alone, its message `ops messages east/planner:` and the words on the next line, expiring 48 hours after it was recorded, and the store of `local` holds none of it (C.7; weir 101)

#### Scenario: A message from no one the command names

- **WHEN** a command that reads no recipient of its own messages `east/planner`
- **THEN** the delivery's message begins `A message:`

#### Scenario: A message to a place's agent

- **WHEN** the pane `ops` messages `fix--one`, whose launch drew the token `0a1b2c3d`
- **THEN** the store of the host holds one delivery keyed `message/place/fix--one/0a1b2c3d/` and eight hex characters, its one reader `place/fix--one/0a1b2c3d`

### Requirement: flume holds a position for each reader with no storage of its own

flume SHALL hold, in each store, one position in each writer's deliveries for each reader with no storage of its own: none before its first confirm in that store, and then the newest delivery of that writer that its confirms there name. A position SHALL move forward only. No hand-over, read, settle, expiry or restart SHALL move it (`a-reader-keeps-its-own-position`).

#### Scenario: A position moves forward only

- **WHEN** `ops` confirms the delivery numbered 5, then the one numbered 3, both naming it and both in one store
- **THEN** its position in that store stands at 5 after each, and the second commits nothing and answers that the position stands at 5

#### Scenario: A hand-over moves nothing

- **WHEN** an end numbered 2 is handed to `ops` by notice, then by its inbox, then by a wait, none confirming it
- **THEN** `ops`'s position stays none, and the end stays owed to `ops`

#### Scenario: One position in each store

- **WHEN** `ops` is owed an end in the store of an attached drive and a message in the store of the host, and confirms the end's key
- **THEN** its position in the attached drive's store stands at the end's number, its position in the store of the host stays none, and the message stays owed to it

### Requirement: Each delivery is an event of the store of its drive

flume SHALL record each delivery of an end, each hand-over and each confirm of it, and each known name, as an event of version 4 of flume's store, in the store of the drive of the end's place. The event's arguments SHALL be the JSON object that `weir-delivery` spells for it, and flume SHALL spell no field of one (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: An end of an attached drive

- **WHEN** over the fakes, a fix launched naming a drive that the fake host's attachments name delivers its code end for `ops`, `ops` is handed it by notice and confirms it
- **THEN** the fake store of that drive holds a `v4.Delivery` under the end's delivery key, a `v4.Handover` to `ops` by `notice`, a `v4.Confirmation` of the key by `ops` and a `v4.Known` of `ops`, in that order, and the fake store of `local` holds none of them

### Requirement: A host reads only the deliveries its own copy of a store committed

flume SHALL read, hand over, confirm and give in status and the inbox only the delivery events that the host's own copy of each store committed. A delivery that another host of the drive committed SHALL be owed to no recipient of this host, and a confirm of its key SHALL be refused naming the key.

#### Scenario: Another host's delivery to a recipient of the same name

- **WHEN** the fake store of a drive holds a `v4.Delivery` for `ops` that another host's copy committed, and the fake host's session `ops` waits
- **THEN** no notice goes to `ops`, `flume inbox --recipient ops` gives nothing, and `flume confirm --recipient ops` with that key is refused naming the key

### Requirement: flume host holds each claim of a hand-over in flight

flume host SHALL hold each claim of a hand-over in flight, its delivery's key, its recipient, when it was claimed, whether its send is unanswered and the start that carries it, in its memory alone. Every process SHALL claim, read and let go of claims through flume host's socket. A claim SHALL not outlive flume host (75; core.4).

#### Scenario: Two processes claim one batch

- **WHEN** two engines, each reaching flume host's socket, claim the same delivery for `ops` at once
- **THEN** flume host gives the claim to one, refuses it to the other, and gives it back to neither until the first lets it go

#### Scenario: flume host restarts with a claim sending

- **WHEN** a claim of a delivery for `ops` is left sending, flume host restarts, and the next settle reads `ops` waiting
- **THEN** no claim stands, and the settle sends the delivery to `ops` in its batch

### Requirement: flume hands over nothing of a store it cannot read

Where the store of a drive cannot be read, flume SHALL hand over, record and confirm nothing of that store's deliveries, and SHALL give its ends owed with no key, until the store can be read again (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: A store that cannot be read at a settle

- **WHEN** a fix's code end for `ops` is delivered and confirmed by `ops`, the store of its drive then cannot be read, and the place is settled with `ops` waiting
- **THEN** no notice goes to `ops`, nothing is committed, and once the store can be read the end reads delivered to `ops` and no notice goes

### Requirement: A key is refused as unrecorded only where every store was read

Where a store, or the list of the host's drives, could not be read, a confirm or a hand-over of a key that no store read holds SHALL be refused naming the key, what could not be read and why, and saying that nothing was confirmed and that the same command can run again. It SHALL never say that no delivery is recorded (`a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position`).

#### Scenario: A confirm while a store cannot be read

- **WHEN** the store of a drive holds an end for `ops` and cannot be read, a message for `ops` is in the store of the host, and `ops` confirms the end's key, then the message's key and the end's
- **THEN** the first is refused naming the store and why, with nothing confirmed; the second is refused so too, naming the message's key as confirmed; no event is added to the store that was not read; and once it can be read the same confirm is taken

#### Scenario: A hand-over while a store cannot be read

- **WHEN** a delivery for `ops` is handed over while its store cannot be read, and again once it can
- **THEN** the first is refused naming the store and why, and the times of `ops`'s notices stand; the second hands it over

#### Scenario: The host's drives cannot be read

- **WHEN** flume host gives no answer for the drives it serves, and `ops` confirms the key of an end one of them holds
- **THEN** the confirm is refused saying that the drives could not be read and why, and nothing is confirmed

### Requirement: flume's log names each delivery it records

flume's log SHALL name each delivery that a commit records, with its place or its address, its drive, its number, its readers and its expiry, once the store gives it its number, and nothing of its message (43; weir I9).

#### Scenario: Each delivery logged once

- **WHEN** a fix for `ops` lands while no pane holds `ops`, and is settled twice more
- **THEN** the log holds one line for each of the code end and the landing, naming its key, its drive, its number, its place, `ops` and its expiry, and none more for the settles after

### Requirement: An end's delivery key holds its launch's token

An end's delivery SHALL be keyed `<kind>--<name>/<token>/<end key>`, the token eight hex characters that the place's launch took and kept on its record, so no two launches of one place share a key (43, C.7; weir 101).

#### Scenario: A place launched twice

- **WHEN** a fix is launched, its code delivers, it lands and is tidied with nothing pending, and a fix of the same name is launched and its code delivers
- **THEN** the two code ends have two delivery keys, each `fix--<name>/<token>/stage/code/1/delivered` with a token of its own, and the second's delivery is recorded owed to its recipients (weir 101)

### Requirement: A message recorded in the store of local stays there

A message that an earlier release recorded in the store of `local`
SHALL stay a delivery of that store: flume SHALL read, hand over and
confirm it there until it is confirmed or expires, and SHALL copy
nothing of it to the store of the host
(`a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: A message an earlier release recorded

- **WHEN** over the fakes, the store of `local` holds a message to `east/planner` that an earlier release recorded, and `flume inbox --recipient east/planner --confirm` runs
- **THEN** the answer gives the message with `local` as the drive of its store, the store of `local` holds its hand-over and its confirm, the store of the host holds no event of it, and the next `flume inbox --recipient east/planner` gives nothing

### Requirement: A tidied place stays while its ends are owed

A place whose end stands owed to a recipient with no storage of its own SHALL stay on the host, tidied, with its worktree and branch gone. The host SHALL let go of it only once each such recipient's position passes every end (43, 62; weir I9).

#### Scenario: A store that cannot be read

- **WHEN** the unit test `a_tidied_document_stays_while_its_store_cannot_be_read` settles a tidied place whose store of deliveries gives no answer
- **THEN** the place stays, and the host lets go of it only once the store shows its ends confirmed

### Requirement: A delivery's number is its place in its store's order

A delivery's number SHALL be the number that its store's order gives its event, settled once the store's cloud confirmed the event, and flume SHALL make no number of its own. A reader with storage of its own SHALL be given settled numbers alone (`a-reader-keeps-its-own-position`).

#### Scenario: Numbers that skip

- **WHEN** over the fakes, a fix's code end is delivered for `ops` after the fake store of its drive took five events of the place, and a second fix's code end is delivered after it
- **THEN** status gives each end's delivery the number that the fake store gave its `v4.Delivery`, the first greater than 5 and the second greater than the first, and no number between them names a delivery

#### Scenario: An end the cloud has not confirmed

- **WHEN** `flume inbox --after` reads for a reader with storage of its own while the cloud has not confirmed an end
- **THEN** the end is not given, and the number of the read does not pass it

### Requirement: An end is read from its commit

A recipient with no storage of its own SHALL be handed an end as soon as this host committed it, in the order written, with the cloud away too. Its position SHALL be found by the key that its confirmation names, so an end that a later sync numbers anew is handed over once.

#### Scenario: An end before its sync

- **WHEN** the unit test `an_end_the_cloud_has_not_confirmed_is_handed_over_once` hands over an end while the cloud is away, and the cloud then gives it another number
- **THEN** the end is handed over once, and once confirmed it is owed no more

### Requirement: An engine keeps the settled part of a store's deliveries

An engine SHALL read the delivery events of a store whole once, SHALL keep those up to the number that the store says is settled, and SHALL read those after it again at each read. The engines of one process SHALL share what they keep. A store that is opened again SHALL be read whole (`a-reader-keeps-its-own-position`; core.15, core.17).

#### Scenario: Many engines at once

- **WHEN** the unit test `many_engines_at_once_read_a_store_from_0_once` reads one store through many engines at one time
- **THEN** the store is read from 0 once

#### Scenario: A store opened again

- **WHEN** the unit test `a_store_opened_again_is_read_from_0` opens a store again
- **THEN** the next read is of the whole

### Requirement: A host keeps nothing of deliveries beside its stores

flume SHALL keep no document, log or file of deliveries, hand-overs, confirms, positions or claims on the host beside its stores. The state directory SHALL hold no `deliveries.json`, and flume SHALL read none that stands there (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `an-upgrade-of-flume-or-sluice-starts-with-no-state`).

#### Scenario: An end confirmed through the binary

- **WHEN** a fix launched with `--recipient boomdrive` over a scratch repository is dropped, and `boomdrive` confirms its end's delivery key with `flume confirm`
- **THEN** the scratch state directory holds no `deliveries.json`, and the next `flume inbox --recipient boomdrive` gives nothing
