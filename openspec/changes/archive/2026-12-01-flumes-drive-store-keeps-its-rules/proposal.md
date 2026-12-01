# Proposal

## Why

flume's store landed with gaps against the claims that bind it. A place
with no trace was named by a digest of its document's id, which is
transition code: every document that flume writes names a trace. The
LiveStore profile took each event without a check against its schema,
which `each-stores-schema-is-closed-json-schema-one-folder-per-version`
asks of each end. A run that brings the store into line stopped at the
first place that the store refused, so one place held back every place
after it. The specs cite two claims of a hosted service where flume's
own claims hold, and one requirement keeps numbered references.

## What Changes

- **A place is named by its trace alone.** A document that names no
  trace has no id in the store, and the store holds nothing of it.
  Status gives `store_id` only for a place whose document names a trace.
  Each document on a host that had no trace was given its trace once,
  by hand, before this change.
- **The LiveStore profile checks each event before a commit.** It holds
  each event to its version's JSON Schema through flume-events' check,
  which the fake drive store also calls. An event that fails refuses
  the whole commit, before the store is asked.
- **One refused place holds back no other.** A run commits the events of
  each place in turn. Where the store refuses one place's commit, the
  run goes on to the next place. It answers each commit and each
  refusal, and flume host says each refusal on a line of its own.
- **The store's task is the resident's.** The profile's task runs on
  flume host's tracker under a child of its token. It waits on
  LiveStore's sync states, not a poll, and the profile's tests run on a
  paused runtime of one thread.
- **The specs cite flume's own claims.** The requirements cite no claim
  of a hosted service and no numbered reference.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-stores`: a place's id is its trace's alone; a run goes on past
  a refused place; the requirements cite flume's own claims.
- `drive-store-profile`: the profile checks each event against its
  schema before a commit, and its task is tracked by flume host and
  ended by its token.
- `place-status`: `store_id` is the trace's id, and none where the
  document names no trace.
- `seam-contracts`: the one-interface requirement drops its numbered references to the rules of flume's core.

## Impact

- `crates/flume-events`: the schema check, which `jsonschema` now
  builds as a dependency of the crate.
- `crates/flume-core`: `store_id` and the facts of a place need a trace,
  and `keep_drive` answers each commit and each refusal.
- `crates/flume-fakes`: the fake drive store calls flume-events' check.
- `crates/flume`: the LiveStore profile, flume host's lead of the store,
  and the function in `profiles.rs` that gives flume host its store.
- Dependencies: `futures` and `getrandom`, at the versions that the lock
  already holds. `sha2` leaves the conformance suite, and `jsonschema`
  leaves the fakes.
