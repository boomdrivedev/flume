# Design

## Context

See proposal.md, "Why". The accepted claim `flumes-store-records-each-wait-for-room-and-each-priority@f60919f19f72` says what holds:

- The event of a place's launch holds its stream and priority, whoever launched it.
- Each change of a place's priority is an event with the new priority and its time.
- A stage that waits for room is an event with its place, its stage and the time flume first read the wait. It holds neither the stream nor the priority again, nor the stage's place among the stages that wait.
- The stage's start, a hold on it or the place's end closes the wait. A stage that waits again is a new wait with its own time.

What flume has today, on this change's base:

- **The schema.** `crates/flume-events/schema/` holds version 1, every event of a place, and version 2, `StageEnded` with `failed`. The cloud's pin marks both spoken, so both keep their trees. `flume_events::SPOKEN` lists `[1, 2]`, apart from the generated `VERSIONS` (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`). The LiveStore profile opens each store with that list, and weir-resident's commit refuses an event of a version it does not hold (`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).
- **The facts.** `PlaceFacts` holds a place's launch, end, stages and runs, questions and moves. `Places::apply` is the fold, `Places::admit` the guard of a repeated commit. Each event that a place's facts make is made with no check, and refused at its commit where it passes a limit.
- **The acts.** `Engine::create` commits `v1.PlaceLaunched` from `drive::launched_of` before the place's first write. Every launch reaches it: a caller's, a fix of a base place, a role's run, and a launch that a lease gives. `Engine::claim` commits `StageStarted` inside its `update` before it writes the start. `Engine::update` runs `stamp` before each write. `stamp` stamps each stage's `since` where its state changed, records each end that the state shows, and commits each new end of a run before the write (`a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone`). Where the store refuses, `update` writes nothing.
- **The room.** A stage that waits for room stands `waiting-for-room`, with its `room` and its `since`. Many acts put a stage there or take it out: the claim, a retry of a lost conversation, a hibernation, a spent account, a stream's terminal that is not carried, an unsettled start, a caller's hold (which makes it `on-hold` and drops its `room`), and the start. `Engine::priority` sets `HeldState.priority` of a live place, and commits nothing. A place's stream is `PlaceRecord.stream`, fixed at its launch.
- **flume host's lead.** It brings each place's questions into line with the held state, and makes no launch, end, run or end of a run (`flume-host-brings-flumes-store-into-line-with-the-held-state`).

The claims this design relies on, beside the one above:

- the store and its schema: `every-tools-records-for-a-drive-are-its-livestore-store`, `each-tool-keeps-its-own-store-for-each-drive`, `each-stores-events-have-one-schema-and-one-generator`, `each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`, `a-stores-schema-gives-only-limits-both-ends-check`, `the-spoken-store-schemas-give-each-integer-its-maximum-in-place`, `a-tools-store-holds-no-repository-content`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`, `the-cloud-leads-each-stores-schema`, `each-tool-offers-only-schema-versions-the-cloud-speaks`, `flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`, `a-refused-push-waits-on-its-copy-and-is-shown`;
- the events: `each-place-is-a-state-machine-built-from-its-events`, `each-event-of-a-place-holds-its-own-facts`, `flume-host-decides-each-places-events-in-turn`, `an-act-is-done-only-after-its-event-is-committed`, `flume-confirms-an-outcome-only-once-it-acted-on-it`, `every-act-of-flume-is-safe-to-repeat`, `each-leased-event-names-its-lease-and-each-act-runs-once`, `a-places-launch-and-end-are-facts-of-flumes-store-alone`, `a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone`, `a-place-is-named-in-flumes-store-by-its-trace`, `each-wait-of-a-place-on-its-caller-is-one-question`, `flume-host-brings-flumes-store-into-line-with-the-held-state`;
- the room: `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`, `waiting-units-are-offered-by-priority-then-approval-time`, `the-cloud-shows-flumes-own-start-order-of-the-waiting-stages`, `the-cloud-learns-flumes-status-from-flumes-store`, `only-what-a-person-reads-of-a-places-status-reaches-the-cloud`;
- the seams: `code-outside-a-profile-names-no-tool`, `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`, `a-fake-is-proved-by-its-seams-suite-alone`, `one-conformance-suite-holds-every-profile-to-flumes-contracts`.

## Goals / Non-Goals

**Goals:**

- The store holds what the claim says, with each event made from one state and holding only its own facts.
- A store that does not speak version 3 gets exactly what it gets today, so this change reaches main before the cloud speaks version 3.
- Status and the store agree on the new facts, as they agree on the old.

**Non-Goals:**

- The order of the stages that wait, and the room each lacks. flume host sends them in the host's capacity, which `a-hosts-capacity-lists-its-waiting-stages-in-start-order` builds.
- Listing version 3 as spoken. That is the commit that follows the cloud's mark.
- The cloud's pin, mark and materializers of version 3.
- A hold on a stage as an event of the store. A hold closes a wait, and the wait's end is the store's fact of it.
- A change of a place's stream after its launch. A stream is fixed at the launch.

## Decisions

### 1. Version 3 holds four events

`crates/flume-events/schema/v3/` holds `PlaceLaunched`, `PlacePriorityChanged`, `RoomWaitBegan`, `RoomWaitEnded` and a `shared.schema.json` with `place_id`, `lease` and `time` as version 1 gives them. Each event names `boomdrive.host.report`, carries `place` and `lease`, and is closed.

- `v3.PlaceLaunched`: version 1's eight fields, `stream` and `priority`.
- `PlacePriorityChanged`: `priority` and `changed_at`.
- `RoomWaitBegan`: `stage` and `began_at`.
- `RoomWaitEnded`: `stage` and `ended_at`.

`stream` is 1 to 64 characters, as flume host's socket gives a stream's name. `stage` is 1 to 300, as `StageStarted` gives it. `priority` is an integer from -9007199254740991 to 9007199254740991: a priority may be below zero, and JavaScript holds both ends exactly (`a-stores-schema-gives-only-limits-both-ends-check` allows any minimum). Each file gives two examples, one with a lease and one without. `weir schema gen` writes `src/generated/v3.rs` and the new `mod.rs`, at the revision of weir that the workspace's weir crates take, `e11092127c0bb0e299916b708240f92cf3fd63b6`.

The names follow the held state's `RoomWait`, a stage's wait for room, and the store's `<Thing><Act>` names.

- Not taken: `stream` and `priority` added to `v1.PlaceLaunched`. Version 1 is spoken, and a spoken version keeps its tree.
- Not taken: one event of a wait, with its end set later. An event holds the facts of the act that made it, and a wait's end is a fact of a later write.
- Not taken: the stream, the priority or the place in line on the wait's events. The claim forbids them: the stream and priority are the place's, and the place in line moves at every start (`the-cloud-shows-flumes-own-start-order-of-the-waiting-stages`).
- Not taken: `StageStarted` and a stage's hold as the wait's only ends. A hold is no event of the store, and a stage leaves the wait in other ways too, as a claim that refuses it.

### 2. flume commits version 3 only to a store that speaks it

The drive store seam gains `speaks(version) -> bool`. Its default answers whether `flume_events::SPOKEN` holds the version, which every profile of the seam takes: the LiveStore profile, flume host's own stores, and the socket's client of flume host. The fake answers the versions its test gives it (decision 8).

Each act and reaction asks the place's store before it makes an event of version 3:

- The launch gives its facts the stream and the priority only where the store speaks version 3 (decision 3).
- A change of priority commits nothing where it does not (decision 4).
- A write records no wait where it does not (decision 5).

So, until a commit lists version 3 as spoken, every host commits what it commits today, and weir-resident's commit refuses nothing new.

- Not taken: version 3 listed as spoken in this change. A release would then commit events that the cloud refuses, and each would wait on its copy (`a-refused-push-waits-on-its-copy-and-is-shown`). The listing follows the cloud's mark (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).
- Not taken: version 3 committed whatever the store speaks. weir-resident's commit refuses it, so every launch would be refused (`an-act-is-done-only-after-its-event-is-committed`).
- Not taken: the core reading `flume_events::SPOKEN` itself. A test could not run the version 3 path until the list changes.

This decision is proposed to Boom as `flume-commits-version-three-of-its-store-only-where-the-store-speaks-it`.

### 3. The launch's facts carry the stream and the priority

`LaunchFacts` gains `stream` and `priority`, each none for a launch of version 1. `PlaceFacts` gains `priority`, the place's priority now: its newest change's, else its launch's, none for a launch of version 1 whose priority never changed. It also gains `waits`, each `RoomWaitFacts` of the place with its stage, `began_at` and `ended_at` or none, in order of stage and then of `began_at`.

`drive::launched_of` takes whether the place's store speaks version 3. It gives the facts `held.place.stream.name` and `held.priority` where it does, and neither where it does not. `PlaceFacts::launched_event` gives `v3.PlaceLaunched` for a launch that holds both, and `v1.PlaceLaunched` for one that holds neither, as `run_ended_event` gives `v2.StageEnded` for `failed` alone. `Engine::create` asks the place's store and passes its answer.

The guard holds a `v3.PlaceLaunched` as it holds version 1's: the same launch, the stream and the priority among it, and the same lease, whatever its time, is a repeat, and any other launch of a held place is refused.

### 4. A change of priority is a request, committed before its write

`Engine::priority` decides in its `update`, as today. Where the place's priority already is the one asked, it writes and commits nothing. Otherwise, where the place's store speaks version 3, it commits `PlacePriorityChanged` with the priority and the host's time, and sets the priority only once the store takes it. Where the store refuses, it keeps the state and answers the store's words, naming the place. The event's lease is none, as a start's is (`each-leased-event-names-its-lease-and-each-act-runs-once`).

A change of priority is a caller's request, so it is committed before flume acts on it (`an-act-is-done-only-after-its-event-is-committed`). An `update` that reads again after a moved version commits again, and the guard takes the second as a repeat.

- Not taken: flume host's lead bringing the priority into line. The lead's claim gives it the questions alone, and calls its comparison a stand-in until acts commit their own events (`flume-host-brings-flumes-store-into-line-with-the-held-state`). Its time would be the lead's run's, not the change's.

### 5. A wait for room is a reaction of the write

`StageHeld` gains `wait_recorded`, the time of the wait for room that the store holds open for the stage, none where it holds none. Older documents read none.

`stamp` reads the next state alone, after it stamps each stage's `since`. A stage waits for room where its state is `waiting-for-room` and its place is making or live. For a place with a trace whose store speaks version 3:

- Each stage that waits, with no `wait_recorded`, gives `RoomWaitBegan` at its `since`, the write's time where it has none. `wait_recorded` takes that time.
- Each stage with `wait_recorded` that does not wait gives `RoomWaitEnded` at the write's time. `wait_recorded` goes.

`stamp` commits these with the write's ends of runs, in one batch, ends of runs first, before the write. Where the store refuses, it answers the store's words, and `update` writes nothing, as for an end of a run. The next write that the state calls for, at the next settle, reads the wait again (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

So the wait's begin is the time flume first read it. The start's write ends the wait at the start, a hold's write at the hold, the write that makes the place's work over at its end, and any other write that takes the stage out of the wait at that write. A stage that waits again after a hold, a retry or a hibernation has no `wait_recorded`, so it begins a new wait at its new `since`. This is the reaction of `each-event-of-a-place-holds-its-own-facts`: the events of "a wait it reads open or no longer reads", from one state.

- Not taken: each act that puts a stage in the wait or takes it out commits the event. Context names many such acts, and one that a later change adds and misses leaves a wait unrecorded. Every change of a stage's state passes through `stamp`.
- Not taken: flume host's lead bringing the waits into line. As in decision 4, and the wait's times would be the lead's.
- Not taken: the events made from the difference between the state read and the state written. The claim forbids it. `wait_recorded` makes the reaction read one state.
- Not taken: the store read at each write to find its open waits. Each write would read the store, through flume host's socket for a command's process.

This decision is proposed to Boom as `a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it`.

### 6. The fold and the guard

`Places::apply` takes these steps, and the LiveStore profile's materializers take the same (decision 7):

- `v3.PlaceLaunched`: makes the place as version 1's does, with its stream and priority.
- `PlacePriorityChanged`: sets the place's priority.
- `RoomWaitBegan`: adds a wait of the stage, open, where the place stands with no end and the stage has no wait open.
- `RoomWaitEnded`: ends the stage's open wait at its time.
- `PlaceEnded`: also ends each open wait of its place at the end's time. A launch refused while it makes its place removes the document with no write, so no write could end its wait, and the claim says that the place's end closes it.

`StageStarted` takes no new step. The start's write commits the wait's end at the start, and version 1's `StageStarted` keeps its one meaning.

`Places::admit` takes as repeats, and drops:

- `RoomWaitBegan` of a stage whose wait stands open, whatever its time. A write that reads again after a moved version stamps a later time, and must not be refused.
- `RoomWaitEnded` of a stage with no wait open.
- `PlacePriorityChanged` of the priority its place holds now, whatever its time.

It refuses the batch, naming the place, for `RoomWaitBegan` of a place that is not held or that ended, and for `RoomWaitEnded` and `PlacePriorityChanged` of a place that is not held. `Event::place` gives the place of each new event.

### 7. The LiveStore profile's tables

`crates/flume/src/profiles/drive/livestore.rs`, the drive store seam's one profile:

- `places` gains `stream`, `launch_priority` and `priority`, each nullable. `v1.PlaceLaunched` writes none of them, and `v3.PlaceLaunched` all three. `PlacePriorityChanged` sets `priority`.
- A new table, `room_waits`, holds `place`, `stage`, `began_at` and `ended_at`, nullable, unique by place, stage and `began_at`.
- `RoomWaitBegan` inserts a row where the place stands with no end and the stage has no open row. `RoomWaitEnded` sets the open row's end. `PlaceEnded` also sets the end of each open row of its place.
- `places` and `place` read the stream, the priorities and the waits back into `PlaceFacts`.
- The commit's guard reads the places that the new events name, through `Event::place`.

`profiles::drive_store` opens a store speaking `drive::livestore::SPOKEN`, the cloud's. A function beside it opens one speaking the `Spoken` it is given. The profile's test harness uses it to open a store speaking `flume_events::VERSIONS`, with the same check and makers, so the seam's scenarios of version 3 run over the profile. `LiveStoreDrive::speaks` answers the versions it opened with.

LiveStore builds a store's tables again from its event log where the tables differ from those it built, as it did at each change of these tables before.

### 8. The fake drive store

`FakeDriveStore` gains `speak(&[u32])`, flume-events' `SPOKEN` until a test calls it. Its commit refuses the whole batch at an event of a version it does not speak, naming the event, before the schema's check, as weir-resident's commit refuses it. `speaks` answers its versions. Each scenario of this change gives its fake versions 1, 2 and 3. Every other scenario keeps today's versions, and commits what it commits today.

The suite's `DriveStoreHarness` gains a way to open the store speaking every version of the schema. The fake's harness calls `speak(VERSIONS)`, and the profile's opens as decision 7 says.

### 9. Status and the store agree

`facts_of_status` in `crates/flume-conformance/src/engine/drive_store.rs` reads each place's stream, its priority, and each stage that status gives `waiting-for-room`, as an open wait from its `since`. `agreeing` keeps a place's open waits by their stages, clears their times as it clears every time, and drops the waits that ended, which status no longer gives. Where the store's launch holds no stream, a launch of version 1, it compares no stream, priority or wait.

### 10. The scenarios and the site

The engine's scenarios of this change are in `crates/flume-conformance/src/engine/drive_store.rs`, which `the_drive_store_agrees_with_status` runs. The seam's scenarios are in `crates/flume-conformance/src/seams/drive.rs`, which run over the fake and the profile. Each cites the statement's clauses whose behaviour it reads through the store, as the module's scenarios do.

`site/src/content/docs/reference/state.md` says what the store holds of a place's stream, priority and waits for room, and that a host commits them once flume's store speaks version 3.

### Claims that bind the files

- `crates/flume-events/schema/v3/` and `src/`: the store and its schema, and the events, as listed in Context.
- `crates/flume-core/src/held.rs`, `drive.rs` and `room.rs`: the events and the room.
- `crates/flume-seams/src/drive.rs` and `held.rs`, the profile and the fake: the seams, and `a-tool-opens-its-store-for-a-drive-through-weir-resident`.

This design departs from no claim.

## Risks / Trade-offs

- [The cloud does not speak version 3 yet] → No host commits an event of version 3 until a commit lists it as spoken, so nothing that the cloud reads changes. Until then the version 3 path runs only in the tests, over the fakes and the profile's test opening.
- [A refused wait holds back the write] → As for an end of a run: the act that wrote answers the store's words, and the next settle writes again. A caller's hold of a waiting stage is refused while the store refuses.
- [A write that reads again after a moved version] → Its first try may commit a begin that the second, deciding otherwise, does not mark. The store then holds a wait open that no write ends until the stage waits and leaves again, or the place ends. flume host decides each place's events in turn, so a moved version is rare (`flume-host-decides-each-places-events-in-turn`).
- [A stage that waits when a release first speaks version 3] → Its wait is recorded at its place's next write, with its `since` as its begin.
- [A command's process and flume host of two releases] → Each answers `speaks` from its own list, and weir-resident's commit in flume host refuses a version its list lacks, so an event of an unspoken version is never taken.

## Migration Plan

Nothing to migrate. A held document reads `wait_recorded` as none, and a store's tables are built again from its events. A rollback suits every host whose store holds no event of version 3, which is every host until a release lists version 3 as spoken.
