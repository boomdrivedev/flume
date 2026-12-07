# Proposal

## Why

flume writes by hand what weir's generator now writes from a store's
schema: the enum of every event of every version, with its names, its
reader and its LiveStore input (`crates/flume-events/src/event.rs`); the
list of every file of every version, with a checker of an event against
its version (`crates/flume-events/src/schema.rs`); and a second checker
of the socket's messages (`crates/flume-host-socket/src/check.rs`), with
three more in the tests. A new version means about six edits, and the
checkers already differ: the socket's checks no format. Finding 11 of
the cloud's review of flume's store
(`boomdrive-cloud design/research/2026-12-07-flume-store-pattern-review.html`)
asks that weir's generator write the event list and give the checker,
and weir's main at e1109212 does (weir's change
weir-generates-a-tools-event-list-and-its-checker), so one generator owns
what a store's schema gives each side
(`each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`).

weir's main at e1109212 also checks each event of a commit in
weir-resident, as the cloud speaks the store, before LiveStore takes any
(weir's change weir-checks-each-event-before-it-commits-it). weir's
crates move together, so flume takes that check with the generator, and
gives its store as the cloud speaks it when it opens a store
(`a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`).

## What Changes

- Every weir crate of `Cargo.toml` and `Cargo.lock` stands at weir's main
  e1109212, with `weir-instance`, the one check of a value against its
  version, beside them, and `nix/packages/git-crates.nix` holds each
  one's revision and fetchgit hash there.
- `crates/flume-events/src/generated/` and
  `crates/flume-host-socket/src/generated/` are written again by
  `weir schema gen` at e1109212: each version's files as text, the lists
  of versions and of names, `check`, and the store's `Event`.
- flume-events gives the generated `Event`, `NAMES`, `VERSIONS` and
  `check`, and keeps in its own `impl Event` only what an event means:
  the place it names, and the words of its refusal. Its hand-written
  enum, its list of files and its checker go. **BREAKING** for flume's
  crates: `Event::json` is `Event::args`, `Event::read` and
  `Event::input` refuse an event that fails its check with weir's
  refusal, and the module `flume_events::schema` goes.
- flume's own builders of an event from a place's facts make the
  version's type and its `Event` with no check, so an event past a limit
  is refused at the commit and never panics where it is made.
- flume-host-socket gives the generated `check` and weir's `Refused`
  and `Failure`, and its own checker goes. The tests hold each example
  and each refused instance through the generated `check` of their
  crate, and no crate of flume takes `jsonschema` any more.
- flume-events lists the versions of flume's store that the cloud
  speaks, 1 and 2, and the field that names the maker of `v1.MoveMade`,
  `by`. The drive store's profile opens each store with them and the
  generated `check`, so weir-resident's commit refuses an event of a
  version the cloud does not speak, one past the size of a message, and
  a `v1.MoveMade` that another principal made.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-schema`: the events are weir's generated `Event`, read
  only once checked; the schema's files, versions and check are the
  generated Rust's, and flume-events lists no file and writes no
  checker; flume-events lists the versions the cloud speaks and the
  makers' fields.
- `host-socket-schema`: the socket's check is the generated `check`,
  whose refusal names each place and keyword and no value.
- `drive-store-profile`: the profile holds each event through the
  generated check, its refusal holding no value of the event's, and
  opens the store as the cloud speaks it, so the commit refuses a move
  that another principal made.

## Impact

- `Cargo.toml`, `Cargo.lock`, `nix/packages/git-crates.nix`.
- `crates/flume-events`: `src/generated/`, `src/lib.rs`, `src/event.rs`,
  `src/places.rs`, `src/schema.rs` (removed), `Cargo.toml` and its tests.
- `crates/flume-host-socket`: `src/generated/`, `src/lib.rs`,
  `src/check.rs` (removed), `Cargo.toml` and its tests.
- `crates/flume`: `src/profiles.rs`, `src/profiles/drive/livestore.rs`,
  `src/host/socket.rs`, `src/host/repositories.rs`, `src/resident.rs`'s
  tests, `Cargo.toml`, and the tests `tests/socket.rs`,
  `tests/profiles/drive_livestore.rs`.
- `crates/flume-fakes/src/drive.rs` and `crates/flume-conformance`'s
  readers of an event's JSON.
- No change to flume's schemas, to the cloud, or to weir.
