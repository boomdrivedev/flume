## REMOVED Requirements

### Requirement: The fake claims scripts origins and rounds

**Reason**: "The fake claims" names main's fake of the claims of hand-overs in flight too ("The fake claims hold each claim in memory"). This one is the fake claim store, and its scenario "The fake passes the claims scenarios" is named for the claim store's scenarios; a MODIFIED block keeps every scenario name it had, so the requirement is removed and added.

**Migration**: "The fake claim store scripts origins and rounds" holds each SHALL and scenario in its words, the fake named the fake claim store.

## ADDED Requirements

### Requirement: The fake claim store scripts origins and rounds

The fake claim store SHALL name the origin a test gives it for a place, or refuse with words it is given. It SHALL answer each origin's reads in turn with the rounds a test scripts, the last answered again, and could not read while told. It SHALL keep the kinds of claims a test gives it, and SHALL record each call with its origin and drive, in order.

#### Scenario: Rounds in turn

- **WHEN** a test scripts the fake claim store to answer `elaboration:acme/study--cache` waiting on `a@1`, then ended accepted, and reads it three times on the drive `local`
- **THEN** the reads give waiting on `a@1`, ended accepted, and ended accepted again, and the fake's log holds the three reads with that origin and `local`

#### Scenario: A read that cannot run while told

- **WHEN** a test tells the fake claim store that it cannot read with "the store cannot be opened", reads, then lets it read again and reads
- **THEN** the first read could not run with those words, and the second gives the scripted round

#### Scenario: The fake passes the claim store scenarios

- **WHEN** the claim store's scenarios run against the fake claim store
- **THEN** each passes
