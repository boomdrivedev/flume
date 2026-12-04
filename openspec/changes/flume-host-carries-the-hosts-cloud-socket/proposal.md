# Proposal

## Why

A host has no runner: `flume host` holds the host's socket to the cloud, and the cloud knows that the host is alive, and how much room its streams have, only from that socket (`a-host-has-no-runner`, `each-host-has-one-host-object`). The cloud takes the socket at `GET /host/v1/connect` and reads `v1.Capacity` from it, flume's main holds version 1 of the socket's schema in `crates/flume-host-socket`, and the revision of weir that flume takes gives the socket's signed upgrade in `weir-attach`. So `flume host` can now open the socket and send its capacity, as the design of `flume-host-holds-the-hosts-socket-to-the-cloud` (flume, b4f28f71) gives it, which this change codes whole.

## What Changes

- While an account's `host.toml` attaches the host, `flume host` holds one socket to that account's cloud: a WebSocket upgrade at `/host/v1/connect` of the cloud's origin, its address and its `Authorization` header given by `weir_attach::socket_upgrade`, so flume signs nothing of its own. Each account that the host is attached to has a socket of its own.
- On each connection the socket sends the host's capacity first: the host's agents running, its bound and its room, and each stream's name, priority, agents running, bound and room, as `v1.Capacity` in one text frame `{id, name, args}`.
- `flume host` sends the capacity again only when it changes, under a new id. After a reconnect it sends the whole capacity again, under the id it last sent where nothing changed. It never sends a copy for the cloud to compare.
- The socket is kept alive with the WebSocket protocol's own pings. A dropped socket is opened again on a bounded backoff with jitter, and each open stops at the family's limit.
- A refusal of the cloud, a statement that weir cannot give, a frame the cloud closes the socket for, or a newer connection of the host that replaced this one, stops that account's socket until its `host.toml` is written again or `flume host` starts again. Each is said in one line.
- A capacity that version 1 cannot carry, more than 16 streams or a stream's name of more than 64 characters, leaves out the streams it cannot carry, and says which in one line.
- `flume host` says one line when an account's socket goes and one when it returns, each starting with its UTC time, and none for each try between.
- With no `host.toml`, `flume host` works as before and opens no socket.
- `flume:cloud` proves the capacity at a running cloud: the scratch host that it attaches holds its socket, and the account's view names the host alive with its streams.

## Capabilities

### New Capabilities

- `host-socket`: `flume host`'s socket to the cloud for each account the host is attached to: its signed open, its frames and the capacity they carry, when it sends the capacity, its pings, its reconnects and its refusals, its lines, and its proof at a running cloud.

### Modified Capabilities

None.

## Impact

- New: `crates/flume/src/host/socket.rs`, the socket of each attachment; `crates/flume/tests/socket.rs`, its tests over a stand-in cloud.
- Changed: `crates/flume/src/resident.rs`, whose `serves` starts the task that reads the capacity and holds the sockets; `crates/flume/src/host/mod.rs`, which names the new module; `crates/flume-core/src/room.rs`, which gives the host's capacity; `crates/flume/src/commands/mod.rs`, the help of `flume host`; `crates/flume/tests/cloud.rs`; the section of `flume host` in `site/src/content/docs/reference/commands.md`.
- Dependencies: `crates/flume` takes `flume-host-socket`, `tokio-tungstenite`, `rustls`, `webpki-roots`, `backon` and `uuid`, each at the version the build already holds where weir's crates take it; `crates/flume/moon.yml` names `host-socket` among the project's dependencies. weir's crates and LiveStore's stay at the revisions the workspace takes.
- Its code builds on flume's main once `each-place-is-a-state-machine-built-from-its-events` lands, so the two changes do not change `flume host`'s code at once.
- Nothing of flume's leaves the host but this socket and the calls that flume already makes, and nothing changes for a host with no `host.toml`.
