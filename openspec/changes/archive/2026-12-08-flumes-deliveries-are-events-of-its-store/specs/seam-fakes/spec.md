## ADDED Requirements

### Requirement: The fake drive store numbers each event it takes

The fake drive store SHALL number each event it takes by its place among every event it took, from 1, and SHALL give the events of version 4 after a number with those numbers. A test SHALL be able to commit events as another host's copy, which the fake keeps in its order and never gives (`a-reader-keeps-its-own-position`).

#### Scenario: Numbers among every event

- **WHEN** the test `the_fake_drive_store_numbers_each_event_it_takes` commits a place's launch, a `v4.Delivery`, a `v4.Delivery` as another host's copy and a `v4.Confirmation`, the fake speaking versions 1, 2 and 4, and reads the delivery events after 0
- **THEN** it gives the first delivery numbered 2 and the confirmation numbered 4, and not the other host's delivery

### Requirement: The fake claims hold each claim in memory

The fakes SHALL give the claims seam over a list in memory, shared by every engine built over the same fakes, refusing a claim of a delivery and recipient that stands, as flume host's claims do (75).

#### Scenario: Two engines over one fake

- **WHEN** the test `the_fake_claims_refuse_a_claim_that_stands` claims a delivery for `ops` through one engine and then through a second engine over the same fakes
- **THEN** the second claim is refused, and once the first lets it go the second's claim is taken
