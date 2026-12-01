# Design

## Context

See proposal.md for why. This section holds what shapes the approach.

**flume today.** Each place is one document of held state, written whole by compare-and-set through the store seam, in `$XDG_STATE_HOME/flume/places/` (`a-place-document-is-written-whole-by-compare-and-set`, `flume-keeps-its-held-state-on-its-host-outside-every-repository`). Every flume process writes it: a command, a hook's settle, and flume host. Every write goes through three functions of the core: `Engine::create`, `Engine::update` and `Engine::remove_held` (`crates/flume-core/src/held.rs`). Telemetry already reads each write as the change between the state it read and the state it writes (`signals_between`). A tidied place whose ends wait on recipients keeps its document under a second id, `<location>@<at>`, with the same state, and status gives it beside the live places. flume host is the one resident (`one-resident-per-tool`). It holds the lock `host.lock`, runs the watch's settles, and serves status and a subscription to it on its socket. It reads status again after each settle and at each event in flume's state folder (`flume-host-serves-status-and-its-subscription-on-its-socket`, `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`). Its core is synchronous behind a tokio edge (`a-residents-core-stays-synchronous-behind-a-tokio-edge`).

**weir's generator (W1).** weir's main, at `1170d080929c3fc2471d14c8b3a00ac59cceaf5f`, holds `weir-schema` and `weir schema gen` and `weir schema check`. A store's schema is a folder of version folders. Each event is one file, `<Name>.schema.json`, with its permission in `x-permission`, and `shared.schema.json` holds the definitions that a version's events share. The Rust output is a folder that holds `mod.rs` and `v<N>.rs`. Each event is a serde struct that derives `livestore_schema::Event` under the name `v<N>.<Name>`, and each struct refuses a field that its schema does not name. The generated Rust needs `serde`, `serde_json` and `livestore-schema` in the crate that holds it. A tool holds its committed Rust to its schema with a test that calls `weir_schema::check`, so its gate needs no `weir` binary and no Node. The cloud writes its own TypeScript from its pinned copy (C3).

**LiveStore's Rust client.** It is in livestore-contrib, at the revision `a5346d4ae60f9046f39a10353dbe199e20703e39` that weir's tests build against. It is edition 2024 and needs Rust 1.99. The crate `livestore` gives `create_store`, a `Store` whose `commit` and `query` are synchronous calls, and a leader built by `Leader::builder` with `Storage::Folder(<folder>)`. The folder holds `eventlog.db` and `state<hash>.db`, both SQLite through `rusqlite` with SQLite bundled. A store with no sync backend keeps its events on the host. `EventInput::raw(name, args)` commits an event by its name and its JSON. `create_store` runs on a tokio runtime, and the store's leader runs as tasks on it.

**The cloud's permissions.** The cloud's definition holds `fw.read`, `fw.drive.create`, `fw.hosts.manage`, `fw.identity.admin`, `fw.map.edit` and `fw.rail.answer`. A host holds `fw.read` alone. C3 pins flume's schema and makes the cloud speak its version (`the-cloud-leads-each-stores-schema`).

This design relies on these claims:

- `each-tool-keeps-its-own-store-for-each-drive`: flume keeps a store of its own for each drive, and one process leads it on a host (decisions 7, 8).
- `each-stores-events-have-one-schema-and-one-generator` and `each-stores-schema-is-closed-json-schema-one-folder-per-version`: the schema is closed JSON Schema in flume's repository, one folder for each version, and weir's generator writes its Rust (decision 1).
- `a-stores-schema-holds-one-file-for-each-event-with-its-permission`, which is proposed and which weir's generator holds the schema to: one file for each event, its permission at its root (decisions 1, 3).
- `the-shared-framework-is-livestore-and-effect`: the store is a LiveStore store, on the host through LiveStore's Rust client. flume has no TypeScript, so it takes no Effect (decision 6).
- `a-store-syncs-only-through-boomdrive-cloud` and `no-open-source-tool-needs-the-cloud`: the store has no backend, and flume works the same with no cloud (decision 7).
- `a-host-that-is-not-attached-serves-one-drive-named-local`, which is proposed, by sluice's S1, for the whole system: a host that is not attached serves one drive, `local`, so flume's store is `flume_local` as sluice's is `sluice_local` (decision 7).
- `a-persons-decision-is-kept-by-the-tool-that-asks`: a place's questions and the answers that flume took are flume's to keep (decision 2). The answer that a person signs on a device of theirs comes with the rail's answer in wave 2.
- `the-cloud-learns-flumes-status-from-flumes-store` and `a-places-end-reaches-the-cloud-as-an-event-in-flumes-store`: the store holds what status gives of each place and each end of it, as events in the order flume made them (decisions 2, 8).
- `a-store-has-one-audience-and-a-share-is-a-drive-or-an-item` and `a-tools-store-holds-no-repository-content`: each event names one permission, and no event holds a path, a file of a repository or a terminal's bytes (decisions 2, 3, 4).
- `a-tools-store-carries-only-the-fields-its-schema-names`: each object of the schema is closed (decision 2).
- `one-host-at-a-time-holds-a-launchs-numbered-lease`, `each-leased-event-names-its-lease-and-each-act-runs-once`, `an-expired-offer-is-neither-launched-nor-acted-on` and `flume-runs-a-launch-as-planning-gave-it`: the offer and the lease carry the launch's id, the lease's number and its expiry, and each event of a place names its lease (decision 2). F4 takes leases.
- `a-live-control-is-the-clouds-on-every-host`: a live control is an event in flume's store (decision 2). The changes of host pools act on it.
- `an-act-is-done-only-after-its-event-is-committed`: it binds the acts that the cloud asks for. F1 has none of them, so it does not bind F1's local acts, which write held state first as they do today (decision 8).
- `hold-each-tools-sync-to-a-versioned-outbound-and-idempotent-contract`: each event names its version in its name, and LiveStore gives each event an id of its own (decision 6).
- `each-tool-offers-only-schema-versions-the-cloud-speaks`: no release of flume offers a version to the cloud while the store has no backend. The check that holds what flume offers to the cloud's main comes with the change that first syncs flume's store (decision 7).
- `a-residents-core-stays-synchronous-behind-a-tokio-edge`, `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock` and `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`: flume host opens the store at its edge, and the core reaches it only through the seam's synchronous calls on the blocking pool (decisions 5, 8).
- `one-resident-per-tool`, `flume-host-serves-status-and-its-subscription-on-its-socket`, `reads-go-through-the-resident`, `residents-speak-json-lines-over-a-unix-socket` and `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`: flume host alone opens the store, `flume store` asks it on its socket, and it brings the store into line on each change it learns of and each minute (decisions 8, 9).
- `a-place-document-is-written-whole-by-compare-and-set` and `flume-keeps-its-held-state-on-its-host-outside-every-repository`: the held state stays as it is and stays what flume reads (decision 8).
- `code-outside-a-profile-names-no-tool`, `a-profile-implements-its-seams-interface-and-nothing-of-the-core` and `one-conformance-suite-holds-every-profile-to-flumes-contracts`: the drive store is a seam, its profile alone names LiveStore's store, and one set of scenarios holds the fake and the profile (decisions 5, 6).
- `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`: the drive store, like the store seam, is the host's and no repository's. It has one profile on every host, and the `[profiles]` table names none (decision 5).
- `logic-is-tested-as-units-and-few-tests-run-the-binary`, `a-gate-test-asserts-no-real-time-bound` and `a-tool-has-no-mode-that-only-its-tests-use`: the core's reading of the store is tested as units over the fakes, and one walkthrough runs the binary (decision 10).
- `each-part-is-a-moon-project`, `one-task-per-check`, `each-tracked-file-has-a-formatter`, `tools-at-their-pinned-versions`, `main-names-version-0-0-0`, `the-gate-validates-specs-strictly` and `open-changes-archive-cleanly`: the new crate is a moon project with a task for each check, the generated Rust is left to no formatter by name, Rust moves by its one pin, and the change validates strictly and archives cleanly (decisions 1, 11).
- `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`: each task names its own narrow check.

The design departs from none.

It proposes three decisions to Boom, each caused by `each-tool-keeps-its-own-store-for-each-drive`: `flume-host-brings-flumes-store-into-line-with-the-held-state` (decision 8), `a-place-is-named-in-flumes-store-by-its-trace` (decision 4) and `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold` (decision 3).

## Goals / Non-Goals

**Goals:**

- flume's schema, version 1, in weir's form, with the Rust that weir writes from it, committed and held alike.
- flume host leads one store for each drive that its host serves, and after each change that it learns of, the store holds what the held state holds of each place.
- A check, run by the gate, that the store and status agree for every place.

**Non-Goals:**

- Syncing. The store has no backend (W3, F3).
- Reading `host.toml`, attaching a host and the host's key (W2, F2).
- Acting on an offer, taking a lease, or acting on a live control (F4, host pools). F1 defines their events alone.
- Reading anything of flume's from the store. The held state stays the one source that flume reads.
- Checking an event against its version as it is read (W3, C1).
- A person's answer signed on a device of theirs, and the rail (wave 2).
- TypeScript. The cloud writes its own from its pin (C3).

## Decisions

### 1. The schema lives in a crate of its own, `flume-events`

```
crates/flume-events/
  Cargo.toml
  moon.yml                    the moon project `events`
  schema/v1/                  flume's store's schema, version 1
    PlaceLaunched.schema.json ...
    shared.schema.json
  src/
    lib.rs                    the crate: the events by version, Event, Places
    generated/                what `weir schema gen` writes; no one edits it
      mod.rs
      v1.rs
    event.rs                  Event: one variant for each event, its name and its JSON
    places.rs                 Places: the places that a list of events makes
  tests/
    generated.rs              the generated Rust is what weir writes from the schema
    examples.rs               each example of each event reads through its type and its schema
```

The schema is public, as flume's repository is, and the cloud pins it by revision and path. The crate holds what defines the events: the schema, their Rust, and what they mean. `lib.rs` takes the generated folder as `#[rustfmt::skip] #[path = "generated/mod.rs"] mod generated;` and gives its versions as `flume_events::v1`. `Event` is flume's own enum of every event of every version, with its name (`T::NAME` of the generated struct) and its JSON, read back from a name and JSON. `Places` is the fold: the places, with their stages, questions and ends, that a list of events makes (decision 5).

The generated Rust is written once by `weir schema gen crates/flume-events/schema --rust crates/flume-events/src/generated`, run from weir's main at the revision that `Cargo.toml` takes for weir's crates. `weir schema check` with the same arguments then passes. The test `the_generated_rust_is_what_weir_writes` calls `weir_schema::check` with the Rust output alone, and fails naming each file that differs. `weir-schema` is a dev-dependency at the same revision as weir's other crates, so the gate needs no `weir` binary and no Node. `treefmt.nix` excludes `crates/flume-events/src/generated/*` by name, since the test holds the generated bytes as weir writes them. Biome formats the schema's JSON, as it does each JSON file of the tree.

Alternatives: the schema at the root, `schema/`, which no crate's tasks would read, so a second project would own its check. The generated Rust in `flume-seams`, which would put generated code and its lints in the crate that every other crate takes.

### 2. Version 1's events

Every place event carries `place`, the place's id in the store (decision 4), and `lease`, the launch and the lease's number that the place runs under, null for a place that no lease gave. Every time is RFC 3339 in UTC. No event carries a path, a brief of a local launch, a prompt, a file or a terminal's bytes.

| Event | Who commits it | Permission | What it says |
|---|---|---|---|
| `PlaceLaunched` | flume host | `fw.host.report` | A place: its name, its kind and the kind's version and identity, its repository's `owner/name`, its branch and base, whether it lands, its stream, its mark, its stages by name in order, and when it was launched. A second one for the same place replaces those facts. |
| `PlacePhaseChanged` | flume host | `fw.host.report` | The place's phase: `making`, `live`, `over`, `gone` or `tidied`, with why its work is over, `landed`, `dropped` or `done`, and the commit that landed. |
| `PlaceRemoved` | flume host | `fw.host.report` | The place's document is gone from the host. |
| `StageChanged` | flume host | `fw.host.report` | A stage, by its index and name: its state in status's words, how many times it started, and since when it stands so. |
| `QuestionAsked` | flume host | `fw.host.report` | A question that waits on a person: a stop-short that needs an answer, by its end's key, or a decision of a statechart place, by its id `<region>#<n>`. Its stage, its words and whom it names. |
| `QuestionAnswered` | flume host | `fw.host.report` | The answer that flume took for a question: its words, who gave it and when. |
| `EndRecorded` | flume host | `fw.host.report` | An end of the place, by its key: of a stage, of a submission, a stall or the work's end, with its stage and start where it has them, its word, and when flume read it. |
| `LaunchOffered` | planning | `fw.launch.offer` | A launch as planning gives it: its id, the lease's number and its expiry, the repository's `owner/name`, the kind's identity, the place's name, the brief, the base, the stream, the priority, the intent and whether its submission is held. |
| `LeaseTaken` | flume host | `fw.host.report` | flume took a launch's lease: the launch, the number, the place, the host where `host.toml` names one, and when. |
| `LiveControlAsked` | a member | `fw.hosts.manage` | A live control by its id: pause, resume or drain a stream, give a place a priority, or move a place's agent to a stream. |
| `LiveControlAnswered` | flume host | `fw.host.report` | flume's answer to a live control: done or not, its words, the host, and when. |

`shared.schema.json` holds the place's id, a time, a launch's lease, a stage's state, why work is over, and a live control's act, a `oneOf` tagged by `act`. Each event gives `examples`, which the test `each_example_reads_through_its_type_and_its_schema` reads through the event's Rust type and holds to its JSON Schema with `jsonschema`. The event's file holds each limit of a value: the id's 32 hexadecimal digits, a time's `date-time` format, a lease's number of at least 1, and the length of words.

The stage's state is status's word for it (`not-reached` to `hibernating`, as `StageState::word` gives it). The end's key is the key that callers name an end by (`EndKey`).

F1 commits the seven events of a place and nothing of the other four. Their shapes are here so that the cloud pins one version 1 that F4, C4 and the host pools take.

Alternatives: one event for each field that changes, which would make a launch tens of events. A whole place in one event at each change, which would carry every stage again for one stage's change, and would not say what changed.

### 3. The permissions: what a host, planning and an operator hold

An event that flume host commits about its own work needs `fw.host.report`, a new permission that the cloud's host set holds and no role carries. An offer needs `fw.launch.offer`, a new permission that only planning's principal holds. A live control needs `fw.hosts.manage`, which the operator and the owner already hold. So a member cannot write a place's facts, and a host cannot offer itself work.

C3 adds `fw.host.report` and `fw.launch.offer` to the cloud's definition, `fw.host.report` to its host set, and gives `fw.launch.offer` to planning's principal, as it makes the cloud speak version 1 (`the-cloud-leads-each-stores-schema`). Until C3 pins it, version 1 can change in flume at no cost, since nothing reads it.

Alternatives: `fw.read` for what a host writes, as the cloud's test store does. Then any viewer could write a place's facts. One permission of flume's own for every event. Then whoever answers a live control could also write a place's facts.

### 4. A place's id in the store is its trace's id

A place's id in the store is the 32 hexadecimal digits of the trace that its launch names in its first document (`TraceHeld.trace`). It is made once for each launch, from the host's secret, and it stays the same when a tidied place's document moves to `<location>@<at>`. A location that a later launch takes again gets a new id. The id carries no path. A document that names no trace was written before flume kept traces, and only a tidied place keeps one: its id is the first 32 hexadecimal digits of the SHA-256 of its document's id. Where a write later gives such a document a trace, the store reads the old place removed and the new one launched.

Status gives each place's id as `store_id`, from the same function, so a reader joins status and the store by it.

Alternatives: the place's location, which is a path on the host and is taken again by a later launch. A new id written into the held state at each launch, which changes the held state that this change keeps as it is.

### 5. The drive store seam

The ninth seam, beside the store seam (`crates/flume-seams/src/drive.rs`):

```rust
pub trait DriveStore: Send + Sync {
    /// The store's id: `flume_<drive>`.
    fn id(&self) -> &str;
    /// Each place that the store's events make and that is not removed,
    /// in order of its id; or why the store cannot be read.
    fn places(&self) -> Result<Vec<PlaceFacts>, String>;
    /// Commits `events` in order, all or none; or why not.
    fn commit(&self, events: &[Event]) -> Result<(), String>;
}
```

`PlaceFacts` and `Event` are `flume-events`' own. `PlaceFacts` holds what the store gives of a place: its id, the facts of `PlaceLaunched`, its phase with why its work is over and the commit, its lease, each stage with its state, its starts and since when, each question with its answer, and each end's key with its word. `Places::apply` folds events into `PlaceFacts`, and it is the one meaning of the events in Rust.

The fake (`crates/flume-fakes/src/drive.rs`) keeps the events in order in memory and gives `Places::apply` over them. Before it takes a commit, it holds each event to its version's JSON Schema with `jsonschema`, from the schema files that `flume-events` gives with `include_str!`. It refuses the whole commit, naming the event and the place in it, where one fails. So every test of the core over the fakes holds each event that the core makes to the schema. A test scripts a refused commit, and reads back each commit.

The scenarios (`crates/flume-conformance/src/seams/drive.rs`) run against the fake and the profile: what a commit gives back through `places`, a place launched twice, a removed place gone from `places`, a commit refused whole, and the store read back after it is opened again.

The drive store is the host's and no repository's, as the store seam is. It has one profile, `livestore`, which flume host builds. The `[profiles]` table names none.

### 6. The profile: LiveStore's Rust client, with no backend

`crates/flume/src/profiles/drive/livestore.rs` opens the store of a drive in `$XDG_STATE_HOME/flume/stores/<store id>/`:

- It takes the lock `leader.lock` in the folder for as long as the store is open, and refuses to open a store whose lock another holds, naming the folder.
- It reads the store's client id from `client-id` in the folder, and makes it there at the first open.
- It builds a LiveStore `Schema` from the generated events of each version, with flume's tables and their materializers: `places`, `stages`, `questions`, `ends`, `offers`, `leases` and `controls`. Each materializer writes what `Places::apply` gives for the event, and the conformance scenarios hold the two alike.
- Its leader keeps its events in `Storage::Folder` of the folder, with no sync backend.
- `commit` commits each event by `EventInput::raw` with its name and its JSON. `places` reads the tables into `PlaceFacts`.

flume host opens the store on its tokio runtime at its start. The profile holds the `Store`, and its `commit` and `places` are synchronous calls that a core call makes on the blocking pool. Where LiveStore's `Store` cannot be called from a thread of the blocking pool, the profile answers each call through one task of the edge that holds the store, and the seam stays synchronous.

This is the one module of flume that names LiveStore's store. `flume-events` names `livestore-schema` for the derive that weir's generated Rust uses.

### 7. A host that is not attached serves one drive, `local`

flume names the drive of a host that is not attached as sluice does, so the two tools agree with no call between them (`a-host-that-is-not-attached-serves-one-drive-named-local`). Such a host is one drive, its own, with the id `local` (`a-store-syncs-only-through-boomdrive-cloud`). flume's store for it is `flume_local`, as sluice's is `sluice_local`: the store's name, an underscore and the drive's id (`a-store-of-a-drive-is-named-by-its-store-and-its-drive`). A drive id of the cloud is a UUID, so `local` names no drive of the cloud.

One function of the core, `drive_of`, gives the drive of a place's repository. On a host that is not attached, it gives `local` for every repository. Once `host.toml` names the host's drives (W2, F2), `drive_of` is the one place of flume's that reads them, and W3 gives the one way that each tool opens its store, its id and its folder. A host that attaches keeps `flume_local` with what it holds, and the stores of its drives are stores of their own.

The store has no backend, and nothing of it leaves the host. No release of flume offers version 1 to the cloud, since nothing syncs (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

Alternatives: a drive for each repository. A drive holds many repositories, and the page reads one store of flume's for a drive. The host's own id. A host that is not attached has no key, and so no id. Reading `host.toml` here. W2's crate is its one reader.

### 8. flume host brings the store into line with the held state

flume host is the store's one leader. No other process of flume's opens it. The held state stays the one record that flume reads and every process writes. After each change that flume host learns of, it runs one core call, `Engine::keep_drive(&dyn DriveStore)`:

1. It reads every place's held state through the store seam, and gives each `PlaceFacts` by `facts_of_held` and its drive by `drive_of`.
2. It reads the drive store's `places`.
3. `events_between(store, held, now)` gives the events that take the store's places to the held state's, in an order that the fold reads: for a place the store does not hold, `PlaceLaunched`, then its phase, its stages, its questions, their answers and its ends; for a place it holds, each fact that differs; for a place whose document is gone, `PlaceRemoved`.
4. It commits them, in one commit for each place.

`events_between` and `facts_of_held` are pure. For any store's places and any held state's, `Places::apply` of the store's events and the events between gives the held state's places. A run that finds nothing to change commits nothing, so a run repeated, and a run after a restart, commit nothing more. Where two documents name one id, as a tidied place does for a moment while its document moves to `<location>@<at>`, the store follows the one whose phase is furthest on. A commit refused is said in one line of flume host's, and the next run tries again.

flume host runs it at its start once the store is open, after each watch's settle, at each event in flume's state folder, at each `store` ask, and so at least once a minute. One run is in flight at a time, and a change heard while one runs makes one more run after it.

So each change that flume host reads is one or more events, in the order it read them. A change that another process writes and that a later write replaces before flume host reads it reaches the store as the two together: the store holds the later state, and its events say each fact that differs. flume host reads at each event in its state folder, so this is a window of the time one read takes.

Alternatives:

- Each process commits its own changes through flume host's socket. A change made while flume host is down would be lost, and the store would need a second way to catch up after it.
- Each write keeps the events it makes in the place's document, and flume host commits them and takes them out. Every change would reach the store, but the held state would gain a field, every process's write would change, and a document removed before flume host read it would take its events with it, so the removal would need a host document of its own.
- flume host reads status, with its live reads, at each change. Status reads the merge queue and each agent, which costs far more than the held state, for facts that the store does not carry.

### 9. Status and the store agree

The store carries, of each place, the facts that status gives from the held state. Status and the store agree for a place where `facts_of_status` of status's place equals the store's `PlaceFacts` of the same id in each of these: the place's name, kind, version and identity, repository, branch, base, whether it lands, stream, mark, phase and why its work is over and its commit; each stage's name, state and starts, in order; each question's key, words and answer with who gave it; and each end's key. They agree for every place where status gives exactly the places that the store gives, and each agrees. The times stay out of the check, since status gives no time for most of them.

`facts_of_status` reads status's own answer, so the check holds what a reader of `flume status` sees.

flume host's socket takes `{"ask":"store"}`. flume host runs `keep_drive` once, then answers `{"document": {"store": "flume_local", "places": [...]}}`, each place as `PlaceFacts` gives it, and closes the connection. `flume store`, with or without `--json`, asks it and prints the document, building no core. Where no flume host answers, it is refused as status is. Where the store is not open, the answer is a refusal naming why.

### 10. Where each behaviour is proven

- The core's units over the fakes (`crates/flume-core/src/tests/drive.rs`): `events_between` and the fold for each change, and status and the fake store agreeing after each act of a place's life: a launch, a stage's start and delivery, a stop-short that asks and an answer, a statechart decision and its answer, a submission that lands, a drop, a tidy with ends pending and the move to `<location>@<at>`, a location launched again, and a restart that commits nothing.
- The conformance suite's drive store scenarios, against the fake in `flume-fakes` and against the profile on a scratch folder in `crates/flume/tests/profiles/drive_livestore.rs`.
- The binary's tests: `flume store` through flume host in `crates/flume/tests/commands.rs`, and the walkthrough `a_fixs_store_agrees_with_status_as_it_lands` in the tools layer, which asks `flume store` and `flume status` after each step of a fix's life until it lands, and holds them to agree.

### 11. Rust 1.99.1 and weir's revision

`.prototools` and `rust-toolchain.toml` move to `1.99.1`, the least release that builds LiveStore's Rust client. A lint that the new release adds is fixed in the crate where it fires. `Cargo.toml` takes the four weir crates and `weir-schema` at `1170d080929c3fc2471d14c8b3a00ac59cceaf5f`, and the LiveStore crates at `a5346d4ae60f9046f39a10353dbe199e20703e39`. The code that reads a weir crate follows what moved in it. `nix/packages/git-crates.nix` gains an entry for each new git package, with its hash, and moves weir's entries to the new revision.

## Risks / Trade-offs

- [LiveStore's Rust client is experimental, and its API can change.] → flume pins one revision, the one weir's tests build against, and the profile is the one module that names its store. The conformance scenarios fail where a move of the revision changes what the store gives back.
- [LiveStore's `Store` may not take calls from the blocking pool's threads.] → The profile then answers each call through one task of the edge that holds the store, and the seam stays synchronous.
- [A change that a later change replaces before flume host reads it is not an event of its own.] → flume host reads at each event in its state folder, after each of its own settles and each minute, so the window is one read's time. Decision 8 says what each alternative would cost.
- [The first start of flume host after this change commits every place on the host at once, the tidied ones kept for their ends among them.] → It is one commit for each place, a few events each, once.
- [An id made from a document's id is unique on its host alone.] → Only a tidied document written before traces takes one, and the store is the host's own drive's until `host.toml` names drives. A trace's id is random, so two hosts' launches do not share one.
- [The cloud does not yet speak `fw.host.report` and `fw.launch.offer`.] → Nothing syncs until W3 and F3, and C3 adds them before it pins version 1.
- [A test on a current-thread runtime with a paused clock may find that LiveStore's leader waits on a timer.] → The store has no backend, so its leader has no sync to wait on. The profile's tests run on a runtime that the test builds for them.
- [The bundled SQLite grows the binary and its build.] → It is LiveStore's own dependency, the one the framework needs.

## Migration Plan

Nothing reads the store yet. At the first start of flume host after the upgrade, it opens `flume_local` and commits each place on the host. Rolling back is a downgrade of flume: the store's folder stays, unread, and a later upgrade opens it again and commits what differs. No held state moves.
