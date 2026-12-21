# Design

## Context

See proposal.md, Why. On this bolt:

- `Queue::wants` (`crates/flume-core/src/room.rs`) gives the room a
  stage of a stream is short of, in this order: the stream's bound, the
  room its other labels hold reserved (`KeptFree`), its pool's accounts,
  then the host's bound. `Waiting::wants` puts a live control's pause
  before them. `host_status` gives each entry of the queue
  `waiting.wants(&queue).unwrap_or(RoomWanted::Host)`, so a stage that
  no want holds, which waits its turn or on a process of its
  conversation (`Waiting::session`), reads as short of the host's room.
- `Queue::must_wait` holds a stage due to start where a stage of
  another place stands before it in `start_order`, runs, waits on no
  process and wants no room. `start_waiting` claims, in that order, the
  first stage with no want and no process. Neither reads which want a
  stage has, only whether it has one.
- A stage on hold or on a failed readiness is no entry of the queue.
  `waiting_on` (`crates/flume-core/src/status.rs`) gives the place's
  first such stage as its one move waited on.
- `PlaceRecord` keeps `brief` and `params`, and status gives neither.
  `HeldState::priority` keeps no source. `AccountHeld` keeps its pool's
  name, and `Host::pool_for` gives a `PoolNamed` with its `PoolFrom`
  that `Queue::stream_pools` drops.
- `crates/flume/src/host/socket.rs`'s `lacks` maps each want to
  `v4::WaitingStageLacks`, whose pinned schema names `host`, `stream`,
  `label` and `pool` alone.

The sibling change `a-live-control-moves-work-to-another-stream-for-its-later-agents`
on this bolt builds a stream's move: `StreamFrom::Move`,
`StreamHeld::control`, `StartHeld::stream`, the agent's stream in
status, and the store's stream now. This change touches none of them.
Where both edit `answer.rs`, `status.rs` and `print.rs`, the second to
land takes the other's fields beside its own.

No tool is reached: the reasons, the sources and the input are flume's
own facts, read through the `Host` and `Store` seams of
`crates/flume-seams/`. So no seam's profile is added or chosen
(`code-outside-a-profile-names-no-tool@b5d4362bd9a3`).

Claims this design relies on:

- `status-gives-each-fact-of-each-place-with-where-it-came-from@7e50244ba64a`,
  and its proposed version `@f374b82db4ee` in the narrative
  `flumes-status@bd89b19d8572`: the reasons, their order, the input, and
  each setting with its source. The proposed version adds a failed
  readiness and a process of the stage's conversation to the list, in
  the order this design gives. Until a person accepts it, those two
  reasons depart from the accepted version's list of five. The accepted
  version breaks on a waiting stage given with no reason, and each of
  the two is a wait that flume holds today, so each needs a reason that
  is neither room nor a turn.
- `flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone@475dbdc77460`:
  each choice is one function, and status gives each with the setting
  that decided it; so one count of the stages ahead serves the start and
  status.
- `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it@19bd91aca075`:
  the bounds, the order and the pass-over, which this change keeps.
- `a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place@b27be51eea9d`,
  `a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it@b496706a3f5f`,
  `a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on@5d038e33af26`
  and `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one@9896b265f6f0`:
  the waits that each reason names.
- `a-label-is-a-share-of-its-streams-agents-and-nothing-more@41116bca447c`:
  the room past other labels' reserved share.
- `flume-chooses-an-account-at-each-start-under-the-room-lock@d8b15625e135`
  and `accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one@311fc9ffbc97`:
  a start's pool, the stream's or the host's, recorded with its account.
- `each-place-runs-in-one-stream-that-the-host-declares@638e4fd3bc14`:
  a stream's pool and its source.
- `flume-host-does-each-live-control-once-and-its-record-decides-the-answer@08d0fb62ba1f`:
  a reprioritise records its control in the same write that sets the
  priority and its source.
- `flumes-store-records-each-wait-for-room-and-each-priority@f854b7e2a282`:
  what the store holds already; a stage's `waits` gives since when its
  wait began, the time that `RoomWaitBegan` holds.
- `status-reads-each-fact-where-it-lives-and-changes-nothing@9a506b02ad2a`:
  status reads the queue once and writes nothing.
- `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`:
  every field and tag stays; the form gains fields and tags.
- `a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes@4f77e827aca0`:
  `waiting_on` keeps the place's one move.
- `the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds@2b850179b122`
  and `a-launch-carries-parameters-that-flume-never-reads@5a6546679164`:
  the brief is given whole as kept, and the parameters only by their
  file, which flume does not read.
- `the-cloud-shows-flumes-own-start-order-of-the-waiting-stages@1c30b327f954`
  and `flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions@0f1153b309b4`:
  the socket's `lacks`, which keeps the order and the four words.
- `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@b4d27277bb7b`
  and `an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc`:
  a document written before reads with the defaults below.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: each
  doc comment this change writes names the claim it keeps.

## Goals / Non-Goals

**Goals:**

- One reason for each stage that waits to start, from one read of the
  queue, the same in the stage's `waits`, its entry and the socket.
- Each choice's setting with its source in status: the pool and the
  priority beside the stream and the label that status gives already.

**Non-Goals:**

- A change to what starts or when. The order of the wants changes only
  which want status names. `must_wait` and `start_waiting` read whether
  a stage has one, and keep their answers.
- The list's line, which keeps `waits on the host` or `waits on its
  caller`.
- A new version of the host socket's schema, which the cloud publishes.
- The store: no event and no version is added.

## Decisions

### 1. The order of the reasons

`Waiting::wants`, the want a stage waiting for room has, takes this
order: its conversation, where `Waiting::session` holds, from the
stage's `RoomWait::live` and `live_unread`; the pause; then
`Queue::wants`, whose order becomes the stream's bound, the labels'
reserved room, the host's bound, then the pool. A hold and a failed
readiness are states of their own, so they come before every want.

The host's bound moves before the pool because both are room of the
host's to give: the accepted list puts room before an account. The
conversation comes first among the wants because nothing of the host's
frees the stage while the process runs.

Not taken: the conversation after the account, as the last wait before
the turn. Status would then give a stage whose process runs as short of
an account, which the account's reset would not end.

### 2. The turn, and one count of the stages ahead

`Queue` gains one function that counts, for a standing, the stages of
other places before it in `start_order` that run, wait on no process
and want no room. `must_wait` waits where that count is above zero, as
it waits now where any is. Status gives an entry with no want the turn
with that count, so the count status gives is the one that held the
start. A count of zero says the next settle starts the stage, which
happens between a change of the bounds and the settle that reads it.

`RoomWanted` gains `turn { ahead }` and `conversation { processes,
unread }`, and `host` gains `bound`, read as none where an earlier
status holds none. Its tag stays `room`, since callers match on it.
`Queued::wants` is never the host's room by default.

Not taken: a second field beside `wants` with the new reasons. Two
fields would give two reasons for one stage, and the old one would stay
wrong.

### 3. A stage's `waits`

`StageStatus` gains `waits`, a new `StageWait`, tagged `on`:
`hold { words, since }`, from the stage's hold;
`readiness { words, since }`, from the failed step as `waiting_on`
words it; and `host { wants, since }`, the want of the stage's entry in
the queue and its `since`. `Engine::status` reads the queue once,
before the places, and hands each place's stage its entry; `host_status`
takes that same queue. `place_status`, for one place alone, reads it
once too. `waiting_on` and `waits_on_session` stay as they are.

The person's form gives the stage's line `waits:` and the reason's
words, and the queue's line `waiting for room: ... , waits:` and the
same words, in place of `short of`. `RoomWanted::words` gives the words
that the specs' scenarios name.

Not taken: the reason under the place alone. A statechart place has a
session for each live stage, and several may wait at once.

### 4. A stream's stages on their callers

`Queue` gains, from the same read of every place, each stage of a live
place that is on hold or waits on its readiness, with its stream. Each
`StreamStatus` gains `waiting_on_caller`, those of its places, each with
its place, stage, label, priority and `waits`, earliest `since` first.
The person's form gives them under the stream after its queue, as
`waiting on its caller:`. The host's `queue` keeps only the stages that
wait for room, since the cloud reads it as the start order.

### 5. The input, the priority's source and the pool's

`PlaceStatus` gains `brief` and `params`, as `PlaceRecord` keeps them.
The person's form gives `brief:` with its first line and `parameters:`
with the file.

`HeldState` gains `priority_from`, a `PriorityHeld` with `from` and,
for a control, `control`, read as `launch` where a document holds none.
`Launch` gains the same, which serde neither reads nor writes, so only
flume sets it: `launch_fix` and `launch_notes` give `origin`, a role's
run `role`, an offer's launch `offer`, and a caller's launch leaves it
`launch`. `set_priority` writes `caller`, or `control` with the
control's id, in the write that sets the priority. `PlaceStatus` gains
`priority_from`. The person's form gives the source beside a priority
it names.

`Queue::stream_pools` keeps each stream's `PoolNamed`. `AccountHeld`
gains `pool_from`, which `choose_account` records, left out of the JSON
where none, as in a start recorded before. `StreamStatus` gains
`pool_from`. The person's form names the agent's pool as `the stream's
pool <name>` or `the host's pool <name>`.

Not taken: a priority's source computed from the store's events. The
store holds the change and not who made it, and status reads the
document.

### 6. The socket

`lacks` gives `host` for `turn` and `conversation`, as the fallback
gave for both before, and matches `host` by its tag whatever its bound.
Version 4 names no other room, and its schema is the cloud's.

## Risks / Trade-offs

- [The person's form and every scenario that read `short of` or a unit
  `RoomWanted::Host` change] → Each test that names them is updated in
  the task that changes the words or the variant.
- [The host's room now comes before the pool, so a stage short of both
  reads as short of the host's room] → That is the accepted order. No
  start changes, since starts read only whether a want holds.
- [The sibling change edits the same files] → The fields differ. The
  second to land merges the two, and the engine's scenarios of both
  hold.
- [The proposed claim version may be rejected] → The two extra reasons
  then depart from the accepted list, and a new version of this change
  takes the person's ruling.

## Migration Plan

A document written before reads its priority from `launch` and each
start's pool with no source. A status written before reads with no
`waits`, no `waiting_on_caller` and a host's want with no bound. An
earlier release reads a document this one wrote and drops the two
sources, which it does not know. Nothing is written by hand.
