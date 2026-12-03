# Verify: a-member-moves-a-places-question-through-flumes-store

Verified on `change/a-member-moves-a-places-question-through-flumes-store`
at `b5a02f95`, cut from `main` at `b6ac3d8b`.

## Outcome

**Not archived.** The whole checks pass, and OpenSpec reads every task
done and the change valid under `--strict`. But the work does not meet
every requirement and scenario of the change's specs. Four tests do not
hold the scenario that they name as it is written. The LiveStore
profile does not refuse a question whose id is another place's question.
A hold's words longer than 8,000 characters keep the hold's place out of
flume's store. The findings below go back to the code stage.

## The whole checks

`sluice exec main`, run once: **26 tasks passed, none failed**, exit 0.
sluice ran the checks that the worktree's changes affect since
`b6ac3d8` on `main`, and recorded 25 results under their keys for
`b5a02f9`. It replayed `fakes:format` from moon's cache. It ran
`conformance:coverage` again because no result was recorded for its
key.

The tasks:

- each crate's format, lint and tests: `events`, `seams`, `core`,
  `fakes`, `conformance`, `flume`. `core:test` ran 112 tests, `seams:test`
  142, and `flume:test` 444 lib tests and 229 command tests, among
  others.
- `conformance:coverage`: every clause is cited by the suite's 1259
  scenarios.
- `flume:tools`: 152 passed, among them the walkthrough
  `a_fixs_store_agrees_with_status_as_it_lands`.
- `plugin-claude:test`, `nix:test`, `nix:typecheck`, `site:build` and
  `root:format`.
- `root:changes`, which reads:

```
changes: 1 open, each valid under openspec validate --strict and archiving to specs that are
```

## OpenSpec

- `openspec instructions apply --change a-member-moves-a-places-question-through-flumes-store --json`:
  state `all_done`. Each of the 40 tasks is done.
- `openspec validate a-member-moves-a-places-question-through-flumes-store --strict`:
  `Change 'a-member-moves-a-places-question-through-flumes-store' is valid`.
- Each test that a task or a scenario names exists. Each Boom claim that
  the specs cite exists.
- The site's `reference/state.md` and `reference/commands.md` say what
  tasks 5.1 and 5.3 ask.

## Where the work falls short

### 1. "A move changes its own place": one assertion checks nothing

`a_move_changes_its_own_place`
(`crates/flume-conformance/src/engine/question_moves.rs:1019`) filters
the fake's commit log for lines that contain the other place's store id.
The fake's log line is `commit <event names>`
(`crates/flume-fakes/src/drive.rs:141`) and holds no place id. So the
filter never matches, and "flume host commits nothing of the other
place" is not asserted. Only the second assertion stands: the other
place's question still takes `retry`, `hold` and `drop`. Read the
committed events from `world.drive.commits()` and check that none names
the other place.

### 2. "The question's moves before the answer": the order is checked by event names alone

`the_questions_moves_before_the_answer` (`question_moves.rs:722`) finds
the first commit line that contains `v1.QuestionMovesChanged` and checks
that it comes before `v1.MoveAnswered`. The THEN asks for the
`QuestionMovesChanged` **of the question**, **with no move**, before the
move's `MoveAnswered`. Neither the question's id nor the empty moves is
asserted. Check both, in order, on the events of
`world.drive.commits()`.

### 3. "An act that refuses after its record": the second read is not from a core built afresh

The scenario's WHEN says that "a core built afresh reads the moves again
once the store takes it". `an_act_that_refuses_after_its_record`
(`question_moves.rs:890`) comments "A core built afresh answers it done",
but it calls `answer_moves(&world)` at `question_moves.rs:920`. That
function uses the world's own engine, `world.engine`
(`question_moves.rs:257`). The test of "A restart before the answer" uses
`world.engine().answer_moves(None)` (`question_moves.rs:792`). This one
must use it too.

### 4. "A move the store brings": the test can pass without the wake

`a_move_the_store_holds_wakes_the_lead` (`crates/flume/src/resident.rs:1484`)
spawns `lead` at `resident.rs:1523` and commits the member's `MoveMade`
at `resident.rs:1533`. It does not wait for the lead's run at its start
to end first. The two writes are on blocking threads, so that start run
can read the move and answer it. When it does, the test passes, but no
wake of the wait on the moves answered the move. The requirement "flume
host learns each move through its store's wait" says that a move the
store brings SHALL wake the wait. Let the lead's start run end before
the move is committed. Then only the wait can answer the move before its
minute.

### 5. The LiveStore profile takes a question whose id is another place's question

The `drive-stores` delta, "A move's answer and a question's later acts
are held against the store", says: a `QuestionAsked` "whose id is another
question's, SHALL be refused". The design's guard says the same at
`design.md:70`: one "whose id the store holds of another question, is
refused".

The guard can see such an id only in the places that the profile's
commit reads for it. `LiveStoreDrive::commit`
(`crates/flume/src/profiles/drive/livestore.rs:163-177`) reads only the
places that the batch names, as `design.md:130` says. `Places::admit`
looks for the id among those places only
(`crates/flume-events/src/places.rs:603`). The fake gives it every place
(`crates/flume-fakes/src/drive.rs:155`).

So the profile takes a `QuestionAsked` whose id is another place's
question. The unique index `questions_by_id`
(`livestore.rs:252`) and the materializer's "nothing on a conflict" then
drop the row, but the event log keeps the event. The tables then no
longer give what the fold of the same events gives (`drive-store-profile`,
"The tables are what the events mean").

The lead cannot make such an id, because the id digests the place's id.
Another writer to the drive can. The seam's scenario "A question asked
under two ids" asks only within one place, so the fake and the profile
both pass it. The fix:

- Make the profile's guard find a question by its id in the whole store.
- Give the drive store's seam scenarios the case of another place's id.

### 6. A hold's words over 8,000 characters keep its place out of flume's store

`QuestionHeld`'s `words` are 1 to 8,000 characters
(`drive-store-schema`). `flume hold --waiting` takes words of any length
(`crates/flume-core/src/acts.rs:1575`). `hold_facts`
(`crates/flume-core/src/drive.rs:330-336`) carries them to the store
without cutting them. The lead cuts only a wait's own words, at
`WORDS` (`drive.rs:240`).

Such a hold makes a `QuestionHeld` that the schema refuses. That refuses
the whole commit of the place at each run of the lead
(`drive.rs:692`) and each `keep_place` of a move
(`crates/flume-core/src/question_moves.rs:221`). So:

- The place's hold never reaches the store, which `drive-stores` "A hold
  on a wait is its question's hold" requires.
- No member's move on that place is ever answered.

Bound a hold's words to the schema's 8,000 characters, either where
`flume hold` takes them or where the lead carries them, as it cuts a
wait's words. Hold that bound in a test.

## Requirements and scenarios that the work meets

Every scenario that is not named above has a test or a conformance
scenario that asserts what its THEN says.

### question-moves

| Requirement | Where it is held |
|---|---|
| A question names the moves it takes now | `question_moves.rs`: a stop-short waited on (358), a decision (369), a lost agent (381), a stage on hold (392), a kind that does not land, delivered (414), answered (433). The core unit `a_held_waits_question_holds_its_hold_and_takes_no_hold` (`crates/flume-core/src/tests/drive.rs:665`). |
| A member's move runs flume's own act | `question_moves.rs`: an answer to a stop-short (558), an answer to a decision (587), a retry of a lost stage (615), a hold (636), a drop (682), a drop that `flume drop` refuses (698). |
| A move is done only while its question takes it | `question_moves.rs`: a move that its question takes no longer (459), a retry claimed after a retry (938), words that a move does not take (478), a move of no question (497), a place whose work is over (506). Each act claims the move in its own compare-and-set write: `acts.rs:251`, `:509`, `:779`, `:881`. |
| Each move is answered once | `question_moves.rs`: a move read again (745). The unit `the_hosts_id_for_a_drive_is_the_one_its_accounts_attachment_names` (`crates/flume/src/host/attach.rs:661`). Findings 1 and 2 cover the other two scenarios. |
| A move of a place another host holds is left to it | `question_moves.rs:518` |
| flume host learns each move through its store's wait | Finding 4 covers this requirement. |
| A read never acts | `resident.rs:971`, `it_brings_the_store_into_line_at_start_and_after_each_settle` |
| A move's record decides its answer | `question_moves.rs`: a restart before the answer (771), a record goes with its answer (978), a drop's record outlives its tidy (812). Finding 3 covers the fourth scenario. |
| An answer the store refuses is answered again | `resident.rs:1561`, `a_refused_answer_is_committed_again` |
| A member's answer reaches a stop-short through flume host | `crates/flume/tests/commands.rs:2096`, `a_members_answer_moves_a_stop_short_through_flume_host`: one `flume store --json` read after the commit, with no loop and no bound of time. |

### drive-stores

| Requirement | Where it is held |
|---|---|
| Each change is the events of what differs | `crates/flume-conformance/src/engine/drive_store.rs`: one stage's change (642), a question asked (1701), a wait that moved on (1745), nothing differs (664), a restart (682). The core unit `the_lead_makes_nothing_for_a_place_the_store_lacks`. |
| A place's questions and their answers are kept | `drive_store.rs`: a stop-short asked and answered (826), a statechart decision (864), a lost agent and its stall (1775). |
| A wait's key and words | `drive_store.rs:1866`, a hold's words |
| A hold on a wait is its question's hold | `drive_store.rs:1802`. Finding 6 covers a hold whose words the schema refuses. |
| A question's id is made once and kept | `crates/flume-core/src/tests/drive.rs:879`, `a_questions_id_is_kept_as_its_moves_change` |
| A move's answer and a question's later acts are held against the store | `crates/flume-conformance/src/seams/drive.rs`: a move answered twice and an answer of no move (510), a question asked under two ids (552). `crates/flume-events/tests/places.rs:672`, `each_later_act_on_a_question_is_its_own_event`. Finding 5 covers another place's id. |

### drive-store-schema

| Requirement | Where it is held |
|---|---|
| QuestionAsked holds a question's id, its time and its moves | `crates/flume-events/tests/examples.rs:279` |
| Each later act on a question names it by its id | `examples.rs:314` |
| Version 1 holds a member's move, its answer, and a question's later acts | `crates/flume-events/tests/schema.rs:38` |
| MoveMade holds a member's move | `examples.rs:354` |
| MoveAnswered holds flume's answer to a move | `examples.rs:384` |
| Version 1 holds a place's events | `schema.rs:114`, and `schema.rs:132-142` for the four events that version 1 does not hold |

### drive-store-profile

| Requirement | Where it is held |
|---|---|
| The tables are what the events mean | `crates/flume/tests/profiles/drive_livestore.rs:284`. Finding 5 covers a question whose id is another place's. |
| The profile's commit holds each event against the store | `drive_livestore.rs`: a repeated launch (434), a repeated end of a run (465), a repeated answer of a move (528) |
| The profile gives the moves with no answer, and a wait on them | `drive_livestore.rs:586`, `a_move_committed_wakes_the_wait_on_the_moves` |

### seam-contracts

| Requirement | Where it is held |
|---|---|
| The drive store's operations | `seams/drive.rs`: a commit read back (221), a move and its answer read back (464). The scenario "A commit refused whole" (261) holds over the fake. The LiveStore harness cannot refuse a commit and skips it, as it does on `main`. `crates/flume-fakes/tests/fakes.rs`, `the_fake_drive_store_gives_the_moves_with_no_answer`. |
| The types of the drive store | `seams/drive.rs`: a place launched twice (322), a place removed (221, 322) |
