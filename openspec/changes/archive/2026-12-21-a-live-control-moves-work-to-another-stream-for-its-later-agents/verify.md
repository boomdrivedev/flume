# Verify: a-live-control-moves-work-to-another-stream-for-its-later-agents

The verify stage's report on
`change/a-live-control-moves-work-to-another-stream-for-its-later-agents`
at `182aecb47`, cut from `bolt/flume-schedules-each-agent-from-declared-settings`
at `2e8b0205d`. The bolt is still at `2e8b0205d`, so the archive writes
onto the specs that the bolt holds.

## The checks

`sluice exec bolt/flume-schedules-each-agent-from-declared-settings` ran
once in the place, with no command after it. It ran the gate's checks
for what the head touched since `2e8b020` on the bolt, and left out
`site:release`, which runs only in `forge`.

It passed: `passed: 29 tasks`, exit 0, with 29 results recorded under
their keys for `182aecb`. moon completed 30 tasks, 3 of them cached.
sluice had recorded no result for `conformance:coverage`, `core:lint`
and `site:build` when it replayed them, so it ran them again, and all
three passed.

| Project | Tasks |
|---|---|
| `conformance` | `format`, `lint`, `test`, `calls`, `coverage` |
| `core` | `format`, `lint`, `test` |
| `events` | `format`, `lint`, `test`, `schema-generated` |
| `fakes` | `format`, `lint`, `test` |
| `flume` | `format`, `lint`, `test`, `calls` |
| `nix` | `typecheck`, `test` |
| `plugin-claude` | `test` |
| `root` | `format`, `fence`, `changes` |
| `seams` | `format`, `lint`, `test` |
| `site` | `install`, `build` |

No test failed. The counts were: `events:test` 60 over its 6 suites,
`seams:test` 180, `core:test` 144, `fakes:test` 5 and 99, `flume:test`
1266 over its 16 suites (2 ignored), `conformance:test` 52 with
`the_engine_passes_its_scenarios`, `flume_host_does_each_live_control`
and `the_drive_store_agrees_with_status`, `conformance:calls` 1,
`flume:calls` 6, `root:fence` 8, `plugin-claude:test` 22, and
`nix:test` and `nix:typecheck` "every case holds".
`events:schema-generated` found the generated Rust to be what weir
writes from the schema. `conformance:coverage` found every clause cited
by the suite's 1690 scenarios. `root:changes` found 2 open changes, each
valid under `openspec validate --strict` and archiving to valid specs.
`site:build` built 18 pages, and all its internal links are valid.

## OpenSpec

- `openspec instructions apply --change a-live-control-moves-work-to-another-stream-for-its-later-agents --json`
  gives `state: all_done`. All 17 tasks, 1.1 to 5.1, are done.
- `openspec validate a-live-control-moves-work-to-another-stream-for-its-later-agents --strict`
  gives `Change 'a-live-control-moves-work-to-another-stream-for-its-later-agents' is valid`.
- The head's `openspec/specs` are the same as at the cut. The deltas
  rename two requirements (`drive-stores`, `streams`), modify
  requirements of six capabilities, add four to `live-controls`, and
  remove "A move is answered not done, since the launch fixes a place's
  stream" from it.

## The requirements and their scenarios

Each delta's requirements were read against the code and against the
tests that hold them. Every test named below exists and passed in the
checks. The tests that the tasks retire, `a_move_is_answered_not_done`,
`refused_move`, `a_live_controls_move_keeps_the_launchs_stream` and
`a_live_control_changes_no_place`, are gone, and so is `no_move`.

### live-controls (added, modified and removed)

"A move gives a live place the stream it asks":
`place_control` (`crates/flume-core/src/live_controls.rs`) sends a
`move` to `Engine::set_stream`. In one `Engine::update` of the place's
document, `set_stream` answers the record's words where the document
records the control. It answers done, saying nothing changed, where the
place runs in the stream already. It writes nothing and answers not done
with the check's words where `Engine::stream_taken` refuses. Otherwise
it gives the place the stream from `move` with its `control`, and pushes
a `ControlDone` whose words name the new stream and say that the running
agent stays where it opened.

| Scenario | Held by |
|---|---|
| A running change moved | `a_move_gives_a_running_change_a_new_stream` (`crates/flume-conformance/src/engine/live_controls.rs`): the controls are done twice. The store holds one answer, done, naming `personal`. Status gives `personal` from `move` naming `ctl-move`, and the document records no control |
| A move to the place's own stream | `a_move_to_the_places_own_stream`: done, its words "ran in the stream work already" and "nothing changed", and status gives `work` from `launch` |

"A moved place's running agent stays where it opened": each start
records `StartHeld::stream` (`crates/flume-core/src/start.rs`), and
status gives it as `AgentStatus::stream` (`status.rs`, `answer.rs`). The
queue counts each live start under its place's stream, so the agent
counts against the new stream.

| Scenario | Held by |
|---|---|
| The construct agent after the move | `a_move_gives_a_running_change_a_new_stream`: construct runs on in `work`'s session, status gives the agent `work`, and `work` and `personal` run 0 and 1, the construct's start among `personal`'s starts |
| The person's form of a moved agent | `a_moved_agents_stream_line` (`crates/flume/src/commands/print.rs`): `stream personal (from the move ctl-0003)`, and the session line ends `opened in the stream work` for a session of the stream's name and of the stream's word for the kind. An agent that opened in its place's stream, or whose start records none, names no stream of its own |

"A moved place's later agents start in the new stream": every start
reads `place.stream`, so it needed no change of its own (design 5).

| Scenario | Held by |
|---|---|
| The next stage after the move | `a_move_gives_a_running_change_a_new_stream`: the code agent opens in `personal`'s session, and status gives it `personal` |
| A waiting stage moved | `a_waiting_stage_moved_waits_in_the_new_stream`: the second fix's code starts in `personal`'s session while the first fix's runs on. The store holds one wait of it, begun before the move and ended at its start |
| The new stream's pool | `a_moved_places_later_agent_takes_the_new_pools_account`: code starts under `personal-1` from `strategy`, and construct keeps `work-1` |

"A move to a stream the host does not run, or that drains, is not
done": `Engine::stream_taken` (`crates/flume-core/src/launch.rs`) is the
one check that `stream_of` and `set_stream` both call. Its refusal of a
move names "the live control `<id>`'s move".

| Scenario | Held by |
|---|---|
| A stream the host does not run | `a_move_to_a_stream_the_host_does_not_run`: the controls are done twice, and the store holds one answer, not done, naming `nightly` and "is not declared by the host's configuration". Status gives `work` from `launch`, and the document records no control |
| A stream that drains | `a_move_to_a_draining_stream`: not done, naming `personal` and `ctl-drain`. Status gives `work` from `launch` |

"A place's control is done by the host that holds the place" (modified):

| Scenario | Held by |
|---|---|
| A place this host does not hold | `a_place_this_host_does_not_hold`, as before |
| A move of a place this host does not hold | `a_move_of_a_place_this_host_does_not_hold`: `ctl-move` is left, there is no answer in the log, and the store gives the launch's stream and the stream `work` |
| A place whose work is over | `a_place_whose_work_is_over`, which keeps its move: not done, "the work of the place … is over" |
| A place the store lacks | `a_control_of_a_place_the_store_lacks_is_said_once`, as before |

"The act's record decides a control's answer" (modified):

| Scenario | Held by |
|---|---|
| A restart before the answers, A place's record outlives its tidy, A refused answer | their tests as before, `a_refused_control_answer_is_committed_again` among them |
| A move done before a restart | `a_move_done_before_a_restart`: while the store refuses the answers, the document records the move. After the restart, `ctl-move` is answered done once, status gives `personal` from `move`, and the document records no control |

"A member's control reaches a place through flume host" (modified):

| Scenario | Held by |
|---|---|
| End to end | `a_live_control_reprioritises_a_place_through_flume_host`, as before |
| A move end to end | `a_live_control_moves_a_place_through_flume_host` (`crates/flume/tests/commands.rs`): the host declares `work` and `personal`, and the fix is launched with `--stream work`. After the commit, `flume store --json` gives `ctl-0001` answered done, the place's `stream` `personal` and its launch's `stream` null. `flume status --json` gives `{"name": "personal", "from": "move", "control": "ctl-0001"}` |

The removed requirement's scenario went with `a_move_is_answered_not_done`.

### streams (renamed and modified)

"A place's stream is chosen at its launch, and only a move changes it":
the scenarios from before are held by their tests in `streams.rs`,
`base_places.rs`, `sent_notes.rs` and `live_controls.rs`. Every
`StreamHeld` that these tests build gives `control: None`.

| Scenario | Held by |
|---|---|
| The stream fixed at the launch | its test as before: a selectors' edit moves no standing place |
| A live control's move of the place | `a_live_controls_move_of_the_place`: the place is in `work` from `host-repository` with the selector `{ repository = "/r" }`. The move is answered done. After the selectors give `/r` the stream `east`, code opens in `personal`'s session, and status gives `personal` from `move` naming `ctl-move` |

### stage-runs (modified)

"A stop-short may name the role it is for": `agent_acts.rs` reads a bare
role against `start.stream`, else the place's, and `listed_names` names
the refused list against that same stream.

| Scenario | Held by |
|---|---|
| A question for its own stream's ops, A question for another stream's role, A name outside the list, No address named | their tests as before |
| A role named after a move | `a_moved_agents_stop_short_names_its_own_streams_role`: construct in `east` is moved to `west`, and its stop-short naming `ops` is taken. The stage ends short, and the end stands pending for `east/ops` alone |

### drive-stores (renamed and modified)

"Status and the store agree on a place's stream, priority and waits":
`facts_of_status` (`crates/flume-conformance/src/engine/drive_store.rs`)
gives status's stream as `stream`, and `agreeing` leaves the launch's
stream out of the agreement.

| Scenario | Held by |
|---|---|
| Through a waiting place's life over the fakes | its scenario as before, now agreeing on the stream now |
| Through a move over the fakes | `through_a_move_over_the_fakes`: status and the store agree after the launch, the ask and the answer. Status gives `personal` after the move, and the store gives the launch's stream `work` and the stream `personal` |

### seam-contracts (modified)

"The drive store gives its live controls": the fold `Places`
(`crates/flume-events/src/places.rs`) keeps each move that a
`LiveControlAsked` asks. On the first `LiveControlAnswered` of that move,
where it is done and the place exists, the fold sets
`PlaceFacts::stream`. A later answer changes nothing.
`PlaceFacts::launched` sets `stream` to the launch's, and
`a_done_move_alone_gives_its_place_a_stream`
(`crates/flume-events/tests/places.rs`) holds the fold.

| Scenario | Held by |
|---|---|
| A control and its answers read back | `a_control_and_its_answers` (`crates/flume-conformance/src/seams/drive.rs`), over the fake and through `the_drive_store_profile_passes_the_drive_store_scenarios` over the profile. The first move, answered not done, leaves the place in `work`. The second, answered done by `hst-a`, gives the stream `personal` and the launch's stream `work`. That move's answer by `hst-b` takes 0 events |

### drive-store-profile (modified)

"The tables hold each live control and its answers": the `places` table
(`crates/flume/src/profiles/drive/livestore.rs`) gains `launch_stream`,
which `v3.PlaceLaunched` writes beside `stream`. Where an answer is
done, the materializer of `LiveControlAnswered` first sets `stream` from
the control's row in `controls`, but only for a control that names a
stream and has no answer yet. Then it inserts the answer. `places()`
reads `launch.stream` from `launch_stream`. This is the same rule as the
fold's.

| Scenario | Held by |
|---|---|
| A place with a move answered not done, A place with a move answered done | `the_tables_give_what_the_events_mean` (`crates/flume/tests/profiles/drive_livestore.rs`): the profile's `places` equals the fold's after each step |

### The held state and the site

- `StreamFrom::Move`, written `move`, and `StreamHeld::control`
  (`crates/flume-seams/src/host.rs`), and `StartHeld::stream`
  (`held.rs`), each leave none out of the JSON and read none where it is
  absent. `a_held_state_moved_by_a_live_control`
  (`crates/flume-seams/src/round_trip.rs`) holds them.
- `guides/agent-settings.md` says the following:
  - a move gives a standing place a new stream for its later agents;
  - the running agent stays in the session and terminal it opened in,
    and counts against the new stream;
  - a move to a stream the host does not run, or to one that drains, is
    not done, and a move to the place's own stream changes nothing;
  - no edit of the selectors moves a place.

  Its table of sources gives `move`, and the person's form and JSON form
  give the move's control.
- `reference/configuration.md` and the `--stream` row of
  `reference/commands.md` say that the launch's stream holds until a
  live control's move.
- `reference/state.md` says the following:
  - what a `move` does, in place of "A `move` is no act";
  - that the place's document records it in `done_controls` beside a
    priority;
  - that `places` holds `launch_stream` and `stream`, which a move's
    first done answer sets, in place of "No control changes a place's
    row";
  - that a place's `stream` gives `from` `move` with its `control`;
  - that each start records the `stream` its agent opened in, which a
    stop-short's bare role is read against.

## Observations

- `set_stream` checks the place's own stream before `stream_taken`. So a
  move to the stream that the place already runs in is done, with
  nothing changed, even where that stream drains for the place's drive.
  This follows decision 1's order, and the move changes nothing.
- A move into a paused stream is done, and the place's later agents
  wait on the pause, as the design's risks say.
- In the end-to-end test the place's launch holds no stream, since flume
  host's store speaks no version 3. The store still gives the place's
  stream now from the move's done answer, as the scenario says.
- The gate's selection did not include `root:specs`. The archive checks
  the specs that it writes.

## Verdict

The checks pass and the work holds. Every task is done, the change
validates strictly, and the work meets each requirement and scenario of
its six deltas. The change is archived with
`openspec archive a-live-control-moves-work-to-another-stream-for-its-later-agents --yes`.
