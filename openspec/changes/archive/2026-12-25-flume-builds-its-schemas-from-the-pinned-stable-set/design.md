# Design

## Context

See proposal.md for the motivation. What already stands on main, and what does not:

| Part | On main today |
|---|---|
| The pin | Stands. `devenv.yaml`'s input `schemas` pins `boomdrivedev/schemas` at `f3135766`, and `devenv.nix` gives it as `FLUME_PUBLISHED_SCHEMAS`. |
| flume host's socket | Stands. `crates/flume-host-socket` has no schema folder, and its `examples/schema-generated/check.rs` builds from the pin's `sockets/flume-host/`, versions 1 to 8. |
| flume's store | Not built. `crates/flume-events/schema/` holds versions 1 to 5, the same bytes as the published ones, and `src/lib.rs` lists 1, 2, 4 and 5 in `SPOKEN`. |
| `v3.PlaceLaunched` | The code stands, behind `speaks(WAITS)` in `flume-core`, and no store that flume opens speaks version 3, so production writes `v1.PlaceLaunched`. |
| The gate | `events:schema-generated` and `host-socket:schema-generated` compare the generated Rust. Nothing refuses a schema folder. |

**How the pinned set and production were checked** (2026-12-24):

- The pin, `f3135766`, is the head of the only branch of `boomdrivedev/schemas`. It marks versions 1 to 9 of flume's store and 1 to 8 of the socket stable. Its files are those of the build that production serves, `b1213c38d8` of boomdrive-cloud: the script that published them compared that build's pages and assets with production's, byte for byte.
- **Version 3.** At `b1213c38d8`, `packages/store-tables/src/flume.ts` fills its tables from `v3.PlaceLaunched`, `v3.PlacePriorityChanged`, `v3.RoomWaitBegan` and `v3.RoomWaitEnded`.
- **Version 8.** At `b1213c38d8`, the same file reads `v8.StageStarted` with the function that reads `v1.StageStarted`, and marks the run an agent's where `runs` is `agent`. The schema file there is byte for byte the pinned one. It names `boomdrive.host.report`, the permission a host holds.
- The weir that flume pins, `9485643a`, read the pinned `stores/flume/` whole, its marks file included, and generated versions 1 to 9 from it.

The other tools of the family take the same way: timber, sluice and weir each pin the set as a devenv input, name it in `<TOOL>_PUBLISHED_SCHEMAS`, check the generated Rust against the pinned folder directly, and open their stores with the generated list of versions. sluice's gate refuses a schema file of its own with an ast-grep rule.

## Goals / Non-Goals

**Goals:**

- One source for each schema flume reads or writes, and one form for each event flume makes.
- A move of the pin, with the Rust generated again, is all that a new version needs before flume can write it.

**Non-Goals**, each with the planned work that holds it:

| Left out | Held by |
|---|---|
| Stopping before an event that flume does not know. Today LiveStore skips it with a warning, and flume's read of its log asks for names it knows, so nothing fails. That stays. | `a-tool-stops-before-a-record-it-does-not-know-unless-it-is-marked` in weir, then `flume-stops-before-a-record-it-does-not-know` in flume |
| The pin on the `stable` branch, which does not exist yet | `flumes-pin-follows-the-stable-branch` |
| Taking `v7.LaunchOffered` with its parameters | `flume-takes-a-launch-offer-with-its-parameters` |
| Version 9's four events of a delivery, and a read that takes a field flume does not know | `flume-takes-weirs-one-form-of-each-delivery-record` |
| `v6.ReadingTaken` | `flume-records-each-accounts-reading-in-its-store` |

For each of these events this change generates the Rust, lets a store take it, and makes none.

## Decisions

### 1. The store's crate takes the socket crate's way, and both read the pinned folder directly

`crates/flume-events/examples/schema-generated/check.rs` reads `FLUME_PUBLISHED_SCHEMAS`, joins `stores/flume`, and refuses by the variable's name where it is unset or empty. The example takes `--write`. The socket's check copies the version folders to a scratch folder first, because an earlier weir refused `marks.json`. The pinned weir takes it, so that copy goes, and the two checks do the same steps (`each-stores-events-have-one-schema-and-one-generator`).

The tests that read `crates/flume-events/schema/` read the pinned folder: those of `flume-events`, and `examples_in` of `crates/flume/tests/profiles/drive_livestore.rs`. So `events:schema-generated`, `events:test` and `flume:test` take the tag `devenv` and the input `/devenv.yaml`, as the socket's tasks do.

*Alternative*: one shared crate for the two checks. Each is about 60 lines, and the family's other tools keep it beside the crate that it checks.

### 2. No mark is read

The pin names a commit whose every version production speaks, so the set itself is the list (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds@524522e923a4`: "No file marks a version"). The socket's test of its marks goes, and `devenv.yaml`'s comment says what the pin is.

This departs from `each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959`, the newest accepted version of that claim, in one point: it asks for a pin on the `stable` branch. That branch does not exist, and the pinned commit holds what production runs, which is what the claim protects. The planned piece above moves the pin.

### 3. `VERSIONS` is the one list

`SPOKEN` goes from `flume-events`, `flume-seams` and the profile's `EVERY_VERSION` with it; each takes the generated `VERSIONS`. `profiles::drive_store_speaking`, which only tests called to open a store of more versions, goes too. `DELIVERIES` (4) and `DECLINES` (5) stay: each names the version of an event that flume makes, and is no list.

The seam's `speaks` stays, and answers from `VERSIONS`. The gates on it for a delivery and a decline stay as they are. The gate for version 3 goes, with the branch that made `v1.PlaceLaunched`: every store that flume opens speaks version 3. A test that needs a store without a version gives the fake every version but that one.

*Alternative*: take `speaks` out of the seam. It would touch each delivery path, which the planned change of the delivery records rewrites.

### 4. A launch is made in version 3 alone, and `v1.PlaceLaunched` is still read

`PlaceFacts::launched_event` gives `v3.PlaceLaunched`, and none for facts that hold no stream or priority, which only a launch read from version 1 gives. `flume_core::drive::launched_of` always sets both from the held state.

The accepted `version-three-of-flumes-store-holds-each-places-stream-priority-and-waits@77af77efdf69` also asks for no code for `v1.PlaceLaunched`, after each store that holds one starts over by a linked epoch, and `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245` asks the same in general. This part is kept out: the person ruled that no store starts over. A store's log is only added to, and the seven stores of the host where this was counted hold 3,169 launches of version 1, about 213 of them with no end, which flume could not read otherwise. The claim's text stands with design to bring into line.

The same reason keeps the reading of `v1.StageStarted`: every run so far is one.

### 5. A refused take gives the stream it would have asked

`Engine::refused_take` commits a launch and its end for an offer that flume refused before its place was made. Version 3 requires a stream and a priority. The priority is the offer's. The stream is chosen by the steps of `Engine::stream_of`: the offer's, the host's selector, the drive's own, `default`. Those steps become a function of their own, which `stream_of` calls before its check, since a refused launch can name a stream that the host does not run.

### 6. A run's start is made in version 8

`PlaceFacts::started_event` takes what the run runs, and `flume_core::drive::started_of` gives it: `command` where the stage's session holds a command (`command` of the session in `crates/flume-seams/src/held.rs`), else `agent`. The fold, the guard and the table `stage_starts` read versions 1 and 8 through one function, so a stage's runs count on across the two.

The fold does not keep `runs`: nothing in flume reads it back, and the cloud reads it from the event.

### 7. Each event of the set is registered with the store

The profile's schema registers `v6.ReadingTaken`, `v7.LaunchOffered`, `v9.MoveSigned` and version 9's four delivery events with no table, as it does version 4's. Without that, LiveStore would skip them as unknown. A test compares the registered events with `NAMES`, so a move of the pin that brings an event fails until the profile takes it.

`v9.MoveSigned` asks only to be known. Its published form ends: "flume does nothing of it: it does the move from its v1.MoveMade." `Event::place` names its place, and the fold and the guard pass it.

A reader that selects by name is held to the definition by `unclassed` (`a-reader-names-each-event-by-its-stores-generated-definition`). Three selections now meet a newer version that flume does not take: the profile's offers (`v7.LaunchOffered`), and the profile's and the suite's deliveries (version 9). Each passes it over by name, with the reason beside it.

### 8. The gate refuses a schema file wherever it stands

`.config/ast-grep/rules/own-schema.yml` refuses the key `x-permission` in any JSON file. weir refuses an event's or a message's file without that key, so the key marks one whatever its folder is called. Its cases stand beside it, as `check-fence.sh` requires, and `root:fence` takes `/**/*.json` as an input. This is sluice's rule, worded for a store and a socket.

*Alternative*: a test that a named folder is absent. It misses a folder of another name.

### 9. A start whose wait is refused too starts at the next settle

A start that the store refuses leaves its stage waiting to start, and that wait is a `v3.RoomWaitBegan`, which every store now takes or refuses. Where the store refuses the wait as well, nothing of it is written (`a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it`). `Engine::claim` answers the store's words and leaves the stage not reached and current. A settle starts a live place's current stage that stands not reached, as it starts the first stage of a launch (`a-settle-starts-a-live-places-first-stage-that-its-launch-did-not-start`), and a statechart's session in the same way.

The stage's `room`, the held record of its wait, stays on the stage that stands not reached: the conversation to carry, flume's words, and the agent left in its pane. `Engine::wait_or_due` makes the write of a wait, and where the store refuses the wait's begin it makes the same write with the stage not reached. The store reads a wait from the stage's state alone, so it begins none. The settle's start reads `room` as a start from a wait does.

*Alternative*: keep the state from before the act, lost or begun. A settle could not tell a lost stage that its caller retried from one that waits on its caller, without a new field.

### Files that two finished bolts also change

Two bolts reach main before this is built. They share these files with it:

- both: `crates/flume-core/src/{launch,start}.rs`, `crates/flume-fakes/src/drive.rs`, `crates/flume-fakes/tests/fakes.rs`, `crates/flume-conformance/src/engine/{end_delivery,world}.rs`, `openspec/specs/seam-contracts/spec.md`, `openspec/specs/seam-fakes/spec.md` and `site/src/content/docs/reference/state.md`
- the notice of an agent's messages: `crates/flume-core/src/{deliveries,lib,room}.rs`, `crates/flume/src/profiles.rs`, `crates/flume-conformance/src/engine/{deliveries,place_status}.rs`, `crates/flume-conformance/src/fake_harness.rs`, and `openspec/specs/{command-line,deliveries,the-gate}/spec.md`
- how each submission ended: `crates/flume-core/src/held.rs`, `crates/flume/src/{resident,served}.rs`, `crates/flume/tests/commands.rs` and `openspec/specs/statechart-kinds/spec.md`

Neither changes a requirement that this change modifies.

## Risks / Trade-offs

- [A stream's name in version 3 is at most 64 characters, and a stream or a drive can be named with more] → The store refuses the launch, naming `/stream`, before anything is made. A shorter stream named in the host's settings or on the launch lets it through.
- [An older flume that shares a drive skips `v8.StageStarted`, so its copy lacks those runs] → It drives only its own host's places, whose starts it writes itself. Its reading of another host's runs is short until it is updated.
- [The first write after the update adds a wait for each stage that already waits for room] → That is the event's meaning: its time is when the stage came to wait.
- [A place launched in version 1 shows no stream or launch priority on its drive] → As today. A change of its priority shows from then on.

## Migration Plan

No store is changed or opened anew. The new build fills its tables again from the store's own log, as each build does (`every-copy-of-a-stores-tables-names-the-build-that-filled-them`).

Going back to an earlier flume once it has written version 8 is not clean: that flume does not know those starts, so it refuses the next run of a stage that has one, and the stage waits. The way out is forward, to a build that holds this change.
