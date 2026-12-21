# Proposal

## Why

On deneb on 2026-12-15 (flume 0.55.0, kind `flume/change@8`), two change places stopped with their work done and no way to deliver it.

In `change--each-check-reads-a-drives-grants`, `main.verify#1/1` found work at 18:54:48Z. At 18:55:23Z the statechart entered `main.apply` again, and `main.apply#2/1` waited for room. Ten seconds later the caller ran `flume retry --stage 'main.apply#1/1' --words ...`, naming the session of apply's first entry. flume took the retry. That session also waited for room, and got room first, at 19:16:20Z. Its agent committed the fix, `af4c8dc5c`, and its tick, `50847581d`, then went quiet and was ended. `main.apply#2/1`'s agent started at 19:18:00Z and found nothing left to do. Its count began at its own start's head, so neither commit counted, and its stop check asked for a commit made since the stage started. `change--the-cloud-issues-each-agents-identity` stopped the same way: a retry of `main.apply#1/1` at 11:35:09Z, five minutes before `main.apply#2/1` started.

There are two faults:

1. **A session of an entry that is over starts an agent.** The retry act, and every other path to a start, starts a session whose stage no longer works at its entry. Its agent then works beside the stage's later entry. A later session also starts while an agent of an earlier entry still works.
2. **A stage that waits for room counts only from its agent's start.** The count of the first start since the stage last delivered begins when that start is made, not when the stage came to wait. Work that lands in the place while the stage waits for room is not the stage's, even when it is the stage's own work.

## What Changes

- **A session of an entry that is over starts no agent.** A start of a session whose stage no longer works at its entry is refused, whatever makes it: a retry, a wait for room, or the start after a spent account or an unsettled agent. The retry is refused before anything of the session is ended or answered, and its words name the sessions of the stage's entry that works.
- **A later session waits for an earlier entry's agent to end.** Before a session starts, flume ends the live agent of each session whose stage no longer works, as a stop with no force would. An agent that works on is left, and the session waits for its end.
- **A stage that waits for room counts from its entry.** Where the first start since a stage last delivered waits for room, the stage's count begins when it came to wait: the branch's head, the time and the lines of `made.jsonl` then. A start that is made at once counts from itself, as before. A session's count does not begin while an earlier entry's agent stands, so nothing that agent commits counts as the session's.

## Capabilities

### New Capabilities

### Modified Capabilities

- `stage-runs`: a stage that waits for room counts from its entry, and a session's second start after a lapse counts its first start's work.
- `statechart-kinds`: a session of an entry that is over starts no agent, and a later session waits for an earlier entry's agent to end.

## Impact

- `crates/flume-core/src/start.rs`: `claim` refuses a session of an entry that is over, ends earlier entries' agents and waits while one stands, and begins a waiting stage's count at its entry.
- `crates/flume-core/src/chart.rs`: `over` gives a session's refusal, and `end_over_agents` ends earlier entries' agents.
- `crates/flume-core/src/acts.rs`: the retry act refuses a session of an entry that is over.
- `crates/flume-core/src/hibernate.rs`: a resume reads the new refusal.
- `crates/flume-conformance/src/engine/statecharts.rs`: four scenarios.
- No seam change, no held state's shape change, and no change to `reading.rs` or the stop check's words: they read the count that the start carries.
