# Proposal

## Why

On deneb, 2026-12-11, flume 0.51.1, the change@6 place `change--the-setup-asks-only-for-names-the-person-knows` of crew submitted its branch as #41 to `bolt/the-mac-setup-says-each-step-plainly`. #41 conflicted on `openspec/specs/host-setup/spec.md`, since a sibling piece had landed first. flume handed the end "submission failed" to `boomdrive/planner`, and status gave "submitted 1 times, sent back 0 times" and each stage "sent back 0 times". The planner read that as a place that had stopped at landing, and retried `main.apply#1/1` by hand.

The place's held state shows that change@6 did go back. 46 seconds after the conflict was read, the next settle's tick took `landing` back to `apply`, as the kind says, and recorded `main.apply#2/1` with the merge queue's words, the file contested and the base's revision 822b9ce8. That session waited for room, since the stream `boomdrive` was at its bound of eight agents. The engine takes a transition out of a final state. What failed is the record of it: a statechart place's going-back on its submission is counted nowhere, so status cannot tell a place sent back from one that stopped (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

A second fault is in the same tick. A run that reaches `landing` again still holds the earlier submission's conflict until flume submits it again. The tick that turns the run over reads that conflict as one no transition takes, and the place's submission waits on its caller with the earlier conflict's words. Where the submission is held, or an agent of the place is still live, status gives that stale wait.

## What Changes

- **A statechart place's going-back on its submission is counted.** A tick that takes a run that was over back into a stage, while a failed or conflicting outcome is held, counts one going-back of the submission, as a simple kind's fix round does. Status gives it as the submission's sent-back count.
- **A run over again holds no earlier failure.** The tick that turns a run over reads no failure as untaken: the held outcome is the earlier submission's, and the place is submitted again.
- **No change to the engine or the kind.** weir's engine decides every transition, and change@6's `kind.toml` stands. flume rebases nothing (`flume-never-keeps-a-place-current-with-its-base`): the merge queue's words tell the agent which revision of the base to merge.

## Capabilities

### New Capabilities

### Modified Capabilities

- `statechart-kinds`: the submission's outcome counts one going-back where a tick takes the run back into a stage on it, and a run over again holds no earlier failure as its wait.
- `running-through`: change@6's conflicting submission goes back to apply with the files contested and the base's revision, counted, and past three waits in one decision.

## Impact

- `crates/flume-core/src/chart.rs`: `tick_chart`.
- `crates/flume-conformance/src/engine/running_through.rs`: two scenarios over change@6, each failing before this change.
- `crates/flume-conformance/src/engine/statecharts.rs`: `a_failure_taken_back_to_a_stage` reads the count.
- No seam, no profile, no kind and no weir change. A place whose state an earlier flume wrote keeps its count as it stands.
