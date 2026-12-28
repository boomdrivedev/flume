# Verify

Read at `ef62898dbb`, against `bolt/flume-next`. **The work holds, by reading the code, the tests and the documents. The whole gate has not finished on this head: the rest of `flume:test` is owed.**

## The checks

`sluice exec bolt/flume-next` was started once and ended by hand after about five minutes, on the person's word of 2026-12-27 that tests of a next bolt run on the Mac Studio. It gives no verdict, and the merge queue holds no pass of the whole gate from it. Nothing had failed when it ended.

| Check | Outcome before the end |
|---|---|
| `events:test`, `seams:test`, `fakes:test`, `core:test`, `conformance:test`, `nix:test` | passed |
| Format and lint of `events`, `seams`, `fakes`, `core`, `conformance` and `flume` | passed |
| `root:format`, `root:fence`, `root:openspec`, `nix:typecheck`, `events:schema-generated`, `site:build` | passed |
| `flume:test`, the crate's unit tests | 866 passed, `a_panic_in_the_lead_is_said_and_the_lead_goes_on` among them |
| `flume:test`, the program `end_to_end` | cut off, with no failure so far. Each test of it that the specs name had passed |

**Runs owed, on the Mac Studio on the bolt's newest head:**

- `flume:test`, whose `end_to_end` program did not finish, and with it the whole gate.
- `the_sluice_profile_passes_the_merge_queue_scenarios`, of `check-tools`. It passed at `be1d62489b`, and nothing of the sluice profile or of its scenarios changed since. No gate runs it.

## OpenSpec

- `openspec instructions apply --json`: 25 of 25 tasks done.
- `openspec validate --strict`: valid.

## The requirements

| Spec | Outcome |
|---|---|
| `merge-requests` | Met. The unit tests of flume host's lead and of a read passed, and so did the test that runs every engine scenario |
| `seam-contracts` | Met over the fakes. Over the pinned sluice, at `be1d62489b` |
| `merge-queue-profile` | Met, both unit tests passed |
| `drive-store-profile` | Met, its four tests passed |
| `command-line` | Met, its end-to-end tests and the read's unit test passed |
| `base-places` | Met |

## A submission decided before its status

A request whose submission was made and decided before its status was written submits nothing more.

- Each ask's `v10.RetryRequested` has a cause that begins with a digest of the request's number and launch, and ends with random digits. `submitted_by` (`crates/flume-core/src/merge_requests.rs`) reads the place's events for a submission that the merge queue answered after that ask, and before anyone else's.
- Where it finds one, the request is said as it stands: `rejected`, how it ended, or `queued` while a fix or a named entry works.
- `a_request_decided_before_its_status` holds one submit in all over a core built afresh, the status `failed`, and a new submit for the next number at the same head. `a_request_mended_before_its_status` holds `queued` and then `head-changed`, never `blocked`.
- `flume retry --submission` has a random cause, so it never counts as a request's.

This keeps `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc` and `every-act-of-flume-is-safe-to-repeat@ce357261788a`.

## The claims

| Claim | The work |
|---|---|
| `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live@c60a184034b2` | Fits: a submit on the caller's ask alone, with no live place; a cancel withdraws it, and the store says `canceled`, or that the landing came first |
| `a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry@b24f3efd9685` | Fits: the request ends `failed`, and flume submits nothing itself |
| `a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5` | Fits: `queued` stands while a fix or a named entry works |
| `a-bolts-kind-names-the-kind-that-mends-its-branch@d09d05a8f4a1` | Binds the cloud. `head-changed` gives it the commit to ask for by the next number, and `design.md` cites this version |
| `flume-never-names-a-bolt@a9ad73ec942e` | Fits: the command, the events and the pages say base place |

## For the cloud

`failed` is also said where the fixes' bound is not reached: where each entry that a conflict named left the queue unlanded, or a hand withdrew the submission. The place waits on its caller then, and the schema has no other word for it. The cloud reads the reason to tell them apart.
