## ADDED Requirements

### Requirement: A place goes to the store of its drive

flume SHALL commit each event of a place in the store of the place's drive, `flume_<drive>`, and SHALL read the place from that store alone: its launch, its end, its runs, its questions and its members' moves (`a-places-drive-is-the-one-its-launch-names`, `a-store-of-a-drive-is-named-by-its-store-and-its-drive`).

#### Scenario: Two places of two drives

- **WHEN** a place is launched over the fakes naming a drive that the fake host's attachments name, a second is launched naming none, and each code stage starts
- **THEN** the fake store of the first drive holds the first place with its run and nothing of the second, and the fake store of `local` holds the second place with its run and nothing of the first

#### Scenario: An end goes to its place's drive

- **WHEN** the place of an attached drive is dropped over the fakes
- **THEN** its `PlaceEnded` is in the fake store of its drive, and the fake store of `local` holds no event of it

#### Scenario: Status joins each place with its own store

- **WHEN** status is asked over the fakes of a place of an attached drive and a place of `local`
- **THEN** each place is joined with its launch from the store of its own drive

### Requirement: flume host serves each drive that an attachment or a held place names

flume host SHALL serve the drive `local`, each drive that an attachment of the host names, and each drive that a held place's document names, with one store for each (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`). It SHALL learn its drives from the attachments and the places alone, and SHALL read no folder's name for a drive. Each store SHALL stay open until flume host stops.

#### Scenario: The stores at the start

- **WHEN** the unit test `flume_host_opens_the_store_of_each_drive_it_serves` opens flume host's stores through its lead in weir-resident's kit, with a scratch accounts folder whose `host.toml` names one drive, and a held place of a second drive that no attachment names
- **THEN** the lead serves `local`, the attached drive and the second drive, and the store of each is open, in order of their ids

### Requirement: A drive attached after flume host starts opens at the ask that names it

An ask that names a drive whose store is not open SHALL make flume host read the attachments again, and open the drive's store where an attachment names the drive. Where none names it, flume host SHALL refuse the ask, naming the drive, and open no store.

#### Scenario: An attach while flume host runs

- **WHEN** the unit test `a_drive_attached_after_the_start_opens_at_the_ask_that_names_it` leads flume host's stores in the kit with no attachment, then writes a `host.toml` that names a drive, asks the lead to open that drive's store, as an ask that names the drive asks it, and commits a place's `PlaceLaunched` there
- **THEN** the lead opens the drive's store, the store takes the event, and a read of the place gives it

#### Scenario: A drive no attachment names

- **WHEN** the same unit test asks the lead to open the store of a drive that no attachment and no held place names
- **THEN** the answer is the words naming the drive, and no store's folder is made for it

### Requirement: The store of a drive syncs through its account's host.toml

flume host SHALL open the store of a drive other than `local` with the first `host.toml`, in the order of the accounts' ids, that reads and names the drive, so weir-resident syncs it with the cloud at that file's origin. A drive that no file names SHALL open with no backend. The drive `local` SHALL read no file (`a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: Two accounts

- **WHEN** the unit test `a_drives_store_takes_the_first_accounts_host_toml_that_names_it` gives two accounts' `host.toml` files, the second in order naming the drive, and a key store in memory
- **THEN** the drive's opening takes the second account's file, and the opening of `local` takes none

#### Scenario: A file that does not read

- **WHEN** the same unit test gives a `host.toml` that does not read beside one that reads and names another drive, and asks the opening of a drive that neither names
- **THEN** the opening is refused, its words naming the file that does not read

### Requirement: One run reads each store once

One run of flume host's SHALL read each store's places once, and every place's document once, and split the places by their drive.

#### Scenario: One run reads each store once

- **WHEN** a place of an attached drive and a place of `local` each wait on an answer over the fakes, and the core brings both fake stores into line in one run
- **THEN** the run commits each place's question, and reads each fake store's places once

### Requirement: A drive's store that does not open holds back no other

The store of a drive other than `local` that does not open SHALL stay closed with its words, and SHALL hold back no other store. flume host SHALL open it again at each run of the lead and at each ask that names its drive (`places-are-independent`).

#### Scenario: A store that does not open holds back no other

- **WHEN** the unit test `a_drives_store_that_does_not_open_holds_back_no_other` opens flume host's stores through its lead over a held place of a drive, while the one `host.toml` does not read, and then removes the file
- **THEN** the store of `local` opens and the drive's store stays closed, the lead's words and its document name the drive's store and the file, a read of the drive's store is refused naming the drive, and the run after the file goes opens the drive's store

## MODIFIED Requirements

### Requirement: A host that is not attached serves one drive, local

On a host that is not attached, every place SHALL go to one drive, the host's own, with the id `local`, whose store is `flume_local`, as sluice's is `sluice_local` (`a-host-that-is-not-attached-serves-one-drive-named-local`). A launch that names a drive there SHALL give its place `local` too. The store SHALL have no backend, and nothing of it SHALL leave the host.

#### Scenario: Every place in one store

- **WHEN** places of two repositories are launched over the fakes, one naming a drive, on a fake host whose attachments name no drive, and the core brings the fake stores into line
- **THEN** both places are in the store `flume_local`, and no other fake store holds an event

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens a drive's store, through weir-resident. Every other process SHALL reach each store only through flume host's socket, by `place`, `places` and `commit` asks that name the drive (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`). flume SHALL read a place's launch, end and runs from its drive's store, and the rest from its held state.

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, naming the socket, and no store's folder is made

### Requirement: flume host brings the store into line at each change it learns of

flume host SHALL bring each store into line with the held places of its drive once its stores are open at its start, after each watch's settle, at each event in flume's state folder and at each `read` ask, one run at a time, each store in order of its drive's id. Each commit refused SHALL be said in a line of its own of flume host's, naming its store and its place, and tried again at the next run.

#### Scenario: A launch heard by flume host

- **WHEN** a place is launched on a scratch host whose flume host the kit serves, and `flume store` is asked
- **THEN** the store `flume_local` holds the place

#### Scenario: A refused commit

- **WHEN** the fake drive store refuses a commit, and the core brings it into line again once it takes commits
- **THEN** the first answer names the refusal, and the second commits what the first did not

#### Scenario: Each drive's places

- **WHEN** a place of an attached drive and a place of `local` each wait on an answer over the fakes, and the core brings each fake store into line
- **THEN** each question is in the fake store of its own place's drive

### Requirement: flume host opens its store before it serves

flume host SHALL take its lock, open the store of each drive that it serves, and only then bind its socket, so no ask reaches it before its stores are open. The store of `local` that does not open SHALL refuse flume host's start, naming why, with no socket bound, and the host's service manager starts it again (`flume-host-opens-its-store-before-it-binds-its-socket`, `one-resident-per-tool`, `the-service-manager-starts-each-resident`).

#### Scenario: A commit at once

- **WHEN** the unit test `a_commit_asked_at_once_after_flume_host_serves` starts flume host in the kit and, as soon as it serves, asks a commit of a place's `PlaceLaunched` naming `local` on its socket
- **THEN** the store takes the event, and a read of the place naming `local` gives it

#### Scenario: A store held by another opening

- **WHEN** the unit test `a_store_that_does_not_open_refuses_flume_hosts_start` starts flume host in the kit while another opening holds the folder of the store of `local`
- **THEN** flume host's start is refused, its words naming the folder, and no socket is bound

#### Scenario: Two drives end to end

- **WHEN** the binary test `two_drives_places_go_to_their_own_stores` writes one account's `host.toml` that names one drive, at an origin where nothing answers, on a scratch host whose flume host runs, and runs `flume launch --drive <the drive>` and a launch with no drive
- **THEN** `flume store --json` gives the drive's store holding the first place alone and `flume_local` holding the second alone, and `flume status --json` gives each place's drive
