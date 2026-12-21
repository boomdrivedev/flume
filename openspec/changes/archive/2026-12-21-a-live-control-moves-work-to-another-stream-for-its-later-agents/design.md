# Design

## Context

See proposal.md, Why. On this bolt flume host does each live control in
`Engine::answer_controls` (`crates/flume-core/src/live_controls.rs`).
A control of a place goes to `place_control`. It answers done where the
place's document records the control (`done_controls`), not done where
the place's work is over, and leaves it where this host holds no
document. A `reprioritise` is done by `Engine::set_priority`
(`room.rs`): one `Engine::update` of the place's document that changes
the priority and pushes a `ControlDone`. A `move` goes to `no_move`,
which answers not done and writes nothing.

A place's stream is `PlaceRecord::stream`, a `StreamHeld` of its name,
`from` (`StreamFrom`) and the selector that gave it
(`crates/flume-seams/src/host.rs`). `Engine::stream_of` (`launch.rs`)
takes it once at the launch, by the order, and then checks it: the host
runs it (`host_streams`, the declared streams, the attached drives' own
and `default`), and it does not drain for the launch's drive. Every
later read takes `held.place.stream.name`: the queue counts each live
start under it and puts each waiting stage in its queue (`room.rs`), and
a start takes its pool, account, session, terminal and settings from it
(`start.rs`, `accounts.rs`, `terminals.rs`, `settings.rs`). A start
records its session, terminal and label (`StartHeld`), and status reads
a running agent's session and terminal from its start. A stop-short
reads a bare role as `<place's stream>/<role>` (`agent_acts.rs`,
`prompt.rs`), against the addresses the start's prompt listed
(`may_name`).

flume's store holds the move as `LiveControlAsked` and its answer as
`LiveControlAnswered`, both of version 1. The fold `Places`
(`crates/flume-events/src/places.rs`) and the LiveStore profile's
materializers (`crates/flume/src/profiles/drive/livestore.rs`) change no
place for either. `PlaceFacts` gives the launch's stream in
`launch.stream` alone. The fake drive store folds its log with
`Places::of`.

The store is reached through the drive store seam
(`crates/flume-seams/src/drive.rs`), whose LiveStore profile binds it.
The streams, starts and status are flume's own. No tool is reached
outside that profile, and no profile is added or chosen
(`code-outside-a-profile-names-no-tool@b5d4362bd9a3`).

Claims this design relies on:

- `a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents@bab1931c718f`:
  the move, its checks, the running agent, the later agents, and the
  store's stream as the newest done move's, else the launch's.
- `flume-host-does-each-live-control-and-each-host-answers-it@e969c0a85280`:
  the host that holds the place does its move, once, in the store's
  settled order.
- `flume-host-does-each-live-control-once-and-its-record-decides-the-answer@08d0fb62ba1f`:
  the move writes the place's new stream in the place's document with
  its record; a move refused records nothing; a move answered done never
  leaves its later agents in the stream before it.
- `flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone@475dbdc77460`:
  one function takes a place's stream, at the launch and at the move. A
  live control is a declared setting.
- `each-place-runs-in-one-stream-that-the-host-declares@638e4fd3bc14`
  and `a-launch-fixes-what-its-place-runs@a0550184dd3e`: the launch, the
  host's settings or a move name the stream, and nothing else after the
  launch changes it.
- `a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place@b27be51eea9d`:
  a draining stream takes no new place of its drive, so it takes no
  move either.
- `flumes-store-records-each-wait-for-room-and-each-priority@f854b7e2a282`:
  the move is recorded by the control and its done answer, and a wait
  for room holds no stream.
- `each-event-of-a-place-holds-its-own-facts@bde0230e4ee6`: the fold and
  the materializers take the same steps for `LiveControlAnswered`.
- `every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`:
  a copy filled by an earlier build is built again from the log.
- `each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened@679781b200d1`,
  `an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place@c459df1810b1`
  and `a-label-is-a-share-of-its-streams-agents-and-nothing-more@41116bca447c`:
  where the running agent and the later agents open, and the label they
  count toward.
- `each-prompt-gives-its-agent-the-one-way-to-stop-short@0ac61ac5fed5`
  and `a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares@ed60736177a3`:
  a stop-short names the roles its prompt listed.
- `status-gives-each-fact-of-each-place-with-where-it-came-from@7e50244ba64a`:
  status names the move that gave the stream.
- `every-act-of-flume-is-safe-to-repeat@ce357261788a` and
  `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@b4d27277bb7b`:
  the move done twice, and an earlier release's read of a moved
  document.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: the
  module comments of `live_controls.rs` and `places.rs` say the move.

## Goals / Non-Goals

**Goals:**

- A move done once, through the place's document, by the host that
  holds the place, with the same checks as a launch's stream.
- The running agent untouched where it runs; every later read of the
  place takes the new stream.
- The store, the fake and the profile give one stream for a place.

**Non-Goals:**

- A new event or schema version for the move.
- A command of flume's that moves a place. The tests commit
  `LiveControlAsked` as the store's sync brings it.
- The drive's page and the cloud's reading of the store, which
  boomdrive-cloud builds.
- A stream taken again at each start from the selectors.

## Decisions

### 1. The move is one write of the place's document

`place_control` sends a `move` to a new `Engine::set_stream(place,
stream, control)`, beside `set_priority`. In one `Engine::update` of the
place's document it:

1. answers the record's words where the document records the control;
2. answers done, its words saying that nothing changed, where the place
   runs in the stream asked, and records the control;
3. takes the stream through decision 2's check, and where it refuses,
   writes nothing and answers not done with the check's words;
4. otherwise sets `place.stream` to the stream asked, from `move`,
   naming the control, pushes a `ControlDone` with words that name the
   new stream and say that the running agent stays where it opened, and
   answers done.

`place_control` keeps its order before it: recorded, the work over, no
document here. Before the answer, `kept_then` brings the place alone
into line, as for a reprioritise. A move commits no event of its own, so
there is nothing more to commit. `no_move` goes. The module comment and
`answer_controls`' say what a move does.

Not taken: a new event such as `PlaceStreamChanged`. The control and its
answer hold the move, and a new event needs a new version of the schema
(the decision's option 2).

### 2. One check of a stream, at the launch and at the move

`stream_of` keeps the order and hands the stream it takes to a new
`Engine::stream_taken(stream, drive)`. That function holds the check
that `stream_of` holds now: the host runs the stream, and it does not
drain for the drive. The move builds its `StreamHeld` from `move` and
passes it to the same function with the place's drive. Its refusal
names the stream and what asked it: the launch, the selector, the drive,
or the live control's move. A drain's refusal names the drain's control.

Not taken: a check of the move's own in `live_controls.rs`. Two
functions that decide whether a stream can be a place's could drift
apart, which `flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone`
names as a breach.

### 3. Where a moved stream came from

`StreamFrom` gains `Move`, written `move`, and `StreamHeld` gains
`control`, the id of the live control whose move gave the stream, left
out of the JSON where none and read as none where a record holds none.
Status gives both. The person's form prints `stream <name> (from the
move <control>)`. A later move replaces both. `launched_of` reads the
place's stream only at the launch's commit, before any move, so the
store's launch keeps the launch's stream.

Not taken: keeping `from` as the launch's and adding a field for the
move beside it. A reader of `from` would name a source that no longer
decides the stream.

### 4. The running agent keeps the stream it opened in

`StartHeld` gains `stream`, the stream its agent opened in, written at
each start and read as none in a start written before. The running agent
needs nothing else:

- The queue counts each live start under its place's stream, so the
  agent counts against the new stream from the move, toward its start's
  label where the new stream gives that label a share.
- Its session and terminal are its start's.
- `agent_acts.rs` reads a bare role of its stop-short against its
  start's stream, else the place's, and `listed_names` names the list
  the same way. The roles its prompt listed are that stream's.
- `AgentStatus` gains `stream`, its start's. `where_line` in
  `crates/flume/src/commands/print.rs` names it for a session a stream
  names for a kind or a stage, and ends the session line with
  `opened in the stream <stream>` where it differs from the place's.

Not taken: counting the running agent against the stream it opened in.
The claim counts it against the new stream, so the old stream's room
goes to its other places at once.

Not taken: reading a stop-short against the place's new stream. The
running agent's prompt listed the old stream's roles, so its bare role
would be refused or reach another stream's role.

### 5. Later agents take the new stream with no change

Every start reads `place.stream`, so the next start takes the new
stream's session, terminal, pool, account and settings, and a waiting
stage waits in the new stream's queue. `RoomWaitBegan` holds no stream,
so the wait in the store goes on and keeps its time in the order. A
carried conversation keeps its account only where the new stream's pool
declares it, as `choose_account` reads it now. A role's run keeps its
address, `role`, which names its recipient and not where it runs.

### 6. The store gives the stream of the newest done move

`PlaceFacts` gains `stream`, the place's stream now, read as none from
facts that lack it, and `PlaceFacts::launched` sets it to the launch's.
`Places` remembers each `LiveControlAsked` of a `move`, by its id, with
its place and stream, and each move answered. The first
`LiveControlAnswered` of a move it remembers, where done and the place
is held, sets the place's `stream`. Every later answer of that move
changes nothing, as `Controls::admit` takes none. `Places::admit` takes
the control events as before.

The LiveStore profile's `places` table gains `launch_stream`, which
`v3.PlaceLaunched` writes beside `stream`. `LiveControlAnswered`'s
materializer first sets `stream` from the move's row in `controls`,
where the answer is done, the control is a move and the store holds no
answer of it yet, and then inserts the answer. `places()` reads
`launch.stream` from `launch_stream` and `stream` from `stream`. A copy
filled by an earlier build is built again from the log, so no copy holds
the old columns. The fake reads it through `Places::of`.

In the conformance suite, `facts_of_status` gives status's stream as
`stream`, and `agreeing` leaves the launch's stream out of the
agreement, since status gives none. `unstreamed` clears `stream` as it
clears the launch's.

Not taken: a store's stream that only the host keeps.
`flumes-store-records-each-wait-for-room-and-each-priority` names it as
a breach.

## Risks / Trade-offs

- [A moved place's carried conversation changes its account where the
  new stream's pool does not declare the old one] → The decision names
  it as its one bad consequence. Status gives the start's account and
  its pool.
- [An earlier release reads a moved place's document as one it cannot
  read] → It names the document and writes nothing over it. The document
  reads again once the host runs this version.
- [The drive's page shows the launch's stream until boomdrive-cloud
  reads the done move] → The store gives the stream now. The page's
  reading is boomdrive-cloud's change.
- [A move into a paused stream is done, and its later agents wait on the
  pause] → The claims refuse only a stream the host does not run and one
  that drains. The wait names the pause.

## Migration Plan

A place standing at the upgrade keeps its stream. A move that an earlier
version answered not done stays answered. A member asks it again. The
LiveStore copy of each store is built again from its log at its first
opening by this build. Nothing is written by hand. Rollback is the
earlier flume. Its tables are built again from the log by its own build.
It answers a new move not done, and names a moved place's document as
one it cannot read.
