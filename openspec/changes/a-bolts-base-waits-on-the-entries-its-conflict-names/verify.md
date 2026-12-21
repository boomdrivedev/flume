# Verify

The verify stage of `a-bolts-base-waits-on-the-entries-its-conflict-names`, on `change/a-bolts-base-waits-on-the-entries-its-conflict-names` at `6b97af41f`, cut from `bolt/flume-follows-each-agent-by-one-observation`.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once with no command, read the base at `3792214` and ran the checks that the change affects since `ed71932`. It failed:

```
failed: flume:test
sluice's sandbox refused the run network-outbound /private/var/run/mDNSResponder (a name lookup, by moon), network-outbound (by moon) and network-outbound /private/var/run/mDNSResponder (a name lookup, by git)
recorded 25 results under their keys for 6b97af4
```

The one failing test is `a_failure_of_the_cloud_is_tried_again`, in `crates/flume/tests/socket.rs` (`-p flume --test socket`, 48 passed, 1 failed):

```
---- a_failure_of_the_cloud_is_tried_again stdout ----

thread 'a_failure_of_the_cloud_is_tried_again' (49715739) panicked at crates/flume/tests/socket.rs:1859:5:
tried again 2s after a 503
```

The assertion at line 1859 wants the second upgrade after a 503 to come at 1s or more and under 2s. It came at 2s. The change touches neither `crates/flume/tests/socket.rs` nor flume host's socket. The run started under load ("waiting: the host is full"), and the test runs on a paused clock against a stand-in cloud. Whether the change or the load caused the failure, the gate fails, and the apply stage decides how to fix it.

Each of the other 26 tasks passed:

- format: `conformance`, `core`, `fakes`, `flume`, `root` and `seams`
- lint: `conformance`, `core`, `fakes`, `flume` and `seams`
- `nix:typecheck` and `nix:test`
- `root:fence` (8 passed) and `root:changes`
- `conformance:calls` (1 passed), `flume:calls` (6 passed) and `conformance:coverage`
- `seams:test` (182 passed, `merge_queue::tests::a_merge_queue_that_keeps_the_seams_default_reads_no_entry` among them), `core:test`, `fakes:test` and `conformance:test`, the engine's scenarios among them
- `plugin-claude:test`, `site:install` and `site:build`, whose links are all valid

Each of `flume:test`'s other suites passed, the 702 tests of the lib among them.

## OpenSpec

- `openspec instructions apply --change a-bolts-base-waits-on-the-entries-its-conflict-names --json`: `state: all_done`, each of the 18 tasks of `tasks.md` done.
- `openspec validate a-bolts-base-waits-on-the-entries-its-conflict-names --strict`: `Change 'a-bolts-base-waits-on-the-entries-its-conflict-names' is valid`.
- Each requirement that the `base-places` delta modifies is in `openspec/specs/base-places/spec.md`, and each modified requirement keeps every scenario that the spec holds of it and adds its own.

## The specs against the work

Each test that a scenario or a task names is in the crates: `round_trip.rs`'s two, `merge_queue.rs`'s default, the fake's in `fakes.rs`, the two seam scenarios and `will_conflict_with_entry_ahead` in `crates/flume-conformance/src/seams/merge_queue.rs` with the fake's and the pinned sluice's harness, the sluice profile's three, `fixes.rs`'s two, the base-places engine scenarios, the three place-status scenarios and `print.rs`'s two. Each test was read against its scenario, and the code against each requirement.

### base-places

- **A settle forecasts a base place waiting on its caller.** `forecast_base` asks none while `contested` stands or any take of the branch is open. `no_forecast_while_the_merge_queues_own_take_is_open` holds a take that the merge queue made itself under test, and asserts no forecast, the take open in status and `waits_on` `merge_queue`.
- **A conflict with the base, or a failed submission, launches the fix.** A conflict naming no entry launches at once. `a_conflicting_submission_launches_mend` asserts that no `read_entry` is logged. `a_conflict_whose_named_entry_the_base_already_holds` reads the landed entry by its id and launches `mend--spring-1` in the same settle, its brief's first line `Take main at <revision> into train/spring: ` naming the entry. `a_conflict_with_an_entry_queued_ahead` launches nothing while the entry waits and gives the wait in status. Once the entry lands, it launches `mend--spring-1` holding the revision of main that holds it.
- **A fix's brief carries the merge queue's words.** `fixes::landed_line` gives the line of design 4, "its submission", "its take" or "its forecast" by the cause. `verdict_of` adds `The entries it was contested with: <entries>.`, as `a_submission_in_conflict_with_an_entry_ahead` asserts of the wait's words. The unit test `a_fix_after_a_named_entry_landed_names_it_and_its_revision` holds the brief.
- **A base place's fixes count toward its kind's bound.** `decide` counts the fixes whose `onto` is the found's, or every fix where the found holds no revision, and writes `onto` on the fix. Held by `the_bound_counts_the_fixes_against_one_revision`, by `the_bound_spent` and `the_bound_left_out` against one revision of main, and by `a_newer_revision_starts_a_new_count`, which launches `mend--spring-2` holding main's new revision.
- **A take's outcome is read from the merge queue's record.** `collect_take` reads read-taken at each settle of a live base place. `a_take_the_merge_queue_made_after_a_landing` holds the take as take 1 at its revision, launches `mend--spring-1` with the take's conflict as its cause, and launches nothing at the second settle. `a_take_decided_before_the_held_state_followed_takes` seeds a held state with no take, launches nothing for the take decided before, sets `follows`, and acts once on a take made after.
- **A take that conflicts or fails launches the fix.** `a_conflicting_take_while_a_change_works` asserts no fix and `fix_waits` while the change is live, then `mend--spring-1` with the take's conflict as its cause and `fix_waits` cleared once the change lands.
- **A conflict that names a queued entry waits on it.** `verdict_at`, `hold_outcome` and `forecast_base` hold `ContestedHeld` with its cause, queue, entries, revision tested against, files, words and since. `a_submission_in_conflict_with_an_entry_ahead` asserts the whole wait, `read_entry #<id> of main` at each of two settles, no fix and no forecast, and status's `waits_on` `merge_queue` with the entry, `main` and since. `a_forecast_in_conflict_with_an_entry_ahead` holds the forecast and the wait, launches nothing, asks no second forecast and reads the entry again. `a_retry_while_it_waits_on_an_entry` submits `train/spring` by name and gives no `contested` after.
- **Once a named entry lands, the fix takes the revision that holds it.** `Engine::contested` reads each entry by `read_entry`, takes `base_as_held` with no call to a remote, waits while that revision does not hold each landed commit (`holds_since`), and decides the fix by compare-and-set on the wait. `a_conflict_with_an_entry_that_then_lands`, the case of 2026-12-19, asserts the cause `Conflicted`, `onto` the revision that holds the entry, the brief, and no head asked of the fetcher. `the_branch_holds_it_already` asserts no fix, no wait, and words naming `bolt/ahead` and the revision.
- **Once each named entry left the queue unlanded, the base place waits on its caller.** `Engine::contested` ends the wait with words naming the entries and that they "left the merge queue unlanded", or none for a forecast, and submits nothing. `a_conflict_with_an_entry_that_leaves_the_queue_unlanded` runs ten settles with no fix and no submit, then the caller's retry submits `train/spring` by name.

### place-status

- **Status gives a base place's wait on the entries its conflict named.** `PlaceStatus::contested`, `waits_on` `merge_queue` and no stall. Held by `waiting_on_an_entry_ahead`, which checks the JSON too, by `contested_left_out_of_other_places` for a change and for a base place whose conflict named no entry, and by `a_base_place_waiting_on_an_entry_in_the_persons_form`.
- **Status gives each fix's revision of the base.** Each fix's `onto`, in the JSON and the person's form. Held by `a_fixs_revision` and `a_fix_landed_in_the_persons_form`.

### seam-contracts

- **A conflict names the entries it was contested with.** `Contester`, `with` on `SubmissionState::Conflict` and `SubmissionOutcome::Conflict`, and `entries` on `Forecast::Conflict` beside its words. Held by the seam scenario "a conflict's outcome names the entries it was contested with" against the fake.
- **The merge queue's read-entry.** `MergeQueue::read_entry` with the default that could not read. Held by "read-entry gives an entry by its id until it is decided" and `a_merge_queue_that_keeps_the_seams_default_reads_no_entry`.
- **The types of a conflict's entries and a base place's wait on them.** `ContestedHeld`, `BaseFix::onto`, `TakeHeld::follows` and `fix_waits`, each left out of the JSON where empty or false. Held by `a_conflicts_entries_round_trip` and `a_base_places_wait_on_its_entries_round_trips`.

### seam-fakes

- **The fake merge queue names a conflict's entries and reads an entry by its id.** `Plan::ConflictWith` and `read_entry`, logged `read_entry #<id> of <branch>`. Held by `the_fake_merge_queue_names_a_conflicts_entries_and_reads_one_by_its_id`.

### merge-queue-profile

- **sluice's conflict names its entries, and an entry is read by its id.** `contesters` reads `conflict.with[]`, by `from.head`, else `from.worktree`. `read_entry` reads sluice host's status through `records_of`, which `read_taken` shares. Held by `a_conflict_records_entries_are_read_with_what_submitted_each`, `an_entry_is_read_by_its_id_from_sluice_hosts_status` and `a_conflict_with_entries_ahead`.

The pages, `guides/merge-queue.md` and `reference/state.md`, say what task 6.1 asks, and `site:build` passed.

## The commits

None of the 13 commits from `e8fc4293b` to `6b97af41f` carries a `Signed-off-by:` line, which `CONTRIBUTING.md` asks of each commit. No check reads it, and the apply commits of earlier changes on the base carry none either.

## Outcome

OpenSpec reads every task done and the change valid, and the work meets each requirement and scenario of the five deltas as read. The checks fail on `flume:test`, at `a_failure_of_the_cloud_is_tried_again`, "tried again 2s after a 503". The change is not archived, and goes back to its apply stage.
