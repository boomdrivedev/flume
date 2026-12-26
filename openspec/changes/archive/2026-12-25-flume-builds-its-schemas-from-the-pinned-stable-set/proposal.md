# Proposal

## Why

flume keeps a copy by hand of versions 1 to 5 of its store's schema, and a list by hand of the versions it writes, 1, 2, 4 and 5. Boomdrive Cloud defines and publishes those schemas, and production speaks versions 1 to 9. So a place's stream, its priority and its waits for room never reach its drive, and each new event waits for a second edit in flume (`a-tool-builds-each-schema-only-from-its-pinned-set`).

## What Changes

- flume's store's events are built from `stores/flume/` of the published schemas that flume pins, as flume host's socket already is from `sockets/flume-host/`. `crates/flume-events/schema/` goes.
- flume writes each version that the pinned set holds, 1 to 9 today. No list of versions is kept by hand, and flume reads no version's mark.
- `flume-events` names the maker's field of `v9.MoveSigned` beside that of `v1.MoveMade`, as the cloud names them.
- Each launch is committed as `v3.PlaceLaunched`, with its stream and priority, and each change of priority and each wait for room as its event of version 3. flume makes no `v1.PlaceLaunched`. It still reads the ones that stores hold.
- Each run's start is committed as `v8.StageStarted`, which says whether the run is an agent's or a command's. flume still reads `v1.StageStarted`.
- flume knows `v9.MoveSigned` and does nothing of it, as its published form says.
- The gate fails a schema file of an event or a message anywhere in flume's repository.
- An event that flume does not know stays as it is today: the read skips it with a warning, and does not fail.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-schema`: the schema is the pinned copy's; its versions and makers; the versions a launch and a run's start are made in; the older ones still read; a signed move known.
- `drive-store-profile`: each store opens speaking every version of the pinned set, and registers each event of it.
- `drive-stores`: one form of a launch, a change of priority and a wait for room, on every store; a run's start says what it runs; a refused launch holds its stream and priority.
- `host-socket-schema`: weir reads the pinned folder as it stands, and no mark is read.
- `seam-contracts`, `seam-fakes`: a store speaks every version flume-events gives, unless a test gives it fewer.
- `clause-coverage`: the events the suite selects, with the versions it passes over.
- `live-controls`, `deliveries`, `statechart-kinds`, `command-line`: scenarios that name a store's versions or a run's start.
- `the-gate`: a schema file of flume's own fails `root:fence`.

## Impact

- **Code**: `crates/flume-events`, `crates/flume-host-socket` (its check and tests), `crates/flume-seams`, `crates/flume-fakes`, `crates/flume-core`, `crates/flume-conformance` and `crates/flume`; `check-fence.sh`'s rules under `.config/ast-grep/`; `moon.yml` of `events`, `flume` and the root; `devenv.yaml` and `devenv.nix`, whose pin stays and whose comments change; `CLAUDE.md`, `README.md` and the site's page on state.
- **Drives**: a drive's page starts to show each new place's stream, priority and waits for room, and which runs are a command's.
- **Dependencies**: none moves. The weir that flume pins reads all nine versions.
- **Going back**: see design.md, "Migration Plan".
