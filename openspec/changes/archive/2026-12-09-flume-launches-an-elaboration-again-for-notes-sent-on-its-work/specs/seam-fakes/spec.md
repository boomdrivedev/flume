# Spec Delta

## ADDED Requirements

### Requirement: The fake claim store scripts the sends of each drive

The fake claim store SHALL keep the sends a test gives it for each drive, each with its entry, and a last entry. A read SHALL give each send after the position, the oldest first, with the last entry, or could not read while told for that drive. It SHALL record each read with its drive and position, in order.

#### Scenario: Sends after a position

- **WHEN** a test gives the fake claim store sends in entries 3712 and 3800 on `local`, with the last entry 3820, and reads after 0 and then after 3712
- **THEN** the first read gives both sends and 3820, the second the send of 3800 and 3820, and the fake's log holds both reads with `local` and their positions

#### Scenario: One drive that cannot be read

- **WHEN** a test tells the fake claim store that it cannot read the sends of `drv-a` with "the store cannot be opened", and reads `drv-a` and then `local`
- **THEN** the read of `drv-a` could not run with those words, and the read of `local` gives its sends
