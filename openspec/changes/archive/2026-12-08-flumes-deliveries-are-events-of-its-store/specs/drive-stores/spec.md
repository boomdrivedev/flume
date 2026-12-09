## ADDED Requirements

### Requirement: A store that does not speak version 4 is given no delivery event

flume SHALL commit an event of version 4 only to a store that speaks version 4, as the drive store seam says. For a store that does not, flume SHALL record no delivery, hand-over or confirm, and its ends SHALL read owed with no key (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).

#### Scenario: A store that speaks versions 1 and 2

- **WHEN** over the fakes, a fix for `ops` whose fake drive store speaks versions 1 and 2 delivers its code end, with `ops` waiting
- **THEN** the fake drive store's log holds the run's `StageEnded` and no event of version 4, the fake refused no commit, no notice goes to `ops`, and status gives the end owed to `ops` with no key

### Requirement: An end's delivery is committed with the write that records the end

Each write of a place's held state SHALL commit, in one batch with the run ends it records and before the write, a `v4.Delivery` for each end with recipients whose delivery the held state does not mark recorded, and the write SHALL mark it. Where the store refuses, flume SHALL write nothing, and the next settle SHALL read the end again (`a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone`).

#### Scenario: A code end and its delivery

- **WHEN** a fix's code stage delivers over the fakes for `ops`
- **THEN** the fake drive store's log holds one commit of `v1.StageEnded` and then `v4.Delivery` under the end's delivery key, before the fake store's write that records the end, and the end reads its delivery recorded

#### Scenario: A landing's delivery

- **WHEN** the merge queue gives a fix's submission landed over the fakes
- **THEN** the write that records the landing commits its `v4.Delivery` before it, and no event of the run

#### Scenario: A delivery the store refuses

- **WHEN** a fix's code stage delivers over the fakes while the fake drive store refuses every commit of version 4, and then a settle runs once it takes them again
- **THEN** after the first settle the held state records no end of the stage, and after the second the store holds the end's `v4.Delivery` and the held state records the end

### Requirement: A delivery under a key the store holds is not committed again

flume SHALL commit no `v4.Delivery` under a key whose delivery the store of its drive holds, as weir's record answers it; where two commits under one key both reach the store, the first in its order SHALL stand (`a-delivery-is-recorded-once-per-key-and-never-changes`).

#### Scenario: A write read again after a moved version

- **WHEN** a write that records a fix's code end commits its delivery, finds its version moved, and is made again
- **THEN** the fake drive store holds one `v4.Delivery` under the end's key

## MODIFIED Requirements

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens a drive's store, through weir-resident. Every other process SHALL reach each store only through flume host's socket, by `place`, `places`, `commit` and `deliveries` asks that name the drive (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`). flume SHALL read a place's launch, end and runs from its drive's store, and the rest from its held state.

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, naming the socket, and no store's folder is made
