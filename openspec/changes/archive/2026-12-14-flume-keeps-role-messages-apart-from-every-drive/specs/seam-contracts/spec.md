## MODIFIED Requirements

### Requirement: The stores of the host's drives

The core SHALL reach the store of each drive through one interface, beside the drive store seam: the store of a drive by its id, which refuses each read and commit, naming the drive and why, where none is open for it; the store of the host by `host`; and the id of each drive whose store is open, in order of the id, never `host`, or why they cannot be read. It SHALL name no tool (`each-tool-keeps-its-own-store-for-each-drive`).

#### Scenario: A drive with no store

- **WHEN** the core asks the fake stores for the store of a drive that a test opened no store of, and reads its places
- **THEN** the read is refused, its words naming the drive

#### Scenario: Each drive's store

- **WHEN** a test opens the fake stores of `local` and `drv-a`, and the core asks for the drives
- **THEN** it reads `drv-a` and `local`, in that order, and each store's id is `flume_<drive>`

#### Scenario: The store of the host

- **WHEN** the test `the_fake_store_of_the_host_is_no_drive` asks the fake stores for the store of `host`, commits a message's `v4.Delivery` to it, and asks for the drives
- **THEN** the store's id is `flume_host`, it gives the delivery, the store of `local` gives none, and the drives read `local` alone
