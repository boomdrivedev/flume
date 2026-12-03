## MODIFIED Requirements

### Requirement: A drive's store is a folder of the host's state directory

The profile SHALL take flume's store of a drive as weir-resident opens a tool's store: the store `flume` of the drive it is given, in `$XDG_STATE_HOME/flume/stores/flume_<drive>/`, its events and its tables in LiveStore's files there. It SHALL give the opening the attachment it is given, so weir-resident gives the store its backend, and SHALL choose no backend itself (`a-tool-opens-its-store-for-a-drive-through-weir-resident`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: The store's folder

- **WHEN** the test `a_drives_store_is_a_folder_with_no_backend` opens flume's store of `local` through `profiles::drive_store` in the kit's state folder with no attachment, commits one event through the profile, and ends the store
- **THEN** `stores/flume_local/` holds LiveStore's event log and state, and the store has no backend

#### Scenario: An attached drive's store

- **WHEN** the test `an_attached_drives_store_syncs_at_its_files_origin` opens flume's store of a drive through `profiles::drive_store` in the kit's state folder, with a scratch `host.toml` that names the drive at an origin where nothing answers and a key store in memory that holds no key, and commits one event
- **THEN** `stores/flume_<drive>/` holds the event, the store's backend is the cloud at the file's origin, and the commit returns with no network
