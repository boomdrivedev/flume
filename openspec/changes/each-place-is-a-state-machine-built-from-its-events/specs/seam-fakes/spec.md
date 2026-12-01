## MODIFIED Requirements

### Requirement: Each fake passes its seam's scenarios

Each fake SHALL pass every scenario of its seam in the suite, the same
scenarios a profile unit runs against its real tool, so a fake never
admits what a profile may not (106).

#### Scenario: The fake place's guarantee

- **WHEN** the place scenarios run against the fake place
- **THEN** make refuses an existing branch and an existing location and touches neither, and every operation is all or nothing (83)

#### Scenario: The fake store's compare-and-set

- **WHEN** the store scenarios run against the fake store
- **THEN** a host document's write at a version that has moved is refused, and a first write of a host document that stands is refused (103, 153)

### Requirement: The fake drive store holds each event to its schema

The fake drive store SHALL hold each event of a commit to its version's JSON Schema, as flume's store's schema gives it, before it takes the commit, and SHALL refuse the whole commit where one event fails, naming the event and the place in it where it failed.

#### Scenario: An event its schema refuses

- **WHEN** a test commits to the fake drive store a `LaunchAsked` and then an `EffectBegun` whose place is `abc`
- **THEN** the fake refuses the commit, naming `v1.EffectBegun` and `/place`, and takes neither event

## REMOVED Requirements

### Requirement: The fake store moves a document while it reads every place, and refuses one place's write

**Reason**: The store seam keeps no document of a place, so no read of every place lists documents.

**Migration**: "The fake drive store refuses a place's commits while told" scripts a refusal for one place.

### Requirement: The fake store refuses every write of a place while told

**Reason**: A place's state is in the drive store, and the fake store holds no write of it.

**Migration**: "The fake drive store refuses a place's commits while told".

## ADDED Requirements

### Requirement: The fake drive store folds its events with flume's one fold

The fake drive store SHALL keep its events in the order committed, SHALL give each place's state by flume's one fold of the place's events, and SHALL give a place's events in order. A test SHALL commit events to it directly to set a place up.

#### Scenario: A place set up by its events

- **WHEN** a test commits a place's launch request, its make begun and its place made to the fake drive store, and the core reads the place
- **THEN** the core reads it live, as a launch over the fakes leaves it

### Requirement: The fake drive store refuses a place's commits while told

The fake drive store SHALL refuse every commit that holds an event of a place it is told to, taking none of the commit's events, until it is told to take them again.

#### Scenario: A place's commits refused

- **WHEN** every commit of a place is refused and a settle acts on its failed submission
- **THEN** nothing of the place is committed and nothing acts on it, and once its commits are taken again the next settle acts on it
