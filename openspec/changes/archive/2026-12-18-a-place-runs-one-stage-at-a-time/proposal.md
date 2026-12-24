# Proposal

## Why

A client's planner found this on 2026-12-18 on a switchboard change. afterthought-operator and boomdrive-operator relayed it. Verify sent the place back, and its stage `main.apply#1/1` sat `waiting_for_room`. The planner ran `flume retry --stage main.apply#1/1 --words ...`. flume started `main.apply#2/1`, and `main.apply#1/1`'s wait went on, so both ran. The two agents worked the same change branch, and one committed a format fix made from files the other had formatted.

The host ran flume 0.55.0. The fix of 2026-12-15 is on main but in no release (`a-restarted-stage-ends-earlier-agents-and-counts-its-entrys-work`). On main a retry of a session whose entry is over is refused, and names the session of the entry that works. Main still has three faults:

1. **A retry of a stage that waits for room leaves its wait open.** The retry writes the stage waiting again in the same write, so the store records no end and no new wait. The earlier wait goes on under the retry's words, and the store holds one wait where two runs were asked.
2. **A wait for room does not count as the place's run.** A simple kind's place refuses a start only while an agent is live. A stage that waits beside another stage that waits, or beside a start, is let start.
3. **A refusal names no run.** A start refused beside a live agent says "an agent of the place is live", and names neither the stage nor the run that holds the place.

## What Changes

- **One run at a time.** A place of a simple kind has at most one stage run working, starting or waiting for room. A statechart place has at most one run of each session, and a session that waits counts as that run.
- **A retry replaces the wait.** A retry of a stage that waits for room ends the wait in its own write, so the store records `RoomWaitEnded` before the retry's fresh run starts or waits again. The fresh run carries the retry's words alone. In a simple kind's place, the retry ends the place's one wait, whatever stage waits.
- **flume refuses rather than doubling.** A start beside the run that holds the place is refused, and the refusal names that run: its stage, its run number and its state. A wait for room that is not that run ends.
- **An entry that is over ends its waits.** Before a statechart session starts, flume ends the wait for room of each session whose entry is over, as it ends their live agents.
- A retry of a stage whose agent is live ends that agent first, as before, and never opens beside it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `stage-runs`: a place of a simple kind has one stage run at a time, a wait for room among them, and a start beside it is refused naming it.
- `caller-acts`: a retry of a stage that waits for room ends that wait before its fresh run starts or waits.
- `drive-stores`: a retry's end of a wait is committed before the fresh run's wait or start.
- `statechart-kinds`: a session that waits for room is that session's run, and a session of an entry that is over has its wait ended before a later session starts.

## Impact

- `crates/flume-core/src/start.rs`: `holding` names the run that holds the place, `end_wait` takes a stage out of its wait, and `claim` refuses with `Start::Holds` in place of `Start::AgentLive`.
- `crates/flume-core/src/acts.rs`: the retry ends the wait it replaces in its first write.
- `crates/flume-core/src/chart.rs`: `end_over_agents` ends the waits of sessions whose entry is over.
- `crates/flume-core/src/hibernate.rs`: a resume reads the new refusal.
- `crates/flume-conformance/src/engine/`: five scenarios in `drive_store.rs`, `statecharts.rs`, `stage_runs.rs` and `caller_acts.rs`.
- `site/src/content/docs/guides/callers-and-holds.md`: the retry of a stage that waits for room.
- No seam change, no change to the held state's shape, and no change to the store's events.
