## ADDED Requirements

### Requirement: The leases table keeps the first take of each lease

The profile's `leases` table SHALL hold, for each launch's numbered lease, the first take of it in the order the store materializes its log, and a later take of the same lease SHALL change no row, so the table names the holder that the fold's first take and the cloud's broker name (`a-lease-goes-to-the-first-take-in-the-stores-order`, `one-host-at-a-time-holds-a-launchs-numbered-lease`).

#### Scenario: Two takes of one lease in a store of local

- **WHEN** the test `the_leases_table_keeps_the_first_take_of_each_lease` opens a store of `local` speaking every version, brings planning's offer at lease 1 and another host's take of it as its sync would, commits the host's own take of lease 1, and reads the rows that the wait on the store's offers follows
- **THEN** the lease's one row names the other host's place and host

#### Scenario: Two takes read again after an opening

- **WHEN** the same store is shut, opened again and the wait's rows read
- **THEN** they are the same
