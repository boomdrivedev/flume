## MODIFIED Requirements

### Requirement: store asks flume host for flume's store

`flume store`, with or without `--json`, SHALL ask the host's `flume host` on its socket to read flume's store and print its document: the store's id and each place that it holds. The command SHALL build no core and open no store. Where no `flume host` answers, it SHALL be refused, naming the socket and the host's service manager (`reads-go-through-the-resident`).

#### Scenario: Asked through the resident

- **WHEN** a place is launched on a scratch host whose `flume host` the kit serves, and `flume store --json` is asked
- **THEN** the answer names the store `flume_local` and holds the place under the `store_id` that `flume status --json` gives it

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager

## ADDED Requirements

### Requirement: flume host's lock names its process

`flume host` SHALL write its process id in the host's lock in flume's state folder while it holds the lock.

#### Scenario: The lock names flume host

- **WHEN** flume host runs and the host's lock in flume's state folder is read
- **THEN** it holds flume host's process id

### Requirement: flume host opens its store before its socket

`flume host` SHALL open flume's store before it binds its socket. Where the store does not open, it SHALL be refused, naming the store's folder, and SHALL bind no socket.

#### Scenario: A store held by another process

- **WHEN** `flume host` starts while another process holds the lock of flume's store's folder
- **THEN** it is refused, naming the store's folder, and binds no socket

### Requirement: A command reaches flume host before it acts

Each command that builds flume's core SHALL first reach the host's `flume host` on its socket. Where none answers, the command SHALL be refused before it acts, naming the socket and the host's service manager. It SHALL write nothing, commit nothing and start no process (`each-command-of-flume-asks-flume-host`, `the-service-manager-starts-each-resident`).

#### Scenario: A launch with no flume host

- **WHEN** `flume launch` runs on a scratch host where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager, and no place, worktree or branch is made

#### Scenario: A launch with flume host

- **WHEN** `flume launch` runs on a scratch host whose `flume host` the kit serves
- **THEN** it launches the place, and its events are in flume's store

### Requirement: A hook that finds no flume host acts on nothing

A hook of flume's plugin that needs flume's core, and finds no `flume host` on its socket, SHALL act on nothing and write nothing. It SHALL say the refusal on its error stream, naming the socket and the host's service manager, and SHALL exit 0, so it never holds up the agent (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: A hook with no flume host

- **WHEN** `flume hook user-prompt-submit` runs in an agent that flume started, where nothing answers on flume host's socket
- **THEN** it exits 0, its error stream names the socket and the service manager, and the place's held state is as it was

### Requirement: flume host answers a read ask

flume host's socket SHALL take `{"ask":"read"}`, and `{"ask":"read","place":<id>}` for one place by its id in the store. It SHALL answer one `{"document": {"store": <id>, "places": [...]}}` line, with every place, or with the one place or none, and close the connection. It SHALL read the store as it stands and commit nothing (`reads-go-through-the-resident`).

#### Scenario: Every place and one

- **WHEN** a client asks `read` of a flume host whose store holds two places, and then asks `read` naming one of them
- **THEN** the first document holds both places, and the second holds that place alone

#### Scenario: A place the store lacks

- **WHEN** a client asks `read` naming an id that the store does not hold
- **THEN** the document holds no place

### Requirement: flume host answers a commit ask

flume host's socket SHALL take `{"ask":"commit","place":<id>,"base":<place or null>,"events":[...]}`. Where the store still holds that base of the place, it SHALL commit the events, answer `{"committed":true}` and close the connection. Where it does not, it SHALL answer `{"moved":true}` and commit nothing. A commit that the store refuses SHALL be answered by one `error` line with the store's words.

#### Scenario: Committed, then moved

- **WHEN** a client asks to commit a place's launch at the base of no place, and then asks the same commit again
- **THEN** the first is answered `committed`, the second `moved`, and the store holds the place once

#### Scenario: An event its schema refuses

- **WHEN** a client asks to commit a `QuestionAsked` whose words are longer than its schema allows
- **THEN** flume host answers an `error` naming `v1.QuestionAsked`, and the store holds nothing of it

### Requirement: A client that closes after its hello asked nothing

flume host SHALL take a connection whose client closes after the hello as a reach that asked nothing, and SHALL say nothing of it.

#### Scenario: A reach

- **WHEN** a client says its hello to flume host and closes the connection
- **THEN** flume host answers its hello, writes no line of its own, and goes on serving

## REMOVED Requirements

### Requirement: flume host answers a store ask

**Reason**: The `read` ask gives flume's store as it stands, and flume host no longer brings the store into line before it answers. flume host does not run without its store open.

**Migration**: `flume store` asks `read`. A client that asked `{"ask":"store"}` asks `{"ask":"read"}`.
