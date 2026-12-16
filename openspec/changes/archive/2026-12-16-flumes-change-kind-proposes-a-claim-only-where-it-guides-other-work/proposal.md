# Proposal

## Why

The person accepted `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work` on 2026-12-16, after 276 versions waited on them, most of them one change's requirements copied out of its spec. flume's own change still asks nothing before an agent proposes a claim. Its propose and apply stages run under instructions like flume's own, which ask that each rule or decision a change makes be proposed to Boom, so each run adds to the pile. A released version keeps its content (`a-kinds-content-matches-its-locks-hash-at-each-launch`), so the test goes into a new version, change@9.

## What Changes

- **change@9.** flume's own change gains change@9, change@8's statechart at version 9. Its verify prompt is change@8's. Its propose and apply prompts are change@8's with one paragraph added before the way to stop short. That paragraph has the stage test each claim before it proposes it to Boom: would an agent doing a different change in the claim's scope, the whole system, a context or the repository, make a mistake without it? The stage proposes only an invariant or a decision that passes, as a new version of the claim that covers it where one stands. What the change builds, its requirements, flags, file layouts, event fields and algorithms, stays in the change's OpenSpec specs and design. Where the repository's instructions ask that each rule or decision a change makes be proposed, the stage proposes only what passes the test.
- **change@8 keeps its prompts.** Its content and hash stay as released. A place launched at change@8 keeps it (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).
- **A bare change runs change@9.** flume resolves a change named with no version to its newest. The specs that name the bare change's version, `launching` and `running-through`, name change@9, and a version flume does not hold becomes change@10, in `launching` and in `kind-sources`.
- **The fake's own kinds hold change@9.** It is change@8 at version 9 whose propose and apply carry the test, so the kinds seam's and the engine's scenarios name change@1 to change@9.

## Capabilities

### New Capabilities

### Modified Capabilities

- `kinds-profile`: flume's own kinds are change@1 to change@9. change@9's propose and apply propose only a claim that guides other work, and its verify is change@8's. A bare change runs change@9 rather than change@8.
- `launching`: a change named with no version runs change@9, and a launch of change@10 is refused naming the versions 1 to 9.
- `running-through`: a bare change in a repository that locks nothing runs change@9 through propose, apply and verify.
- `kind-sources`: a file taking flume's own source's name holds `change@10`, a version flume does not hold.

## Impact

- `crates/flume/src/profiles/kinds/weir/own/change@9/`: its declaration and three prompts.
- `crates/flume/src/profiles/kinds/weir/mod.rs`: change@9 among flume's own.
- `crates/flume/tests/profiles/built_in.rs`: change@9's hash recorded beside change@8's.
- `crates/flume/tests/profiles/kinds_weir.rs`, `tools/walkthroughs.rs`: change@9 is the newest, its prompts are read against change@8's, and the test is in its propose and apply.
- `crates/flume-conformance/src/fake_harness.rs`, `seams/kinds.rs`, `engine/world.rs`, `engine/launching.rs`, `engine/running_through.rs`, `engine/kind_sources.rs`: the fake's change@9, a bare change running change@9, and change@10 as the version flume does not hold.
- No seam, schema, store or command changes. No stage declares `proposes`. flume's own kinds still propose nothing through flume's claims seam, and the test is the agent's own.
