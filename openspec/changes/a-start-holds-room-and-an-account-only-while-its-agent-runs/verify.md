# Verify

The change at `f3787dc7e`, on `change/a-start-holds-room-and-an-account-only-while-its-agent-runs`,
against its base `bolt/flume-follows-each-agent-by-one-observation`, last taken in at `138761c6c`.

**Outcome: the checks pass and the work meets the change's specs.**

## The gate's checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once
with no command after it, exited 0: `passed: 25 tasks`. sluice left out
`site:release`, which runs only in its forge pool.

## OpenSpec

- `openspec instructions apply --change ... --json`: 23 tasks, 23 done.
- `openspec validate ... --strict`: the change is valid.
- Each modified requirement stands in the main specs under its name, and
  its delta drops no scenario of it.

## The requirements

Each was read against the code, and each test or engine scenario that a
requirement's scenarios name was read against the scenario's words. All
of them ran in the gate's run and passed, but for the two scenarios of
`terminal-profiles` named below the table.

| spec | requirement | met by |
|---|---|---|
| agent-observation | A start still open closes at its agent's exit as its state names | `deliver_reading`, `deliver.rs` |
| agent-observation | A copy that the terminal brought back is ended before the place's next start | `end_copies`, `end.rs`, run by `claim` |
| agent-observation | A copy that is not quiet holds the place's next start | `end_copies`, reading what stands by `Engine::stands`, so a terminal that holds no agent holds no start |
| agent-observation | flume host stops the agent of a start closed never begun once it is quiet | `end_never_begun`, `deliver.rs` |
| agent-observation | An agent that outlives its start's close is reported once | `end_never_begun`, and `agent holds room` in `telemetry.rs` |
| agent-observation | One status reads each start's observation once | `Seen`, `observe.rs` |
| agent-observation | A start whose watch is out of reach holds room and is said once | `record_of`, and `agent unknown` in `telemetry.rs` |
| host-queue | Status gives the starts behind each count of room | `queue_seen` and `host_status`, `room.rs` |
| host-queue | The person's form names the starts behind each count | `label_lines` and `pool_lines`, `print.rs` |
| seam-contracts | The terminal seam's kept answers from what its tidies recorded | herdr's and Rex's `kept` |
| seam-fakes | The fake terminal logs each read of a watch | `FakeWatch::heard` |
| terminal-profiles | herdr's kept, a kept tab's record, and a workspace whose panes are unread | herdr's `tidy`, `tidy_workspace` and `kept` |
| terminal-profiles | Rex's kept names what its tidies recorded | Rex's `tidy_window`, `held_session` and `kept` |
| terminal-profiles | herdr shows clues | herdr's `show` |
| terminal-profiles | What Rex's show answers | Rex's `show` and `labelled` |

## Not run here

The tools layer, over the pinned herdr and Rex, is in no gate, and this
stage did not run it. It holds the tools tests that tasks 6.1, 7.1 and
8.2 name, and the scenarios "The row follows the line" and "A server that
does not answer", which the main specs held before this change.
