# Proposal

## Why

On 2026-12-18 the chore `sluices-workflows-run-only-its-pool-and-timber-workflow` delivered, and its bolt landed. But `ci.yml` and `pages.yml` were still there, there was no `timber.yml`, and `sluice.yml` was not written again. The agent's report named what it left, and the land card gave only the chore's name. The person ruled: "It seems unambiguous to me". A unit, a chore or a fix delivers what its name says, or it stops short and names what it could not do. It never delivers a part of the work under the whole name (`a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short`, proposed).

A released version keeps its content (`a-kinds-content-matches-its-locks-hash-at-each-launch`), so the rule goes into the prompt of a new version. Each next version of flume's own kinds is a statechart kind (`each-next-version-of-a-family-kind-is-a-statechart-kind`). weir's statechart format reads no `starts_unready`, so a statechart fix or chore cannot start in a place that could not be made ready. So this change brings change@10 alone. boomdrive-design ruled on 2026-12-18 that fix@3 and chore@3 come in a later flume change, once weir's statechart format reads `starts_unready`.

## What Changes

- **change@10.** flume's own change gains change@10, change@9's statechart at version 10. Its propose and verify prompts are change@9's. Its apply prompt is change@9's with one paragraph directly after the paragraph that names its deliverable. The paragraph has the agent deliver only when its commits do all that the change names. Where a part cannot be done, the agent stops short, naming each part and what blocks it, and never commits a part and delivers it as the whole. Where the change allows a partial result, the first line of its last words as it delivers says `partial:` and names what is left.
- **change@9 keeps its prompts.** Its content and hash stay as released. A repository whose lock records change@9 runs it for a bare change.
- **A bare change runs change@10.** The specs that name the bare change's version, `launching`, `running-through` and `kinds-profile`, name change@10, and a version flume does not hold becomes change@11, in `launching` and in `kind-sources`.
- **The delivered record carries the agent's `partial:` line.** As flume reads a stage delivered, it reads the agent's last words, as every reading of last words does. Where their first line that is not blank starts `partial:`, the end keeps that line whole as `partial`. The end's delivery and its notice give it after what ended, as `code delivered, partial: <what is left>`, and so do the inbox and status. Any other end carries none. This holds for every kind's delivered end, fix@2's and chore@2's among them.
- **The fake's own kinds hold change@10.** It is the fake's change@9 at version 10 whose apply adds one line, so the kinds seam's and the engine's scenarios name change@1 to change@10.

## Capabilities

### New Capabilities

### Modified Capabilities

- `kinds-profile`: flume's own kinds are change@1 to change@10. change@10's apply delivers all that its change names or stops short, and its propose and verify are change@9's. A bare change runs change@10, and a lock that records change@9 runs change@9.
- `launching`: a change named with no version runs change@10, change@9 named runs change@9, and a launch of change@11 is refused naming the versions 1 to 10.
- `running-through`: a bare change in a repository that locks nothing runs change@10 through, and one whose lock records change@9 runs change@9 through.
- `kind-sources`: a file taking flume's own source's name holds `change@11`, a version flume does not hold.
- `end-delivery`: a delivered end whose agent's last words begin with a `partial:` line carries that line whole, in its notice, the inbox and status.

## Impact

- `crates/flume/src/profiles/kinds/weir/own/change@10/`: its declaration and three prompts. `mod.rs`: change@10 among flume's own.
- `crates/flume-seams/src/held.rs`: `StageEnd.partial`, written only where it holds a line, so a document written before reads as before. No store schema, socket schema or event changes: the line rides in the held document and in the delivery's message, which weir's `record` takes whole.
- `crates/flume-core/src/reading.rs`, `end.rs`, `round.rs`, `acts.rs`: the line read from the agent's last words as its end is read delivered, before its agent is ended. `ends.rs`: what ended gives the line.
- `crates/flume/src/commands/print.rs`: status's stage line gives the line.
- Tests: `built_in.rs` records change@10's hash; `kinds_weir.rs`, `tools/walkthroughs.rs`, the conformance fake and its kinds, launching, running-through, kind-sources and end-delivery scenarios.
- The site's kinds guide names change@8 to change@10, and its guide to callers, holds and ends names the `partial:` line.
- fix@2, chore@2 and change@1 to change@9 keep their content. fix@3 and chore@3 stay unbuilt (see design.md).
