# Spec Delta

## ADDED Requirements

### Requirement: An offer of version 10 names its elaboration

flume host SHALL decide, take, decline and renew a `v10.LaunchOffered` as it does the older forms, which are one launch with it. The place of its launch SHALL keep the offer's `elaboration`, or none where that is null.

#### Scenario: An offer of an elaboration

- **WHEN** the engine scenario `an_offer_of_version_10_names_its_elaboration` launches a place from a settled take of an offer of version 10 that names `elb-1`, and another whose `elaboration` is null
- **THEN** the first place keeps `elb-1` in status and in its `PlaceLaunched`, and the second keeps none

#### Scenario: A renewal in version 10

- **WHEN** the unit test `a_renewal_in_version_10_is_the_offer_that_version_9_made` offers a launch in version 9, and again in version 10 at the same number with a later expiry
- **THEN** they are one offer with one take and one place

### Requirement: An open elaboration goes on under its host's newer lease

Where the drive offers a launch of an elaboration again at a newer number, and its place stands open on this host, flume host SHALL take the lease in that place's id and SHALL drop nothing. The place SHALL go on in its session, and each later event of it SHALL name the newer number (`a-lease-replaced-drops-its-old-place`, `an-open-elaboration-stays-with-its-computer`).

#### Scenario: Back after a weekend

- **WHEN** the engine scenario `an_elaboration_goes_on_under_a_newer_lease` offers the launch of a place of `elb-1` at lease 2 to its own host, and flume host then starts again
- **THEN** the store holds the take of lease 2 by the same place, its talk takes a message in its own session, and its next event names lease 2

#### Scenario: A place of no elaboration

- **WHEN** the same scenario offers a launch of no elaboration at lease 2
- **THEN** its old place is dropped, and a new one is launched

### Requirement: An elaboration that goes on elsewhere leaves its old place

Where the drive offers a later launch of an elaboration, flume host SHALL drop its own place of the earlier launch and SHALL withdraw nothing. The place of the later launch SHALL start with a brief that holds what the store has of the elaboration.

#### Scenario: Another computer

- **WHEN** the engine scenario `an_elaboration_goes_on_on_another_computer` offers a second launch of `elb-1` to `hst-two`, while `a@1` waits and its first place stands on `hst-one`
- **THEN** the place on `hst-one` is dropped and `a@1` waits still, and the brief of the place on `hst-two` holds the first launch's words, its question with the answer, and `a@1`
