# Verify

Verified at `b80692bc7` against `bolt/flume-tells-how-each-submission-ended` (`e9e53f8`). The gate's checks and OpenSpec pass, and I found no requirement unmet. Six tests of the `check-tools` layer fail here and on main alike, so none of them holds this change.

## The checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/flume-tells-how-each-submission-ended`, once | passed, 35 tasks, 24 of them replayed. It left out `site:release`, which runs only in forge |
| nine tests of `flume:tools` by name, here and on main | here 3 passed and 6 failed; on main 2 passed and 7 failed |

I did not run the whole `check-tools` layer. The last verify ran it at `6d8eb7641`, where 179 passed and 8 failed. The commits since change only the walkthrough's test, its helper, `tasks.md` and this report. The nine named tests are those 8 and `the_sluice_profile_passes_the_merge_queue_scenarios`, which tasks 2.4 names.

### The walkthrough that the last verify found

`walkthroughs::a_failed_submission_goes_back_to_code_and_lands_on_the_second` passed here, once. It now asserts that the failure is confirmed once sluice holds the second submission, and confirmed once in all. By its text it holds whichever read finds the failure first. I did not see which read found it in this run.

### Failing on main too

I ran the nine tests in a checkout of main's head, `464b022a6`, by the same command with main as its base: `sluice exec main -- env -u RUST_TEST_THREADS CARGO_TARGET_DIR=target/tools cargo test -p flume --features tools --test tools -- <the nine names>`. These six failed there and here, with the same failure in each:

| Test | The failure, on both |
|---|---|
| `merge_queue_sluice::a_branch_whose_records_sluice_cannot_read_is_passed_over_and_the_landing_collected` | the branches passed over were `[]`, where `["bolt/x"]` was due |
| `merge_queue_sluice::a_conflict_sluice_answers_at_the_submit_is_its_outcome_never_a_refusal` | a conflict at the submit was answered `Submitted` |
| `merge_queue_sluice::a_pull_request_with_no_entry_is_held_and_the_entry_taken_in_from_it_is_read_to_its_landing` | the submit was answered `Submitted`, where `Requested` 7 was due |
| `merge_queue_sluice::a_settle_beside_the_stand_ins_submit_collects_at_most_the_outcome_its_answer_gives` | the submit was answered `Submitted` |
| `terminal_herdr::an_agent_that_began_after_its_start_read_never_begun_is_begun_and_a_retry_leaves_it` | herdr answered `pane w2:p1 not found` |
| `walkthroughs::s93_a_question_for_easts_ops_is_answered_once_by_its_woken_run` | it `never came to the run of east/ops answered and tidied` |

### Failing at times

- `merge_queue_sluice::the_sluice_profile_passes_the_merge_queue_scenarios` passed here and failed on main: 1 of its 16 scenarios, "a failed submission's outcome names the merge queue's words", `outcomes the inbox gave: 0 where 1 was due`.
- `merge_queue_sluice::a_failed_entry_is_given_with_sluices_notice_until_it_is_confirmed` failed in the last verify's run of the whole layer, `the first collect gave []`, and passed here and on main now. I have not seen this test fail on main. The scenario above failed on main in the same way, with an inbox that gave no failure yet.

## OpenSpec

- `openspec instructions apply --change flume-tells-each-submissions-end-and-ends-each-hold-it-runs --json`: 54 of 54 tasks done.
- `openspec validate flume-tells-each-submissions-end-and-ends-each-hold-it-runs --strict`: valid.

## Requirements

Each scenario and test that the specs name exists. Those of the engine, the core, the seams, the fakes and `flume` passed in the gate's run. I read the scenarios of submissions, kept words and statechart runs, and the core's code for them, against the specs.

| Spec | Result |
|---|---|
| `settling`, `base-places`, `caller-acts`, `stage-runs`, `statechart-kinds` | met, by the engine's scenarios and the command's test |
| `caller-waits`, `end-delivery`, `place-line`, `telemetry`, `the-list` | met, by the core's unit tests and the engine's scenarios |
| `merge-queue-profile`, `place-submitter` | met, by `flume`'s unit tests |
| `seam-contracts` | met, by the seams' unit tests, the fakes' tests, and the seam's scenarios over the fake and over the pinned sluice |
| `seam-fakes` | met, by the fakes' tests |
