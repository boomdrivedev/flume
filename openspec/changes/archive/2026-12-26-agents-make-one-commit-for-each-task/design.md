# Design

## Context

See proposal.md for why. A version of a kind is a directory under `crates/flume/src/profiles/kinds/weir/own/`, built in by `OWN` in `mod.rs`, its hash recorded in `built_in.rs`. weir's kind format names `lands_as` from a revision newer than the one flume pins. The pinned weir reads past the key, on a statechart kind too, and refuses nothing.

Claims this design relies on:

- `flumes-kinds-make-one-commit-for-each-task-with-its-tick`: which commits each stage makes.
- `flume-lands-a-place-under-its-title-and-its-kinds-type`: `lands_as`, `feat` for change.
- `flumes-hand-offs`, the narrative: "A stage of a Flume kind hands on what it wrote, never what its agent remembers."
- `a-kinds-content-matches-its-locks-hash-at-each-launch`: change@13 keeps its content, so this is change@14.
- `each-next-version-of-a-family-kind-is-a-statechart-kind`: change@14 is one.
- `a-branchs-history-is-never-rewritten`: no squash, amend or rebase.
- `a-steps-report-is-written-where-no-gate-reads`: verify still writes nothing in the place while the checks run.
- `flume-defines-no-field-of-the-kind-format`: flume reads no `lands_as` of its own.

One claim it departs from: `flumes-own-kinds-are-fix-chore-and-plan-and-each-lands` gives the change kind to boomdrive-alpha. That plugin holds no kind yet and every place runs flume's change, so the version its agents take next is here, as change@13 is (boomdrive-planner, 2026-12-26).

## Goals / Non-Goals

**Goals:**

- change@14's prompts give the words below, and nothing else of change@13's prompts changes.

**Non-Goals:**

- How flume reads `lands_as` and submits a place under its title: the change each-piece-of-work-lands-under-a-plain-title, with weir's pin.
- fix@3 and chore@3, and a new crew/bolt that names them.
- A check that counts an agent's commits.

## Decisions

### The words

Each entry gives change@13's words and change@14's in their place, byte for byte.

**propose**

1. `Commit the change on {{branch}} only once the strict check and the archive check both pass.` becomes:
   > Commit the change on {{branch}} only once the strict check and the archive check both pass, in one commit that holds its proposal, specs, design and tasks. Where you are started again with the change already committed, what you mend is one commit more. Each commit's message is a Conventional Commit that says what the commit does.

**apply**

1. `Commit as you go on {{branch}}.` becomes:
   > Once a task is ticked, commit it on {{branch}} in one commit that holds its code, its test and its tick, before you begin the next. Never commit a tick, a report or a document alone, unless it is all that the task made. Never squash or amend a commit, and never rebase. Each commit's message is a Conventional Commit that says what the commit does.
2. `Commit what you wrote only once each check passes.` becomes:
   > Commit what you wrote with the task it serves, and only once each check passes.
3. In the words of a stage started again, `ticked once that check passes.` becomes:
   > ticked once that check passes, and commit the fix, its test and that task in one commit.

**verify**

1. `the checks' outcome and OpenSpec's among it, and commit it on {{branch}}.` becomes:
   > the checks' outcome and OpenSpec's among it, and leave it uncommitted until you know which of the two commits below holds it.
2. `commit the archive on {{branch}}, the report and every spec it wrote with it.` becomes:
   > make one commit on {{branch}} that holds the archive, the report and every spec the archive wrote. Its message is a Conventional Commit that says what the commit does.
3. `archive nothing, leaving {{branch}} as your report's commit left it: stop short` becomes:
   > archive nothing, and commit the report alone on {{branch}}, its message a Conventional Commit that says what the commit does: stop short

**Handing on**, one paragraph in each prompt, directly before the paragraph that holds `{{needs}}`; in propose and apply that is after the pointer to Boom's skill, and in verify it is before the paragraph where the work goes back:

> A stage hands on what it wrote, never what its agent remembers: the next agent starts fresh and reads the branch, not your session. Before you are quiet, see that what it needs is written there, and that `git status` shows nothing of yours left uncommitted.

No sentence outside the words of a stage started again names a merge, a submit or a push, which the prompt tests rule out.

### A report alone, where the work goes back

The brief wants no commit of a report alone but the archive's. The accepted claim gives verify one with the report alone where the work goes back, since the next apply reads it on the branch. The claim is followed, and the round costs one commit.

Alternative: leave the report uncommitted. The next stage's place would then hold a file beyond its head, and its checks' run would go unrecorded.

### `lands_as` before weir's pin moves

change@14 gives the key now, so its content and its hash are final when flume begins to read it. Alternative: wait for the pin. The version would need the key later, and a version that stands never changes.

## Risks / Trade-offs

- [The unlanded change flume-refuses-a-key-that-a-kind-does-not-have would refuse `lands_as` under today's pin] → it lands with or after a weir that names the key; the tests of flume's own kinds fail otherwise.
- [change@14's landings still say `chore` until flume reads `lands_as`] → the change beside this one reads it; nothing here depends on the order.
- [An agent can still commit a tick alone] → the words are what a kind can give; the landing's title keeps the release notes clean.
