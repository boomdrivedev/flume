# Design

## Context

See proposal.md for why. The code on main stands so:

- Every act writes a place's held state through `Engine::create`, `Engine::update` and `Engine::remove_held` (`crates/flume-core/src/held.rs`), in whichever process asked. Each command builds the core in its own process (`profiles::core`, through `commands::run_built`).
- flume host alone opens flume's store, `flume_local`, through flume's own LiveStore profile (`crates/flume/src/profiles/drive/livestore.rs`). That profile makes the folder, takes `leader.lock`, keeps `client-id`, runs one task with an inbox that owns LiveStore's store, waits on its own for the leader to take a commit, and drops the lock as soon as the session shuts, before LiveStore lets its databases go.
- flume host brings the store into line with the held state: at its start, after each watch's settle, at each event in flume's state folder and at each `store` ask (`resident::lead`, `DriveLead`, `Engine::keep_drive`). The events are made by `events_between`, from `facts_of_held` of each document and the store's `places`.
- No command reaches flume host before it acts. `flume status` and `flume store` ask flume host and are refused where none answers. A hook's Stop asks flume host to settle.
- The binary's tests start flume host with a test setup of their own (`crates/flume/tests/common/resident.rs`): a spawned child, a poll of its socket every 20 ms, a wait for its first settle, and a SIGTERM with its own wait. They start it only for a command that asks status or the store.
- weir-resident at `434304cb` gives a tool's store (`store::open`, `OpenStore`), the tasks (`tasks::Tasks`, `tasks::runtime`), the child call (`children`) and the kit (`kit::run`, `Kit::serve`, `Kit::store`). It gives no start of a resident.

The claims this design rests on: `one-resident-per-tool`, `reads-go-through-the-resident`, `a-residents-core-stays-synchronous-behind-a-tokio-edge`, `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`, `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`, `each-tool-keeps-its-own-store-for-each-drive`, `the-service-manager-starts-each-resident`, `a-tool-opens-its-store-for-a-drive-through-weir-resident`, `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`, `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`, `a-place-document-is-written-whole-by-compare-and-set`, `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`, `a-tool-has-no-mode-that-only-its-tests-use` and `logic-is-tested-as-units-and-few-tests-run-the-binary`.

## Goals / Non-Goals

**Goals:**

- One way into flume's store: flume host's process, which opens it through weir-resident. Every other process reads and commits through flume host's socket.
- Each write of a place commits that place's events at the time it writes, at the base its writer read.
- flume host's store, tasks and runtime, and the tests' start of flume host, rest on weir-resident.

**Non-Goals:**

- No new event, and no change to an event, a table or a materializer.
- No start of flume host by a command, and no wait for one. A start on a bare install comes from weir-resident, in a change of weir's.
- The held state stays the record that flume reads a place from. Reading a place from the store is the next change's.
- No move of `flume wait`'s or the core's other waits to the edge.
- No move of the merge queue's resident's start in the tests. sluice moves its own.

## Decisions

### 1. flume host opens the store through weir-resident

flume pins every weir crate at `434304cb`, adds `weir-resident`, and takes LiveStore's crates at weir's source and revision, `afterthought/livestore-contrib` at `fc59ceea`, with `livestore-sync-cf` as weir-resident needs. `weir-resident`'s `kit` feature is in flume's dev-dependencies alone.

`profiles::drive_store(state, tasks)` opens the store as `weir_resident::store::Opening::new(state, "flume", "local", schema())` with no attachment, on flume host's tracker under a child of its token. weir-resident names it `flume_local` and keeps it in `stores/flume_local/`, with `leader.lock` and `client-id` there, so a host's store opens as it stands. `LiveStoreDrive` holds the `OpenStore` and the runtime's handle. Its reads run `query_raw` on the open store's LiveStore store, as today. Its commit holds each event to its schema, then runs `OpenStore::commit` with `Handle::block_on`, from a thread of the blocking pool, where the core runs.

What leaves `livestore.rs`: `open`, `close`, `take_lock`, `client_id`, `own`, `Ask`, its `commit` wait and the constants `LEADER_LOCK`, `CLIENT_ID`, `SESSION` and `TAKEN_WITHIN`. The race goes with them: flume let the store's lock go once the session shut, and weir-resident lets it go only once LiveStore let the databases go. The tables, the materializers and the reads stay.

Not taken: keep flume's task and inbox in front of the `OpenStore`. weir-resident's open store already owns the store's end on the tracker, and an inbox would only move each call to one more task.

### 2. flume host runs on weir-resident's tasks

`resident::host` builds its runtime with `weir_resident::tasks::runtime(512)`, tokio's own bound of the blocking pool, and holds one `Tasks`. The store, the socket's server, the watch of the state folder and the merge queue's subscription run on it. Each core call, a watch's settle, a status read and a store call, runs through `Tasks::core`. SIGTERM and SIGINT cancel the token, and `Tasks::stop` waits on every task, the store's end among them (`the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`, `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`).

flume host takes `host.lock`, writes its process id in it, opens the store, and only then binds its socket. A store that does not open refuses flume host's start, naming the folder, and the service manager starts it again. `DriveLead`, `Keeps`, `lead`, `keep_once` and `StoreAsk` leave `resident.rs`. The watch of flume's state folder stays, and moves only the status subscriptions.

Not taken: keep flume host's runtime of one thread. weir-resident's runtime is the one that a resident's `main` builds, and the kit's tests pause its clock.

### 3. The drive store seam commits a place at a base

`DriveStore` gains `place(id) -> Result<Option<PlaceFacts>, String>`, and its commit becomes `commit(place, base: Option<&PlaceFacts>, events) -> Result<Committed, String>`, where `Committed` is `Taken` or `Moved`. A profile takes the commit only where it holds `base` of the place now, whole, as `PlaceFacts` compares it. It reads, compares and commits as one turn: `LiveStoreDrive` under a `Mutex` held across the three, `FakeDriveStore` under its own lock. So two processes that read one base commit once, and a commit made at an older base never takes the store back.

Not taken: flume host drops each event that changes nothing that the store holds. A commit made at an older base still changes something, and would take the store back past a newer commit. Not taken: a version column for each place. It changes the tables, which this change keeps.

### 4. Each write commits its place's events

`Engine::new` takes the drive store. After `create`, `update` or `remove_held` writes, the engine runs `keep_place(id)` for the place's id in the store, read from the state before the write for a removal:

1. Read the store's place, the base, through the seam.
2. Read every document of the held state that names the id, and follow the one furthest on (`held_places`).
3. Make the events between the two with `events_between`, as today, for that one place. Where none differ, stop.
4. Commit them at the base. Where the answer is moved, go back to the first step, up to 32 times, as `update` reads again.

A refusal, or a place still moved after 32 reads, is said through the engine's `said` function, naming the place and the words, and the write stands. `Engine::with_said` sets it. Its default writes to the host's log. A command sets the process's error stream, and flume host its own lines. The place's next write commits what the store still lacks, since its events are made from what differs. `keep_drive` and `Kept` leave the core.

Not taken: the command commits once, at the end of its act. It would commit what other processes wrote meanwhile, which is the compare step again, and it would lose the writes of an act that fails part way. Not taken: a `keep` ask, in which flume host reads the place's document and makes the events itself. The next change commits each act's own event through the commit ask, so the ask must carry events.

### 5. A command reaches flume host through the drive store seam

A new profile of the seam, `HostDrive` in `crates/flume/src/profiles/drive/host.rs`, reaches flume host's socket with the client that `served` has: one connection for each ask, its hello and then the ask, each bounded by the socket's own 60 seconds. `HostDrive::reach` says the hello and closes. A flume host that does not answer, or that speaks another protocol, refuses the reach, naming the socket and the host's service manager, or both versions. `places` and `place` ask `read`, and `commit` asks `commit`.

`profiles::core` reaches flume host before it builds anything else, so a command that builds the core is refused before it acts, and writes, commits and starts nothing (`each-command-of-flume-asks-flume-host`, `the-service-manager-starts-each-resident`). `flume status` and `flume store` keep their own asks and build no core. A hook that needs the core and is refused acts on nothing, says the refusal on its error stream and exits 0, as every hook does (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`). flume host's own core is built over its `LiveStoreDrive`. `core_over` and `core_with` take the drive store, so a test passes a fake.

Not taken: a command that acts on the held state alone where no flume host answers, which flume host would bring into line later. That is the compare step again, and two paths. Not taken: a start of flume host by a command. It is a child start and a wait of flume's own, which weir-resident does not yet give.

This departs from the accepted `the-service-manager-starts-each-resident`, under which the first command starts a resident on a bare install. Here a command on a bare install refuses, as it does where the service manager keeps flume host. The planner ruled so on 2026-12-02: "A command that finds no flume host refuses before it acts, as flume status does now, and names the socket and the service manager." It departs too from the person's words of 2026-12-01 in the proposed `each-command-of-flume-asks-flume-host`, that a command on a bare install starts flume host. The person decides both claims.

### 6. flume host's socket answers `read` and `commit`

`served::Ask` gains `Read { place: Option<String> }` and `Commit { place, base, events }`, and loses `Store`. `Read` answers `{"document": {"store", "places"}}` with every place, or the one place, or none. `Commit` answers `{"committed": true}`, or `{"moved": true}`, or an `error` line with the store's words. Each runs through `Tasks::core` on flume host's drive store. The trait `Stores` becomes `Drives`, with the two calls. A client that closes after its hello asked nothing, so flume host says nothing of it. `PROTOCOL` moves to 2, since the asks changed, and `flume store` asks `read`.

### 7. The tests take the kit

The units that run tokio run through `weir_resident::kit::run`: the LiveStore profile's tests over flume's opening in the kit's state folder on the kit's tasks, the socket's `read` and `commit` over the fake drive store, and the drive store scenarios over `HostDrive` served in the kit. The core's and the conformance suite's tests stay synchronous over the fakes.

Each test that runs the binary and acts serves flume host through `Kit::serve` before its first command. The start call is `flume host --every 1h` with the test's environment. The stop call sends SIGTERM to the process id that `host.lock` holds. The test reads flume host's error stream until its line that it serves on its socket, then a task of the kit keeps that stream in the test's log. A test's synchronous body runs on the kit's blocking pool through `Tasks::core`. The common helper does this once for each harness: commands.rs's scratch host, the walkthroughs' `Walk`, telemetry, the hooks' and the kinds' tests, the stand-in's and the terminals'. From `tests/common/resident.rs`, flume host's start, its socket poll, its wait for the first settle and `asks_status` leave. It keeps the merge queue's resident's start.

The end-to-end tests that this change adds are two: a launch where nothing answers on flume host's socket, refused with no place made; and a launch whose flume host the kit serves, its place in `flume store`. The walkthrough `a_fixs_store_agrees_with_status_as_it_lands` keeps holding the store and status alike at each step.

### 8. The claims

This design proposes two claims to Boom, in one batch:

- A new version of `each-command-of-flume-asks-flume-host`, the planner's ruling on a command that finds no flume host: a command reaches flume host before it acts, and reaches the store only through flume host's socket. Where no flume host answers, it refuses, and a hook acts on nothing and exits 0.
- A new decision, `a-write-commits-its-places-events-through-flume-host-at-the-base-it-read`: the seam's commit at a base, and each write's commit of its place's events. It changes the proposed `flume-host-brings-flumes-store-into-line-with-the-held-state`, and names the new version above as its cause.

## Risks / Trade-offs

- [A host whose service manager does not run flume host can act no more.] → The nix modules run flume host on each host that installs flume. The refusal names the socket and the service manager. A start on a bare install comes from weir-resident.
- [Each write now asks flume host twice, a read and a commit, and reads every document of the held state.] → A host holds tens of places, and a socket's ask takes a millisecond. The next change reads the place from the store and drops the document read.
- [A commit refused after its write leaves the store behind that place until its next write.] → The process says it, naming the place. A place whose last write's commit was refused is moved once, by hand, by an agent.
- [A test's body on the blocking pool blocks a thread of the kit's runtime.] → The kit's runtime of one thread runs flume host's error stream and the stop call while the body runs on the pool.
- [Size.] → About 1,550 lines are added and 1,450 removed, Cargo.lock aside. The removals are flume's own store opening and its lead of the store with their tests, near 700, and the tests' own start of flume host, near 200. The additions are near 600 of code and 950 of tests, of which near 350 move the binary's tests onto the kit.

## Migration Plan

1. Land the change. flume host's service restarts on the new package and opens `flume_local` through weir-resident, with its folder, lock and client id as they stand.
2. No code moves a live place. Where a live place's store lags its held state, an agent moves it once, by hand.
3. Rollback is the revert of the change. The store's folder and its events stay as they were.
