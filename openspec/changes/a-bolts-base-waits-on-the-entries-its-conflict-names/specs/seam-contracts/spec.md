## ADDED Requirements

### Requirement: A conflict names the entries it was contested with

The merge-queue seam SHALL give a submission's or a take's conflict, on
its record and its outcome, with each entry it was contested with, by
its id and what submitted it, none where it met its base itself; and a
forecast's conflict SHALL give each entry ahead it meets the same way,
beside the words that name them (112, 203, 210; sluice 65).

#### Scenario: A conflict with an entry ahead

- **WHEN** the merge queue seam's scenario "a conflict's outcome names the entries it was contested with" runs over a profile whose record finds a submission in conflict with an entry ahead of it, and over one whose submission meets the base itself
- **THEN** the first outcome and its record name that entry by its id and what submitted it, and the second names none (112, 203)

### Requirement: The merge queue's read-entry

The merge-queue seam SHALL give read-entry: given a repository, a
branch and the id of an entry of that branch's queue, the entry with
its state, whoever made it, or none where the merge queue holds no such
entry, or that it could not be read. It SHALL read that entry alone and
move nothing. A profile that cannot read an entry by its id SHALL say
it could not (203; core.2; sluice 65).

#### Scenario: An entry read by its id

- **WHEN** the merge queue seam's scenario "read-entry gives an entry by its id until it is decided" submits a branch to its base, reads it by its id, lands it and reads it again, then reads an id no entry holds
- **THEN** the first read gives the entry waiting or under test, the second gives it landed with its commit, and the third gives none (203)

#### Scenario: A profile that keeps the seam's default

- **WHEN** the unit test `a_merge_queue_that_keeps_the_seams_default_reads_no_entry` asks read-entry of a merge queue that implements none
- **THEN** it answers could not read, naming the entry and that its profile cannot read an entry by its id (203)

### Requirement: The types of a conflict's entries and a base place's wait on them

`flume-seams` SHALL hold the entry a conflict names, the entries on a
conflict's state, outcome and forecast, the base place's wait on its
contested entries on `HeldState`, each fix's revision of the base on
`BaseFix`, and whether a base place follows every take of its branch on
`TakeHeld`, each written and read back by its round trip. A held state
written before SHALL read waiting on no entry, its fixes holding no
revision and following no take (61, 203, 212).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a conflict's state and outcome naming two entries, a forecast naming one, a held state waiting on an entry, a fix holding its revision and a take followed, and reads each back, and reads a held state written before this change
- **THEN** each reads as written, and the held state written before reads waiting on no entry, its fixes holding no revision, and following no take (61)
