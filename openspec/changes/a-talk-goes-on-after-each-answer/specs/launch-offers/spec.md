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
