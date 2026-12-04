# Design

## Context

See proposal.md for why; the requirements are `specs/host-socket/spec.md`. This change codes the design of `flume-host-holds-the-hosts-socket-to-the-cloud` (flume, b4f28f71) whole, in the names that flume's code has now.

`flume host attach` writes one `host.toml` for each account the host is attached to, at `$XDG_CONFIG_HOME/flume/accounts/<account>/host.toml`, and keeps that account's key in the host's credential store under the file's path (`a-hosts-attachment-lies-in-flumes-configuration-folder`, `a-hosts-key-is-kept-under-the-path-of-its-host-toml`). Each account's host is a host of its own, with its own id and its own end at the cloud (`each-host-has-one-host-object`). `crates/flume/src/host/attach.rs` gives `Accounts`: the accounts folder, the store that keeps each host's key, reached only when a call asks it (`HostCredentials`), and the calls' words, `boomdrive` and `BoomdriveHost` (`weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller`). `crates/flume/src/resident.rs`'s `serves` takes `Accounts`, and its drive lead opens each drive's store with the first `host.toml` that names it (`a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`). A store's sync stays weir-resident's, on a socket of its own with a sync token (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`); this change does not touch it.

The cloud takes the socket as `flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema` gives it. The upgrade is `GET /host/v1/connect` with `Authorization: BoomdriveHost <key>.<time>.<nonce>.<signature>` and no subprotocol. Each frame is text holding `{id, name, args}`. The cloud applies each `v1.Capacity` once by its id, and keeps the last one while the host is quiet. It answers the WebSocket protocol's pings. It closes an older socket of the same host with `1000` and the words `a newer connection of this host replaced this one`, closes with `1008` for a frame it does not take, and answers a refused statement with 401. It sends nothing else (`sockets-hibernate-and-heartbeats-auto-respond`).

flume's main holds version 1 of the socket's schema in `crates/flume-host-socket`, and its Rust as weir writes it, `flume_host_socket::v1::Capacity` (`flume-hosts-socket-schema-is-a-crate-of-its-own`). Status already gives the host's agents running, its bound and its room, and each stream's, from one reading of the room queue (`crates/flume-core/src/room.rs`, `host_status`).

weir's crates, at the revision 4ab932d of weir's main that the workspace takes, give the socket's upgrade: `weir_attach::socket_upgrade(words, path, store, now)` gives the connect's address at the `host.toml`'s origin, over `wss` for an `https` origin and `ws` for an `http` one, and its `Authorization` header, signed by the key kept for that path with a fresh nonce, each good for one upgrade (`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach`, `weir-attach-forms-the-address-of-each-socket-at-the-clouds-origin`). weir-resident's `Tasks` gives a scope under a child of its stop token, `Tasks::core` runs a synchronous call on the blocking pool, and `Clock` gives the wall time moved by tokio's clock. LiveStore's crates are at the source and revision of weir's workspace, fc59cee of afterthought's `livestore-contrib` (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`). This change moves neither.

A change runs beside this one, `each-place-is-a-state-machine-built-from-its-events`, which rewrites parts of `crates/flume/src/resident.rs`, `crates/flume/src/served.rs`, `crates/flume/src/host/mod.rs`, `crates/flume-core/src/room.rs` and `status.rs`. This change's code builds on flume's main once that change lands, so the two do not change flume host's code at once.

`boom query --path flume:<file>` gives no context of its own for any file this change touches, so each claim of flume binds each. This design relies on these, each read in full:

- `a-host-has-no-runner`, `each-host-has-one-host-object`, `every-connection-of-a-host-dials-out` and `nothing-leaves-a-host-but-the-tools-syncs-and-calls-git-forge-calls-and-otlp`: flume host holds the host's socket, and it dials out.
- `flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once`: one socket for each attachment, its ids, its capacity's streams, its pings, its backoff and its refusals.
- `each-account-takes-its-work-from-the-control-plane-it-names` and `hosts-are-registered-per-account-and-a-drive-is-served-by-any-host-of-its-stream`: a socket for each account, each carrying the host's whole capacity.
- `no-open-source-tool-needs-the-cloud` and `a-tool-reaches-the-cloud-only-through-its-store-and-the-workers-calls`: no `host.toml`, no socket; the socket is a host's call of version 1.
- `flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema`, `flume-hosts-socket-schema-is-a-crate-of-its-own`, `each-stores-events-have-one-schema-and-one-generator`, `hold-each-tools-sync-to-a-versioned-outbound-and-idempotent-contract` and `the-cloud-leads-each-stores-schema`: the frame and its message.
- `a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach` and `weir-attach-forms-the-address-of-each-socket-at-the-clouds-origin`: the upgrade's address and statement are weir's.
- `flume-host-keeps-its-socket-alive-with-websocket-pings` and `sockets-hibernate-and-heartbeats-auto-respond`: pings, and the whole capacity again after a reconnect.
- `an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff`, `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit` and `weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`: the backoff and the limit of an open. flume has no version of the limit's rule of its own, so it takes weir's limit, `weir_bounded::TRY_FOR`, as weir-resident's sync does.
- `a-tool-says-one-line-when-the-cloud-goes-and-one-when-it-returns` and `each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time`: the lines.
- `one-resident-per-tool`, `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`, `a-residents-core-stays-synchronous-behind-a-tokio-edge`, `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`, `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`, `a-gate-test-asserts-no-real-time-bound` and `a-tool-has-no-mode-that-only-its-tests-use`: where the socket's tasks run, and how they are tested.
- `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`: what a bound and a room are.
- `code-outside-a-profile-names-no-tool`: the socket names no tool. The cloud is no seam, as for the attach: `crates/flume/src/host/` holds the code that reaches it, and the core gives the capacity alone.
- `flumes-pages-and-help-speak-to-any-hosts-operator`: the help and the page name no cloud's product and no hosting.
- `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify` and `a-rule-is-proven-by-the-tests-named-for-it`: each task's check, and each test naming the claim it proves in its doc comment.

## Goals / Non-Goals

**Goals:**

- `flume host` holds a socket for each account the host is attached to, and the cloud shows each such host alive with its streams and their room.
- Each change of the host's capacity goes once, from flume host, which owns it.
- flume signs nothing of its own and forms no socket's address of its own: weir's attachment crate gives both.

**Non-Goals:**

- A message from the cloud to `flume host`. Version 1 has none.
- A launch's terminal relayed over the socket (`a-launchs-terminal-is-relayed-encrypted-end-to-end`), and a launch taken under a lease.
- A store's sync over this socket. Each store syncs on weir-resident's socket of its own.
- Status of the socket in `flume status`. Its lines on standard error say what it does.
- A check in flume's gate that a release offers only a version that the cloud's main speaks. `each-tool-offers-only-schema-versions-the-cloud-speaks` binds boomdrive, whose set releases each tool, and the person's rule for this work keeps every word of the cloud's product and hosting out of flume's code: "No word of the cloud's product or hosting in flume's code, docs or help."
- A bound on the streams of a host's configuration, or on their names.
- A move of weir's crates or LiveStore's.

## Decisions

### One socket for each attachment

`serves` starts one task, on its `Tasks`, that holds the sockets. It reads `Accounts`' folder at its start and at each move of `changed`, which moves after each settle, each commit a store takes and each event in flume's state folder. For each `host.toml` there, it holds one socket, a task in a scope of its own (`Tasks::scope`), under a child of the resident's stop token. A file that goes stops its scope. A file written again, by its modification time, starts its socket again where a refusal stopped it. With no folder or no file, no socket runs and nothing reads a key.

Each socket carries the host's whole capacity. A stream is the host's and no account's: flume maps no stream to an account, and the room of each stream is room for any account's launch (`hosts-are-registered-per-account-and-a-drive-is-served-by-any-host-of-its-stream`).

Alternatives:

- One socket for the first account alone. Each other account's end would never show the host alive.
- A watch of the accounts folder by file events. The resident already reads again at each move of `changed`, at least once a minute, so an attach made while flume host runs opens its socket by the next settle with no watcher of its own.

### The upgrade is weir's attachment crate's

Each open asks `weir_attach::socket_upgrade` for the `host.toml`'s path, with `Accounts`' key store and words and the time of `weir_resident::tasks::Clock::system()`, through `Tasks::core`, since it reads the file and the key store. It gives the socket's address and its `Authorization` header. Each upgrade is used for one open, so each open has a nonce of its own. flume forms no address and signs nothing: the brief of this work says "use weir's crates for the signed upgrade. Write no signing of your own."

Alternatives:

- flume writes the statement's context and signs it. It would need the key's signature, which weir keeps private, and the statement's form would have two owners.
- weir-resident opens the socket. The socket is flume host's (`a-host-has-no-runner`), and weir-resident holds a store's sync alone.

### The socket's client is tokio-tungstenite over rustls

The socket is `tokio-tungstenite` at the version the build already holds for LiveStore's sync, 0.30, with `rustls-tls-webpki-roots`, and `rustls` 0.23 with `ring`. flume gives each connect a rustls client configuration of ring's provider and webpki's roots, so it sets no default of the process. The address that weir gives is `wss` or `ws`, and the client opens it as given, with the `Authorization` header and no subprotocol. Each open, its TCP connection, its TLS and its upgrade, runs under one `tokio::time::timeout` of `weir_bounded::TRY_FOR`.

Alternatives: a socket written by hand, which the person's rule for this work refuses ("Libraries first: tokio-tungstenite or what weir's crates already use, not a hand-written socket"); or another WebSocket crate, which puts two clients in one build.

### The core gives the capacity, and the edge sends it

`flume-core` gives the host's capacity from the reading that status's host part takes: the room queue's host running, bound and room, and each stream's name, priority, running, bound and room, in status's order of streams, priority from the highest and then name. Status and the capacity read one queue, so they agree.

The edge, `crates/flume/src/host/socket.rs`, makes `flume_host_socket::v1::Capacity` of it. It leaves out each stream whose name is longer than 64 characters, then each stream past the first 16, and gives the words of each stream it left out and why. A frame is `{"id": <id>, "name": "v1.Capacity", "args": <capacity>}`, written by `serde_json`.

A host whose capacity version 1 cannot carry sends what version 1 can. The cloud then shows no room in a stream that the capacity left out, so no launch goes to that stream on this host, and the line names the stream. Sending no capacity would hide every stream, and a bound in the configuration would change every host for one message.

### Each change goes once, under its own id

A task of `serves` reads the capacity through `Tasks::core` at its start and at each move of `changed`. Where the reading differs from the one before, it gives it a new id, a random UUID of version 4, and puts it in a `tokio::sync::watch` channel that each socket follows. A reading equal to the one before changes nothing. Each socket sends the channel's capacity first on each connection, and again at each change of the channel. After a reconnect it sends what the channel holds: the same capacity under the same id where nothing changed, or the newer one under its own id. The cloud applies a capacity once by its id, so a capacity sent again changes nothing there.

flume host compares only its own readings, to find a change. It sends nothing on a timer, and nothing for the cloud to compare: the person's rule for this work is "Each change goes once, from the one that owns it. flume host sends its capacity when it changes, and the whole of it after a reconnect. It never sends a copy for the cloud to compare."

Alternatives:

- An id that is the capacity's digest. A capacity that returns to an earlier one would carry an id that the cloud already applied, and the cloud would keep the newer capacity.
- A fresh id on each send. A reconnect would then make the cloud record a change that did not happen.

### Pings, reconnects and refusals

Each socket sends a WebSocket ping every 30 seconds, and sends no text heartbeat. A socket that gives no frame within 30 seconds of a ping is taken as dropped. A send that does not end within `TRY_FOR` drops the socket too.

A socket that drops, or an open that does not reach the cloud, is tried again after a pause from `backon`'s exponential backoff, the crate that sluice takes for its retries: steps from 1 second, doubling to 30 seconds, with jitter, so each pause is its step and a random part of less than its step. The backoff begins again once a socket stays open for 30 seconds, so a cloud that closes each socket at once is not tried with no pause.

These stop the account's socket until its `host.toml` is written again or flume host starts again, each said in one line naming the account and why:

- an upgrade answered 401, as the cloud refuses a statement;
- an upgrade that weir cannot give, as for a key not kept, a key of another host or a `host.toml` that does not read;
- a close with `1008`, for a frame the cloud does not take;
- a close with `1000`: the cloud closes a socket so only when a newer connection of the host replaced it, and trying again would take the socket back from that connection.

Every other failure is tried again: no connection, a TLS failure, another status, a close with another code, or a socket that drops with no close. This follows weir's own rule for its tokens: a refusal is not tried again until what was refused changes.

`flume host` says one line, through `serves`' `Say`, when an account's socket drops or its first open fails, and one line when it opens again, and none for each try between. Each line about the cloud starts with its time in RFC 3339, in UTC to the second, then `flume host:` and its words.

When the resident stops, each socket sends a close with `1001` and its task ends, waiting no longer than `TRY_FOR` for the cloud's close, so the cloud sees the host quiet at once.

### The code, and flume host's files that it touches

- `crates/flume/src/host/socket.rs`, new: the capacity's message and its frame, one account's socket, and the task that holds a socket for each attachment, each public to flume's tests.
- `crates/flume/src/host/mod.rs`: `pub mod socket;` and the module's doc.
- `crates/flume/src/resident.rs`: `serves` starts the task that reads the capacity and holds the sockets, given the cores it builds, its `Accounts`, its `Tasks`, its `Say` and `changed`, beside the watch, the socket of status and the store's lead.
- `crates/flume-core/src/room.rs`: the capacity, read as status's host part reads the queue.
- `crates/flume/src/commands/mod.rs`: the help of `flume host` says that it holds the socket of each attachment.
- `crates/flume/Cargo.toml`, `Cargo.toml` and `Cargo.lock`: the crates below.
- `crates/flume/moon.yml`: the project depends on `host-socket`, and its `lint` and `test` inputs name `/crates/flume-host-socket/**/*`.
- `crates/flume/tests/socket.rs`, new, and `crates/flume/tests/cloud.rs`: the tests below.
- `site/src/content/docs/reference/commands.md`: the section of `flume host`.

`crates/flume` takes `flume-host-socket`, `tokio-tungstenite`, `rustls`, `webpki-roots`, `backon` with `tokio-sleep`, and `uuid` with `v4` as a dependency where it is a dev-dependency today.

### Tests

`crates/flume/tests/socket.rs` runs a stand-in cloud on `127.0.0.1`: `tokio-tungstenite`'s server side, which records each upgrade's path and headers and each frame, answers as each test asks, and closes with the codes the tests name. The tests run on a current-thread runtime with tokio's clock paused, where the waits are tokio's. Each account's key lies in a key store in memory, its `host.toml` written by `weir_attach::write_attachment` with the key's id, and handed in through `Accounts`, so no test reads the host's keychain. The capacity's tests read a core over the fakes. Each test's doc comment names the claim it proves.

`crates/flume/tests/cloud.rs` gains a test that `flume:cloud` runs. It attaches a scratch host as the attach's test does, holds that host's socket by the same function flume host holds it with, with its key in memory, and gives it a capacity whose stream `default` has a room of 3. It reads the account's view as the cloud's stand-in member until the view names the host `alive` with that capacity, or fails after 60 seconds. It names nothing of how the cloud is started.

## Risks / Trade-offs

- [`each-place-is-a-state-machine-built-from-its-events` has not landed] → This change's code is built on its base once that change lands and the base takes main in, so `resident.rs` and `room.rs` change once at a time.
- [A host's clock is off by more than 300 seconds] → The cloud refuses the statement with 401, the account's socket stops, and its line names the refusal. A sync token's call fails the same way. A restart of flume host tries again once the clock is right.
- [Two machines share one account's key] → Each replaces the other's socket. Each stops at its first close with `1000`, and its line says that a newer connection of the host replaced it, so the two do not take the socket from each other in a loop.
- [The capacity changes often] → Each change is one frame and one record at the cloud. flume host sends nothing between changes.
- [`changed` moves at each commit a store takes] → Each move reads the capacity once on the blocking pool; a reading equal to the one before sends nothing.
- [A capacity leaves out a stream] → No launch goes to that stream on the host, and a line names the stream and why at each capacity that leaves it out.
- [Tests on a paused clock over real sockets] → Each wait in the socket's code is tokio's, so the clock moves only when every task waits. The stand-in runs in the same runtime.
- [flume host reads the keychain as a service] → It reads the key that the attach kept, under the same user. A key it cannot read stops that account's socket with a line naming why.
