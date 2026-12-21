# Verify

The verify stage of `a-bolts-base-waits-on-the-entries-its-conflict-names`, on `change/a-bolts-base-waits-on-the-entries-its-conflict-names` at `898a22ff5`, cut from `bolt/flume-follows-each-agent-by-one-observation`.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once with no command, read the base at `996b5e2` from this host's copy (origin as fetched at 2026-12-21T13:22:11Z) and ran the checks that the change affects since `ed71932`. It passed, exit 0:

```
Tasks: 26 completed (22 cached)
passed: 25 tasks (22 replayed)
recorded 3 results under their keys for 898a22f
```

Each task passed:

- format: `conformance`, `core`, `fakes`, `flume`, `seams` and `root` (674 files, 0 changed)
- lint: `conformance`, `core`, `fakes`, `flume` and `seams`
- `nix:typecheck` and `nix:test`
- `root:fence` (8 passed) and `root:changes` ("2 open, each valid under openspec validate --strict")
- `conformance:calls` (1 passed), `flume:calls` (6 passed) and `conformance:coverage`
- `seams:test` (182 passed), `core:test` (146 passed), `fakes:test` and `conformance:test`, the engine's scenarios among them
- `flume:test`, each suite: the lib's 702, `profiles` 325 and `socket` 49, `a_failure_of_the_cloud_is_tried_again` among them
- `plugin-claude:test`, `site:install` and `site:build`

`site:release` was left out, since it runs only in forge.

sluice also said `would conflict: crates/flume-core/src/settle.rs with bolt/flume-follows-each-agent-by-one-observation`. Since `ed71932` the base has moved to `996b5e2`, which changes `crates/flume-core/src/settle.rs` (176 lines, among them `38fb295ac`, "each pending place settles in its own task") and `openspec/specs/merge-queue-profile/spec.md`. This delta adds a requirement to that spec. No check fails on this. The conflict comes up at the change's submission, where the merge queue's conflict decides it.

## OpenSpec

- `openspec instructions apply --change a-bolts-base-waits-on-the-entries-its-conflict-names --json`: `state: all_done`, each of the 19 tasks of `tasks.md` done.
- `openspec validate a-bolts-base-waits-on-the-entries-its-conflict-names --strict`: `Change 'a-bolts-base-waits-on-the-entries-its-conflict-names' is valid`.

## The specs against the work

Each test that a scenario or a task names is in the crates' Rust and ran in the gate's suites. The code was read against each requirement.

### base-places

- **A settle forecasts a base place waiting on its caller.** `forecast_base` asks no forecast while `contested` stands or while a take of the branch is open. `no_forecast_while_the_merge_queues_own_take_is_open` holds it.
- **A conflict with the base, or a failed submission, launches the fix.** A conflict that names no entry launches at once, with no `read_entry` logged (`a_conflicting_submission_launches_mend`). A named entry that the base already holds launches `mend--spring-1` in the same settle (`a_conflict_whose_named_entry_the_base_already_holds`). An entry queued ahead launches nothing while it waits (`a_conflict_with_an_entry_queued_ahead`).
- **A fix's brief carries the merge queue's words.** `fixes::landed_line` and `verdict_of`'s `The entries it was contested with: <entries>.` hold it, with `a_fix_after_a_named_entry_landed_names_it_and_its_revision`.
- **A base place's fixes count toward its kind's bound.** `decide` counts the fixes whose `onto` is the found's revision, or every fix where the found holds no revision, and writes `onto`. `the_bound_counts_the_fixes_against_one_revision`, `the_bound_spent`, `the_bound_left_out` and `a_newer_revision_starts_a_new_count` hold it.
- **A take's outcome is read from the merge queue's record.** `collect_take` reads read-taken at each settle of a live base place. `a_take_the_merge_queue_made_after_a_landing` and `a_take_decided_before_the_held_state_followed_takes` hold it.
- **A take that conflicts or fails launches the fix.** `hold_outcome` marks `fix_waits` while a place on the branch is live, and `collect_take` decides the fix once none is live (`a_conflicting_take_while_a_change_works`).
- **A conflict that names a queued entry waits on it.** `verdict_at`, `hold_outcome` and `forecast_base` hold `ContestedHeld`. `a_submission_in_conflict_with_an_entry_ahead`, `a_forecast_in_conflict_with_an_entry_ahead` and `a_retry_while_it_waits_on_an_entry` hold the three scenarios.
- **Once a named entry lands, the fix takes the revision that holds it.** `Engine::contested` (`crates/flume-core/src/fixes.rs:486`) reads each entry with `read_entry`. It returns while an entry is waiting, under test, held or cannot be read. It takes `base_as_held` with no call to a remote, and waits while that revision does not hold each landed commit (`holds_since`). It decides the fix by compare-and-set on the wait. Where the branch's head holds the revision already, it launches no fix and waits on the caller. `a_conflict_with_an_entry_that_then_lands` and `the_branch_holds_it_already` hold it.
- **Once each named entry left the queue unlanded, the base place waits on its caller.** `Engine::contested` ends the wait. A submission's or a take's wait ends with words that name the entries and that they "left the merge queue unlanded". A forecast's wait ends with no words. It submits nothing. `a_conflict_with_an_entry_that_leaves_the_queue_unlanded` holds it.

### place-status

- **Status gives a base place's wait on the entries its conflict named.** `PlaceStatus::contested`, `waits_on` `merge_queue`, no stall, and the person's form at `crates/flume/src/commands/print.rs:871`. `waiting_on_an_entry_ahead`, `contested_left_out_of_other_places` and `a_base_place_waiting_on_an_entry_in_the_persons_form` hold it.
- **Status gives each fix's revision of the base.** Each fix's `onto`, and `1 of 2 fixes at c0ffee` in the person's form. `a_fixs_revision` and `a_fix_landed_in_the_persons_form` hold it.

### seam-contracts

- **A conflict names the entries it was contested with.** `Contester`, `with` on `SubmissionState::Conflict` and `SubmissionOutcome::Conflict`, and `entries` on `Forecast::Conflict`. The seam scenario "a conflict's outcome names the entries it was contested with" holds it.
- **The merge queue's read-entry.** `MergeQueue::read_entry`, whose default answers could not read. "read-entry gives an entry by its id until it is decided" and `a_merge_queue_that_keeps_the_seams_default_reads_no_entry` hold it.
- **The types of a conflict's entries and a base place's wait on them.** `ContestedHeld`, `BaseFix::onto`, `TakeHeld::follows` and `fix_waits`, each left out of the JSON where empty. `a_conflicts_entries_round_trip` and `a_base_places_wait_on_its_entries_round_trips` hold it.

### seam-fakes

- **The fake merge queue names a conflict's entries and reads an entry by its id.** `Plan::ConflictWith` and `read_entry`, logged `read_entry #<id> of <branch>`. `the_fake_merge_queue_names_a_conflicts_entries_and_reads_one_by_its_id` holds it.

### merge-queue-profile

- **sluice's conflict names its entries, and an entry is read by its id.** `contesters` reads `conflict.with[]`. `read_entry` reads sluice host's status through `records_of`. `a_conflict_records_entries_are_read_with_what_submitted_each`, `an_entry_is_read_by_its_id_from_sluice_hosts_status` and `a_conflict_with_entries_ahead` hold it.

The pages `guides/merge-queue.md` and `reference/state.md` say what task 6.1 asks, and `site:build` passed.

## Outcome

The checks pass. OpenSpec reads every task done and the change valid. The work meets each requirement and scenario of the five deltas. The change is archived with `openspec archive a-bolts-base-waits-on-the-entries-its-conflict-names --yes`. The base's move in `crates/flume-core/src/settle.rs` comes up as a conflict at the change's submission.
