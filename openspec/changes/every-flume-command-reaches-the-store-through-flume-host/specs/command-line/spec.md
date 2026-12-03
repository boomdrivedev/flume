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

### Requirement: flume host answers a read ask

flume host's socket SHALL take `{"ask":"read"}`, bring the store into line, answer one `{"document": {"store": <id>, "places": [...]}}` line with the store's id and its places, and close the connection. Where its store is not open, it SHALL answer one `error` line naming why, and SHALL still answer status (`reads-go-through-the-resident`, `flume-host-serves-status-and-its-subscription-on-its-socket`).

#### Scenario: A read

- **WHEN** the unit test `a_read_gives_the_stores_document` asks `read` of flume host's socket, served in the kit over a store that holds one place
- **THEN** it reads one document line with the store's id and that place, and the connection closes

#### Scenario: A store that is not open

- **WHEN** flume host runs while another process holds its store's folder, and `flume store --json` is asked
- **THEN** the answer is a refusal naming the store's folder, and status still answers

### Requirement: A command reaches flume host before it acts

Each command that builds flume's core SHALL first reach the host's `flume host` on its socket, before it builds the core. Where none answers, the command SHALL be refused before it acts, naming the socket and the host's service manager. It SHALL write nothing and start no process. `flume host` builds its own core and reaches no socket (`each-command-of-flume-asks-flume-host`, `reads-go-through-the-resident`).

#### Scenario: A launch with no flume host

- **WHEN** the end-to-end test `a_launch_with_no_flume_host_is_refused_before_it_acts` runs `flume launch` on a scratch host where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager, and no place, worktree or branch is made

### Requirement: A hook that finds no flume host acts on nothing

A hook of flume's plugin that needs flume's core, and finds no `flume host` on its socket, SHALL act on nothing and write nothing. It SHALL say the refusal on its error stream, naming the socket and the host's service manager, and SHALL exit 0, so it never holds up the agent (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: A stop with no flume host

- **WHEN** the end-to-end test `with_no_flume_host_the_stop_leaves_no_process` runs `flume hook stop` in an agent that flume started, where nothing answers on flume host's socket
- **THEN** it exits 0, its error stream names the socket and the service manager, it leaves no process, and the place's held state is as it was

### Requirement: A client that closes after its hello asked nothing

flume host SHALL take a connection whose client closes after the hello as a reach that asked nothing, and SHALL say nothing of it.

#### Scenario: A reach

- **WHEN** the unit test `a_reach_is_said_nothing_of` says a hello to flume host's socket, served in the kit, and closes the connection
- **THEN** flume host answers its hello, says no line of its own, and still answers the next client

### Requirement: flume host says a panic in its core and goes on

A panic in a call of flume host's core SHALL end that call alone. flume host SHALL say the panic's words where it says that call's refusal, and SHALL go on: its watch settles again, its lead runs again, and a client is answered a refusal (`a-residents-core-stays-synchronous-behind-a-tokio-edge`).

#### Scenario: A settle that panics

- **WHEN** the unit test `a_panic_in_the_core_is_said_and_the_watch_goes_on` runs flume host's watch over a core whose build panics, until its backstop's settle
- **THEN** each settle is said not asked, naming the panic, and the watch ends only at its stop

## REMOVED Requirements

### Requirement: flume host answers a store ask

**Reason**: The `read` ask reads flume's store in its place, as the one ask of flume host's socket that reads the store.

**Migration**: `flume store` asks `read`. A client that asked `{"ask":"store"}` asks `{"ask":"read"}`.
