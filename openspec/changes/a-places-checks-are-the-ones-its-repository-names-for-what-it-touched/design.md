# Design

## Context

See proposal.md for why. Today:

- change@6's verify prompt asks for "the repository's whole checks once,
  as the repository's instructions name them"; its apply prompt runs
  each task's own check and "not the repository's whole checks"; its
  propose prompt gives no task "the repository's whole checks". No
  prompt names what the checks are, so each agent reads "whole" as it
  likes.
- `an-agent-checks-its-places-changes-with-the-merge-queues-own-command`
  already says that the merge queue's profile gives the command and a
  prompt's check part fills with it, so that no kind of flume's names a
  merge queue. Neither the seam method nor the part exists:
  `MergeQueue` has no `checks`, and `PromptPart` has no `Checks`.
- The prompt renderer (`flume-core/src/prompt.rs`) fills each part by
  name and refuses a part with nothing to fill it; the place's fill
  (`flume-core/src/start.rs`) reaches the seams through `Bound`, which
  holds the place's merge queue where the repository binds one.
- flume's own kinds are packages whose content hash a check records
  (`crates/flume/tests/profiles/built_in.rs`), so a changed prompt is a
  new version. The conformance suite holds its own copy of flume's own
  kinds, naming no tool (`flume-conformance/src/fake_harness.rs`).
- Under sluice, `sluice exec <base>` with no command runs, under the
  host's bound, the checks the base's policy requires for the projects
  the worktree's head affects.

The claims this design rests on:
`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`
(proposed with this change, 5b95af3f4e50),
`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`,
`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`,
`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands` (its
new version with change@7 proposed, 6d05316fa486),
`each-next-version-of-a-family-kind-is-a-statechart-kind`,
`flumes-own-kinds-give-their-agents-full-and-one-way-to-ask`,
`a-change-place-checks-its-specs-as-they-would-archive-before-it-commits-them`,
`a-prompt-is-filled-whole-and-never-sent-with-a-blank`,
`flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands`,
`the-merge-queue-seam-submits-and-reads-and-holds-no-wait`,
`code-outside-a-profile-names-no-tool`,
`flume-defines-no-field-of-the-kind-format` and
`each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`.

## Goals / Non-Goals

**Goals:**

- One source for a place's checks command: the merge-queue seam, as the
  repository's `[profiles]` table binds it.
- flume's own newest change runs that command once, at verify, and no
  stage of it runs a wider suite or layer.

**Non-Goals:**

- flume runs no check and reads no check's outcome.
- fix@2 and chore@2 keep their content. Their code stage's prompt asks
  for no check at all. Their next versions are statechart kinds, which
  cannot yet start in a place that could not be made ready: weir's
  statechart format keeps `starts_unready` only as written, and flume
  maps each statechart kind as not starting unready. Those versions are
  the work of the change that builds fix@3 and chore@3.
- The sluice gate, its required tags and the repository's
  `.config/sluice.toml` stay as they are.

## Decisions

### The merge-queue seam gives the checks

`MergeQueue::checks(&self, place: &PlaceRef) -> String`: the command,
one line, that runs in the place's worktree the checks the merge queue
names for what its head touched against `place.base`. It is a required
method: every merge-queue profile gives one
(`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`).
It forms text and does nothing else: no entry, no ask, no process
(`the-merge-queue-seam-submits-and-reads-and-holds-no-wait`,
`flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands`).

- The sluice profile (`crates/flume/src/profiles/merge_queue/sluice`)
  answers `sluice exec <base>`. It adds no `--worktree`, since the agent
  runs the command in its place, and no command after `--`, since a
  command after `--` runs that command in place of the checks.
- The fake (`flume-fakes/src/merge_queue.rs`) answers `queue-checks
  <base>` and logs nothing, so a rendered prompt still leaves every
  fake's log empty.
- The stand-in queues of `crates/flume/tests/commands.rs` answer a
  command of their own naming the base.

Alternatives: the prompt naming `sluice exec` breaks
`code-outside-a-profile-names-no-tool` for every repository that binds
another merge queue; a kind field naming the command breaks
`flume-defines-no-field-of-the-kind-format`; keeping "as the
repository's instructions name them" leaves the choice to the agent,
which is the fault the brief names. An `Option` answer with a
`{{#checks}}…{{/checks}}` section was not taken: a prompt that renders
with no checks would run none, silently, where a refusal says why.

### `{{checks}}` is a prompt part filled from the bound merge queue

`PromptPart::Checks`, named `checks`, joins `PromptPart::ALL`. The fill
in `start.rs` gives `bound.merge_queue`'s `checks` for the place's
`PlaceRef`, and nothing where the binding names no merge queue, so a
stage that asks for it stands refused naming `checks`
(`a-prompt-is-filled-whole-and-never-sent-with-a-blank`). A standing
role's place has no branch and no base, so `Checks` joins the parts
`standing_role.rs` refuses for it. The core names no tool: it calls the
seam (`code-outside-a-profile-names-no-tool`).

### change@7 is change@6's statechart with prompts of its own

A released version keeps its content
(`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`), so
the new prompts are a new version, `own/change@7/`, beside change@6, and
the newest a bare `change` takes. Its `kind.toml` is change@6's at
`version = 7`, a statechart kind as
`each-next-version-of-a-family-kind-is-a-statechart-kind` requires, each
agent in `full` with the one way to ask
(`flumes-own-kinds-give-their-agents-full-and-one-way-to-ask`). Its
prompts are change@6's with these words changed:

- **verify**: first run `{{checks}}` once in the place, on the branch as
  it stands, with no command after it: the checks the repository's merge
  queue names for what the branch's head touched against `{{base}}`. Run
  no wider suite or layer of your own choosing, fix nothing, and run it
  no second time. "The whole checks" becomes "the checks" in the report
  and in the archive's conditions.
- **apply**: run each task's own check as it names it, and while you
  code one test by name; never `{{checks}}`, a suite or a layer of your
  own choosing, a task group's checks or every part the change touches.
  The verify stage runs `{{checks}}` once, after you.
- **propose**: give each task the narrowest check; no task runs
  `{{checks}}`, a suite or a layer, and verify runs `{{checks}}` once
  after every task is done. Its archive check in a scratch copy stays
  (`a-change-place-checks-its-specs-as-they-would-archive-before-it-commits-them`).

This departs from
`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`,
whose verify runs "the repository's whole checks": change@7's verify
runs the checks the head affects, since the merge queue runs its gate
once for each submission and a wider run at verify only waits for room
under the host's bound
(`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`).
The rest of that decision, one agent coding the change and each task
its own narrowest check, holds as written.

### The conformance suite's own kinds gain change@7

`flumes_own()` pushes change@7 after change@6, the same statechart text
at version 7 and prompts that ask for `{{checks}}`, so the engine's
scenarios prove the part filled from the fake merge queue. A scenario
that means change@6 names it by its version, since a bare `change`
takes change@7.

## Risks / Trade-offs

- [A failure under load in a test the change does not touch fails
  verify's one run] → verify reports it and stops short, as it does
  today; the apply stage's answer to it is the caller's, and no stage
  runs the checks a second time on its own.
- [A repository's merge queue whose checks run more than its gate] →
  the command is the profile's; a profile that gives a wider command is
  that profile's to narrow.
- [A place at change@6 keeps "the whole checks"] → it keeps its version
  to its end, as each place does; a new launch takes change@7.
