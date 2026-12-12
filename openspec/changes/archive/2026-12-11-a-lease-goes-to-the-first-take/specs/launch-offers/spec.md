## MODIFIED Requirements

### Requirement: A place launches only from the first settled take of its lease

flume host SHALL launch a place from its take only once the take is settled, is the first take of its lease in the store's settled order, and the lease's newest expiry is after the host's clock. A host whose take is not the first SHALL launch nothing and commit nothing more for that lease (`one-host-at-a-time-holds-a-launchs-numbered-lease`, `a-lease-goes-to-the-first-take-in-the-stores-order`).

#### Scenario: The first settled take

- **WHEN** the engine scenario `the_first_settled_take_launches_its_place` settles the host's take of an offer and flume host decides the store's offers again
- **THEN** the store holds one `PlaceLaunched` whose place is the take's and whose lease is the take's, and status gives the place

#### Scenario: The first of two settled takes

- **WHEN** the engine scenario `the_first_of_two_settled_takes_launches_its_place` settles the host's take of an offer, brings another host's take of the same lease after it, and flume host decides the store's offers again
- **THEN** the store's settled order holds the host's take first, and the store holds one `PlaceLaunched`, whose place is the host's take's

#### Scenario: Another host's take settled first

- **WHEN** the engine scenario `a_take_settled_second_launches_nothing` holds the host's take unsettled, brings another host's take of the same lease, then settles the host's take and decides the offers again
- **THEN** the store's settled order holds the other host's take first, no place is launched, and the host commits nothing more for that lease

#### Scenario: A take settled after its lease's expiry

- **WHEN** the engine scenario `a_take_settled_late_waits_for_its_renewal` settles the host's take once the fake clock is past the lease's expiry, decides the offers, then brings an offer at the same number with a later expiry and decides them again
- **THEN** no place is launched at the first decision, and one place is launched at the second

#### Scenario: A restart between the take and the launch

- **WHEN** the engine scenario `a_take_launches_once_across_a_restart` settles the host's take, decides the offers, restarts the engine over the same fakes and decides them again
- **THEN** the store holds one `PlaceLaunched` for the take's place
