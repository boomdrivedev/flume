# Verify

The change at `398b1b409`, on `change/flume-host-answers-and-stops-within-its-bounds-while-sluice-host-is-silent`, against its base
`bolt/flume-follows-each-agent-by-one-observation`.

**Outcome: one check fails and one scenario is not met. The change is not archived.**

## Found work

1. `conformance:test` fails at `no_tool_is_named_outside_a_profile`
   (`crates/flume-conformance/tests/no_tool.rs`): "a tool is named outside a
   profile (code-outside-a-profile-names-no-tool)". It names `sluice` at:
   - `crates/flume/src/commands/print.rs`: 5550, 5553;
   - `crates/flume/tests/commands.rs`: 1379, 1407, 1408, 1413, 1416, 1418,
     1441, 1442;
   - `crates/flume-seams/src/halted.rs`: 33, 41, 45.
2. The `seam-contracts` scenario "A halted call's end is words" is not met by
   the test it names. It says that
   `a_halted_call_ends_its_core_call_with_its_words` runs a call of the core
   whose fake merge queue's submit is halted, on the call's own thread and in
   reads side by side, and that no step after the submit ran. The test
   (`crates/flume/src/resident.rs:5395`) calls `Halted::end` in bare closures
   and in threads of its own. It has no fake merge queue and no submit, and
   checks no step after one. Its doc comment, "one halted in a read of a status
   that reads its repositories side by side", does not hold either.

## The gate's checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once with
no command after it: exit 1, "failed: conformance:test". Its first part gave
"35 completed (1 cached), 1 failed", its second "2 completed", and sluice
recorded 35 results for `398b1b4`. sluice left out `site:release`, which runs
only in `forge`.

Every other test of the run passed, the 19 tests and the 4 engine scenarios that
the deltas name among them.

sluice also said: "would conflict: crates/flume-core/src/status.rs with
bolt/flume-follows-each-agent-by-one-observation". The base has moved to
`4f8bb29`, and the run was of the branch as it stands, cut at `138761c`.

## OpenSpec

- `openspec instructions apply --change flume-host-answers-and-stops-within-its-bounds-while-sluice-host-is-silent --json`: `state` is `all_done`, 26
  of 26 tasks done.
- `openspec validate flume-host-answers-and-stops-within-its-bounds-while-sluice-host-is-silent --strict`: "Change 'flume-host-answers-and-stops-within-its-bounds-while-sluice-host-is-silent' is valid".

## The specs against the work

Read from the code and the named tests; every requirement and scenario but the
one above holds.

| Spec | Held by |
|---|---|
| place-status | `status_of` takes one moment for every read; `last_read` on a place, a checkout and a repository, and its printed line |
| place-submitter | `submitting` in `served.rs`; `SocketSubmitter` bounds each line alone |
| settling | the halt that `resident::children` sets, `run` and `connection` ended by the stop, `mark_cut_off`, `submit_here` and `submitted` |
| base-places | `take_here`, `collect_take` and `refuse_cut_off_take` |
| seam-contracts | `read_repository` and `read_copies` by a moment. `resident::core` does answer a `Halted` with its words; its scenario's test falls short, as above |
| seam-fakes | the fake merge queue's silence, its gates' halt and the entry given back |
| merge-queue-profile | `Lines`, the last whole read kept in `ask.rs`, `with_halt`, and the subscription's `hold` |
| fetcher-profile | `SluiceFetcher::read_copies` and `with_halt` |
