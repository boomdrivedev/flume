# Spec Delta

## ADDED Requirements

### Requirement: The fake elaborations script a life

The fake elaborations SHALL hold the events that a test gives them for a drive, each with its number, and answer each read with those after its position. They SHALL refuse with words while told, call back a follow at each event given, and record each read with its drive and position. They SHALL pass the elaborations scenarios.

#### Scenario: The fake passes the scenarios

- **WHEN** the elaborations scenarios run against the fake
- **THEN** each passes, and its log holds each read with its position

## MODIFIED Requirements

### Requirement: The fake claim store scripts origins and rounds

The fake claim store SHALL serve each repository, or refuse one with words it is given. It SHALL answer each origin's reads in turn with the rounds a test scripts, the last answered again, and could not read while told. It SHALL give the entry a test gives a version, else one past every entry. It SHALL keep the kinds of claims a test gives it, and SHALL record each call with its origin and drive, in order.

#### Scenario: Rounds in turn

- **WHEN** a test scripts the fake claim store to answer the origin `elb-1` waiting on `a@1`, then ended accepted, and reads it three times on the drive `local`
- **THEN** the reads give waiting on `a@1`, ended accepted, and ended accepted again, and the fake's log holds the three reads with that origin and `local`

#### Scenario: A read that cannot run while told

- **WHEN** a test tells the fake claim store that it cannot read with "the store cannot be opened", reads, then lets it read again and reads
- **THEN** the first read could not run with those words, and the second gives the scripted round

#### Scenario: The fake passes the claim store scenarios

- **WHEN** the claim store's scenarios run against the fake claim store
- **THEN** each passes
