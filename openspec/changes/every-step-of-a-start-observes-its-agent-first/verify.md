# Verify

Verified at `9b37bd92d` against `bolt/flume-follows-each-agent-by-one-observation`. The work falls short: one required check fails, and one requirement is not met. The change is not archived.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once, exits 1: `failed: flume:test`. Its other checks pass, `conformance:test`, `flume:calls`, `flume:lint` and `root:changes` among them. sluice left out `site:release`, which runs only in forge.

In `flume:test`, one test of the `commands` target fails, and 43 pass. `a_members_answer_moves_a_stop_short_through_flume_host` panics at `crates/flume/tests/commands.rs:3420`, the member's answer refused with these words:

> a retry ends what stands in the pane of the stage code's last start before its next start, which is not the stage's agent, and the agent flume:79a96fc2a5e9:fix--one:code:1 is not quiet; ask again forced to end it

The `flume` crate's test targets after `commands` may not have run: cargo stops at the first target that fails.

## OpenSpec

- `openspec instructions apply --change every-step-of-a-start-observes-its-agent-first --json`: `all_done`, 18 of 18 tasks.
- `openspec validate every-step-of-a-start-observes-its-agent-first --strict`: valid.
- `openspec archive`: not run, since the work falls short.

## Findings

### 1. A retry under the printed command is refused, forced or not

This is the failing check. `end_left_behind` (`crates/flume-core/src/acts.rs`) runs for each exited start of a stage that is not a conversation, and `end_left_in_pane` takes every state but `Stopped` as something standing in the pane. The printed command's `state` always answers `Unknown`, and its `close` always refuses (`crates/flume/src/profiles/terminal/printed/mod.rs`). So once a printed start's agent has ended:

- an unforced retry or answer is refused as "not quiet", which is the failure above;
- a forced one is refused too, since the close is refused. This follows from the code and was not run.

The requirement "A retry ends what its stage's last start left in its pane" ends what the terminal holds under the identity. The printed command holds nothing.

`brought_back` (`crates/flume-core/src/end.rs`) and `left_holds` (`crates/flume-core/src/live.rs`) compare with `Stopped` the same way. By the code, a printed conversation closed never begun and exited is written `left_in_pane` with nothing there, and its retry then waits with no end. This was not run.

### 2. A second retry of a never-begun talk opens beside the agent left in its pane

The requirement "An agent brought back in a conversation's pane is left for a person" says a caller's retry SHALL wait while that agent stands. The first retry waits. A second does not.

`left_in_never_begun` reads only a stage in `NeverBegun`. After the first retry the stage is `WaitingForRoom`, with `room.left` naming the start. The second retry finds nothing left, `end_wait` drops the wait with its `left`, and the start opens.

It was shown by a temporary second `retry` added to the engine scenario `restart: a bare agent in a never-begun talk's pane is left for a person, a retry waits while it stands, and a stop ends it`, since removed. The second retry was taken, and the log holds `open …research--one:talk:2` while the agent of `talk:1` still stood: `(1, Some(Begun)) where (0, Some(WaitingForRoom)) was due`. No scenario covers it.

### 3. Doc comments out of place

In `crates/flume-core/src/acts.rs`:

- `left_in_never_begun` was put between `carries_lost` and its doc comment, so it carries both comments and `carries_lost` has none.
- In `retry`'s doc comment, "So does a retry of a conversation whose agent, kept open for its answer, was let go" now follows the text on ending what a pane holds, and no longer the lost conversation it refers to.

## Requirements

| Capability | Requirement | Result |
|---|---|---|
| agent-observation | A start begun before the host booted is exited by the reboot | met |
| agent-observation | Every step of a start observes its agent before it acts | met |
| settling | flume host observes every live start before it watches for anything else | met |
| settling | A watch reads only the places where something is pending | met |
| settling | flume host's start waits on no merge queue | met |
| held-state | A restart loses nothing | met |
| held-state | An agent brought back in a conversation's pane is left for a person | not met, findings 1 and 2 |
| held-state | A retry ends what its stage's last start left in its pane | its scenario passes; not met under the printed command, finding 1 |
| terminal-profiles | herdr's watch is its agent's process exit | met by reading |
| terminal-profiles | herdr's watch hears its pane where it reads no process | met by reading |
| seam-contracts | The host gives when it booted | met |
| seam-fakes | The fake host reboots | met |

"Met" rests on reading the code and each scenario's test, which the checks ran. The scenarios of `terminal-profiles` against the pinned herdr are in the tools layer, which this stage does not run.
