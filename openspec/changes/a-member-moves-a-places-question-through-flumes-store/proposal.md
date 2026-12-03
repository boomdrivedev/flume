# Proposal

## Why

On 2026-12-03 the person chose to re-aim the cloud: its page shows each flume place of a drive and drives it, before planning's offers and leases. The page drives a place by a move on its question, an event in flume's store, and flume host does the move. Today a question has no id that sorts, no time and no moves. Only a stop-short and a decision are questions, so a lost agent and a stall give a member nothing to move. No event lets a member move, and flume host acts on no event that it pulls. The person's standing ruling holds each event to its own facts, so a question is asked once and each later act on it is an event of its own. The cloud's change `the-page-shows-and-drives-each-flume-place` waits for this change on flume's main.

## What Changes

- **BREAKING**: `QuestionAsked` gains `id`, a UUID version 7 that flume makes when it first asks the question and keeps for it; `asked_at`, when flume first read it; and `moves`, the moves of the closed set `answer`, `retry`, `hold` and `drop` that the question takes when asked. flume commits it once for each question. Version 1 changes in place, since no reader has marked it spoken.
- **BREAKING**: each later act on a question is an event of its own, which names the question by its id and repeats none of its words. `QuestionAnswered` names its question by its id. `QuestionHeld`, new, holds a hold on the wait: its words and who held it. `QuestionHoldEnded`, new, holds when that hold stood no more: its lapse, or its end by an act. `QuestionWordsChanged`, new, holds a wait's new words while it is the same move. `QuestionMovesChanged`, new, holds the moves the question takes from then on, none once it takes no move.
- Each move that a place waits on its caller for is one question, a stall and a lost agent among them. A stop-short that needs an answer keeps its end's key, and a decision its id. Every other wait is keyed by its reason, its stage or the submission, and when flume first read it. A stall is its wait's question, and asks none of its own. A hold on the wait is its question's hold, and the question takes no `hold` while it stands.
- A new event, `MoveMade`, holds a member's move: `id`, `place`, `lease`, `question`, `move`, `words`, `by` and `made_at`. It needs `boomdrive.rail.answer`. `words` is 1 to 8,000 characters for `answer` and `hold`, and null for `retry` and `drop`.
- A new event, `MoveAnswered`, holds flume's answer to a move: `id`, `place`, `lease`, `done`, `words`, what flume says of the move, `host`, the host's own id for the store's drive, and `at`. It needs `boomdrive.host.report`.
- flume host learns each `MoveMade` that its store holds with no answer, through LiveStore's reactive query of them and weir-resident's wait. It does each move once, by its id, through the act that its own command runs: `answer` as `flume retry --answers` or `flume answer`, `retry` as `flume retry`, `hold` as `flume hold --waiting`, and `drop` as `flume drop`. The act claims the move in its own compare-and-set write, before it changes anything else, and only while the question takes the move, and takes it in its first write that changes the place. That record decides the answer: a move taken is done, with the act's words where it refused after it took the move, after a restart too; a claim never taken is let go, and its move is not done, with the act's words; a move not claimed is not done, with the reason. flume host brings the move's place alone into line, and commits `MoveAnswered` once. A record goes once the store holds its answer.
- A read of flume's store never acts: a `read` ask's run of flume host's lead brings the store into line and does no member's move.
- A member's answer reaches `QuestionAnswered` with the member in `by`.
- The store's guard takes a question once by its key and under one id, a move's answer once, and refuses a later act on a question it does not hold or an answer of a move it does not hold.
- The drive store seam gives each move with no answer.

## Capabilities

### New Capabilities

- `question-moves`: the moves that each question of a place takes, and flume host doing each member's move once through flume's own acts and answering it once.

### Modified Capabilities

- `drive-store-schema`: `QuestionAsked` holds its id, its time and the moves it takes when asked; `QuestionAnswered`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged` and `QuestionMovesChanged` name their question by its id; version 1 holds `MoveMade` and `MoveAnswered`.
- `drive-stores`: each wait of a place on its caller is a question, and a hold on it is its question's; a question's id is made once and kept; the lead asks a question once and commits each later act as its own event; the guard holds a move's answer and a question's later acts.
- `drive-store-profile`: the tables hold each question's id, time, words now, moves and hold with its end, and each move with its answer; the profile gives the moves with no answer and a wait on them; its commit holds a move's answer and a question's later acts against the store.
- `seam-contracts`: the drive store gives each move with no answer, and its types hold a question's id, time, moves and hold and each move with its answer.

## Impact

- `crates/flume-events/schema/v1/`: `QuestionAsked` and `QuestionAnswered` changed; `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged`, `QuestionMovesChanged`, `MoveMade` and `MoveAnswered` added; `shared.schema.json` gains `question_id`, `move_id` and `move`. The generated Rust, `event.rs`, `schema.rs`, `places.rs` and the crate's tests with them.
- `crates/flume-core/`: `drive.rs` (each wait's question with what it is, its id, its moves and its hold, and the events between the store and the held state), a new module for the moves, the acts that a move runs (`acts.rs`, each claiming the move in its own write), `ends.rs` and `tidy.rs` (a document that records a move is kept as one is for pending ends), `line.rs` (the word for a wait, shared), and its tests.
- `crates/flume-seams/src/held.rs`: a place's document holds `done_moves`, each move its acts claimed, whether the act took it, and the words of a refusal after it took it, whose answers the store does not yet hold; a hold holds who put it.
- `crates/flume-seams/src/drive.rs`, `crates/flume-fakes/src/drive.rs`, and `crates/flume-conformance/` (the drive store's seam and engine scenarios, the moves' engine scenarios, `facts_of_status` and `agreeing`).
- `crates/flume/`: `profiles/drive/livestore.rs` (tables, materializers, the moves with no answer and their wait), `resident.rs` (the lead does the moves at each run but a read's), `host/attach.rs` (the host's id for a drive), `commands/mod.rs` (`flume hold` names who held), and the tests.
- The site's `reference/state.md` and `reference/commands.md`.
- Each host's `flume_local` holds `QuestionAsked` events of the old form, which version 1 no longer reads, so the store is made again once, by hand.
