# Spec Delta

## ADDED Requirements

### Requirement: store asks flume host for flume's store

`flume store`, with or without `--json`, SHALL ask the host's `flume host` on its socket for flume's store and print its document: the store's id and each place that it holds. flume host SHALL bring the store into line before it answers. The command SHALL build no core and open no store. Where no `flume host` answers, it SHALL be refused, naming the socket and the host's service manager (`reads-go-through-the-resident`).

#### Scenario: Asked through the resident

- **WHEN** a place is launched on a scratch host whose `flume host` runs, and `flume store --json` is asked
- **THEN** the answer names the store `flume_local` and holds the place under the `store_id` that `flume status --json` gives it

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager

### Requirement: flume host answers a store ask

flume host's socket SHALL take `{"ask":"store"}`, bring the store into line, answer one `{"document": ...}` line with the store's id and its places, and close the connection. Where its store is not open, it SHALL answer a refusal naming why (`flume-host-serves-status-and-its-subscription-on-its-socket`).

#### Scenario: A store that is not open

- **WHEN** flume host runs while another process holds its store's folder, and `flume store --json` is asked
- **THEN** the answer is a refusal naming the store's folder, and status still answers
