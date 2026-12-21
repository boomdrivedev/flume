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

### Requirement: The merge queue seam reads the copy

The merge queue seam SHALL give `base_held`, a base where its profile
says it lives as the host's copy holds it, and `copies`, the age of
each remote's copy of a repository as the merge queue keeps it, each
with no call to a remote. It SHALL read no head where a remote holds
it: an act alone, a launch's base, a launch from a take, a move, a
submit and a take, asks the host's fetcher for that head, never an
offer's decision
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 126).

#### Scenario: The calls of reads under load

- **WHEN** 100 rounds of a settle, a status of every place, a status of each of five live bolts, a status of the repository, a wake of a live role's address and a decision of a drive's offers, with one offer into a stream with no room, run over the fakes, six seconds of the fake host's clock apart
- **THEN** the fake fetcher logs no `head` and no `record_default_branch` for them, the offer's base is read with `base_held` at each decision, and the offer is declined once, naming `room`

## ADDED Requirements

### Requirement: The fetcher seam reads a head for an act

The fetcher seam SHALL answer the head of a branch on a remote now, for a launch, a move, a submit or a take: its revision, that the remote lacks the branch, that the repository has no such remote, or a refusal naming why. It SHALL record a default branch that the copy lacks, at a launch's ask, and give the age of each copy it keeps, with no call (`sluice-host-alone-fetches-and-only-when-an-act-asks`, points 7 and 10).

#### Scenario: The fetcher's scenarios over the fake

- **WHEN** the fetcher seam's scenarios run against the fake fetcher: a head on `origin` the fake git holds, one it lacks, one on a remote the repository lacks, one the fake refuses, a record of a default branch, and the copies after a launch
- **THEN** each answers as its scenario says, and the fake's log gives each ask with its act in order

## REMOVED Requirements

### Requirement: Git's history records the default branch for a launch alone

**Reason**: Git's history no longer records a default branch. The host's fetcher records it at a launch's ask, as fetcher-profile's records of each fetcher and launching's "A launch records the default branch its copy lacks" say (`sluice-host-alone-fetches-and-only-when-an-act-asks`).

**Migration**: A launch asks `Fetcher::record_default_branch` where the copy names no default branch, and reads it from the copy. The count of the calls of a launch over a copy with no default branch is launching's "The calls to a remote count each record of a default branch", whose scenario counts the fetcher's `record_default_branch`.
