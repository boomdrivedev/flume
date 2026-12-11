# Spec Delta

## MODIFIED Requirements

### Requirement: The drive store says which versions it speaks

The drive store seam SHALL say whether its store's commit takes events of a version of flume's store. A store SHALL speak each version that flume-events lists as spoken by the cloud, and no other, unless a test opens it speaking more. The seam SHALL name no tool (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as the cloud speaks it

- **WHEN** the drive store scenario `a store speaks the versions it was opened with` asks the store as the harness opens it, and then a store the harness opens speaking every version of the schema, whether each speaks versions 1, 2, 3, 4 and 5, and commits a `v4.Delivery` to the first
- **THEN** the first speaks versions 1, 2 and 4 and not 3 or 5, takes the delivery and gives it among its delivery events after 0, and the second speaks all five

## ADDED Requirements

### Requirement: The drive store gives each launch's offers, takes and declines

The drive store seam SHALL give, for each launch that its settled events offer: its newest offer's facts, its newest lease's number and the newest expiry offered at it, each settled take of each lease in the store's order with its place, host and time, and each settled decline with its host, lack and words; or why the store cannot be read. A store that wraps another SHALL forward it, and the socket's client SHALL refuse it, since flume host alone reads offers.

#### Scenario: Offers, takes and declines over the fake and the profile

- **WHEN** the drive store scenario `offers_takes_and_declines_in_settled_order` commits planning's offer at lease 1, an offer at lease 1 with a later expiry, the takes of lease 1 by the hosts `b` and then `a`, an offer at lease 2 and the host `a`'s decline of lease 2, and reads the offers
- **THEN** the launch's newest lease is 2 with its expiry, lease 1 holds the takes of `b` and `a` in that order, lease 2 holds `a`'s decline, and the offer's facts are lease 2's

### Requirement: The host gives its clone of a repository

The host seam SHALL give the folder of the host's one clone of a repository by its `owner/name`, the folder that holds the clone's bare repository under the root of clones that the host's configuration names, or none where there is no clone there. It SHALL name no tool (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`).

#### Scenario: The fake host's clones

- **WHEN** a test sets the fake host's clone of `acme/atlas` to a scratch folder
- **THEN** the core reads that folder for `acme/atlas`, and none for `acme/other`
