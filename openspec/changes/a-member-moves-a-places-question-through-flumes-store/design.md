# Design

## Context

See proposal.md for why. The cloud's side is its change `the-page-shows-and-drives-each-flume-place`, whose design, in "What flume adds, as two changes of its own", names this change's events and acts. This design fits flume's events to that page: the page reads `QuestionAsked`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionAnswered`, `QuestionWordsChanged`, `QuestionMovesChanged`, `MoveMade` and `MoveAnswered` into its tables `questions` and `moves`, offers only the moves that a question names, and shows a move done only once flume answers it.

The code on main stands so, after the change `a-places-stages-start-and-end-from-their-own-events`:

- flume host leads flume's store, `flume_local`, through weir-resident, with no sync backend. Every other process reaches it by flume host's `read` and `commit` asks (`served::SocketDrive`). flume host's lead (`resident::lead`) runs `keep_once` at its start, at each move of `changed`, and at each `read` ask, one run at a time.
- The lead's run, `Engine::keep_drive`, commits a place's questions and their answers. `drive::facts_of_held` gives the questions from the held state: each stop-short that needs an answer, by its end's key (`stop_short_question`), and each decision of a statechart place, by its id `<region>#<n>` (`decision_questions`). `facts_between` commits a `QuestionAsked` where the stage, the words or the addressee differ, and a `QuestionAnswered` where the answer differs.
- Each write's stamp records, in the document's `waiting`, the move a place waits on its caller for (`held::refresh_waiting`). The same move keeps its `since`, and a new move takes the stamp's time. `status::waiting_on` reads the move: its act, its stage or none for the submission, its reason (`Waits`), its since and its words. The place's line gives each reason a word (`line.rs`): `held`, `lost`, `never begun`, `not ready` and the rest.
- The acts a member's move needs stand. `Engine::retry_answering` takes words and an `Answering` with the stop-short's key and who gives it, and records the answer on the stop-short's end, whether a kept-open agent or a fresh one carries it. `Engine::answer_decision` records a decision's answer with who gave it. `Engine::hold` with `HoldOn::Waiting` holds the waiting move with words. `Engine::drop_place` drops, refused where the agent is not quiet unless forced. The command line maps `flume retry`, `flume answer`, `flume hold --waiting` and `flume drop` onto them (`commands/mod.rs`).
- `Places::admit` is the guard of a repeated commit. It holds launches, ends, runs and ends of runs, and passes every other event.
- weir-resident's `OpenStore::watch` takes a LiveStore query and gives a wait that a commit changing the query's result wakes, whether the tool committed it or the store's sync brought it, and a minute wakes where none does (`wait.rs`). LiveStore's `query_db` gives such a query.
- `LiveControlAsked` and `LiveControlAnswered` are spoken and acted on by nothing.

Nothing reaches `flume_local` from outside the host today. The second change of flume's, `a-places-drive-is-the-one-its-launch-names`, opens each place's drive's store with the attachment, so a member's move arrives by sync. This change's wait wakes on a commit to the store from any side, so it needs nothing more for that.

This design relies on these claims, each read whole: `a-gate-test-asserts-no-real-time-bound`, `a-members-move-on-a-places-question-is-an-event-in-flumes-store` (proposed), `a-persons-decision-is-kept-by-the-tool-that-asks`, `each-tool-records-the-acts-on-what-it-owns`, `an-act-is-done-only-after-its-event-is-committed`, `each-leased-event-names-its-lease-and-each-act-runs-once`, `every-act-of-flume-is-safe-to-repeat`, `a-rail-item-is-ordered-by-its-questions-time-ordered-id` (proposed), `a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`, `a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`, `a-lost-stage-waits-for-its-caller`, `a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it`, `a-retry-runs-the-stage-it-names-afresh-with-its-words`, `a-drop-or-a-done-makes-the-work-over`, `places-are-independent`, `a-place-document-is-written-whole-by-compare-and-set`, `flume-host-brings-flumes-store-into-line-with-the-held-state` (proposed), `each-event-of-a-place-holds-its-own-facts` (proposed), `a-tool-opens-its-store-for-a-drive-through-weir-resident` (proposed), `a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute` (proposed), `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`, `a-residents-core-stays-synchronous-behind-a-tokio-edge`, `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`, `reads-go-through-the-resident`, `each-stores-events-have-one-schema-and-one-generator`, `each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`, `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold` (proposed), `an-event-that-names-its-maker-is-pushed-by-its-maker` (proposed), `a-host-that-is-not-attached-serves-one-drive-named-local` (proposed), `code-outside-a-profile-names-no-tool`, `a-tool-has-no-mode-that-only-its-tests-use`, `weir-residents-kit-makes-a-unit-test-the-easy-test` (proposed) and `logic-is-tested-as-units-and-few-tests-run-the-binary`.

It departs from the cloud's design and from one sentence of `a-members-move-on-a-places-question-is-an-event-in-flumes-store`, where each `QuestionAsked` names the moves a question takes now: flume asks a question once, and each later act on it, its moves among them, is an event of its own, by the person's ruling that each event holds only its own facts. The orchestrator carries that change to the cloud's change and to the claim. It departs from one sentence of `a-persons-decision-is-kept-by-the-tool-that-asks`: the person answers signed on a device they hold. A move carries no signature, as the cloud's design decides for the person's choice of 2026-12-03. A signed move is a new version of `MoveMade`, with the device key's change.

## Goals / Non-Goals

**Goals:**

- A member's move in flume's store is done once by flume host, through the act that flume's own command runs, and answered once in the store.
- Each wait of a place on its caller is a question that a member can move, with an id that sorts by time and the moves it takes now.
- The page reads, from the store alone, which moves each question takes and what flume did with each move.

**Non-Goals:**

- No drive of a place and no sync: `flume_local` stays the host's one store, and the second change gives a place its drive's store.
- No check of a member's permission or of `by`. The cloud's store object checks `boomdrive.rail.answer`, and that `by` names the member who pushes (`an-event-that-names-its-maker-is-pushed-by-its-maker`).
- No move outside the closed set: no done, stop, resume or message from the page.
- No live control done. `LiveControlAsked` stays acted on by nothing.
- No command of flume's that makes a move. A person at the host runs the act's own command.
- No transition code and no reader of an older form.

## Decisions

### Each wait of a place on its caller is one question

A place waits on its caller for one move at a time, as its document's `waiting` records it. Each such move is one question:

- A stop-short that needs an answer keeps its question by its end's key, as now, since `flume retry --answers` names that key.
- A decision of a statechart place keeps its question by its id, `<region>#<n>`, as now. Each decision standing is a question, and the one the place waits on is its waiting move.
- Every other wait is keyed `wait/<why>/<target>/<since>`: its reason as status's JSON writes it, the stage that it names or `submission`, and the time flume first read the place waiting so, in seconds. So a lost agent is `wait/lost/code/1764494400`, and a held submission `wait/on_hold/submission/1764494400`.

A stall is its wait's question gone five minutes unmoved, and asks none of its own. A hold on the waiting move keeps the question, since the place still waits on the same move, and is that question's hold.

A question's words say what it waits on: the stop-short's words and the decision's, as now. Any other wait's words are the word the place's line gives its reason, then `: ` and the wait's own words where it has any, cut at 8,000 characters: `lost`, `held: waiting on the schema card`, `not ready: install: exit 1`. The line's words move into one function that the line and the lead both call. Its stage is the wait's stage, and its addressee none.

The core builds each question with what it is, as a field: a stop-short of its stage by its end's key, a decision at its region, or a wait. The moves' rule and the act a move runs read that field, and never parse it back from the key.

This is the decision `each-wait-of-a-place-on-its-caller-is-one-question`, proposed by this change.

Not taken:

- A stall as a question of its own. The rail would show two lines for one wait, and a stall's key changes each time a hold on it lapses.
- A key from the end that each wait follows. A hold, a failed readiness, a stop, a dialog and a base place's submission make no end, so these waits would need a second form of key all the same.
- A key of the since alone. Two waits read in one second, a lost stage retried and lost again, would then be one question. The reason and the target leave only the same wait of the same stage in the same second as one question.

### A question's id is made once and kept

A question's id is a UUID version 7: the milliseconds of the time flume first read the question, and ten bytes of a SHA-256 digest of the place's id and the question's key, made through `uuid::Builder::from_unix_timestamp_millis`, as `drive::run_id_of` makes a seeded run's id. `asked_at` is that time in RFC 3339: a stop-short's end's `read_at`, a decision's `since` or, where it stands no longer, its answer's time, and any other wait's `since`. The core builds each question with its id and its time, so no blank string stands for one not given.

The lead takes the id and the time that the store holds for a question's key, and makes them only for a key that the store lacks. So a question's id names it for ever, as `a-rail-item-is-ordered-by-its-questions-time-ordered-id` needs, and the page orders the rail by it.

The guard holds the id: a `QuestionAsked` of a key that the store holds under another id, or whose id the store holds of another question, is refused, naming the question.

Not taken:

- The id made from the host's source of secrets, as a start makes a run's. A question has no one act that makes it. The lead finds it at each run, and a core built afresh, the conformance suite's agreement and a test all make the same id from the same question.
- The id kept in the document's `waiting`. A statechart place has several decisions standing at once, and a stop-short's question outlives its wait.

### The moves a question takes now

Each question takes, in the order `answer`, `retry`, `hold`, `drop`:

| Move | The question takes it where |
|---|---|
| `answer` | it is a stop-short that the place waits on, with no answer taken, or a decision standing with no answer given |
| `retry` | it is the move the place waits on, and that move is a retry |
| `hold` | it is the move the place waits on, but a stage or a submission on hold, and no hold on that move stands |
| `drop` | it takes one of the three above, or a hold stands on it |

Every other question takes none: one answered, one whose wait moved on, and each of a place whose work is over. So a stop-short waited on takes all four; the decision waited on takes `answer`, `hold` and `drop`, and another decision standing takes `answer` and `drop`; a lost agent takes `retry`, `hold` and `drop`; a stage on hold takes `retry` and `drop`; and a delivered last stage of a kind that does not land, or a dialog, takes `hold` and `drop`. While a hold on the wait stands, its question takes no `hold`; once the hold lapses at its bound, it takes one again. These are the acts the command line offers the waiting place: a retry of the move's stage or submission, a hold of the waiting move with words, an answer by its key, and a drop.

The rule is one function of the core, which the lead calls to commit the moves and each act calls in its own write before it takes a move.

Not taken: every move on every open question, with the act as the only judge. A retry starts any live stage that does not work, so a `retry` on a lost agent's question that a person already retried at the host would start the stage a second time.

### A question is asked once, and each later act on it is an event of its own

Each event holds only its own facts, the person's standing ruling (`each-event-of-a-place-holds-its-own-facts`). So the lead commits `QuestionAsked` once for each question, with its words, its id, its time and the moves it takes when asked. Each later act on a question is an event of its own, which names the question by its id and repeats none of its words:

| Event | What it holds | The lead commits it where |
|---|---|---|
| `QuestionHeld` | the hold's words, who held it, and when | the hold on the waiting move differs from the store's by its words, who held it or when |
| `QuestionHoldEnded` | when the hold stood no more | the store holds a hold that stands, and the held state gives it lapsed, at its lapse, or gives it no more, as a retry that ends it, or its question gone, at the run's time |
| `QuestionAnswered` | the answer's words, who gave it, and when | the store holds no answer of the question |
| `QuestionWordsChanged` | the question's words from then on, and when flume read them | the held state gives the question words, and they differ from the store's |
| `QuestionMovesChanged` | the moves the question takes from then on, and when flume read them | the question's moves differ from the store's, or the store holds it with a move and the held state gives it no longer, with none |

A stop-short and a decision stay in the held state once answered, so their moves change in place. A wait keeps its question while it is the same move, and its own words can change meanwhile: a readiness retried that fails again at another step. The lead commits the new words by their own event, so the page shows the failure that the member must act on. A wait's question leaves the held state once its wait moves on, so the lead closes it with no move. A place whose work is over takes no move on any question, so the lead closes each of its questions while its document stands, and the page reads `PlaceEnded` for one whose document went first.

A hold on the waiting move records who put it: the member whose move held it, or the recipient that `flume hold --waiting` acts as, as an answer records who gave it. The store keeps the last hold put on the question, and whether it stands is a fact of the store: `QuestionHoldEnded` ends it at its lapse, when its bound passes, or at the lead's run that reads it ended by an act, as a retry ends it. So the page reads a hold from its events, and infers nothing from the moves. A hold put on a stage already on hold, whose question never takes `hold`, shows its lapse so.

Not taken:

- `QuestionAsked` as the question's whole state, committed again at each change of its moves. Each change would copy the question's words, up to 8,000 characters, with one field changed, against the person's ruling.
- A hold's words joined into the question's words. The question would be asked again at each hold.
- Whether a hold stands read from the question's moves, no `hold` while it stands. A question that never takes `hold`, a stage on hold's, would show a hold that lapsed as standing.
- A wait whose own words change asked as a new question. The rail would show a new line for the same wait, and a move made on the first question would read its question gone.

### The events, and the questions' new fields

`shared.schema.json` gains `question_id` and `move_id`, each a UUID version 7 by the pattern that `run_id` has, and `move`, the four words. `QuestionAsked` gains `id`, `asked_at` and `moves`, at most four of `move`. `QuestionAnswered` names its question by its id in `question`. `QuestionHeld` holds `place`, `lease`, `question`, `words` of 1 to 8,000 characters, `by` and `at`. `QuestionHoldEnded` holds `place`, `lease`, `question` and `at`. `QuestionWordsChanged` holds `place`, `lease`, `question`, `words` of 1 to 8,000 characters and `at`. `QuestionMovesChanged` holds `place`, `lease`, `question`, `moves` and `at`. `MoveMade` names `boomdrive.rail.answer`, and holds `id`, `place`, `lease`, `question`, `move`, `words` and `by` and `made_at`. `words` is 1 to 8,000 characters or null, and `by` 1 to 200 characters. `MoveAnswered` names `boomdrive.host.report`, and holds `id`, `place`, `lease`, `done`, `words`, what flume says of the move, `host` and `at`, as `LiveControlAnswered` holds an answer, with the place and its lease. Each question event names `boomdrive.host.report`. The generated Rust is weir's, written again from the schema. Version 1 changes in place, since no reader has marked it spoken.

The schema holds a move's words to their length. It cannot hold them to the move: weir's set of keywords has no condition between two fields. flume host holds that pairing, and answers a move whose words do not fit it not done.

Not taken: `move` as a union tagged by the move, with the words inside its `answer` and `hold`, which weir takes. The cloud's design and its page read `move` and `words` as two fields of the event, and the union would move the words under the move.

A new version of `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold` names the permission of a member's move, and the names that the cloud gives the permissions.

### The fold, the tables and the guard

`QuestionFacts` holds `id`, `asked_at`, `moves` and `hold`, the last hold put on it with when it ended, beside its words and answer. `PlaceFacts` gains `moves`, each move made on the place's questions, in order of its id: `MoveFacts` holds `id`, `place`, `question`, `move`, `words`, `by`, `made_at` and `answer`, and `MoveAnswerFacts` holds `done`, `words`, `host` and `at`. The fold makes a question at the first `QuestionAsked` of its key, and a later asking changes nothing. It sets the first answer of the question a `QuestionAnswered` names by its id, the hold a `QuestionHeld` names, in place of any before and standing, the end of a standing hold at a `QuestionHoldEnded`, the words a `QuestionWordsChanged` names, and the moves a `QuestionMovesChanged` names. It pushes a `MoveMade` of a place that stands once by its id, and sets a move's first answer at its `MoveAnswered`. A move or a question's act of a place that does not stand changes nothing, as each other event of such a place does.

`Places::admit` holds a question's events and a move's answer. A `QuestionAsked` of a key the store holds under its id is a repeat; under another id, or under an id the store holds of another question, it is refused, naming the question. A `QuestionAnswered` of a question held answered, a `QuestionHeld` of the hold a question holds, ended or not, a `QuestionHoldEnded` of a hold held ended, and a `QuestionWordsChanged` and a `QuestionMovesChanged` of the words and the moves it holds are repeats; each of a question the store does not hold is refused, naming it, and a `QuestionHoldEnded` of a question that holds no hold. A `MoveAnswered` of a move the store holds answered is a repeat, whatever its words; one of a move the store does not hold is refused, naming the move. A `MoveMade` of a move its place holds is a repeat; one under the id of another place's move is refused, naming the id.

The LiveStore profile's `questions` table holds `id`, unique, `asked_at`, `moves` as JSON text, and the hold's words, `by`, time and the time it ended, beside the answer. A new `moves` table holds each move by its id, with its place, question, move, words, `by` and `made_at`, and its answer's `done`, words, host and time. `QuestionAsked`'s materializer inserts a row where its place stands, and does nothing on a conflict. `QuestionAnswered`'s sets the answer of the row its id names where the row has none; `QuestionHeld`'s sets its hold, standing; `QuestionHoldEnded`'s sets when a standing hold ended; `QuestionWordsChanged`'s sets its words; `QuestionMovesChanged`'s sets its moves. `MoveMade`'s inserts a row where its place stands, and does nothing on a conflict. `MoveAnswered`'s sets the answer of the row its id names where the row has none. So the tables take the same steps as the fold, and `places` and `place` read each place's moves with it. The profile's commit reads, for its guard, the places that its batch names, the place of each run that its ends of runs name, and the place that holds the id of each question asked and each move made in the batch, found in the whole store by the id's row. So the guard sees an id of another place's question or move, as the fake's fold of every place sees it, and the tables keep what the fold of the same events gives.

### The drive store seam gives the moves with no answer

`DriveStore::unanswered` gives each move that the store holds with no answer, in order of its id. The LiveStore profile reads it in one query of `moves` where the answer is null. The fake drive store gives it from its fold. The core reads it through the seam, and names no tool.

The profile also gives a wait on the same rows: `LiveStoreDrive::follow_moves`, weir-resident's `OpenStore::watch` of the LiveStore query of the moves with no answer, with its `seen`, `changed` and `until`. It stays in the profile, the one module of flume that names LiveStore. flume host's lead takes the store and the wait through types of `crate::profiles`, as it takes the store itself through `profiles::drive_store` (`code-outside-a-profile-names-no-tool`).

### flume host does each move through flume's own act

`Engine::answer_moves`, in a new module of the core, reads the moves with no answer and this host's documents once for the run, and does each move, one at a time, in order of its id. It first lets go of each record whose move's answer the store holds. For each move it reads its place in the store, then its record in the place's document, as the next decision says, and then:

1. The place. Where the store holds it ended, the move is answered not done: the place's work is over. Where the store holds it live and this host holds no document of it, the move is left unanswered for the host that holds it. A move of a place the store does not hold is the store's error, since the fold takes no move of such a place: the lead says it in one line while it stands, as it says the wait's failure, and not again at each run.
2. The question. The store's place gives the question by the move's `question` id, and so its key. Where the store holds no such question, the move is answered not done, naming the id.
3. The words. `answer` and `hold` need words, and `retry` and `drop` take none. A move whose words do not fit it is answered not done, naming the move and what it takes.
4. The move. The core reads the question from the place's document, with what it is and the moves it takes now. A move that the question takes no longer is answered not done, naming the move and the moves the question takes now, or that it takes none.

Then flume host does the act that its own command runs, with the move for its claim:

| Move | Act | As the command |
|---|---|---|
| `answer`, a stop-short | `retry_answering` of the stop-short's stage, with the words and an `Answering` of its key, given by `by` | `flume retry <place> <stage> --words <words> --answers <key>` |
| `answer`, a decision | `answer_decision` of the region, with the words, given by `by` | `flume answer <place> <region> <words>` |
| `retry` | `retry` of the wait's stage, or of the submission where it names none | `flume retry <place> <stage>` or `--submission` |
| `hold` | `hold` of `HoldOn::Waiting`, with the words and no bound, held by `by` | `flume hold <place> <words> --waiting` |
| `drop` | `drop_place`, unforced | `flume drop <place>` |

So a member's answer is recorded on the stop-short or the decision with the member's id as who gave it, and the lead's next `QuestionAnswered` names the member in `by`. A move runs the same act as a command, and no copy of it.

The core then brings the move's place alone into line, and commits `MoveAnswered`: the move's id, its place, the place's lease as the store holds it, `done`, the words, the host's own id for the store's drive, and the time. flume host gives the core that id: the one the attachment of the account that holds the drive names, and none where no attachment holds it, as for the host's own drive, `local`. So a reader that sees a move's answer sees its question's new moves, and a move changes no other place.

This is the invariant `flume-host-does-a-members-move-once-while-its-question-takes-it`, proposed by this change. The request is the member's `MoveMade`, committed before flume acts, and the answer is the outcome, committed after the act (`an-act-is-done-only-after-its-event-is-committed`).

Not taken:

- The answer and the question's events in one batch. A refusal of the question's events would hold back the answer of an act already done.
- The answer before the act. A move answered done whose act then failed would say what flume did not do.
- The whole store brought into line before each answer. A move would change every place, and read every document for each move.
- The host's id of the first account attached. With two attachments, an answer could name another account's host.

### The act claims a move in its own write, and takes it in its first change

Each act that a move runs claims the move in the place's document, `done_moves`, in a compare-and-set write before it changes anything else, and past each refusal that changes nothing. The record has two states: reserved by the claim, and taken by the act's first write that changes the place. An answer to a decision and a hold claim and take the move in their one write:

| Move | The write that claims it | The write that takes it |
|---|---|---|
| `answer`, a stop-short, and `retry` | a write of its own, once the place is live and, for a base place, its submission due | the write that records an answer on the agent kept open for it, or on the agent hibernated; the write of a statechart stage's retry; or the retry's write that ends its holds and records its answer |
| `answer`, a decision | the write that records the decision's answer | the same write |
| `hold` | the write that puts the hold on the waiting move | the same write |
| `drop` | a write of its own, once the agent is quiet, before the drop commits the place's end | a write just after the place's end is committed |

The claim reads the question the move names in the document as that write reads it, and records the move only while the question takes it. Where it does not, the write is not made, and the act refuses, naming the moves the question takes. So a `flume retry` at the host between flume host's read and the act cannot make a member's retry a second retry. A command claims no move.

The record decides the move's answer. A move taken is done, and its act does not run again. Where the act refuses after it took the move, as a retry whose start the terminal refuses, the core writes the act's words into the record, and the answer is done with those words. A move claimed and not taken was refused before the act changed the place, as an answer that the terminal does not hand to the agent kept open for it: its claim is let go, and the move is answered not done with the act's words. A move the act did not claim is not done, with the act's words. A restart reads the record alike: a move taken is answered done, and a claim not taken changed nothing, so it is let go and the move read again, each step before the act's first write being safe to repeat (`every-act-of-flume-is-safe-to-repeat`). A failed act is then the place's next wait, and so a question of its own that a member can move.

A record goes once the store holds its move's answer, by the move's id: after the answer's commit, and at each run for each record whose answer the store holds. A record whose move this store does not hold stays, so a second drive's store does not let it go. A place whose work is over, its records gone, is settled. The tidy keeps a document that records a move as it keeps one for an end that stands pending, under `<location>@<at>` (`keep_for_ends`), and goes on with the rest of the tidy, its report of what it closed with it. The settle of that document removes it once nothing stands pending and it records no move.

So a restart between an act and its answer's commit, or a store that refused the answer, answers the move alike at the lead's next run, and no act runs twice. The lead keeps no answer in memory.

Not taken:

- One state, the move recorded by its claim. A refusal between the claim and the act's first change, as `hand` refusing the words of a member's answer, would answer done a move whose act changed nothing (`flume-host-does-a-members-move-once-while-its-question-takes-it`: done where its act ran).
- The claim in the act's first change alone. The claim then cannot sit before a retry ends an agent or a drop commits its end, so a `flume retry` at the host between the read and the act could make a member's retry a second retry.
- The answer kept in the lead's memory alone. A restart loses it. The move then reads unanswered, its question takes it no longer, and it is answered not done, though it was done.
- A record let go of where its move is missing from the store's moves with no answer. Once each drive has its own store, a second drive's run would let go of a record its own store does not hold.
- The tidy returning early while the document holds a record. That is a second way to keep a document, and it loses the tidy's report of what it closed.
- The moves checked only before the act. A command at the host between the check and the act would make the move a second act.

### The lead does the moves at each run of its own, and a read never acts

`resident::lead` holds the wait on the moves with no answer, which it takes from the store the profile opened. Its loop wakes at that wait, at each move of `changed`, and at each `read` ask, one run at a time. A run of its own opens the store where it is not open, does the moves with no answer through `Tasks::core`, and then brings the store into line. A `read` ask's run brings the store into line and does no member's move, and the loop answers it only after each run that a change heard before it calls for. So the moves run at flume host's start, at each move that the store brings, and at each change flume host hears, and a read never opens an agent.

Where the wait on the moves cannot be taken, the lead says so once, takes it again at each run, and does the moves at each of its other runs meanwhile. Where the wait ends, the next run takes it again. Where the store refuses a move's answer, the lead says so in a line, and its next run answers the move again: one done from its record in the held state, with no act run again.

Not taken:

- The moves on a task of their own. Its run of the store's lead would run beside the lead's own run, against `flume-host-brings-flumes-store-into-line-with-the-held-state`'s one run at a time.
- The moves read only at each settle. No settle follows a move that the store's sync brings, and the watch's minute would hold each move up to a minute.
- The moves done at a read's run. A read would then act, and `flume store` could open an agent.

### The family

This is the first event of flume's store that flume host acts on. `MoveAnswered` takes the form of `LiveControlAnswered`, done, words, host and time, so flume host's two answers read alike, and a live control done later takes the same path through the lead. The wait is weir-resident's one wait on a thing's rows, which sluice host takes for its branches (`a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`), and no wait of flume's own.

### The tests

The schema, the fold and the guard are units of `flume-events`. The questions of each wait, with what they are, their ids, their moves and their holds, and the moves done through each act, are units over values and the fakes, and engine scenarios of the conformance suite over the fakes, in a module of their own. The drive store's engine scenarios hold the store and status alike at each step: every fact but times, ids and moves, an answered question's stage and words among them, but an applied decision's, which the held state keeps no more, and a hold that ended, which status gives no more once an act ended it. The drive store seam's scenarios hold a move and its answer, a move answered twice, and a question under two ids, over the fake and over the profile. The LiveStore profile's tables, its moves with no answer and its wait are units through weir-resident's kit. The lead's wake on a move that the store brings, its answer kept and committed again, and a read that does no move are units of `resident`, each waiting through weir-resident's wait on the kit's paused clock. One end-to-end test, `a_members_answer_moves_a_stop_short_through_flume_host`, commits a member's answer to a stop-short through flume host's `commit` ask, as the store's sync would bring it, and reads the store once and status (`logic-is-tested-as-units-and-few-tests-run-the-binary`). No test waits in real time (`a-gate-test-asserts-no-real-time-bound`).

## Risks / Trade-offs

- [flume host ends between a move's act and its answer.] → At its next start the move is read again, and its record in the held state answers it alike, with no act run again.
- [flume host ends between an act's refusal after it took the move and the write of its words into the record.] → The move is answered done with no words, and the refusal shows as the place's next wait.
- [flume host ends after an act's claim and before its first change, once the act ended an agent.] → The claim is let go and the move read again. A retry ends no agent twice, and a drop's end committed again is a repeat.
- [A dropped place's document is kept while it records a move.] → The record goes at the lead's next run once the store holds the move's answer, and the settle after it removes the kept document.
- [A move whose place the store holds live and no host holds stays unanswered, and the page shows it on its way.] → Only a place whose document went from every host while the store holds it live is so. Its `PlaceEnded`, once read, closes its questions.
- [Two waits of one stage for one reason, read in one second, are one question.] → The second reopens the first with its moves, under the same id. A move made on the first is answered already.
- [The cloud's store object takes a `retry` with words, which the schema cannot refuse.] → flume host answers it not done, naming why, and the page commits only what the question offers.
- [Each run of the lead reads the moves with no answer, and the wait's minute runs the lead once more each minute.] → It is one query of an indexed table, local to the host, and the minute is weir-resident's accepted backstop.
- [A move's act runs on the lead's run, so a `read` ask that follows a change waits while a retry opens an agent.] → The terminal seam bounds each of its calls, and a member's move is a person's act, seldom more than one at a time.
- [A hold ended by an act, as a retry, ends in the store at the lead's next run, not at the act.] → The lead runs at each change that flume host hears, a settle among them, so the end's time is that run's, close to the act's.
- [Size.] → Near 2,800 changed lines in `crates/` and `site/`, tests included, the generated Rust aside.

## Migration Plan

1. Before flume host takes the new package, an agent saves each host's `flume store --json`, which holds every place's launch, end, runs and ends.
2. Land the change. flume host restarts on the new package. The store's folder holds `QuestionAsked` events that version 1 no longer reads, so the store does not open, and the agent removes `stores/flume_local/` once, by hand.
3. The agent moves each place once, by hand, through one `commit` ask of flume host's socket for each: its `PlaceLaunched`, its `StageStarted` and `StageEnded` events, and its `PlaceEnded`, from the saved store. The lead then asks each place's questions again from its held state, each under a new id. No code moves a place.
4. Rollback is the revert of the change and the same move by hand back.

## The claims proposed to Boom

| Claim | Version | What it is |
|---|---|---|
| `each-wait-of-a-place-on-its-caller-is-one-question` | `3663c02081dd` | New version, binding flume: each move a place waits on its caller for is one question, a stall and a lost agent among them, keyed and named once, and a hold on the wait is its question's hold; its new words and its hold's end are events of their own. |
| `flume-host-does-a-members-move-once-while-its-question-takes-it` | `2afbcabbd4da` | New version, binding flume: flume host does a member's move once, through the act its own command runs, which claims it in its own write only while its question takes it and takes it in its first change of the place, and answers it once, done only where the act changed the place, after a restart too. |
| `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold` | `a0309a1d1f29` | New version, binding boomdrive-cloud and flume: a member's move needs `boomdrive.rail.answer`, and each event flume host commits, a question's later acts among them, `boomdrive.host.report`, with the cloud's names of each permission. |

Each names `a-members-move-on-a-places-question-is-an-event-in-flumes-store` as its cause.
