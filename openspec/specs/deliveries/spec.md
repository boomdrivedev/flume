# deliveries Specification

## Purpose
flume's store of weir's deliveries, the form of what a place's end owes
each recipient: the host's one document of weir's records, written
through `weir-delivery` by compare-and-set and held to weir's pack, and
an end's delivery key, `<kind>--<name>/<token>/<end key>` (43, C.7;
weir 100 to 113, C.8).

## Requirements

### Requirement: The host's deliveries are one document of weir's records

flume SHALL keep every record of weir's delivery form for the ends and
messages of the host's places in one host document, the host's feed, in
the order added, each spelled by `weir-delivery`'s JSON and read back
through it, written whole by compare-and-set, every record or none; and
SHALL write no record but through weir's calls over the records it read
at the version it writes at (C.7; core.4, core.16;
`flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir`).

#### Scenario: A delivery, a hand-over and a confirmation round-trip

- **WHEN** a delivery, a hand-over, a confirm and a known name are written to the host's deliveries document and read back
- **THEN** each reads back as written, in order, each naming its format, the delivery with its number, and the document's JSON holds each record as weir's JSON spells it

#### Scenario: Two writes at one version

- **WHEN** two engines over one store each confirm an end as `ops` at the version both read
- **THEN** one write lands, the other reads the version moved, reads again and writes what weir's confirm gives over what it read, so `ops`'s position stands once at the end's number and its name is known once (75)

### Requirement: flume's store of deliveries passes weir's pack

flume's store of deliveries, weir's `Store` over the store seam, SHALL
pass every delivery case of weir's pack, over the fakes' store and over
the host's state directory (weir 87, 112, 113).

#### Scenario: The pack over the fakes' store

- **WHEN** `weir_pack::conform_deliveries` runs every delivery case of `Pack::embedded()` through flume's store of deliveries over a fresh fake store per case
- **THEN** every case passes

#### Scenario: The pack over the state directory

- **WHEN** the same cases run through flume's store of deliveries over a fresh scratch state directory per case
- **THEN** every case passes, and each document is readable by the host's user alone

### Requirement: An end's delivery key

An end's delivery SHALL be keyed `<kind>--<name>/<token>/<end key>`, the
token eight hex characters a place's launch took and kept on its record,
so no two launches of one place share a key; a place's document written
with no token SHALL be given one by the first settle that writes it
(43, C.7; weir 101).

#### Scenario: A place launched twice

- **WHEN** a fix is launched, its code delivers, it lands and is tidied with nothing pending, and a fix of the same name is launched and its code delivers
- **THEN** the two code ends have two delivery keys, each `fix--<name>/<token>/stage/code/1/delivered` with a token of its own, and the second's delivery is recorded owed to its recipients (weir 101)

#### Scenario: A place written before the token

- **WHEN** a live place's document written with no token is settled
- **THEN** that settle's write gives it a token, and its ends' deliveries are keyed by it

### Requirement: Status names only a recorded delivery key

Status, the inbox and a wait SHALL give an end's `delivery`, the key a
recipient confirms it by, only where the host's deliveries record the
end's delivery under it, and none while none is recorded; an end with a
recipient whose delivery is not recorded SHALL read pending for each of
its recipients with no key and no expiry (43, 56; weir 101, 102).

#### Scenario: A delivery not yet recorded

- **WHEN** a fix's code delivers for `ops` while the host's deliveries refuse every write, and status is asked
- **THEN** code's end is pending for `ops` with no `delivery` and no `expires_at`; once the next settle records it, status names its key, and `ops` confirming that key is taken

### Requirement: flume's log names each delivery recorded and let go of

flume's log SHALL name each delivery a write of the host's deliveries
records, with its place, its number, its readers and its expiry, and
each delivery one lets go of, with the readers whose positions passed it
and why, each once the write lands, and nothing of a delivery's message
(43, 62; weir I9).

#### Scenario: Each delivery logged as it is recorded and let go of

- **WHEN** a fix for `ops` lands while no pane holds `ops`, is settled twice more, and `ops` then confirms its landing and the host is settled
- **THEN** the log holds one line for each of the code end and the landing as recorded, naming its key, its number, its place, `ops` and its expiry, none more for the settles after, and one line for each as let go of, naming its key, `ops` and the removed document

### Requirement: A message's delivery key

A message to a role's address SHALL be recorded as one delivery keyed
`message/<stream>/<role>/<token>`, the token eight hex characters drawn
as a launch's is, its one reader the address, its message a first line
naming who sent it, where the sending command reads one, and the words
as given, and its expiry `[host] ends_expire` after it was recorded, a
week where that is unset (53, 214, C.7; weir 101, 104).

#### Scenario: A message recorded

- **WHEN** the pane `ops` messages `east/planner` "the nightly job failed" on a host whose `ends_expire` is `48h`
- **THEN** the host's deliveries hold one `weir-delivery/1` keyed `message/east/planner/` and eight hex characters, its readers `east/planner` alone, its message `ops messages east/planner:` and the words on the next line, expiring 48 hours after it was recorded (C.7; weir 101)

#### Scenario: A message from no one the command names

- **WHEN** a command that reads no recipient of its own messages `east/planner`
- **THEN** the delivery's message begins `A message to east/planner:`

### Requirement: The claims kept beside the host's deliveries

The host's deliveries document SHALL hold, beside its records, each
claim of a delivery being handed: its delivery's key, its recipient,
when it was claimed and whether its send is unanswered, written with the
records by compare-and-set and read with none in a document written
before; weir's pack SHALL still pass over the document's records, and
no claim SHALL be spelled as a weir record (75, C.7; weir 112, 113;
core.4).

#### Scenario: A claim round-trips

- **WHEN** a deliveries document holding two records and a claim still sending is written and read back
- **THEN** it reads back equal, and a document written before, with no claims, reads with none

#### Scenario: weir's pack over a document with claims

- **WHEN** weir's pack runs over flume's store of deliveries holding claims
- **THEN** it passes, reading the records alone (weir 113)

### Requirement: A message's delivery is let go of once its reader confirmed it

flume SHALL let go of a message's delivery, with its hand-overs, once
its one reader's position stands at or past its number, at the next
settle of every place, and SHALL keep it while it lies past that
position, expired or not, and while its reader is a reader with storage
of its own; its log SHALL name it as it names an end's (43; weir I9).

#### Scenario: Confirmed, then let go of

- **WHEN** a message at `east/planner` is handed to the address, confirmed by it, and the host is settled
- **THEN** the delivery and its hand-overs are gone from the host's deliveries, the address's position and known name kept, and the log names it let go of with `east/planner`

#### Scenario: Passed by a later confirm

- **WHEN** a message at `east/planner` is handed to the address and not confirmed, the address then confirms an end whose delivery was recorded after the message, and the host is settled
- **THEN** the message's delivery is let go of, and the log names it with `east/planner`

#### Scenario: Expired and kept

- **WHEN** a message at `east/planner` is past its expiry and never confirmed, and the host is settled
- **THEN** it stays owed, status giving it expired with its reader

### Requirement: An engine reads the host's deliveries once for each version

An engine SHALL read the host's deliveries document whole only where
its version moved since the engine last read or wrote it, reading the
version alone before each ask, and SHALL work out what the deliveries
owe once for each version and each second of the host's clock; a write
of the engine's SHALL leave it holding what it wrote at the version the
write gave, and a write refused as moved SHALL read the document again
before it asks again (43, 75, 225, C.7; core.15, core.17).

#### Scenario: A watch's settle over three pending places

- **WHEN** three fixes for `ops` are delivered while its pane asks, the pane then waits, and a watch's settle runs, then another with nothing written since, then another after a second command confirms one of the ends
- **THEN** the first settle hands every end to `ops` and reads the host's deliveries whole once, the second reads them whole none, and the third reads them whole once and sends no notice again (43, 75, 225)

### Requirement: A document stands while it is kept, whether or not flume's store reads its place

A host's let-go of the gone SHALL read whether a document of a place
stands from the documents as the store seam keeps them, never through
their join with flume's store. A document SHALL stand while it is kept,
whether or not the store of its drive can be read or holds its place.
A done delivery SHALL be a standing place's while a standing document
holds the token that its key names (43, 62; weir 107, I9).

#### Scenario: A drive's store that cannot be read

- **WHEN** the unit test `a_done_delivery_of_a_place_whose_drive_store_cannot_be_read_is_kept` holds a document of a place, token `0a1b2c3d`, whose delivery `ops` confirmed, while the store of the place's drive cannot be read, and lets go of the gone twice; then removes the document and lets go of the gone again
- **THEN** the delivery stays recorded after both let-gos, and flume's log names nothing let go of; once the document is removed, the next let-go lets go of the delivery, and flume's log names it with `ops` and `no document of its place stands`

#### Scenario: A document whose place flume's store does not hold

- **WHEN** the unit test `a_done_delivery_of_a_place_the_drive_store_holds_no_launch_of_is_kept` holds a document of a place, token `0a1b2c3d`, whose delivery `ops` confirmed, while the store of the place's drive can be read and holds no launch of the place, and lets go of the gone
- **THEN** the delivery stays recorded, and flume's log names nothing let go of

### Requirement: Each delivery takes the next number of the host's feed

Each delivery of an end or a message SHALL take, when it is recorded,
the next number of the host's feed: one past the highest number the feed
ever gave, so no two deliveries share a number and no let-go frees a
number to give again
(`a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position`).

#### Scenario: Numbered in order

- **WHEN** on a host whose deliveries are empty, a fix's code end, a message to `east/planner` and the fix's landing are recorded in that order
- **THEN** their deliveries read the numbers 1, 2 and 3

#### Scenario: A number after a let-go

- **WHEN** the deliveries numbered 1 to 3 are let go of, every reader's position past them and no document of their places standing, and a new end is recorded
- **THEN** its delivery takes the number 4

### Requirement: flume holds a position for each reader with no storage of its own

flume SHALL hold, in the host's deliveries, one position for each reader
with no storage of its own: none before its first confirm, and then the
number of the delivery its furthest confirm named. A position SHALL move
forward only. No hand-over, read, settle, expiry or restart SHALL move
it (`a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position`).

#### Scenario: A position moves forward only

- **WHEN** `ops` confirms the delivery numbered 5, then the one numbered 3, both naming it
- **THEN** its position stands at 5 after each, and the second writes nothing and answers that the position stands at 5

#### Scenario: A hand-over moves nothing

- **WHEN** an end numbered 2 is handed to `ops` by notice, then by its inbox, then by a wait, none confirming it
- **THEN** `ops`'s position stays none, and the end stays owed to `ops`

### Requirement: A deliveries document written before loses nothing owed

A host's deliveries document written by an earlier flume, its
confirmations kept for each key, SHALL read through weir's reader of the
earlier form with each delivery numbered in the order added, no delivery
then owed to a reader past that reader's position, and every hand-over
kept, so no notice goes again for an end handed before (core.17;
`every-record-names-its-format-and-major`).

#### Scenario: A host's deliveries upgraded

- **WHEN** a deliveries document of the earlier form holds three deliveries for `ops`, the first and the third confirmed by `ops` and the second handed to `ops` by notice and not confirmed, and the host is settled
- **THEN** the three read numbered 1, 2 and 3, the second reads owed to `ops`, no notice goes to `ops`, and settling again writes nothing more

### Requirement: An end's delivery is let go of only once no document of its place stands

flume SHALL let go of an end's delivery only once each reader it names
has its position at or past the delivery's number, none of them is a
reader with storage of its own, and no document of its place stands: by
the act that removes the place's last document, or by a host's settle
that reads no document of its place in two reads of every place, the
second begun once the first ended (43, 62; weir I9).

#### Scenario: Kept until each recipient confirms

- **WHEN** a fix for `ops` and `boomdrive` lands, both confirm its code end and `ops` its landing, and the host is settled and tidied again and again
- **THEN** the tidied document stays owed to `boomdrive`, both deliveries stay recorded and status names each key, code's delivered to both and the landing owed to `boomdrive`, no second notice goes to `ops`, and nothing is let go of until `boomdrive` confirms the landing, whereupon the next settle removes the document and lets go of both

#### Scenario: A document a tidy moves while every place is read

- **WHEN** a host's let-go of the gone reads every place, and between its listing and its reads a tidy writes the document it keeps for the place's owed ends and removes the place's own, whose done delivery the host's deliveries hold
- **THEN** the delivery is kept; once no document of the place stands, the next let-go lets go of it

#### Scenario: A delivery that names a reader with storage

- **WHEN** the host names `runner` a reader with storage of its own, a fix for `ops` and `runner` lands, `ops` confirms its landing, and the host is settled and tidied
- **THEN** the place's documents are removed, both deliveries stay in the host's deliveries, and `flume inbox --recipient runner --after 0` gives both

### Requirement: A tidy removes a place's own document only once the document kept for its owed ends stands

A tidy SHALL remove a place's own document only once the document kept
for its owed ends stands, and otherwise SHALL keep it, flume's log saying
why, for the next settle to tidy again (43, 62; weir I9).

#### Scenario: A kept document not written

- **WHEN** a fix for `ops` lands while no pane holds `ops` and the document kept for its ends cannot be written
- **THEN** the place's own document stays, status giving its ends owed to `ops` with their keys and flume's log saying why, and the next settle writes the document kept, owed to `ops`, and removes the place's own
