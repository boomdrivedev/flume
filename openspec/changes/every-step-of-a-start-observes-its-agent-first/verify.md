# Verify

Verified at `428c0af51` against `bolt/flume-follows-each-agent-by-one-observation`. The checks pass, and the work meets each requirement of the change's specs.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once, exits 0: 58 tasks passed, 30 of them replayed from sluice's records. sluice left out `site:release`, which runs only in forge.

The engine's scenarios (`the_engine_passes_its_scenarios`) and `a_members_answer_moves_a_stop_short_through_flume_host` are among what passed.

## OpenSpec

- `openspec instructions apply --change every-step-of-a-start-observes-its-agent-first --json`: 21 of 21 tasks done.
- `openspec validate every-step-of-a-start-observes-its-agent-first --strict`: valid.

## Requirements

| Capability | Requirement | Result |
|---|---|---|
| agent-observation | A start begun before the host booted is exited by the reboot | met |
| agent-observation | Every step of a start observes its agent before it acts | met |
| settling | flume host observes every live start before it watches for anything else | met |
| settling | A watch reads only the places where something is pending | met |
| settling | flume host's start waits on no merge queue | met |
| held-state | A restart loses nothing | met |
| held-state | An agent brought back in a conversation's pane is left for a person | met |
| held-state | A retry ends what its stage's last start left in its pane | met |
| held-state | A terminal that holds no agent leaves nothing in a pane | met |
| terminal-profiles | herdr's watch is its agent's process exit | met by reading |
| terminal-profiles | herdr's watch hears its pane where it reads no process | met by reading |
| seam-contracts | The host gives when it booted | met |
| seam-contracts | The terminal seam says whether it holds its agents | met |
| seam-fakes | The fake host reboots | met |
| seam-fakes | The fake terminal scripts that it holds no agent | met |

"Met" rests on reading the code and on each scenario's test, which the checks cover. Every test the specs name exists. The `terminal-profiles` scenarios against the pinned herdr are in the tools layer, which this stage does not run, so those two rest on reading the code and the tests.

## Limits seen by reading

None of these breaks a requirement or a scenario, and none was run.

- **A stop does not reach a left agent in two waits.** `left_agent` (`crates/flume-core/src/observe.rs`) gives the agent left in a conversation's pane while its stage is lost, never begun, or waiting beside a never-begun start. It gives none once that stage is put on hold, or while a lost conversation's retry waits. There, status does not name the agent and a stop answers that the place has no live agent. A drop still ends it, and each retry still waits for it. The lost conversation's case was so before this change.
- **The host's start waits for a place's settle lock.** `close_exited` (`crates/flume-core/src/settle.rs`) takes that lock as a settle does, by design decision 1. A settle that another flume command runs, held by a silent merge queue, would hold flume host's start at that place until it ends.
