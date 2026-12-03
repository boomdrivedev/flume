# Design

## Context

See proposal.md for why. The code on main stands so:

- Every act writes a place's held state in whichever process asked. Each command builds the core in its own process, through the build that `commands::run_built` hands it, which `main` makes from `profiles::core`. A command builds the core only once it needs it.
- flume host alone opens flume's store, `flume_local`, through flume's own LiveStore profile (`crates/flume/src/profiles/drive/livestore.rs`). That profile makes the folder, takes `leader.lock`, keeps `client-id`, runs one task with an inbox that owns LiveStore's store, waits on its own for the leader to take a commit, and drops the lock as soon as the session shuts, before LiveStore lets its databases go.
- flume host leads the store (`resident::lead`, `DriveLead`, `Engine::keep_drive`): it opens the store where it is not open, and brings it into line with the held state at its start, after each watch's settle, at each event in flume's state folder and at each `store` ask, one run at a time.
- flume host runs on a runtime of one thread, with a tracker and a token of its own, and its core's calls on `spawn_blocking`.
- No command reaches flume host before it acts. `flume status` and `flume store` ask flume host and are refused where none answers.
- The binary's tests start flume host with a test setup of their own (`crates/flume/tests/common/resident.rs`): a spawned child, a poll of its socket every 20 ms, a wait for its first settle, and a SIGTERM with its own wait. They start it only for a command that asks status or the store.
- weir-resident at `4ab932db` gives a tool's store (`store::open`, `OpenStore`), the tasks (`tasks::Tasks`, `tasks::runtime`), the child call (`children`) and the kit (`kit::run`, `Kit::serve`). It gives no start or reach of a resident.

The claims this design rests on: `one-resident-per-tool`, `reads-go-through-the-resident`, `a-residents-core-stays-synchronous-behind-a-tokio-edge`, `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`, `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`, `each-tool-keeps-its-own-store-for-each-drive`, `a-tool-opens-its-store-for-a-drive-through-weir-resident`, `flume-host-brings-flumes-store-into-line-with-the-held-state`, `flume-host-serves-status-and-its-subscription-on-its-socket`, `each-command-of-flume-asks-flume-host`, `the-service-manager-starts-each-resident`, `clients-never-fetch-or-start-a-tool`, `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`, `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`, `weir-residents-kit-makes-a-unit-test-the-easy-test`, `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`, `a-tool-has-no-mode-that-only-its-tests-use` and `logic-is-tested-as-units-and-few-tests-run-the-binary`.

## Goals / Non-Goals

**Goals:**

- flume host's store, its runtime and its tasks rest on weir-resident, and flume keeps no opening of its own.
- Every command that builds the core has reached flume host first, so the next change can have each act commit its own event through flume host.
- The tests start flume host through weir-resident's kit.

**Non-Goals:**

- No command commits to the store. flume host's lead of the store stays as it is. The commit ask comes with the next change, where each act commits its own event.
- No new event, and no change to an event, a table or a materializer.
- No start of flume host by a command, and no wait for one.
- The held state stays the record that flume reads a place from.
- No move of `flume wait`'s or the core's other waits to the edge.
- No move of the merge queue's resident's start in the tests. sluice moves its own.

## Decisions

### 1. flume host opens the store through weir-resident

flume pins every weir crate at `4ab932db`, adds `weir-resident`, and takes LiveStore's crates at weir's source and revision, `afterthought/livestore-contrib` at `fc59ceea`: `livestore` and `livestore-schema`, the two its profile names. `futures`, `getrandom` and `livestore-sync` leave with flume's own opening, the one code that used them. `weir-resident`'s `kit` feature is in flume's dev-dependencies alone. The generated Rust of flume's events and of flume host's socket is written again by weir's generator at the new revision, where it differs.

`profiles::drive_store(state, tasks)` opens the store as `weir_resident::store::Opening::new(state, "flume", "local", schema())` with no attachment, on the tracker of the `Tasks` it is given and under a child of their token. weir-resident names it `flume_local` and keeps it in `stores/flume_local/`, with `leader.lock` and `client-id` there, so a host's store opens as it stands. `LiveStoreDrive` holds the `OpenStore` and the runtime's handle. Its reads run on the open store's LiveStore store, and answer that the store is shut once its end ran. Its commit holds each event to its schema, as today, then runs `OpenStore::commit` with `Handle::block_on`. It runs on a thread of the blocking pool, where the core runs `keep_drive`.

What leaves `livestore.rs`: `open`, `close`, `take_lock`, `client_id`, `own`, `Ask`, its own commit wait and the constants `LEADER_LOCK`, `CLIENT_ID`, `SESSION` and `TAKEN_WITHIN`. The race goes with them: weir-resident's end returns only once LiveStore let the store's databases and its lock on the event log go, bounded at `RELEASED_WITHIN` and failing with `EndError::Held` naming the folder, and it unlocks `leader.lock` for every copy that a forked child holds before it closes it, so a store opens again right after its shut. flume tests only what it adds over that end: weir-resident tests its race. `LiveStoreDrive` gives no item of the open store that only a test would use. The tables, the materializers and the reads stay. The watch of flume's state folder still passes over `stores/`.

Not taken: keep flume's task and inbox in front of the `OpenStore`. weir-resident's open store already owns the store's end on the tracker, and an inbox would only move each call to one more task.

### 2. flume host runs on weir-resident's tasks, and its lead stays

`resident::host` builds its runtime with `weir_resident::tasks::runtime(512)`, tokio's own bound of the blocking pool, and holds one `Tasks`. Every task of flume host runs on it: the lead of the store, the socket's server and each connection, the watch's run and the merge queue's subscription. Each core call runs through `Tasks::core`: a watch's settle, a status read, a run of the lead and its read of the store's document. SIGTERM and SIGINT cancel the token, and `Tasks::stop` waits on every task, the store's end among them (`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`, `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`).

The lead stays as it is (`flume-host-brings-flumes-store-into-line-with-the-held-state`). `DriveLead` opens the store through `profiles::drive_store` where it is not open, and brings it into line at flume host's start, after each settle, at each event in flume's state folder and at each `read` ask, one run at a time. A store that does not open is said once and opened again at the next run, and flume host serves status meanwhile.

A panic in a core call is said, and the task that asked it goes on. weir-resident's `Tasks::core` gives the panic back to its caller, so the choice is flume's edge's: `resident::core` runs each call through it and catches the panic on the blocking thread, its words the call's refusal. The watch says it and settles again at its next change, the lead says it and runs again, and a client is answered a refusal, as on main. Each call builds the core afresh from the held state, so a panic leaves nothing in flume host that a later call reads, and sluice host says its worker's panic the same way.

Not taken: keep flume host's runtime of one thread. weir-resident's runtime is the one that a resident's `main` builds, and the kit's tests pause its clock. Not taken: end flume host at a panic in a core call, for its service manager to start it again. It would end every client's subscription for a fault that no later call carries, and the tests' hosts and a bare install have no service manager to start it.

### 3. A command reaches flume host before it builds the core

`served::reach` says the hello on flume host's socket, reads its answer and closes, with the client that `served` has and the socket's own 60 seconds. Where nothing answers, it is refused with the words `flume status` gives, naming the socket and the host's service manager.

`commands::run_built`, the binary's entry, hands every command but `flume host` a build that reaches flume host and only then builds the core. A command builds the core only once it needs it, so every command that acts on a place reaches flume host before it acts, and one that is refused writes nothing and starts nothing. `flume status`, `flume store` and the help build no core and reach nothing more than they ask. `flume host` takes the build as it is given, since it is flume host. `main`'s build stays `profiles::core`, and the stand-in flume of the tests goes through `run_built` too, so it reaches flume host as flume does (`a-tool-has-no-mode-that-only-its-tests-use`).

A hook takes the same build. The hook's arm says a refused reach on the process's error stream, once. Each hook already takes a build that fails as one that acts on nothing and answers nothing, so the hook exits 0 (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

`commands::run`, which a test calls in-process with a core built over the fakes, takes the reach beside the build: a test hands it a fake reach that answers, or one that refuses. The MCP server's acts hand it the build that the server was handed, which reaches flume host already, so each act reaches it once.

Not taken: reach in `profiles::core`. flume host builds its own core through the same function, and would reach its own socket. Not taken: a command that acts on the held state alone where no flume host answers. It leaves a host where commands act while flume host is down, which the next change cannot build on. Not taken: a start of flume host by a command. It is a child start and a wait of flume's own, which weir-resident does not yet give.

### 4. flume host's socket answers `read`

`served::Ask` gains `Read` and loses `Store`, and the trait `Stores` becomes `Drives`. `Read` is answered as the store ask is today: once a run of the lead is done, one `{"document": {"store", "places"}}` line, or an `error` line where the store is not open. `flume store` asks `read`. `PROTOCOL` moves to 2, since an ask changed its name. A client that closes after its hello asked nothing, so flume host says nothing of it.

Not taken: a `read` that names one place. No command reads a place of the store in this change. The act that first reads one, in the next change, adds it.

### 5. The tests take the kit

The units that run tokio and that this change touches run through `weir_resident::kit::run`: the LiveStore profile's tests over `profiles::drive_store` in the kit's state folder, and the socket's `read` and reach over a stand-in for the lead. A store that a test shuts is opened on `Tasks` of its own, as flume host opens it on its own, and ends with their stop, as flume host's stop ends it. A test that runs flume's binary in a kit runs it on the kit's blocking pool. The resident's tests of its run and its lead keep their own paused clock. The core's and the conformance suite's tests do not change.

One helper in `crates/flume/tests/common/` serves flume host through the kit for a test's host. It runs `kit::run` on a thread of its own, with the limit that the test gives. In it, the kit's children start `flume host --every 1h` with the test's environment. The helper reads flume host's error stream until its line that it serves on its socket, then a task of the kit copies the rest to the host's log. Its drop ends that child through the kit, a SIGTERM to its group as a service manager stops it, fails the test where flume host did not end clean, ends the kit and takes away the folder of flume host's socket. Each harness serves flume host through it before its first command, shared as today by the tests that share a host: commands.rs's `Host`, the walkthroughs' `Walk`, telemetry, the hooks' and herdr's. A harness made for a test with no flume host serves none. Where an agent's commands run under the login environment alone, under Rex, that environment names the folder of flume host's socket, as it names flume's state folder. The plugin's hook script starts flume host before its first command that acts.

From `tests/common/resident.rs`, flume host's start, its socket poll, its wait for the first settle, `asks_status` and the flume host half of `shared` leave. It keeps the merge queue's resident's start.

The end-to-end test that this change adds is `a_launch_with_no_flume_host_is_refused_before_it_acts`. `with_no_flume_host_the_stop_leaves_no_process` also holds the hook's refusal on its error stream. `store_asks_flume_host` and the walkthrough `a_fixs_store_agrees_with_status_as_it_lands` hold the store as flume host leads it.

## Risks / Trade-offs

- [On a bare install, a command now refuses where `the-service-manager-starts-each-resident` and the person's ruling in `each-command-of-flume-asks-flume-host` have the first command start flume host.] → This is a gap, not a rule. weir's skeleton design left the start or the reach of a resident to a change of its own, and flume adds no start of its own meanwhile. The nix modules run flume host on each host that installs flume, and the refusal names the socket and the service manager. The gap closes when weir-resident gives the start or the reach, and flume takes it.
- [The lead still compares the held state with the store, so a fact that a command writes reaches the store only at flume host's next run.] → Each event in flume's state folder runs the lead, and each `read` runs it first. The next change replaces the lead with each act's own event.
- [A test's flume host runs on a kit of its own thread, beside a test body that blocks.] → The kit's runtime runs flume host's error stream and the stop call, and the test body never runs on it.
- [A store that LiveStore at the new revision cannot open as it stands.] → flume host says so and serves status. An agent removes `stores/flume_local/` once, by hand, and the lead commits every place again from the held state.
- [Size.] → Near 2,500 changed lines in `crates/`, `Cargo.toml` and `nix/`, tests included, Cargo.lock and the generated Rust aside: about 1,300 added and 1,200 removed. The removals are flume's own opening of the store, near 280, its own end test and helpers, and the tests' own start of flume host, near 130. The helper that serves flume host through the kit adds near 150. The rest is mostly the tests that move into the kit: every line of a test run through `kit::run` is indented again, and the profile's tests alone change near 690 lines.

## Migration Plan

1. Land the change. flume host's service restarts on the new package and opens `flume_local` through weir-resident, with its folder, lock and client id as they stand.
2. No code moves a live place. Where a host's store does not open, an agent removes its folder once, by hand, and flume host's lead fills it again.
3. Rollback is the revert of the change. The store's folder and its events stay as they were.
