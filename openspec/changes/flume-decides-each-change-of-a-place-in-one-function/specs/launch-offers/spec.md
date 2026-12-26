# Spec Delta

## ADDED Requirements

### Requirement: An offer waits while the merge queue cannot be read

While the merge queue cannot be read for an offer's branch, flume host SHALL leave the offer untaken and undeclined, and SHALL leave a settled take with no place and no end. A settled take SHALL be left so too while the host's fetcher refuses the head of its base; a base that its remote lacks SHALL end it refused. Each later look SHALL decide it again under its lease, and flume host's log SHALL say once why it waits.

#### Scenario: The merge queue away for some minutes

- **WHEN** the engine's scenario "launch offers: while the merge queue cannot be read" decides an offer three times while the queue cannot be read, once while it can, and its settled take three times while it cannot
- **THEN** the store holds no decline and no end, the log names each wait once, and the next look with the queue back launches one place

#### Scenario: The fetcher away as a take is launched

- **WHEN** the engine's scenario "launch offers: while the fetcher refuses the head of its base" looks three times at a settled take while the fetcher refuses, and again once it answers
- **THEN** the store holds no end while it refuses, the log says once why, and the next look launches one place, or ends the take refused where the remote holds the base no more

### Requirement: An offer that asks for a hold is refused

flume SHALL refuse an offer whose `hold_submission` is true, with the words that work has no hold.

#### Scenario: An offer that asks for a hold
- **WHEN** the test `no_command_takes_a_hold` brings an offer whose `hold_submission` is true
- **THEN** no place is made, and the refusal says that work has no hold

## MODIFIED Requirements

### Requirement: A replaced lease drops its place

Where the store's settled order offers a place's launch at a newer lease's number, flume host SHALL drop the place as a drop does, committing its `PlaceEnded` `dropped` under its own lease first (`a-host-has-no-runner`, `a-launch-granted-again-starts-from-its-base`). While an older place of the launch cannot be dropped or stands untidied, or its branch is kept, flume host SHALL leave the newer lease, and SHALL say in its log and in status what it waits on.

#### Scenario: An offer at the next number

- **WHEN** the engine scenario `a_replaced_lease_drops_its_place` launches a place from a take of lease 1, then brings an offer of the same launch at lease 2 and settles
- **THEN** the store holds the place ended `dropped` under lease 1, before any take of lease 2, and its agent is ended and its place removed as a drop removes them

#### Scenario: An old place that holds files

- **WHEN** the engine scenario `a_newer_lease_waits_for_an_old_place_with_files` offers a launch at lease 2 while its place holds a file that is not committed, with its end and without, and then the file goes
- **THEN** lease 2 is not taken while the place stands, its status names the folder and the file, and the launch is launched once the place is gone

#### Scenario: An old place that had commits

- **WHEN** the engine scenario `a_newer_lease_waits_for_a_kept_branch` offers a launch at lease 2 whose place at lease 1, a fix and then a base place, holds work that its base lacks, and then the branch goes
- **THEN** the old place is dropped and tidied and its branch is kept, lease 2 waits and status names the branch and the launch, and the launch is launched once the branch is gone

#### Scenario: A base place's branch that is gone from its remote

- **WHEN** the engine scenario `a_newer_lease_waits_for_no_branch_that_is_gone` offers a base place's launch at lease 2 while the host's copy still names the branch of lease 1, which its remote no longer holds
- **THEN** the host's fetcher is asked for the branch at the first look and then once in five minutes, and lease 2 is taken once the remote answers that it holds no such branch

#### Scenario: A place on the old one's branch that does not read

- **WHEN** the engine scenario `a_newer_lease_waits_for_a_place_that_does_not_read` offers the launch of a base place again while a place on its branch does not read, and a caller then drops that place by force
- **THEN** the base place stands and lease 2 waits, and it is taken after the forced drop

### Requirement: A place from an offer runs the offer's launch under its lease

A place launched from a take SHALL have the take's place id and run in the host's clone of the offer's repository, in the offer's drive, with the offer's kind, name, brief, base, stream, priority and intent, where the offer gives each. Its `PlaceLaunched` and each later event of the place SHALL name the lease (`each-leased-event-names-its-lease-and-each-act-runs-once`, `a-places-drive-is-the-one-its-launch-names`).

#### Scenario: The offer's launch

- **WHEN** the engine scenario `a_place_runs_the_offers_launch_under_its_lease` launches a place from a settled take of an offer of `acme/atlas`, the kind `flume/fix@2`, the name `store-drives` and a brief, and the place's code stage starts
- **THEN** status gives the place in the fake host's clone of `acme/atlas`, of that kind, name and brief, in the store's drive, and its `PlaceLaunched` and its `StageStarted` each name the launch and the lease's number
