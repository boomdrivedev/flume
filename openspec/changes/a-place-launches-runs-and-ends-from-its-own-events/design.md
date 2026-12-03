# Design

## Context

See proposal.md for why. The code on main stands so, after the change `every-flume-command-reaches-the-store-through-flume-host`:

- flume host alone opens flume's store, `flume_local`, through weir-resident at `4ab932db`, in `resident::DriveLead`, which holds the open store until flume host stops. Its lead (`Engine::keep_drive`) reads every held document, builds what the store should hold of each place (`drive::facts_of_held`), and commits the events between that and the store's places (`drive::events_between`): `PlaceLaunched`, `PlacePhaseChanged`, `PlaceRemoved`, `StageChanged`, `QuestionAsked`, `QuestionAnswered` and `EndRecorded`.
- Every command that builds the core reaches flume host on its socket first. The socket takes `status`, `subscribe`, `settle` and `read`, which runs the lead and answers every place.
- The core reads and writes a place's held state through the store seam (`flume_seams::Store`), whose profile is the state directory (`profiles::store::state_dir`), and every act is a read, a decide and a write at the version read (`Engine::update`, `Engine::create`). The core reaches the drive store seam (`flume_seams::DriveStore`) only through `keep_drive`'s argument.
- The fold (`flume_events::Places`) and the LiveStore profile's tables give `PlaceFacts`: a place's launch, its phase with why its work is over and its commit, its stages, questions and ends.
- The acts that make a place's launch and end: `Engine::create`, which the launch calls before the place seam makes the worktree; the launch's refused make, which removes the document; a settle's undo of a launch whose launching command is gone, in `settle.rs`, which removes what was made and the document; `Engine::give_up` for a drop or a done, which ends the agent and then calls `Engine::over`; a landing, in `submit.rs` at `over` and at a verdict read landed; and a role's run that is done, in `settle.rs` and `chart.rs`.

The claims this design rests on: `flume-keeps-its-held-state-on-its-host-outside-every-repository`, `an-act-is-done-only-after-its-event-is-committed`, `each-leased-event-names-its-lease-and-each-act-runs-once`, `every-act-of-flume-is-safe-to-repeat`, `a-launch-makes-one-place-whole-or-leaves-nothing`, `a-drop-or-a-done-makes-the-work-over`, `a-landed-submission-makes-the-work-over-and-flume-tidies-the-place-itself`, `flume-confirms-an-outcome-only-once-it-acted-on-it`, `a-place-document-is-written-whole-by-compare-and-set`, `no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name`, `each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`, `each-command-of-flume-asks-flume-host`, `a-residents-core-stays-synchronous-behind-a-tokio-edge`, `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`, `a-profile-implements-its-seams-interface-and-nothing-of-the-core`, `a-tool-has-no-mode-that-only-its-tests-use`, `weir-residents-kit-makes-a-unit-test-the-easy-test` and `logic-is-tested-as-units-and-few-tests-run-the-binary`. It rests on the person's ruling of 2026-12-01, held in the proposed `each-place-is-a-state-machine-built-from-its-events` and `each-event-of-a-place-holds-its-own-facts`.

It changes the proposed `flume-host-brings-flumes-store-into-line-with-the-held-state`: the lead no longer makes a place's launch, its phase or its removal. A new version of that claim, and a decision for the split of a place between its document and the store, go to Boom as proposed claims.

It departs from the proposed `a-write-commits-its-places-events-through-flume-host-at-the-base-it-read`, under which each write compares the store's place with its held state and commits what differs. That is a comparison of two copies of a place, which the person's ruling rules out. The planner's answer of 2026-12-02 has each act commit the event of its own fact, and keeps the lead for the other events. The guard of decision 2 keeps two processes from committing one fact twice, which was that claim's reason.

## Goals / Non-Goals

**Goals:**

- A place's launch and its end are facts of flume's store alone, each committed by the act that makes it, and read from the store's tables.
- Every process reaches the store through one drive: a command over flume host's socket, flume host through its open store.
- A commit that repeats a fact commits nothing, so each act is safe to repeat across processes and retries.

**Non-Goals:**

- No `StageStarted` or `StageEnded`. A stage's starts and its ends stay in the document, and the lead keeps making `StageChanged`, `QuestionAsked`, `QuestionAnswered` and `EndRecorded` as now. The second change moves the stages.
- No machine that a place's events build, and no side effect as a child task of flume host: the acts stay in the processes that run them, as now.
- No upgrade code. An agent moves each live place once, by hand.
- No change to status's answer, the list, a place's line or the inbox.
- No lease: no place runs under one yet, so each event's `lease` is null until planning gives one.

## Decisions

### 1. Two events of a place's launch and end

`PlaceLaunched` holds `place`, `lease`, `name`, `kind`, `repository`, `branch`, `base` and `at`. `kind` is the kind's identity as its source spells it, `<source>/<name>@<version>`, and `at` the launch's time. Its other fields leave it: the kind's version, whether it lands, its stream, its mark, and its stages by name are the kind's or the launch's inner facts, which the document keeps (`each-event-of-a-place-holds-its-own-facts`).

`PlaceEnded` holds `place`, `lease`, `word`, `commit` and `at`. `word` is `landed`, `dropped`, `done` or `refused`, and `shared.schema.json`'s `over` becomes `ended` with those four. `commit` is the landed commit, and null for the other words. `at` is when flume read or took the end.

`PlacePhaseChanged` and `PlaceRemoved` leave version 1, with their materializers, their arms of the fold and their examples. A place's phase is the document's: making, live, over, gone or tidied are flume's inner states. The store keeps a place after its document goes, and its end says why it ended.

`PlaceFacts` holds `launch` (`name`, `kind`, `repository`, `branch`, `base`, `at`), `ended` (`word`, `commit`, `at`, or none), and the stages, questions and ends as now, with no phase. The fold makes a place at its first `PlaceLaunched` and keeps it, and sets its end at its first `PlaceEnded`. A stage enters the facts at its first `StageChanged`, at the index past the last, as a statechart place's stages do now. The places table holds the launch's columns and `ended_word`, `ended_commit` and `ended_at`, and the profile's `places` gives a place whose document is gone.

Not taken: keep the version, the stream and the mark in `PlaceLaunched` for the cloud. No reader of the store takes them yet, and the person's approved event holds the seven facts and the lease.

### 2. The guard of a repeated commit

`flume_events::Places::admit` takes a batch of events and the places that the store holds of the places they name, and answers the events to commit, or a refusal naming the place. A `PlaceLaunched` of a place held with the same facts, its `at` aside, and a `PlaceEnded` of a place ended with the same word and commit, are repeats, and drop out. A `PlaceLaunched` that differs, a `PlaceEnded` that differs from the end held, and a `PlaceEnded` of a place not held refuse the batch. Every other event passes, as now (`every-act-of-flume-is-safe-to-repeat`).

The LiveStore profile applies it in `commit`: under a lock of its own, it reads the places that the batch names from its tables, takes the guard's answer, and commits what passes. So two commits at once, from flume host's own core and from a socket's ask, never take one fact twice. The fake drive store applies the same guard. `DriveStore::commit` answers how many events the store took.

Not taken: a guard in the commit ask alone. flume host's own settles commit through the open store, not the socket, and need it as much. Not taken: a guard keyed on a request's id. No event carries one, and each fact has its own identity: a place launches once and ends once.

### 3. Every process reaches the store through one drive

`DriveStore` gains `place(id)`, one place's facts or none. The core takes a drive: `Engine::new` takes it, and `Engine::with_drive` replaces it. Each command's core takes `served::SocketDrive`, which answers `places` by a `read` ask of its `places`, `place` by a `read` ask that names the place, and `commit` by a `commit` ask. Neither read runs the lead, since the core reads every place at many sites, the launch, the pool's rooms, the inbox and the agents' hooks among them, and the join needs only the launch and the end, which the acts commit themselves. The lead runs at a change and at `flume store` alone. Its id is `flume_local`, the store of the host's one drive.

flume host takes its lock `host.lock`, opens its store, and only then binds its socket, so no ask reaches it before its store is open. A store that does not open refuses flume host's start, naming why, with no socket bound, and the host's service manager starts it again (`flume-host-opens-its-store-before-it-binds-its-socket`, `one-resident-per-tool`, `the-service-manager-starts-each-resident`). flume host keeps its open store in one slot, `resident::Opened`, which `DriveLead` fills when the store opens at flume host's start and empties at its end. Each core that flume host builds, for its watch's settles, its status reads, its settle asks and its lead, takes the slot's store with `with_drive`, or `resident::Shut` while the store is not open, which refuses each read and commit with the words that the store is not open and why. `profiles::core` builds the socket's drive for every core, and flume host replaces it.

Not taken: a socket bound before the store opens, its asks refused until the lead opens it. A launch commits its place through flume host before it makes anything, so each command that reached a flume host just started would be refused, and a command never retries a refusal. Not taken: flume host reaching its own socket. Its lead's run reads every place through its core, and the `read` ask that runs the lead would wait on that run. Not taken: a drive that the core makes on its own where none is given. Only a test would use it.

### 4. flume host's socket answers `commit`, and `read` names a place

`served::Ask::Read` takes an optional `place` and a flag, `places`. With a place, flume host reads that place from the open store on `Tasks::core`, with no run of the lead, and answers `{"place": <facts>}`, or `{"place": null}` where the store does not hold it. With `places`, it reads every place from the open store on `Tasks::core`, with no run of the lead, and answers `{"places": [...]}`. With neither, it is answered as now: the lead's run, then the store's document, which `flume store` asks.

`served::Ask::Commit { events }` takes the events written whole, `{"name", "args"}`, as `Event` reads them. flume host commits them through the open store on `Tasks::core` and answers `{"committed": <n>}`, or one `error` line with the store's words. It does not wait on the lead. `PROTOCOL` moves to 3, since an ask was added.

The trait `Drives` gains `places`, `place` and `commit`, which `CoreReads` answers from the slot.

### 5. The document and the store split the place

The document no longer holds `place.name`, `place.branch`, `place.base`, `place.address`, `place.kind_from.identity.spelled`, `trace.from`, and the `over` of a phase that is over, gone or tidied. Every other field of the held state stays the document's, the phase's word and `kept` among them, and each end, the submission's verdict and each stage as now. The store holds the facts that left, in `PlaceLaunched` and `PlaceEnded`. No fact lives in both.

`flume_seams::held::document_of` gives a held state's JSON with those paths taken out, and `held::read_document` reads a document back, a blank in each path it lacks. The state directory's profile writes and reads its documents through them. The fake store keeps each state as it is given, and the store seam's scenarios compare the document's form of what was written and what was read.

`flume_core::joined::Joined` is the store that the core reads through. It wraps the store seam's profile and the core's drive. A read of one place reads its document and the store's place by the document's trace, and fills each blank from the store: the name, branch, base and repository from the launch, the spelling of the kind's identity where the document has `kind_from`, the trace's `from` from the launch's `at`, and the phase's `over` from the end. A read of every place reads `places` once and joins each document by its trace. A document with no trace, one whose place the store holds no launch of, and one whose phase is over while the store holds no end of the place, read as no place. A write, the place's folder, its made lines and the host's own documents pass to the profile as they are. `Engine::new` wraps the store it is given, so every read of the core is joined, and no other code changes.

Not taken: take those fields out of `HeldState`'s types. Every reader of a place's name, branch, base, phase or end would change, and the joined state is the same place either way. Not taken: skip them in `HeldState`'s own serde. Status's answers write `Phase`, and `Over` has no blank. Not taken: join in the state directory's profile. The fakes would need a join of their own, and the core would hold no one owner of the split.

### 6. Each act commits the event of the fact it makes

`drive::launched_of(&HeldState)` and `drive::ended_of(&HeldState, word, commit, at)` build the two events from a joined state with a trace. `Engine::commit_end` commits a place's end, or answers the store's words.

- `Engine::create` names the trace, commits `PlaceLaunched`, then writes the first document. Where the store refuses, it writes nothing and answers the store's words. Where the first write finds a document standing, it commits `PlaceEnded` `refused`. It answers `Result<u64, String>`, and the launch refuses with its words. This is a request, committed before flume acts (`an-act-is-done-only-after-its-event-is-committed`).
- Every path that undoes a launch commits `PlaceEnded` `refused`, then removes the document, so no launch leaves a place the store reads as live (`a-launch-makes-one-place-whole-or-leaves-nothing`): the launch's refused make, of a worktree, a standing role's checkouts or a base place's branch, and a settle's undo of a launch whose launching command is gone. The undo commits before it removes anything, and where the store refuses, it removes nothing, and the next settle undoes it again.
- `Engine::give_up` reads whether the live agent is quiet before it commits, and refuses one not quiet and not forced as now. It then commits `PlaceEnded` with its word, ends the agent, and calls `over`. A drop that the store refuses ends no agent.
- `Engine::over` commits the end inside its write, before it writes the phase over, and writes nothing where the store refuses. A drop's second commit there is a repeat, which the guard drops.
- A verdict read landed commits `landed` with its commit before the write that makes the place over. A role's run read done, in `settle.rs` and `chart.rs`, commits `done` before its write. Where the store refuses, the write keeps the place live and confirms nothing, so the merge queue gives the outcome again and the next settle reads it again (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

Each commit runs inside the act's read-decide-write. A write that finds the version moved reads and decides again, and its second commit of the same fact is a repeat. Each event names `lease: null` (`each-leased-event-names-its-lease-and-each-act-runs-once`).

### 7. The lead brings stages, questions and ends into line

`events_between` makes events only for a place that both the store and the held state give: one `StageChanged` for each stage that differs, and the questions, answers and ends as now. It makes no `PlaceLaunched`, no phase and no removal, and nothing for a place on one side only. `takes_back` goes, since no event takes a fact back now. `held_places` follows the document whose phase is furthest on, read from the held state. `facts_of_held` gives the new launch and end. The conformance suite's `facts_of_status` gives them from status, and its `agreeing` clears their times, so its scenarios and the walkthroughs hold status and the store alike; only tests read them, so the core's library holds neither.

### 8. The tests

The units of the socket's asks and of the LiveStore profile run through weir-resident's kit. The guard, the document's form and the join are units over values and the fakes. The engine's scenarios over the fakes hold each act's commit and its order against the fake store's and the fake place's logs. A scenario or a test that put a document in the fake store with no launch commits that place's launch, and its end where it is over, to the world's fake drive store first, through `World::seed`. One end-to-end test runs the path through the binary: `a_place_launches_and_ends_from_its_own_events`. flume host's start runs in the kit through `resident::serves`, which `resident::host` calls: `a_commit_asked_at_once_after_flume_host_serves` asks a commit as soon as it serves, and `a_store_that_does_not_open_refuses_flume_hosts_start` holds the store's folder first.

## Risks / Trade-offs

- [While flume's store does not open, flume host does not serve, and every command is refused as where no flume host runs.] → flume host's start says why, and the host's service manager starts it again. This is what the store as the truth means.
- [A live place on a host reads as no place until its launch is in the store.] → The migration plan moves each one by hand, once.
- [A request committed, then its act stopped by a crash, leaves the store's end ahead of the document.] → The document's phase stays live, so the place reads live. A repeat of the act commits nothing and acts.
- [A launch committed and then stopped before its first document leaves a launched place with no document and no end.] → Nothing reads it as a place. The second change's machine reads it from the store.
- [The lead can no longer take a stage, a question or an end back.] → No act takes one back. A place whose held state lost one keeps it in the store, and the lead says nothing of it.
- [Each read of a place in a command is one ask of flume host.] → The asks are local, and a read of one place or of every place runs no lead.
- [Size.] → Near 2,300 changed lines in `crates/`, tests included, the generated Rust aside: about 1,400 added and 900 removed. The schema, its fold and the tables near 850; the lead and its scenarios near 500; the socket, the drives and flume host's slot near 350; the document's form and the join near 350; the acts and their scenarios near 300. The fixtures' seeding and `Engine::new`'s callers add near 100.

## Migration Plan

1. Land the change. flume host restarts on the new package. Where the store's folder holds events that version 1 no longer has, the store does not open, and an agent removes `stores/flume_local/` once, by hand.
2. An agent moves each live place once, by hand: for each document in flume's state folder, it sends flume host's socket one `commit` ask with the place's `PlaceLaunched`, and its `PlaceEnded` where its work is over, from the facts the document still holds. A document with no trace gets one first. No code moves a place.
3. Rollback is the revert of the change and a move by hand back: a document written since holds none of the facts, and the old code reads them from the document.
