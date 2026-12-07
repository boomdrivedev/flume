## ADDED Requirements

### Requirement: The stores' document gives each open store's sync

Each open store in the document that flume host answers to a `read` ask, and that `flume store` prints, SHALL hold its `sync`, read at the ask: `{"backend": "none"}` for a store with no backend, else `{"backend": "cloud"}` with `connected`, `waiting`, `last_error` as `{"words", "at"}` or null, and `token_refusal` as words or null. A store that is not open SHALL stay in `closed` with why (`flume-store-gives-each-open-stores-sync-read-at-the-ask`, proposed).

#### Scenario: A store with no backend and a synced store

- **WHEN** the unit test `a_read_gives_each_stores_sync` asks `read` of flume host's socket, served in the kit over the fake store of `local` and the fake store of `drv-a` set to sync with the cloud, not connected, with 2 events that wait, a last error at 2026-12-07T10:00:00Z and a token refusal
- **THEN** the document gives `flume_local` the sync `{"backend": "none"}`, and `flume_drv-a` the cloud's sync with each part as set, its last error at `2026-12-07T10:00:00Z`

#### Scenario: Asked through the resident

- **WHEN** the end-to-end test `store_asks_flume_host` asks `flume store --json` on a scratch host that is not attached, whose `flume host` runs
- **THEN** the store `flume_local` holds the sync `{"backend": "none"}`
