# Proposal

## Why

On 2026-12-19, in the willdan drive, sluice sent back submission #1206 of a bolt's base as a conflict with #1205, a bolt queued ahead of it, not with main. flume read the conflict as one with main and launched a fix to take main in. The branch already held main at 0eb530f9, so the fix had nothing to take and ended short. flume's landing fix reads every conflict as one with the base (`crates/flume-core/src/fixes.rs`, `conflicted_line`), and reads none of the entries that sluice's conflict names (`a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with@ee33113e91a6`).

The rule is `a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5`: a conflict that names a queued entry waits on that entry, and the kind's bound counts the fixes against one revision of the base. flume acts on what sluice's record names, read whole, and writes no second reading of sluice's order (`flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now@3809b08f2a36`). Today flume also reads only the takes that a caller asked for, never the take that sluice makes after each landing (`a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask@9904332e84d8`), and it counts its kind's fix bound over the base place's whole life.

## What Changes

- **A conflict's entries are read whole.** The merge-queue seam names each entry that a conflict is contested with, by its id and what submitted it, on a submission's or a take's record and on a forecast. The seam reads one entry by its id. The sluice profile reads both from sluice's records, and the fake merge queue scripts them.
- **A conflict with no entry, or with entries the base already holds, takes the base at once.** The fix launches as it does now. Its words name the revision that it takes.
- **A conflict that names an entry still in the queue waits on it.** A take, a forecast or a submission of a base place whose conflict names an entry that is still waiting holds that wait: the entries, the queue they wait in, the revision tested against, and since when. While it waits, flume launches no fix and forecasts nothing, and status gives the wait.
- **Once the entry lands, the fix takes the revision that holds it.** Each settle reads each named entry by its id. Once each is decided and one landed, the fix takes the base's revision that holds each landing. Its brief names each entry and that revision. Where the branch's head already holds that revision, as after sluice's own take, no fix runs, and the base place waits on its caller's retry.
- **Once each named entry left the queue and none landed, the base place waits on its caller's retry.** flume does not submit it on its own (`a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry@b24f3efd9685`, `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live@28b1fbc82542`).
- **flume reads every take of a base place's branch.** A take that sluice made after a landing is read, held and acted on once, as a take that a caller asked for is. While any take of the branch is open, nothing is forecast of it. A take's fix waits while a place on the branch is being made or is live.
- **The bound counts against one revision of the base.** Each fix holds the base's revision that it was launched against. The kind's bound counts the fixes against the revision of the conflict or failure read, and a newer revision starts a new count. **BREAKING** for a base place whose kind's bound was spent across several revisions of its base: it launches again at a newer revision.
- **It carries the case of 2026-12-19.** Three tests in the conformance engine hold it: a conflict with the base takes it at once; a conflict with an entry that then lands takes the base at the revision that holds it; and a conflict with an entry that leaves the queue unlanded waits for the caller's retry.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `base-places`: a conflict that names an entry waits on it, then takes the revision that holds it or waits on the caller's retry; every take of the branch is read; no forecast while any take is open or an entry is waited on; a take's fix waits for the places on the branch; the fix's brief names the entries and the revision; the bound counts against one revision of the base; status gives the wait on the entries.
- `place-status`: status gives a base place's wait on the entries its conflict named, and each fix's revision, in the JSON and the person's form.
- `seam-contracts`: the merge-queue seam names a conflict's entries on a record and a forecast, and reads one entry by its id; the types of a contested entry, a base place's wait on its entries and a fix's revision.
- `seam-fakes`: the fake merge queue plans a conflict with entries ahead and reads an entry by its id.
- `merge-queue-profile`: the sluice profile reads a conflict's entries from sluice's records and reads an entry by its id from sluice host's status.

## Impact

- `crates/flume-seams/src/merge_queue.rs`: `Contester`, a conflict's `with` on `SubmissionState` and `SubmissionOutcome`, `Forecast`'s typed entries, and `MergeQueue::read_entry`.
- `crates/flume-seams/src/held.rs`: the base place's wait on its contested entries, each fix's revision of the base, and the take that flume follows; `round_trip.rs`.
- `crates/flume-core/src/fixes.rs`, `base.rs`, `take.rs`, `submit.rs`, `settle.rs`, `status.rs`, `list.rs`, `answer.rs`: the wait on the entries, its resolution, every take read, the bound per revision, and status.
- `crates/flume/src/profiles/merge_queue/sluice/mod.rs`: a record's `conflict.with[]` and `read_entry`.
- `crates/flume/src/commands/print.rs`: the person's form of the wait and of the bound.
- `crates/flume-fakes/src/merge_queue.rs` and `crates/flume-fakes/tests/fakes.rs`: `Plan::ConflictWith` and `read_entry`.
- `crates/flume-conformance/src/engine/base_places.rs`, `place_status.rs` and `seams/merge_queue.rs`: the scenarios.
- `site/src/content/docs/guides/merge-queue.md` and `reference/state.md`.
- No change to sluice. The person's held fix brief `brief-a-landing-fix-waits-for-the-entries-its-conflict-names.md` and its drafted patch `flume-6091-contested-wait-draft.patch` are folded in, the patch where the accepted claims still hold it.
