# Spec Delta

## ADDED Requirements

### Requirement: The fake claim store is made an older one

The fake claim store SHALL give an agent the variable of its id, and answer a read with the round scripted under that id, else under its origin. Once a test makes it an older store, it SHALL give no variable and read by the origin alone.

#### Scenario: Before and after

- **WHEN** the test `the_fake_claim_store_scripts_rounds_in_turn` scripts one round under `elb-1` and another under its origin, reads both, and then makes the fake an older store and reads again
- **THEN** the first read gives the round of `elb-1`, and the second that of its origin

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
