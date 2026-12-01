# Design

## Context

flume's store landed with the LiveStore profile, flume host's lead of
the store, and the core's reading of the held state for it. A review
held them against the accepted claims, and this change closes each gap
that it found.

## Decisions

### 1. A place with no trace has no id in the store

`store_id` gives an `Option`: the trace's id, or none. The facts of a
place for the store, from its held state or from status, are none for a
document that names no trace, so the store holds nothing of it and
status gives no `store_id` (`a-place-is-named-in-flumes-store-by-its-trace`).
The held state's trace stays optional, since a document from before
traces still reads. No document on deneb lacks one: each was given its
trace once, by a command that is not committed, under the document's
lock, its span ended at its tidy time so that no later write sends a
signal for it.

Alternatives: an empty `store_id`, which the schema refuses at the
commit, and which status would give as an id. A held state whose trace
is required, which changes the held state's format for no place that
exists.

### 2. One check of an event, in flume-events

flume-events holds the check of an event against its version's JSON
Schema, its validators built once. The fake drive store and the
LiveStore profile both call it before a commit, so the two ends check
alike (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).
The profile checks on the caller's thread, before it asks the store's
task.

Alternatives: a second copy of the fake's check in the profile, which
two places would keep.

### 3. A run goes on past a refused place

`keep_drive` commits the events of each place on their own and answers
`Kept`: each commit made and the words of each refusal. Only a store
that cannot be read stops the run. flume host says each refusal on a
line of its own (`flume-host-brings-flumes-store-into-line-with-the-held-state`).
The events of one place never depend on another's, so a refusal leaves
the others whole.

### 4. The store's task stays, on flume host's tracker

The profile keeps one task that owns LiveStore's store, with an `mpsc`
inbox: the pattern that `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`
names. The task runs on the tracker that it is given, flume host's,
under a child of flume host's token. It holds the folder's lock until
the store is shut down, so a store opened again never meets a leader
that still drains. flume host gets the store as `Arc<dyn DriveStore>`
from `profiles::drive_store`, and lets it go at its stop: the token ends
the task, and the tracker waits on it.

A commit waits on `sync_state_changes()` until the head that the leader
confirmed reaches the session's head after the commit. The stream is
read from before the commit, and a state older than the commit never
reaches that head, so no state is missed and none is mistaken. The
wait keeps its bound of 30 seconds, so a leader that never takes a
commit fails the commit and does not hold the core's thread.

The seam stays synchronous, and its calls wait on the task's answer
from a thread of the blocking pool, as the core runs. The profile's
tests run on tokio's test runtime, one thread with its clock paused, and
make their seam calls through `spawn_blocking`, as flume host does
(`the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`).

Alternatives: no task, the store held by the profile and the wait made
with `Handle::block_on`. It names no inbox, but it has nothing that the
tracker and the token end, and nothing that holds the lock until the
store is shut down.

## Risks / Trade-offs

- [A document from before traces on another host has no place in the
  store.] → Every document that flume writes names a trace, and a
  document with no trace is one that only a tidied place keeps.
