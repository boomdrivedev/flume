## ADDED Requirements

### Requirement: flume host gives a reader each launch and end past a number

`flume launches --after <number>` SHALL give each `PlaceLaunched` and `PlaceEnded` that a drive's store holds past that number in its settled order, every writer's, in that order, each with its number, its place and its event's facts, and the number of the last event it read, or the number given where it read none. It SHALL record nothing: no event, no hand-over, no position and no document (`a-reader-keeps-its-own-position`, `reads-go-through-the-resident`).

#### Scenario: Read twice

- **WHEN** over the fakes, a fix A is launched, its code delivers for `ops` and it is dropped, `flume launches` reads after 0, then a fix B is launched and `flume launches` reads after the first read's last number
- **THEN** the first read gives A's launch with its branch and base, then A's end `dropped` with no commit, each with the number that the fake store gave its event, the numbers rising, no run and no delivery among them, and the end's number as its last; the second gives B's launch alone, with its number as its last; and the fake store took no commit for either read

#### Scenario: Another writer's launch, and the host's own before it settles

- **WHEN** over the fakes, the store of `local` takes a place's launch as another host's copy, then holds its settling while a fix is launched, `flume launches` reads after 0, the store settles, and `flume launches` reads after 0 again
- **THEN** the first read gives the other host's launch alone; the second gives it and then the fix's launch, numbered after it

#### Scenario: Nothing past the number

- **WHEN** over the fakes, `flume launches` reads after the last number of a read that gave every launch and end of the store
- **THEN** it gives none, and its last number is the number given

### Requirement: A read of launches and ends names its drive

`flume launches` SHALL read the store of the drive that `--drive` names, or of the host's one drive where it names none. It SHALL be refused naming `--drive` and each drive where it names none on a host that serves more than one, and refused saying why where the store cannot be read, writing nothing (`a-reader-keeps-its-own-position`).

#### Scenario: Two drives

- **WHEN** over the fakes, on a host that serves `local` and an attached drive whose store holds a fix's launch, `flume launches --after 0` runs naming no drive, then naming the attached drive
- **THEN** the first is refused naming `--drive`, `local` and the attached drive; the second gives the fix's launch, and names the attached drive as the drive it read

#### Scenario: A store that cannot be read

- **WHEN** over the fakes, the store of `local` holds a fix's launch and cannot be read, and `flume launches --after 0` runs
- **THEN** it is refused naming why the store cannot be read, and the store took no commit
