## ADDED Requirements

### Requirement: The profile gives its store's sync as weir-resident answers it

The profile SHALL give its store's sync from weir-resident's health of the open store, read at the ask with no call to the network: none for a store with no backend, and otherwise each part of the health as weir-resident gives it, the last error's time as RFC 3339 text in UTC (`a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`, proposed).

#### Scenario: Each part of weir's health

- **WHEN** the unit test `the_sync_is_weirs_health_part_by_part` reads, as the profile reads it, weir-resident's health of a store with no backend, and its health of a store whose backend is the cloud, connected, with 2 events that wait, a last error at 2026-12-07T10:00:00Z and a token refusal
- **THEN** the first sync is none, and the second is the cloud's with each part, its last error at `2026-12-07T10:00:00Z`

#### Scenario: An attached drive's store that reaches no cloud

- **WHEN** the test `an_attached_drives_store_gives_its_sync` opens flume's store of a drive through `profiles::drive_store` in the kit's state folder, with a scratch `host.toml` that names the drive at an origin where nothing answers and a key store in memory that holds no key, commits one event, and reads the store's sync until it holds a last error
- **THEN** the sync is the cloud's, not connected, with 1 event that waits, a last error with words, and no token refusal
