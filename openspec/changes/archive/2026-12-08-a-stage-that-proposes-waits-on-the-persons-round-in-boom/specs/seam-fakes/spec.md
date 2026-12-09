# Spec Delta

## ADDED Requirements

### Requirement: The fake claims scripts origins and rounds

The fake claims SHALL name the origin a test gives it for a place, or refuse with words it is given. It SHALL answer each origin's reads in turn with the rounds a test scripts, the last answered again, and could not read while told. It SHALL keep the kinds of claims a test gives it, and SHALL record each call with its origin and drive, in order.

#### Scenario: Rounds in turn

- **WHEN** a test scripts the fake claims to answer `elaboration:acme/study--cache` waiting on `a@1`, then ended accepted, and reads it three times on the drive `local`
- **THEN** the reads give waiting on `a@1`, ended accepted, and ended accepted again, and the fake's log holds the three reads with that origin and `local`

#### Scenario: A read that cannot run while told

- **WHEN** a test tells the fake claims that it cannot read with "the store cannot be opened", reads, then lets it read again and reads
- **THEN** the first read could not run with those words, and the second gives the scripted round

#### Scenario: The fake passes the claims scenarios

- **WHEN** the claims seam's scenarios run against the fake claims
- **THEN** each passes
