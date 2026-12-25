# Proposal

## Why

Flume keeps the state of each place in a file that about 124 sites of 34 modules change, each in its own way. A site can miss a check, act before it records, or lose an outcome when Flume stops. The accepted rule is that a thing's state comes from its events and that one function decides each change of it (`the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131`).

This is the first of the changes that together end that file. It builds the one function, the one writer and the queue that the others need, and proves what happens when Flume stops in the middle. It writes down for all of them where each fact goes. The second change, `each-change-of-flume-goes-through-the-one-function`, moves the remaining requests and changes over, after a review.

## What Changes

- **One function decides.** It takes a place's state and one request, one outcome or one piece of news. It answers the events to write and the acts to start, or a refusal with its reason. This change moves a place's making, its drop, its done, its tidy, a member's move and each act's end into it.
- **One function writes.** Every event of Flume goes through it. It refuses a host path, a secret and a repeat.
- **One queue for each place.** `flume host` takes one message of a place at a time, on weir's queue. Two places never wait for each other. Code that still decides in the old way sends each of its writes to this queue, so nothing writes a place beside it.
- **A computer acts only for its own places.** A drive's store holds the places of every computer of a team. `flume host` runs a queue, takes up an unfinished act and gives room only for the places that its own store of the host registers.
- **Acts run beside the queue.** Each act has an event before it, a time limit, and an event for its end, also when it fails. After a restart Flume looks at what an act did before it does it again.
- **Four commands ask `flume host`.** `flume launch`, `flume drop`, `flume done` and `flume tidy` no longer act in their own process, so a launch goes on where its command ends. Each refuses where no `flume host` answers, as today. The other commands follow in the second change.
- **A place's life and its acts are events.** That it was made, what its setup gave, that its work ended, that it was removed and that it was tidied are events of the drive's store. So are the start and the end of each act that the function begins.
- **The store of the host comes first.** A place's drive is committed there before the drive's store takes the launch.
- **A hook's word is never lost.** Each hook leaves its message in the place's folder also where no `flume host` answers. `flume host` commits it at its next start, and a status ask takes in each message that stands.
- **Two published forms.** Version 10 of the schema of Flume's store, and version 1 of `flume-host-store`, the schema of the store of the host, hold every event of the whole design, so that each is published once. Flume writes the newest form of an event alone, and reads each older form that a store holds.
- **Work has no hold.** The command `flume hold`, a launch's `--hold` and `--hold-submission`, the move `hold` and the state of a stage on hold are gone. **BREAKING** for a caller that uses them. Work that does not run says what it waits for (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`).
- **A place can wait on named work.** The function has the states and rows for an answer that names the work that comes first: what ends such a wait, when the place asks again, and the refusal of a circle. A base place waits on its live units by name and never stalls. The commands and the events of an answer's waits follow in later changes.
- **A launch goes on from the right branch.** A launch of the drive takes up the branch of its own unit with no head named. A caller that names a head takes up the branch that the kind and the name give, whoever made it. A kept branch of a unit that ended moves aside with every commit and blocks no launch of the drive.
- **The file stays for now**, and holds only the facts that have not moved. One table in the code says where each fact of a place lives.

## Capabilities

### New Capabilities

- `place-decisions`: how Flume decides each change of a place: the function, the writer, the queue, the acts beside it and what happens to them at a restart.
- `host-store-schema`: the events of Flume's store of the host, which never leaves the computer.

### Modified Capabilities

- `held-state`: a place's file is written by the place's queue, after the stores, and holds no fact that has moved.
- `drive-stores`: no question is held; only a place's queue commits its events, a turn counts once the drive's store holds it, a host acts only for the places that it registered, a place's drive is in the store of the host before its launch, and a launch goes on without its command.
- `drive-store-schema`: version 10, its events and the older forms.
- `caller-acts`: nothing is kept back by a hold; a launch, a drop, a done and a tidy are asked of `flume host`, by an id.
- `command-line`: no command takes a hold; a hook leaves its message in the place's folder whether or not `flume host` answers.
- `settling`: no hold keeps a submission or a stage back; a status ask takes in each message that stands when it arrives.
- `question-moves`: a member's move is claimed in the place's own turn, and no question takes a hold.
- `caller-waits`: work has no hold; a stage that its kind has wait is a question to the caller.
- `launching`: which branch a launch takes up, and which moves aside.
- `base-places`: a base place waits on its units by name and never stalls while one is live.
- `seam-contracts`: the place seam moves a branch aside; a launch holds no hold.
- `launch-offers`: an offer that asks for a hold is refused.
- `claude-code-plugin`, `end-delivery`, `place-line`, `place-status`, `running-through`, `streams`, `telemetry`, `the-list`: none of them gives or takes a hold.

## Impact

- `crates/flume-core`: a new module `machine`; each module that writes a place's state.
- `crates/flume-events`: the generated Rust of version 10 and of `flume-host-store`.
- `crates/flume`: the drive store's profile, the socket, the resident and the commands.
- `crates/flume-seams`, `crates/flume-fakes`, `crates/flume-conformance`: the store seam, its fake and the scenarios.
- `site`, `plugins`: the pages, the help and the skills that name a hold.
- Depends on `flume-builds-its-schemas-from-the-pinned-stable-set`, on Boomdrive Cloud's published set that holds the two schemas, and on weir's version that holds the queue.
