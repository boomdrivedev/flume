# Proposal

## Why

A terminal that does not answer an open in time may still do what it was asked. flume reads that silence as a refusal today: it deletes its record of the start, frees the start's room and lets the next try begin, so a workspace, a pane or an agent that comes up late is counted nowhere, shown nowhere and never stopped (H1 to H3 of the review of 2026-12, `terminal-no-answer`).

## What Changes

- The terminal seam's open and run gain an answer of their own for a call the terminal did not answer in time: unanswered, never refused.
- A start whose open went unanswered closes never begun at once, in words that say the terminal did not answer. It holds its room and its account, and its observation is unknown, until the terminal answers.
- The herdr and Rex profiles keep the start's record past the open, and find what the open left by the start's identity and secret, however late it comes up and across a restart of flume host.
- The room count holds that start and status shows it, as each living start.
- flume stops what it finds once it is quiet, a pane with nothing but its shell among it.
- The start ends only once the terminal has answered twice, a call's bound apart, that nothing of it runs. Until then no other try of its stage opens, by flume or by a caller's retry.
- The agent of a start closed never begun that stays past its stage's working limit without going quiet is said once to the place's recipients, by an end keyed `outlives/<stage>/<start>`. It is not ended.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `seam-contracts`: the open's and the run's unanswered answer; the held start's unanswered open; the type and key of the end `outlives`.
- `agent-observation`: the observation of an unanswered start, its room, its stop once quiet and its exit.
- `stage-runs`: the end for an agent that outlives its start's close past its limit.
- `caller-acts`: a caller's retry, stop, drop or done beside an unanswered start.
- `command-stages`: a command's run whose open went unanswered.
- `terminal-profiles`: herdr's and Rex's unanswered opens, and how each finds what one left.
- `seam-fakes`: the fake terminal scripts an unanswered open and what comes up late.

## Impact

- `crates/flume-seams`: `Opened`, `StartHeld`, `EndOf`, `EndKey`.
- `crates/flume-core`: the start, the observation, the settle's never-begun step, the ends, the acts, the hibernation and the statechart's sessions.
- `crates/flume/src/profiles/terminal/herdr` and `rex`; the printed profile makes no call that can go unanswered.
- `crates/flume-fakes`, `crates/flume-conformance`, and the site's pages on herdr, ends and the held state.
- A held document written before reads as it did. No event's schema changes.
