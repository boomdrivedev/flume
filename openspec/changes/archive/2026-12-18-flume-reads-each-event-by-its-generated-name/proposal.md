# Proposal

## Why

flume spells the names of its store's events where it reads them. The profile's selections of a live control's ask and answer, a delivery's four events and a launch's offer, take and decline are strings (`crates/flume/src/profiles/drive/livestore.rs`). So is the seam's list of a place's launch and end events (`crates/flume-seams/src/drive.rs`), and so are the tests that select events by name, in the conformance suite and beside the profile. When an event's version changes, none of them fails: a reader reads nothing of the new name, and a test selects nothing and passes. timber-verify failed this way, matching `v1.PolicySigned` while the store wrote `v3.PolicySigned`. `a-reader-names-each-event-by-its-stores-generated-definition` binds every reader and every such test to the definition that weir generates from the store's schema.

## What Changes

- flume-events gives each event's name from its generated type, so a reader names an event by the type that weir's generator writes, and the compiler refuses a type that the definition no longer holds.
- flume-events gives one check that holds a selection of names to the definition: each name that the definition lacks, and each version of a selected event that the selection neither reads nor passes over, is named.
- The profile's selections, the seam's launch and end events and flume-events' list of the events that name their maker take their names from the generated types. A test in each crate holds them to the definition.
- Each selection of events by name in the conformance suite, in flume-core's tests and in the profile's tests takes its name from the generated types. The suite and each of those test files hold their selections to the definition in one test.
- The names that the store holds and the events that flume reads do not change.

## Capabilities

### New Capabilities

### Modified Capabilities

- `drive-store-schema`: flume-events gives each event's name by its generated type, and a check that holds a selection of names to the definition, which its own list of makers passes.
- `drive-store-profile`: the profile reads each event that it selects by its generated name, held to the definition in a test.
- `seam-contracts`: the drive store names a place's launch and end events by their generated names, held to the definition in a test.
- `clause-coverage`: the suite selects the store's events by their generated names, and one test holds its selections to the definition.

## Impact

- `crates/flume-events/src/lib.rs`: the name of an event's type, the check of a selection, and `MAKERS` from the generated type.
- `crates/flume-seams/src/drive.rs`: `LAUNCH_AND_END_EVENTS` from the generated types, and the re-export of the versions' modules, the name and the check.
- `crates/flume/src/profiles/drive/livestore.rs`: `ASKED`, `ANSWERED`, `DELIVERY_EVENTS` and `OFFER_EVENTS` from the generated types.
- `crates/flume/tests/profiles/drive_livestore.rs`: the searches of the store's log by name.
- `crates/flume-conformance/src/engine/`: a module of the names that the suite selects, and the selections of `command_stages.rs`, `launch_offers.rs`, `launches.rs`, `launching.rs`, `deliveries.rs`, `drive_store.rs` and `end_delivery.rs`.
- `crates/flume-core/src/tests/drive.rs` and `crates/flume-core/src/tests/joined.rs`: their selections by name.
- No change to the schema, the generated Rust, the store's events, a seam's behaviour or a dependency.
