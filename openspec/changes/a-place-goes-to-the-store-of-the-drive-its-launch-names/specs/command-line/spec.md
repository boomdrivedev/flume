## ADDED Requirements

### Requirement: launch takes a drive

`flume launch` SHALL take `--drive <id>`, and the launch's JSON form and the `launch` tool over MCP the field `drive`, each passed to the core as the drive the launch names. The binary SHALL choose no drive itself (`a-places-drive-is-the-one-its-launch-names`).

#### Scenario: A drive named on the command line

- **WHEN** the command-line test `launch_passes_its_drive_to_the_core` parses `flume launch --kind fix --name one --drive drv-a`
- **THEN** the launch the core is given names the drive `drv-a`, and a launch parsed with no `--drive` names none

#### Scenario: A drive named over MCP

- **WHEN** a scripted MCP session lists the tools of `flume mcp` and reads the `launch` tool's input
- **THEN** the input takes `drive`, a string, and the tool turns it into `--drive`

### Requirement: flume host answers a drives ask

flume host's socket SHALL take `{"ask":"drives"}`, answer one `{"drives": [...]}` line with the id of each drive whose store is open, in order of the id, and close the connection.

#### Scenario: The drives

- **WHEN** the unit test `a_drives_ask_gives_each_open_store` asks `drives` of flume host's socket, served in the kit over the stores of `local` and one attached drive
- **THEN** the answer holds the attached drive and `local`, in order of their ids

## MODIFIED Requirements

### Requirement: store asks flume host for flume's store

`flume store`, with or without `--json`, SHALL ask the host's `flume host` on its socket to read flume's stores and print their document: for each store of the host, in order of its drive's id, its id, its drive and each place that it holds, and for each store that is not open, its id, its drive and why. The command SHALL build no core and open no store. Where no `flume host` answers, it SHALL be refused, naming the socket and the host's service manager (`reads-go-through-the-resident`).

#### Scenario: Asked through the resident

- **WHEN** a place is launched on a scratch host whose `flume host` the kit serves, and `flume store --json` is asked
- **THEN** the answer's stores name the store `flume_local` of the drive `local`, which holds the place under the `store_id` that `flume status --json` gives it

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager

### Requirement: flume host answers a read ask

flume host's socket SHALL take `{"ask":"read"}`, bring each store into line, answer one `{"document": {"stores": [...], "closed": [...]}}` line, each open store with its id, its drive and its places, in order of its drive's id, and each store that is not open with its id, its drive and why, and close the connection. A store that is not open SHALL hold back no other store's places (`reads-go-through-the-resident`, `flume-host-serves-status-and-its-subscription-on-its-socket`).

#### Scenario: A read

- **WHEN** the unit test `a_read_gives_the_stores_document` asks `read` of flume host's socket, served in the kit over the store of `local` that holds one place and the empty store of one attached drive
- **THEN** it reads one document line with both stores in order of their drives' ids, the place in the store of `local`, and the connection closes

#### Scenario: A store that is not open

- **WHEN** the unit test `it_brings_the_store_into_line_at_start_and_after_each_settle` asks a `read` of flume host's lead of a store that does not open
- **THEN** the answer is the stores' document, which names the store that is not open and why

### Requirement: flume host answers a read of one place

flume host's socket SHALL take `{"ask":"place","drive":<id>,"place":<id>}`, whose `drive` its form requires, and answer one `{"place": <facts>|null}` line with that place's facts alone from the store of that drive, or none where the store does not hold it, read from the store's tables with no run of the lead first, and close the connection. Where the drive's store is not open, it SHALL answer one `error` line naming the drive and why (`reads-go-through-the-resident`).

#### Scenario: A read of one place

- **WHEN** the unit test `a_read_of_a_place_gives_its_facts_alone` asks `place` naming `local` and a place of flume host's socket, served in the kit over a store that holds two places, and then names an id the store does not hold
- **THEN** the first answer holds that place alone, the second holds none, and the lead ran no run for either

#### Scenario: A read with no drive

- **WHEN** the same unit test asks `place` naming a place and no drive
- **THEN** flume host does not read the line, the answer is one `error` line, and the connection closes

### Requirement: flume host answers a read of every place

flume host's socket SHALL take `{"ask":"places","drive":<id>}`, whose `drive` its form requires, and answer one `{"places": [...]}` line with every place the store of that drive holds, read from the store's tables with no run of the lead first, and close the connection. Where the drive's store is not open, it SHALL answer one `error` line naming the drive and why. A command's every read of a store's places SHALL be this ask (`reads-go-through-the-resident`).

#### Scenario: A read of every place

- **WHEN** the unit test `a_read_of_every_place_runs_no_lead` asks `places` naming the drive `local` of flume host's socket, served in the kit over a store that holds two places, and the unit test `the_socket_drive_reads_and_commits_through_flume_host` reads the places through the socket's store of `local`
- **THEN** each answer holds both places, and the lead ran no run for either

### Requirement: flume host answers a commit ask

flume host's socket SHALL take `{"ask":"commit","drive":<id>,"events":[...]}`, whose `drive` its form requires, each event as `{"name": "v1.<Name>", "args": {...}}`, commit them through that drive's store in one batch, answer one `{"committed": <n>}` line with the number of events the store took, and close the connection. Where the store refuses them, or is not open, it SHALL answer one `error` line naming why, and SHALL commit nothing (`each-command-of-flume-asks-flume-host`).

#### Scenario: A commit

- **WHEN** the unit test `a_commit_ask_commits_through_the_open_store` asks `commit` naming `local` of flume host's socket with one place's `PlaceLaunched`, served in the kit over an open store, and asks the same again
- **THEN** the first answer is `{"committed": 1}`, the second `{"committed": 0}`, and the store holds the place once

#### Scenario: A commit the store refuses

- **WHEN** the unit test `a_refused_commit_ask_commits_nothing` asks `commit` naming `local` with a `PlaceEnded` of a place the store does not hold
- **THEN** the answer is one `error` line naming the place, and the store holds nothing of it

### Requirement: Every process reaches flume's store through flume host

Each process of flume's but flume host SHALL read a place's launch and end, and commit a place's events, through flume host's `place`, `places` and `commit` asks, each naming the place's drive. flume host SHALL read and commit through the open store of that drive, and while that store is not open, its reads and commits SHALL be refused, naming why.

#### Scenario: A launch and a drop through flume host

- **WHEN** the end-to-end test `a_place_launches_and_ends_from_its_own_events` launches a place on a scratch host whose flume host the kit serves, drops it, and asks `flume store --json`
- **THEN** the store `flume_local` gives the place with its launch's name, kind, branch and base and its end `dropped`, and the place's document held no name, branch or base while it stood
