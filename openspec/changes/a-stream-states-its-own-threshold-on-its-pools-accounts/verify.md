# Verify

The change `a-stream-states-its-own-threshold-on-its-pools-accounts`, on
`change/a-stream-states-its-own-threshold-on-its-pools-accounts` at
`cfbd01ec5`, cut from `bolt/each-drive-runs-in-its-own-stream`.

The verdict: the whole checks pass, every task is done, the change
validates strictly, and the work meets each requirement and scenario of
its three specs. The change is ready to archive.

## The whole checks

`sluice exec bolt/each-drive-runs-in-its-own-stream`, run once on
`cfbd01ec5`: the gate's `check-static` tasks for the projects the branch
affects since `9af0b93`, the base then at `d622c6a`.

- **Outcome:** passed, 14 tasks of 14, exit 0. sluice recorded the 14
  results under their keys for `cfbd01e`.
- **Tasks:** `nix:format`, `nix:lint`, `nix:typecheck`, `root:format`,
  `seams:format`, `seams:lint`, `core:format`, `core:lint`,
  `fakes:format`, `fakes:lint`, `conformance:format`, `conformance:lint`,
  `flume:format`, `flume:lint`.
- **Warning:** moon said that it had no internet connection and did not
  install dependencies. The warning failed no task.

## OpenSpec

- `openspec instructions apply --change a-stream-states-its-own-threshold-on-its-pools-accounts --json`:
  `state` is `all_done`, and each of the 10 tasks (1.1 to 4.2) is `done`.
- `openspec validate a-stream-states-its-own-threshold-on-its-pools-accounts --strict`:
  "Change 'a-stream-states-its-own-threshold-on-its-pools-accounts' is
  valid".

## Requirements and scenarios

The tests named here are the work's own. The narrow checks that each
task names were run by the apply stage. This stage ran the whole checks
alone, as listed above.

### `streams`

- **A stream states a threshold on its pool's accounts.** `Stream` in
  `crates/flume-seams/src/host.rs` gains `threshold`, and `HostConfig`
  reads it with `threshold_of`, the reader of a pool's threshold.
  - "The values a threshold takes": `a_streams_threshold` in
    `crates/flume/src/host/config.rs` (1, 60, 100, and none for
    `willdan`).
  - "A threshold refused": `a_streams_threshold_that_refuses` (0, 101,
    `"60%"`, 60.5), each with `[streams.vpp] threshold is not a whole
    percentage from 1 to 100`.
  - "A threshold set locally": `a_streams_threshold_set_locally`. The
    local layer is `NotTaken`, its key is `streams.vpp.threshold`, and
    `vpp` reads 60 from the managed layer. `LOCAL_KEYS` is unchanged.
  - "A threshold with no pool": the engine scenario
    `a_threshold_with_no_pool`. The stage begins under no account.
- **Status gives each stream's threshold and the accounts it holds past
  it.** `StreamStatus` gains `pool`, `threshold` and `past`.
  `Queue::past_for` reads `past` at the stream's threshold alone.
  - "A stream's threshold in status", JSON form: the engine scenario
    `a_streams_threshold_in_status`. `vpp` has `threshold` 60, and its
    `past` gives work-1 in `five_hour` until 17:00. `willdan` gives
    neither. Work-1 in the pool is not past.
  - The person's form: `a_streams_threshold_in_the_persons_form` in
    `crates/flume/src/commands/print.rs`. It shows `threshold 60% on
    the pool willdan` and `work-1 past it in five_hour until 61200`
    after the display line and before the labels. A stream with no pool
    shows `threshold 60%, its agents under no account`. A stream that
    states no threshold shows no threshold line.
  - The status fields are in `answers.rs`'s `FIELDS` and its sample
    host status, and `reference/state.md` gives them.

### `account-pools`

- **An account past its stream's threshold takes no new start of the
  stream's agents.** `Queue::stream_pool` and `Queue::stream_account`
  read a stream's pool through the stream's threshold. They give a copy
  held at the stream's threshold only when it is below the pool's
  threshold, so `holds_until` and `past` hold both thresholds by one
  rule. Each read of a pool for a start uses them: `choose_account`,
  `stage_moved`, `Queue::wants`, `Queue::runs`, `Queue::must_wait`
  through `wants` and `runs`, the claim's reading in `room.rs`, the
  start in `start.rs`, and the acts in `acts.rs`. `take_account` still
  counts on the pool's own room. The remaining direct `pool_of` calls in
  `start.rs` read only the pool's name or whether a pool exists.
  - "Past the stream's threshold" and "Under the stream's threshold":
    the engine scenario `past_the_streams_threshold`. At 65%, `vpp`
    starts on work-2 and `willdan` on work-1. At 59%, `vpp` starts on
    work-1.
  - "The pool's threshold still holds": the engine scenario
    `the_pools_threshold_still_holds`. At 92%, `vpp` with 95 starts on
    work-2, and status gives `threshold` 95 and no `past`.
  - "Its agents run on and its intent moves": the engine scenario
    `its_agents_run_on_and_its_intent_moves`. Both agents remain
    `Begun` on work-1, and no `close` occurs. The intent's next stage
    goes to work-2 by `Strategy`. The move is `Threshold` from work-1,
    in `five_hour` until 17:00, and the affinity is now work-2. After
    17:00, another intent starts on work-1.
  - The unit test `a_streams_threshold_holds_its_own_starts` in
    `room.rs`. Under `vpp`'s 60, work-1 is held, and its `back` is
    17:00. Under the pool's own 90, work-1 is usable. Under 95, `vpp`
    reads the pool's own room.
- **A stage held by its stream's threshold waits on the host.**
  - "Every account past the stream's threshold": the engine scenario
    `every_account_past_the_streams_threshold`. The stage in `vpp` is
    `WaitingForRoom` and wants `Pool { willdan, 16:00 }`. The stage in
    `willdan` starts on work-1, though `vpp` (priority 20) is before it
    in the queue. After 16:00, the first settle starts `vpp` on work-2.

### `host-module`

- **`settings` types a stream's threshold.** `nix/modules/options.nix`
  declares it as `types.ints.between 1 100`, null unless set.
  - "A stream's threshold out of range": `nix/tests/options.nix`. The
    values 0 and 101 each fail evaluation, and 60 renders
    `threshold = 60` under `[streams.vpp]`.
- **Each declared number says its unit, range and default** (modified).
  The description of a stream's threshold says what it counts, `from 1
  to 100`, and that the pool's threshold alone holds where it is unset.
  `nix/tests/options.nix` reads `1 to 100` in its words.
  `every-key.nix` and `every-key.toml` set and render the key, and
  `the_modules_files_read_whole` reads it as 60.

### The site

`guides/agent-settings.md` explains a stream's threshold under "A
threshold": the key, that it is the managed layer's alone, which starts
it holds, that running agents go on, and the status lines.
`reference/configuration.md` gives the key in `[streams.<stream>]`'s
table and in the managed layer's keys. `reference/state.md` gives
`pool`, `threshold` and `past`.

## Findings

None. The work does not fall short of any requirement or scenario.
