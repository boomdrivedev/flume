# Verify

The change at `a14f96190`, on `change/flume-host-answers-and-stops-within-its-bounds-while-sluice-host-is-silent`, against its base
`bolt/flume-follows-each-agent-by-one-observation`, which it holds as of `4f8bb29`.

**Outcome: the gate's checks pass, OpenSpec's hold, and every requirement and
scenario is met by the work.**

## The gate's checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once with
no command after it: exit 0, "Tasks: 36 completed", "passed: 35 tasks",
"recorded 35 results under their keys for a14f961". sluice left out
`site:release`, which runs only in `forge`.

sluice also said: "would conflict: crates/flume-conformance/src/engine/place_status.rs,
crates/flume-core/src/status.rs, crates/flume/src/commands/print.rs with
bolt/flume-follows-each-agent-by-one-observation". The base has moved to
`2f5b5ec`, and the run was of the branch as it stands. The branch takes the
base in, and those three conflicts are resolved, before it lands.

## OpenSpec

- `openspec instructions apply --change flume-host-answers-and-stops-within-its-bounds-while-sluice-host-is-silent --json`: `state` is `all_done`,
  29 of 29 tasks done.
- `openspec validate flume-host-answers-and-stops-within-its-bounds-while-sluice-host-is-silent --strict`: "Change 'flume-host-answers-and-stops-within-its-bounds-while-sluice-host-is-silent' is valid".

## The specs against the work

Read from the code and the named tests. Each of the 19 tests that the deltas
name passed in the gate's run, and so did `the_engine_passes_its_scenarios`,
which runs the 4 engine scenarios they name.

| Spec | Held by |
|---|---|
| place-status | `status_of` takes one moment, 10 seconds away, for every read; `last_read` on a place, a checkout and a repository, and its printed line |
| place-submitter | `submitting` in `served.rs` sends the `waiting` lines; `SocketSubmitter` asks for them and bounds each line alone |
| settling | the halt that `resident::children` sets, `run` and `connection` ended by the stop, `mark_cut_off` before the server starts, `submit_here` and `submitted` |
| base-places | `take_here` writes `before` ahead of its ask; `collect_take` and `refuse_cut_off_take` |
| seam-contracts | `read_repository` and `read_copies` by a moment; `resident::core` answers a `Halted` with its words, held over a core's settle halted at its submit and a status halted at two repositories' reads side by side |
| seam-fakes | the fake merge queue's silence, the halt of its gates for submits, takes, confirms and reads for status, and the entry given back |
| merge-queue-profile | `Lines`, the last whole read kept in `ask.rs`, `with_halt`, and the subscription's `hold` |
| fetcher-profile | `SluiceFetcher::read_copies` and `with_halt` |

No source outside a profile names a tool: `no_tool_is_named_outside_a_profile`
passes.

The full backlog of "An overview not answered" was run on macOS alone, where the
connect is refused at once. The test's Linux half, a wait that ends at the
bound, did not run here.
