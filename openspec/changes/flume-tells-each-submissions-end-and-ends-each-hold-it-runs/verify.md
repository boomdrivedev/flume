# Verify

Verified at `719a43620` against `bolt/flume-tells-how-each-submission-ended`. The checks fail in two tasks, `conformance:test` and `flume:test`, each by one test that this change breaks. The change is not archived.

## The checks

`sluice exec bolt/flume-tells-how-each-submission-ended`, run once, exits 1: `failed: conformance:test, flume:test`. Every other task that it ran passed. sluice left out `site:release`, which runs only in forge.

### `conformance:test`: `no_tool_is_named_outside_a_profile`

```
a tool is named outside a profile (code-outside-a-profile-names-no-tool):
crates/flume-conformance/src/engine/submissions.rs:735: sluice
```

The scenario "submit: a merge queue that does not answer changes no submitted place" makes the fake unreadable with the words `no sluice host answers`. Those words name a tool.

### `flume:test`: `a_members_answer_moves_a_stop_short_through_flume_host`

```
crates/flume/tests/commands.rs:3476
  left: (false, "the prompt of the stage code takes no words, so its agent would read none: retry it with none")
 right: (true, null)
```

A member answers a stop-short whose agent ended, so a fresh agent would take the answer. The prompt that `kinds_file` writes in `crates/flume/tests/commands.rs` has no `{{words}}`. The refusal is what `caller-acts`, "A retry whose words can reach no agent is refused", asks for. The test's prompt was not changed with the behavior.

### What the run did not reach

cargo stops at the first test program that fails, so the programs after these two did not run:

- of `conformance`, `tests/seams.rs` and `tests/suite.rs`, so `the_fake_merge_queue_passes_the_merge_queue_scenarios` of task 1.2 has no result here
- of `flume`, each program after `tests/commands.rs`, `tests/host.rs`, `tests/telemetry.rs` and the profiles' programs among them

They can hold more failures. Task 2.4's check, of the `check-tools` layer, is outside the gate and was not run here.

## OpenSpec

- `openspec instructions apply --change flume-tells-each-submissions-end-and-ends-each-hold-it-runs --json`: 51 of 51 tasks done.
- `openspec validate flume-tells-each-submissions-end-and-ends-each-hold-it-runs --strict`: valid.

## Requirements

Each engine scenario and each test that the specs name exists. I read the engine scenarios and the core's code against the specs and found no requirement unmet. `the_engine_passes_its_scenarios` passed, as did the unit tests of `flume-core`, `flume-seams` and `flume`, the tests of `flume-fakes`, and `a_refused_retry_of_a_submission_exits_as_a_refusal`.

| Spec | Result |
|---|---|
| `settling`, `base-places`, `caller-acts`, `stage-runs`, `statechart-kinds` | met, by the engine's scenarios and the command's test |
| `caller-waits`, `end-delivery`, `place-line`, `telemetry`, `the-list` | met, by the core's unit tests and the engine's scenarios |
| `merge-queue-profile`, `place-submitter` | met, by `flume`'s unit tests |
| `seam-fakes` | met, by the fakes' tests |
| `seam-contracts` | met but for "The record gives back what was sent", whose scenario did not run |

## Beside the failures

`crates/flume-core/src/chart.rs`, in `tick_chart`, has the fields `sent_back` and `untaken` of the pushed `StageHeld`, and its closing `});`, at the left margin. `core:format` passes over them. This fails nothing.
