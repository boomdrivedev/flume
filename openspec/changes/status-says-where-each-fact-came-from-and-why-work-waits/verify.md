# Verify: status-says-where-each-fact-came-from-and-why-work-waits

The verify stage's report on
`change/status-says-where-each-fact-came-from-and-why-work-waits` at
`729c776d9`, on `bolt/flume-schedules-each-agent-from-declared-settings`
at `31c6c3452`. The head holds the bolt at `31c6c3452`, merged in by
`585eb315c`, and `git merge-tree` of the head and the bolt is clean.

The checks pass and the work holds, so the change is archived.

## The checks

`sluice exec bolt/flume-schedules-each-agent-from-declared-settings` ran
once in the place, with no command after it. It read the bolt at
`31c6c34` from the host's copy, left out `site:release` (which runs only
in `forge`), and ran the checks for what the head changed since `31c6c34`.

It passed: `passed: 24 tasks`, exit 0, and it recorded 24 results under
their keys for `729c776`. moon completed 25 tasks, 8 of them cached. sluice
had no recorded result for 8 of the replayed tasks, so it ran them again:
`conformance:coverage`, `conformance:test`, `core:test`, `fakes:test`,
`flume:test`, `root:changes`, `seams:test` and `site:build`. All 8
passed.

| Project | Tasks | Outcome |
|---|---|---|
| `conformance` | `format`, `lint`, `test`, `calls`, `coverage` | passed |
| `core` | `format`, `lint`, `test` | passed |
| `fakes` | `lint`, `test` | passed |
| `flume` | `format`, `lint`, `test`, `calls` | passed |
| `nix` | `typecheck`, `test` | passed |
| `plugin-claude` | `test` | passed |
| `root` | `format`, `fence`, `changes` | passed |
| `seams` | `format`, `lint`, `test` | passed |
| `site` | `install`, `build` | passed |

`flume:test` ran its unit tests, 722 passed, and each integration suite,
`tests/socket.rs` among them, with no failure. The test that failed at
the previous verify, `a_pool_waited_on_until_an_account_is_back`, now
passes with the words `an account, none of the pool work usable, the
soonest free at 61200`. `seams:test` passed 182 tests, `core:test` 146,
`fakes:test` 5 and 99, `conformance:test` passed
`the_engine_passes_its_scenarios`, `conformance:calls` 1, `flume:calls`
6, `root:fence` 8 and `plugin-claude:test` 22. `nix:typecheck` and
`nix:test` gave "every case holds". `conformance:coverage` found every
clause cited by the suite's 1703 scenarios. `root:changes` found 2 open
changes, each valid under `openspec validate --strict` and archiving to
valid specs. `site:build` found all its internal links valid. moon had
no internet connection and did not install its dependencies. No check
needed them.

## OpenSpec

- `openspec instructions apply --change status-says-where-each-fact-came-from-and-why-work-waits --json`
  gives `state: all_done`. All 21 tasks, 1.1 to 4.5, are ticked.
- `openspec validate status-says-where-each-fact-came-from-and-why-work-waits --strict`
  gives `Change 'status-says-where-each-fact-came-from-and-why-work-waits' is valid`.
- Task 1.3 is now complete. The unit test it left at the previous verify
  reads `RoomWanted::Pool`'s new words. Task 4.5 records the merge of the
  bolt at `31c6c3452`.

## The requirements and their scenarios

The requirements of each delta were read against the code and the tests
that hold them. Each test that a scenario names is in the tree, and the
gate ran each of them with no failure.

### host-queue

- **A stage waiting for room gives the first reason that holds it.**
  `Waiting::wants` in `crates/flume-core/src/room.rs` gives the
  conversation first, then the pause, then `Queue::wants`, which gives the
  stream's bound, the room held reserved, the host's room at its bound,
  then the pool, and else `Turn` with `Queue::ahead`. The engine scenarios
  `a_stage_waits_its_turn` and `a_pause_before_room` (`host_queue.rs`),
  `room_before_an_account` (`account_pools.rs`) and
  `a_talk_waits_on_its_conversations_process`
  (`carried_conversations.rs`) hold this. The unit test
  `each_reason_in_the_persons_form` (`crates/flume/src/commands/print.rs`)
  holds the person's form. No word of the earlier form,
  `a usable account of the pool`, is left in `crates/` or `site/src/`.
- **Status shows the host's queue.** `status_of_a_full_host` gives the
  host's room at its bound of two.

### place-status

- **Why each stage that waits to start waits.** `stage_wait` in
  `crates/flume-core/src/status.rs` gives a hold's words, a failed
  readiness step and the entry's want, each with since when, and gives no
  reason to any other stage. The engine scenarios
  `a_held_stage_waits_on_its_hold`, `a_failed_readiness_waits_on_its_step`
  and `a_waiting_stage_gives_its_queues_want` hold this. The unit test
  `a_stages_waits_in_the_persons_form` holds the person's form.
- **A place's input.** `status_gives_the_input` and `a_places_input_lines`
  hold `brief` and `params`.
- **A priority with its source.** `a_priority_from_each_source`,
  `an_offers_priority_from_the_offer` (`launch_offers.rs`),
  `a_roles_run_priority_from_its_entry` (`role_waking.rs`),
  `a_priority_with_its_source` and the round trip
  `a_held_state_with_no_priority_source` (`crates/flume-seams/src/round_trip.rs`)
  hold this.
- **Each pool with its source.** `each_pool_with_its_source`
  (`account_pools.rs`), the round trip `a_start_whose_pool_has_no_source`
  and `an_agents_pool_with_its_source` hold this. After the merge, each
  `AgentStatus` that `an_agents_pool_with_its_source` builds gives the
  bolt's `stream`. The bolt's own test `a_moved_agents_stream_line` also
  passes beside it.

### streams

- **Each stage of a stream that waits on its caller.**
  `a_streams_stages_on_their_callers` (`streams.rs`) and
  `a_streams_waiting_stages_in_the_persons_form` hold this.

### host-socket

- **A turn and a conversation lack the host's room.**
  `a_turn_and_a_conversation_lack_the_host` in
  `crates/flume/tests/socket.rs` holds this. It ran in the gate and
  passed.

### The site

`site/src/content/docs/reference/state.md` gives the queue's `wants` in
the order of the `host-queue` delta. It gives each stage's `waits`, each
stream's `waiting_on_caller` and `pool_from`, the place's `brief`,
`params` and `priority_from`, and the agent's `pool_from`. After the
merge, the agent's row gives `pool_from` beside the bolt's `stream`, and
the place's rows give `priority_from` beside the bolt's `move`.
`guides/agent-settings.md`, `reference/commands.md` and `index.mdx` give
each reason as the deltas state it.

## Verdict

The checks pass, every task is done, the change validates strictly, and
every requirement and scenario of its four deltas is met by the work. The
change is archived with `openspec archive
status-says-where-each-fact-came-from-and-why-work-waits --yes`.
