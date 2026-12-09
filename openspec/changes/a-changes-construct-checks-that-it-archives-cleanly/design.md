# Design

## Context

See `proposal.md` for why. flume's own kinds are built into the binary
by the kinds profile, `crates/flume/src/profiles/kinds/weir/`, one
directory per version under `own/`, each read through weir-kinds'
package reader at `flume/<name>@<version>` with its content's hash. The
list `OWN` in `mod.rs` holds change@1 to change@5, chore@1 and chore@2,
and fix@1 and fix@2, each name's versions in ascending order so its last
is its newest. `built_in.rs`'s `OWN_HASHES` records each version's hash,
and `the_hashes_recorded` fails where one moves.

change@5 is a simple kind. Its construct writes the change through
`openspec instructions` and commits it once `openspec validate <name>
--strict` passes. Its code ticks the tasks, and its verify runs the
whole checks once and archives the change. `root:changes`
(`check-changes.sh`) archives each open change alone into a scratch copy
of `openspec/` and holds each spec that it writes to `openspec validate
<spec> --type spec --strict`. flume's OpenSpec rules tell a writer to
run it, but they are flume's own, and no other repository has them.

main already runs statechart kinds on weir's engine
(`flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition`):
the stage template `stage@1`, a stage's sessions named
`<path>#<entry>/<n>`, a stage ended `passed`, `sent-back` or `stopped`
within its `max_send_backs`, the evidence `place.submission` and
`place.submissions`, a decision answered by `flume answer`, and a place
submitted once every top region is final. A package may hold a
statechart kind. A prompt of a statechart stage is filled from the same
vocabulary as a simple stage's: `{{name}}`, `{{place}}`, `{{branch}}`,
`{{base}}`, `{{brief}}`, `{{change}}`, `{{needs}}` and `{{words}}`
among it.

The claims this design relies on:

- `open-changes-archive-cleanly`: what the check holds a change to.
- `each-next-version-of-a-family-kind-is-a-statechart-kind` and
  `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`:
  change@6 is change@5 as a statechart kind with the stages propose,
  apply and verify, its goings-back within one bound and one decision
  past it, and change@5 keeps its content.
- `a-change-place-checks-its-specs-as-they-would-archive-before-it-commits-them`:
  a change place checks its specs as they would archive at construct and
  at code.
- `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`:
  apply is one agent for the whole change, and the whole checks run once,
  at verify.
- `a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`:
  a failed or conflicting submission goes back with the merge queue's
  words, within the kind's bound.
- `flumes-own-kinds-give-their-agents-full-and-one-way-to-ask`: each
  stage's agent runs in `full`, and each prompt gives stopping short as
  its one way to ask.
- `a-statechart-kind-composes-the-templates-rules-and-atoms-flume-binds`:
  change@6 names only the `stage` template and the atoms
  `place.submission` and `place.submissions`.
- `flume-reads-and-runs-both-kind-formats-side-by-side` and
  `a-launch-fixes-what-its-place-runs`: places launched at change@5 run
  change@5 to their end.
- `code-outside-a-profile-names-no-tool`: the prompts that name
  `openspec` lie in the kinds profile, as change@5's do.
- `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`: flume
  reads no repository's moon task.
- `a-fake-is-proved-by-its-seams-suite-alone`: the fake's own kinds pass
  the kinds scenarios that the profile passes.
- `a-code-comment-says-its-point-or-names-a-claim`: the declaration's
  comments name claims, never numbered clauses or records.

## Goals / Non-Goals

**Goals:**

- flume's own change@6, a statechart kind, whose propose commits a
  change only once it archives cleanly into a scratch copy of the specs.
- A bare `change` runs change@6, and every earlier version runs as
  before.

**Non-Goals:**

- fix@3 and chore@3, the other statechart versions that
  `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`
  names. Each is a unit of its own.
- Any change to the engine, a seam, the core, the change profile or the
  merge-queue profile.
- flume's `openspec/config.yaml` rules, `root:changes` and
  `check-changes.sh`, which stay as they are.

## Decisions

### 1. A new version, change@6, and change@5 unchanged

The check goes into change@6's prompts, and change@5's directory and
hash stay as released. A change to a released version's prompts breaks
`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`. A new
simple version breaks
`each-next-version-of-a-family-kind-is-a-statechart-kind`. The design
role ruled both on 2026-12-09.

The stages take the names that
`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands` gives,
`propose`, `apply` and `verify`, for OpenSpec's three steps. The ruling's
"change@6's construct prompt" is propose's prompt.

### 2. The declaration

`own/change@6/kind.toml`, its comments naming the claims above:

```toml
[kinds.change]
version = 6
title = "Change"
branch = "change"
lands = true

[kinds.change.regions.main]
initial = "propose"

[kinds.change.regions.main.states.propose]
machine = "stage"
params = { agents = [{ mode = "full" }], max_send_backs = 3, deliverables = ["change"], prompt = "prompts/propose.md" }
transitions = [
  { when = { final = "passed" }, to = "apply" },
  { when = { final = "sent-back" }, to = "propose", bump = "proposed-again" },
  { when = { final = "stopped" }, to = "waiting-to-propose" },
]

[kinds.change.regions.main.states.apply]
machine = "stage"
params = { agents = [{ mode = "full" }], max_send_backs = 3, deliverables = ["tasks"], prompt = "prompts/apply.md" }
transitions = [
  { when = { final = "passed" }, to = "verify" },
  { when = { final = "sent-back" }, to = "propose" },
  { when = { final = "stopped" }, to = "waiting" },
]

[kinds.change.regions.main.states.verify]
machine = "stage"
params = { agents = [{ mode = "full" }], max_send_backs = 3, deliverables = ["archived"], prompt = "prompts/verify.md" }
transitions = [
  { when = { final = "passed" }, to = "landing" },
  { when = { final = "sent-back" }, to = "apply" },
  { when = { final = "stopped" }, to = "waiting" },
]

[kinds.change.regions.main.states.landing]
final = true
transitions = [
  { when = { all = [
    { ev = "place.submission", in = ["failed", "conflict"] },
    { ev = "place.submissions", lte = 3 },
  ] }, to = "apply" },
  { when = { all = [
    { ev = "place.submission", in = ["failed", "conflict"] },
    { ev = "place.submissions", gt = 3 },
  ] }, to = "waiting" },
]

[kinds.change.regions.main.states.waiting]
decision = { kind = "past the bound", answers = ["retry"] }
transitions = [{ when = { response = "retry" }, to = "apply" }]

[kinds.change.regions.main.states.waiting-to-propose]
decision = { kind = "past the bound", answers = ["retry"] }
transitions = [{ when = { response = "retry" }, to = "propose" }]
```

A stage's found work is work for the stage before it. So a finding at
apply goes back to propose, a finding at verify goes back to apply, and
a finding at propose, which has no stage before it, runs propose again.
That transition goes to the state its region holds, and weir's engine
takes such a transition only where it does something: one with no
effect, bump or answer is nothing to do and never enters the state
again, so propose would stand at its end `sent-back` with nothing to
move it. The transition bumps the counter `proposed-again`, which the
engine takes, setting propose's ended run aside and starting its next
entry.
A failed or conflicting submission goes back to apply, as change@5's
goes back to code. A submission that the merge queue refuses or
withdraws matches no transition, and the place waits on its caller with
the merge queue's words, as `statechart-kinds` gives.

Not taken:

- The change profile's or the core's own bound for a statechart kind.
  flume decides no transition of a statechart kind, so the kind writes
  its bound.
- A state between, such as `proposing-again` with an `always`
  transition to propose, for a finding at propose. It adds a state that
  is no stage and no decision, which a place passes through and status
  may show, where the bump moves nothing but a count.

### 3. One bound of three

`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands` counts
change@6's goings-back within one bound. The engine counts each stage's
sends-back and the place's submissions apart, and has no count of the
two together. So the kind writes the one bound, three, at each going
back: each stage's `max_send_backs`, and `place.submissions` `lte 3`.
Three is flume's own `SEND_BACKS`, the bound change@5 runs under.

Past the bound, the place waits in one decision, `past the bound`, which
its caller answers `retry` or drops the place with `flume drop`. `retry`
runs the stage that the bound stopped again: apply, from `waiting`, for
apply, verify and the landing, and propose, from `waiting-to-propose`,
for propose. A propose stopped has no change for apply to code, so its
retry runs propose. A place stands at one decision at a time.

Not taken: `drop` as an answer of the decision. A decision's answer
moves the region, and a region that reaches a final state in a kind that
lands is submitted. So a `drop` answer that leads to a final state would
submit the place. The caller drops the place with its own act, as
`a-drop-or-a-done-makes-the-work-over` gives.

### 4. propose's prompt, and the check in OpenSpec's own words

`own/change@6/prompts/propose.md` is change@5's construct prompt, with
`propose` for `construct` and "the apply stage builds it" for "a later
stage builds it". Its paragraph that runs the strict check and commits
becomes these three:

> Then run OpenSpec's strict check, `openspec validate {{name}}
> --strict`, and fix the change until it passes.
>
> Then check that the change archives cleanly, as its archive will
> write the specs. Copy the place's `openspec` folder whole into a new
> scratch folder outside the place, and in that copy run `openspec
> archive {{name}} --yes`, then `openspec validate <spec> --type spec
> --strict` for each spec named by a folder under {{change}}/specs.
> Where either fails, fix the change at {{change}}, never the copy and
> never the place's own specs, run the strict check again, and check
> again in a fresh copy, until each passes. Remove the scratch folder
> once you are done with it.
>
> Commit the change on {{branch}} only once the strict check and the
> archive check both pass. Your deliverable is the change written: the
> stage is done once a commit on {{branch}} holds the change with its
> planning complete, passing `openspec validate {{name}} --strict` and
> archiving cleanly into a copy of the specs, and you are quiet.

This holds the change to `open-changes-archive-cleanly`: the change
archives alone into a copy of the specs, and each spec that it writes
passes `--strict`. The check is the same in every repository, so no
profile fills a part of it, and no `{{check}}` part exists for it. flume
runs none of it and reads nothing of its outcome. propose's deliverable
stays the change written, as the change profile reads it. The claim
`change-6s-propose-commits-a-change-only-once-it-archives-cleanly`,
proposed, holds this decision.

Not taken:

- `moon run root:changes` named in the prompt. It is flume's own moon
  task, and flume reads no repository's task
  (`each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`).
- `openspec validate --specs --strict` over the whole copy. It holds a
  change to faults of specs that the change does not write. The check
  validates only the specs under the change's own `specs`, as
  `check-changes.sh` does.
- A check run by flume, as a stage or a profile's part. The ruling
  rules out both: flume runs nothing of a repository's checks.

### 5. apply and verify

`apply.md` is change@5's code prompt, with `apply` for `code`. Its
paragraph on what the agent writes beyond a task's tick runs the same
archive check wherever the agent writes the change's specs, in the words
of decision 4, and commits only once each check passes. This is the
check at code that
`a-change-place-checks-its-specs-as-they-would-archive-before-it-commits-them`
gives. Its words for a conflict, a merge of the base's revision first and
never a rebase, and for an archived change, undone first, stay as
change@5's.

`verify.md` is change@5's verify prompt, with "the apply stage" for "the
code stage" and "goes back to its apply stage" for "goes back to its
code stage". It runs the whole checks once, commits `verify.md`, and
archives the change with `openspec archive {{name}} --yes`, or stops
short having found work.

### 6. A bare `change` runs change@6

change@6 is the newest version of `change` that flume's own source
holds, so a launch that names no version and finds none locked takes it
(`kind-sources`). A repository that wants change@5 locks it, or a launch
names `change@5`. flume's own tree locks no version of `change`.

### 7. The fakes and the conformance suite

flume-conformance's `flumes_own` gives the fake's own kinds. It gains
change@6 as a statechart kind with the declaration's statechart, so the
kinds scenarios hold the fake and the profile to one list
(`a-fake-is-proved-by-its-seams-suite-alone`). `World::new` leaves
change@6 out, as it leaves out each version that gives its agents
`full`. A scenario about the newest takes `with_every_own_version`, and
its bare `change` now runs change@6. The scenarios that name change@5 as
the newest name `change@5`, or change@6 where they test the newest.

## Risks / Trade-offs

- [Every repository that locks no version of `change` moves to a
  statechart place on its next flume, with stage names that differ from
  change@5's.] → A repository locks `flume/change@5` to stay on it.
  Places launched at change@5 keep it to their end.
- [The check binds by the prompt's words alone. An agent that skips it
  commits a change that the archive refuses.] → verify's archive still
  finds it, as it does now, and sends the change back to apply.
- [The scratch copy holds every open change of the place's tree, not
  this one alone.] → `openspec archive {{name}}` applies this change's
  deltas alone, and the check validates only the specs that this change
  writes.
- [Two decision states where the claim reads one decision.] → A place
  stands at one at a time, each answered `retry`, and only propose's
  stop waits at `waiting-to-propose`, where `retry` runs propose.
