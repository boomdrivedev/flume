## MODIFIED Requirements

### Requirement: One interface per seam

There SHALL be exactly one interface for each of the ten seams of
Part B: the place (78 to 83), the kinds (84, 85), the change (86, 87,
127), the agent (88 to 93, 115, 116, 121, 134, 135), the terminal (94
to 98, 122, 136 to 139, 187), the merge queue (99, 101, 117, 125, 126,
133), the store (102 to 104, 128), the window (188, 189), the drive
store and the host's fetcher. Each SHALL offer the operations its
section names and no operation of the core's, and no interface SHALL
name a tool.

#### Scenario: Each seam's operations

- **WHEN** each seam's scenarios run against its fake
- **THEN** each operation its section of Part B names is exercised, and each scenario cites the clause of its operation

#### Scenario: No tool named outside a profile

- **WHEN** the seams', core's, fakes', suite's and commands' sources are searched for `wt`, `worktrunk`, `openspec`, `claude`, `herdr`, `sluice`, `ghostty` and `osascript` as words
- **THEN** none is found outside a `profiles` directory

### Requirement: The base, a change's location and a place's folder

The merge queue seam SHALL answer where the base lives, read from the
host's copy with no call to a remote: on a remote it names, in the
host's own branch, or that the merge queue lands no such base, which
the core then reads at origin, or a refusal naming why (126; 9, C.1,
core.7); the change seam where a change lies in a place, for a prompt's
change part (127); and the store the place's own folder beside its held
state, for a report kept there (128, 123).

#### Scenario: The base where the merge queue says it lives

- **WHEN** the fake merge queue says the base lives on its remote, where the fake fetcher holds it at a revision other than the local base's
- **THEN** the place is cut at that revision

#### Scenario: No base revision readable

- **WHEN** the fake fetcher refuses the head of the base on the merge queue's remote, naming a failed fetch
- **THEN** the launch is refused naming the fetch, and nothing is made

#### Scenario: A base the merge queue lands not

- **WHEN** the fake merge queue is asked for a base it lands nothing on
- **THEN** it answers that it lands no such base, and the place's own base where it lives (126)

## ADDED Requirements

### Requirement: The fetcher seam reads a head for an act

The fetcher seam SHALL answer the head of a branch on a remote now, for a launch, a move, a submit or a take: its revision, that the remote lacks the branch, that the repository has no such remote, or a refusal naming why. It SHALL record a default branch that the copy lacks, at a launch's ask, and give the age of each copy it keeps, with no call (`sluice-host-alone-fetches-and-only-when-an-act-asks`, points 7 and 10).

#### Scenario: The fetcher's scenarios over the fake

- **WHEN** the fetcher seam's scenarios run against the fake fetcher: a head on `origin` the fake git holds, one it lacks, one on a remote the repository lacks, one the fake refuses, a record of a default branch, and the copies after a launch
- **THEN** each answers as its scenario says, and the fake's log gives each ask with its act in order
