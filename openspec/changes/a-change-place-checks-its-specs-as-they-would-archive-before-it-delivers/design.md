# Design

## Context

See `proposal.md` for why. flume's own change@5 is the change kind of
every change place of flume's. Its construct writes each part of the
change from `openspec instructions <part> --change <name> --json`, whose
context and rules bind what it writes, and it commits once
`openspec validate <name> --strict` passes. Its code stage, wherever it
writes anything of the change but a task's tick, holds what it wrote to
the same strict check. The instructions carry the rules that
`openspec/config.yaml` gives each part, under `rules.<part>`.

`root:changes` (`check-changes.sh`) runs `openspec validate --changes
--strict`, then archives each open change alone into a scratch copy of
the tree's specs and holds each spec the archive writes to `openspec
validate --strict`. It writes nothing in the tree, and it fails no
change for a task left open. It is the check that finds a MODIFIED
requirement past 500 characters, which the strict check of a change
alone passes.

The claims this design relies on:

- `each-open-change-is-validated-as-it-would-archive-alone-against-the-trees-specs`
  and `open-changes-archive-cleanly`: what `root:changes` checks, and
  that it writes nothing in the tree.
- `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`:
  each task names the narrowest check that shows it done, and no task
  runs the repository's whole checks. `root:changes` is one project's
  task, not the whole checks.
- `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`: a
  released version keeps its content, so change@5's prompts do not
  change.
- `each-next-version-of-a-family-kind-is-a-statechart-kind`: the next
  version of change is a statechart kind, which this change does not
  make.
- `a-changes-planning-is-complete-as-openspec-reads-it`: OpenSpec's own
  status reads this change's planning complete with its specs skipped.
- `tools-at-their-pinned-versions`: the rules name the moon task, which
  runs the OpenSpec that `devenv.nix` pins.

## Goals / Non-Goals

**Goals:**

- Every change place of flume's runs `root:changes` before it commits a
  change's specs, at construct and at code, and fixes each requirement
  that the check refuses.

**Non-Goals:**

- No new version of flume's own change, and no change to any kind's
  prompts.
- No change to `root:changes`, `check-changes.sh` or its cases.
- The rules of the family's other repositories. Each takes the same two
  rules in a chore of its own.

## Decisions

### 1. The check is a rule of the repository's OpenSpec configuration

The two rules go into flume's own `openspec/config.yaml`, which every
change place of flume's reads through `openspec instructions`. This is
the design's answer of 2026-12-05 to this place's question. The claim
`a-change-place-checks-its-specs-as-they-would-archive-before-it-commits-them`,
proposed, holds this decision.

Not taken:

- change@6 built as the statechart kind that
  `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`
  describes, with the check in its propose and apply. That build needs
  work in the seams, the core and the merge-queue profile, far past this
  change.
- A simple change@6 that carries the check. It departs from both claims
  above.

### 2. The words of the two rules

Under `rules.specs`, after the rule that is there:

> Before you commit a change's specs, run the repository's check of each
> open change as it would archive (`moon run root:changes` in the shell)
> and fix each requirement it refuses. A requirement, as the archive
> writes it, holds 500 characters or less.

Under `rules.tasks`, after the last rule that is there:

> A task that edits a spec names `moon run root:changes` as its check.

These are the design's words. A task writes that check as the first
rule of `rules.tasks` writes one project's task, `sluice exec <base> --
moon run root:changes`. The specs rule names the repository's own
check, not `openspec archive` run by hand: `root:changes` archives into
a scratch copy and writes nothing in the tree.

### 3. No spec delta

No requirement of `openspec/specs/` says what flume's OpenSpec rules
hold, and the change changes no behavior of flume's that a spec
describes. So the change's `.openspec.yaml` sets `skip_specs: true`,
which OpenSpec reads as specs skipped and passes in `openspec validate
--strict`.

Not taken: a requirement in `the-gate` that says what the rules hold.
It would be a requirement made only to give the change a delta, and
OpenSpec's own instructions rule that out.

### 4. The task's check is OpenSpec's instructions

The one task shows itself done by `openspec instructions specs` and
`openspec instructions tasks` for this change, which give the rules of
`openspec/config.yaml` as each part's writer reads them. This is the
check the design named. No moon task reads the words of
`openspec/config.yaml`.

## Risks / Trade-offs

- [A rule binds by its words alone, and no check fails a change whose
  writer did not run `root:changes`.] → The verify stage and the archive
  still find such a requirement, as they do now. The rule moves the find
  earlier, and it does not replace them.
- [`root:changes` checks every open change in the tree, not this one
  alone.] → A change place holds its own change, and an open change of
  another branch is not in its tree. Where two open changes stand in
  one tree, the check names each change that fails.
- [The family's other repositories go on without the rule until their
  own chores land.] → Each repository's rules are its own. The
  design queues those chores.
