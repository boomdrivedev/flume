# Verify: flume-tells-whoever-launched-work-that-its-branch-is-held

The verify stage's report on
`change/flume-tells-whoever-launched-work-that-its-branch-is-held` at
`63883e8ef`, on `bolt/flume-tells-how-each-submission-ended` at
`8d8b4b636`.

The checks pass and the work holds, so the change is ready to archive.

## The checks

`sluice exec bolt/flume-tells-how-each-submission-ended` ran once in the
place, with no command after it. It read the bolt at `8d8b4b6` from the
host's copy, left out `site:release` (which runs only in `forge`), and ran
the checks that the head's changes affect since `8d8b4b6`.

It passed: `passed: 25 tasks`, exit 0, and `recorded 25 results under
their keys for 63883e8`. No test failed.

| Project | Tasks | Outcome |
|---|---|---|
| `conformance` | `format`, `lint`, `test`, `calls`, `coverage` | passed |
| `core` | `format`, `lint`, `test` | passed |
| `fakes` | `format`, `lint`, `test` | passed |
| `flume` | `format`, `lint`, `test`, `calls` | passed |
| `nix` | `typecheck`, `test` | passed |
| `plugin-claude` | `test` | passed |
| `root` | `format`, `fence`, `openspec` | passed |
| `seams` | `format`, `lint`, `test` | passed |
| `site` | `build`, and the `install` it needs | passed |

## OpenSpec

- `openspec instructions apply --change flume-tells-whoever-launched-work-that-its-branch-is-held --json`
  gives `state: all_done`, 17 of 17 tasks done.
- `openspec validate flume-tells-whoever-launched-work-that-its-branch-is-held --strict`
  gives `Change 'flume-tells-whoever-launched-work-that-its-branch-is-held' is valid`.

## The requirements

Each scenario's test was read against the scenario's words, and the code
against the requirement. Every test below passed in the run above; the
engine scenarios run in `the_engine_passes_its_scenarios`.

| Spec | Requirement | Shown by |
|---|---|---|
| settling | told of once for each hold | engine: told once; a second hold; a submit made during the hold; a hold that ended before a settle read it |
| settling | a hold moves nothing of the place | engine: told once, and the work goes on waiting |
| settling | the notice confirmed only once the recipients are told | engine: the merge queue's notice is confirmed only once the recipients are told |
| settling | not confirmed past what flume left unread | engine: a notice is not confirmed past what the inbox passed over, both cases |
| settling | a hold that no inbox gives | engine: a request's entry, with the same calls as a settle with no hold |
| base-places | a submission behind a hold | engine: a base place's submission |
| base-places | a take behind a hold | engine: a base place's take |
| end-delivery | the words | `a_held_branch_is_told_in_plain_words` |
| end-delivery | owed to the place's recipients | engine: told once, with `ops` and `boomdrive` |
| end-delivery | answers no wait on the submission | `a_wait_on_the_submission_passes_a_held_branch` |
| seam-contracts | the record gives the hold | `a_submissions_branch_hold_round_trips` |
| seam-contracts | the inbox gives the notice | `the_fake_merge_queue_holds_a_branch` |
| seam-contracts | the end's type and key | `a_held_branchs_end_reads_back`, `a_key_in_another_form_is_refused` |
| seam-fakes | the fake holds a branch | `the_fake_merge_queue_holds_a_branch` |
| merge-queue-profile | the hold read from the status | `a_held_branchs_entries_give_its_check_and_file` |
| merge-queue-profile | the notice with its check and file | `a_holds_notice_is_given_with_its_check_and_file` |
| merge-queue-profile | a notice whose hold the status does not give | `a_notice_whose_hold_ended_is_left_out` |
| place-status | status shows the hold | engine: status shows the hold while it stands; `a_submissions_line_names_the_hold_it_waits_on` |

The guard on the notice's confirm rests on the answers of `outcome`,
`end_earlier` and `branch_held` in `crates/flume-core/src/submit.rs`. Each
answers true, or an end that stands, only where its write was made.

The three pages of the site that task 3.7 and task 4.3 name say what the
code does.

## What no test shows

The pinned sluice, 0.129.0, sends no notice of a hold, so the notice is
read only from a stand-in sluice host with documents in the form of
0.146.3, as design.md's risks say. `check-tools` and `check-live` were not
run: they are in no gate.
