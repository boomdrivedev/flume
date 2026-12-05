## MODIFIED Requirements

### Requirement: flume host serves each drive that an attachment or a held place names

flume host SHALL serve the drive `local`, each drive that an attachment of the host names, and each drive that a held place's document names, with one store for each (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`). It SHALL learn its drives from the attachments and the places alone, and SHALL read no folder's name for a drive. Each store SHALL stay open until flume host stops, but where the attachments give it another sync, when flume host opens it again at once.

#### Scenario: The stores at the start

- **WHEN** the unit test `flume_host_opens_the_store_of_each_drive_it_serves` opens flume host's stores through its lead in weir-resident's kit, with a scratch accounts folder whose `host.toml` names one drive, and a held place of a second drive that no attachment names
- **THEN** the lead serves `local`, the attached drive and the second drive, and the store of each is open, in order of their ids

## ADDED Requirements

### Requirement: A drive's sync follows its host.toml with no restart

At each run of its lead, and at each ask that names a drive, flume host SHALL read the accounts' `host.toml` files again, and SHALL open a store again, with its events, where they give it another `host.toml` or another backend than it opened with. So a drive's sync stops once no `host.toml` names the drive, and starts once one does, with no restart. A store whose file and backend are unchanged SHALL stay as it is (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: A host.toml moved aside, then written again

- **WHEN** the unit test `a_drives_sync_follows_its_host_toml_with_no_restart` leads flume host's stores in weir-resident's kit with one `host.toml` that names a drive, commits a place's `PlaceLaunched` in the drive's store, moves the file aside and runs the lead, puts the file back and runs the lead, runs the lead again, then moves the file aside and asks the lead to open the drive's store, as an ask that names the drive asks it
- **THEN** the store syncs with the cloud at the file's origin at the start, has no backend after the first move, syncs at that origin again once the file is back, and has no backend after the ask, all under one lead; a read of the place gives it after each opening, and the run with nothing changed leaves the same store open
