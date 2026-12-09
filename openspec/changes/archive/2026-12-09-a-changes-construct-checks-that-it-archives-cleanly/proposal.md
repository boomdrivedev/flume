# A change's construct checks that it archives cleanly

## Why

A change place's first stage commits its change once `openspec validate
<name> --strict` passes, and that check passes a change whose archive
fails: a MODIFIED requirement past OpenSpec's 500 characters, a delta on
a requirement its spec does not hold, or a spec that the archive writes
and `--strict` then fails. So a place finds such a change only at its
last stage, when the archive refuses it, and the change goes back to be
coded again (signal 2026-12-06-boomdrive-design-3511b78b/01).
`open-changes-archive-cleanly` binds the whole system: each open change
archives alone into a scratch copy of the specs, and each spec it writes
passes `openspec validate --strict`.

The design's ruling to boomdrive-ops of 2026-12-09 puts the check in the
agent's hands: the first stage's agent runs it with OpenSpec's own
commands on a scratch copy of the repository's `openspec` folder, its
prompt names it, no profile fills a part of it, and flume runs nothing of
it. change@5 keeps its content
(`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`), so
the prompt is change@6's, a statechart kind
(`each-next-version-of-a-family-kind-is-a-statechart-kind`).

## What Changes

- **flume's own change@6.** A new version of flume's own change kind,
  built into the binary beside change@1 to change@5: change@5 as a
  statechart kind with the stages propose, apply and verify, as
  `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands` gives
  it. Each stage's one agent runs in `full`. A verify finding and a
  failed or conflicting submission go back to apply with their words,
  within one bound of three. Past the bound, the place waits in one
  decision, which its caller answers `retry` or drops the place.
- **propose commits a change only once it archives cleanly.** propose's
  prompt is change@5's construct prompt with one more check: before it
  commits, the agent copies the place's `openspec` folder to a scratch
  folder outside the place, runs `openspec archive <name> --yes` in the
  copy, and runs `openspec validate <spec> --type spec --strict` there for
  each spec that the change's deltas write. It fixes each fault in the
  place's change, never in the copy and never in the place's own specs.
  apply's prompt runs the same check wherever its agent writes the
  change's specs.
- **flume runs nothing of the check.** No part of the prompt is filled by
  a profile, and flume reads nothing of the check's outcome. propose
  delivers the change written, as change@5's construct does.
- **A bare `change` runs change@6.** It is the newest version that
  flume's own source holds, so a launch that names no version and finds
  none locked takes it. A launch that names `change@5` or a lock that
  records it runs change@5 as before. Places launched at change@5 keep
  it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `kinds-profile`: flume's own kinds hold change@6, a statechart kind,
  and what change@6's prompts ask, its propose's archive check among it.
- `kind-sources`: the content hash recorded for flume's own change@6.
- `launching`: a launch that names no version runs change@6, and a
  launch that names change@7 is refused.
- `running-through`: a place of change@6 runs propose, apply and verify
  and goes back within its bound. A place launched at change@5 runs
  change@5 through.

## Impact

- `crates/flume/src/profiles/kinds/weir/own/change@6/`: the declaration
  and the prompts `propose.md`, `apply.md` and `verify.md`.
- `crates/flume/src/profiles/kinds/weir/mod.rs`: change@6 in the list of
  flume's own kinds.
- Tests: `crates/flume/tests/profiles/built_in.rs` (the recorded
  hashes), `crates/flume/tests/profiles/kinds_weir.rs` (the kinds read
  and the prompts rendered), `crates/flume/tests/profiles/tools/walkthroughs.rs`
  (a bare change under the stand-in), and flume-conformance's fake own
  kinds, kinds scenarios, launching scenarios and run-through scenarios.
- `site/src/content/docs/guides/kinds.mdx` and
  `site/src/content/docs/guides/agent-settings.md`: change@6 is the
  newest version.
- No seam, core module, merge-queue profile or change profile changes.
  The engine already runs statechart kinds, their decisions and the
  submission's evidence (`statechart-kinds`).
- Every repository that locks no version of `change` runs change@6 once
  its host takes a flume that holds it.
