# Spec Delta

## ADDED Requirements

### Requirement: The profile keeps the checked events that have their place for good

While a store is open, the profile SHALL keep each event that it read and checked and that has its place in the store's order for good. Every read of the store SHALL share them, and SHALL read and check only the events after them. A store that shuts and opens again SHALL be read from its start (`a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: Reads of a store with no backend

- **WHEN** the test `a_store_is_read_once_while_it_is_open` commits the events of 20 places to a store of `local`, reads every place, its events, the offers, the live controls and the deliveries twice, commits one event and reads them again
- **THEN** the first pass reads and checks each event of the log once, the second reads no row, the third reads the one new row, and each pass gives what a value that kept nothing gives

#### Scenario: The store opened again

- **WHEN** the same store is shut, opened again and read
- **THEN** each event is read and checked once more, and the reads give the same

### Requirement: The border is read before the events

The profile SHALL keep an event only up to the border, the head that the store's object confirmed, and in a store with no backend every event that it read. It SHALL read the border before the events. It SHALL give the events after the border too, and read them anew once the log moved. The border SHALL be a number of the store's log, never of a table's row (`a-reader-keeps-its-own-position`).

#### Scenario: Another computer's event comes first

- **WHEN** the test `a_read_with_a_cloud_gives_what_a_read_from_nothing_gives` commits a place's event to a store that syncs with weir's fake cloud, which holds the push, reads the place, has the cloud write another computer's event of that place, and reads again before and after the push is taken
- **THEN** each read equals the read of a value that kept nothing, the other computer's event stands before ours, and no event that waited for the cloud was kept at its earlier number

#### Scenario: A border that moves during a read

- **WHEN** the unit test `the_border_is_read_before_the_rows` has the cloud confirm an event between the profile's read of the border and its read of the log
- **THEN** that read gives the event and keeps it not, and the next read keeps it at its number

### Requirement: The kept events give each place the events of its tables

The profile SHALL give each place the events that the store's materializers keep for it, in the same order, an event that names its run alone among them.

#### Scenario: Each event of the definition

- **WHEN** the test `the_kept_events_are_those_of_the_tables` commits the examples of each event of a place and of the store of the host
- **THEN** the events that the profile gives of each place are those that the table of the places' events holds, in its order

## MODIFIED Requirements

### Requirement: The tables are what the events mean

The places that the profile gives SHALL equal the places that flume's fold of the same events gives, for every event of version 1. What the profile gives of a place SHALL hold its launch's facts and its end, each run and each end of a run, each question once by its key, with its id, its time, its words now, its moves now, its last hold and when it ended, and its answer, and each move with its answer. The store SHALL keep a place after its end.

#### Scenario: Each event of a place

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event of a place, in an order the fold reads, through the profile and through the fold, a hold's end and a change of words among them
- **THEN** the profile's `places` equals the fold's, and an answer of a question the store never asked is refused, naming the question

### Requirement: The profile reads one place

The profile SHALL give one place's facts by its id, as `places` gives that place, or none where the store does not hold it.

#### Scenario: One place

- **WHEN** the test `a_place_reads_as_places_gives_it` commits two places' launches through the profile and reads each by its id, and an id it does not hold
- **THEN** each read equals that place in `places`, and the id it does not hold reads as none

## REMOVED Requirements

### Requirement: The profile reads some places in one query of each table

**Reason**: The profile answers from the events that it keeps, so a read of some places queries no table.

**Migration**: `The profile keeps the checked events that have their place for good` says what a read of any places costs.
