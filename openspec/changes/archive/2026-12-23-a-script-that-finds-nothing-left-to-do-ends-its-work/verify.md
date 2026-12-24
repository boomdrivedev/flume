# Verify

Verified at `eb8743391` against `bolt/a-script-can-make-its-change-again-after-a-conflict`. The checks pass, and the work meets each requirement of the change's specs.

## The checks

`sluice exec bolt/a-script-can-make-its-change-again-after-a-conflict`, run once, exits 0: 25 tasks passed. sluice left out `site:release`, which runs only in forge.

Each test that the tasks name for a scenario is among those that passed, with `the_engine_passes_its_scenarios`. The site's build found every internal link valid.

## OpenSpec

- `openspec instructions apply --change a-script-that-finds-nothing-left-to-do-ends-its-work --json`: 9 of 9 tasks done.
- `openspec validate a-script-that-finds-nothing-left-to-do-ends-its-work --strict`: valid.

## Requirements

The new scenarios are in `crates/flume-conformance/src/engine/nothing_left.rs`, over the fakes, unless the table says otherwise.

| Spec | Requirement | Scenarios | Result |
|---|---|---|---|
| `statechart-kinds` | A command's exit is evidence | 5 of 5 | met |
| `statechart-kinds` | A launch naming what flume does not bind is refused | 4 of 4, by the suite's earlier scenarios | met |
| `statechart-kinds` | The run's end submits or waits | 3 of 3, "Nothing changed" new | met |
| `command-stages` | A kind takes a failure on by its exit | 3 of 3 | met |
| `command-stages` | A failure no stage takes waits on its caller | 2 of 2, by the suite's earlier scenarios | met |
| `settling` | A landing place with no change ends in place of its submission | 7 of 7 | met |
| `settling` | A script that merged its base and left no change ends its place | 2 of 2 | met |
| `settling` | A landing kind's place is submitted at its head | 3 of 3, by the suite's earlier scenarios | met |
| `end-delivery` | A place with nothing left to do tells every recipient | 4 of 4 | met |
| `seam-contracts` | Git's history compares two revisions' files | 3 of 3, over the fake git and real git (`seams/history.rs`) | met |
| `seam-contracts` | The type of an end with nothing left to do | 1 of 1, in `round_trip.rs` | met |

"Met" rests on reading the code and on each scenario's test, which the checks cover.

The five amendments to claims that the design names stand in Boom as proposed, and wait on the person.

## Limits

- Three behaviors that the design gives and no scenario of the specs names were read in the code, and no new test holds them: the words of a base place whose fix held nothing to submit (`fixes.rs`), the wait on a landing that the forge refused after a failed command's exit was taken to the end (`waits_on_its_submission` in `submit.rs`), and the submission of a place whose own entry is still open or whose records cannot be read (`submit_here`).
- No scenario compares two revisions that differ in a file's mode alone. The read compares the ids of the two trees, which hold each file's mode.
- The guide's example scripts were read and not run. No check runs them.
- The tools and live layers were not run, as this stage runs only the gate's checks.
