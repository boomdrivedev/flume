# Verify

Verified at `6d8eb7641` against `bolt/flume-tells-how-each-submission-ended` (`e9e53f8`). The gate's checks, clippy and OpenSpec pass, and the work meets each requirement. The `check-tools` layer fails, and one of its failures is this change's: a walkthrough that asserts what decision 5 changed. The change is not archived.

## The checks

| Check | Outcome |
|---|---|
| `sluice exec bolt/flume-tells-how-each-submission-ended`, once | passed, 35 tasks. It left out `site:release`, which runs only in forge |
| `sluice exec … -- cargo clippy --workspace --all-targets -- -D warnings` | passed |
| `sluice exec … -- moon run :#check-tools` | failed: `flume:tools`, 179 passed and 8 failed. `plugin-herdr:install` passed |

Each test program of `conformance` and `flume` ran in the gate's run, those that the last verify did not reach among them.

### This change's: `walkthroughs::a_failed_submission_goes_back_to_code_and_lands_on_the_second`

```
crates/flume/tests/profiles/tools/walkthroughs.rs:144
the failure flume acted on, confirmed: {"confirmed":null,…,"handed":[],"key":"1:failed",…,"state":"owed"}
  left: String("owed")
 right: "done"
```

The walkthrough waits for code's second start, then asserts that sluice's delivery of the failure is `done`. Decision 5 has a settle act on the failed record where its inbox gave nothing of it, and that leaves the delivery owed until the next submit collects it, as the design's risks say. Here `handed` is empty, so no inbox had given the failure when code started again.

On main (`2c37d9c72`) a settle acts on such a failure only from the inbox, and confirms it before code starts, so the assertion always holds there. With this change it holds or fails by which read finds the failure first. It failed in the whole layer's run and passed when run with only the seven others below.

The behavior is what `settling`, "A decided record is acted on where the inbox gave nothing of it", asks for. The walkthrough was not changed with it. It can assert that the delivery is `done` once the second submission is made, and keep its assertions that nothing is sent back twice.

### Not this change's

I ran the 8 failed tests alone, here and on `2c37d9c72`, the commit of main that this branch holds. These 6 fail on both, at the same assertions:

- `merge_queue_sluice::a_branch_whose_records_sluice_cannot_read_is_passed_over_and_the_landing_collected`
- `merge_queue_sluice::a_conflict_sluice_answers_at_the_submit_is_its_outcome_never_a_refusal`
- `merge_queue_sluice::a_pull_request_with_no_entry_is_held_and_the_entry_taken_in_from_it_is_read_to_its_landing`
- `merge_queue_sluice::a_settle_beside_the_stand_ins_submit_collects_at_most_the_outcome_its_answer_gives`
- `terminal_herdr::an_agent_that_began_after_its_start_read_never_begun_is_begun_and_a_retry_leaves_it`
- `walkthroughs::s93_a_question_for_easts_ops_is_answered_once_by_its_woken_run`

`merge_queue_sluice::a_failed_entry_is_given_with_sluices_notice_until_it_is_confirmed` failed in the whole layer's run, `the first collect gave []`, and passed alone on both. It reads the profile's inbox with no engine, and this change did not touch that read. I did not run the whole layer on main, so I have not seen it fail there.

## OpenSpec

- `openspec instructions apply --change flume-tells-each-submissions-end-and-ends-each-hold-it-runs --json`: 53 of 53 tasks done.
- `openspec validate flume-tells-each-submissions-end-and-ends-each-hold-it-runs --strict`: valid.

## Requirements

Each engine scenario and each test that the specs and tasks name exists and passed. I read the submission, kept-words and statechart scenarios, and the core's code for them, against the specs, and found no requirement unmet.

| Spec | Result |
|---|---|
| `settling`, `base-places`, `caller-acts`, `stage-runs`, `statechart-kinds` | met, by the engine's scenarios and the command's test |
| `caller-waits`, `end-delivery`, `place-line`, `telemetry`, `the-list` | met, by the core's unit tests and the engine's scenarios |
| `merge-queue-profile`, `place-submitter` | met, by `flume`'s unit tests |
| `seam-contracts` | met, by the seams' unit tests, the fakes' tests, and the seam's scenarios over the fake and over the pinned sluice (`the_sluice_profile_passes_the_merge_queue_scenarios`) |
| `seam-fakes` | met, by the fakes' tests |
