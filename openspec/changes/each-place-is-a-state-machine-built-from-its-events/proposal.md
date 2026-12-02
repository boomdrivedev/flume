# Proposal

## Why

flume's store landed, but flume's acts still write a document of held state for each place first, and those documents stay flume's truth. flume host compares them with the store and commits the difference, so the store holds events that flume did not make, in an order that flume did not make them. A place's status reaches the cloud as events in the order that flume made them (`the-cloud-learns-flumes-status-from-flumes-store`), so the store must be the truth. The person ruled on 2026-12-01: "Yes: each place is a state machine built from its events".

## What Changes

- **BREAKING** flume's store is flume's one truth for its places. A place's state is the tables that the store's materializers build from its events, and flume reads a place only from those tables, through flume host.
- Each place is a state machine in flume's own Rust code: its states, transitions that a guard allows, and side effects, as xstate has them, with no xstate and no new framework.
- A request, such as a launch, an answer, a retry or a stop, is committed as an event before anything acts on it. A request that no transition takes is refused, and commits nothing. Where the commit fails, nothing acts.
- The machine reacts to its state. A side effect, such as making the worktree, starting an agent or submitting to the merge queue, begins with an event, runs once, and commits its outcome as an event. A failure is an outcome too.
- **BREAKING** flume host alone commits to the store and runs every act. Each command of flume that reads or acts on a place asks flume host on its socket. Where no flume host answers, the command starts it on a bare install, then asks it; where the host's settings say the service manager keeps flume host, the command refuses and does nothing.
- **BREAKING** version 1 of flume's store's schema holds a place's requests, its effects and their outcomes, and what flume reads of the world. The seven place events that the compare step made go. No reader pins version 1 yet.
- Content that the store must not hold, such as a path on the host, a kind's prompts or an agent's settings, is a place's material: a file in the place's own folder, named in its event by its digest and never changed.
- **BREAKING** the held-state documents go: the store seam keeps the host's own documents and each place's folder, and no document of a place. The compare step (`keep_drive`, `events_between`, `facts_of_held`, `facts_of_status`) and its tests go.
- `flume store` gives each place of the store with its events in the order flume committed them.
- No code moves the documents on a host into events. The design says how the state of each live place on a host is moved once.

## Capabilities

### New Capabilities

- `place-machine`: each place as a state machine built from its events: requests committed before they act, guards, side effects that begin with an event and commit their outcome, the reaction of flume host to each change, and each command's ask of flume host.

### Modified Capabilities

- `held-state`: a place's state is built from its events in flume's store, and no document of it is kept. A launch's request names the place's trace, and a statechart place's engine state is in its events.
- `drive-stores`: flume host commits each event as the machine makes it, and the compare step goes.
- `drive-store-schema`: version 1 holds a place's requests, effects, outcomes and readings, and a place's materials by their digest.
- `drive-store-profile`: the tables give a place's whole state, and the profile gives a place's events in order.
- `store-profile`: the profile keeps no document of a place, only its own folder and the host's documents.
- `seam-contracts`: the store seam keeps the host's documents and each place's folder with its materials. The drive store seam commits events, reads a place's state and its events, and names a place's state.
- `seam-fakes`: the fake drive store folds its events into a place's state, and the fake store keeps no document of a place.
- `command-line`: each command that reads or acts on a place asks flume host. Where none answers, it starts flume host on a bare install, and refuses where the service manager keeps flume host. `flume store` gives each place's events.
- `host-configuration`: the managed layer's `[host] managed` says that the host's service manager keeps flume host.
- `host-module`: where flume's module runs `flume-host`, its file says `[host] managed`.
- `statechart-kinds`: a settle commits the engine's tick as an event, and moves no region itself.
- `caller-acts`: an answer's claim is an event, committed in turn.
- `base-places`: a fix is an effect of its base place that begins with an event.
- `end-delivery`: an end's deliveries of the old form are read no more, and a wait settles nothing.
- `stream-terminals`: a wait settles nothing, under every terminal alike.

## Impact

- `crates/flume-events`: the schema's version 1, its generated Rust, `Event`, and the end of `Places` and `PlaceFacts`.
- `crates/flume-seams`: the place's state built from events, its materials, and the narrowed store seam and the drive store seam.
- `crates/flume-core`: the machine, every act's write path, status and the list over the store, and the end of the compare step and of `Engine::update`, `Engine::create` and `Engine::remove_held`.
- `crates/flume-fakes`, `crates/flume-conformance`: the fake drive store's fold, the fake store's narrowed seam, the scenarios over the store.
- `crates/flume`: flume host's per-place tasks, its reaction to the store, its socket's `act` ask, each command's ask, the LiveStore profile's tables, and the state folder profile without place documents.
- `plugins/claude`, `plugins/herdr`: each hook and script that runs a command reaches flume host through it.
- `site/`: the reference pages on state and commands.
- Boom: one new decision, one new invariant, and new versions of eleven claims and one narrative, which design.md names.
- A host: once, before the new flume host runs, an agent moves each live place's document into events, and the documents go.
