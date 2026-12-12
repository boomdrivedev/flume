# Proposal

## Why

flume's CI releases on every push to main. b3d952d26 ("change@7's apply and verify ask their caller by a stop that needs an answer", 2026-12-11) edited flume's own change@7 in place, after its release recorded change@7's hash, `sha256:e98a8ca3…`. change@7 now hashes to `sha256:596635dc…`, and `built_in::the_hashes_recorded` fails on main. The next release would ship a change@7 whose content its released hash no longer names, and every host whose lock holds that hash would refuse it. A version's content never changes (`a-kinds-content-matches-its-locks-hash-at-each-launch`), so what change@7 holds now is a version of its own.

## What Changes

- **change@7 as released.** Its apply and verify prompts go back to their content at its release, byte for byte, so it hashes to the hash its release recorded.
- **change@8.** The prompts that ask the caller by a stop that needs an answer become change@8: change@7's statechart at version 8, its propose prompt change@7's, and its apply and verify prompts change@7's with the one paragraph that b3d952d26 added. Its hash is recorded beside change@7's.
- **A bare change runs change@8.** flume resolves a change named with no version to its newest, change@8. A place launched at change@7 keeps change@7 (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).
- **The fake's own kinds hold change@8** as change@7 at version 8, so the kinds seam's scenarios and the engine's scenarios name change@1 to change@8.

## Capabilities

### New Capabilities

### Modified Capabilities

- `kinds-profile`: flume's own kinds are change@1 to change@8; change@8 asks its caller by a stop that needs an answer; the requirement that change@7's apply and verify do goes.

## Impact

- `crates/flume/src/profiles/kinds/weir/own/change@7/prompts/apply.md` and `verify.md`: as released.
- `crates/flume/src/profiles/kinds/weir/own/change@8/`: its declaration and three prompts.
- `crates/flume/src/profiles/kinds/weir/mod.rs`: change@8 among flume's own.
- `crates/flume/tests/profiles/built_in.rs`: change@8's hash recorded.
- `crates/flume/tests/profiles/kinds_weir.rs`, `tools/walkthroughs.rs`: change@8 the newest, its prompts against change@7's, and the asks of its caller.
- `crates/flume-conformance/src/fake_harness.rs`, `seams/kinds.rs`, `engine/world.rs`, `engine/launching.rs`, `engine/running_through.rs`: the fake's change@8, and a bare change running change@8.
- No seam, schema or store changes.
