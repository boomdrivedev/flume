# Proposal

## Why

Flume keeps the state of each place in a file that about 124 sites of 34 modules change, each in its own way. A site can miss a check, act before it records, or lose an outcome when Flume stops. The accepted rule is that a thing's state comes from its events and that one function decides each change of it (`the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131`).

This is the first of the changes that together end that file. It builds the one function, the one writer and the queue that the others need, and it writes down for all of them where each fact goes.

## What Changes

- **One function decides.** It takes a place's state and one request, one outcome or one piece of news. It answers the events to write and the acts to start, or a refusal with its reason. Today's checks move into it.
- **One function writes.** Every event of Flume goes through it. It refuses a host path, a secret and a repeat.
- **One queue for each place.** `flume host` takes one message of a place at a time, on weir's queue. Two places never wait for each other. The lock of each place and the compare-and-set loop go.
- **Acts run beside the queue.** Each act has an event before it, a time limit, and an event for its end, also when it fails. After a restart Flume looks at what an act did before it does it again.
- **Commands ask `flume host`.** A command no longer acts in its own process. **BREAKING** for a host where `flume host` does not run: the command refuses before it does anything, as it does today for a write to the store.
- **A place's life and its acts are events.** That it was made, what its setup gave, that its work ended, that it was removed and that it was tidied are events of the drive's store. So is each act's start and end.
- **The store of the host comes first.** A place's drive and a start's hold are committed there before the drive's store takes the launch or the start.
- **A hook's word is never lost.** Each hook leaves its message in the place's folder also where no `flume host` answers. `flume host` commits it at its next start, and a status ask takes in each message that stands.
- **Two published forms.** Version 6 of the schema of Flume's store, and version 1 of the schema of the store of the host, hold every event of the whole design, so that each is published once.
- **The file stays for now**, and holds only the facts that have not moved. One table in the code says where each of the 321 facts lives.

## Capabilities

### New Capabilities

- `place-decisions`: how Flume decides each change of a place: the function, the writer, the queue, the acts beside it and what happens to them at a restart.
- `host-store-schema`: the events of Flume's store of the host, which never leaves the computer.

### Modified Capabilities

- `held-state`: a place's file is written in the place's turn, and holds no fact that has moved.
- `drive-stores`: only a place's queue commits its events, a turn counts once the drive's store holds it, and a place's drive is in the store of the host before its launch.
- `drive-store-schema`: version 6 and its events.
- `caller-acts`: a command asks `flume host` for each act, by an id.
- `command-line`: a hook leaves its message in the place's folder whether or not `flume host` answers.
- `settling`: a status ask takes in each message that stands when it arrives.
- `question-moves`: a member's move is claimed in the place's own turn.
- `agent-processes`: a start's hold is committed to the store of the host before its program starts.

## Impact

- `crates/flume-core`: a new module `machine`; each module that writes a place's state.
- `crates/flume-events`: version 6, the host's schema, their generated Rust.
- `crates/flume`: the drive store's profile, the socket, the resident and the commands.
- `crates/flume-seams`, `crates/flume-fakes`, `crates/flume-conformance`: the store seam, its fake and the scenarios.
- Depends on Boomdrive Cloud's published set that holds the two schemas, and on weir's version that holds the queue.
