# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: An end's delivery key holds its launch's token

An end's delivery SHALL be keyed `<kind>--<name>/<token>/<end key>`, the token eight hex characters that the place's launch took and kept on its record, so no two launches of one place share a key (43, C.7; weir 101).

#### Scenario: A place launched twice

- **WHEN** a fix is launched, its code delivers, it lands and is tidied with nothing pending, and a fix of the same name is launched and its code delivers
- **THEN** the two code ends have two delivery keys, each `fix--<name>/<token>/stage/code/1/delivered` with a token of its own, and the second's delivery is recorded owed to its recipients (weir 101)

## REMOVED Requirements

### Requirement: A tidy removes a place's own document only once the document kept for its owed ends stands

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A tidied place stays while its ends are owed".

### Requirement: A delivery's number is its place in its store's settled order

**Reason**: A reader with no storage of its own reads an end before its number is settled.

**Migration**: The requirement "A delivery's number is its place in its store's order".

### Requirement: An engine reads a store's deliveries after the last number it read

**Reason**: The order after the settled number can still change.

**Migration**: The requirement "An engine keeps the settled part of a store's deliveries".

### Requirement: No host keeps a document of deliveries

**Reason**: Its scenario of a kept document, or of a maker that is gone, is not so.

**Migration**: The requirement "A host keeps nothing of deliveries beside its stores".
