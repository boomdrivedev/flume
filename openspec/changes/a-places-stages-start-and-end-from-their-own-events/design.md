# Design

## Context

See proposal.md for why. The code on main stands so, after the change `a-place-launches-runs-and-ends-from-its-own-events`:

- flume host's socket takes `commit` and `read` asks. Every command reaches flume's store through `served::SocketDrive`, and flume host through its open store (`resident::Opened`, `resident::Shut`). The core takes that drive in `Engine::new`.
- `flume_events::Places::admit` is the guard of a repeated commit. The LiveStore profile applies it in `commit` under a lock of its own, over the places that the batch names. The fake drive store applies it over every place it holds.
- A place's launch and its end are committed by the acts that make them. The document holds neither, and `flume_core::joined::Joined` joins them from the store at each read, through `flume_seams::held::document_of` and `read_document`.
- flume host's lead (`Engine::keep_drive`) still commits `StageChanged`, `QuestionAsked`, `QuestionAnswered` and `EndRecorded`, made by comparing each place's held state with the store (`drive::facts_between`).
- A start decides its number in `Engine::next_identity` (`start.rs`), writes the start in its claim's write, and then opens the agent (`Engine::open`). A resume of a hibernated start keeps that start's number.
- Every write of a place goes through `Engine::update`, which stamps the next state (`Engine::stamp`). The stamp's `record_ends` records each end that the state shows and has not recorded, once by its key. A stage's end key holds its stage, its start, its state and the answers its start took, so a second stop-short of one start is an end of its own.
- `World::seed` in the conformance suite commits a document's launch and end before it puts the document.

The claims this design rests on: `a-places-launch-and-end-are-facts-of-flumes-store-alone`, `each-place-is-a-state-machine-built-from-its-events`, `each-event-of-a-place-holds-its-own-facts`, `an-act-is-done-only-after-its-event-is-committed`, `each-leased-event-names-its-lease-and-each-act-runs-once`, `every-act-of-flume-is-safe-to-repeat`, `flume-confirms-an-outcome-only-once-it-acted-on-it`, `a-place-document-is-written-whole-by-compare-and-set`, `flume-keeps-its-held-state-on-its-host-outside-every-repository`, `each-stores-events-have-one-schema-and-one-generator`, `each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`, `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`, `each-agent-carries-an-identity-that-no-other-live-agent-carries`, `a-resume-goes-on-with-the-hibernating-stages-own-session`, `a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`, `a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`, `reads-go-through-the-resident`, `code-outside-a-profile-names-no-tool`, `a-profile-implements-its-seams-interface-and-nothing-of-the-core`, `a-tool-has-no-mode-that-only-its-tests-use`, `weir-residents-kit-makes-a-unit-test-the-easy-test` and `logic-is-tested-as-units-and-few-tests-run-the-binary`.

It changes the proposed `flume-host-brings-flumes-store-into-line-with-the-held-state`: the lead no longer makes a stage's change or an end. A new version of that claim, the decision `a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone`, and the invariant `a-read-document-gives-no-fact-of-flumes-store-before-its-join`, go to Boom as proposed claims. The event shape is the person's choice of 2026-12-03.

## Goals / Non-Goals

**Goals:**

- Each run of a stage and each end of a run are facts of flume's store alone, each committed by the act that makes it, and read from the store's tables.
- Two processes that read one end at once, flume host and a command's `flume settle`, commit it once.
- The four events of a place's simplest path share one naming: each time is named for its fact, and an end's word is its `outcome`.

**Non-Goals:**

- No stage's live state in the store. Waiting, starting, begun, stuck, hibernating and the rest stay the document's, with a stage's end's inner detail, its deliveries and its answers.
- No end of a submission, of a stall, or of a drop or a done in the store. Their deliveries name them by their keys, and a place's work's end is `PlaceEnded`.
- No machine that a place's events build, and no side effect as a child task of flume host.
- No transition code. An agent moves each live place once, by hand.
- No lease: each event's `lease` is null until planning gives one.

## Decisions

### Two events of a run, and one naming for the four

`StageStarted` holds `run_id`, `place`, `lease`, `stage`, `run` and `started_at`. `stage` is the stage's name, unique within its place, as a start's identity names it. `run` is the run's number within its stage, from 1. `StageEnded` holds `run_id`, `lease`, `end`, `outcome` and `ended_at`. It names its place only through its run. Both name `boomdrive.host.report`.

`shared.schema.json` gains `run_id`, a UUID version 7 in its hyphenated lower-case form, held by a pattern, and `outcome`, the five words `delivered`, `ended-short`, `finished`, `lost` and `never-begun`. It loses `stage_state`, which nothing else uses. `ended` keeps the four words of a place's end.

`PlaceLaunched`'s `at` becomes `launched_at`. `PlaceEnded`'s `word` becomes `outcome`, and its `at` becomes `ended_at`. `StageChanged` and `EndRecorded` leave version 1, with their examples. Version 1 changes in place, since nothing reads it yet. The generated Rust is weir's, written again from the schema.

The store's facts take the same names. `LaunchFacts::at` becomes `launched_at`, and `EndedFacts`'s `word` and `at` become `outcome` and `ended_at`. So `flume store --json` gives each fact under its event's name.

Not taken: keep `word` and `at` in the facts. The facts are the events' meaning in Rust, and one fact under two names would need a reader to know both.

### The store's facts of a place

`PlaceFacts` holds `id`, `lease`, `launch`, `ended`, `stages` and `questions`. `ends` leaves it with `EndFacts`. `StageFacts` holds `name` and `runs`. `RunFacts` holds `run_id`, `run`, `started_at` and `ends`. `RunEndFacts` holds `end`, `outcome` and `ended_at`. Stages come in order of their names, runs in order of their numbers, and ends in order of theirs.

The fold applies `StageStarted` to a place that stands. It makes the stage where none of the name stands, and pushes the run where its number is one past the stage's last. It applies `StageEnded` to the run its `run_id` names, and pushes the end where its number is one past the run's last. Any other run or end changes nothing. `Places` keeps each run's place and stage by its id, so an end finds its run.

`Event::place` gives none for a `StageEnded`.

### The guard holds each run and each end to its turn

`Places::admit` holds a run and an end as it holds a launch and an end of a place.

- A `StageStarted` of a place not held is refused, naming the place. One whose place, stage and run the store holds is a repeat, and drops out, whatever its `run_id`. One whose run is not one past the stage's last, or whose `run_id` the store holds of another run, is refused, naming the place, the stage and the run.
- A `StageEnded` whose `run_id` no held place holds is refused, naming the run. One whose run and end the store holds is a repeat, and drops out, whatever its outcome. One whose end is not one past the run's last is refused, naming the run and the end.

A refusal refuses the batch, and the store takes nothing of it. The guard runs over the batch's own events before each, as now, so one batch can start a run and end it.

The LiveStore profile reads, for its guard, the places that the batch names and the place of each run that a `StageEnded` names, by one query of `stage_starts` by `run_id`. The fake drive store gives the guard every place, as now.

Not taken: refuse an end that repeats a run's end with another outcome. The person's guard of 2026-12-03 keys an end by its run and its number alone. Two processes read one end from one agent, and their outcomes agree but for one pair: a start whose agent has not taken two prompts reads `never-begun` while its agent runs and `lost` once it stopped, so one process can read each. The store keeps the first committed, the join reads that outcome, and the next write puts the stage at it.

### The tables

The LiveStore profile's `stages` and `ends` tables go. `stage_starts` holds `run_id`, `place`, `stage`, `run` and `started_at`, unique by `run_id` and by `place`, `stage` and `run`. `stage_ends` holds `run_id`, `end`, `outcome` and `ended_at`, unique by `run_id` and `end`. The places table's `launched_at` and `ended_at` keep their columns, and `ended_word` becomes `ended_outcome`.

`StageStarted`'s materializer inserts a row where its place stands and its run is one past the count of the stage's runs, and does nothing on a conflict. `StageEnded`'s inserts a row where its run stands and its end is one past the count of the run's ends. So the tables take the same steps as the fold (`each-event-of-a-place-holds-its-own-facts`). `places` and `place` read the runs and their ends with the place.

### A start commits its run before its agent opens

The start's claim, in `Engine::claim`'s write, commits `StageStarted` as its last step before it answers the claim, and only for a fresh run: a resume of a hibernated start goes on with that start, and commits nothing. The claim commits the run before it changes the stage, once it knows the run's number and that the start does not wait for room. Where the store refuses, the claim writes no start and opens nothing. It writes the stage waiting to start, with its words and its carry kept and `current` at it, as a wait for room keeps them, and answers `Start::Unrecorded` with the store's words, which flume's log keeps too. A stage that already waited for room keeps its wait. So the claim holds the refusal for every caller: a launch, a standing role, a fix round, a statechart session, a retry and a settle. Each caller may drop the answer, and the next settle's start of what waits for room claims the stage again. A retry's words, and a fix round's, reach the agent that the next settle opens. This is a request, committed before flume acts (`an-act-is-done-only-after-its-event-is-committed`).

`run_id` is made where the run's number is decided: `uuid::Builder::from_unix_timestamp_millis` of the host's clock and ten bytes of a digest of the host's source of secrets, as `Engine::new_id` makes a trace's id. So it is a UUID version 7 through the maintained crate, and the fakes give fixed ids. `flume-core` takes `uuid` at the major version that `flume` takes.

`Engine::next_identity` numbers a fresh run one past the stage's last start in the held document, the number of its `start`, or 0 where it has none, and no longer from the stage's count of starts. The two agree today. With the count now the store's, a run committed whose write did not land, by a moved version or a crash, would lift the count. Numbered from the document, the next try commits that run again, as a repeat, and takes its first `run_id`.

Not taken: commit the run after the claim's write lands. The document would hold a start that the store does not, and a refused commit would leave a start written with no agent to open. Not taken: commit before the claim's read. A start that then waits for room would commit a run that never opens. Not taken: write nothing on a refused commit. Five callers move the stage before they start it and drop the start's answer, so the stage would stand where no settle starts it and status reads no wait. Not taken: write the stage refused with the store's words. The place would then wait on its caller for a fault of flume's own store, which the next settle can mend.

### The write that records an end commits it first

`record_ends` answers the ends it recorded. For each new end of a stage whose outcome is one of the five, the stamp builds `StageEnded`: its `run_id` the store's run of the stage and the start's number, read with one `place` of the drive; its `end` one past the ends of that stage and start that the held state records with one of the five outcomes; its `outcome` the stage's state; and its `ended_at` the stamp's time. It commits them in one batch before the write. Where the store refuses, or holds no run of the stage and number, the stamp answers the store's words, and `Engine::update` writes nothing and answers none, as for a write it could not land. The stage then stands as it stood in the document, and the next settle reads the end again (`flume-confirms-an-outcome-only-once-it-acted-on-it`). A stuck end commits nothing: stuck is not an end of a run (`a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`).

The end's number comes from the held state, which the write's compare-and-set keeps whole (`a-place-document-is-written-whole-by-compare-and-set`). Two processes that read one end at once both read the same recorded ends, so both name the same run and the same number, and the guard takes the second as a repeat. A process whose write then finds the version moved reads again, and finds the end recorded, or names the same number again. A number counted from the store's ends would name a second end where one process reads after the other's commit and before its write.

Not taken: commit the end after the write lands, so the compare-and-set alone picks one writer. The end would be written before its event, against `an-act-is-done-only-after-its-event-is-committed`, and a crash between the two would lose the event. Not taken: a run's id held in the document. The store holds it, and no fact lives in both.

### The document and the join split a stage's runs

`HeldDocument::of` takes out each stage's `starts`, and the `state` and `read_at` of each end of a stage whose state is one of the five, beside the launch's facts and the place's end that it takes out now. A stuck end keeps its state and time in the document. The start's record stays the document's whole: its number, identity and time name the agent's session, which each settle reads.

A read document is a type of its own, `flume_seams::held::HeldDocument`, and no held state. It holds the document as it is kept, so each fact of the store's is absent from it, not blank: no count of a stage's starts, no outcome or time of a run's end, and no name, branch, base, repository, spelling of the kind, launch time or end of the place. `read_document` gives one, and the store seam's `read` and `read_every` give one with its version, as `HeldRead`. It gives its trace, by which the join finds the store's place, and each end of a run it holds as `RunEndRead`: the end's stage and start, and no outcome and no time. Only `HeldDocument::joined` gives a held state, filled from a `Filling`, which holds what the join read from the store: the launch's facts, why the work is over, each stage's count of runs, and the outcome and time of each end of a run, in the document's order. So a reader that has not joined reads no outcome at all (`a-read-document-gives-no-fact-of-flumes-store-before-its-join`). Both profiles of the store seam give the document: the state directory's as its file holds it, and the fake's as `HeldDocument::of` gives it of the state it holds. The fake keeps its whole state for a scenario's checks, by `held` and `versioned`, beside the seam.

`Joined` is the core's store and no profile of the store seam: the engine holds it, its `read` and `read_every` give held states, joined, and it hands each write and each host's document to the profile. It reads the store's place as now, and counts each stage's runs of its name. It walks the document's ends of runs in order, and pairs each with the next end of the store's run of that stage and start, taking its state from the end's outcome and its `read_at` from `ended_at`. A document that holds such an end with no end of the store's to pair reads as no place, as an over place with no end does, and so does a document that `joined` refuses.

Not taken: read the document back as a held state with a blank in each fact: a count of 0, the word `delivered` and a time of 0. A reader that skipped the join would read an outcome the run never had. Not taken: take the start's number and time out of the document too. They are the agent's identity, which the terminal, the hooks and the agent seam read, and the store's run gives status its count alone.

### The lead makes only questions

`facts_between` makes `QuestionAsked` and `QuestionAnswered` alone. `facts_of_held` gives a place's launch, its end and its questions, and no stage: a held state holds no run's id. `end_facts` and the stage's arms go. `keep_drive` runs as now. The conformance suite's `facts_of_status` gives each stage with its runs from status: a run for each start, and each run's ends from status's ends of its stage and start whose state is one of the five, in order. Its `agreeing` clears each `run_id`, `started_at` and `ended_at` beside the times it clears now.

### Seeding a document's runs

`World::seed`, and the core's test helper `tests::seeded`, commit a document's runs and their ends before they put it, each where the store lacks it: for each stage, its runs from 1 to the most of its count of starts, its start's number and the starts its ends name, each under an id that `drive::run_id_of` makes of its place, stage and number, as it makes a start's of the host's secret; then each end of a run whose state is one of the five, numbered in order within its run, naming the run the store holds. So every scenario that puts a document directly reads it as a place. `drive::started_of`, `drive::stage_ended_of` and `drive::run_id_of` serve the acts and the seeding alike, so the core's library holds no item that only tests use (`a-tool-has-no-mode-that-only-its-tests-use`).

### The tests

The units of the LiveStore profile run through weir-resident's kit: `the_tables_give_what_the_events_mean` over the new examples, and `a_repeated_end_of_a_run_commits_nothing`. The fold, the guard, the document's form and the join are units over values and the fakes. The drive store seam's scenarios hold a run and its end read back, a run and an end committed twice, and a run skipped and an end of no run refused, over the fake and the profile. The engine's scenarios over the fakes hold each act's commit and its order against the fake drive store's, the fake store's and the fake terminal's logs, and two settles of one end, the second run through the fake store's `before_next_write`. The end-to-end test `a_place_launches_and_ends_from_its_own_events` grows to a stage's start and end.

## Risks / Trade-offs

- [A run committed whose start's write did not land lifts the stage's count in status by one.] → The next start of the stage takes that run again as a repeat, so the count and the starts agree once it lands.
- [An end the store refuses holds the stage where it stood in the document.] → The next settle reads the end again and commits it. While flume's store is shut, no place reads at all.
- [Each write that records a run's end reads the store's place once.] → Only a write with a new end of a run reads it, and the read is local.
- [The start's commit runs under the host's room lock, so every other start on the host waits for one ask of flume host's socket.] → The commit must come before the claim's write, which the lock keeps whole so two settles never start past the bound, and after the claim reads its room, so a start that waits for room commits no run. The ask is local, and a refused one returns at once.
- [A live place on a host reads as no place until its runs and their ends are in the store.] → The migration plan moves each one by hand, once.
- [Size.] → Near 2,100 changed lines in `crates/` and `site/`, tests included, the generated Rust aside. The schema, the fold, the guard and the tables near 600; the lead, its scenarios and status's agreement on runs near 400; the document's form, its type, the store seam's read of it and the join near 450; the acts and their scenarios near 400; the seeding of a document's runs near 100; the renames near 150. It is past the outline's 1,300 by the renames, the profile's lookup of a run's place, the document's form and its type, which the outline counts under the join, and the seeding, which it does not count.

## Migration Plan

1. Before flume host takes the new package, an agent saves each host's `flume store --json`, which holds every place's launch and end.
2. Land the change. flume host restarts on the new package. The store's folder holds events that version 1 no longer reads, so the store does not open, and the agent removes `stores/flume_local/` once, by hand.
3. The agent moves each place once, by hand, through one `commit` ask of flume host's socket for each: its `PlaceLaunched` and its `PlaceEnded` from the saved store, under the new names; then, from its document's file, which still holds each stage's count of starts and each end whole, a `StageStarted` of each run with a new id, and a `StageEnded` of each end whose state is one of the five, numbered in order. No code moves a place.
4. Rollback is the revert of the change and a move by hand back: the old code reads a stage's starts and its ends from the document, and a document written since holds neither.
