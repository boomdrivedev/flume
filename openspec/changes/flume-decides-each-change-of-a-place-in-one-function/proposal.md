# Proposal

## Why

The accepted rule is that a thing's state comes from its events and that one function decides each change of it (`the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131`). A file of a place's state that many sites change breaks it: a site can miss a check, act before it records, or lose an outcome when Flume stops.

This change gives Flume the one function, one queue for each place and the stores as the one record. It proves what happens when Flume stops in the middle of an act.

## What Changes

- **One function decides.** It takes a place's state, one ask and the time, and answers the next state or a refusal with its reason. Every change of a place is one: the requests, the runs, the merges and the statecharts.
- **A place's state is what its events give.** Flume keeps no document of a place. A change that no event says is refused, naming the fact. One list names the facts that no event says, with where Flume reads each again after a start.
- **One queue for each place.** `flume host` decides one ask of a place at a time, on weir's queue. Two places never wait for each other.
- **The store of the host holds what only this computer needs,** and is written first. A place's drive and what names a start's processes are committed there before the drive's store takes the turn. The accounts, the watch, the notes, the live controls, the kept branches, the repositories and the terminals' records are its events too.
- **A computer acts only for its own places,** those that its own store of the host registers.
- **Acts run beside the queue.** Each act has an event before it, a time limit, and an event for its end, also when it fails. After a stop Flume looks at what an act did before it is done again.
- **Every command that builds a core asks `flume host`.** The command sends itself with an id and acts on nothing in its own process, so it goes on where its terminal ends, and is done once however often it is asked. **BREAKING** where no `flume host` runs: the command refuses and changes nothing.
- **A launch can have an id of its caller's.** `flume launch --id` makes one place for that id, however often it is asked, and Flume finishes the place where `flume host` stopped while it was made.
- **A hook's word is never lost.** Each hook leaves its message in the place's folder also where no `flume host` answers. `flume host` commits it at its next start, and a status ask takes in each message that stands. `flume status` names one that does not read.
- **An end reaches its caller from its commit,** with the cloud away too, and once, whatever number the cloud's order gives it.
- **No store takes a secret, and no drive's store takes a path of the computer.** A message to an agent keeps its exact words in the store of the host.
- **Two published forms.** Version 10 of the schema of Flume's store, and version 1 of `flume-host-store`, the schema of the store of the host.
- **Work has no hold.** The command `flume hold`, a launch's `--hold` and `--hold-submission`, the move `hold` and the state of a stage on hold are gone. **BREAKING** for a caller that uses them. Work that does not run says what it waits for (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`).
- **A launch that names a head** takes up the branch that the kind and the name give, whoever made it.
- **A new version starts with no state of a place** (`an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc`). **BREAKING**: no code reads the files of the version before.

Put off until Flume is on main, since no work that lands before then needs it: an answer that names the work that comes first, a base place's waits on its units by name, a launch that finds its own unit's branch with no head named, and a kept branch that moves aside.

## Capabilities

### New Capabilities

- `place-decisions`: how Flume decides each change of a place: the function, the fold, the queue, the acts beside it and what happens to them at a stop.
- `host-store-schema`: the events of Flume's store of the host, which never leaves the computer.

### Modified Capabilities

- `held-state`, `store-profile`, `seam-contracts`, `seam-fakes`: a place's state is read from its events, and the store of files holds its materials and messages.
- `drive-stores`, `drive-store-schema`, `drive-store-profile`, `drive-repositories`: version 10, the store of the host beside each drive's, and who writes what.
- `deliveries`, `end-delivery`, `message-delivery`: an end is read from its commit, and a message is a delivery of the store of the host.
- `caller-acts`, `command-line`: each command is asked of `flume host`, once for its id, and no command takes a hold.
- `launching`, `launch-offers`, `base-places`: a launch's id, its end when it is cut off, which branch it takes up, and an offer that asks for a hold.
- `settling`, `tidying`, `start-integrity`, `stage-runs`, `command-stages`, `running-through`, `statechart-kinds`: what a settle reads after a stop, and what a run's events say.
- `caller-waits`, `question-moves`, `live-controls`: work has no hold, and a move is claimed, taken and answered by its events.
- `agent-observation`, `agent-processes`, `claude-code-plugin`, `terminal-profiles`, `stream-terminals`: a start's record, its processes, its hooks' messages and the terminals' records.
- `role-waking`: a role's run is found by its role, whatever its place is named.
- `clause-coverage`: the suite selects the events of version 10.
- `account-pools`, `sent-notes`, `kinds-profile`, `place-line`, `place-relay`, `place-status`, `streams`, `telemetry`, `the-list`: each reads its facts from the stores, and none gives or takes a hold.

## Impact

- `crates/flume-core`: the module `machine`, and each module that changes a place.
- `crates/flume-events`: the generated Rust of version 10 and of `flume-host-store`.
- `crates/flume`: the drive store's profile, the socket, `flume host`, the commands and the hooks.
- `crates/flume-seams`, `crates/flume-fakes`, `crates/flume-conformance`: the store seams, their fakes and the scenarios.
- `site`, `plugins`: the pages, the help and the skills.
- Depends on Boomdrive Cloud's published set that holds the two schemas, and on weir's version that holds the queue and one position for each writer.
