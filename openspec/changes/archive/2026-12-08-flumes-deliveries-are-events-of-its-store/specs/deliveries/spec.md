## ADDED Requirements

### Requirement: Each delivery is an event of the store of its drive

flume SHALL record each delivery of an end, each hand-over and each confirm of it, and each known name, as an event of version 4 of flume's store, in the store of the drive of the end's place. The event's arguments SHALL be the JSON object that `weir-delivery` spells for it, and flume SHALL spell no field of one (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: An end of an attached drive

- **WHEN** over the fakes, a fix launched naming a drive that the fake host's attachments name delivers its code end for `ops`, `ops` is handed it by notice and confirms it
- **THEN** the fake store of that drive holds a `v4.Delivery` under the end's delivery key, a `v4.Handover` to `ops` by `notice`, a `v4.Confirmation` of the key by `ops` and a `v4.Known` of `ops`, in that order, and the fake store of `local` holds none of them

### Requirement: A delivery's number is its place in its store's settled order

A delivery's number SHALL be the number that its store's settled order gives its event, and flume SHALL make no number of its own. A recipient's position, what is owed and the last number of a read SHALL each count that order (`a-reader-keeps-its-own-position`).

#### Scenario: Numbers that skip

- **WHEN** over the fakes, a fix's code end is delivered for `ops` after the fake store of its drive took five events of the place, and a second fix's code end is delivered after it
- **THEN** status gives each end's delivery the number that the fake store gave its `v4.Delivery`, the first greater than 5 and the second greater than the first, and no number between them names a delivery

### Requirement: No host keeps a document of deliveries

flume SHALL keep no document, log or file of deliveries, hand-overs, confirms, positions or claims on the host beside its stores. The state directory SHALL hold no `deliveries.json`, and flume SHALL read none that an earlier release left (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `an-upgrade-of-flume-or-sluice-starts-with-no-state`).

#### Scenario: An end confirmed through the binary

- **WHEN** a fix launched with `--recipient boomdrive` over a scratch repository is dropped, and `boomdrive` confirms its end's delivery key with `flume confirm`
- **THEN** the scratch state directory holds no `deliveries.json`, and the next `flume inbox --recipient boomdrive` gives nothing

#### Scenario: A document an earlier release left

- **WHEN** the scratch state directory holds a `deliveries.json` that owes an end to `ops`, and `flume inbox --recipient ops` runs
- **THEN** the answer gives nothing owed, and the file is as it was

### Requirement: A host reads only the deliveries its own copy of a store committed

flume SHALL read, hand over, confirm and give in status and the inbox only the delivery events that the host's own copy of each store committed. A delivery that another host of the drive committed SHALL be owed to no recipient of this host, and a confirm of its key SHALL be refused naming the key.

#### Scenario: Another host's delivery to a recipient of the same name

- **WHEN** the fake store of a drive holds a `v4.Delivery` for `ops` that another host's copy committed, and the fake host's session `ops` waits
- **THEN** no notice goes to `ops`, `flume inbox --recipient ops` gives nothing, and `flume confirm --recipient ops` with that key is refused naming the key

### Requirement: An engine reads a store's deliveries after the last number it read

An engine SHALL read the delivery events of a store whole once, and then only those after the last number it read, keeping what it read for as long as it runs. It SHALL work out what each store owes once for each number read and each second of the host's clock (`a-reader-keeps-its-own-position`; core.15, core.17).

#### Scenario: A watch's settle over three pending places

- **WHEN** three fixes for `ops` are delivered while its pane asks, the pane then waits, and a watch's settle runs, then another with nothing committed since, then another after a second command confirms one of the ends
- **THEN** the first settle hands every end to `ops` and reads the store's delivery events from the start once, the second reads none after its last number, and the third reads only the confirm after it and sends no notice again (43, 75, 225)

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

### Requirement: flume's log names each delivery it records

flume's log SHALL name each delivery that a commit records, with its place or its address, its drive, its number, its readers and its expiry, once the store gives it its number, and nothing of its message (43; weir I9).

#### Scenario: Each delivery logged once

- **WHEN** a fix for `ops` lands while no pane holds `ops`, and is settled twice more
- **THEN** the log holds one line for each of the code end and the landing, naming its key, its drive, its number, its place, `ops` and its expiry, and none more for the settles after

### Requirement: An end's delivery key holds its launch's token

An end's delivery SHALL be keyed `<kind>--<name>/<token>/<end key>`, the token eight hex characters that the place's launch took and kept on its record, so no two launches of one place share a key. flume SHALL give no token to a place's document that holds none (43, C.7; weir 101).

#### Scenario: A place launched twice

- **WHEN** a fix is launched, its code delivers, it lands and is tidied with nothing pending, and a fix of the same name is launched and its code delivers
- **THEN** the two code ends have two delivery keys, each `fix--<name>/<token>/stage/code/1/delivered` with a token of its own, and the second's delivery is recorded owed to its recipients (weir 101)

## MODIFIED Requirements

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

- **WHEN** a fix's code delivers for `ops` while the fake store of its drive speaks versions 1 and 2, and status is asked
- **THEN** code's end is pending for `ops` with no `delivery` and no `expires_at`; once the store speaks version 4 and the place's next write commits the end's delivery, status names its key, and `ops` confirming that key is taken

### Requirement: A message's delivery key

A message to a role's address SHALL be recorded as one delivery in the
store of the drive `local`, keyed `message/<stream>/<role>/<token>`, the
token eight hex characters drawn as a launch's is, its one reader the
address, its message a first line naming who sent it, where the sending
command reads one, and the words as given, and its expiry `[host]
ends_expire` after it was recorded, a week where that is unset (53,
214, C.7; weir 101, 104).

#### Scenario: A message recorded

- **WHEN** the pane `ops` messages `east/planner` "the nightly job failed" on a host whose `ends_expire` is `48h`
- **THEN** the store of `local` holds one `v4.Delivery` of `weir-delivery/3` keyed `message/east/planner/` and eight hex characters, its readers `east/planner` alone, its message `ops messages east/planner:` and the words on the next line, expiring 48 hours after it was recorded (C.7; weir 101)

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

- **WHEN** `ops` is owed an end in the store of an attached drive and a message in the store of `local`, and confirms the end's key
- **THEN** its position in the attached drive's store stands at the end's number, its position in `local`'s store stays none, and the message stays owed to it

## REMOVED Requirements

### Requirement: The host's deliveries are one document of weir's records

**Reason**: Each delivery, hand-over, confirm and known name is an event of the store of its place's drive (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`), as "Each delivery is an event of the store of its drive" says.
**Migration**: None in code. The release is breaking, and its notes name the host's reset (`an-upgrade-of-flume-or-sluice-starts-with-no-state`).

### Requirement: The claims kept beside the host's deliveries

**Reason**: No host keeps a document of deliveries. flume host holds each claim in its memory, as "flume host holds each claim of a hand-over in flight" says.
**Migration**: None. A claim lives only while flume host runs.

### Requirement: A message's delivery is let go of once its reader confirmed it

**Reason**: A store's log keeps every event, and flume keeps no table of deliveries to drop from (`a-prune-keeps-each-readers-position-and-the-logs-last-number`).
**Migration**: None.

### Requirement: An engine reads the host's deliveries once for each version

**Reason**: No document of deliveries is left to read. An engine reads each store's delivery events after the last number it read, as "An engine reads a store's deliveries after the last number it read" says.
**Migration**: None.

### Requirement: A document stands while it is kept, whether or not flume's store reads its place

**Reason**: flume lets go of no delivery, so no let-go reads whether a document stands.
**Migration**: None.

### Requirement: Each delivery takes the next number of the host's feed

**Reason**: A delivery's number is its place in its store's settled order, as "A delivery's number is its place in its store's settled order" says.
**Migration**: None.

### Requirement: A deliveries document written before loses nothing owed

**Reason**: No release reads a delivery log of an earlier form (`flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir`).
**Migration**: The release's notes name the host's reset.

### Requirement: An end's delivery is let go of only once no document of its place stands

**Reason**: flume lets go of no delivery. A tidied place's document stays while an end is owed, as end-delivery's "A tidied place's document stays while an end is pending for a recipient" says.
**Migration**: None.

### Requirement: flume's log names each delivery recorded and let go of

**Reason**: Nothing is let go of. flume's log names each delivery it records, as "flume's log names each delivery it records" says.
**Migration**: None.

### Requirement: An end's delivery key

**Reason**: A place's document written before the token is state of an earlier release, which no release reads (`an-upgrade-of-flume-or-sluice-starts-with-no-state`). "An end's delivery key holds its launch's token" holds the key's form.
**Migration**: The release's notes name the host's reset.
