# Proposal

## Why

The person, 2026-12-22: "we are creating a ton of commits, sometimes small ones, one change to an OpenSpec task file at a time. It's going to make it really difficult to get useful release notes from GitCliff." change@13's apply says only "Commit as you go", so its agents commit a tick, a report or a document alone, and its landing names no type.

## What Changes

- **change@14**, beside change@13, which keeps its content. It is change@13's statechart, windows and prompts, but for this:
  - **propose** makes one commit, with the whole change.
  - **apply** makes one commit for each task, with its code, its test and its tick, and none for a tick, a report or a document alone, unless that is all that the task made.
  - **verify** makes one commit, with the report, the archive and the specs it wrote. Where the work goes back, that commit holds the report alone.
  - Each prompt says that a stage hands on what it wrote, never what its agent remembers.
  - Its declaration gives `lands_as = "feat"`.
- A bare `change` runs change@14, unless a lock or a version named says otherwise.
- The fake's own kinds hold change@14, and the site's kinds guide names it.

fix@3 and chore@3 are no part of this change: each is a statechart kind that starts in a place that could not be made ready, and comes once weir reads `starts_unready` on a statechart kind (boomdrive-planner, 2026-12-26).

## Capabilities

### New Capabilities

### Modified Capabilities

- `kinds-profile`: change@14, its commits, its paragraph on handing on and its `lands_as`; change@13 runs where a lock records it.
- `launching`: a change named with no version runs change@14, change@13 named runs change@13, and change@15 is refused.
- `running-through`: a bare change runs change@14 through, and one whose lock records change@13 runs change@13 through.
- `kind-sources`: a file taking flume's own source's name holds `change@15`, a version flume does not hold.
- `statechart-kinds`: the scenario of a stage's end that enters the next stage in one settle names change@14.

## Impact

- `crates/flume/src/profiles/kinds/weir/`: `own/change@14/` and its entry in `mod.rs`.
- Tests: `built_in.rs`, `kinds_weir.rs` and `tools/walkthroughs.rs` of `crates/flume`; the fake's kinds and the scenarios of `crates/flume-conformance`.
- The site: `guides/kinds.mdx` and `guides/agent-settings.md`.
- No seam, schema, event or code of a submit changes. Every earlier version of flume's own kinds keeps its content and its hash.
- Our agents take change@14 once a host runs a flume that holds it. No repository's or host's lock that names flume's change was found, so none is edited; the install of the new flume is boomdrive-ops's.
