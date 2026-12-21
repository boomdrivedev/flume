# Verify: status-says-where-each-fact-came-from-and-why-work-waits

The verify stage's report on
`change/status-says-where-each-fact-came-from-and-why-work-waits` at
`4454f0d4a`, cut from `bolt/flume-schedules-each-agent-from-declared-settings`
at `2e8b0205d`. The bolt is now at `31c6c3452`, which landed
`a-live-control-moves-work-to-another-stream-for-its-later-agents` since
the cut.

The change is not archived: the gate fails on one test of `flume:test`.

## The checks

`sluice exec bolt/flume-schedules-each-agent-from-declared-settings` ran
once in the place, with no command after it. It ran the gate's checks
for what the head touched since `2e8b020` against the bolt at `31c6c34`.

It failed: `failed: flume:test`, exit 1, with 24 results recorded under
their keys for `4454f0d`. moon completed 24 tasks, 2 of them cached, and
1 failed. sluice ran `conformance:coverage` and `site:build` again,
because it had recorded no result for them when it replayed them. Both
passed.

| Project | Tasks | Outcome |
|---|---|---|
| `conformance` | `format`, `lint`, `test`, `calls`, `coverage` | passed |
| `core` | `format`, `lint`, `test` | passed |
| `fakes` | `lint`, `test` | passed |
| `flume` | `format`, `lint`, `calls` | passed |
| `flume` | `test` | **failed** |
| `nix` | `typecheck`, `test` | passed |
| `plugin-claude` | `test` | passed |
| `root` | `format`, `fence`, `changes` | passed |
| `seams` | `format`, `lint`, `test` | passed |
| `site` | `install`, `build` | passed |

### The failure

`flume:test` failed in the unit tests of `crates/flume/src/lib.rs`, with
720 passed and 1 failed:

```
---- commands::print::tests::a_pool_waited_on_until_an_account_is_back stdout ----

thread 'commands::print::tests::a_pool_waited_on_until_an_account_is_back' panicked at crates/flume/src/commands/print.rs:5538:9:
assertion `left == right` failed
  left: "an account, none of the pool work usable, the soonest free at 61200"
 right: "a usable account of the pool work, the soonest back at 61200"
```

The test `a_pool_waited_on_until_an_account_is_back`, at
`crates/flume/src/commands/print.rs:5537`, is older than this change. It
still expects the earlier words of `RoomWanted::Pool`. This change gives
`RoomWanted::words` the words of the `host-queue` delta's "Each reason
in the person's form", which are now
`an account, none of the pool work usable, the soonest free at <time>`.
Task 1.3 says that each test of the module that read the earlier words
reads the new words. This test was not changed.

cargo stopped after the failing unit suite, so the integration suites
of `flume` did not run in the gate. These include `crates/flume/tests/socket.rs`,
which holds `a_turn_and_a_conversation_lack_the_host`.

### The other results

`seams:test` 181, `core:test` 146, `fakes:test` 5 and 99,
`conformance:test` with `the_engine_passes_its_scenarios`,
`conformance:calls` 1, `flume:calls` 6 and `root:fence` 8 passed, and no
test of these failed. `nix:test` and `nix:typecheck` gave "every case
holds". `conformance:coverage` found every clause cited by the suite's
1694 scenarios. `root:changes` found 2 open changes, each valid under
`openspec validate --strict` and archiving to valid specs. `site:build`
found all its internal links valid. sluice's sandbox refused moon's and
git's name lookups, and no check needed them.

sluice's read of the bolt gave
`would conflict: crates/flume/src/commands/print.rs, site/src/content/docs/reference/state.md`.
`git merge-tree` of the head and the bolt at `31c6c34` gives the same two
conflicts. The landing since the cut changed both files.

## OpenSpec

- `openspec instructions apply --change status-says-where-each-fact-came-from-and-why-work-waits --json`
  gives `state: all_done`. All 20 tasks, 1.1 to 4.4, are ticked.
- `openspec validate status-says-where-each-fact-came-from-and-why-work-waits --strict`
  gives `Change 'status-says-where-each-fact-came-from-and-why-work-waits' is valid`.
- Task 1.3 is ticked but is not complete. See "The failure".

## The requirements and their scenarios

Each delta's requirements were read against the code and the tests that
hold them. Each test that a scenario names exists. The gate ran each
engine scenario, each round trip and each unit test of `print.rs` below,
and each passed. The gate did not run the test of `host-socket`, which
is in an integration suite of `flume`.

### host-queue

- **A stage waiting for room gives the first reason that holds it.**
  `Waiting::wants` in `crates/flume-core/src/room.rs` gives the
  conversation first, then the pause, then `Queue::wants`. `Queue::wants`
  gives the stream's bound, the room held reserved, the host's room at
  its bound, then the pool. `Queue::want_of` gives `Turn` with
  `Queue::ahead` where nothing else holds the stage, and never `Host` by
  default. `must_wait` reads the same `ahead`. The scenarios
  `a_stage_waits_its_turn`, `a_pause_before_room`,
  `room_before_an_account` and `a_talk_waits_on_its_conversations_process`
  hold this, and `the_wants_in_the_claims_order` holds the order.
  `each_reason_in_the_persons_form` holds the person's form.
- **Status shows the host's queue.** `status_of_a_full_host` gives the
  host's room at its bound of two. `status_of_a_full_host_with_streams`
  and `s53_two_streams_under_the_hosts_bound` build `Host` with its bound.

### place-status

- **Why each stage that waits to start waits.** `stage_wait` in
  `crates/flume-core/src/status.rs` gives a hold's words, a failed
  readiness step and the entry's want, each with since when. It gives
  none to any other stage. `Engine::status` reads the queue once, and the
  stages and `host_status` both read it. The scenarios
  `a_held_stage_waits_on_its_hold`, `a_failed_readiness_waits_on_its_step`
  and `a_waiting_stage_gives_its_queues_want` hold this, and
  `a_stages_waits_in_the_persons_form` holds the person's form.
- **A place's input.** `PlaceStatus` gives `brief` and `params`.
  `status_gives_the_input` and `a_places_input_lines` hold this.
- **A priority with its source.** `PriorityHeld` and `PriorityFrom` are in
  `crates/flume-seams/src/held.rs`. A document that holds no source reads
  as `launch`. Each of the launch, a fix, a place for notes, a role's run
  and an offer gives its source, and `set_priority` writes `caller`, or
  `control` with the control's id. `a_priority_from_each_source`,
  `an_offers_priority_from_the_offer`, `a_roles_run_priority_from_its_entry`,
  `a_priority_with_its_source` and `a_held_state_with_no_priority_source`
  hold this.
- **Each pool with its source.** `AccountHeld::pool_from` and
  `StreamStatus::pool_from` come from `Queue::stream_pools`.
  `each_pool_with_its_source`, `a_start_whose_pool_has_no_source` and
  `an_agents_pool_with_its_source` hold this.

### streams

- **Each stage of a stream that waits on its caller.** `Queue::on_caller`
  takes the same read of every place, earliest first, and
  `StreamStatus::waiting_on_caller` gives it. `host_lines` prints it
  after the stream's queue. `a_streams_stages_on_their_callers` and
  `a_streams_waiting_stages_in_the_persons_form` hold this.

### host-socket

- **A turn and a conversation lack the host's room.** `lacks` in
  `crates/flume/src/host/socket.rs` gives `host` for `Turn`,
  `Conversation` and `Host` at any bound.
  `a_turn_and_a_conversation_lack_the_host` in
  `crates/flume/tests/socket.rs` asserts this and checks the frame
  against `v4.Capacity`. The gate did not run it.

### The site

`site/src/content/docs/reference/state.md`, `guides/agent-settings.md`,
`reference/commands.md` and `index.mdx` give each reason in the order of
the `host-queue` delta: `waits:`, `waiting on its caller:`, each stage's
`waits`, `brief`, `params`, `priority_from` and `pool_from`.

## Verdict

The work falls short, so the change goes back to its apply stage and is
not archived. The gate fails on
`commands::print::tests::a_pool_waited_on_until_an_account_is_back`
(`crates/flume/src/commands/print.rs:5537`). It expects
`a usable account of the pool work, the soonest back at 61200`, which is
`RoomWanted::Pool`'s earlier words. The change makes those words
`an account, none of the pool work usable, the soonest free at 61200`.
