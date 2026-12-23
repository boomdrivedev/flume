# Verify

Verified at `c0ee1475c` against `bolt/a-script-can-make-its-change-again-after-a-conflict`. The checks pass, and the work meets each requirement of the change's specs.

## The checks

`sluice exec bolt/a-script-can-make-its-change-again-after-a-conflict`, run once, exits 0: 49 tasks passed, 24 of them replayed from sluice's records. sluice left out `site:release`, which runs only in forge.

`a_conflicts_revision_is_held`, `a_script_makes_its_change_again_after_a_conflict` and `the_engine_passes_its_scenarios` are among the tests that passed, and the site's build found every internal link valid.

## OpenSpec

- `openspec instructions apply --change flume-gives-a-script-the-revision-that-its-change-conflicts-with --json`: 5 of 5 tasks done.
- `openspec validate flume-gives-a-script-the-revision-that-its-change-conflicts-with --strict`: valid.

## Requirements

All are of `command-stages`. Each scenario has one of its own in `crates/flume-conformance/src/engine/conflict_commands.rs`, over the fakes.

| Requirement | Scenarios | Result |
|---|---|---|
| A command's run after a conflict is given the revision tested against | 4 of 4 | met |
| The start's record holds the conflict's revision by its digest | 1 of 1 | met |
| The kind's agent takes over a conflict its command failed on | 2 of 2 | met |
| A conflict its command took in is told to no later agent | 1 of 1 | met |
| A command's tries after a conflict keep to the kind's limit | 2 of 2 | met |

"Met" rests on reading the code and on each scenario's test, which the checks cover.

## Limits

- "The fakes record no merge, rebase or commit of flume's" is tested by where the place's branch and the base stand after the run, not by a log of git's calls.
- The guide's example script was read and not run. No check runs it.
- The tools and live layers were not run, as this stage runs only the gate's checks.
