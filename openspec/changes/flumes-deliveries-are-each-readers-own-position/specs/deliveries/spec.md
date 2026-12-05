## MODIFIED Requirements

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

### Requirement: A place's deliveries are let go of only once no document of it stands

flume SHALL let go of an end's delivery only once each reader it names
has its position at or past the delivery's number, none of them is a
reader with storage of its own, and no document of its place stands: by
the act that removes the place's last document, or by a host's settle
that reads no document of its place in two reads of every place, the
second begun once the first ended. A tidy SHALL remove a place's own
document only once the document kept for its owed ends stands, and
otherwise keep it, flume's log saying why, for the next settle to tidy
again (43, 62; weir I9).

#### Scenario: Kept until each recipient confirms

- **WHEN** a fix for `ops` and `boomdrive` lands, both confirm its code end and `ops` its landing, and the host is settled and tidied again and again
- **THEN** the tidied document stays owed to `boomdrive`, both deliveries stay recorded and status names each key, code's delivered to both and the landing owed to `boomdrive`, no second notice goes to `ops`, and nothing is let go of until `boomdrive` confirms the landing, whereupon the next settle removes the document and lets go of both

#### Scenario: A document a tidy moves while every place is read

- **WHEN** a host's let-go of the gone reads every place, and between its listing and its reads a tidy writes the document it keeps for the place's owed ends and removes the place's own, whose done delivery the host's deliveries hold
- **THEN** the delivery is kept; once no document of the place stands, the next let-go lets go of it

#### Scenario: A kept document not written

- **WHEN** a fix for `ops` lands while no pane holds `ops` and the document kept for its ends cannot be written
- **THEN** the place's own document stays, status giving its ends owed to `ops` with their keys and flume's log saying why, and the next settle writes the document kept, owed to `ops`, and removes the place's own

#### Scenario: A delivery that names a reader with storage

- **WHEN** the host names `runner` a reader with storage of its own, a fix for `ops` and `runner` lands, `ops` confirms its landing, and the host is settled and tidied
- **THEN** the place's documents are removed, both deliveries stay in the host's deliveries, and `flume inbox --recipient runner --after 0` gives both

### Requirement: flume's log names each delivery recorded and let go of

flume's log SHALL name each delivery a write of the host's deliveries
records, with its place, its number, its readers and its expiry, and
each delivery one lets go of, with the readers whose positions passed it
and why, each once the write lands, and nothing of a delivery's message
(43, 62; weir I9).

#### Scenario: Each delivery logged as it is recorded and let go of

- **WHEN** a fix for `ops` lands while no pane holds `ops`, is settled twice more, and `ops` then confirms its landing and the host is settled
- **THEN** the log holds one line for each of the code end and the landing as recorded, naming its key, its number, its place, `ops` and its expiry, none more for the settles after, and one line for each as let go of, naming its key, `ops` and the removed document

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

## ADDED Requirements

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
