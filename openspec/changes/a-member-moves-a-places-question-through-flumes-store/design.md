# Design

## Context

See proposal.md for why. The cloud's side is its change `the-page-shows-and-drives-each-flume-place`, whose design, in "What flume adds, as two changes of its own", names this change's events and acts. This design fits flume's events to that page: the page reads `QuestionAsked`, `QuestionAnswered`, `MoveMade` and `MoveAnswered` into its tables `questions` and `moves`, offers only the moves that a question names, and shows a move done only once flume answers it.

The code on main stands so, after the change `a-places-stages-start-and-end-from-their-own-events`:

- flume host leads flume's store, `flume_local`, through weir-resident, with no sync backend. Every other process reaches it by flume host's `read` and `commit` asks (`served::SocketDrive`). flume host's lead (`resident::lead`) runs `keep_once` at its start, at each move of `changed`, and at each `read` ask, one run at a time.
- The lead's run, `Engine::keep_drive`, commits a place's questions and their answers. `drive::facts_of_held` gives the questions from the held state: each stop-short that needs an answer, by its end's key (`stop_short_question`), and each decision of a statechart place, by its id `<region>#<n>` (`decision_questions`). `facts_between` commits a `QuestionAsked` where the stage, the words or the addressee differ, and a `QuestionAnswered` where the answer differs.
- Each write's stamp records, in the document's `waiting`, the move a place waits on its caller for (`held::refresh_waiting`). The same move keeps its `since`, and a new move takes the stamp's time. `status::waiting_on` reads the move: its act, its stage or none for the submission, its reason (`Waits`), its since and its words. The place's line gives each reason a word (`line.rs`): `held`, `lost`, `never begun`, `not ready` and the rest.
- The acts a member's move needs stand. `Engine::retry_answering` takes words and an `Answering` with the stop-short's key and who gives it, and records the answer on the stop-short's end, whether a kept-open agent or a fresh one carries it. `Engine::answer_decision` records a decision's answer with who gave it. `Engine::hold` with `HoldOn::Waiting` holds the waiting move with words. `Engine::drop_place` drops, refused where the agent is not quiet unless forced. The command line maps `flume retry`, `flume answer`, `flume hold --waiting` and `flume drop` onto them (`commands/mod.rs`).
- `Places::admit` is the guard of a repeated commit. It holds launches, ends, runs and ends of runs, and passes every other event.
- weir-resident's `OpenStore::watch` takes a LiveStore query and gives a wait that a commit changing the query's result wakes, whether the tool committed it or the store's sync brought it, and a minute wakes where none does (`wait.rs`). LiveStore's `query_db` gives such a query.
- `LiveControlAsked` and `LiveControlAnswered` are spoken and acted on by nothing.

Nothing reaches `flume_local` from outside the host today. The second change of flume's, `a-places-drive-is-the-one-its-launch-names`, opens each place's drive's store with the attachment, so a member's move arrives by sync. This change's wait wakes on a commit to the store from any side, so it needs nothing more for that.

This design relies on these claims, each read whole: `a-members-move-on-a-places-question-is-an-event-in-flumes-store` (proposed), `a-persons-decision-is-kept-by-the-tool-that-asks`, `each-tool-records-the-acts-on-what-it-owns`, `an-act-is-done-only-after-its-event-is-committed`, `each-leased-event-names-its-lease-and-each-act-runs-once`, `every-act-of-flume-is-safe-to-repeat`, `a-rail-item-is-ordered-by-its-questions-time-ordered-id` (proposed), `a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`, `a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`, `a-lost-stage-waits-for-its-caller`, `a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it`, `a-retry-runs-the-stage-it-names-afresh-with-its-words`, `a-drop-or-a-done-makes-the-work-over`, `places-are-independent`, `a-place-document-is-written-whole-by-compare-and-set`, `flume-host-brings-flumes-store-into-line-with-the-held-state` (proposed), `each-event-of-a-place-holds-its-own-facts` (proposed), `a-tool-opens-its-store-for-a-drive-through-weir-resident` (proposed), `a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute` (proposed), `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`, `a-residents-core-stays-synchronous-behind-a-tokio-edge`, `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`, `reads-go-through-the-resident`, `each-stores-events-have-one-schema-and-one-generator`, `each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`, `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold` (proposed), `an-event-that-names-its-maker-is-pushed-by-its-maker` (proposed), `a-host-that-is-not-attached-serves-one-drive-named-local` (proposed), `code-outside-a-profile-names-no-tool`, `a-tool-has-no-mode-that-only-its-tests-use`, `weir-residents-kit-makes-a-unit-test-the-easy-test` (proposed) and `logic-is-tested-as-units-and-few-tests-run-the-binary`.

It departs from one sentence of `a-persons-decision-is-kept-by-the-tool-that-asks`: the person answers signed on a device they hold. A move carries no signature, as the cloud's design decides for the person's choice of 2026-12-03. A signed move is a new version of `MoveMade`, with the device key's change.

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

A stall is its wait's question gone five minutes unmoved, and asks none of its own. A hold on the waiting move keeps the question, since the place still waits on the same move.

A question's words say what it waits on: the stop-short's words and the decision's, as now. Any other wait's words are the word the place's line gives its reason, then `: ` and the wait's own words where it has any, cut at 8,000 characters: `lost`, `held: waiting on the schema card`, `not ready: install: exit 1`. The line's words move into one function that the line and the lead both call. Its stage is the wait's stage, and its addressee none.

This is the decision `each-wait-of-a-place-on-its-caller-is-one-question`, proposed by this change.

Not taken:

- A stall as a question of its own. The rail would show two lines for one wait, and a stall's key changes each time a hold on it lapses.
- A key from the end that each wait follows. A hold, a failed readiness, a stop, a dialog and a base place's submission make no end, so these waits would need a second form of key all the same.
- A key of the since alone. Two waits read in one second, a lost stage retried and lost again, would then be one question. The reason and the target leave only the same wait of the same stage in the same second as one question.

### A question's id is made once and kept

A question's id is a UUID version 7: the milliseconds of the time flume first read the question, and ten bytes of a SHA-256 digest of the place's id and the question's key, made through `uuid::Builder::from_unix_timestamp_millis`, as `drive::run_id_of` makes a seeded run's id. `asked_at` is that time in RFC 3339: a stop-short's end's `read_at`, a decision's `since` or, where it stands no longer, its answer's time, and any other wait's `since`.

The lead takes the id and the time that the store holds for a question's key, and makes them only for a key that the store lacks. So a question's id names it for ever, as `a-rail-item-is-ordered-by-its-questions-time-ordered-id` needs, and the page orders the rail by it.

The guard holds the id: a `QuestionAsked` of a key that the store holds under another id, or whose id the store holds of another question, is refused, naming the question.

Not taken:

- The id made from the host's source of secrets, as a start makes a run's. A question has no one act that makes it. The lead finds it at each run, and a core built afresh, the conformance suite's agreement and a test all make the same id from the same question.
- The id kept in the document's `waiting`. A statechart place has several decisions standing at once, and a stop-short's question outlives its wait.

### The moves a question takes now

Each question names, in `moves`, the moves it takes now, in the order `answer`, `retry`, `hold`, `drop`:

| Move | The question takes it where |
|---|---|
| `answer` | it is a stop-short that the place waits on, with no answer taken, or a decision standing with no answer given |
| `retry` | it is the move the place waits on, and that move is a retry |
| `hold` | it is the move the place waits on, but a stage or a submission on hold |
| `drop` | it takes one of the three above |

Every other question takes none: one answered, one whose wait moved on, and each of a place whose work is over. So a stop-short waited on takes all four; the decision waited on takes `answer`, `hold` and `drop`, and another decision standing takes `answer` and `drop`; a lost agent takes `retry`, `hold` and `drop`; a stage on hold takes `retry` and `drop`; and a delivered last stage of a kind that does not land, or a dialog, takes `hold` and `drop`. These are the acts the command line offers the waiting place: a retry of the move's stage or submission, a hold of the waiting move with words, an answer by its key, and a drop. A hold is not offered on a hold: its words are already the caller's, and a second hold's words would not show in the wait.

The rule is one function of the core, which the lead calls to commit the moves and flume host calls before each move.

Not taken: every move on every open question, with the act as the only judge. A retry starts any live stage that does not work, so a `retry` on a lost agent's question that a person already retried at the host would start the stage a second time.

### The lead commits a question's moves and closes a question whose wait moved on

`facts_between` compares a question's moves too, and commits `QuestionAsked` again where they differ, with the store's id and time. For each question that the store holds with a move and that the held state no longer gives, it commits `QuestionAsked` again with the store's facts and no move. A stop-short and a decision stay in the held state once answered, so their moves change in place. A wait's question leaves the held state once its wait moves on, so the lead closes it. A place whose work is over takes no move on any question, so the lead closes each of its questions while its document stands, and the page reads `PlaceEnded` for one whose document went first.

### Two new events, and the questions' new fields

`shared.schema.json` gains `question_id` and `move_id`, each a UUID version 7 by the pattern that `run_id` has, and `move`, the four words. `QuestionAsked` gains `id`, `asked_at` and `moves`, at most four of `move`. `MoveMade` names `boomdrive.rail.answer`, and holds `id`, `place`, `lease`, `question`, `move`, `words`, `by` and `made_at`. `words` is 1 to 8,000 characters or null, and `by` 1 to 200 characters. `MoveAnswered` names `boomdrive.host.report`, and holds `id`, `place`, `lease`, `done`, `words`, `host` and `at`, as `LiveControlAnswered` holds an answer, with the place and its lease. The generated Rust is weir's, written again from the schema. Version 1 changes in place, since no reader has marked it spoken. `QuestionAnswered` keeps its form: it names its question by the key, and the page finds the question by its place and key.

The schema holds a move's words to their length. It cannot hold them to the move: weir's set of keywords has no condition between two fields. flume host holds that pairing, and answers a move whose words do not fit it not done.

Not taken: `move` as a union tagged by the move, with the words inside its `answer` and `hold`, which weir takes. The cloud's design and its page read `move` and `words` as two fields of the event, and the union would move the words under the move.

A new version of `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold` names the permission of a member's move, and the names that the cloud gives the permissions.

### The fold, the tables and the guard

`QuestionFacts` gains `id`, `asked_at` and `moves`. `PlaceFacts` gains `moves`, each move made on the place's questions, in order of its id: `MoveFacts` holds `id`, `place`, `question`, `move`, `words`, `by`, `made_at` and `answer`, and `MoveAnswerFacts` holds `done`, `words`, `host` and `at`. The fold sets a question's facts at each `QuestionAsked`, keeping the first id and time. It pushes a `MoveMade` of a place that stands once by its id, and sets a move's first answer at its `MoveAnswered`. A move of a place that does not stand changes nothing, as each other event of such a place does.

`Places::admit` holds two more things. A `MoveAnswered` of a move the store holds answered is a repeat and drops out, whatever its words; one of a move the store does not hold is refused, naming the move. A `MoveMade` of a move the store holds is a repeat. The question's id is held as the decision above says.

The LiveStore profile's `questions` table gains `id`, unique, `asked_at`, and `moves` as JSON text. A new `moves` table holds each move by its id, with its place, question, move, words, `by` and `made_at`, and its answer's `done`, words, host and time. `MoveMade`'s materializer inserts a row where its place stands, and does nothing on a conflict. `MoveAnswered`'s sets the answer of the row its id names where the row has none. So the tables take the same steps as the fold (`each-event-of-a-place-holds-its-own-facts`), and `places` and `place` read each place's moves with it. The profile's commit reads, for its guard, the places that its batch names, as now: each `MoveAnswered` names its place.

### The drive store seam gives the moves with no answer

`DriveStore::unanswered` gives each move that the store holds with no answer, in order of its id. The LiveStore profile reads it in one query of `moves` where the answer is null. The fake drive store gives it from its fold. The core reads it through the seam, and names no tool.

The profile also gives a wait on the same rows: `LiveStoreDrive::follow_moves`, weir-resident's `OpenStore::watch` of the LiveStore query of the moves with no answer. It stays in the profile, the one module of flume that names LiveStore. flume host's lead takes it through a type of `crate::profiles`, as it takes the store itself through `profiles::drive_store` (`code-outside-a-profile-names-no-tool`).

### flume host does each move through flume's own act

`Engine::answer_moves`, in a new module of the core, reads the moves with no answer and does each, one at a time, in order of its id. For each move it reads first its record in the held state, as the next decision says, and then:

1. The place. Where the store does not hold it, or holds it ended, the move is answered not done: no such place is in flume's store, or the place's work is over. Where the store holds it live and this host holds no document of it, the move is left unanswered for the host that holds it.
2. The question. The store's place gives the question by the move's `question` id, and so its key. Where the store holds no such question, the move is answered not done, naming the id. The core then reads the question's moves again from the held state, by the rule above.
3. The words. `answer` and `hold` need words, and `retry` and `drop` take none. A move whose words do not fit it is answered not done, naming the move and what it takes.
4. The move. A move that the question takes no longer is answered not done, naming the move and the moves the question takes now, or that it takes none.

Then flume host does the act that its own command runs, with the move's id for its record:

| Move | Act | As the command |
|---|---|---|
| `answer`, a stop-short | `retry_answering` of the stop-short's stage, with the words and an `Answering` of its key, given by `by` | `flume retry <place> <stage> --words <words> --answers <key>` |
| `answer`, a decision | `answer_decision` of the region, with the words, given by `by` | `flume answer <place> <region> <words>` |
| `retry` | `retry` of the wait's stage, or of the submission where it names none | `flume retry <place> <stage>` or `--submission` |
| `hold` | `hold` of `HoldOn::Waiting`, with the words and no bound | `flume hold <place> <words> --waiting` |
| `drop` | `drop_place`, unforced | `flume drop <place>` |

So a member's answer is recorded on the stop-short or the decision with the member's id as who gave it, and the lead's next `QuestionAnswered` names the member in `by`. A move runs the same act as a command, and no copy of it.

The act's answer decides the move's answer: done where it is no refusal, and not done with the act's words where it is one. The core then brings the store into line, as `keep_drive` does, and commits `MoveAnswered`: the move's id, its place, the place's lease as the store holds it, `done`, the words, the host's id, and the time. flume host gives the core the host's id as `host.toml` names it, or none on a host that is not attached. So a reader that sees a move's answer sees its question's new moves.

This is the invariant `flume-host-does-a-members-move-once-while-its-question-takes-it`, proposed by this change. The request is the member's `MoveMade`, committed before flume acts, and the answer is the outcome, committed after the act (`an-act-is-done-only-after-its-event-is-committed`).

Not taken:

- The answer and the question's events in one batch. A refusal of the question's events would hold back the answer of an act already done.
- The answer before the act. A move answered done whose act then failed would say what flume did not do.

### A move done is recorded with its act, in the held state

Each act that a move runs takes the move's id and writes it in the place's document, in `done_moves`, in the write by which it first changes the place, once past each refusal that it makes before it acts:

| Move | The write that records it |
|---|---|
| `answer`, a stop-short, and `retry` | the write that records the answer on its stop-short and ends the holds that a retry ends, or, where an agent kept open or hibernated carries the answer, the write that records the answer there |
| `answer`, a decision | the write that records the decision's answer |
| `hold` | the write that puts the hold on the waiting move |
| `drop` | the write that makes the place's work over |

So a document that records a move's id holds what the move did, in one compare-and-set write (`a-place-document-is-written-whole-by-compare-and-set`). A command names no move, and its act records none.

`Engine::answer_moves` reads the record before anything else of a move: a move that a document of this host records done is answered done, whatever its question takes now, and no act runs again. Where an act refuses after it wrote the record, as a retry whose start the terminal refuses, the core lets go of the record before it commits the move's answer, so the answer and the record say one thing. At each run, the core lets go of each record whose move the store holds answered.

The tidy keeps a place's document while it records a move done. It does the rest of the tidy, and a settle after the record goes removes the document. So the record of a drop outlives the tidy that the drop itself runs.

So a restart between a done act and its answer's commit, or a store that refused the answer, answers the move done at the lead's next run, and no act runs twice. The lead keeps no answer in memory: a move answered not done, whose answer the store refused, is read again at the next run, and is done only while its question takes it. This is the new version `f2bc8bf3231f` of `flume-host-does-a-members-move-once-while-its-question-takes-it`.

Not taken:

- The answer kept in the lead's memory alone. A restart loses it. The move then reads unanswered, its question takes it no longer, and it is answered not done, though it was done.
- The record written by the core once the act answered. A restart between the act's write and the record's write loses it, as the memory does.
- The record in a document of the host's own. It is not the act's own write, so it says that the move was about to be done, or that it was, and never both with the act.

### The lead does the moves at each of its runs and at each wake of its wait

`resident::lead` holds the wait on the moves with no answer, which `DriveLead` takes from the profile when it opens the store. Its loop wakes at that wait too, beside `changed` and the `read` asks. Each run of `keep_once` opens the store where it is not open, does the moves with no answer through `Tasks::core`, and then brings the store into line. So the moves run at flume host's start, at each move that the store brings, and at each other run of the lead, one run at a time.

Where the store refuses a move's answer, the lead says so in a line, and its next run answers the move again: one done from its record in the held state, with no act run again.

Not taken:

- The moves on a task of their own. Its run of the store's lead would run beside the lead's own run, against `flume-host-brings-flumes-store-into-line-with-the-held-state`'s one run at a time.
- The moves read only at each settle. No settle follows a move that the store's sync brings, and the watch's minute would hold each move up to a minute.

### The family

This is the first event of flume's store that flume host acts on. `MoveAnswered` takes the form of `LiveControlAnswered`, done, words, host and time, so flume host's two answers read alike, and a live control done later takes the same path through the lead. The wait is weir-resident's one wait on a thing's rows, which sluice host takes for its branches (`a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`), and no wait of flume's own.

### The tests

The schema, the fold and the guard are units of `flume-events`. The questions of each wait, their ids and their moves, and the moves done through each act are units over values and the fakes, and engine scenarios of the conformance suite over the fakes, in a module of their own. The drive store seam's scenarios hold a move and its answer, a move answered twice, and a question under two ids, over the fake and over the profile. The LiveStore profile's tables, its moves with no answer and its wait are units through weir-resident's kit. The lead's wake on a move that the store brings, and its answer kept and committed again, are units of `resident` through the kit. One end-to-end test, `a_members_answer_moves_a_stop_short_through_flume_host`, commits a member's answer to a stop-short through flume host's `commit` ask, as the store's sync would bring it, and reads the store and status (`logic-is-tested-as-units-and-few-tests-run-the-binary`).

## Risks / Trade-offs

- [flume host ends between a move's act and its answer.] → At its next start the move is read again, and its record in the held state answers it done, with no act run again.
- [A dropped place's document stays while it records a move done.] → The record goes at the lead's next run once the store holds the move's answer, and the settle after it removes the document.
- [A move whose place the store holds live and no host holds stays unanswered, and the page shows it on its way.] → Only a place whose document went from every host while the store holds it live is so. Its `PlaceEnded`, once read, closes its questions.
- [Two waits of one stage for one reason, read in one second, are one question.] → The second reopens the first with its moves, under the same id. A move made on the first is answered already.
- [The cloud's store object takes a `retry` with words, which the schema cannot refuse.] → flume host answers it not done, naming why, and the page commits only what the question offers.
- [Each run of the lead reads the moves with no answer.] → It is one query of an indexed table, local to the host.
- [A move's act runs on the lead's run, so a `read` ask waits while a retry opens an agent.] → The terminal seam bounds each of its calls, and a member's move is a person's act, seldom more than one at a time.
- [Size.] → Near 2,300 changed lines in `crates/` and `site/`, tests included, the generated Rust aside: the schema, the fold and the guard near 450; each wait's question, its id and its moves near 300; the profile's tables, its moves with no answer and its wait near 250; the moves done through the acts and their record in the held state near 400; the lead near 150; the engine and seam scenarios near 600; the profile's and the lead's units and the end-to-end test near 250.

## Migration Plan

1. Before flume host takes the new package, an agent saves each host's `flume store --json`, which holds every place's launch, end, runs and ends.
2. Land the change. flume host restarts on the new package. The store's folder holds `QuestionAsked` events that version 1 no longer reads, so the store does not open, and the agent removes `stores/flume_local/` once, by hand.
3. The agent moves each place once, by hand, through one `commit` ask of flume host's socket for each: its `PlaceLaunched`, its `StageStarted` and `StageEnded` events, and its `PlaceEnded`, from the saved store. The lead then asks each place's questions again from its held state, each under a new id. No code moves a place.
4. Rollback is the revert of the change and the same move by hand back.

## The claims proposed to Boom

| Claim | Version | What it is |
|---|---|---|
| `each-wait-of-a-place-on-its-caller-is-one-question` | `082e3a2197d9` | New decision, binding flume: each move a place waits on its caller for is one question, a stall and a lost agent among them, keyed and named once. |
| `flume-host-does-a-members-move-once-while-its-question-takes-it` | `f2bc8bf3231f` | New invariant, binding flume: flume host does a member's move once, through the act its own command runs, only while its question takes it, and answers it once, done where its act ran, after a restart too. |
| `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold` | `a0309a1d1f29` | New version, binding boomdrive-cloud and flume: a member's move needs `boomdrive.rail.answer`, with the cloud's names of each permission. |

Each names `a-members-move-on-a-places-question-is-an-event-in-flumes-store` as its cause.
