# Verify

The change `an-open-submission-is-read-again-and-never-submitted-anew` on `change/an-open-submission-is-read-again-and-never-submitted-anew` at 47abd93, cut from `bolt/a-submission-is-sent-once` at 9af0b93. The work holds, and the change is ready to archive.

## The whole checks

`sluice exec bolt/a-submission-is-sent-once` passed: 9 tasks, recorded under their keys for 47abd93. These are the checks that the worktree's changes affect since 9af0b93: `nix:typecheck`, `root:format`, `fakes:format`, `fakes:lint`, `core:format`, `core:lint`, `conformance:format`, `conformance:lint` and `flume:lint`.

## OpenSpec

- `openspec instructions apply --change an-open-submission-is-read-again-and-never-submitted-anew --json`: state `all_done`, 6 of 6 tasks done, 0 remaining.
- `openspec validate an-open-submission-is-read-again-and-never-submitted-anew --strict`: "Change 'an-open-submission-is-read-again-and-never-submitted-anew' is valid".

## The scenarios

The tasks name `cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios` as their check. It was run once, through `sluice exec bolt/a-submission-is-sent-once`, and passed: 1 test.

| `settling` requirement and scenario | held by |
|---|---|
| A place refused at submit stays pending: "A refusal the records hold nothing for" | `a_refusal_the_records_hold_nothing_for` (`crates/flume-conformance/src/engine/running_through.rs`). It checks two watch settles that each read `fix/one`'s branch and ask no inbox, the wait on the caller with the merge queue's words, and one submit given. |
| A landing read after a refusal ends the work: "A landing after a lost answer" | `a_landing_read_after_a_lost_answer`, with `Plan::AnswerLost` over a request. It checks that the watch's next settle ends the fix landed, with one submit given. |
| An open entry read after a refusal becomes the place's submission: "An entry under test after a lost answer" | `an_open_entry_read_after_a_lost_answer`, first half. It checks the entry's id and request as the fix's submission, no verdict, no wait, `submits` 1, then landed after the round, with one submit given. |
| The same requirement: "A held entry after a lost answer" | `an_open_entry_read_after_a_lost_answer`, second half. It checks the entry as the fix's submission, no verdict, no send-back, the wait on retry of `code` for `ForgeRefused` with the forge's words, and one submit given. |
| The resident follows the repositories its merge queue can move: "A refused chore followed while it waits" | `followed_while_refused` (`crates/flume-conformance/src/engine/settling.rs`). It checks that nothing is followed while the chore works, the repository is followed while it waits after the refusal, and nothing is followed once it was dropped and tidied. |
| The same requirement's other scenarios: "A chore followed while in flight", "The newest set followed" and "A subscription that ended" | Unchanged by this change. They are held by the existing scenarios, and the suite passes. |

## The work against the design

- **Design 1.** `waits_after_refusal` in `crates/flume-core/src/base.rs` holds where the place is live, its verdict is `Refused`, `waiting` stands, nothing is due and no start is live. A caller's retry of a stage clears `waiting`, so the place is no longer read so.
- **Design 2.** `submission_in_flight` is `submission_open || waits_after_refusal`. Both `pending` and `moved_by_its_merge_queue` in `crates/flume-core/src/pending.rs` use it, so the two never differ.
- **Design 3.** `Engine::submission` in `crates/flume-core/src/submit.rs` reads a landed entry and ends the work, as before. An entry on the base that is waiting, under test or held, read while `waits_after_refusal` holds, goes to `read_after_refusal`. That is one compare-and-set write, made only while the test still holds. It sets `id` and `request` from the entry, clears `verdict` and `waiting`, keeps `submits` and `before`, and answers true. `own_read` passes over the `before` entry. The module comment says that the refused place reads the records at each settle.
- **Design 4.** `Plan::AnswerLost` in `crates/flume-fakes/src/merge_queue.rs` makes the submit as its inner plan makes it and answers `Submitted::Refused` with `ANSWER_LOST`, words that name no tool. Takes, rounds and decisions read the inner plan through `Plan::made`.
- **The site.** `site/src/content/docs/guides/merge-queue.md` names the refused place among those that a watch reads. Under **Withdrawn** or **refused**, it says that flume reads sluice's records at each settle until you act.
- **The claim.** The work holds `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it@a66b0255766e` (accepted). A place that waits on its caller after a refusal reads the base's records at each settle. A landing there ends the work, an open entry there becomes the place's submission, and a lost answer is such a refusal.

## Findings

None.
