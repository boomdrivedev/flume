# Verify: a-bolt-takes-in-main-through-the-merge-queue-when-asked

Verified on `change/a-bolt-takes-in-main-through-the-merge-queue-when-asked`
at `5aa8521e0`, cut from `bolt/a-bolt-takes-in-main-with-no-agent`.

## The whole checks

`devenv shell -- sluice exec bolt/a-bolt-takes-in-main-with-no-agent`,
run once: **passed**, exit 0. sluice ran the gate's tasks, those tagged
`check-static`, for the projects the worktree's changes affect since
`9c102a4` on the base: `seams:format`, `seams:lint`, `core:format`,
`core:lint`, `fakes:format`, `fakes:lint`, `conformance:format`,
`conformance:lint`, `flume:format`, `flume:lint`, `root:format` and
`nix:typecheck`. sluice said "passed: 12 tasks" and "recorded 12 results
under their keys for 5aa8521". The site has no `check-static` task, and
the gate runs no test (`.config/sluice.toml`).

## OpenSpec

- `openspec instructions apply --change a-bolt-takes-in-main-through-the-merge-queue-when-asked --json`:
  `state` `all_done`, the 19 tasks of `tasks.md` (1.1 to 6.1) each
  `done`.
- `openspec validate a-bolt-takes-in-main-through-the-merge-queue-when-asked --strict`:
  "Change 'a-bolt-takes-in-main-through-the-merge-queue-when-asked' is
  valid".

## The specs against the work

Each scenario of the change's delta specs is held by a test or a
conformance scenario on the branch:

| spec | scenario | held by |
|---|---|---|
| base-places | A take asked of a base place waiting on its caller | `engine/base_places.rs` `a_take_asked_waiting_on_its_caller` |
| base-places | A take asked while a change works on its branch | `a_take_asked_while_a_change_works` |
| base-places | A take asked of a change | `a_take_asked_of_a_change` |
| base-places | A take asked while its submission is open | `a_take_asked_while_its_submission_is_open` |
| base-places | A take asked while its fix is live | `a_take_asked_while_its_fix_is_live` |
| base-places | Asked twice | `a_take_asked_twice` |
| base-places | Read under test, then landed | `a_take_read_under_test_then_landed` |
| base-places | A clean take | `a_clean_take` |
| base-places | A conflicting take launches mend | `a_conflicting_take_launches_mend` |
| base-places | A failed take launches mend | `a_failed_take_launches_mend` |
| base-places | A failed take with no fix kind | `a_failed_take_with_no_fix_kind` |
| base-places | The brief of a conflicting take's fix | `flume-core` `fixes.rs` `a_conflicting_takes_fix_takes_the_base_in` |
| base-places | The brief of a failed take's fix | `fixes.rs` `a_failed_takes_fix_makes_the_checks_pass` |
| base-places | A take refused | `a_take_refused` |
| base-places | A take withdrawn | `a_take_withdrawn` |
| base-places | A failed take delivered | `a_failed_take_delivered` |
| base-places | Twenty settles behind main | `twenty_settles_behind_main` |
| base-places | A retry while a take is open | `a_retry_while_a_take_is_open` |
| base-places | No forecast while a take is open | `no_forecast_while_a_take_is_open` |
| base-places | Waiting on its take | `waiting_on_its_take` |
| place-status | A take open, then landed | `engine/place_status.rs`, and `print.rs` `a_take_landed_in_the_persons_form` |
| place-status | Left out of other places | `engine/place_status.rs` |
| seam-contracts | A take answered with no wait, A take read until it lands, Nothing taken | `seams/merge_queue.rs` base place scenarios, over the fake and the pinned sluice (`the_sluice_profile_passes_the_base_place_scenarios`) |
| seam-contracts | Round trips | `round_trip.rs` `a_take_its_fixes_and_its_end_round_trip` |
| seam-fakes | Scripted takes | `flume-fakes/tests/fakes.rs` `the_fake_merge_queue_scripts_a_take` |
| merge-queue-profile | A base taken into a base place's branch over a scratch repository | `tools/merge_queue_sluice.rs` `a_base_taken_into_a_base_places_branch_over_a_scratch_repository` |
| merge-queue-profile | A take in conflict over a scratch repository | `tools/merge_queue_sluice.rs` `a_take_in_conflict_over_a_scratch_repository` |
| command-line | A take refused through the command line | `command_line.rs` `a_take_of_a_change_is_refused_through_the_command_line` |
| command-line | take's help | `command_line.rs` `each_commands_help_says_its_words` |

The requirements behind them hold in the code:

- `crates/flume-core/src/take.rs`: `Engine::take_base` refuses a place
  that is no base place, one whose work is over, one whose submission
  is open and one with a fix live, each naming why; answers an open take
  and writes nothing; otherwise claims the take, reads `before` and the
  base's revision, calls the seam's take and records its answer in one
  write. `Engine::collect_take` reads read-taken, never an inbox, takes
  the entry by the take's id, its request or by not being `before`, and
  acts once by compare-and-set, a conflict or a failure launching the
  kind's fix by `decide`, or, where the kind names none, waiting on the
  caller with words naming the take.
- `settle.rs` calls `collect_take` before `forecast_base`, and no settle
  asks a take. `base.rs` asks no forecast while a take is open,
  `acts.rs` refuses a retry of the submission naming the take, and
  `status.rs` gives the base place no caller's wait while the take is
  open, so it waits on the merge queue.
- `held.rs` records `EndOf::Take` for a take that did not land and none
  for a landed take; `ends.rs` gives its words.
- The sluice profile's take runs `sluice submit <branch> --head <base>
  --drive <drive> --no-wait --json` in the repository, its version read
  first, the submission's branch the base and its target the branch;
  read-taken reads sluice's records of the branch, the newest entry
  whose `from.head` is the base, a conflict at the entry's `head`, and
  runs no `sluice inbox`.
- The site's merge-queue guide, commands reference and state reference
  give `flume take`, its outcomes and `take`'s fields.

The proposal's Boom impact stands: version `e3835ce1f771` of
`a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`
is proposed, amending the accepted `b7b7ba451f41`.

The check-tools tests of tasks 3.2 to 3.4 run by hand and no gate runs
them; this stage did not run them again, and relies on their tasks
being ticked once their checks passed.

## Verdict

The whole checks pass and the work holds every task, requirement and
scenario of the change. The change is archived.
