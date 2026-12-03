# Proposal

## Why

On 2026-12-03 the person chose to re-aim the cloud: its page shows each flume place of a drive and drives it, before planning's offers and leases. The page drives a place by a move on its question, an event in flume's store, and flume host does the move. Today a question has no id that sorts, no time and no moves. Only a stop-short and a decision are questions, so a lost agent and a stall give a member nothing to move. No event lets a member move, and flume host acts on no event that it pulls. The cloud's change `the-page-shows-and-drives-each-flume-place` waits for this change on flume's main.

## What Changes

- **BREAKING**: `QuestionAsked` gains `id`, a UUID version 7 that flume makes when it first asks the question and keeps for it; `asked_at`, when flume first read it; and `moves`, the moves of the closed set `answer`, `retry`, `hold` and `drop` that the question takes now, none once it takes no move. Version 1 changes in place, since no reader has marked it spoken.
- Each move that a place waits on its caller for is one question, a stall and a lost agent among them. A stop-short that needs an answer keeps its end's key, and a decision its id. Every other wait is keyed by its reason, its stage or the submission, and when flume first read it. A stall is its wait's question, and asks none of its own.
- flume host's lead commits each question's moves as they change, and asks again with no move each question whose wait moved on.
- A new event, `MoveMade`, holds a member's move: `id`, `place`, `lease`, `question`, `move`, `words`, `by` and `made_at`. It needs `boomdrive.rail.answer`. `words` is 1 to 8,000 characters for `answer` and `hold`, and null for `retry` and `drop`.
- A new event, `MoveAnswered`, holds flume's answer to a move: `id`, `place`, `lease`, `done`, `words`, `host` and `at`. It needs `boomdrive.host.report`.
- flume host learns each `MoveMade` that its store holds with no answer, through LiveStore's reactive query of them and weir-resident's wait. It does each move once, by its id, through the act that its own command runs: `answer` as `flume retry --answers` or `flume answer`, `retry` as `flume retry`, `hold` as `flume hold --waiting`, and `drop` as `flume drop`. It does a move only while its question takes it, and answers a move that its question no longer takes not done, with the reason. Each act records the move's id in the place's held state, in the write that records what it did, so a move done is answered done after a restart too. It commits `MoveAnswered` once.
- A member's answer reaches `QuestionAnswered` with the member in `by`.
- The store's guard takes a move's answer once, refuses an answer of a move that the store does not hold, and holds each question to one id.
- The drive store seam gives each move with no answer.

## Capabilities

### New Capabilities

- `question-moves`: the moves that each question of a place takes, and flume host doing each member's move once through flume's own acts and answering it once.

### Modified Capabilities

- `drive-store-schema`: `QuestionAsked` holds its id, its time and its moves; version 1 holds `MoveMade` and `MoveAnswered`.
- `drive-stores`: each wait of a place on its caller is a question; a question's id is made once and kept; the lead commits moves and closes a question whose wait moved on; the guard holds a move's answer and a question's id.
- `drive-store-profile`: the tables hold each question's id, time and moves, and each move with its answer; the profile gives the moves with no answer and a wait on them; its commit holds a move's answer against the store.
- `seam-contracts`: the drive store gives each move with no answer, and its types hold a question's id, time and moves and each move with its answer.

## Impact

- `crates/flume-events/schema/v1/`: `QuestionAsked` changed; `MoveMade` and `MoveAnswered` added; `shared.schema.json` gains `question_id`, `move_id` and `move`. The generated Rust, `event.rs`, `schema.rs`, `places.rs` and the crate's tests with them.
- `crates/flume-core/`: `drive.rs` (each wait's question, its id and its moves), a new module for the moves, the acts that a move runs (`acts.rs` and the answers' paths, each recording the move's id), `tidy.rs` (a document that records a move done is kept), `line.rs` (the word for a wait, shared), and its tests.
- `crates/flume-seams/src/held.rs`: a place's document holds `done_moves`, the ids of the moves that its acts did and whose answers the store does not yet hold.
- `crates/flume-seams/src/drive.rs`, `crates/flume-fakes/src/drive.rs`, and `crates/flume-conformance/` (the drive store's seam and engine scenarios, the moves' engine scenarios, `facts_of_status` and `agreeing`).
- `crates/flume/`: `profiles/drive/livestore.rs` (tables, materializers, the moves with no answer and their wait), `resident.rs` (the lead does the moves), and the tests.
- The site's `reference/state.md`.
- Each host's `flume_local` holds `QuestionAsked` events of the old form, which version 1 no longer reads, so the store is made again once, by hand.
