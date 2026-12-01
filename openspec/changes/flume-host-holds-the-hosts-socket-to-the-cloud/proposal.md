# Proposal

## Why

A host has no runner: `flume host` holds the host's socket to the cloud, and the cloud knows the host is alive, and how much room its streams have, only from that socket (`a-host-has-no-runner`, `each-host-has-one-host-object`). The cloud takes the socket at `GET /host/v1/connect` and reads `v1.Capacity` from it, and flume's main holds version 1 of the socket's schema, so `flume host` can now open the socket and send its capacity.

## What Changes

- While an account's `host.toml` attaches the host, `flume host` holds one socket to that account's cloud: a WebSocket upgrade at `/host/v1/connect` of the cloud's origin, signed by the host's key through weir's crates. Each account that the host is attached to has a socket of its own.
- On each connection the socket sends the host's capacity first: the host's agents running, its bound and its room, and each stream's name, priority, agents running, bound and room, as `v1.Capacity` in one frame `{id, name, args}`.
- `flume host` sends the capacity again only when its room changes, under a new id. After a reconnect it sends the whole capacity again, under the id it last sent. It never sends a copy for the cloud to compare.
- The socket is kept alive with the WebSocket protocol's own pings. A dropped socket is opened again on a bounded backoff with jitter, and each open stops at the family's limit.
- A refusal of the cloud, a frame the cloud closes the socket for, or a newer connection of the host that replaced this one, stops that account's socket until its `host.toml` is written again or `flume host` starts again. Each is said in one line.
- A capacity that version 1 cannot carry, more than 16 streams or a stream's name of more than 64 characters, leaves out the streams it cannot carry, and says which in one line.
- With no `host.toml`, `flume host` works as before and opens no socket.
- `flume:cloud` proves the capacity at a running cloud: the scratch host that it attaches holds its socket, and the account's view names the host alive with its streams.
- weir's crates move to the revision whose `weir-attach` gives the connect's statement, so flume signs nothing of its own.

## Capabilities

### New Capabilities

- `host-socket`: `flume host`'s socket to the cloud for each account the host is attached to: its signed open, its frames and its capacity, when it sends the capacity, its pings, its reconnects and its refusals, and its proof at a running cloud.

### Modified Capabilities

None.

## Impact

- New: `crates/flume/src/host/socket.rs`, the socket of each attachment, and its tests.
- Changed: `crates/flume/src/resident.rs`, which starts the sockets' task and reads the capacity on each change; `crates/flume/src/host/mod.rs`, which names the new module; `crates/flume-core`, which gives the host's capacity; `crates/flume/tests/cloud.rs`; the section of `flume host` in `site/src/content/docs/reference/commands.md` and the command's help.
- Dependencies: `flume-host-socket`, `tokio-tungstenite`, `rustls`, `webpki-roots`, `backon` and `uuid` in `crates/flume`; weir's crates at a later revision of weir's main, and LiveStore's crates at the source and revision that weir names.
- Rests on a change of weir that gives the connect's statement in `weir-attach`, and builds on flume's main once `each-place-is-a-state-machine-built-from-its-events` lands.
- Nothing of flume's leaves the host but this socket and the calls that flume already makes, and nothing changes for a host with no `host.toml`.
