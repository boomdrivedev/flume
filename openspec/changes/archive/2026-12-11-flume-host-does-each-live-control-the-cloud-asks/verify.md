# Verify: flume-host-does-each-live-control-the-cloud-asks

Checked on 2026-12-11 at `change/flume-host-does-each-live-control-the-cloud-asks`
081aaa30d, with the worktree clean. The branch was cut from
`bolt/a-machine-does-each-live-control` at 9af0b9309, and that is still
the bolt's head, so nothing of the base is left to merge. The check
covers the change's proposal, design, seven specs and tasks.

**The work holds, and the change is archived.** The gate passes. All 22
tasks are ticked, and OpenSpec reads them all done. The change passes
`openspec validate --strict`. Each of the specs' 22 requirements is
built, and each of their 40 scenarios has a test that passes. The
warnings below leave no requirement unmet.

## Checks

- **The gate.** `devenv shell -- sluice exec bolt/a-machine-does-each-live-control`
  ran once. It ran the `check-static` tasks that the branch's changes
  since 9af0b93 affect, and passed all 15: the format and lint of
  `events`, `seams`, `core`, `fakes`, `conformance` and `flume`,
  `events:schema-generated`, `nix:typecheck` and `root:format`. It
  recorded the 15 results under their keys for 081aaa3. The gate runs no
  test.
- **OpenSpec's validation.**
  `devenv shell -- openspec validate flume-host-does-each-live-control-the-cloud-asks --strict`
  gives "Change 'flume-host-does-each-live-control-the-cloud-asks' is
  valid".
- **OpenSpec's tasks.**
  `devenv shell -- openspec instructions apply --change flume-host-does-each-live-control-the-cloud-asks --json`
  gives `"state": "all_done"`, each of the 22 tasks `"done": true`.
- **The scenarios' tests.** The gate runs no test, so each check that a
  task names ran once, as the task names it. Each passed:

  | Command | Result |
  |---|---|
  | `cargo test -p flume-events --test places` | 23 passed |
  | `cargo test -p flume-fakes --test fakes the_fake_drive_store_gives_its_live_controls` | 1 passed |
  | `cargo test -p flume-conformance --test seams the_fake_drive_store_passes_the_drive_store_scenarios` | 1 passed |
  | `cargo test -p flume-conformance --test engine flume_host_does_each_live_control` | 1 passed, the module's 21 scenarios |
  | `cargo test -p flume-conformance --test engine the_drive_store_agrees_with_status` | 1 passed |
  | `cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios` | 1 passed, the engine's other scenarios, the unchanged `streams` ones among them |
  | `cargo test -p flume --test profiles drive_livestore` | 19 passed |
  | `cargo test -p flume --test profiles a_drives_controls_lie_in_their_own_file` | 1 passed |
  | `cargo test -p flume --lib resident::tests` | 30 passed |
  | `cargo test -p flume --lib served::tests::a_read_gives_the_stores_document` | 1 passed |
  | `cargo test -p flume --lib commands::print::tests::a_streams_pauses_and_drains` | 1 passed |
  | `cargo test -p flume --test commands a_live_control_reprioritises_a_place_through_flume_host` | 1 passed |
  | `sluice exec bolt/a-machine-does-each-live-control -- moon run conformance:coverage` | passed: every clause is cited by the suite's 1562 scenarios (W2) |

  Each `cargo test` ran as `devenv shell -- cargo test …`.
- **The pages' prose.** `devenv shell -- prose`, task 4.1's check, gives
  3 errors and 2 warnings. None is in a page that this change touched:
  the errors are in `guides/kinds.mdx` and `reference/configuration.md`.
  `reference/commands.md` and `reference/state.md` give suggestions
  alone. No check reads Markdown (`no-task-reads-markdown`).

## Tasks

All 22 tasks of the four groups are ticked, `[x]`, and none is open.
Each test or file that a task names stands where the task says.
`the_drive_store_profile_passes_the_drive_store_scenarios` (1.6) is in
`crates/flume/tests/profiles/drive_livestore.rs` and ran under
`drive_livestore`. Task 2.9 names `crates/flume-core/src/tidy.rs`. The
tidy there keeps the document through `keep_for_ends` in
`crates/flume-core/src/ends.rs`, and `ends.rs` gained `done_controls`
beside `done_moves`.

## Requirements and scenarios

| Spec | Requirements | Scenarios | Where the scenarios are held |
|---|---|---|---|
| `live-controls` (new) | 11 | 22 | 17 in `crates/flume-conformance/src/engine/live_controls.rs`; "A control the store brings", "A place the store lacks", "A refused answer" and "A read ask" in `resident.rs`'s units; "End to end" in `crates/flume/tests/commands.rs` |
| `streams` | 2 | 7 | "The stream a live control moves the place to" and "A paused stream in status" in the live controls module and `print.rs`'s `a_streams_pauses_and_drains`; the five unchanged scenarios in `streams.rs` |
| `host-queue` | 1 | 2 | the live controls module |
| `drive-store-profile` | 4 | 4 | `crates/flume/tests/profiles/drive_livestore.rs` |
| `drive-stores` | 2 | 3 | `seams/drive.rs` over the fake and the profile; `engine/drive_store.rs` |
| `seam-contracts` | 1 | 1 | `crates/flume-conformance/src/seams/drive.rs` |
| `command-line` | 1 | 1 | `served.rs`'s `a_read_gives_the_stores_document` |

The code does what the requirements say:

- **Who does a control.** `Engine::answer_controls`
  (`crates/flume-core/src/live_controls.rs`) takes each control that
  this host has not answered, in the store's order. A stream's control
  stands open for this host until the store holds this host's answer,
  and a place's control until it holds any host's answer. A stream that
  the host does not run is answered not done, naming the stream. A
  place's control is left where this host holds no document of the
  place. It is answered not done where the place's work is over, and
  said as a stray where the store holds no such place.
- **The marks.** `pause` and `drain` each set their own mark on the
  drive's controls document and leave the other. `resume` clears both.
  A control that finds the stream as it asks is done, and its words say
  that nothing changed. One compare-and-set write sets the marks and
  records the control.
- **A pause and a drain.** `Queue::paused` gives `RoomWanted::Paused`
  ahead of every other want, and `must_wait` holds the stage without
  taking the host's or the stream's room. `Engine::stream_of` refuses a
  launch of the drive into a draining stream, naming the stream and the
  control.
- **Reprioritise and move.** `flume priority` and a reprioritise share
  `Engine::set_priority`. It commits `PlacePriorityChanged` before the
  write, and the record goes in that write. `Engine::move_stream`
  refuses a place whose work is over, a stream that the host does not
  run, and a stream that drains for the drive. Otherwise it writes the
  stream, from `StreamFrom::Control`, and the record in one write.
- **The record.** The record of a done control decides its answer on
  every later run. It goes once the store holds this host's answer, and
  `keep_for_ends` keeps a tidied place's document while it holds one.
- **The lead.** At each acting run, flume host's lead runs
  `Keeps::controls` after `moves`. It takes the wait on the controls,
  says once a wait that does not open, and says each stray once while
  it stands. A wake of either wait ends `Keeps::moved`, and the read's
  run does no control.

## Boom

The design's claims are proposed in Boom, and no version of them is
accepted yet: `flume-host-does-each-live-control-and-each-host-answers-it`,
`flume-host-does-each-live-control-once-and-its-record-decides-the-answer`,
`a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place`
and `a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents`.
The new version of `a-launch-fixes-what-its-place-runs`, a997ff79d6ec,
is proposed and amends the accepted 85e2be778812. Its cause is the
first claim, and its source the fourth. The person accepts claims in
Boom, and the code cites each one.

## Warnings

- **W1. Two scenarios name a fix where the suite runs a change.** The
  `live-controls` delta's "A place already in the stream" and "A running
  place moved" each say that a fix's code stage delivers and "the fix's
  next stage" starts. flume's own `fix@1` has one stage, `code`, so a
  fix has no next agent stage. Each engine scenario therefore runs a
  change@1 of `local`. Its construct stage runs in `work`, and its code
  stage then starts in `work` (the drain), or opens in `personal`'s
  session (the move). The behavior that each requirement asks is shown.
  The scenarios' words in the archived spec still say "fix", and a later
  change can make them say "change".
- **W2. Replayed from moon's cache.** `conformance:coverage` came from
  moon's cache under its inputs' hash, 2dcad02d, for the tree at
  081aaa30d. moon's cache is keyed by a task's inputs, so the replayed
  result is this tree's.
- **W3. No live walkthrough.** No branch requires `check-tools` or
  `check-live`, and neither ran here.
