# A place's checks are the ones its repository names for what it touched

## Why

flume's own change@6 tells its verify stage to run "the repository's
whole checks once, as the repository's instructions name them", which
leaves the agent to choose what "whole" means: a layer, every layer, a
suite of its own. Each such run waits for room under the host's bound
and runs checks the change never touched, while the merge queue runs its
gate once for each submission anyway. The brief settles it: every stage
of flume's own kinds that checks work runs the merge queue's checks
command, `sluice exec <base>` with no command after it, the checks its
head affects, once, and no wider suite or layer of its own choosing; a
single test by name while coding stays allowed
(`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`,
proposed).

## What Changes

- **The merge queue's checks.** The merge-queue seam gains `checks`:
  for a place, the command that runs in it the checks its merge queue
  names for what the place's head touched against its base. flume
  forms it and never runs it, and reads nothing it reports
  (`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`).
- **sluice's checks are `sluice exec <base>`.** The sluice profile forms
  the command from the place's base, with no command after it, running
  no `sluice` command and asking nothing of sluice host.
- **The fake merge queue's checks.** The fake gives a command of its own
  naming the place's base, and logs no call for it.
- **`{{checks}}`.** A prompt's new part fills with the place's merge
  queue's checks command. Where the repository binds no merge queue, or
  the place has no branch, nothing fills it, and a stage that asks for it
  stands refused naming it, as any part with nothing to fill it does.
- **flume's own change@7.** change@6's statechart at the next version,
  each prompt its own: verify runs `{{checks}}` once, with nothing after
  it, and runs no wider suite or layer; apply runs each task's own
  check, a single test by name while it codes, and never `{{checks}}`;
  propose gives no task `{{checks}}` or a suite or layer of the
  repository's. A bare `change` runs change@7; change@1 to change@6 stay
  side by side, and a place launched at one keeps it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `seam-contracts`: the merge-queue seam's checks, a command formed for
  a place, which creates no entry and runs nothing.
- `merge-queue-profile`: sluice's checks are `sluice exec <base>`,
  formed with no `sluice` command run.
- `seam-fakes`: the fake merge queue gives its checks naming the base
  and logs no call for them.
- `stage-runs`: a prompt's `{{checks}}` filled from the place's merge
  queue, and refused where nothing fills it.
- `kinds-profile`: flume's own kinds gain change@7, whose prompts run
  the merge queue's checks once at verify and never at a task.
- `kind-sources`: change@7's content hash recorded beside the others'.
- `launching`: a bare `change` runs change@7, and `change@8` is refused
  naming the versions held.
- `running-through`: a place of change@7 runs through as change@6's
  does, and change@6 is run where a lock records it.

## Impact

- `crates/flume-seams`: `MergeQueue::checks`, `PromptPart::Checks`.
- `crates/flume-core`: the prompt's fill of `{{checks}}` from the bound
  merge queue; a standing role's place, which has no branch, fills none.
- `crates/flume`: the sluice profile's `checks`; flume's own change@7,
  its declaration and three prompts, its hash recorded, the newest
  `change`; the stand-in merge queues of the commands' tests.
- `crates/flume-fakes`: the fake merge queue's `checks`.
- `crates/flume-conformance`: the fakes' own kinds gain change@7, and
  the launching, running-through, kinds and stage-runs scenarios.
- `site/`: the prompt parts' reference and the kinds guide.
- flume's own fix@2 and chore@2, and every earlier change, keep their
  content.
