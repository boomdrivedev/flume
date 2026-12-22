# Verify

The change at `4799fd66d`, on `change/a-start-holds-room-and-an-account-only-while-its-agent-runs`,
against its base `bolt/flume-follows-each-agent-by-one-observation` at `4f8bb29dd`.

**Outcome: the gate's checks pass and the work meets the change.**

## The gate's checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once
with no command after it, exited 0: `passed: 25 tasks`. sluice left out
`site:release`, which runs only in its forge pool.

## OpenSpec

- `openspec instructions apply --change ... --json`: 24 tasks, 24 done.
- `openspec validate ... --strict`: the change is valid.
- Each modified requirement stands in the main specs under its name, and
  its delta drops no scenario of it. No added requirement stands there yet.

## The requirements

Each was read against the code, and the tests and engine scenarios that
the change adds were read against the words of the scenarios they hold.
The engine, seam, fake and unit tests among them are in the gate's run.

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

The base's reading of every place once for a whole status, taken in at
`4adf67005`, stands with this change's one reading of each start:
`host_status` reads the starts of that one reading through the status's
memo. flume host builds its engine afresh for each read, so no two
statuses share a memo.

## Not run here

The tools layer, over the pinned herdr and Rex, is in no gate, and this
stage did not run it. It holds the tools tests that tasks 6.1, 7.1, 8.2
and 8.3 name, and scenarios of "herdr shows clues" and "What Rex's show
answers" that the main specs held before this change. The test of 8.3,
`show_passes_over_a_window_rex_closed_and_fails_naming_a_server_that_does_not_answer`,
was read: it checks that show drops the closed window's record, and opens
the place's next agent before it freezes the server, so the failure has a
window to name, as its two scenarios say.
