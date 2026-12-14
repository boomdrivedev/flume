## MODIFIED Requirements

### Requirement: store asks flume host for flume's store

`flume store`, with or without `--json`, SHALL ask the host's `flume host` on its socket to read flume's stores and print their document: for each drive's store, in order of the drive's id, its id, its drive and each place that it holds, and for each store that is not open, its id, its drive and why. The command SHALL build no core and open no store. Where no `flume host` answers, it SHALL be refused, naming the socket and the host's service manager (`reads-go-through-the-resident`).

#### Scenario: Asked through the resident

- **WHEN** a place is launched on a scratch host whose `flume host` the kit serves, and `flume store --json` is asked
- **THEN** the answer's stores name the store `flume_local` of the drive `local` alone, which holds the place under the `store_id` that `flume status --json` gives it, and the answer's `host` names `flume_host` with the sync `{"backend": "none"}`

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager

## ADDED Requirements

### Requirement: The stores' document gives the store of the host apart

flume host's answer to a `read` ask, which `flume store` prints, SHALL give its store of the host under `host`, with its id, `flume_host`, and its sync read at the ask, apart from `stores` and `closed`, which SHALL never hold it (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`, `flume-store-gives-each-open-stores-sync-read-at-the-ask`).

#### Scenario: A read of a host's stores

- **WHEN** the unit test `a_read_gives_the_store_of_the_host_apart` asks `read` of flume host's socket, served in the kit over the store of `local` that holds one place and the store of the host that holds one message
- **THEN** the document's `host` is `{"store": "flume_host", "sync": {"backend": "none"}}`, its `stores` hold `flume_local` alone with the place, and its `closed` is empty
