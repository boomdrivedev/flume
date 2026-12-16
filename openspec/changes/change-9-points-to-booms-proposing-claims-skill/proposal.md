# Proposal

## Why

change@9's propose and apply prompts each hold a paragraph that says, in flume's own words, which claims Boom holds. Boom's proposing-claims skill says the same, and boom's unit `booms-proposing-claims-skill-proposes-only-what-guides-other-work` writes `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work@4dcc6e3ee1d4` into it. Two copies of one rule drift once the owner changes it (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). Boom owns which claims it holds, so change@9 keeps no rule of its own and points to Boom's skill. change@9 is not yet released, so its content can still change.

## What Changes

- **change@9's paragraph points to Boom's skill.** In change@9's propose and apply prompts, the paragraph that starts "Before you propose a claim to Boom" reads: "Before you propose a claim to Boom, load Boom's proposing-claims skill, `boom:proposing-claims`, and follow it. That skill says which claims Boom holds." It stays where it is, directly before the paragraph that holds `{{needs}}`. change@9 stays change@8 with only that paragraph added, and its verify stays change@8's.
- **change@9's hash moves.** `OWN_HASHES` records change@9's new content hash. change@8 and every version before it keep their content and hashes.
- **The fake's change@9.** The line the conformance fake adds to its change@9's propose and apply points to the skill that says which claims the store holds, and names no tool.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `kinds-profile`: change@9's propose and apply prompts point to Boom's proposing-claims skill, in place of a test of a claim in flume's own words. change@8's propose and apply, as released, hold no pointer to the skill.

## Impact

- `crates/flume/src/profiles/kinds/weir/own/change@9/`: the paragraph in `prompts/propose.md` and `prompts/apply.md`, and the declaration's header comment.
- `crates/flume/src/profiles/kinds/weir/mod.rs`: the doc comment on change@9.
- `crates/flume/tests/profiles/built_in.rs`: change@9's recorded hash.
- `crates/flume/tests/profiles/kinds_weir.rs`: the paragraph the tests hold change@9's propose and apply to.
- `crates/flume-conformance/src/fake_harness.rs`: the fake's change@9 line.
- The archived design of `flumes-change-kind-proposes-a-claim-only-where-it-guides-other-work`, which quotes change@9's paragraph.
- Unchanged: change@9's statechart, its verify prompt, every other version, every seam, schema and command, and flume's `CLAUDE.md`, which the skill unit's follow-up changes.
