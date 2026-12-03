# Verify: a-member-moves-a-places-question-through-flumes-store

Verified on `change/a-member-moves-a-places-question-through-flumes-store`
at `d023604b`, cut from `main` at `b6ac3d8b`.

## Outcome

**Archived.** The whole checks pass, OpenSpec reads every task done and
the change valid under `--strict`, and the work meets every requirement
and scenario of the change's specs.

## The whole checks

`sluice exec main`, run once: **26 tasks passed, none failed**, exit 0.
sluice ran the checks that the worktree's own changes affect since
`b6ac3d8` on `main`. moon replayed 24 of them from its cache, since the
code they hash is unchanged since its last run, and ran `root:changes`,
`root:format` and `site:install` afresh. sluice recorded 2 results under
their keys for `d023604`.

The tasks: each crate's format, lint and tests (`events`, `seams`,
`core`, `fakes`, `conformance`, `flume`); `conformance:coverage`, every
clause cited by the suite's 1254 scenarios; `flume:tools`, 152 passed,
the walkthrough `a_fixs_store_agrees_with_status_as_it_lands` among them;
`plugin-claude:test`; `nix:test` and `nix:typecheck`; `site:build`;
`root:format`; and `root:changes`, which reads:

```
changes: 1 open, each valid under openspec validate --strict and archiving to specs that are
```

## OpenSpec

- `openspec instructions apply --change a-member-moves-a-places-question-through-flumes-store --json`:
  state `all_done`, progress 25 of 25 tasks done.
- `openspec validate a-member-moves-a-places-question-through-flumes-store --strict`:
  `Change 'a-member-moves-a-places-question-through-flumes-store' is valid`.
- The MODIFIED requirement "A place's questions and their answers are
  kept" of the `drive-stores` delta is under strict validation's 500
  characters, so the spec the archive writes passes `--strict`, as
  `root:changes` reads it.

## Requirements and scenarios against the work

Each scenario has a test or a conformance scenario that asserts what its
THEN says.

### question-moves

| Requirement | Where it is held |
|---|---|
| A question names the moves it takes now | The engine scenarios of `crates/flume-conformance/src/engine/question_moves.rs`, listed in `engine::scenarios`: a stop-short waited on (`answer`, `retry`, `hold`, `drop`), a decision (`answer`, `hold`, `drop`), a lost agent (`retry`, `hold`, `drop`), a stage held at the launch (`retry`, `drop`), the delivered last stage of a kind that does not land (`hold`, `drop`), and a stop-short answered by `flume retry` with words (no move). The core tests in `crates/flume-core/src/tests/drive.rs` hold the same function. |
| A member's move runs flume's own act | `question_moves.rs`: a member's answer to a stop-short and to a decision, each held with the member as who gave it and named in the store's `QuestionAnswered` `by`; a retry that starts run 2 and leaves the question no move; a hold on the waiting move with its words and no stall after it; a drop that ends the place `dropped` in the store; and a drop that `flume drop` refuses, answered not done with `not quiet` and the place still live. Each is answered done or not done as the scenario says. |
| A move is done only while its question takes it | `question_moves.rs`: a retry after `flume retry` started the stage again (no agent opened, answered naming `retry` and `no move now`); a retry with words and a hold with none (each answered not done naming the move and what it takes, nothing opened or held); a move of no question (answered naming the question's id); and a move of a place ended `dropped` (answered naming that its work is over). |
| Each move is answered once | `question_moves.rs`: the fake store's log holds the `QuestionAsked` with no move before the `MoveAnswered`; a core built afresh reads the moves again, does nothing, and the store holds one `MoveAnswered` with the code stage at run 2. |
| A move of a place another host holds is left to it | `question_moves.rs`: the move is left, and no answer of it is committed. |
| flume host learns each move through its store's wait | `crates/flume/src/resident.rs` `a_move_the_store_holds_wakes_the_lead`, in weir-resident's kit: a `MoveMade` `drop` committed to the open store with no settle asked is answered done well within the wait's minute, and the place is ended `dropped`. |
| A move done is answered done after a restart | `question_moves.rs`: a retry whose answer the store refuses is recorded in the held state, and a core built afresh answers it done with no second run and lets go of the record; a drop whose answer the store refuses removes the worktree, keeps the document past the tidy, and once answered done the settle removes the document. |
| An answer the store refuses is answered again | `resident.rs` `a_refused_answer_is_committed_again` |
| A member's answer reaches a stop-short through flume host | `crates/flume/tests/commands.rs` `a_members_answer_moves_a_stop_short_through_flume_host` |

### drive-stores

| Requirement | Where it is held |
|---|---|
| Each change is the events of what differs | `crates/flume-conformance/src/engine/drive_store.rs`: a stop-short asked once taking the four moves and nothing else; a lost stage retried by `flume retry` asked again under its id with no move. The core tests `a_wait_that_moved_on_is_asked_again_with_no_move` and `the_lead_makes_nothing_for_a_place_the_store_lacks`. The scenarios that stand still pass. |
| A place's questions and their answers are kept | `drive_store.rs`: a stop-short asked then answered with who gave it; a statechart decision by its id then with its answer; a lost code stage as one question keyed by its wait with the words `lost`, its stall asking none. The core test `a_lost_waits_question_is_keyed_by_its_wait`. |
| A question's words say what it waits on | `drive_store.rs`: a code stage held at the launch, its question's words `held: waiting on the schema card`. The core test `a_holds_question_says_its_words`. |
| A question's id is made once and kept | The core tests `a_questions_id_is_kept_as_its_moves_change` and `a_questions_id_is_a_uuid_version_7_of_its_time` |
| A move's answer and a question's id are held against the store | The seam scenarios of `crates/flume-conformance/src/seams/drive.rs`: a move answered twice is answered once and an answer of no move is refused naming the move; a question under another id, or under another question's id, is refused naming the question. The fold's guard tests `a_repeated_answer_of_a_move_is_dropped`, `an_answer_of_no_move_is_refused` and `a_question_under_two_ids_is_refused` in `crates/flume-events/tests/places.rs`. |

### drive-store-schema

| Requirement | Where it is held |
|---|---|
| QuestionAsked holds a question's id, its time and its moves | `crates/flume-events/tests/examples.rs` `question_asked_holds_its_id_its_time_and_its_moves`: the nine fields required, each example passing, a UUID version 4 and a move `restart` refused, no move taken. |
| Version 1 holds a member's move and its answer | `crates/flume-events/tests/schema.rs` `version_one_holds_each_event_with_its_permission` |
| MoveMade holds a member's move | `examples.rs` `move_made_holds_a_members_move` |
| MoveAnswered holds flume's answer to a move | `examples.rs` `move_answered_holds_the_moves_answer` |

### drive-store-profile

| Requirement | Where it is held |
|---|---|
| The tables are what the events mean | `crates/flume/tests/profiles/drive_livestore.rs` `the_tables_give_what_the_events_mean`, over the new events' examples |
| The profile's commit holds each event against the store | `drive_livestore.rs` `a_repeated_answer_of_a_move_commits_nothing`, beside `a_repeated_launch_commits_nothing` and `a_repeated_end_of_a_run_commits_nothing` |
| The profile gives the moves with no answer, and a wait on them | `drive_livestore.rs` `a_move_committed_wakes_the_wait_on_the_moves` |

### seam-contracts

| Requirement | Where it is held |
|---|---|
| The drive store's operations | `seams/drive.rs`: a move and its answer read back through `places` and the moves with no answer, beside the scenarios that stand. `crates/flume-fakes/tests/fakes.rs` `the_fake_drive_store_gives_the_moves_with_no_answer`. |
| The types of the drive store | The `seams/drive.rs` scenarios compare whole `PlaceFacts`, each question with its id, time and moves, and each move with its answer. |
