# Proposal

## Why

Two changes that a script made can touch one file, such as a lock file, and the merge queue then finds the second in conflict. The script can make its change again exactly, at the cost of one run (`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`). A statechart kind can already send a conflict to a command stage, but flume tells the command nothing of the conflict. The revision that the merge queue tested against reaches only an agent, inside its words, so the script cannot take that work in.

## What Changes

- **A command's run is given the revision.** While the place's newest submission stands in conflict, flume gives each command stage's run `FLUME_CONFLICT_REVISION`, the base's revision that the merge queue tested against. A run with no such conflict gets no such variable, so one script serves the first run and each run after a conflict.
- **The run's record holds its digest**, so a run that began without the revision, or with another, runs nothing.
- **The kind's agent takes over with both words.** Where the command fails after a conflict, the agent of the stage that the kind names for the failure starts with the merge queue's words, the files contested and the revision, and then the command's failure.
- **A conflict that a command took in reaches no later agent.** Once the command passes, a later stage's agent is not told to take in what is already in the branch.
- **The kind's own limits hold.** The guards of the kind on `place.submissions`, and the command stage's `max_send_backs`, bound the tries as they do today. Past them the place waits on its caller.
- flume merges, rebases and commits nothing. A kind that sends no conflict to a command stage works as it does today, and no field of the kind format changes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `command-stages`: requirements for the revision that a command's run is given after a conflict, the record of it, the agent that takes over where the command fails, the conflict's words once the command passes, and the limit on the tries.

## Impact

- `crates/flume-seams/src/held.rs`: the place's held submission gains one optional field, the revision of its conflict.
- `crates/flume-core/src/submit.rs`, `start.rs`, `start_record.rs` and `chart.rs`: the revision held with the verdict, given to a command's run, and the words of a conflict beside a command's end.
- `crates/flume-conformance`: the scenarios of a command stage after a conflict.
- `site/src/content/docs/guides/kinds.mdx`: the command stages' section.
- No profile, event, seam operation or field of a kind changes. headwater's bump kind, which will use the variable, changes in headwater.
