# Verify

Verified at `7ad699a99` against `bolt/flume-follows-each-agent-by-one-observation`. The checks pass, and the work meets each requirement of the change's specs.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation` exits 0: `passed: 25 tasks`, no test failed. sluice left out `site:release`, which runs only in forge.

An earlier call of the same command, made from the change's own folder rather than the place's root, exited 3 before any check: sluice found no git repository at that folder. The checks themselves ran once.

## OpenSpec

- `openspec instructions apply --change flume-finds-counts-and-stops-what-a-late-open-left --json`: 26 of 26 tasks done.
- `openspec validate flume-finds-counts-and-stops-what-a-late-open-left --strict`: valid.

## Requirements

| Capability | Requirement | Result |
|---|---|---|
| agent-observation | A start comes up until its terminal names its agent | met |
| agent-observation | flume host stops the agent of a start closed never begun once it is quiet | met |
| agent-observation | A start whose open went unanswered is unknown and holds its room | met |
| agent-observation | What an unanswered open left is stopped once it is quiet | met |
| agent-observation | An unanswered start ends only on the terminal's own answer | met |
| caller-acts | No act goes past a start that the terminal has not answered for | met |
| command-stages | A command's run whose open went unanswered holds its stage | met |
| seam-contracts | The terminal's open answers unanswered where a call of it went unanswered | met |
| seam-contracts | The held start keeps its unanswered open | met |
| seam-contracts | The type of an end for an agent that outlives its start | met |
| seam-fakes | The fake terminal scripts an open with no answer | met |
| stage-runs | An agent that outlives its start past its limit is said once | met |
| terminal-profiles | herdr's open answers unanswered where herdr gave no answer | met |
| terminal-profiles | herdr's record of an unanswered open names the start | met |
| terminal-profiles | herdr finds what an unanswered open left | met; its scenario "The pinned herdr answers late" by reading |
| terminal-profiles | herdr tells a pane whose environment the system hides by its shell's mark | met |
| terminal-profiles | herdr answers nothing left only on two reads a bound apart | met |
| terminal-profiles | Rex's open answers unanswered where Rex gave no answer | met |
| terminal-profiles | Rex finds what an unanswered open left | met |

"Met" rests on reading the code and on each scenario's test. Every test and engine scenario the specs name exists, and each passed in the checks but one: `herdr_finds_what_an_unanswered_open_left`, against the pinned herdr, is in the tools layer, which this stage does not run. That scenario rests on reading the code and the test.

## Limits seen by reading

This breaks no scenario, and was not run.

- **A session name's holder that cannot be read refuses the open.** Where an open is given a session name that another start carries, each profile reads that start's state before it asks the terminal to make anything (`open` in `crates/flume/src/profiles/terminal/herdr/mod.rs`, `carrier` in `crates/flume/src/profiles/terminal/rex/mod.rs`). A terminal that does not answer that read leaves the state unknown, and the open is refused as the name being carried by a live agent, not answered unanswered. It was so before this change. Nothing was made by then, so nothing can come up late; only the words are inexact.
