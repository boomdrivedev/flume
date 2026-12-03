# Verify: a-member-moves-a-places-question-through-flumes-store

Verified on `change/a-member-moves-a-places-question-through-flumes-store`
at `6df8274c`, cut from `main` at `b6ac3d8b`.

## Outcome

**Archived.** The whole checks pass. OpenSpec reads every task done and
the change valid under `--strict`. The work meets every requirement and
scenario of the change's specs.

## The whole checks

`sluice exec main`, run once: **26 tasks passed, none failed**, exit 0.
sluice ran the checks that the worktree's changes affect since
`b6ac3d8` on `main`, and recorded 25 results under their keys for
`6df8274`. It replayed `fakes:format` from moon's cache. It ran
`conformance:coverage` again because no result was recorded for its
key.

The tasks:

- each crate's format, lint and tests: `events`, `seams`, `core`,
  `fakes`, `conformance`, `flume`. `core:test` ran 113 tests,
  `seams:test` 142, `fakes:test` 71, and `flume:test` 445 lib tests
  and 229 command tests, among others.
- `conformance:coverage`: every clause is cited by the suite's 1264
  scenarios.
- `flume:tools`: 152 passed, among them the walkthrough
  `a_fixs_store_agrees_with_status_as_it_lands`.
- `plugin-claude:test`, `nix:test`, `nix:typecheck`, `site:install`,
  `site:build` and `root:format`.
- `root:changes`, which reads:

```
changes: 1 open, each valid under openspec validate --strict and archiving to specs that are
```

## OpenSpec

- `openspec instructions apply --change a-member-moves-a-places-question-through-flumes-store --json`:
  state `all_done`, 51 of 51 tasks complete.
- `openspec validate a-member-moves-a-places-question-through-flumes-store --strict`:
  `Change 'a-member-moves-a-places-question-through-flumes-store' is valid`.
- Each test that a task or a scenario names exists. Each Boom claim that
  the specs cite exists and is accepted:
  `a-members-move-on-a-places-question-is-an-event-in-flumes-store`,
  `a-persons-decision-is-kept-by-the-tool-that-asks`,
  `a-rail-item-is-ordered-by-its-questions-time-ordered-id`,
  `a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`,
  `each-event-of-a-place-holds-its-own-facts` and
  `each-tool-keeps-its-own-store-for-each-drive`.
- The site's `reference/state.md` and `reference/commands.md` say what
  tasks 5.1, 5.3 and 5.4 ask.

## Requirements and scenarios

Each scenario has a test or a conformance scenario that asserts what its
THEN says. The paths of the conformance scenarios are under
`crates/flume-conformance/src/`.

### question-moves

| Requirement | Where it is held |
|---|---|
| A question names the moves it takes now | `engine/question_moves.rs`: a stop-short waited on (368), a decision (379), a lost agent (391), a stage on hold (402), a kind that does not land, delivered (424), answered (443). The core unit `a_held_waits_question_holds_its_hold_and_takes_no_hold` (`crates/flume-core/src/tests/drive.rs:665`). |
| A member's move runs flume's own act | `question_moves.rs`: an answer to a stop-short (568), an answer to a decision (597), a retry of a lost stage (625), a hold (646), a drop (725), a drop that `flume drop` refuses (741). |
| A move is done only while its question takes it | `question_moves.rs`: a move that its question takes no longer (469), a retry claimed after a retry (1045), words that a move does not take (488), a move of no question (507), a place whose work is over (516). Each act claims the move in its own compare-and-set write before it changes anything else (`crates/flume-core/src/acts.rs`). |
| Each move is answered once | `question_moves.rs`: the question's moves before the answer (765), which finds, among the events of the run's commits, the `QuestionMovesChanged` of the question's id with no move before the move's `MoveAnswered`; a move changes its own place (1127), which finds no event of the other place among the run's commits, and the other place's question still taking `retry`, `hold` and `drop`; a move read again (805). The unit `the_hosts_id_for_a_drive_is_the_one_its_accounts_attachment_names` (`crates/flume/src/host/attach.rs:661`). |
| A move of a place another host holds is left to it | `question_moves.rs:528` |
| flume host learns each move through its store's wait | `a_move_the_store_holds_wakes_the_lead` (`crates/flume/src/resident.rs:1502`). The test answers a `read` ask before it commits the move. The lead answers a read only after its run at its start, and a read does no move, so only the wait on the moves can answer the move. It waits with `Watch::until` and asserts the answer came before the wait's minute. |
| A read never acts | `it_brings_the_store_into_line_at_start_and_after_each_settle` (`resident.rs:989`) |
| A move's record decides its answer | `question_moves.rs`: a restart before the answer (831); an act that refuses after its record (950), which answers the move again from a core built afresh, `world.engine()`; an act that refuses before it changes the place (1003), whose claim goes and whose question still takes `answer`, `retry`, `hold` and `drop`; a record goes with its answer (1085); a drop's record outlives its tidy (872). |
| An answer the store refuses is answered again | `a_refused_answer_is_committed_again` (`resident.rs:1653`); `a_move_of_a_place_the_store_lacks_is_said_once` (`resident.rs:1620`), three runs, one line. |
| A member's answer reaches a stop-short through flume host | `a_members_answer_moves_a_stop_short_through_flume_host` (`crates/flume/tests/commands.rs:2096`): one `flume store --json` read after the commit, with no loop and no bound of time. |

### drive-stores

| Requirement | Where it is held |
|---|---|
| Each change is the events of what differs | `engine/drive_store.rs`: one stage's change (680), a question asked (1739), a wait that moved on (1783), a readiness that fails again (1988), nothing differs (702), a restart (720). The core unit `the_lead_makes_nothing_for_a_place_the_store_lacks` (`crates/flume-core/src/tests/drive.rs:250`). |
| A place's questions and their answers are kept | `drive_store.rs`: a stop-short asked and answered (864), a statechart decision (902), a lost agent and its stall (1813). |
| A wait's key and words | `drive_store.rs:2047`, a hold's words |
| A hold on a wait is its question's hold | `drive_store.rs`: a hold that `flume hold` puts on a wait (1840), which holds `QuestionHeld` and `QuestionMovesChanged`, then `QuestionHoldEnded` and `QuestionMovesChanged` at the lapse; a hold on a stage on hold lapses (1929). `question_moves.rs:692`, a hold's words over the bound: 8,001 characters are refused, naming the bound, and 8,000 reach the store whole. |
| A question's id is made once and kept | `a_questions_id_is_kept_as_its_moves_change` (`crates/flume-core/src/tests/drive.rs:957`) |
| A move's answer and a question's later acts are held against the store | `seams/drive.rs`: a move answered twice and an answer of no move (516), a question asked under two ids (606), another place's ids (558), over the fake and over the LiveStore profile. `each_later_act_on_a_question_is_its_own_event` (`crates/flume-events/tests/places.rs:685`). |

### drive-store-schema

| Requirement | Where it is held |
|---|---|
| QuestionAsked holds a question's id, its time and its moves | `question_asked_holds_its_id_its_time_and_its_moves` (`crates/flume-events/tests/examples.rs:287`) |
| Each later act on a question names it by its id | `a_later_event_of_a_question_names_it_by_its_id` (`examples.rs:322`), over the five events |
| Version 1 holds a member's move, its answer, and a question's later acts | `version_one_holds_each_event_with_its_permission` (`crates/flume-events/tests/schema.rs:38`) |
| MoveMade holds a member's move | `move_made_holds_a_members_move` (`examples.rs:383`) |
| MoveAnswered holds flume's answer to a move | `move_answered_holds_the_moves_answer` (`examples.rs:413`) |
| Version 1 holds a place's events | `schema.rs:38`: the ten events, and none of the four that version 1 does not hold |

### drive-store-profile

| Requirement | Where it is held |
|---|---|
| The tables are what the events mean | `the_tables_give_what_the_events_mean` (`crates/flume/tests/profiles/drive_livestore.rs:284`), over the examples of `QuestionHoldEnded` and `QuestionWordsChanged` among the rest |
| The profile's commit holds each event against the store | `drive_livestore.rs`: a repeated launch (436), a repeated end of a run (467), a repeated answer of a move (530). `LiveStoreDrive::commit` reads, for its guard, the place that holds each question's and move's id of the batch in the whole store. |
| The profile gives the moves with no answer, and a wait on them | `a_move_committed_wakes_the_wait_on_the_moves` (`drive_livestore.rs:588`) |

### seam-contracts

| Requirement | Where it is held |
|---|---|
| The drive store's operations | `seams/drive.rs`: a commit read back (227), a move and its answer read back (470). The scenario "A commit refused whole" (267) holds over the fake. The LiveStore harness cannot refuse a commit and skips it, as it does on `main`. `the_fake_drive_store_gives_the_moves_with_no_answer` (`crates/flume-fakes/tests/fakes.rs`). |
| The types of the drive store | `seams/drive.rs`: a place launched twice, in a launch and an end committed twice (328); a place removed, which `places` still gives with its end (227, 328). |

## A note

`a_move_of_a_place_the_store_lacks_is_said_once` counts the lines that
name the place and say that the store holds no such place. It does not
look for the move's id in that line. The line has one form,
`question_moves.rs:308`: "flume's store … gives the move <id> of the
place <place>, and holds no such place". So the line names the move,
and the scenario is met. A later change to that test can assert the
move's id as well.
