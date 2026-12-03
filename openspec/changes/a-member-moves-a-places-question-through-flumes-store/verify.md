# Verify: a-member-moves-a-places-question-through-flumes-store

Verified on `change/a-member-moves-a-places-question-through-flumes-store`
at `bdabc6da`, cut from `main`.

## Outcome

**Not archived.** The whole checks fail on `root:changes`: the
`drive-stores` spec that the archive would write fails
`openspec validate --strict`. The work meets every requirement and
scenario of the change's specs, and OpenSpec reads every task done and
the change valid. The failure is the delta spec's text, which the code
stage must fix.

## The whole checks

`sluice exec main`, run once: **26 tasks passed, 1 failed** (2m 48s).
sluice recorded 26 results under their keys for `bdabc6d`.

The failed task is `root:changes`. Its output:

```
changes: a-member-moves-a-places-question-through-flumes-store would not archive cleanly: the spec drive-stores it writes fails openspec validate --strict:
  Specification 'drive-stores' has issues
  ⚠ [WARNING] requirements[3]: Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior.
```

`requirements[3]` of the spec that the archive writes is the MODIFIED
requirement **"A place's questions and their answers are kept"** in
`specs/drive-stores/spec.md` of this change. Its text is 502 characters,
over the 500 that strict validation allows. The requirement on `main`
was under the limit. This change adds the keys' three forms, the lost
agent and the stall, which take it over.

sluice also said: `sluice's sandbox refused the run file-write-create
/Users/chuck/Library/Caches/bun/@t@/.430160d38479d42f-0..pile (by bun),
… and 19 more`. The other 26 tasks passed under the same sandbox.

Every other task passed: each crate's format, lint and tests, the
conformance suite and its clause coverage, the plugins, the flake, the
site's build, and `flume:tools` (152 passed, the walkthrough
`a_fixs_store_agrees_with_status_as_it_lands` among them).

## OpenSpec

- `openspec instructions apply --change a-member-moves-a-places-question-through-flumes-store --json`:
  state `all_done`, each of the 24 tasks done.
- `openspec validate a-member-moves-a-places-question-through-flumes-store --strict`:
  `Change 'a-member-moves-a-places-question-through-flumes-store' is valid`.
  This validates the change's deltas as they stand. It does not validate
  the spec that the archive writes from them, which is what `root:changes`
  refuses.

## Requirements and scenarios against the work

Each scenario has a test or a conformance scenario that asserts what the
scenario says.

### question-moves

| Requirement | Where it is held |
|---|---|
| A question names the moves it takes now | `drive::moves_now`. The engine scenarios in `crates/flume-conformance/src/engine/question_moves.rs` cover a stop-short, a decision, a lost agent, a stage on hold, a kind that does not land, delivered, and answered. |
| A member's move runs flume's own act | `question_moves.rs` covers a member's answer to a stop-short and to a decision (the member in `by`, both in the held state and in the store's `QuestionAnswered`), a retry (run 2, no move), a hold (the waiting move held with its words, no stall), a drop (ended `dropped`), and a drop that `flume drop` refuses (`not quiet`, the place stays live). |
| A move is done only while its question takes it | `question_moves.rs` covers a move its question takes no longer, words a move does not take, a move of no question, and a move of a place whose work is over. |
| Each move is answered once | `question_moves.rs`: the question's moves are committed before the answer, and a move read again by a core built afresh is answered once with one run. |
| A move of a place another host holds is left to it | `question_moves.rs`: the move is left, with no answer. |
| flume host learns each move through its store's wait | `resident::tests::a_move_the_store_holds_wakes_the_lead`: woken by the store's wait, not at its minute, answered done, ended `dropped`. |
| A move done is answered done after a restart | `question_moves.rs` covers a restart before the answer, and a drop's record outliving its tidy. |
| An answer the store refuses is answered again | `resident::tests::a_refused_answer_is_committed_again` |
| A member's answer reaches a stop-short through flume host | `crates/flume/tests/commands.rs` `a_members_answer_moves_a_stop_short_through_flume_host` |

### drive-stores

| Requirement | Where it is held |
|---|---|
| Each change is the events of what differs | The engine scenarios in `crates/flume-conformance/src/engine/drive_store.rs` cover a question asked and a wait that moved on. The core tests `a_wait_that_moved_on_is_asked_again_with_no_move` and `the_lead_makes_nothing_for_a_place_the_store_lacks` hold the rest, and the existing scenarios still pass. |
| A place's questions and their answers are kept | `drive_store.rs`: a lost agent and its stall. The core test `a_lost_waits_question_is_keyed_by_its_wait`. **Its text is over strict validation's limit. See the outcome above.** |
| A question's words say what it waits on | `drive_store.rs`: a hold's words. The core test `a_holds_question_says_its_words`. |
| A question's id is made once and kept | The core tests `a_questions_id_is_kept_as_its_moves_change` and `a_questions_id_is_a_uuid_version_7_of_its_time` |
| A move's answer and a question's id are held against the store | The seam scenarios in `crates/flume-conformance/src/seams/drive.rs` cover a move answered twice with an answer of no move, and a question under two ids. The fold's guard tests in `crates/flume-events/tests/places.rs` hold it too. |

### drive-store-schema

| Requirement | Where it is held |
|---|---|
| QuestionAsked holds a question's id, its time and its moves | `crates/flume-events/tests/examples.rs` `question_asked_holds_its_id_its_time_and_its_moves` |
| Version 1 holds a member's move and its answer | `crates/flume-events/tests/schema.rs` `version_one_holds_each_event_with_its_permission` |
| MoveMade holds a member's move | `examples.rs` `move_made_holds_a_members_move` |
| MoveAnswered holds flume's answer to a move | `examples.rs` `move_answered_holds_the_moves_answer` |

### drive-store-profile

| Requirement | Where it is held |
|---|---|
| The tables are what the events mean | `crates/flume/tests/profiles/drive_livestore.rs` `the_tables_give_what_the_events_mean`, over the new events |
| The profile's commit holds each event against the store | `drive_livestore.rs` `a_repeated_answer_of_a_move_commits_nothing`: one `MoveAnswered` in the event log, answered done. `a_repeated_launch_commits_nothing` and `a_repeated_end_of_a_run_commits_nothing` still pass. |
| The profile gives the moves with no answer, and a wait on them | `drive_livestore.rs` `a_move_committed_wakes_the_wait_on_the_moves` |

### seam-contracts

| Requirement | Where it is held |
|---|---|
| The drive store's operations | `seams/drive.rs`: a move and its answer read back through `places` and `unanswered`. `crates/flume-fakes/tests/fakes.rs` `the_fake_drive_store_gives_the_moves_with_no_answer`. |
| The types of the drive store | The `seams/drive.rs` scenarios compare whole `PlaceFacts`, with each question's id, time and moves, and each move with its answer. |

## What goes back to the code stage

Bring the text of the requirement "A place's questions and their answers
are kept" in
`openspec/changes/a-member-moves-a-places-question-through-flumes-store/specs/drive-stores/spec.md`
under 500 characters. To do that, move its examples into its scenarios,
or split it into requirements that each state one behavior. Then
`sluice exec main` passes `root:changes`, and the change can be
archived.
