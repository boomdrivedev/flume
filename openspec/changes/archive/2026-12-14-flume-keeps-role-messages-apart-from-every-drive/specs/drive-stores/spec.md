## MODIFIED Requirements

### Requirement: flume host opens its store before it serves

flume host SHALL take its lock, open its store of the host and the store of each drive that it serves, and only then bind its socket, so no ask reaches it before its stores are open. Its store of the host that does not open SHALL refuse flume host's start, naming why, with no socket bound, and the host's service manager starts it again (`flume-host-opens-its-store-before-it-binds-its-socket`, `one-resident-per-tool`, `the-service-manager-starts-each-resident`).

#### Scenario: A commit at once

- **WHEN** the unit test `a_commit_asked_at_once_after_flume_host_serves` starts flume host in the kit and, as soon as it serves, asks a commit of a place's `PlaceLaunched` naming `local` on its socket
- **THEN** the store takes the event, and a read of the place naming `local` gives it

#### Scenario: A store held by another opening

- **WHEN** the unit test `a_store_of_the_host_that_does_not_open_refuses_flume_hosts_start` starts flume host in the kit while another opening holds the folder of the store of the host, `flume_host`
- **THEN** flume host's start is refused, its words naming the folder, and no socket is bound

#### Scenario: Two drives end to end

- **WHEN** the binary test `two_drives_places_go_to_their_own_stores` writes one account's `host.toml` that names one drive, at an origin where nothing answers, on a scratch host whose flume host runs, and runs `flume launch --drive <the drive>` and a launch with no drive
- **THEN** `flume store --json` gives the drive's store holding the first place alone and `flume_local` holding the second alone, and `flume status --json` gives each place's drive

### Requirement: A drive's store that does not open holds back no other

The store of a drive, `local`'s among them, that does not open SHALL stay closed with its words, and SHALL hold back no other store. flume host SHALL open it again at each run of the lead and at each ask that names its drive (`places-are-independent`, `flume-host-opens-its-store-before-it-binds-its-socket`).

#### Scenario: A store that does not open holds back no other

- **WHEN** the unit test `a_drives_store_that_does_not_open_holds_back_no_other` opens flume host's stores through its lead over a held place of a drive, while the one `host.toml` does not read, and then removes the file
- **THEN** the store of `local` opens and the drive's store stays closed, the lead's words and its document name the drive's store and the file, a read of the drive's store is refused naming the drive, and the run after the file goes opens the drive's store

#### Scenario: The store of local held by another opening

- **WHEN** the unit test `the_store_of_local_that_does_not_open_holds_back_no_other` starts flume host in the kit while another opening holds the folder of `flume_local`, and asks a commit of a message's `v4.Delivery` naming `host` on its socket
- **THEN** flume host binds its socket, its `read` document names `flume_local` closed with words naming the folder, and the store of the host takes the event

## ADDED Requirements

### Requirement: flume's store of the host belongs to no drive

flume host SHALL keep one store of the host, `flume_host`, which belongs to no drive: opened with `host` in the place of a drive's id, it SHALL read no `host.toml`, have no backend and never sync, and SHALL stay open until flume host stops (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`, `a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: The store of the host on an attached host

- **WHEN** the unit test `the_store_of_the_host_reads_no_host_toml` leads flume host's stores in weir-resident's kit with an account's `host.toml` that names the drive `d1`, beside a `host.toml` that does not read, and commits a message's `v4.Delivery` to the store of the host
- **THEN** the store of the host is open with no backend, its folder is `stores/flume_host/` of the state folder, it holds the delivery, the store of `d1` syncs with the cloud at the first file's origin, and `d1`'s store holds no event of the message

### Requirement: flume host serves no drive named host

flume host SHALL serve no drive whose id is `host`, whether an attachment or a held place's document names it, and SHALL open no drive's store for it, since `flume_host` names the store of the host (`a-store-of-a-drive-is-named-by-its-store-and-its-drive`, `a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: A drive named host

- **WHEN** the unit test `flume_host_serves_no_drive_named_host` leads flume host's stores in the kit with an account's `host.toml` that names the drives `d1` and `host`, and a held place whose document names the drive `host`
- **THEN** the lead serves `local` and `d1` alone, the one store `flume_host` open is the store of the host with no backend, and an ask that names the drive `host` reaches the store of the host and opens no other store

### Requirement: The store of the host is listed as no drive

flume host's `drives` ask SHALL answer each drive whose store is open, and SHALL never answer `host`. An ask of flume host's socket that names `host` in the place of a drive SHALL reach the store of the host (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: Asks over the store of the host

- **WHEN** the unit test `the_store_of_the_host_is_listed_as_no_drive` serves flume host's socket in the test over the store of `local` and the store of the host, and commits a message's `v4.Delivery` by a `commit` ask naming `host`
- **THEN** the `drives` ask answers `local` alone, a `deliveries` ask naming `host` after 0 gives the delivery, and a `deliveries` ask naming `local` after 0 gives none
