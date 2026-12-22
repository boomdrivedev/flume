# Verify

The change at `82ae1a047`, on `change/a-start-holds-room-and-an-account-only-while-its-agent-runs`,
against its base `bolt/flume-follows-each-agent-by-one-observation` at `3edc96cb1`.

**Outcome: the checks fail and the work falls short. The change is not archived.**

## The gate's checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once
with no command after it, exited 1:
`failed: conformance:test, flume:test, plugin-claude:test`. Every other
task it ran passed.

- `plugin-claude:test`, 4 checks of `plugins/claude/tests/hooks.sh`:
  - `FAIL: the start after the spent one does not carry its conversation: null`
  - `FAIL: the carried start's command resumes no session: null`
  - `FAIL: the ack was taken in another session`
  - `FAIL: the record does not say another session:`
- `flume:test`, `a_wait_exits_by_its_outcome` at
  `crates/flume/tests/commands.rs:1666`:
  `code's start: Error("invalid type: null, expected struct StartHeld")`.
  Cargo stopped at that test target, so the crate's test targets after
  `commands` did not run.
- `conformance:test`, `no_tool_is_named_outside_a_profile`:
  `a tool is named outside a profile (code-outside-a-profile-names-no-tool): crates/flume-core/src/end.rs:503: herdr`.

## OpenSpec

- `openspec instructions apply --change ... --json`: 21 tasks, 21 done.
- `openspec validate ... --strict`: the change is valid.

## Findings

### 1. Under the printed-command profile, a place's next start never opens

`end_copies` (`crates/flume-core/src/end.rs:515`) takes any terminal
state but `Stopped`, under an exited start's identity, for a standing
copy. The printed profile answers `Unknown` for every agent, always
(`crates/flume/src/profiles/terminal/printed/mod.rs:589`, and the
terminal-profiles spec: "read every agent's state unknown, its exit heard
from its lease alone"). So each exited start there reads as a copy "not
quiet", and `claim` holds the next stage, retry or carried start in
`waiting_for_room` with no end. The printed terminal brings no agent back,
so there is no copy to wait for.

This is read from the code. It accounts for the failures of
`plugin-claude:test` and `a_wait_exits_by_its_outcome`: in both, the
start after an exited one is absent. Neither was run again with a fix.

It breaks "A copy that is not quiet holds the place's next start", which
holds a start only for a copy the terminal brought back. Decision 9's
table, "standing, not quiet or unread", does not say what a terminal that
reads no state gives, and needs to. The engine's scenarios pass because
the fake terminal reads an exited agent stopped; none runs a second start
over a terminal that always reads unknown.

### 2. The core names herdr

The doc comment of `end_copies`, `crates/flume-core/src/end.rs:503`,
says "as herdr's restore leaves a plain resume in a pane"
(`code-outside-a-profile-names-no-tool`).

### 3. herdr's `kept` does not name a tab that a tidy keeps

Where a person's pane stands in the place's own tab, herdr's `tidy`
keeps the tab, naming the pane, and leaves the tab's record
(`crates/flume/src/profiles/terminal/herdr/mod.rs:3083`). That record
makes `live_tabs` read the gone place's tab as a live place's, so
`tidy_workspace` writes no `kept`, and `kept()` also passes over the
workspace for that tab. Status then names nothing.

`kept` left this case out before the change too. The change's new
seam-contracts requirement now states it: `kept` "SHALL name each thing
the terminal made and keeps for what flume did not make, with what holds
it, as the terminal's tidies recorded it". The scenarios put the person's
pane in a tab of its own, so none covers it. This is read from the code;
no test was run for it.

## The requirements

| spec | requirement | reading |
|---|---|---|
| agent-observation | A start still open closes at its agent's exit as its state names | met |
| agent-observation | A copy that the terminal brought back is ended before the next start | its scenario passes |
| agent-observation | A copy that is not quiet holds the place's next start | its scenario passes; falls short by finding 1 |
| agent-observation | flume host stops a never-begun start's agent once quiet | met |
| agent-observation | An agent that outlives its start's close is reported once | met |
| agent-observation | One status reads each start's observation once | met |
| agent-observation | A start whose watch is out of reach holds room and is said once | met |
| host-queue | Status gives the starts behind each count of room | met |
| host-queue | The person's form names the starts behind each count | met |
| seam-contracts | The terminal seam's kept answers from what its tidies recorded | its scenarios pass; falls short by finding 3 |
| seam-fakes | The fake terminal logs each read of a watch | met |
| terminal-profiles | herdr's kept, Rex's kept, herdr shows clues, What Rex's show answers | the change's unit tests pass |

The engine, seam, fake and unit tests that the change's new scenarios
name passed in the gate's run. The tools layer (the pinned herdr and Rex,
tasks 6.1 and 7.1) is in no gate and was not run here.
