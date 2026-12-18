# Design

## Context

See proposal.md for why. flume-events holds the Rust that weir's generator writes from the store's schema (`each-stores-events-have-one-schema-and-one-generator@fdb635162496`), and events:schema-generated holds it byte for byte (`flumes-gate-checks-flume-events-generated-rust-with-events-schema-generated@bfcafbfbb765`). It gives two things a reader can name an event by:

- `NAMES`, each name `v<N>.<Name>` of the definition, by version and then by name.
- Each event's type, `v1::LaunchOffered` and so on, which derives LiveStore's `livestore_schema::Event` with its name as the associated constant `NAME`.

A version that replaces an event adds a new name and keeps the earlier one: `v6.LaunchOffered` would come beside `v1.LaunchOffered`, and `v1::LaunchOffered` would still compile (`each-schema-version-holds-only-what-it-adds-replaces-or-drops@e6fc32f2c279`). So the compiler refuses a selection only of a type that the definition no longer holds. A new version of a selected event is caught only by a test that holds the selection to `NAMES`. `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071` requires both: the name from the definition, and a test that holds the selection to the definition's list.

The readers that select by name are the drive store's profile, LiveStore's (`crates/flume/src/profiles/drive/livestore.rs`), and the drive store seam's list of launch and end events (`crates/flume-seams/src/drive.rs`). The list of makers that the profile opens each store with (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds@524522e923a4`) selects `v1.MoveMade` by name too. The tests that select are the conformance suite's engine scenarios, two of flume-core's unit tests, and the profile's tests that search the store's log.

## Goals / Non-Goals

**Goals:**

- Every selection of flume's store's events by name, in flume's code and its tests, takes the name from a generated type.
- Each crate that selects holds its selections to `NAMES` in one test, so a new version of a selected event fails that test until the selection reads it or passes it over.

**Non-Goals:**

- weir's generator and the generated Rust do not change.
- An assertion that an event's name is a name that a spec states keeps its spelling, as the claim allows: `assert_eq!(ended.name(), "v2.StageEnded")`, a list of names compared whole, and refusal words that name an event.
- An event made in a test with `Event::read(name, args)` keeps its spelling. The read refuses a name that the definition lacks, naming it (`each_event_reads_back_from_its_name_and_its_json`).
- A fake drive store scripted to refuse a commit holding a name (`refuse_holding`) keeps its callers. It scripts the fake and reads no event of the store.
- The names of flume host's socket messages, `v1.Capacity` and the rest, are flume-host-socket's schema and not the store's.

## Decisions

### A name comes from its type, through flume-events

flume-events gives `name_of::<T>()`, a `const fn` that answers `T::NAME` for a type `T` that implements `livestore_schema::Event`. Each selection names its events as `name_of::<v1::LaunchOffered>()`, in a `const` item where the selection is one, so the profile's `OFFER_EVENTS` and the seam's `LAUNCH_AND_END_EVENTS` stay constant arrays of `&str`. LiveStore's `EventQuery` takes its filter as names, and the profile keeps handing it names.

flume-seams re-exports `v1` to `v5`, `name_of` and the check, as it re-exports flume-events' other items, so the suite and flume-core reach them through the seam with no new dependency.

The alternatives:

- Writing `<v1::LaunchOffered as livestore_schema::Event>::NAME` at each site. Each crate that selects would take LiveStore's schema crate as a dependency of its own, though flume-events already holds it.
- Matching the generated `Event` enum's variants. A variant gives no name for LiveStore's filter. A replacement also keeps the earlier variant: the enum names an event `<Name>` in its lowest version and `V<N><Name>` in each later one. So a selection by variant compiles and passes over the new version, just as a spelled name does.

### One check holds a selection to the definition, in flume-events

flume-events gives `unclassed(read, passed_over)`. It answers each name of either list that `NAMES` lacks, and each name of `NAMES` that names, in another version, an event of `read` and that neither list holds. Two names are versions of one event where their `<Name>`, the part after `v<N>.`, is the same (`a-stores-schema-holds-one-file-for-each-event-with-its-permission@75985c6e943b`). A test asserts that it answers nothing, and on a failure the test's words name each name it answered (`a-gate-check-fails-what-it-cannot-read@8591711fbf84`). `passed_over` names a version that a selection leaves on purpose. A comment beside it says why (`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`).

flume-events holds the definition, so it holds the one check, and each crate's test calls it (`a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`). It is written over the generated `NAMES` alone.

Across the family, boom's judge, millpond and weir's ledger reader take the same claim now. The one owner of this check for every tool is weir's generator, writing it beside `NAMES`. Until weir writes it, flume-events holds flume's check. It reads only `NAMES`, so flume can take weir's check in its place unchanged.

The alternative was a test that classes every event of the definition, for each reader, as one it reads or one it passes over, as the claim's example does. Then each new event of any kind would fail every reader's test. The claim's harm is a new version of an event that a reader reads, and the check holds that alone.

### Each crate holds its own selections in one test

- flume-events: `MAKERS` takes `name_of::<v1::MoveMade>()`, and `the_makers_are_held_to_the_definition` holds it.
- flume-seams: `LAUNCH_AND_END_EVENTS` takes its three names from the types, and `the_launch_and_end_events_are_held_to_the_definition` holds it.
- flume, the profile: `ASKED`, `ANSWERED`, `DELIVERY_EVENTS` and `OFFER_EVENTS` take their names from the types, and the unit test `the_profiles_selections_are_held_to_the_definition` holds each one.
- flume, the profile's tests: the searches of the store's event log in `crates/flume/tests/profiles/drive_livestore.rs` take the name's bytes from the type. `the_logs_searches_are_held_to_the_definition` holds the names searched, with `v3.PlaceLaunched` passed over, since those tests commit version 1's launch.
- flume-conformance: a module of the engine, `crates/flume-conformance/src/engine/selected.rs`, gives one constant for each event that a scenario selects, and the list of them. Every scenario selects through those constants, and the unit test `the_suites_selections_are_held_to_the_definition` holds the list. The list holds both versions of `StageEnded` and of `PlaceLaunched`, so it passes over nothing. A scenario that reads one version chooses the version its store writes.
- flume-core: the two unit tests that select by name, `crates/flume-core/src/tests/drive.rs` and `crates/flume-core/src/tests/joined.rs`, take `name_of::<v1::PlaceEnded>()` and `name_of::<v2::StageEnded>()`. Each test holds its own name with the check, the second with `v1.StageEnded` passed over, since it reads a failed run's end.

A selection by a part of a name becomes a selection by whole names or by version. `ends_with(".StageEnded")` reads the names of `StageEnded`'s two versions, `starts_with("v3.RoomWait")` the two names of a wait for room, and `starts_with("v4.")` becomes the event's version compared with `DELIVERIES`.

### No seam, profile or event changes

The change reaches no tool. The profile stays LiveStore's, behind the drive store seam (`code-outside-a-profile-names-no-tool@b5d4362bd9a3`). It selects the same names it did, so what each reader gives, and what each conformance scenario proves, is unchanged (`one-conformance-suite-holds-every-profile-to-flumes-contracts@cfefdcfab3eb`). The fakes gain no test of their own (`a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`).

## Risks / Trade-offs

- [A selection added later spells its name again] → Only a test that lists a selection holds it. The claim binds the writer of each new selection, and the suite's constants are where a scenario takes a name from.
- [The suite's one list holds a version that one scenario never reads] → The list holds every name that any scenario selects. A new version of any of them fails its test, and each scenario's version is the one its store writes.
- [`name_of` is a `const fn` with a trait bound] → Rust has allowed one since 1.61, and the tree pins 1.99.1.

## Migration Plan

None. No event, schema, stored state or seam changes.
