# Design

## Context

See proposal.md for why. The cloud's side is its change `a-member-asks-a-live-control-from-the-page`, which commits `LiveControlAsked` from the page and reads `LiveControlAnswered` back. This change makes flume host do each control and answer it.

The code on the base stands so:

- Version 1 of the schema holds `LiveControlAsked` (`id`, `control`, `at`; `control` one act of five, tagged by `act`) and `LiveControlAnswered` (`id`, `done`, `words`, `host`, `at`). Neither names a lease. A control's `id` is a launch's id as planning gives it, so it does not sort by time.
- The LiveStore profile (`crates/flume/src/profiles/drive/livestore.rs`) folds both into one `controls` row per id: a second answer overwrites the first. `Places::admit`, the guard of a repeated commit, passes both events. Nothing reads the controls.
- A member's moves are the pattern this change follows. `DriveStore::unanswered` gives the moves with no answer, `LiveStoreDrive::follow_moves` gives weir-resident's wait on them, and the lead (`resident::lead`) runs `Keeps::moves` at each acting run, which runs `Engine::answer_moves` for each open store (`crates/flume-core/src/question_moves.rs`). The act records the move in the place's `done_moves`, and that record decides the answer.
- A place's stream is `PlaceRecord::stream`, a `StreamHeld` of a name and a `StreamFrom`, chosen once by `Engine::stream_of` at the launch. The queue (`Engine::queue` in `room.rs`) counts each live agent against its place's stream as the document holds it now. A start's record keeps the terminal and the session the agent opened in. `host.streams()` gives each stream the host runs, `default` among them.
- `Engine::priority` sets a live place's priority in one compare-and-set write, after it commits `PlacePriorityChanged` where the store speaks version 3.
- The host's own documents (`HostKey`, `HostDocument` in `crates/flume-seams/src/store.rs`) are written whole by compare-and-set on a version, one key each: an account, an intent, the watch, a drive's notes.
- The offers bolt, `bolt/a-machine-takes-the-work-the-cloud-offers`, adds `LiveStoreDrive::logged(names, settled)`, which reads named events of every writer from the store's log, in settled order up to the upstream head or from the whole log, and version 5's `LaunchDeclined`. Neither is on this change's base, `bolt/a-machine-does-each-live-control`.

This design relies on these claims: `a-live-control-is-the-clouds-on-every-host`, `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold`, `a-store-has-one-audience-and-a-share-is-a-drive-or-an-item`, `an-act-is-done-only-after-its-event-is-committed`, `each-leased-event-names-its-lease-and-each-act-runs-once`, `every-act-of-flume-is-safe-to-repeat`, `a-place-document-is-written-whole-by-compare-and-set`, `a-members-move-on-a-places-question-is-an-event-in-flumes-store`, `flume-host-does-a-members-move-once-while-its-question-takes-it`, `a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`, `a-test-brings-a-members-event-into-a-store-as-its-sync-does`, `a-reader-keeps-its-own-position`, `flume-host-brings-flumes-store-into-line-with-the-held-state`, `each-place-runs-in-one-stream-that-the-host-declares`, `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`, `each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened`, `an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place`, `an-intents-agents-keep-to-one-account-for-each-program-while-it-is-usable`, `flumes-store-records-each-wait-for-room-and-each-priority`, `flume-commits-version-three-of-its-store-only-where-the-store-speaks-it`, `each-event-of-a-place-holds-its-own-facts`, `the-cloud-leads-each-stores-schema`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`, `reads-go-through-the-resident`, `code-outside-a-profile-names-no-tool` and `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`.

It departs from `a-launch-fixes-what-its-place-runs`, which holds that nothing after the launch changes a place's stream. A live control's move is one of the controls that the cloud owns on each host (`a-live-control-is-the-clouds-on-every-host`), and version 1's schema holds it. So the two accepted claims disagree, and this design reconciles them: a move changes the place's stream as a change of priority changes its priority, and nothing else of the launch. This change proposes a new version of `a-launch-fixes-what-its-place-runs` that says so. The agent that runs keeps to `each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened`.

## Goals / Non-Goals

**Goals:**

- Each live control in a store that flume host serves is done once by the host or hosts it holds for, and answered once by each of them, after a restart and a refused answer alike.
- A paused stream starts no agent of its drive's places, a draining stream takes no new place of its drive, and a resume ends both.
- A reprioritise sets a place's priority as `flume priority` does, and a move gives a place a new stream for its later agents.
- The store gives each control with each host's answer, and a place's stream now, so the page reads what each host did.

**Non-Goals:**

- No new event and no new version of the schema. The cloud speaks version 1 already.
- A pause or a drain of a whole host, and a move of an agent to another account, are no act of version 1's, and stay out.
- An offer's decline for a draining stream. The offers bolt declines what a host lacks, and a drain is one more lack once both bolts stand on one branch.
- A command of flume's that asks a live control. A live control is the cloud's, and a person at the host has `flume priority` already.

## Decisions

### Which host does a control, and how many answers it takes

A control of a stream holds for the stream on each host that serves the store's drive, and each such host does it and answers it under its own id for the drive. A control of a place is done by the one host that holds the place's document, and answered once. So a control of a stream takes one answer from each host, and a control of a place takes one answer. A host reads a stream's control as its own to do while the store holds no answer of it under the host's id, and a place's control while the store holds no answer of it at all.

A host that runs no stream of the name answers the control not done, naming the stream, so the page sees every host's reading. A host leaves a place's control unanswered where the store holds the place live and the host holds no document of it, as it leaves a move. Any host answers not done a control of a place whose work is over. A control of a place the store does not hold is the store's error, said once while it stands, as a move's is.

- Not taken: one answer for each control, the first host's. A stream served by three hosts would be paused on one of them alone, and the page could not tell which.
- Not taken: every host answers every control, a place's too. Each host that does not hold the place adds an answer that says nothing.

### A stream's control holds for its drive's places alone

A pause or a drain asked in the store of a drive holds for that drive's places in the stream, and for no other drive's. A host can serve drives of several accounts, and a stream such as `default` can run places of more than one drive. A member's permission, `boomdrive.hosts.manage`, is held in the account of the drive, and a store has one audience (`a-store-has-one-audience-and-a-share-is-a-drive-or-an-item`). So a member of one drive never holds another drive's work.

- Not taken: a control holds the whole stream on the host. A member of one account could pause the places of another account's drive.

### Pause, drain and resume are two marks

Each stream of a host holds, for each drive, two marks: paused and draining. `pause` sets paused, `drain` sets draining, and each leaves the other as it stands. `resume` clears both. A control that finds its mark as it asks is done, its words saying that nothing changed, and the mark keeps its first control and time.

A pause holds each agent's start of the drive's places in the stream. The stage waits for room, and its want of room names the pause (`RoomWanted::Paused`, tagged `paused`, with the stream, the drive and the control). The queue passes over it without holding the host's or the stream's room, as it passes over a stage whose stream has no room. Agents that run go on, since flume ends no agent that is not quiet (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`). A command stage takes no room of agents, and a pause does not hold it. An answer sent to an agent kept open for it starts nothing, and a pause does not hold it.

A drain refuses each launch of a place of the drive into the stream, naming the stream and the control, with nothing made: `Engine::stream_of` reads the marks once it has the stream, beside its refusal of a stream the host does not declare. The places in the stream run on to their end.

- Not taken: one state of three, the newest control's. A pause of a draining stream would take its drain away, and a resume would be the only way back to a drain.
- Not taken: a drain ends the agents that run. flume never ends an agent that is not quiet.
- Not taken: a pause holds a command stage. A stream is a share of the host's agents, and a command stage is none.

### The marks and the records live in a host document of the drive's controls

`HostKey::Controls { drive }` keys `HostDocument::Controls(DriveControls)`: for each stream, its marks, each with the control's id and the time flume host did it; and `done`, each control of a stream that this host did and whose answer the store does not yet hold, with the act's words. The store profile writes it at `controls/<drive>.json`, beside the other documents of the host. A stream's control is done by one compare-and-set write of it that sets the mark and records the control together.

The queue and status read the document of each drive whose places stand on the host, so a settle needs no read of a drive's store to know its pauses.

- Not taken: a fold of the store's controls at each read of the queue. Each settle would read each drive's log, and a store that cannot be read would leave the queue with no answer.

### The act records the control, and the record decides the answer

Each act records its control in the write that changes what the control asks, as a move's act does (`flume-host-does-a-members-move-once-while-its-question-takes-it`):

- a stream's control, in the write of the drive's controls document above;
- a reprioritise, in the write of the place's document that sets its priority, through `Engine::priority` given the control;
- a move, in the write of the place's document that sets its stream.

Each act is one write, so a record has one state: a control recorded is done. The act records the control also where it changes nothing, such as a priority already at the value asked. A recorded control is answered done with the record's words and is never done again, after a restart too. Without the record, a pause whose answer the store refused and a resume done after it would leave the stream paused once the pause ran again.

A place's document holds its records in `done_controls`, beside `done_moves`, each with the control's id and the act's words. A record goes once the store holds this host's answer of the control, at the next run. The tidy keeps a document that records a control, as it keeps one that records a move.

### flume host reads the controls in the store's settled order

Two controls of one stream must be done in the order the cloud took them. The control's id does not sort by time, and its `at` is the clock of the member's device. So the profile reads the controls from the store's log, of every writer, in settled order: up to the upstream head where the store has a backend, so only those the cloud confirmed, and the whole log where it has none. It reads the answers from the whole log, so the host's own answers that wait for the cloud to confirm them count, and the host does not do a control again before the cloud confirms its answer.

The read is `LiveStoreDrive::logged(names, settled)`, as the offers bolt writes it. This change adds the same function on its own base. Where both bolts stand on one branch, the branch keeps one `logged`, and deliveries' read keeps its own filter of the host's events.

`Controls::of(asks, answers)` in `crates/flume-events/src/places.rs` folds the events into each control with its act, its time and its answers by host, in the order of the asks. `DriveStore::controls` gives them as `ControlFacts`, and the fake drive store gives them from its log in commit order.

- Not taken: the order of the controls' ids. Planning's launch ids, which a control's id takes the form of, do not sort by time.
- Not taken: the order of `at`. Two members' devices do not share a clock.

### The tables, the guard and the place's stream now

The profile's `controls` table holds each ask by its id, with its act as JSON, its stream, its place, its priority and its time. A new table, `control_answers`, holds each answer by the control and the host, the host as its id or the empty text for none, with `done`, `words` and `at`. Each answer is a row of its own, and a second answer of one host changes nothing.

A move answered done is the store's record of a place's new stream. The `places` table gains `stream_now`, which the materializer of `LiveControlAnswered` sets, where the answer is done and the control is a move, to the move's stream, for the move's place. The fold gives `PlaceFacts::stream`, the place's stream now: its newest done move's, else its launch's. The facts of the held state give it from `place.stream`, so status and the store agree.

The guard, `Controls::admit`, holds each `LiveControlAnswered` of a commit against the controls of the store's whole log: an answer of a control the store does not hold is refused, naming the control; an answer of a stream's control that the host has answered, and an answer of a place's control that any host has answered, commit nothing. The profile runs it under its lock, beside `Places::admit`.

- Not taken: `PlaceStreamChanged`, an event of its own in a new version. Version 5 is the offers bolt's, and a new version waits until the cloud speaks it (`the-cloud-leads-each-stores-schema`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`). The control and its done answer hold the fact already, and the page reads both.

### What each act does

The module `crates/flume-core/src/live_controls.rs` holds `Engine::answer_controls(of, host)`, which mirrors `answer_moves`: it lets go of each record whose answer the store holds, then takes each control of the store that this host has not answered, in order, decides its outcome, brings a place's control's place alone into line, and commits `LiveControlAnswered`. It answers `ControlsDone`: the controls answered, the refusals, the strays and the controls left.

- `pause`, `drain` and `resume`: one write of the drive's controls document. Not done where `host.streams()` holds no stream of the name.
- `reprioritise`: `Engine::priority` with the control, which reads the place live, commits `PlacePriorityChanged` where the store speaks version 3, and writes the priority and the record. Not done with its words where it refuses.
- `move`: `Engine::move_stream` with the control. It refuses a place whose work is over, a stream the host does not run, and a stream that drains for the place's drive, each naming why. Otherwise it writes `place.stream` as the stream asked, from `StreamFrom::Control`, and the record. The queue counts the running agent against the new stream from that write. The start's record keeps the agent's terminal and session, so flume reads, sends to and closes the agent where it opened. The place's next start reads its stream's session, terminal and pool as each start does. The intent's affinity keeps its stream: a move of one place moves no later place of its intent.

The words of an answer say what flume host did, naming the stream, the drive and the place, as "the stream work is paused for the drive's places on this host", or why not.

### The lead takes a wait on the controls beside the wait on the moves

`LiveStoreDrive::follow_controls(host)` gives weir-resident's wait on a LiveStore query of the ids of the controls that the host has not answered, by the rule of the first decision, and `ControlsWait` wraps it as `MovesWait` wraps its own. The lead holds one such wait for each open store, beside the wait on the moves, and `Keeps::moved` returns at a wake of either. `Keeps::controls` runs after `Keeps::moves` at each acting run, and a reading run does neither. A wait that cannot be taken is said once, as the moves' wait is. The stores' document of a `read` ask gives each open store's `controls` beside its places and its sync.

- Not taken: one wait over the moves and the controls. It would rename the moves' wait and the tests that hold it, for no gain.

### Status gives the marks

`StreamStatus` gains `controls`: for each drive whose places the stream's marks hold, the pause and the drain, each with its control's id and its time, an added field only (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`). The person's form gives a line under the stream for each. A stage that waits on a pause reads as waiting on the host, its want's words naming the stream, the drive and the control.

### The family

The cloud's change `a-member-asks-a-live-control-from-the-page` reads each host's answer of a stream's control, by `host`, and one answer of a place's control. The decision proposed below binds flume and boomdrive-cloud, so the cloud's design reads it in Boom. Its object takes more than one `LiveControlAnswered` of one id where each names another host.

### The tests

Each spec scenario names its test. The conformance engine's scenarios of the live controls are in a new module, `crates/flume-conformance/src/engine/live_controls.rs`, over the fakes, run alone by the engine test `flume_host_does_each_live_control` as the proposing stages' are, each citing the statement's clauses of streams, the queue and priority that it holds (7, 70, 143). The fake drive store can refuse each event of one name, as the moves' scenarios use it.

## Risks / Trade-offs

- [The person rejects the new version of `a-launch-fixes-what-its-place-runs`] → `move` is one act of five with its own code and scenarios. A change then answers each move not done, naming the rule, and nothing else moves.
- [The cloud's object refuses a second answer of one control] → The decision binds boomdrive-cloud, and its change reads it before it builds the object's guard.
- [A host attached later does every control of the drive's past, in order] → Each is answered, and the marks end as they stand on every other host. A long history makes one longer run once.
- [Two bolts each add `logged`] → The second to land keeps one, as the Context says.
- [The cloud does not speak version 3] → A reprioritise commits no `PlacePriorityChanged` to a store the cloud syncs, as `flume priority` commits none there. The control's done answer still holds that it was done.

## Migration Plan

The `controls` table changes its rows, and `control_answers` and `places.stream_now` are new. LiveStore builds a store's tables again from its event log where the tables differ from those it built, as it did at each change of these tables before. A host's document of a drive's controls is new and starts empty. No event changes, so no store is made again.

## The claims proposed to Boom

- `flume-host-does-each-live-control-and-each-host-answers-it@ea036f7add9b` (decision, flume and boomdrive-cloud): which host does each control, a stream's for its drive's places alone, and the answers each takes.
- `flume-host-does-each-live-control-once-and-its-record-decides-the-answer@6907873d0a85` (invariant, flume): the act records the control in its one write, and the record decides the answer, after a restart too.
- `a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place@2a50f33e9e33` (decision, flume): the two marks and what each holds.
- `a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents@5999ddd7cac6` (decision, flume and boomdrive-cloud): what a move changes, and how the store records it. It changes `a-launch-fixes-what-its-place-runs`.
- `a-launch-fixes-what-its-place-runs@a997ff79d6ec` (invariant, flume), a new version of `85e2be778812`: a live control's move changes the place's stream after its launch.

The last four name the first as their cause, so one accept of the first accepts the batch.
